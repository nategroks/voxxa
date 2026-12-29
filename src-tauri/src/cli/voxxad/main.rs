//! `voxxad`: voxxa without a window.
//! It runs the GUI's listening loop (`voxxa_lib::listen::run`) on a WAV file
//! or an input device, prints one JSON object per line on stdout and writes
//! every line to a session log that `--replay` re-runs without a recogniser.

mod card;
mod cli;
mod events;

use cli::{parse_args, recognizer, Args};
use events::{fingerprint, status, Kind, Line};
use serde_json::json;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use time::{OffsetDateTime, UtcOffset};
use tokio::runtime::Runtime;
use tokio::sync::Mutex;
use voxxa_lib::listen::{self, check_setlist, Event};
use voxxa_lib::practice::{learn::learning, learn::Learner, store};
use voxxa_lib::readiness::{self, Shared};
use voxxa_lib::session::{refusal_code, Session};
use voxxa_lib::setsource;
use voxxa_lib::transcription::recognizer::{hop_for, PassTimes, SLOW_PASS_MS};
use voxxa_lib::transcription::{gpu, helper::Card, in_use};
use voxxa_lib::{
    drive, make_controller, AudioEngine, KeystrokeProfile, PresentationController, PresenterConfig,
    PresenterKind, Sent, Setlist, SmartConfig, Song, TranscriptionEngine, VadEngine, WhisperModel,
};

const USAGE: &str = "\
usage: voxxad --setlist <json> --stdin-audio <wav|-> [--realtime] [options]
       voxxad --setlist <json> --device <name|default> [options]
       voxxad --setlist <json> --replay <session.jsonl> [--framework <folder>]
       voxxad --list-devices
       voxxad --check-ready --setlist <json> [options]   the health check (see --check-ready --help)
options:
  --presenter keystroke|propresenter7_rest|freeshow|openlp_v2|opensong|none
              (default none; keystroke types into the focused window)
  --host <host> --port <port>   presenter address (FreeShow's API password: VOXXA_FS_KEY in the environment)
  --shadow    compute and log actions, dispatch nothing
  --model tiny|base|small|medium|large-v3-turbo
              (default: the smallest downloaded model)
  --log-dir <dir>  session logs (default <data dir>/voxxa/sessions)
  --bias      bias Whisper towards the slides around the current one
  --input <json>  input chain: {gain_db, band_gate_db} (default off)
  --set-from-freeshow  re-slice the order from FreeShow's slides first (--setlist names the order)
  --reader <json>  read every window whole: its settings, {} for the defaults (default off). Only with
              --shadow: \"ahead\", the move at the end of a slide, \"pace\", which needs it, and \"warm\"
  --framework <folder>  what voxxa keeps of the songs that were sung: --device adds to it (but not with
              --bias), --reader reads it. Default with --device: the church folder of this PC. Only
              tests and --replay name another; a replay needs the one its log ran with
  --reuse-state --temperature-inc <f> --max-tokens <n> --n-threads <n> --audio-ctx <n>
              Whisper decoder (default: whisper.cpp's own; the start line logs them)
The WAV must be 16 kHz mono, 16-bit PCM or 32-bit float. It is read at file
speed (t is audio time) unless --realtime is given.";

/// 100 ms of 16 kHz audio per chunk.
const CHUNK: usize = 1600;

fn main() {
    gpu::answer();
    // Read before any thread starts: on Unix `time` only reads the local
    // offset while the process has one thread, else it falls back to UTC.
    let offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);
    // `--check-ready` is the readiness module's own command line; nothing else runs.
    let mut args = std::env::args().skip(1).peekable();
    let result = match args.next_if(|a| a == "--check-ready") {
        Some(_) => readiness::cli::main(args, offset),
        None => run(parse_args(args), offset),
    };
    if let Err(message) = result {
        say(&Line::new(0, Kind::Error { message }).to_json());
        std::process::exit(1);
    }
}

fn run(args: Result<Args, String>, offset: UtcOffset) -> Result<(), String> {
    let args = args?;
    if args.help {
        say(USAGE);
        return Ok(());
    }
    if args.list_devices {
        let devices = AudioEngine::list_devices().map_err(|e| e.to_string())?;
        say(&Line::new(0, status("devices", Some(json!({ "devices": devices })))).to_json());
        return Ok(());
    }
    let live = [
        &args.wav,
        &args.device,
        &args.presenter,
        &args.host,
        &args.model,
        &args.log_dir,
    ];
    let flags = args.shadow
        || args.bias
        || args.set_from_freeshow
        || args.port.is_some()
        || args.input.is_some()
        || args.reader.is_some()
        || args.decoder != Default::default();
    let live = flags || live.iter().any(|o| o.is_some());
    if args.replay.is_some() && live {
        return Err("--replay takes only --setlist and --framework; see voxxad --help".into());
    }
    let of_use = args.reader.is_some() || args.device.is_some() || args.replay.is_some();
    if args.framework.is_some() && !of_use {
        return Err("--framework needs --reader or --device; see voxxad --help".into());
    }
    // Before anything is opened or connected: the move at the end of a slide and the quicker way back
    // from the dark are for a run in which nothing moves.
    if matches!(&args.reader, Some(r) if r.ahead || r.warm > 0.0) && !args.shadow {
        return Err("--reader: \"ahead\" and \"warm\" need --shadow, where nothing moves".into());
    }
    if args.realtime && args.wav.is_none() {
        return Err("--realtime needs --stdin-audio; see voxxad --help".into());
    }
    let setlist = args.setlist.as_deref().ok_or("--setlist is required")?;
    let songs = load_setlist(setlist)?;
    if let Some(path) = &args.replay {
        let log = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let lines = events::replay(&log, songs, args.framework.as_deref());
        for line in lines.map_err(|e| format!("{path}: {e}"))? {
            say(&line.to_json());
        }
        return Ok(());
    }
    if args.presenter.as_deref() == Some("keystroke") && !args.shadow {
        eprintln!("voxxad: keystroke types into the focused window; focus the presentation app");
    }
    let Args { wav, device, .. } = &args;
    let (wav, mode) = match (wav, device) {
        (Some(path), None) => {
            let mode = if args.realtime { "realtime" } else { "file" };
            (Some(feed(read_wav(path)?, args.realtime)), mode)
        }
        (None, Some(_)) => (None, "device"),
        _ => return Err("give one of --stdin-audio, --device or --replay".into()),
    };
    let rt = Runtime::new().map_err(|e| e.to_string())?;
    let presenter = connect_presenter(&args, &rt)?;
    // The order re-sliced from FreeShow's slides, the set file written as the app writes it.
    let (songs, set_file) = match (&presenter, args.set_from_freeshow) {
        (Some(p), true) => {
            let built = rt.block_on(setsource::rebuild(p.as_ref(), songs));
            (built.songs, built.file)
        }
        (None, true) => return Err("--set-from-freeshow needs --presenter freeshow".into()),
        _ => (songs, None),
    };
    let mut engine = TranscriptionEngine::new();
    engine.set_decoder(args.decoder.clone());
    let running = Arc::new(AtomicBool::new(true));
    let on = running.clone();
    engine.while_running(move || on.load(Ordering::SeqCst));
    let model = pick_model(&engine, args.model.as_deref())?;
    let mut card_tries = 0;
    let card = |card: &Card, models: &[WhisperModel]| {
        let (found, tries) = card::choose(card, models);
        card_tries = tries;
        found
    };
    engine.load_model(&model, card).map_err(|e| e.to_string())?;
    let used = in_use();
    let mut ears = recognizer(&args, engine);
    ears.hop_ms = hop_for(used.as_ref().and_then(|m| m.pass_ms));
    // Only now: a first load on the graphics card can take 24 s, and sound queued meanwhile
    // would be the lag the loop takes as normal for the whole run (`listen::run`, `caught_up`).
    let mut audio = AudioEngine::new();
    let rx = match wav {
        Some(rx) => rx,
        None => {
            audio.select_device(device.clone().filter(|n| n != "default"));
            audio.start().map_err(|e| format!("audio: {e}"))?
        }
    };
    // The session log (`voxxa_lib::session`, shared with the app): every line.
    let base = Instant::now();
    let dir = args.log_dir.as_deref().map(Path::new);
    let open = Session::open(dir, offset, base, false);
    let no_log = open.as_ref().err().map(|e| format!("no session log: {e}"));
    let mut log = open.unwrap_or_else(|_| Session::without_file(base));

    let reader = args.reader.clone();
    let config = SmartConfig {
        reader,
        ..SmartConfig::default()
    };
    // The memory. A recording has only the one it names, and adds nothing to it: it was
    // not sung today.
    let folder = match (&args.framework, mode) {
        (Some(folder), _) => Ok(Some(folder.into())),
        (None, "device") => store::this_pc().map(Some),
        _ => Ok(None),
    };
    let (folder, no_folder) = folder.map_or_else(|e| (None, Some(e)), |folder| (folder, None));
    let now = OffsetDateTime::now_utc().to_offset(offset);
    let ms = (now.unix_timestamp_nanos() / 1_000_000) as u64;
    let read = folder.as_deref().filter(|_| args.reader.is_some());
    let (known, mark, skipped) = events::memory(read, &songs, ms);
    let driving = presenter.as_ref().and(args.presenter.as_deref());
    let info = json!({
        "mode": mode, "shadow": args.shadow, "presenter": driving,
        "model": used.as_ref().map(|m| m.model.filename()),
        "backend": used.as_ref().map(|m| m.backend), "card_tries": card_tries,
        "bias": args.bias, "decoder": args.decoder, "hop_ms": ears.hop_ms,
        "setlist": fingerprint(&songs), "set_file": set_file, "config": config, "framework": mark,
        "log": log.path.display().to_string(), "version": env!("CARGO_PKG_VERSION"),
    });
    let learner = folder.filter(|_| mode == "device").and_then(|folder| {
        let store = store::Store::new(folder);
        Learner::new(&songs, &info, &now.date().to_string(), store)
    });
    emit(&mut log, &Line::new(0, status("start", Some(info))));
    for message in [no_log, no_folder, skipped].into_iter().flatten() {
        emit(&mut log, &Line::new(0, Kind::Error { message }));
    }
    let teach = |learner| learning(move || Ok(Some(learner)), (), |_, _, _| {});
    let (heard, learning) = learner.map(teach).unzip();

    let clock: Box<dyn FnMut(u64) -> Instant> = match mode {
        // Audio time: 16 samples per millisecond.
        "file" => Box::new(move |samples| base + Duration::from_millis(samples / 16)),
        // Wall time in whole milliseconds, so the log replays exactly.
        _ => Box::new(move |_| base + Duration::from_millis(base.elapsed().as_millis() as u64)),
    };
    let stop = running.clone();
    rt.spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            stop.store(false, Ordering::SeqCst);
        }
    });
    let cond = Mutex::new(Some(events::conductor(songs, config, known)));
    let vad = Mutex::new(VadEngine::new());
    // The heartbeats and the watchdog: the relay, the sink and recogniser wrappers.
    let shared = Arc::new(Shared::default());
    let sent = Arc::new(Mutex::new(Sent::default()));
    let _dog = shared.watch(sent.clone(), running.clone());
    let sink = shared.observe(|now: Instant, event: Event| {
        for line in log.record(now, &event) {
            // Each line tells the time: 40 s after its last words a song is saved.
            let _ = (heard.as_ref()).map(|heard| heard.send((line.t, line.window().into())));
            if line.on_stdout() {
                say(&line.to_json());
            }
        }
        if let (Event::Action(action, _), Some(p)) = (&event, &presenter) {
            // The GUI's one dispatch path; voxxad has no window to guard. The
            // song's defined slide count bounds the move; the loop
            // released the conductor before this sink ran.
            let n = cond.blocking_lock().as_ref().and_then(|c| c.bound(action));
            let mut sent = sent.blocking_lock();
            let r = rt.block_on(drive(p.as_ref(), &mut sent, action, false, false, n));
            // The move's fate in the log, right after its action line (numbers only).
            let code = r.as_ref().err().map_or(0, |e| refusal_code(&e.to_string()));
            log.dispatch(action, u8::from(r.is_ok()), code);
            if let Err(e) = r {
                let message = format!("presenter: {e}");
                let line = Line::new(log.last_t(), Kind::Error { message });
                emit(&mut log, &line);
            }
        }
    });
    let mut hop = shared.timed(ears);
    let lost = listen::run(
        shared.relay(rx),
        &running,
        &vad,
        args.input.clone(),
        &cond,
        &mut hop,
        clock,
        sink,
    );
    drop(heard);
    if let Some(Ok(Err(e))) = learning.map(|thread| thread.join()) {
        let message = format!("what was sung is not saved: {e}");
        let line = Line::new(log.last_t(), Kind::Error { message });
        emit(&mut log, &line);
    }
    let i = usize::from(lost) + usize::from(lost && mode == "device");
    let reason = ["stopped", "end_of_audio", "device_lost"][i];
    let passes = PassTimes::of(&mut hop.inner.pass_ms);
    let amber = passes.p95 > SLOW_PASS_MS;
    let line = log.stop(json!({ "passes": passes, "amber": amber }), reason);
    say(&line.to_json());
    Ok(())
}

/// Write to the session log; `status`, `hypothesis`, `action` and `error`
/// also go to stdout, flushed per line so a pipe sees them at once.
fn emit(log: &mut Session, line: &Line) {
    log.write(line);
    if line.on_stdout() {
        say(&line.to_json());
    }
}

/// One line on stdout, flushed. A closed pipe (`| head -1`) is ignored
/// instead of panicking.
fn say(text: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{text}").and_then(|_| out.flush());
}

fn load_setlist(path: &str) -> Result<Vec<Song>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let setlist: Setlist = serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
    check_setlist(&setlist.setlist)?;
    Ok(setlist.setlist)
}

/// A 16 kHz mono WAV (16-bit PCM or 32-bit float) as samples; `-` is stdin.
fn read_wav(path: &str) -> Result<Vec<f32>, String> {
    let mut bytes = Vec::new();
    let read = match path {
        "-" => std::io::stdin().read_to_end(&mut bytes),
        _ => File::open(path).and_then(|mut f| f.read_to_end(&mut bytes)),
    };
    read.map_err(|e| format!("{path}: {e}"))?;
    let bad = |why: &str| format!("{path}: {why}");
    if bytes.get(..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
        return Err(bad("not a WAV file"));
    }
    let u16_at = |b: &[u8], i: usize| b.get(i..i + 2).map(|s| u16::from_le_bytes([s[0], s[1]]));
    let u32_at = |b: &[u8], i: usize| {
        (b.get(i..i + 4)).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    };
    let (mut pos, mut format) = (12, None);
    while let (Some(id), Some(len)) = (bytes.get(pos..pos + 4), u32_at(&bytes, pos + 4)) {
        let end = (pos + 8 + len as usize).min(bytes.len());
        let body = &bytes[(pos + 8).min(end)..end];
        if id == b"fmt " {
            // Format tag, channels, sample rate, bits per sample.
            format = Some((
                u16_at(body, 0),
                u16_at(body, 2),
                u32_at(body, 4),
                u16_at(body, 14),
            ));
        } else if id == b"data" {
            return match format.ok_or_else(|| bad("data before fmt"))? {
                (Some(1), Some(1), Some(16_000), Some(16)) => Ok((body.as_chunks().0.iter())
                    .map(|&s| i16::from_le_bytes(s) as f32 / i16::MAX as f32)
                    .collect()),
                (Some(3), Some(1), Some(16_000), Some(32)) => Ok((body.as_chunks().0.iter())
                    .map(|&s| f32::from_le_bytes(s))
                    .collect()),
                (_, ch, rate, bits) => Err(bad(&format!(
                    "need 16 kHz mono, 16-bit PCM or 32-bit float; got {} Hz, {} channel(s), {} bits",
                    rate.unwrap_or(0),
                    ch.unwrap_or(0),
                    bits.unwrap_or(0)
                ))),
            };
        }
        pos += 8 + len as usize + (len as usize & 1);
    }
    Err(bad("no data chunk"))
}

/// Send the samples in 100 ms chunks, as fast as the loop takes them or, with
/// `realtime`, one chunk every 100 ms. The channel closes at the end. At most
/// 64 chunks (6.4 s) wait in it, so a long file is not copied twice.
fn feed(pcm: Vec<f32>, realtime: bool) -> mpsc::Receiver<Vec<f32>> {
    let (tx, rx) = mpsc::sync_channel(64);
    std::thread::spawn(move || {
        for chunk in pcm.chunks(CHUNK) {
            if realtime {
                std::thread::sleep(Duration::from_millis(100));
            }
            if tx.send(chunk.to_vec()).is_err() {
                break;
            }
        }
    });
    rx
}

/// `None` in shadow mode and for `none`: nothing is built, nothing is sent.
fn connect_presenter(
    args: &Args,
    rt: &Runtime,
) -> Result<Option<Box<dyn PresentationController>>, String> {
    let kind = match args.presenter.as_deref().unwrap_or("none") {
        "none" => return Ok(None),
        "keystroke" => PresenterKind::Keystroke,
        "propresenter7_rest" => PresenterKind::ProPresenter7Rest,
        "freeshow" => PresenterKind::FreeShow,
        "openlp_v2" => PresenterKind::OpenLpV2,
        "opensong" => PresenterKind::OpenSong,
        other => return Err(format!("unknown presenter {other}; see voxxad --help")),
    };
    if args.shadow {
        return Ok(None);
    }
    let mut presenter = make_controller(kind);
    let config = PresenterConfig {
        keystroke_profile: Some(KeystrokeProfile::Universal),
        host: args.host.clone(),
        port: args.port,
        // FreeShow's API password: from the environment,
        // never the command line; FreeShow only.
        password: std::env::var("VOXXA_FS_KEY")
            .ok()
            .filter(|_| kind == PresenterKind::FreeShow),
        ..Default::default()
    };
    rt.block_on(presenter.connect(config))
        .map_err(|e| format!("presenter: {e}"))?;
    Ok(Some(presenter))
}

/// `--model <name>`, else the smallest downloaded model.
fn pick_model(engine: &TranscriptionEngine, name: Option<&str>) -> Result<WhisperModel, String> {
    let wanted = name.map(|n| format!("ggml-{n}.bin"));
    (engine.model_status().into_iter())
        .find(|(m, downloaded, _)| match &wanted {
            Some(file) => m.filename() == file,
            None => *downloaded,
        })
        .map(|(m, _, _)| m)
        .ok_or_else(|| match name {
            Some(n) => format!("unknown model {n}; see voxxad --help"),
            None => "no Whisper model downloaded; download one in the voxxa app".into(),
        })
}
