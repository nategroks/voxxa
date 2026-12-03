//! `voxxad`: Voxxa without a window (ADR-001 as adjusted by ADR-010; ADR-013).
//! It runs the GUI's listening loop (`voxxa_lib::listen::run`) on a WAV file
//! or an input device, prints one JSON object per line on stdout and writes
//! every line to a session log that `--replay` re-runs without a recogniser.

mod cli;
mod events;

use cli::{parse_args, recognizer, Args};
use events::{fingerprint, status, Kind, Line, Recorder};
use serde_json::json;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use time::macros::format_description;
use time::{OffsetDateTime, UtcOffset};
use tokio::runtime::Runtime;
use tokio::sync::Mutex;
use voxxa_lib::listen::{self, check_setlist, Event};
use voxxa_lib::readiness::{self, Shared};
use voxxa_lib::transcription::recognizer::{PassTimes, SLOW_PASS_MS};
use voxxa_lib::{
    drive, make_controller, AudioEngine, Conductor, KeystrokeProfile, PresentationController,
    PresenterConfig, PresenterKind, Sent, Setlist, SmartConfig, Song, TranscriptionEngine,
    VadEngine, WhisperModel,
};

const USAGE: &str = "\
usage: voxxad --setlist <json> --stdin-audio <wav|-> [--realtime] [options]
       voxxad --setlist <json> --device <name|default> [options]
       voxxad --setlist <json> --replay <session.jsonl>
       voxxad --list-devices
       voxxad --check-ready --setlist <json> [options]   the health check (see --check-ready --help)
options:
  --presenter keystroke|propresenter7_rest|freeshow|openlp_v2|opensong|none
              (default none; keystroke types into the focused window)
  --host <host> --port <port>   presenter address (FreeShow's API password: VOXXA_FS_KEY in the environment)
  --shadow    compute and log actions, dispatch nothing
  --model tiny|base|small|medium|large-v3-turbo|distil-large-v3
              (default: the smallest downloaded model)
  --log-dir <dir>  session logs (default <data dir>/voxxa/sessions)
  --bias      bias Whisper towards the slides around the current one
  --input <json>  input chain: {gain_db, band_gate_db} (default off)
  --reuse-state --temperature-inc <f> --max-tokens <n> --n-threads <n> --audio-ctx <n>
              Whisper decoder (default: whisper.cpp's own; the start line logs them)
The WAV must be 16 kHz mono, 16-bit PCM or 32-bit float. It is read at file
speed (t is audio time) unless --realtime is given.";

/// 100 ms of 16 kHz audio per chunk.
const CHUNK: usize = 1600;

fn main() {
    // Read before any thread starts: on Unix `time` only reads the local
    // offset while the process has one thread, else it falls back to UTC.
    let offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);
    // `--check-ready` is the readiness module's own command line (ADR-034 § 4); nothing else runs.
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
        || args.port.is_some()
        || args.input.is_some()
        || args.decoder != Default::default();
    let live = flags || live.iter().any(|o| o.is_some());
    if args.replay.is_some() && live {
        return Err("--replay takes only --setlist; see voxxad --help".into());
    }
    if args.realtime && args.wav.is_none() {
        return Err("--realtime needs --stdin-audio; see voxxad --help".into());
    }
    let setlist = args.setlist.as_deref().ok_or("--setlist is required")?;
    let songs = load_setlist(setlist)?;
    if let Some(path) = &args.replay {
        let log = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        for line in events::replay(&log, songs).map_err(|e| format!("{path}: {e}"))? {
            say(&line.to_json());
        }
        return Ok(());
    }
    if args.presenter.as_deref() == Some("keystroke") && !args.shadow {
        eprintln!("voxxad: keystroke types into the focused window; focus the presentation app");
    }
    let (rx, mode, _capture) = match (&args.wav, &args.device) {
        (Some(path), None) => {
            let mode = if args.realtime { "realtime" } else { "file" };
            (feed(read_wav(path)?, args.realtime), mode, None)
        }
        (None, Some(name)) => {
            let mut audio = AudioEngine::new();
            audio.select_device(Some(name.clone()).filter(|n| n != "default"));
            let rx = audio.start().map_err(|e| format!("audio: {e}"))?;
            (rx, "device", Some(audio))
        }
        _ => return Err("give one of --stdin-audio, --device or --replay".into()),
    };
    let rt = Runtime::new().map_err(|e| e.to_string())?;
    let presenter = connect_presenter(&args, &rt)?;
    let mut engine = TranscriptionEngine::new();
    engine.set_decoder(args.decoder.clone());
    let model = pick_model(&engine, args.model.as_deref())?;
    engine.load_model(&model).map_err(|e| e.to_string())?;
    let (path, mut log) = open_session(args.log_dir.as_deref(), offset)?;

    let config = SmartConfig::default();
    let driving = presenter.as_ref().and(args.presenter.as_deref());
    let info = json!({
        "mode": mode, "shadow": args.shadow, "model": model.filename(), "presenter": driving,
        "bias": args.bias, "decoder": args.decoder,
        "setlist": fingerprint(&songs), "config": config,
        "log": path.display().to_string(), "version": env!("CARGO_PKG_VERSION"),
    });
    emit(&mut log, &Line::new(0, status("start", Some(info))));

    let base = Instant::now();
    let clock: Box<dyn FnMut(u64) -> Instant> = match mode {
        // Audio time: 16 samples per millisecond.
        "file" => Box::new(move |samples| base + Duration::from_millis(samples / 16)),
        // Wall time in whole milliseconds, so the log replays exactly.
        _ => Box::new(move |_| base + Duration::from_millis(base.elapsed().as_millis() as u64)),
    };
    let running = Arc::new(AtomicBool::new(true));
    let stop = running.clone();
    rt.spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            stop.store(false, Ordering::SeqCst);
        }
    });
    let cond = Mutex::new(Some(Conductor::new(songs, config)));
    let vad = Mutex::new(VadEngine::new());
    let mut recorder = Recorder::new(base);
    // The heartbeats and the watchdog (ADR-034 § 3): the relay, the sink and recogniser wrappers.
    let shared = Arc::new(Shared::default());
    let sent = Arc::new(Mutex::new(Sent::default()));
    let _dog = shared.watch(sent.clone(), running.clone());
    let sink = shared.observe(|now: Instant, event: Event| {
        for line in recorder.lines(now, &event) {
            emit(&mut log, &line);
        }
        if let (Event::Action(action, _), Some(p)) = (&event, &presenter) {
            // The GUI's one dispatch path; voxxad has no window to guard. The
            // song's defined slide count bounds the move (FA-102); the loop
            // released the conductor before this sink ran.
            let n = cond.blocking_lock().as_ref().and_then(|c| c.bound(action));
            let mut sent = sent.blocking_lock();
            if let Err(e) = rt.block_on(drive(p.as_ref(), &mut sent, action, false, false, n)) {
                let message = format!("presenter: {e}");
                let line = Line::new(recorder.last_t, Kind::Error { message });
                emit(&mut log, &line);
            }
        }
    });
    let mut hop = shared.timed(recognizer(&args, engine));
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
    let i = usize::from(lost) + usize::from(lost && mode == "device");
    let reason = ["stopped", "end_of_audio", "device_lost"][i];
    let passes = PassTimes::of(&mut hop.inner.pass_ms);
    let amber = passes.p95 > SLOW_PASS_MS;
    let info = Some(json!({ "reason": reason, "passes": passes, "amber": amber }));
    emit(&mut log, &Line::new(recorder.last_t, status("stop", info)));
    Ok(())
}

/// Write to the session log; `status`, `hypothesis`, `action` and `error`
/// also go to stdout, flushed per line so a pipe sees them at once.
fn emit(log: &mut File, line: &Line) {
    let json = line.to_json();
    let _ = writeln!(log, "{json}");
    if line.on_stdout() {
        say(&json);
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
        // FreeShow's API password (ADR-032 Decision 8): from the environment,
        // never the command line; the name the lab scripts use; FreeShow only.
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
            None => "no Whisper model downloaded; download one in the Voxxa app".into(),
        })
}

/// A new `session-YYYYMMDD-HHMM[-N].jsonl`, after deleting logs older than
/// 14 days, named in local time at `offset`.
fn open_session(dir: Option<&str>, offset: UtcOffset) -> Result<(PathBuf, File), String> {
    let dir = match dir {
        Some(d) => PathBuf::from(d),
        None => (dirs::data_dir().ok_or("no data directory")?)
            .join("voxxa")
            .join("sessions"),
    };
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let now = OffsetDateTime::now_utc().to_offset(offset);
    for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
        if events::expired(&entry.file_name().to_string_lossy(), now.date()) {
            let _ = fs::remove_file(entry.path());
        }
    }
    let stamp = format_description!("[year][month][day]-[hour][minute]");
    let stem = format!("session-{}", now.format(stamp).map_err(|e| e.to_string())?);
    for n in 1..1000 {
        let suffix = format!("-{n}").repeat(usize::from(n > 1));
        let name = format!("{stem}{suffix}.jsonl");
        let path = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Err(format!("{}: too many sessions this minute", dir.display()))
}
