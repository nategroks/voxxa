//! `voxxad`'s event schema v1, the session recorder, replay
//! determinism and the shared listening loop's clock; the
//! loop's streaming hop. None of these needs a Whisper model or an audio
//! device (the recogniser's decoder is faked), so they run in CI.

#[allow(dead_code)]
#[path = "../src/cli/voxxad/cli.rs"]
mod cli;
#[allow(dead_code)]
#[path = "../src/cli/voxxad/events.rs"]
mod events;

use events::{expired, fingerprint, memory, status, Act, Kind, Line, Recorder};
use serde_json::json;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use time::{Date, Month};
use tokio::sync::Mutex;
use voxxa_lib::evidence::reader::{pace::PACE, ReaderConfig, Why, END, FAR, NEXT};
use voxxa_lib::input::Level;
use voxxa_lib::listen::{self, Event, Input, Trace};
use voxxa_lib::practice::{learn::learning, learn::Learner, store::Store};
use voxxa_lib::session::{windows, Operator};
use voxxa_lib::transcription::fallback::Change;
use voxxa_lib::transcription::recognizer::hop_for;
use voxxa_lib::transcription::{Decode, DecoderSettings, Hypothesis, Recognizer, Rolling, Word};
use voxxa_lib::{
    Action, Conductor, MachineState, Setlist, SmartConfig, Song, TranscriptionEngine, VadEngine,
    WhisperModel,
};

/// The binary is built only with `--features cli`. Cargo sets `CARGO_BIN_EXE_voxxad`
/// even when it skips the binary, and the path may hold a stale build,
/// so the feature is checked: a plain `cargo test` fails here, loudly.
fn voxxad_exe() -> &'static str {
    if !cfg!(feature = "cli") {
        panic!("run: cargo test --features cli");
    }
    env!("CARGO_BIN_EXE_voxxad")
}

const SETLIST: &str = "tests/fixtures/voxxad/three-songs-setlist.json";
/// A real `voxxad --stdin-audio … --shadow` session (Whisper Tiny on
/// a computer voice, four verses and then a spoken prayer), in made-up words
/// as the set is.
const SESSION: &str = "tests/fixtures/voxxad/session-three-songs.jsonl";

fn songs() -> Vec<Song> {
    let text = std::fs::read_to_string(SETLIST).unwrap();
    serde_json::from_str::<Setlist>(&text).unwrap().setlist
}

/// A replay without a memory.
fn replay(log: &str, songs: Vec<Song>) -> Result<Vec<Line>, String> {
    events::replay(log, songs, None)
}

fn action_lines(jsonl: &str) -> Vec<&str> {
    (jsonl.lines())
        .filter(|l| l.contains(r#""type":"action""#))
        .collect()
}

fn song_a(slide: usize) -> Act {
    Act::Goto {
        song: 0,
        slide,
        global: slide,
        title: "Song A".into(),
    }
}

#[test]
fn every_event_type_serialises_as_documented_and_round_trips() {
    let start = json!({ "mode": "file", "config": SmartConfig::default() });
    let cases = [
        (
            Line::new(1200, Kind::Action(song_a(1))),
            r#"{"v":1,"t":1200,"type":"action","action":"goto","song":0,"slide":1,"global":1,"title":"Song A"}"#,
        ),
        (
            Line::new(5000, Kind::Action(Act::Blank)),
            r#"{"v":1,"t":5000,"type":"action","action":"blank"}"#,
        ),
        (
            Line::new(5200, Kind::Action(Act::Unblank)),
            r#"{"v":1,"t":5200,"type":"action","action":"unblank"}"#,
        ),
        (
            Line::new(
                900,
                Kind::Hypothesis {
                    text: "Iguronu ovivareko, fivase \"jax\" mimeguyu".into(),
                },
            ),
            r#"{"v":1,"t":900,"type":"hypothesis","text":"Iguronu ovivareko, fivase \"jax\" mimeguyu"}"#,
        ),
        (
            Line::new(
                0,
                Kind::Error {
                    message: "presenter: network error".into(),
                },
            ),
            r#"{"v":1,"t":0,"type":"error","message":"presenter: network error"}"#,
        ),
        (
            Line::new(
                400,
                Kind::Status {
                    state: "singing".into(),
                    blank: Some(false),
                    info: None,
                },
            ),
            r#"{"v":1,"t":400,"type":"status","state":"singing","blank":false}"#,
        ),
        (
            Line::new(
                30000,
                status("stop", Some(json!({ "reason": "end_of_audio" }))),
            ),
            r#"{"v":1,"t":30000,"type":"status","state":"stop","info":{"reason":"end_of_audio"}}"#,
        ),
        (
            Line::new(200, Kind::Tick),
            r#"{"v":1,"t":200,"type":"tick"}"#,
        ),
        (
            Line::new(180, Kind::Speech),
            r#"{"v":1,"t":180,"type":"speech"}"#,
        ),
        (
            Line::new(
                3000,
                Kind::Window {
                    text: "Iguronu ovivareko fivase jax".into(),
                    at: None,
                },
            ),
            r#"{"v":1,"t":3000,"type":"window","text":"Iguronu ovivareko fivase jax"}"#,
        ),
        (
            Line::new(
                9000,
                Kind::Window {
                    text: "Iguronu ovivareko, fivase".into(),
                    at: Some(vec![4120, 4120, 8990]),
                },
            ),
            r#"{"v":1,"t":9000,"type":"window","text":"Iguronu ovivareko, fivase","at":[4120,4120,8990]}"#,
        ),
        (
            Line::new(1000, Kind::Trace(Trace::Level(level_sample()))),
            r#"{"v":1,"t":1000,"type":"trace","kind":"level","peak_db":-3.5,"rms_db":-34.0,"floor_db":-60.0,"hum_60":0.25,"hum_180":0.125,"hum_300":0.0625,"hum_420":0.0,"degraded":true,"why":3}"#,
        ),
        (
            Line::new(
                2000,
                Kind::Trace(Trace::Operator(Operator {
                    kind_code: 1,
                    source: 2,
                })),
            ),
            r#"{"v":1,"t":2000,"type":"trace","kind":"operator","kind_code":1,"source":2}"#,
        ),
        (
            Line::new(
                3000,
                Kind::Trace(Trace::Reader(Why {
                    rule: NEXT,
                    right: 4,
                    score: 6.5,
                })),
            ),
            r#"{"v":1,"t":3000,"type":"trace","kind":"reader","rule":1,"right":4,"score":6.5}"#,
        ),
    ];
    for (line, wire) in cases {
        assert_eq!(line.to_json(), wire);
        assert_eq!(serde_json::from_str::<Line>(wire).unwrap(), line, "{wire}");
    }
    // The start line carries a full SmartConfig, and it survives the trip.
    let line = Line::new(0, status("start", Some(start)));
    let back: Line = serde_json::from_str(&line.to_json()).unwrap();
    assert_eq!(back, line);
}

/// Every field set, and exact in binary so the wire text is fixed.
fn level_sample() -> Level {
    Level {
        peak_db: -3.5,
        rms_db: -34.0,
        floor_db: -60.0,
        hum_60: 0.25,
        hum_180: 0.125,
        hum_300: 0.0625,
        hum_420: 0.0,
        degraded: true,
        why: 3,
    }
}

/// One sample per `trace` kind with every field set (point 5); each later kind adds its own.
fn trace_samples() -> Vec<Line> {
    vec![
        Line::new(1000, Kind::Trace(Trace::Level(level_sample()))),
        Line::new(
            2000,
            Kind::Trace(Trace::Operator(Operator {
                kind_code: 1,
                source: 2,
            })),
        ),
        Line::new(
            3000,
            Kind::Trace(Trace::Reader(Why {
                rule: NEXT,
                right: 4,
                score: 6.6,
            })),
        ),
    ]
}

/// Whether a JSON value holds a string anywhere inside it.
fn has_text(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::String(_) => true,
        serde_json::Value::Array(items) => items.iter().any(has_text),
        serde_json::Value::Object(fields) => fields.values().any(has_text),
        _ => false,
    }
}

/// True when the only string values on the line, at any depth, are the top-level `type` and `kind`.
fn numbers_only(wire: &serde_json::Value) -> bool {
    (wire.as_object().unwrap().iter()).all(|(k, v)| k == "type" || k == "kind" || !has_text(v))
}

#[test]
fn a_trace_line_carries_numbers_only() {
    for line in trace_samples() {
        let wire = serde_json::from_str(&line.to_json()).unwrap();
        assert!(numbers_only(&wire), "{}", line.to_json());
        assert!(!line.on_stdout(), "a trace line is session log only");
    }
    // The walk can fail: text at the top level, or inside an array or an object, is caught.
    for wire in [
        json!({"type": "trace", "kind": "level", "x": "a"}),
        json!({"type": "trace", "kind": "level", "x": [1, "a"]}),
        json!({"type": "trace", "kind": "level", "x": {"y": "a"}}),
    ] {
        assert!(!numbers_only(&wire), "{wire}");
    }
}

#[test]
fn only_tick_speech_and_window_stay_out_of_stdout() {
    assert!(!Line::new(0, Kind::Tick).on_stdout());
    assert!(!Line::new(0, Kind::Speech).on_stdout());
    let text = "iguronu ovivareko".to_string();
    assert!(!Line::new(0, Kind::Window { text, at: None }).on_stdout());
    assert!(Line::new(0, Kind::Action(Act::Blank)).on_stdout());
    assert!(Line::new(0, status("start", None)).on_stdout());
    let text = "x".to_string();
    assert!(Line::new(0, Kind::Hypothesis { text }).on_stdout());
}

#[test]
fn a_conductor_action_maps_to_the_wire_without_slide_text_and_noop_is_dropped() {
    assert_eq!(Act::from_action(&Action::Noop), None);
    assert_eq!(Act::from_action(&Action::Blank), Some(Act::Blank));
    let goto = Action::Goto {
        song_index: 2,
        slide_in_song: 1,
        global_index: 9,
        slide_text: "Volufuv upeyajo (volufuv upeyajo)".into(),
        next_slide_text: None,
        song_title: "Song C with a Chorus".into(),
    };
    let act = Act::from_action(&goto).unwrap();
    let wire = Line::new(0, Kind::Action(act)).to_json();
    assert_eq!(
        wire,
        r#"{"v":1,"t":0,"type":"action","action":"goto","song":2,"slide":1,"global":9,"title":"Song C with a Chorus"}"#
    );
}

#[test]
fn the_recorder_keeps_the_last_speech_before_each_tick_or_transcript() {
    let base = Instant::now();
    let at = |ms| base + Duration::from_millis(ms);
    let mut r = Recorder::new(base);
    let mut out = Vec::new();
    let events = [
        (100, Event::Input(Input::Speech)),
        (150, Event::Input(Input::Speech)),
        (200, Event::Input(Input::Tick)),
        (200, Event::Action(Action::Noop, Some(13))),
        (300, Event::Input(Input::Tick)),
        (350, Event::Input(Input::Speech)),
        (400, Event::Input(Input::Heard("iguronu ovivareko".into()))),
        (400, Event::Action(Action::Blank, Some(13))),
        (400, Event::State(MachineState::BlankHold, true)),
        (450, Event::Error("whisper failed".into())),
    ];
    for (ms, event) in events {
        out.extend(r.lines(at(ms), &event));
    }
    let wire: Vec<String> = out.iter().map(Line::to_json).collect();
    assert_eq!(
        wire,
        [
            r#"{"v":1,"t":150,"type":"speech"}"#,
            r#"{"v":1,"t":200,"type":"tick"}"#,
            r#"{"v":1,"t":300,"type":"tick"}"#,
            r#"{"v":1,"t":350,"type":"speech"}"#,
            r#"{"v":1,"t":400,"type":"hypothesis","text":"iguronu ovivareko"}"#,
            r#"{"v":1,"t":400,"type":"action","action":"blank"}"#,
            r#"{"v":1,"t":400,"type":"status","state":"blank_hold","blank":true}"#,
            r#"{"v":1,"t":450,"type":"error","message":"whisper failed"}"#,
        ]
    );
    assert_eq!(r.last_t, 450);
}

/// With `--realtime` a hop's lines are timed after its
/// inference, later than the speech heard before it (a window at 7,096 ms,
/// then speech at 1,987 ms). The pending speech is written before a window or
/// an error line too, so `t` never goes back in the session log.
#[test]
fn the_session_log_t_never_goes_back_across_a_window_or_error_line() {
    let base = Instant::now();
    let at = |ms| base + Duration::from_millis(ms);
    let mut r = Recorder::new(base);
    let window = ["iguronu", "ovivareko", "fivase", "jax"].map(|w| listen::Heard {
        text: w.into(),
        at: 1900,
    });
    let events = [
        (1987, Event::Input(Input::Speech)),
        (7096, Event::Input(Input::Window(window.into()))),
        (
            7096,
            Event::Input(Input::Heard("iguronu ovivareko fivase jax".into())),
        ),
        (7096, Event::Action(Action::Noop, Some(13))),
        (7150, Event::Input(Input::Speech)),
        (9000, Event::Error("whisper failed".into())),
        (9000, Event::Input(Input::Tick)),
    ];
    let mut lines = Vec::new();
    for (ms, event) in events {
        lines.extend(r.lines(at(ms), &event));
    }
    let t: Vec<u64> = lines.iter().map(|l| l.t).collect();
    assert_eq!(t, [1987, 7096, 7096, 7150, 9000, 9000]);
    assert!(matches!(lines[0].kind, Kind::Speech), "{lines:?}");
    assert!(matches!(lines[3].kind, Kind::Speech), "{lines:?}");
}

#[test]
fn replay_reproduces_the_recorded_actions_byte_for_byte() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    let recorded = action_lines(&log);
    assert!(recorded.len() >= 2, "the fixture must contain actions");
    let replayed: Vec<String> = (replay(&log, songs()).unwrap().iter())
        .map(Line::to_json)
        .filter(|l| l.contains(r#""type":"action""#))
        .collect();
    assert_eq!(replayed, recorded);
    // A live session log: window lines, and t never goes back.
    let t: Vec<u64> = (log.lines())
        .map(|l| serde_json::from_str::<Line>(l).unwrap().t)
        .collect();
    assert!(t.windows(2).all(|w| w[0] <= w[1]), "{t:?}");
    assert!(log.contains(r#""type":"window""#));
}

/// The live run's outputs: action lines and conductor status lines.
fn outputs(line: &&str) -> bool {
    line.contains(r#""type":"action""#) || line.contains(r#""blank":"#)
}

#[test]
fn replay_recomputes_the_actions_instead_of_copying_them() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    // Leave only the inputs: no action and no conductor status line.
    let inputs: String = (log.lines())
        .filter(|l| !outputs(l))
        .map(|l| format!("{l}\n"))
        .collect();
    let replayed: Vec<String> = (replay(&inputs, songs()).unwrap().iter())
        .map(Line::to_json)
        .collect();
    let again: Vec<&str> = replayed
        .iter()
        .map(String::as_str)
        .filter(outputs)
        .collect();
    let live: Vec<&str> = log.lines().filter(outputs).collect();
    assert_eq!(again, live);
}

#[test]
fn a_changed_transcript_changes_the_replayed_actions() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    // Every transcript becomes a line of prayer: no slide may be shown.
    // (The prayer is made up, with the set's small words in it.)
    let prayed: String = (log.lines())
        .map(|l| {
            let mut line: Line = serde_json::from_str(l).unwrap();
            if let Kind::Hypothesis { text } = &mut line.kind {
                *text = "Peguda ixe sotamir lufeko ove jadimub iji rekopag uza mofidel ziz".into();
            }
            format!("{}\n", line.to_json())
        })
        .collect();
    let shows_a_slide = |log: &str| {
        (replay(log, songs()).unwrap().iter())
            .any(|l| matches!(l.kind, Kind::Action(Act::Goto { .. })))
    };
    assert!(!shows_a_slide(&prayed));
    // It is the bars that hold it back: with these two down, a slide shows.
    let low = prayed
        .replace(r#""min_start_match":85.0"#, r#""min_start_match":40.0"#)
        .replace(
            r#""song_confidence_floor":0.6"#,
            r#""song_confidence_floor":0.0"#,
        );
    assert!(shows_a_slide(&low));
}

#[test]
fn replay_refuses_a_session_recorded_with_another_setlist() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    let mut other = songs();
    other[0].slides[0].text.push_str(" (edited)");
    let err = replay(&log, other).unwrap_err();
    assert!(err.contains("different setlist"), "{err}");
    assert!(replay("", songs()).is_err());
    let no_start = r#"{"v":1,"t":200,"type":"tick"}"#;
    assert!(replay(no_start, songs()).unwrap_err().contains("start"));
}

#[test]
fn replay_names_the_line_of_a_cut_off_or_wrong_version_line() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    let lines: Vec<&str> = log.lines().collect();
    let n = lines.len();
    // A crash can leave a partial last line.
    let cut = log.trim_end();
    let err = replay(&cut[..cut.len() - 5], songs()).unwrap_err();
    assert!(err.starts_with(&format!("session line {n}: ")), "{err}");
    // A future v2 log is refused, not misread.
    let mut v2 = lines.clone();
    let third = lines[2].replacen(r#""v":1"#, r#""v":2"#, 1);
    v2[2] = &third;
    let err = replay(&v2.join("\n"), songs()).unwrap_err();
    assert_eq!(err, "session line 3: v 2 is not 1");
}

#[test]
fn the_fingerprint_names_the_setlist_and_changes_with_any_text() {
    let fp = fingerprint(&songs());
    assert_eq!(fp["songs"], 3);
    assert_eq!(fp["slides"], 13);
    let mut other = songs();
    other[2].title.push('!');
    assert_ne!(fingerprint(&other), fp);
}

#[test]
fn session_logs_expire_after_fourteen_days_and_nothing_else_is_touched() {
    let today = Date::from_calendar_date(2026, Month::November, 30).unwrap();
    assert!(
        !expired("session-20261116-0930.jsonl", today),
        "14 days: kept"
    );
    assert!(
        expired("session-20261115-0930.jsonl", today),
        "15 days: deleted"
    );
    assert!(expired("session-20261101-1000-2.jsonl", today));
    assert!(!expired("session-20261130-1000.jsonl", today));
    let new_year = Date::from_calendar_date(2027, Month::January, 5).unwrap();
    assert!(
        !expired("session-20261222-2359.jsonl", new_year),
        "14 days across the year"
    );
    assert!(
        expired("session-20261221-0000.jsonl", new_year),
        "15 days across the year"
    );
    assert!(!expired("session-20261340-1000.jsonl", today), "not a date");
    for other in [
        "session-20261101-1000.txt",
        "voxxa.log",
        "session-notadate.jsonl",
        "Session-20261101-1000.jsonl",
        "my-session-20261101-1000.jsonl",
    ] {
        assert!(!expired(other, today), "{other}");
    }
}

/// Decodes nothing: the VAD gate must keep it from ever being asked.
struct Silent;

impl Decode for Silent {
    fn decode(&mut self, _: &[f32], _: Option<&str>) -> anyhow::Result<Vec<Word>> {
        panic!("silence was decoded")
    }
}

/// The shared loop at file speed: time is audio time, whatever the speed.
#[test]
fn the_shared_loop_ticks_every_200_ms_of_audio_on_a_sample_clock() {
    let (tx, rx) = mpsc::channel();
    for _ in 0..10 {
        tx.send(vec![0.0f32; 1600]).unwrap(); // 1 s of silence in 100 ms chunks
    }
    drop(tx);
    let base = Instant::now();
    let clock = |samples: u64| base + Duration::from_millis(samples / 16);
    let conductor = Mutex::new(Some(Conductor::new(songs(), SmartConfig::default())));
    let vad = Mutex::new(VadEngine::new());
    let mut ticks = Vec::new();
    let mut other = 0;
    let sink = |now: Instant, event: Event| match event {
        Event::Input(Input::Tick) => ticks.push(now.duration_since(base).as_millis()),
        Event::Action(Action::Noop, Some(13)) | Event::Mic(_) => {}
        _ => other += 1,
    };
    let run = AtomicBool::new(true);
    let silent = &mut Rolling::new(Silent);
    let ended = listen::run(rx, &run, &vad, None, &conductor, silent, clock, sink);
    assert!(
        ended,
        "the end of the audio is reported as the channel closing"
    );
    assert_eq!(ticks, [200, 400, 600, 800, 1000]);
    assert_eq!(other, 0, "silence starts nothing");

    // A loop that was held up for a second (a slow transcript) ticks once
    // when it gets going again, not five times to catch up.
    let (tx, rx) = mpsc::channel();
    tx.send(vec![0.0f32; 16000]).unwrap();
    for _ in 0..5 {
        tx.send(vec![0.0f32; 16]).unwrap(); // 1 ms each
    }
    drop(tx);
    let mut ticks = Vec::new();
    let sink = |now: Instant, event: Event| {
        if let Event::Input(Input::Tick) = event {
            ticks.push(now.duration_since(base).as_millis());
        }
    };
    let conductor = Mutex::new(Some(Conductor::new(songs(), SmartConfig::default())));
    let silent = &mut Rolling::new(Silent);
    listen::run(rx, &run, &vad, None, &conductor, silent, clock, sink);
    assert_eq!(ticks, [1000]);

    // A stopped session returns at once and reports a stop, not a loss.
    let (_tx, rx) = mpsc::channel();
    let stopped = AtomicBool::new(false);
    let silent = &mut Rolling::new(Silent);
    let ended = listen::run(
        rx,
        &stopped,
        &vad,
        None,
        &conductor,
        silent,
        clock,
        |_, _| {},
    );
    assert!(!ended);
}

/// The GUI's Stop clears the session's run flag and then stops capture,
/// which closes the channel. A loop that is waiting for audio when that
/// happens sees the channel close with the flag clear: a stop, reported as
/// listening-stopped {disconnected: false}, not a device loss.
#[test]
fn a_stop_that_closes_the_channel_mid_loop_is_not_a_device_loss() {
    let (tx, rx) = mpsc::channel();
    for _ in 0..10 {
        tx.send(vec![0.0f32; 1600]).unwrap();
    }
    drop(tx);
    let run = AtomicBool::new(true);
    let base = Instant::now();
    let mut heard = 0;
    // The operator presses Stop once the last chunk has been taken in.
    let clock = |samples: u64| {
        heard = samples;
        if samples == 16000 {
            run.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        base + Duration::from_millis(samples / 16)
    };
    let conductor = Mutex::new(Some(Conductor::new(songs(), SmartConfig::default())));
    let vad = Mutex::new(VadEngine::new());
    let silent = &mut Rolling::new(Silent);
    let lost = listen::run(rx, &run, &vad, None, &conductor, silent, clock, |_, _| {});
    assert_eq!(heard, 16000, "the stop came after the audio, mid-loop");
    assert!(!lost, "a stop was reported as a device loss");
}

/// A prayer written for voxxa, read by a computer voice, 16 kHz mono
/// 16-bit PCM, 15.3 s. Real speech for the real VAD; what was said is
/// scripted, so no Whisper model is needed.
const SPEECH_WAV: &str = "tests/fixtures/voxxad/prayer-second-voice.wav";

fn wav_16k_mono(path: &str) -> Vec<f32> {
    let bytes = std::fs::read(path).unwrap();
    assert_eq!((&bytes[..4], &bytes[8..12]), (&b"RIFF"[..], &b"WAVE"[..]));
    let (mut at, mut fmt, mut data) = (12, None, None);
    while at + 8 <= bytes.len() {
        let len = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        let body = &bytes[at + 8..(at + 8 + len).min(bytes.len())];
        match &bytes[at..at + 4] {
            b"fmt " => fmt = Some(body),
            b"data" => data = Some(body),
            _ => {}
        }
        at += 8 + len + (len & 1);
    }
    let fmt = fmt.unwrap();
    // PCM, one channel, 16000 Hz, 16 bits.
    assert_eq!(&fmt[..8], &[1, 0, 1, 0, 0x80, 0x3e, 0, 0]);
    assert_eq!(fmt[14], 16);
    (data.unwrap().as_chunks::<2>().0.iter())
        .map(|&b| f32::from(i16::from_le_bytes(b)) / 32768.0)
        .collect()
}

fn quiet(secs: usize) -> Vec<f32> {
    vec![0.0f32; 16000 * secs]
}

/// 1 s of silence, the verse, 2 s of silence, the verse again, 12 s of
/// silence: long enough for inter-verse silence and the blank after it.
fn service() -> Vec<f32> {
    let verse = wav_16k_mono(SPEECH_WAV);
    [quiet(1), verse.clone(), quiet(2), verse, quiet(12)].concat()
}

/// What one `listen::run` over some audio produced.
struct Heard {
    /// Every event but mic levels, in order, with its audio time in ms.
    events: Vec<(u64, Event)>,
    /// The session log `voxxad` would write for this run.
    log: String,
    /// The length of each window the decoder was given.
    windows: Vec<usize>,
    /// Every sample the recogniser was fed, in order.
    fed: Vec<f32>,
    lost: bool,
}

/// A decoder told the number (0, 1, ...) of the window it is given; it
/// hears the answer's words 0.3 s apart from the window's start.
struct Numbered<F> {
    answer: F,
    windows: Vec<usize>,
}

impl<F: FnMut(usize) -> anyhow::Result<String>> Decode for Numbered<F> {
    fn decode(&mut self, window: &[f32], _: Option<&str>) -> anyhow::Result<Vec<Word>> {
        self.windows.push(window.len());
        let text = (self.answer)(self.windows.len() - 1)?;
        Ok((text.split_whitespace().enumerate())
            .map(|(i, w)| (w.to_string(), i as f32 * 0.3, 0.9))
            .collect())
    }
}

/// Wraps a recogniser and keeps everything it is fed.
struct Spy<'a, R> {
    inner: R,
    fed: &'a mut Vec<f32>,
}

impl<R: Recognizer> Recognizer for Spy<'_, R> {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        self.fed.extend_from_slice(pcm16k);
        self.inner.feed(pcm16k)
    }
    fn bias(&mut self, text: &str) {
        self.inner.bias(text)
    }
    fn hop(&self) -> Duration {
        self.inner.hop()
    }
    fn gate(&mut self, open: bool) {
        self.inner.gate(open)
    }
}

/// Run the shared loop at file speed over `audio`; the fake recogniser
/// answers with `texts` in turn, then with nothing. `operator` sees each
/// event before it is recorded and may act on the conductor, as the GUI's
/// Blank button does.
fn listen_to(
    audio: &[f32],
    texts: &[String],
    operator: impl FnMut(&Mutex<Option<Conductor>>, &Event),
) -> Heard {
    let mut texts = texts.iter();
    let recognise = |_| Ok(texts.next().cloned().unwrap_or_default());
    listen_with(songs(), audio, recognise, operator)
}

/// `listen_to` with any setlist and any answer for window n.
fn listen_with(
    setlist: Vec<Song>,
    audio: &[f32],
    answer: impl FnMut(usize) -> anyhow::Result<String>,
    operator: impl FnMut(&Mutex<Option<Conductor>>, &Event),
) -> Heard {
    let numbered = Numbered {
        answer,
        windows: Vec::new(),
    };
    let mut fed = Vec::new();
    let mut spy = Spy {
        inner: Rolling::new(numbered),
        fed: &mut fed,
    };
    let (events, log, lost) = listen_with_recognizer(setlist, audio, &mut spy, operator);
    let windows = spy.inner.decoder().windows.clone();
    Heard {
        events,
        log,
        windows,
        fed,
        lost,
    }
}

type Run = (Vec<(u64, Event)>, String, bool);

fn listen_with_recognizer(
    setlist: Vec<Song>,
    audio: &[f32],
    recognizer: &mut impl Recognizer,
    operator: impl FnMut(&Mutex<Option<Conductor>>, &Event),
) -> Run {
    let plain = (SmartConfig::default(), None);
    listen_configured(plain, setlist, audio, recognizer, operator)
}

/// The time, past that of every file that is made up to now.
fn soon() -> u64 {
    let since = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    since.as_millis() as u64 + 1
}

/// Learn from this log, as `voxxa-eval learn` does.
fn learn(log: &str, set: &[Song], folder: &Path, day: &str) {
    let (start, windows, _) = windows(log, set).unwrap();
    let mut learner = Learner::new(set, &start, day, Store::new(folder.into())).unwrap();
    for (t, text) in windows {
        learner.window(t, &text);
    }
    learner.end().unwrap();
}

/// With this config and the memory in this folder, as `voxxad` runs them.
fn listen_configured(
    (config, folder): (SmartConfig, Option<&str>),
    setlist: Vec<Song>,
    audio: &[f32],
    recognizer: &mut impl Recognizer,
    mut operator: impl FnMut(&Mutex<Option<Conductor>>, &Event),
) -> Run {
    let (tx, rx) = mpsc::channel();
    for chunk in audio.chunks(1600) {
        tx.send(chunk.to_vec()).unwrap();
    }
    drop(tx);
    let base = Instant::now();
    let clock = |samples: u64| base + Duration::from_millis(samples / 16);
    let (known, mark, _) = memory(folder.map(Path::new), &setlist, soon());
    let start = json!({ "config": config, "setlist": fingerprint(&setlist), "framework": mark });
    let conductor = Mutex::new(Some(events::conductor(setlist, config, known)));
    let vad = Mutex::new(VadEngine::new());
    let mut log = format!("{}\n", Line::new(0, status("start", Some(start))).to_json());
    let (mut recorder, mut events) = (Recorder::new(base), Vec::new());
    let sink = |now: Instant, event: Event| {
        if matches!(event, Event::Mic(_)) {
            return;
        }
        operator(&conductor, &event);
        for line in recorder.lines(now, &event) {
            log.push_str(&line.to_json());
            log.push('\n');
        }
        events.push((now.duration_since(base).as_millis() as u64, event));
    };
    let run = AtomicBool::new(true);
    let lost = listen::run(rx, &run, &vad, None, &conductor, recognizer, clock, sink);
    (events, log, lost)
}

/// The lines of Song A, slide by slide: what the fake recogniser hears.
fn verses() -> Vec<String> {
    songs()[0].slides.iter().map(|s| s.text.clone()).collect()
}

/// Audio times (ms) of the chunks the VAD calls speech, worked out from
/// the VAD alone: the end of each such 100 ms chunk.
fn vad_speech_ms(audio: &[f32]) -> Vec<u64> {
    let mut vad = VadEngine::new();
    (audio.chunks(1600).enumerate())
        .filter_map(|(i, chunk)| {
            vad.process(chunk);
            vad.is_in_speech().then_some((i as u64 + 1) * 100)
        })
        .collect()
}

/// The hop times the gate opens for: every multiple of `hop_ms` with VAD speech
/// in the 5 s before it (it was one second). They do not follow the hop.
fn hops_with_speech(audio: &[f32], hop_ms: u64) -> Vec<u64> {
    let speech = vad_speech_ms(audio);
    (1..=audio.len() as u64 / (16 * hop_ms))
        .map(|n| n * hop_ms)
        .filter(|&t| speech.iter().any(|&at| at <= t && t - at < 5000))
        .collect()
}

#[test]
fn the_shared_loop_on_real_speech_agrees_with_a_replay_of_its_inputs() {
    let audio = service();
    // The first hop hears verse 1, the next nothing, the third verse 2.
    let v = verses();
    let heard = listen_to(
        &audio,
        &[v[0].clone(), String::new(), v[1].clone()],
        |_, _| {},
    );
    assert!(heard.lost, "the end of the audio closes the channel");

    // VAD speech reaches the sink.
    let speech = (heard.events.iter())
        .filter(|(_, e)| matches!(e, Event::Input(Input::Speech)))
        .count();
    assert!(speech > 20, "{speech} speech inputs");

    // The recogniser is asked at every whole second of audio with speech in
    // the 5 s before it, and only then (a longer silence is never decoded),
    // over the last 5 s of audio or all of it if there is less.
    let hops = hops_with_speech(&audio, 1000);
    assert!(hops.len() >= 15, "{hops:?}");
    let windows: Vec<usize> = (hops.iter())
        .map(|&t| (t as usize * 16).min(80000))
        .collect();
    assert_eq!(heard.windows, windows);
    // Every sample is fed once, in order: overlap stays inside the window.
    assert!(
        heard.fed == audio,
        "{} of {} samples fed",
        heard.fed.len(),
        audio.len()
    );

    // A hypothesis is timed at the end of its hop's audio; a hop that hears
    // nothing gives none.
    let heard_at: Vec<u64> = (heard.events.iter())
        .filter(|(_, e)| matches!(e, Event::Input(Input::Heard(_))))
        .map(|(t, _)| *t)
        .collect();
    assert_eq!(heard_at, [hops[0], hops[2]]);

    // Each transcript is reported, then its song detection, then the
    // conductor's action: the GUI shows the detection before the slide.
    let mut transcripts = 0;
    for (i, (_, e)) in heard.events.iter().enumerate() {
        if let Event::Input(Input::Heard(_)) = e {
            transcripts += 1;
            let next: Vec<_> = heard.events[i + 1..i + 3].iter().map(|(_, e)| e).collect();
            assert!(
                matches!(next[..], [Event::Detection(_), Event::Action(..)]),
                "transcript {transcripts}"
            );
        }
    }
    assert_eq!(transcripts, 2);

    // The live outputs (actions and conductor states) are what replay
    // computes from the recorded inputs alone ...
    let live: Vec<&str> = heard.log.lines().filter(outputs).collect();
    let inputs: String = (heard.log.lines())
        .filter(|l| !outputs(l))
        .map(|l| format!("{l}\n"))
        .collect();
    let again = |inputs: &str| -> Vec<String> {
        (replay(inputs, songs()).unwrap().iter())
            .map(Line::to_json)
            .filter(|l| outputs(&l.as_str()))
            .collect()
    };
    assert_eq!(again(&inputs), live);
    // Replay also returns the hypotheses, as recorded.
    let hypotheses = |lines: Vec<String>| -> Vec<String> {
        (lines.into_iter())
            .filter(|l| l.contains(r#""type":"hypothesis""#))
            .collect()
    };
    let replayed = replay(&inputs, songs()).unwrap();
    let recorded = heard.log.lines().map(String::from).collect();
    assert_eq!(
        hypotheses(replayed.iter().map(Line::to_json).collect()),
        hypotheses(recorded)
    );
    for want in [
        r#""action":"goto","song":0,"slide":0,"#,
        r#""action":"goto","song":0,"slide":1,"#,
        r#""action":"blank""#,
        r#""state":"singing","blank":false"#,
        r#""state":"inter_verse_silence","blank":false"#,
        r#""state":"blank_hold","blank":true"#,
    ] {
        assert!(live.iter().any(|l| l.contains(want)), "{want}: {live:#?}");
    }
    // ... and the speech inputs matter: without them the conductor would
    // fall silent between transcripts.
    let deaf: String = (inputs.lines())
        .filter(|l| !l.contains(r#""type":"speech""#))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(again(&deaf), live);
}

/// The operator's Blank button (`commands::blank_output`) blanks the
/// conductor without changing its state; the GUI learns of it, and of the
/// next lyric match that unblanks, only from the loop's state events.
#[test]
fn a_blank_without_a_state_change_still_reaches_the_gui() {
    let mut blanked_at = None;
    let heard = listen_to(&service(), &verses(), |conductor, event| {
        if let Event::State(MachineState::Singing, false) = event {
            if blanked_at.is_none() {
                let mut c = conductor.blocking_lock();
                c.as_mut().unwrap().notify_external_blank();
                blanked_at = Some(());
            }
        }
    });
    assert!(blanked_at.is_some(), "the song never started");
    let states: Vec<(u64, MachineState, bool)> = (heard.events.iter())
        .filter_map(|(t, e)| match e {
            Event::State(s, b) => Some((*t, *s, *b)),
            _ => None,
        })
        .collect();
    // The blank is reported at the next tick, still singing ...
    let (t0, t1) = (states[0].0, states[1].0);
    assert_eq!(
        (states[0].1, states[0].2, states[1].1, states[1].2, t1),
        (
            MachineState::Singing,
            false,
            MachineState::Singing,
            true,
            t0 + 200
        ),
        "{states:?}"
    );
    // ... and the unblank at the first tick after the slide that brought
    // the lyrics back (the tick at the hop's own time comes after it).
    let goto = (heard.events.iter())
        .position(|(_, e)| matches!(e, Event::Action(Action::Goto { .. }, _)))
        .and_then(|first| {
            (heard.events.iter().enumerate().skip(first + 1))
                .find(|(_, (_, e))| matches!(e, Event::Action(Action::Goto { .. }, _)))
        })
        .map(|(i, (t, _))| (i, *t))
        .unwrap();
    let after = (heard.events[goto.0..].iter())
        .find_map(|(t, e)| match e {
            Event::State(s, b) => Some((*t, *s, *b)),
            _ => None,
        })
        .unwrap();
    assert_eq!(after.1, MachineState::Singing, "{states:?}");
    assert!(
        !after.2 && after.0 - goto.1 < 200,
        "{after:?} after {goto:?}"
    );
}

/// The set and three more songs that nobody sings: six candidates.
fn six_songs() -> Vec<Song> {
    let mut six = songs();
    for n in 4..=6 {
        let text = format!("filler number {n} is a slide that nobody in this test sings");
        let slides = json!([{ "id": 9 + n, "text": text }]);
        let song = json!({ "title": format!("Filler {n}"), "slides": slides });
        six.push(serde_json::from_value(song).unwrap());
    }
    six
}

/// Whisper fails on one window and hears nothing in another. The GUI gets
/// one error and nothing at all for the empty window (no transcription
/// event, no repeat of the old song detection); the loop goes on to the
/// next hop. The recogniser is still fed every sample once, in order: a
/// failed hop does not hold audio back or hand it over again.
#[test]
fn a_failed_or_empty_hop_tells_the_gui_one_error_or_nothing_and_the_loop_goes_on() {
    // The service with a third verse: enough speech for many hops.
    let audio = [service(), wav_16k_mono(SPEECH_WAV)].concat();
    let verses = verses();
    // Window 0 fails, window 2 is empty, the others hear the verses in turn.
    let text = |n: usize| match n {
        0 | 2 => None,
        1 => verses.first(),
        n => verses.get(n - 2),
    };
    let recognise = |n: usize| match n {
        0 => Err(anyhow::anyhow!("whisper failed")),
        n => Ok(text(n).cloned().unwrap_or_default()),
    };
    let heard = listen_with(six_songs(), &audio, recognise, |_, _| {});
    assert!(heard.windows.len() >= 6, "{:?}", heard.windows);
    assert!(heard.fed == audio, "{} of {}", heard.fed.len(), audio.len());

    // What the GUI is told after each hop, in order.
    let mut told = Vec::new();
    for (_, e) in &heard.events {
        match e {
            Event::Error(m) => told.push(format!("error {m}")),
            Event::Input(Input::Heard(text)) => told.push(format!("heard {text}")),
            Event::Detection(rows) => told.push(format!("detection {}", rows.len())),
            _ => {}
        }
    }
    let mut want = vec!["error whisper failed".to_string()];
    for text in (1..heard.windows.len()).filter_map(text) {
        let words: Vec<&str> = text.split_whitespace().collect();
        want.extend([format!("heard {}", words.join(" ")), "detection 5".into()]);
    }
    assert_eq!(told, want);
    let error = r#""type":"error","message":"whisper failed""#;
    assert!(heard.log.contains(error), "{}", heard.log);
    assert!(!heard.log.contains(r#""text":"""#), "{}", heard.log);

    // The loop went on: the slide follows the later transcripts.
    let shown: Vec<usize> = (heard.events.iter())
        .filter_map(|(_, e)| match e {
            Event::Action(Action::Goto { slide_in_song, .. }, _) => Some(*slide_in_song),
            _ => None,
        })
        .collect();
    assert!(shown.len() >= 2 && shown[0] == 0, "{shown:?}");
}

/// Hears the words of a script that fall inside each window, as Whisper on
/// overlapping windows would: a word at stream time `t` is heard by every
/// window that holds `t`. The script's own clock is the samples fed.
struct Scripted {
    words: Vec<(String, f32)>,
    fed: std::rc::Rc<std::cell::Cell<u64>>,
}

impl Decode for Scripted {
    fn decode(&mut self, window: &[f32], _: Option<&str>) -> anyhow::Result<Vec<Word>> {
        let end = self.fed.get() as f32 / 16000.0;
        let start = end - window.len() as f32 / 16000.0;
        Ok((self.words.iter())
            .filter(|(_, t)| *t >= start && *t < end)
            .map(|(w, t)| (w.clone(), t - start, 0.9))
            .collect())
    }
}

/// [`Scripted`], but the word its window's end cuts is misheard, as Whisper does. A word lasts
/// `lasts` seconds.
struct Cut {
    script: Scripted,
    lasts: f32,
}

impl Decode for Cut {
    fn decode(&mut self, window: &[f32], prompt: Option<&str>) -> anyhow::Result<Vec<Word>> {
        let mut words = self.script.decode(window, prompt)?;
        let end = window.len() as f32 / 16000.0;
        if let Some(word) = words.last_mut().filter(|w| w.1 + self.lasts > end) {
            word.0 = word.0.chars().take(2).collect();
        }
        Ok(words)
    }
}

/// [`Scripted`], but a window's first word is timed at the window's start, as Whisper does when quiet
/// comes before it.
struct Early(Scripted);

impl Decode for Early {
    fn decode(&mut self, window: &[f32], prompt: Option<&str>) -> anyhow::Result<Vec<Word>> {
        let mut words = self.0.decode(window, prompt)?;
        if let Some(word) = words.first_mut() {
            word.1 = word.1.min(0.1);
        }
        Ok(words)
    }
}

/// [`Scripted`], but the graphics card fails in window `fails` (from 0) and is back in window `back`.
/// Nothing is heard between them, as in a pass that takes seconds and the windows it held up.
struct Fails {
    script: Scripted,
    fails: usize,
    back: usize,
    windows: usize,
}

impl Decode for Fails {
    fn decode(&mut self, window: &[f32], prompt: Option<&str>) -> anyhow::Result<Vec<Word>> {
        self.windows += 1;
        if (self.fails..self.back).contains(&(self.windows - 1)) {
            return Ok(Vec::new());
        }
        self.script.decode(window, prompt)
    }
    fn changed(&mut self) -> Option<Change> {
        let at = self.windows - 1;
        let gone = (at == self.fails).then_some((1, 1, 6120, 0));
        let (action, reason_code, value, model) =
            gone.or((at == self.back).then_some((0, 0, 4450, 1)))?;
        Some(Change {
            action,
            reason_code,
            value,
            model,
            pass_ms: None,
        })
    }
}

/// The shared loop over `audio` with a card that fails.
fn listen_with_a_fault(audio: &[f32], words: Vec<(String, f32)>, fails: usize, back: usize) -> Run {
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let decode = Fails {
        script: Scripted {
            words,
            fed: fed.clone(),
        },
        fails,
        back,
        windows: 0,
    };
    let inner = Rolling::new(decode);
    let mut recognizer = Clocked { inner, fed };
    let run = listen_with_recognizer(songs(), audio, &mut recognizer, |_, _| {});
    // Nothing of the file is passed over, for somebody always listens.
    let windows = recognizer.inner.decoder().windows;
    assert_eq!(windows, hops_with_speech(audio, 1000).len());
    run
}

/// The line that was sung before the fault is sung again after it. The first windows of the new listener
/// begin with it, and it is no repeat of what was heard.
#[test]
fn a_line_sung_again_after_a_fault_is_heard_again() {
    let line = "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog";
    let mut words = spread(line, 1.0, 6.0);
    words.extend(spread(line, 8.0, 13.0));
    let audio = [quiet(1), speech(14.0)].concat();
    // At 6 s two words wait for more. The pass at 7 s fails, and the next words come at 12 s.
    let (events, _, _) = listen_with_a_fault(&audio, words, 5, 10);
    let after = events.iter().find_map(|(t, event)| match event {
        Event::Input(Input::Heard(text)) if *t > 6000 => Some((*t, text.as_str())),
        _ => None,
    });
    let again = "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu";
    assert_eq!(after, Some((12_000, again)), "and no word from before");
}

/// Somebody talks after the song, and the card fails. The slide is not emptied by what the clocks counted
/// before; the log has a line for each change, and a replay starts the clocks at the same places.
#[test]
fn a_session_with_a_fault_is_logged_in_numbers_and_replays_the_same() {
    let pray = "Peguda ixe sotamir lufeko ove jadimub. Rekopag, uza mofidel ziz kutabom daroliv \
                ove tolem hufadi gurobik iji sedo pokil.";
    let mut words = spread(&verses()[0], 1.5, 9.0);
    words.extend(spread(pray, 10.0, 14.5));
    let audio = [quiet(1), speech(20.0), quiet(12)].concat();
    let plain = Scripted {
        words: words.clone(),
        fed: Default::default(),
    };
    let mut recognizer = Clocked {
        fed: plain.fed.clone(),
        inner: Rolling::new(plain),
    };
    let (events, _, _) = listen_with_recognizer(songs(), &audio, &mut recognizer, |_, _| {});
    let talked = actions_of(&events)[1].clone();
    assert!(talked.1 == "blank" && talked.0 < 20_000, "{talked:?}");

    let (events, log, _) = listen_with_a_fault(&audio, words, 13, 18);
    let actions = actions_of(&events);
    let names: Vec<&str> = actions.iter().map(|(_, a)| a.as_str()).collect();
    assert_eq!(names, ["goto 0/0", "blank"], "{actions:?}");
    assert!(actions[1].0 > 21_000, "only the silence: {actions:?}");
    let lines: Vec<&str> = (log.lines().filter(|l| l.contains("listener"))).collect();
    let line = |t: u64, rest: &str| {
        format!(r#"{{"v":1,"t":{t},"type":"trace","kind":"listener",{rest}}}"#)
    };
    assert_eq!(
        lines,
        [
            line(
                15_000,
                r#""action":1,"reason_code":1,"value":6120,"model":0"#
            ),
            line(
                20_000,
                r#""action":0,"reason_code":0,"value":4450,"model":1"#
            ),
        ]
    );
    replay_agrees(&log, songs());
}

/// Counts the samples fed before handing them on, for [`Scripted`].
struct Clocked<R> {
    inner: R,
    fed: std::rc::Rc<std::cell::Cell<u64>>,
}

impl<R: Recognizer> Recognizer for Clocked<R> {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        self.fed.set(self.fed.get() + pcm16k.len() as u64);
        self.inner.feed(pcm16k)
    }
    fn changed(&self) -> Option<Change> {
        self.inner.changed()
    }
    fn bias(&mut self, text: &str) {
        self.inner.bias(text)
    }
    fn hop(&self) -> Duration {
        self.inner.hop()
    }
    fn gate(&mut self, open: bool) {
        self.inner.gate(open)
    }
}

/// `text`'s words spread evenly over `from..to` seconds.
fn spread(text: &str, from: f32, to: f32) -> Vec<(String, f32)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let step = (to - from) / words.len() as f32;
    (words.iter().enumerate())
        .map(|(i, w)| (w.to_string(), from + i as f32 * step))
        .collect()
}

/// The conductor now hears the last 5 s again every second. On a
/// service of verse 1, verse 2 and a spoken prayer, each slide is shown
/// once, never twice in a row and never out of order, the prayer blanks,
/// and nothing is shown during the prayer.
#[test]
fn overlapping_windows_show_each_slide_once_and_the_prayer_nothing() {
    let verse = wav_16k_mono(SPEECH_WAV);
    let secs = verse.len() as f32 / 16000.0;
    // The VAD hears real speech in all three parts; the script says what
    // was said: verse 1, verse 2, then a prayer.
    let audio = [
        quiet(1),
        verse.clone(),
        quiet(1),
        verse.clone(),
        quiet(3),
        verse,
        quiet(8),
    ]
    .concat();
    let (v1, v2) = (1.0, 2.0 + secs);
    let prayer = 5.0 + 2.0 * secs;
    // (The prayer is made up, with the set's small words in it.)
    let pray = "Peguda ixe sotamir lufeko ove jadimub. Rekopag, uza mofidel ziz kutabom daroliv \
                ove tolem hufadi gurobik iji sedo pokil. Nusab uqu lomidag ziz fesuk.";
    let verses = verses();
    let mut words = spread(&verses[0], v1 + 0.5, v1 + secs - 0.5);
    words.extend(spread(&verses[1], v2 + 0.5, v2 + secs - 0.5));
    words.extend(spread(pray, prayer + 0.5, prayer + secs - 0.5));
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let scripted = Scripted {
        words,
        fed: fed.clone(),
    };
    let mut recognizer = Clocked {
        inner: Rolling::new(scripted),
        fed,
    };
    let (events, log, _) = listen_with_recognizer(songs(), &audio, &mut recognizer, |_, _| {});
    let hypotheses = (events.iter())
        .filter(|(_, e)| matches!(e, Event::Input(Input::Heard(_))))
        .count();
    assert!(
        hypotheses >= 12,
        "{hypotheses} hypotheses: one every 1 to 3 s of speech"
    );

    let actions = actions_of(&events);
    let names: Vec<&str> = actions.iter().map(|(_, a)| a.as_str()).collect();
    assert_eq!(names, ["goto 0/0", "goto 0/1", "blank"], "{actions:?}");
    // Slide 1 comes while verse 2 is heard, the blank during the prayer,
    // and nothing after it.
    let (ms, at) = (|s: f32| (s * 1000.0) as u64, |i: usize| actions[i].0);
    assert!(at(0) < ms(v2), "{actions:?}");
    assert!(at(1) > ms(v2) && at(1) < ms(v2 + secs), "{actions:?}");
    assert!(
        at(2) > ms(prayer) && at(2) < ms(prayer + secs),
        "{actions:?}"
    );
    // Replay of this session agrees.
    replay_agrees(&log, songs());
}

/// The conductor alone. Verse 2, a 2 s pause and a prayer, with the times at which
/// Whisper Tiny gives such text: the prayer's transcripts come at
/// 16, 18, 19 and 20 s, at most 4 s after the first, while the VAD hears
/// it until 22 s. No transcript comes 5 s after the first unmatched one; a
/// tick 5 s after it, with speech going on, blanks.
#[test]
fn a_short_prayer_blanks_on_a_tick_while_it_is_spoken() {
    let mut c = Conductor::new(songs(), SmartConfig::default());
    let t0 = Instant::now();
    let at = |ms: u64| t0 + Duration::from_millis(ms);
    let verse = c.on_transcript(&verses()[1], at(4000));
    assert!(matches!(verse, Action::Goto { .. }), "{verse:?}");
    let prayer = [
        (16000, "delk. Peguda ixe sotamir lufeko ove jadimub."),
        (18000, "Peguda ixe sotamir lufeko ove jadimub."),
        (19000, "Rekopag, uza mofidel ziz kutabom"),
        (20000, "daroliv ove tolem lumotagav."),
    ];
    let mut blanked = None;
    for ms in (4200..=25000).step_by(200) {
        if (4000..11600).contains(&ms) || (14800..22000).contains(&ms) {
            c.on_speech(at(ms));
        }
        let heard = prayer.iter().find(|p| p.0 == ms);
        let action = heard.map_or(Action::Noop, |p| c.on_transcript(p.1, at(ms)));
        if matches!(action, Action::Blank) || matches!(c.tick(at(ms)), Action::Blank) {
            blanked = Some(ms);
            break;
        }
    }
    assert_eq!(blanked, Some(21000));
}

/// After inter-verse silence the slide is still up, so
/// the next line of it sings on without a second goto to the same slide
/// (that would be a re-shown slide on the action lines). After a blank it
/// is shown again.
#[test]
fn singing_on_after_inter_verse_silence_does_not_show_the_slide_again() {
    let mut c = Conductor::new(songs(), SmartConfig::default());
    let t0 = Instant::now();
    let at = |ms: u64| t0 + Duration::from_millis(ms);
    let verse = &verses()[1];
    assert!(matches!(c.on_transcript(verse, at(0)), Action::Goto { .. }));
    c.on_speech(at(0));
    for ms in (200..=3400).step_by(200) {
        assert!(matches!(c.tick(at(ms)), Action::Noop));
    }
    assert_eq!(c.state(), MachineState::InterVerseSilence);
    let again = c.on_transcript(verse, at(3600));
    assert!(matches!(again, Action::Noop), "{again:?}");
    assert_eq!((c.state(), c.is_blank()), (MachineState::Singing, false));
    // After a blank the same words show it again.
    c.on_speech(at(3600));
    let blank = (3800..=12000).step_by(200).map(|ms| c.tick(at(ms)));
    assert!(blank.into_iter().any(|a| matches!(a, Action::Blank)));
    let back = c.on_transcript(verse, at(12200));
    assert!(matches!(back, Action::Goto { .. }), "{back:?}");
}

/// A spoken prayer (written for this test, not a song) read by another computer
/// voice the same way: 7.8 s, about 7 s of speech with a 1 s pause after
/// its first sentence.
const PRAYER_WAV: &str = "tests/fixtures/voxxad/prayer.wav";

/// Verse 2, a 2 s pause and this prayer. The stitched transcripts of the prayer
/// span only 4 s (16000 to 20000 ms), so none comes 5 s after the first unmatched
/// one, and slide 1 must not stay up for the whole prayer; and the first window
/// after the pause still holds the verse's last words, which must not send goto 0/1 again. The
/// script hears verse 2 and the words Whisper made out in the prayer's
/// first 4.5 s; the VAD hears the whole prayer. After a 2 s or a 4 s pause
/// (neither long enough for the silence blank), the prayer blanks while it
/// is spoken, and no slide is shown twice or during the prayer.
#[test]
fn a_short_prayer_after_a_pause_blanks_and_no_slide_is_shown_twice() {
    let (verse, prayer) = (speech(10.3), wav_16k_mono(PRAYER_WAV));
    for gap in [2, 4] {
        let audio = [
            quiet(1),
            verse.clone(),
            quiet(gap),
            prayer.clone(),
            quiet(1),
        ]
        .concat();
        // The prayer's speech, in stream seconds.
        let p = 1.0 + verse.len() as f32 / 16000.0 + gap as f32;
        let mut words = spread(&verses()[1], 1.2, 10.2);
        words.extend(spread(
            "Peguda ixe sotamir lufeko ove jadimub.",
            p + 0.1,
            p + 1.8,
        ));
        words.extend(spread("Rekopag, uza mofidel ziz kutabom", p + 2.9, p + 4.5));
        let key = |w: &str| w.to_lowercase().replace(['.', ','], "");
        let said: Vec<String> = words.iter().map(|(w, _)| key(w)).collect();
        let fed = std::rc::Rc::new(std::cell::Cell::new(0));
        let scripted = Scripted {
            words,
            fed: fed.clone(),
        };
        let mut recognizer = Clocked {
            inner: Rolling::new(scripted),
            fed,
        };
        let (events, log, _) = listen_with_recognizer(songs(), &audio, &mut recognizer, |_, _| {});
        // The conductor hears each word once, in order: what it hears is a
        // subsequence of the script, so no word from before the pause twice.
        let mut script = said.iter();
        for (_, e) in &events {
            if let Event::Input(Input::Heard(text)) = e {
                for w in text.split_whitespace() {
                    assert!(script.any(|s| *s == key(w)), "gap {gap}: {w} again");
                }
            }
        }
        let actions = actions_of(&events);
        let names: Vec<&str> = actions.iter().map(|(_, a)| a.as_str()).collect();
        assert_eq!(names, ["goto 0/1", "blank"], "gap {gap}: {actions:?}");
        let ms = |s: f32| (s * 1000.0) as u64;
        assert!(
            actions[1].0 > ms(p) && actions[1].0 < ms(p + 7.2),
            "gap {gap}: {actions:?}"
        );
        replay_agrees(&log, songs());
    }
}

/// These words are said at these seconds while this sound comes in, a pass every `hop_ms`.
/// The sound tells the detector when there is a voice; the words are heard whether it marks them or
/// not, as Whisper hears singing that the detector takes for the band. A replay agrees.
fn heard_over(
    audio: &[f32],
    words: Vec<(String, f32)>,
    hop_ms: u64,
    how: (Vec<Song>, SmartConfig),
) -> Vec<(u64, Event)> {
    heard_as(|script| script, audio, words, hop_ms, how)
}

/// [`heard_over`] with these words written the way `writes` does it.
fn heard_as<D: Decode>(
    writes: impl Fn(Scripted) -> D,
    audio: &[f32],
    words: Vec<(String, f32)>,
    hop_ms: u64,
    (setlist, config): (Vec<Song>, SmartConfig),
) -> Vec<(u64, Event)> {
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let scripted = Scripted {
        words,
        fed: fed.clone(),
    };
    let mut recognizer = Clocked {
        inner: Rolling::new(writes(scripted)),
        fed,
    };
    recognizer.inner.hop_ms = hop_ms;
    let (how, set) = ((config, None), setlist.clone());
    let (events, log, _) = listen_configured(how, set, audio, &mut recognizer, |_, _| {});
    replay_agrees(&log, setlist);
    events
}

/// The words the conductor was given, text by text.
fn handed_on(events: &[(u64, Event)]) -> Vec<String> {
    (events.iter())
        .filter_map(|(_, e)| match e {
            Event::Input(Input::Heard(text)) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Today's rule with the three songs, and the reader with the made-up set.
fn both_deciders() -> [(Vec<Song>, SmartConfig); 2] {
    let reader = SmartConfig {
        reader: Some(ReaderConfig::default()),
        ..SmartConfig::default()
    };
    [(songs(), SmartConfig::default()), (one_part(), reader)]
}

/// Whisper reads on for 5 s after the detector's last mark, as long as a window still holds
/// sound from before it, and then no more. Before the first mark of a session it reads nothing.
#[test]
fn a_pass_is_made_up_to_5_s_after_the_last_mark_and_none_before_the_first() {
    let audio = [quiet(7), speech(4.0), quiet(9), speech(3.0), quiet(7)].concat();
    let marks = vad_speech_ms(&audio);
    // Where the detector was silent for more than 5 s: the first voice ends and the second begins.
    let gap = marks.windows(2).find(|m| m[1] - m[0] > 5000).unwrap();
    let voices = [[marks[0], gap[0]], [gap[1], marks[marks.len() - 1]]];
    for hop_ms in [1000, 500] {
        let fed = std::rc::Rc::new(std::cell::Cell::new(0));
        let times = Times {
            fed: fed.clone(),
            at: Vec::new(),
        };
        let mut recognizer = Clocked {
            inner: Rolling::new(times),
            fed,
        };
        recognizer.inner.hop_ms = hop_ms;
        listen_with_recognizer(songs(), &audio, &mut recognizer, |_, _| {});
        let due = |t: &u64| voices.iter().any(|v| v[0] <= *t && *t < v[1] + 5000);
        let all = (1..=audio.len() as u64 / 16 / hop_ms).map(|n| n * hop_ms);
        let want: Vec<u64> = all.filter(due).collect();
        assert_eq!(recognizer.inner.decoder().at, want, "{voices:?}");
    }
}

/// A voice the detector does not mark for 3 s, as over a loud band, is read all the same. The
/// next slide is sung there and comes up before the detector marks a voice again.
#[test]
fn words_sung_while_the_detector_marks_nothing_for_3_s_still_move_the_slide() {
    for (set, config) in both_deciders() {
        let text = |slide: usize| set[0].slides[slide].text.clone();
        let audio = [quiet(1), speech(9.0), quiet(4), speech(6.0), quiet(7)].concat();
        let marks = vad_speech_ms(&audio);
        let missed = marks.windows(2).find(|m| m[1] - m[0] > 3000).unwrap();
        let begins = missed[0] as f32 / 1000.0;
        let words = [
            spread(&text(0), 1.2, begins),
            spread(&text(1), begins, 16.0),
        ]
        .concat();
        let actions = actions_of(&heard_over(&audio, words, 500, (set, config)));
        let next = actions.iter().find(|a| a.1 == "goto 0/1").unwrap();
        assert!(
            missed[0] < next.0 && next.0 < missed[1],
            "{missed:?}: {actions:?}"
        );
    }
}

/// The passes go on in a pause of 2 s and of 4 s, and their windows still hold the words from
/// before it. The voice sings on: no word is handed on twice, none is lost but the three at most that
/// waited for a fourth when the pause came, and each slide is shown once.
#[test]
fn after_a_pause_of_2_or_4_s_no_slide_is_shown_and_no_word_handed_on_twice() {
    for (set, config) in both_deciders() {
        for (gap, hop_ms) in [(2, 1000), (2, 500), (4, 1000), (4, 500)] {
            let (mut audio, mut words) = (quiet(1), Vec::new());
            let slides = &set[0].slides[..3];
            // The recording has a voice up to there: a cut at one of its rests makes the pause longer.
            let secs = 10.0;
            for slide in slides {
                let from = audio.len() as f32 / 16000.0;
                audio.extend([speech(secs), quiet(gap)].concat());
                words.extend(spread(&slide.text, from, from + secs));
            }
            audio.extend(quiet(6));
            let events = heard_over(&audio, words, hop_ms, (set.clone(), config.clone()));
            let heard = handed_on(&events).join(" ");
            let mut heard = heard.split_whitespace().peekable();
            let how = format!("a pause of {gap} s, a pass every {hop_ms} ms");
            for slide in slides {
                let sung = slide.text.split_whitespace();
                let lost = sung.filter(|w| heard.next_if_eq(w).is_none()).count();
                assert!(lost <= 3, "{how}: {lost}");
            }
            assert_eq!(heard.next(), None, "{how}");
            let actions = actions_of(&events);
            let names: Vec<&str> = actions.iter().map(|(_, a)| a.as_str()).collect();
            let want = ["goto 0/0", "goto 0/1", "goto 0/2", "blank"];
            assert_eq!(names, want, "{how}: {actions:?}");
        }
    }
}

/// Pauses of so many seconds, a pass every so many ms, where the passes fall (ms), and the most the next
/// slide may take from the first mark after it (ms).
const PAUSES: [(usize, u64, usize, u64); 4] = [
    (2, 500, 375, 1500),
    (4, 500, 250, 1500),
    (2, 1000, 250, 2000),
    (3, 1000, 375, 2000),
];

/// A pause of 2 to 4 s, and then the next slide. Up to three words from before it wait for a
/// fourth: they are the old slide's, and mixed with the first words of the next they hold it up. The
/// next slide comes as soon after the pause as it did when Whisper stopped reading in one.
#[test]
fn after_a_pause_the_words_from_before_it_do_not_hold_up_the_next_slide() {
    let mut late = Vec::new();
    for (set, config) in both_deciders() {
        for (gap, hop_ms, phase, most) in PAUSES {
            let text = |slide: usize| set[0].slides[slide].text.clone();
            let secs = |text: &str| text.split_whitespace().count() as f32 / 2.5;
            let (one, two) = (text(0), text(1));
            let lead = quiet(2)[..16000 + 16 * phase].to_vec();
            let from = lead.len() as f32 / 16000.0;
            let again = from + secs(&one) + gap as f32;
            let sound = [lead, speech(secs(&one)), quiet(gap), speech(secs(&two))];
            let audio = [sound.concat(), quiet(1)].concat();
            let words = [
                spread(&one, from + 0.2, from + secs(&one)),
                spread(&two, again + 0.2, again + secs(&two)),
            ];
            let marks = vad_speech_ms(&audio);
            let first = marks.iter().find(|&&t| t as f32 > again * 1000.0).unwrap();
            let events = heard_over(
                &audio,
                words.concat(),
                hop_ms,
                (set.clone(), config.clone()),
            );
            let actions = actions_of(&events);
            let next = actions.iter().find(|a| a.1 == "goto 0/1").unwrap();
            // A soft first word: the slide can come before the detector's first mark, never before the words.
            let words_from = ((again + 0.2) * 1000.0) as u64;
            assert!(next.0 > words_from, "{gap} s: {actions:?}");
            let took = next.0.saturating_sub(*first);
            if took > most {
                late.push(format!("{gap} s, every {hop_ms} ms, {phase} ms: {took} ms"));
            }
        }
    }
    assert!(late.is_empty(), "{late:#?}");
}

/// Gaps of the marks (ms), a pass every so many ms, and how far into the gap the slide changes (s).
const GAPS: [(usize, u64, f32); 4] = [
    (5500, 500, 3.75),
    (5500, 500, 4.0),
    (5500, 1000, 3.5),
    (7000, 1000, 2.0),
];

/// The room sings on, and the detector marks nothing for longer than 5 s. When it marks a voice
/// again, the window still holds words that were handed on a moment ago: they are not handed on
/// again, and the slide that they left does not come back.
#[test]
fn words_sung_in_a_gap_of_the_marks_of_more_than_5_s_are_handed_on_once() {
    for (set, config) in both_deciders() {
        for (gap, hop_ms, into) in GAPS {
            let silence = quiet(8)[..16 * gap].to_vec();
            let audio = [quiet(1), speech(8.0), silence, speech(5.0), quiet(1)].concat();
            let marks = vad_speech_ms(&audio);
            let missed = marks.windows(2).max_by_key(|m| m[1] - m[0]).unwrap();
            // Slide 0 up to this far into the gap, and on from there.
            let mut words = Vec::new();
            let change = missed[0] as f32 / 1000.0 + into;
            let secs =
                |slide: usize| set[0].slides[slide].text.split_whitespace().count() as f32 / 2.5;
            let mut from = change - secs(0);
            for slide in 0..3 {
                words.extend(spread(&set[0].slides[slide].text, from, from + secs(slide)));
                from += secs(slide);
            }
            // What is sung in the last second may wait for a pass that never comes.
            let ends = audio.len() as f32 / 16000.0 - 1.0;
            words.retain(|(_, at)| *at > 0.5 && *at < ends);
            let said: Vec<String> = words.iter().map(|(word, _)| word.clone()).collect();
            let events = heard_over(&audio, words, hop_ms, (set.clone(), config.clone()));
            let how = format!("a gap of {gap} ms, a pass every {hop_ms} ms");
            let heard = handed_on(&events).join(" ");
            let heard: Vec<&str> = heard.split_whitespace().collect();
            assert!(said.len() - heard.len() <= 3, "{how}: words lost");
            assert_eq!(heard, said[..heard.len()], "{how}: twice, or lost");
            let actions = actions_of(&events);
            let next = actions.iter().position(|a| a.1 == "goto 0/1").unwrap();
            let back = actions[next..].iter().any(|a| a.1 == "goto 0/0");
            assert!(!back, "{how}: {actions:?}");
        }
    }
}

/// The room rests for so many seconds after the detector's last mark, and then sings on in a gap of the
/// marks of so many ms, a pass every so many ms.
const RESTS: [(f32, usize, u64); 5] = [
    (2.0, 6000, 1000),
    (2.5, 6500, 1000),
    (3.0, 7000, 1000),
    (2.0, 6000, 500),
    (3.0, 7000, 500),
];

/// The first word after the rest is timed at the window's start, a rest too early. The words of
/// the window are known all the same when the detector marks a voice again: none is handed on twice, and
/// none is lost but the three at most that waited when the rest came.
#[test]
fn words_sung_after_a_rest_in_a_gap_of_the_marks_are_handed_on_once() {
    for (set, config) in both_deciders() {
        for (rest, gap, hop_ms) in RESTS {
            let silence = quiet(8)[..16 * gap].to_vec();
            let audio = [quiet(1), speech(8.0), silence, speech(5.0), quiet(1)].concat();
            let marks = vad_speech_ms(&audio);
            let missed = marks.windows(2).max_by_key(|m| m[1] - m[0]).unwrap();
            let rests = missed[0] as f32 / 1000.0;
            let line = |slide: usize| {
                let text = &set[0].slides[slide].text;
                (text, text.split_whitespace().count() as f32 / 2.5)
            };
            let (text, secs) = line(0);
            let mut words = spread(text, rests - secs, rests);
            let mut from = rests + rest;
            for slide in 1..3 {
                let (text, secs) = line(slide);
                words.extend(spread(text, from, from + secs));
                from += secs;
            }
            words.retain(|(_, at)| *at > 0.5);
            let said: Vec<String> = words.iter().map(|(word, _)| word.clone()).collect();
            let how = (set.clone(), config.clone());
            let events = heard_as(Early, &audio, words, hop_ms, how);
            let how = format!("a rest of {rest} s in a gap of {gap} ms, a pass every {hop_ms} ms");
            let heard = handed_on(&events).join(" ");
            let mut left = said.iter();
            let mut lost = 0;
            for word in heard.split_whitespace() {
                let skipped = left.by_ref().position(|s| s == word);
                lost += skipped.unwrap_or_else(|| panic!("{how}: {word} again"));
            }
            assert!(lost <= 3, "{how}: {lost} words lost");
            let actions = actions_of(&events);
            let next = actions.iter().position(|a| a.1 == "goto 0/1").unwrap();
            let back = actions[next..].iter().any(|a| a.1 == "goto 0/0");
            assert!(!back, "{how}: {actions:?}");
        }
    }
}

/// After more than 5 s without a mark no window holds a word from before, and all of it is forgotten:
/// the three words that waited for a fourth, and which words were handed on, so the same line sung
/// again is new.
#[test]
fn after_more_than_5_s_without_a_mark_everything_before_is_forgotten() {
    let line = "brolka nim tessaro uv klent ragoos hibba dwey";
    for hop_ms in [1000, 500] {
        let audio = [quiet(1), speech(5.0), quiet(7), speech(4.0), quiet(7)].concat();
        // Four new words a whole second, for the screen is dark; then three more.
        let words = [
            spread(line, 2.05, 3.95),
            spread("marnoc ist feluvi", 4.2, 4.9),
            spread(line, 14.05, 15.95),
        ];
        let how = (songs(), SmartConfig::default());
        let texts = handed_on(&heard_over(&audio, words.concat(), hop_ms, how));
        assert_eq!(texts.join(" "), format!("{line} {line}"), "{hop_ms} ms");
    }
}

/// Whisper reads on in the quiet and may write anything there: the end of the line, or words
/// that are in no song. Only the detector's marks are a voice, so the screen goes empty 5 s after the
/// last one (`unrecognized_speech_to_blank_secs`), at most two ticks later, whatever is written.
#[test]
fn the_screen_goes_empty_5_s_after_the_last_mark_whatever_is_written_in_the_quiet() {
    let mut wrong = Vec::new();
    for (set, config) in both_deciders() {
        for hop_ms in [1000, 500] {
            let text = set[0].slides[0].text.clone();
            let audio = [quiet(1), speech(9.0), quiet(12)].concat();
            let last = *vad_speech_ms(&audio).last().unwrap();
            let end = last as f32 / 1000.0;
            let sung = spread(&text, 1.2, end);
            let quiet = [
                ("nothing", vec![]),
                ("words of no song", spread(TALK, end, end + 6.0)),
                ("the slide again", spread(&text, end, end + 6.0)),
            ];
            for (what, written) in quiet {
                let words = [sung.clone(), written].concat();
                let events = heard_over(&audio, words, hop_ms, (set.clone(), config.clone()));
                let actions = actions_of(&events);
                let blanks: Vec<u64> = (actions.iter().filter(|a| a.1 == "blank"))
                    .map(|a| a.0 - last)
                    .collect();
                if !matches!(blanks[..], [5000..=5400]) {
                    wrong.push(format!("{what}, every {hop_ms} ms: {blanks:?} ms"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The conductor's actions, with their audio times (ms), as "goto
/// song/slide", "blank" or "unblank".
fn actions_of(events: &[(u64, Event)]) -> Vec<(u64, String)> {
    (events.iter())
        .filter_map(|(t, e)| match e {
            Event::Action(
                Action::Goto {
                    slide_in_song,
                    song_index,
                    ..
                },
                _,
            ) => Some((*t, format!("goto {song_index}/{slide_in_song}"))),
            Event::Action(Action::Blank, _) => Some((*t, "blank".into())),
            Event::Action(Action::Unblank, _) => Some((*t, "unblank".into())),
            _ => None,
        })
        .collect()
}

/// Replay of a session log computes the same outputs from its inputs.
fn replay_agrees(log: &str, setlist: Vec<Song>) {
    replay_agrees_with(log, setlist, None)
}

fn replay_agrees_with(log: &str, setlist: Vec<Song>, folder: Option<&str>) {
    let live: Vec<&str> = log.lines().filter(outputs).collect();
    let again: Vec<String> = (events::replay(log, setlist, folder).unwrap().iter())
        .map(Line::to_json)
        .filter(|l| outputs(&l.as_str()))
        .collect();
    assert_eq!(again, live);
}

/// Real speech for the VAD, `secs` long: the two spoken prayers back to
/// back, repeated. What was said is scripted separately.
fn speech(secs: f32) -> Vec<f32> {
    let two = [wav_16k_mono(SPEECH_WAV), wav_16k_mono(PRAYER_WAV)].concat();
    let len = (secs * 16000.0) as usize;
    two.iter().cycle().take(len).copied().collect()
}

/// `text` said or sung straight through at `rate` words a second over real
/// speech, heard by Whisper-like overlapping windows, one every `hop_ms`;
/// then 8 s of silence. Checks that replay agrees.
fn said(setlist: Vec<Song>, text: &str, rate: f32, hop_ms: u64) -> Run {
    let secs = text.split_whitespace().count() as f32 / rate;
    let audio = [quiet(1), speech(secs + 1.0), quiet(8)].concat();
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let script = Scripted {
        words: spread(text, 1.0, 1.0 + secs),
        fed: fed.clone(),
    };
    let lasts = 0.8 / rate;
    let mut recognizer = Clocked {
        inner: Rolling::new(Cut { script, lasts }),
        fed,
    };
    recognizer.inner.hop_ms = hop_ms;
    let run = listen_with_recognizer(setlist.clone(), &audio, &mut recognizer, |_, _| {});
    replay_agrees(&run.1, setlist);
    run
}

/// The stitcher: each hop hands the conductor only
/// the words its window adds, padded to the conductor's 4-word floor.
/// Song C arranged V1 C V2 C V3 C (the chorus three times) and the four
/// verses of Song A, sung at 2, 2.5 and 3 words a second and heard
/// once and twice a second, the last word of a window cut short: every slide
/// is shown once, in order, with no skip, no repeat and no blank before the
/// last one.
#[test]
fn stitched_hops_show_every_slide_once_in_order_at_any_singing_speed() {
    let mut setlist = songs();
    let well = setlist[2].slides.clone();
    let arranged: Vec<_> = [0, 1, 2, 1, 3, 1]
        .iter()
        .enumerate()
        .map(|(id, &v)| json!({ "id": 20 + id, "text": well[v].text }))
        .collect();
    let song = json!({ "title": "Song C (V1 C V2 C V3 C)", "slides": arranged });
    setlist[2] = serde_json::from_value(song).unwrap();
    let text = |song: usize| -> Vec<String> {
        (setlist[song].slides.iter())
            .map(|s| s.text.clone())
            .collect()
    };
    let songs = [(0, text(0)), (2, text(2))];
    std::thread::scope(|scope| {
        let runs: Vec<_> = (songs.iter())
            .flat_map(|song| [2.0, 2.5, 3.0].map(|rate| (song, rate)))
            .flat_map(|(song, rate)| [1000, 500].map(|hop| (song, rate, hop)))
            .map(|((song, slides), rate, hop)| {
                let setlist = setlist.clone();
                let run = scope.spawn(move || said(setlist, &slides.join(" "), rate, hop));
                (
                    *song,
                    slides.len(),
                    format!("{rate} words/s, {hop} ms"),
                    run,
                )
            })
            .collect();
        for (song, slides, rate, run) in runs {
            let actions = actions_of(&run.join().unwrap().0);
            let names: Vec<&str> = actions.iter().map(|(_, a)| a.as_str()).collect();
            let gotos: Vec<&str> = (names.iter().copied())
                .filter(|a| a.starts_with("goto"))
                .collect();
            let want: Vec<String> = (0..slides).map(|i| format!("goto {song}/{i}")).collect();
            assert_eq!(gotos, want, "song {song} at {rate}: {actions:?}");
            let last = names.iter().rposition(|a| a.starts_with("goto")).unwrap();
            assert!(
                !names[..last].contains(&"blank"),
                "song {song} at {rate}: {actions:?}"
            );
        }
    });
}

/// Made-up talk.
const TALK: &str =
    "brolka nim tessaro uv klent ragoos hibba dwey marnoc ist feluvi togg zamtor ulib neska \
    fovvi lurda oppit gren sahuul skarn wex ilodda pumret vy choss andrulka befitt zor \
    quillam nedge ossk tibrem ollow jask perrin dofe muxal rin bantock";

/// While the screen is dark the conductor scores only the newest text against the start
/// bar, and a shorter one passes by chance more easily. So talk reaches it as it does at one pass a
/// second: the same texts at the same times, up to the song's start. With lyrics up, every pass counts.
#[test]
fn while_dark_the_conductor_hears_the_same_at_one_and_at_two_passes_a_second() {
    let text = [&[TALK.to_string()], &verses()[..2]].concat().join(" ");
    for rate in [1.5, 2.5, 3.5] {
        let [one, two] = [1000, 500].map(|hop_ms| {
            let (events, ..) = said(songs(), &text, rate, hop_ms);
            let start = actions_of(&events).remove(0);
            let heard = events.into_iter().filter_map(|(t, e)| match e {
                Event::Input(Input::Heard(text)) => Some((t, text)),
                _ => None,
            });
            let (dark, lit): (Vec<_>, Vec<_>) = heard.partition(|h| h.0 <= start.0);
            assert_eq!(start.1, "goto 0/0", "{rate} words/s, {hop_ms} ms");
            assert!(dark.len() > 5, "{} texts in the talk", dark.len());
            let halves = lit.iter().filter(|h| h.0 % 1000 == 500).count();
            assert_eq!(halves > 0, hop_ms == 500, "{rate} words/s, {hop_ms} ms");
            (start, dark)
        });
        assert!(one == two, "{rate} words/s: {:?} and {:?}", one.0, two.0);
    }
}

/// A decoder that keeps the loop busy for `cost` of wall time on
/// [`slow_run`]'s clock and hears the verses in turn. It records, for each
/// decode, the stream time (ms) and how far the loop was behind the audio.
struct Slow<'a> {
    cost: Duration,
    /// Wall time (from the session start) the loop is busy until.
    busy: &'a std::cell::Cell<Duration>,
    /// Samples received at the loop's last clock reading.
    seen: &'a std::cell::Cell<u64>,
    fed: std::rc::Rc<std::cell::Cell<u64>>,
    decodes: Vec<(u64, Duration)>,
    hears: &'a [String],
}

impl Decode for Slow<'_> {
    fn decode(&mut self, _: &[f32], _: Option<&str>) -> anyhow::Result<Vec<Word>> {
        let audio = Duration::from_millis(self.seen.get() / 16);
        let wall = audio.max(self.busy.get());
        self.decodes.push((self.fed.get() / 16, wall - audio));
        self.busy.set(wall + self.cost);
        let text = &self.hears[self.decodes.len() % self.hears.len()];
        Ok((text.split_whitespace().enumerate())
            .map(|(i, w)| (w.to_string(), i as f32 * 0.3, 0.9))
            .collect())
    }
}

struct SlowRun {
    /// Stream time (ms) of each decode, and how far behind the loop was.
    decodes: Vec<(u64, Duration)>,
    fed: Vec<f32>,
    /// How far behind the audio the loop was when the audio ended.
    behind_at_end: Duration,
    actions: usize,
    /// Stream time (ms) of each text the conductor got.
    texts: Vec<u64>,
    /// Stream time (ms) of each fall into inter-verse silence or the blank.
    silences: Vec<u64>,
}

/// The shared loop on a wall clock (the GUI, `--realtime`): audio arrives
/// in real time and a backlog drains at once, so wall time is the later of
/// the audio received and the time the loop is busy until. Each decode
/// keeps the loop busy for `cost`, each dispatched action for `dispatch`.
fn slow_run(audio: &[f32], hop_ms: u64, cost: Duration, dispatch: Duration) -> SlowRun {
    slow_run_hearing(&verses(), audio, hop_ms, cost, dispatch)
}

/// [`slow_run`] with a decoder that hears `hears` in turn.
fn slow_run_hearing(
    hears: &[String],
    audio: &[f32],
    hop_ms: u64,
    cost: Duration,
    dispatch: Duration,
) -> SlowRun {
    let (tx, rx) = mpsc::channel();
    for chunk in audio.chunks(1600) {
        tx.send(chunk.to_vec()).unwrap();
    }
    drop(tx);
    let base = Instant::now();
    let (busy, seen) = (
        std::cell::Cell::new(Duration::ZERO),
        std::cell::Cell::new(0),
    );
    let clock = |samples: u64| {
        seen.set(samples);
        base + Duration::from_millis(samples / 16).max(busy.get())
    };
    let fed_count = std::rc::Rc::new(std::cell::Cell::new(0));
    let slow = Slow {
        cost,
        busy: &busy,
        seen: &seen,
        fed: fed_count.clone(),
        decodes: Vec::new(),
        hears,
    };
    let mut fed = Vec::new();
    let mut spy = Spy {
        inner: Clocked {
            inner: Rolling::new(slow),
            fed: fed_count,
        },
        fed: &mut fed,
    };
    spy.inner.inner.hop_ms = hop_ms;
    let (mut actions, mut texts, mut silences) = (0, Vec::new(), Vec::new());
    let sink = |now: Instant, event: Event| match event {
        Event::Input(Input::Heard(_)) => texts.push(seen.get() / 16),
        Event::State(MachineState::InterVerseSilence | MachineState::BlankHold, _) => {
            silences.push(seen.get() / 16)
        }
        Event::Action(action, _) if !matches!(action, Action::Noop) => {
            actions += 1;
            busy.set(now.duration_since(base) + dispatch);
        }
        _ => {}
    };
    let conductor = Mutex::new(Some(Conductor::new(songs(), SmartConfig::default())));
    let vad = Mutex::new(VadEngine::new());
    let run = AtomicBool::new(true);
    listen::run(rx, &run, &vad, None, &conductor, &mut spy, clock, sink);
    let decodes = spy.inner.inner.decoder().decodes.clone();
    drop(spy);
    let end = Duration::from_millis(audio.len() as u64 / 16);
    SlowRun {
        decodes,
        fed,
        behind_at_end: busy.get().saturating_sub(end),
        actions,
        texts,
        silences,
    }
}

/// A recogniser slower than real time must not
/// let audio queue up without bound on a wall clock. The loop decodes only
/// while it is at most one hop behind and skips the hops in between, so a
/// 2.5 s decode gives about one decode per 2.5 s of speech, never one a
/// second; every sample is still fed once, in order. Time spent in the
/// conductor and in dispatch counts too: it is wall time like any other.
/// At file speed every whole second with recent speech is decoded.
#[test]
fn a_slow_recogniser_skips_hops_and_the_lag_stays_bounded() {
    let audio = service();
    let hops = hops_with_speech(&audio, 1000);
    let (hop, decode) = (Duration::from_secs(1), Duration::from_millis(2500));

    // File speed: one decode at every whole second with recent speech, and
    // the loop is never behind.
    let fast = slow_run(&audio, 1000, Duration::ZERO, Duration::ZERO);
    let at: Vec<u64> = fast.decodes.iter().map(|d| d.0).collect();
    assert_eq!(at, hops);
    assert!(fast.decodes.iter().all(|d| d.1.is_zero()));

    // 2.5 s a decode, then also 700 ms per dispatched action.
    let slow = slow_run(&audio, 1000, decode, Duration::ZERO);
    let dispatching = slow_run(&audio, 1000, decode, Duration::from_millis(700));
    assert!(dispatching.actions >= 2, "{} actions", dispatching.actions);
    for run in [&slow, &dispatching] {
        assert!(run.fed == audio, "{} of {}", run.fed.len(), audio.len());
        // No decode starts while the loop is more than a hop behind ...
        assert!(run.decodes.iter().all(|d| d.1 <= hop), "{:?}", run.decodes);
        // ... so there are about half as many as at file speed, not one a
        // second of speech ...
        let n = run.decodes.len();
        assert!(n >= 4 && n * 2 <= hops.len() + 1, "{n} of {}", hops.len());
        // ... and when the audio ends, the loop is less than one decode and
        // one hop behind.
        assert!(run.behind_at_end < decode + hop, "{:?}", run.behind_at_end);
    }
    assert!(dispatching.decodes.len() <= slow.decodes.len());
}

/// Words are no voice, so a pass that takes longer than the 3 s of inter-verse silence must
/// not look like one. The voice may go on in the sound that waits: the tick comes after that sound,
/// and the song is one song at any pass, from its first slide to after its last mark (2 s after it here:
/// the times are the stream's, and the loop's clock runs ahead of it).
#[test]
fn a_slow_pass_is_no_silence_while_the_voice_goes_on() {
    let audio = [quiet(1), speech(40.0), quiet(12)].concat();
    let last = *vad_speech_ms(&audio).last().unwrap();
    for cost in [2500, 3500, 4500, 5500] {
        let run = slow_run(&audio, 1000, Duration::from_millis(cost), Duration::ZERO);
        assert!(run.actions >= 2, "{} actions", run.actions);
        let early = run.silences.iter().filter(|&&t| t < last + 2000);
        assert_eq!(early.count(), 0, "{cost} ms a pass: {:?}", run.silences);
        assert_eq!(run.silences.len(), 2, "{cost} ms a pass");
    }
}

/// A card that takes 270 ms a pass decodes every half second with
/// speech in the 5 s before it, and one that takes 700 ms every whole one; neither skips a hop.
/// Behind the audio, half a second is the most the loop starts a pass with.
#[test]
fn no_hop_is_skipped_at_the_rate_the_timed_pass_gives() {
    let audio = service();
    let run = |hop_ms, cost| slow_run(&audio, hop_ms, Duration::from_millis(cost), Duration::ZERO);
    for (cost, hop_ms) in [(270, 500), (700, 1000)] {
        assert_eq!(hop_for(Some(cost.into())), hop_ms);
        let run = run(hop_ms, cost);
        let at: Vec<u64> = run.decodes.iter().map(|d| d.0).collect();
        assert_eq!(at, hops_with_speech(&audio, hop_ms), "{cost} ms a pass");
        assert!(run.fed == audio);
    }
    let behind = run(500, 2500).decodes;
    let half = Duration::from_millis(500);
    assert!(behind.iter().all(|d| d.1 <= half), "{behind:?}");
    assert!(behind.iter().any(|d| d.1 > Duration::ZERO), "{behind:?}");
}

/// A card that slowed down after its timed pass skips passes at a hop of half a second, and at a
/// second a pass it can be the one at every whole second. While the screen is dark a half second
/// counts then, and only then: a pass gives the conductor a text when it ends on a whole second, or
/// when the whole second before it was due and had no pass.
#[test]
fn a_slow_card_gives_a_text_a_second_while_dark_whatever_second_its_passes_end_on() {
    let audio = [quiet(1)[..8000].to_vec(), service()].concat();
    // Four new words a pass.
    let talk: Vec<String> = (0..100)
        .map(|i| format!("zor{i} quillam{i} nedge{i} ossk{i}"))
        .collect();
    let due = hops_with_speech(&audio, 1000);
    let mut instead = 0;
    for cost in [270, 700, 900, 1000, 1200] {
        let run = slow_run_hearing(
            &talk,
            &audio,
            500,
            Duration::from_millis(cost),
            Duration::ZERO,
        );
        assert_eq!(run.actions, 0, "the talk starts nothing");
        let passed = |t| run.decodes.iter().any(|d| d.0 == t);
        let want: Vec<u64> = (run.decodes.iter().map(|d| d.0))
            .filter(|t| t % 1000 == 0 || due.contains(&(t - 500)) && !passed(t - 500))
            .collect();
        assert_eq!(run.texts, want, "{cost} ms a pass");
        instead += want.iter().filter(|&t| t % 1000 == 500).count();
    }
    assert!(instead >= 10, "{instead} half seconds counted");
}

/// The GUI's only mic-signal meter: peak and RMS over each window of at
/// least 33 ms of audio, peak clipped at 1.0, both back to 0 once the
/// signal goes quiet.
#[test]
fn the_mic_meter_reports_peak_and_rms_per_33_ms_window_of_audio() {
    let (tx, rx) = mpsc::channel();
    // 10 ms chunks: one too loud (±1.5), then 200 ms of silence.
    let loud: Vec<f32> = (0..160)
        .map(|i| if i % 2 == 0 { 1.5 } else { -1.5 })
        .collect();
    tx.send(loud).unwrap();
    for _ in 0..20 {
        tx.send(vec![0.0f32; 160]).unwrap();
    }
    drop(tx);
    let base = Instant::now();
    let clock = |samples: u64| base + Duration::from_millis(samples / 16);
    let conductor = Mutex::new(Some(Conductor::new(songs(), SmartConfig::default())));
    let vad = Mutex::new(VadEngine::new());
    let mut mic = Vec::new();
    let sink = |now: Instant, event: Event| {
        if let Event::Mic(level) = event {
            mic.push((now.duration_since(base).as_millis(), level.peak, level.rms));
        }
    };
    let run = AtomicBool::new(true);
    let silent = &mut Rolling::new(Silent);
    listen::run(rx, &run, &vad, None, &conductor, silent, clock, sink);
    // The first window holds the loud chunk and four quiet ones (800
    // samples): RMS sqrt(160 * 2.25 / 800). Every later window is silent.
    let first_rms = (160.0f32 * 2.25 / 800.0).sqrt();
    let mut want = vec![(40, 1.0, first_rms)];
    want.extend([80, 120, 160, 200].map(|t| (t, 0.0, 0.0)));
    assert_eq!(mic.len(), want.len(), "{mic:?}");
    for ((t, peak, rms), (want_t, want_peak, want_rms)) in mic.iter().zip(&want) {
        assert_eq!((*t, *peak), (*want_t, *want_peak), "{mic:?}");
        assert!((rms - want_rms).abs() < 1e-6, "{mic:?}");
    }
}

fn voxxad(args: &[&str]) -> (String, bool) {
    let out = Command::new(voxxad_exe()).args(args).output().unwrap();
    (String::from_utf8(out.stdout).unwrap(), out.status.success())
}

#[test]
fn the_voxxad_binary_replays_the_session_with_identical_action_lines() {
    let (stdout, ok) = voxxad(&["--replay", SESSION, "--setlist", SETLIST]);
    assert!(ok, "{stdout}");
    let log = std::fs::read_to_string(SESSION).unwrap();
    assert_eq!(action_lines(&stdout), action_lines(&log));
    // Every stdout line is one JSON object with v and t.
    for line in stdout.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(v["v"], 1, "{line}");
        assert!(v["t"].is_u64(), "{line}");
    }
}

/// A mono 16-bit WAV in `dir` with two samples at `rate`.
fn two_samples(dir: &std::path::Path, rate: u32) -> String {
    let mut bytes = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
    bytes.extend(16u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0]);
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * 2).to_le_bytes());
    bytes.extend([2, 0, 16, 0]);
    bytes.extend(b"data");
    bytes.extend(4u32.to_le_bytes());
    bytes.extend([0, 0, 0, 0]);
    let path = dir.join(format!("{rate}.wav"));
    std::fs::write(&path, bytes).unwrap();
    path.to_str().unwrap().to_string()
}

/// The start line names the hop the loop runs at. On the processor no pass is timed, so
/// it is 1,000 ms. Skips without the Tiny model (CI has none); run locally.
#[test]
fn the_start_line_names_the_hop() {
    if !TranscriptionEngine::new().is_model_downloaded(&WhisperModel::Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not on this PC");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let (wav, logs) = (two_samples(dir.path(), 16000), dir.path().to_str().unwrap());
    let files = [
        "--stdin-audio",
        &wav,
        "--setlist",
        SETLIST,
        "--log-dir",
        logs,
    ];
    let (stdout, ok) = voxxad(&[&files[..], &["--shadow", "--model", "tiny"]].concat());
    assert!(ok, "{stdout}");
    let start: serde_json::Value = serde_json::from_str(stdout.lines().next().unwrap()).unwrap();
    let info = &start["info"];
    let card = info["backend"] == "vulkan" && info["hop_ms"] == 500;
    assert!(card || info["hop_ms"] == 1000, "{start}");
}

#[test]
fn voxxad_reports_bad_input_as_one_error_line() {
    let dir = tempfile::tempdir().unwrap();
    let [k8, k16] = [8000, 16000].map(|rate| two_samples(dir.path(), rate));
    // Every case fails before a model is loaded or audio is opened.
    let reader = ["--stdin-audio", &k16, "--setlist", SETLIST, "--reader"];
    let ahead = [&reader[..], &[r#"{"ahead":true}"#]].concat();
    let warm = [&reader[..], &[r#"{"warm":25,"skip":2}"#]].concat();
    let typed_wrong = [&reader[..], &["{ahead"]].concat();
    let misspelt = [&reader[..], &[r#"{"far":3,"tial_ms":400}"#, "--shadow"]].concat();
    let paced = [&reader[..], &[r#"{"ahead":true,"pace":true}"#]].concat();
    let alone = [&reader[..], &[r#"{"pace":true}"#, "--shadow"]].concat();
    let cases: [(&[&str], &str); 18] = [
        // No run that moves slides starts with the move at the end of a slide on.
        (&ahead, "need --shadow"),
        // Nor with the pace, which is for that move and does nothing without it.
        (&paced, "need --shadow"),
        // Nor with the quicker way back from the dark.
        (&warm, r#"--reader: "ahead" and "warm" need --shadow"#),
        (&alone, r#"--reader: "pace" needs "ahead""#),
        (&typed_wrong, "--reader: "),
        // Else the run starts with the default value, and nobody sees it.
        (&misspelt, "--reader: no setting is called tial_ms"),
        (
            &["--setlist", SETLIST, "--framework", "x"],
            "--framework needs --reader",
        ),
        (
            &["--replay", SESSION, "--setlist", SETLIST, "--reader", "{}"],
            "--replay takes only",
        ),
        (
            &[
                "--replay",
                SESSION,
                "--setlist",
                SETLIST,
                "--framework",
                "x",
            ],
            "--framework",
        ),
        (&["--stdin-audio", &k8, "--setlist", SETLIST], "16 kHz mono"),
        (
            &["--replay", SESSION, "--setlist", SETLIST, "--shadow"],
            "--replay takes only",
        ),
        (
            &["--replay", SESSION, "--setlist", SETLIST, "--bias"],
            "--replay takes only",
        ),
        (
            &["--replay", SESSION, "--stdin-audio", &k16],
            "--replay takes only",
        ),
        (
            &["--setlist", SETLIST, "--realtime", "--device", "x"],
            "--realtime needs",
        ),
        (&["--stdin-audio", &k16], "--setlist is required"),
        (&["--setlist", SETLIST], "give one of"),
        (&["--frobnicate"], "unknown argument"),
        (
            &[
                "--stdin-audio",
                &k16,
                "--setlist",
                SETLIST,
                "--presenter",
                "x",
            ],
            "unknown presenter",
        ),
    ];
    for (args, want) in cases {
        let (stdout, ok) = voxxad(args);
        assert!(!ok, "{args:?}");
        let line: Line = serde_json::from_str(stdout.trim()).unwrap();
        match line.kind {
            Kind::Error { message } => assert!(message.contains(want), "{message}"),
            other => panic!("{other:?}"),
        }
    }
    // Keystroke warns on stderr before any audio is read; shadow does not.
    // The 8 kHz file stops both runs before a presenter is built.
    let stderr = |extra: &[&str]| {
        let args = ["--stdin-audio", &k8, "--setlist", SETLIST, "--presenter"];
        let out = Command::new(voxxad_exe())
            .args(args.iter().chain(["keystroke"].iter()).chain(extra))
            .output()
            .unwrap();
        assert!(!out.status.success());
        String::from_utf8(out.stderr).unwrap()
    };
    assert!(stderr(&[]).contains("focus the presentation app"));
    assert!(stderr(&["--shadow"]).is_empty());
}

/// `--shadow` must never reach the presenter. Deleting the shadow
/// guard in `connect_presenter` used to pass every gate. The presenter is
/// built before the model is picked, so an unknown model ends both runs
/// without needing Whisper, after the presenter step.
#[test]
fn shadow_never_connects_to_the_presenter() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let args = |shadow: bool| {
        let mut a = vec!["--stdin-audio", SPEECH_WAV, "--setlist", SETLIST];
        a.extend(["--presenter", "propresenter7_rest", "--host", "127.0.0.1"]);
        a.extend(["--port", &port, "--model", "nonexistent"]);
        a.extend(shadow.then_some("--shadow"));
        a.into_iter().map(String::from).collect::<Vec<_>>()
    };
    let error = |args: Vec<String>| {
        let out = Command::new(voxxad_exe()).args(args).output().unwrap();
        assert!(!out.status.success());
        let stdout = String::from_utf8(out.stdout).unwrap();
        match serde_json::from_str::<Line>(stdout.trim()).unwrap().kind {
            Kind::Error { message } => message,
            other => panic!("{other:?}"),
        }
    };
    // Shadow: nothing connects; the run fails later, on the model.
    listener.set_nonblocking(true).unwrap();
    let message = error(args(true));
    assert!(message.contains("unknown model"), "{message}");
    let pending = listener.accept().map(|_| ()).map_err(|e| e.kind());
    assert_eq!(pending, Err(std::io::ErrorKind::WouldBlock));
    // Without shadow the same command connects, and fails on the presenter
    // because this listener hangs up without answering.
    listener.set_nonblocking(false).unwrap();
    let hang_up = std::thread::spawn(move || listener.accept().is_ok());
    let message = error(args(false));
    assert!(message.starts_with("presenter:"), "{message}");
    assert!(hang_up.join().unwrap());
}

/// With `ahead` or `warm` a run without `--shadow` ends before anything
/// connects; with it the run goes on, here to the model it cannot find.
#[test]
fn ahead_and_warm_start_only_in_a_shadow_run() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let told = |reader: &str, shadow: bool| {
        let mut args = vec!["--stdin-audio", SPEECH_WAV, "--setlist", SETLIST];
        args.extend(["--presenter", "propresenter7_rest", "--host", "127.0.0.1"]);
        args.extend(["--port", &port, "--model", "nonexistent"]);
        args.extend(["--reader", reader]);
        args.extend(shadow.then_some("--shadow"));
        let (stdout, ok) = voxxad(&args);
        assert!(!ok && stdout.lines().count() == 1, "{stdout}");
        stdout
    };
    for reader in [
        r#"{"ahead":true}"#,
        r#"{"ahead":true,"pace":true}"#,
        r#"{"warm":25,"skip":2}"#,
        // All reader settings together.
        r#"{"ahead":true,"cold":60,"pace":true,"warm":25,"skip":2}"#,
    ] {
        assert!(told(reader, false).contains("need --shadow"), "{reader}");
        let pending = listener.accept().map(|_| ()).map_err(|e| e.kind());
        assert_eq!(pending, Err(std::io::ErrorKind::WouldBlock), "{reader}");
        assert!(told(reader, true).contains("unknown model"), "{reader}");
    }
    assert!(told("{}", true).contains("unknown model"));
}

/// The reader's settings and the memory on the start line, and one error line
/// for the lines that cannot be read; the run goes on. Its log replays with the same memory. A
/// recording adds nothing to it: it was not sung today. Skips without the Tiny model (CI has none);
/// run locally.
#[test]
fn a_run_with_the_reader_names_its_settings_and_its_memory() {
    if !TranscriptionEngine::new().is_model_downloaded(&WhisperModel::Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not on this PC");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_string();
    let (wav, files) = (two_samples(dir.path(), 16000), path("files"));
    let heard = listen_to(&service(), &verses(), |_, _| {});
    learn(&heard.log, &songs(), Path::new(&files), "2026-10-04");
    std::fs::write(dir.path().join("files/sung-2026-10-04-1.jsonl"), "iguronu").unwrap();
    let mut args = vec!["--stdin-audio", &wav, "--setlist", SETLIST, "--shadow"];
    let logs = path("logs");
    args.extend(["--log-dir", &logs, "--model", "tiny", "--framework", &files]);
    args.extend(["--reader", r#"{"ahead":true}"#]);
    let (stdout, ok) = voxxad(&args);
    assert!(ok, "{stdout}");
    let lines: Vec<serde_json::Value> = (stdout.lines())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let info = &lines[0]["info"];
    let reader = ReaderConfig {
        ahead: true,
        ..ReaderConfig::default()
    };
    assert_eq!(
        info["config"]["reader"],
        serde_json::to_value(reader).unwrap()
    );
    let (_, mark, _) = memory(Some(Path::new(&files)), &songs(), soon());
    assert_eq!(info["framework"]["fnv1a"], mark["fnv1a"]);
    assert_eq!(info["framework"]["runs"], 1);
    let errors: Vec<_> = lines.iter().filter(|l| l["type"] == "error").collect();
    let why = errors[0]["message"].as_str().unwrap();
    assert!(errors.len() == 1 && why.contains("sung-2026-10-04-1.jsonl, line 1"));
    let log = info["log"].as_str().unwrap();
    let text = std::fs::read_to_string(log).unwrap();
    assert!(text.contains("the memory: cannot read") && !text.contains("iguronu"));
    assert_eq!(std::fs::read_dir(&files).unwrap().count(), 2);
    let again = ["--replay", log, "--setlist", SETLIST];
    assert!(voxxad(&[&again[..], &["--framework", &files]].concat()).1);
    let (stdout, ok) = voxxad(&again);
    assert!(!ok && stdout.contains("--framework"), "{stdout}");
}

/// The disk is full, or the log cannot be opened: the run goes on and says so once.
/// Skips without the Tiny model (CI has none); run locally.
#[test]
fn a_run_goes_on_when_its_log_cannot_be_opened() {
    if !TranscriptionEngine::new().is_model_downloaded(&WhisperModel::Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not on this PC");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("a file");
    std::fs::write(&blocked, "").unwrap();
    let wav = two_samples(dir.path(), 16000);
    let mut args = vec!["--stdin-audio", &wav, "--setlist", SETLIST, "--shadow"];
    args.extend(["--model", "tiny", "--log-dir", blocked.to_str().unwrap()]);
    let (stdout, ok) = voxxad(&args);
    assert!(ok, "{stdout}");
    let of = |kind: &str| Vec::from_iter(stdout.lines().filter(|line| line.contains(kind)));
    let (errors, stop) = (of(r#""type":"error""#), of(r#""state":"stop""#));
    assert!(
        errors.len() == 1 && errors[0].contains("no session log"),
        "{stdout}"
    );
    assert_eq!(stop.len(), 1, "{stdout}");
}

/// The session log has one `window` line per
/// decoded hop, at the hop's time, so the log shows what the recogniser
/// heard every second, up to 5 s after speech, even while the stitcher holds words back.
/// The conductor gets every window too and, with no reader,
/// does nothing with it: replay gives the same outputs with or without them.
#[test]
fn every_decoded_hop_is_one_window_line_in_the_session_log() {
    // The service, its 12 s of silence, then a third verse.
    let audio = [service(), wav_16k_mono(SPEECH_WAV)].concat();
    let hops = hops_with_speech(&audio, 1000);
    // Every window hears the same words, so they are handed on twice: at the
    // first hop, and after the silence longer than a window, when the loop
    // forgets what was heard. Across the shorter pauses it does not.
    let same = "Iguronu ovivareko fivase jax mimeguyu eseku";
    let heard = listen_with(songs(), &audio, |_| Ok(same.into()), |_, _| {});
    assert_eq!(heard.windows.len(), hops.len());
    let lines: Vec<Line> = (heard.log.lines())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let window_at: Vec<u64> = (lines.iter())
        .filter(|l| matches!(&l.kind, Kind::Window { text, .. } if text == same))
        .map(|l| l.t)
        .collect();
    // That is every whole second of audio with VAD speech in the 5 s before
    // it: 1000 ms apart, over the pauses in and between the verses too, and
    // one gap, in the 12 s of silence (each pause was a gap when
    // one second counted).
    assert_eq!(window_at, hops);
    assert!(hops.len() >= 15, "{hops:?}");
    let hypotheses = (lines.iter())
        .filter(|l| matches!(l.kind, Kind::Hypothesis { .. }))
        .count();
    let long = window_at.windows(2).filter(|w| w[1] - w[0] > 5000).count();
    let short = window_at.windows(2).filter(|w| w[1] - w[0] > 1000).count();
    assert_eq!((long, short), (1, 1), "{window_at:?}");
    assert_eq!(hypotheses, 1 + long, "{window_at:?}");

    let without: String = (heard.log.lines())
        .filter(|l| !l.contains(r#""type":"window""#))
        .map(|l| format!("{l}\n"))
        .collect();
    let out = |log: &str| replay(log, songs()).unwrap();
    assert_eq!(out(&heard.log), out(&without));
    replay_agrees(&heard.log, songs());
}

/// A script of one made-up word every half second over real speech, no word twice,
/// run through the shared loop: the script and the run.
fn a_word_every_half_second() -> (Vec<String>, Run) {
    let audio = speech(20.0);
    let made_up = ["iguronu", "ovivareko", "fivase", "jax", "mimeguyu", "eseku"];
    let words: Vec<(String, f32)> = (0..40)
        .map(|i| (format!("{}{i}", made_up[i % 6]), i as f32 * 0.5))
        .collect();
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let scripted = Scripted {
        words: words.clone(),
        fed: fed.clone(),
    };
    let mut recognizer = Clocked {
        inner: Rolling::new(scripted),
        fed,
    };
    let run = listen_with_recognizer(songs(), &audio, &mut recognizer, |_, _| {});
    (words.into_iter().map(|(word, _)| word).collect(), run)
}

/// The reader in the shared loop. A song of made-up words is sung once through, two
/// words a second, over real speech. Today's rule starts it, the reader does the rest. Each of the
/// reader's moves is one `reader` trace line right after its input and right before its action, the
/// next decodes are told the new slide's words, and a replay of the log makes the same moves.
#[test]
fn the_readers_moves_go_out_are_traced_and_replay() {
    let rules = readers_moves(ReaderConfig::default());
    assert_eq!(rules, [NEXT; 3]);
    // The move at the end of a slide comes on a tick.
    let ahead = ReaderConfig {
        ahead: true,
        ..ReaderConfig::default()
    };
    assert!(readers_moves(ahead).contains(&END));
}

/// Which returns the quicker way back made is counted by replaying the same log
/// with `warm` 0 in its start line; the right words of a move do not tell. Here two slides are sung,
/// the band plays until the screen is dark, and three words of the third bring it up.
#[test]
fn a_log_replays_without_the_quicker_way_back_once_its_start_line_says_so() {
    let set = one_part();
    let text = |slide: usize| set[0].slides[slide].text.as_str();
    let sung = format!("{} {}", text(0), text(1));
    let secs = sung.split_whitespace().count() as f32 / 2.0;
    let three = Vec::from_iter(text(2).split_whitespace().take(3)).join(" ");
    let back = secs + 9.0;
    let audio = [quiet(1), speech(secs), quiet(8), speech(2.0), quiet(2)].concat();
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let words = [
        spread(&sung, 1.0, 1.0 + secs),
        spread(&three, back, back + 1.5),
    ]
    .concat();
    let mut recognizer = Clocked {
        inner: Rolling::new(Scripted {
            words,
            fed: fed.clone(),
        }),
        fed,
    };
    let config = SmartConfig {
        reader: serde_json::from_str(r#"{"warm":25}"#).unwrap(),
        ..SmartConfig::default()
    };
    let how = (config, None);
    let (_, log, _) = listen_configured(how, set.clone(), &audio, &mut recognizer, |_, _| {});
    replay_agrees(&log, set.clone());
    let slides = |log: &str| -> Vec<u64> {
        let lines = events::replay(log, set.clone(), None).unwrap();
        (lines.iter())
            .map(|l| serde_json::from_str::<serde_json::Value>(&l.to_json()).unwrap())
            .filter_map(|l| l["slide"].as_u64())
            .collect()
    };
    assert_eq!(slides(&log), [0, 1, 2]);
    assert_eq!(log.matches(r#""warm":25.0"#).count(), 1);
    let without = log.replace(r#""warm":25.0"#, r#""warm":0.0"#);
    assert_eq!(slides(&without), [0, 1]);
}

/// The first song is one part.
fn one_part() -> Vec<Song> {
    let whole = json!([{ "kind": "verse", "slides": [0, 1, 2, 3] }]);
    let mut set = made_up_set();
    set[0].sections = serde_json::from_value(whole).unwrap();
    set
}

fn readers_moves(reader: ReaderConfig) -> Vec<u8> {
    let set = one_part();
    let (rules, log) = sung(&set, reader, None, &[0, 1, 2, 3]);
    replay_agrees(&log, set);
    rules
}

fn made_up_set() -> Vec<Song> {
    let set = include_str!("fixtures/made-up-set.json");
    serde_json::from_str::<Setlist>(set).unwrap().setlist
}

/// These slides of the first song are sung, with the reader on: the rules of its moves and the log.
fn sung(
    set: &[Song],
    reader: ReaderConfig,
    folder: Option<&str>,
    order: &[usize],
) -> (Vec<u8>, String) {
    let text = (order.iter())
        .map(|&i| set[0].slides[i].text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let secs = text.split_whitespace().count() as f32 / 2.0;
    let audio = [quiet(1), speech(secs + 1.0), quiet(8)].concat();
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let scripted = Scripted {
        words: spread(&text, 1.0, 1.0 + secs),
        fed: fed.clone(),
    };
    let mut told = Vec::new();
    let mut recognizer = Told {
        inner: Clocked {
            inner: Rolling::new(scripted),
            fed,
        },
        told: &mut told,
    };
    let config = SmartConfig {
        reader: Some(reader),
        ..SmartConfig::default()
    };
    let how = (config, folder);
    let run = listen_configured(how, set.to_vec(), &audio, &mut recognizer, |_, _| {});
    let (events, log, _) = run;
    let events: Vec<&Event> = events.iter().map(|(_, e)| e).collect();
    let (mut rules, mut slides) = (Vec::new(), Vec::new());
    for around in events.windows(3) {
        if let Event::Trace(Trace::Reader(why)) = around[1] {
            assert!(
                matches!(around[0], Event::Input(Input::Window(_) | Input::Tick)),
                "its input comes first"
            );
            let Event::Action(Action::Goto { slide_in_song, .. }, Some(13)) = around[2] else {
                panic!("its action comes next");
            };
            rules.push(why.rule);
            slides.push(*slide_in_song);
        }
    }
    assert_eq!(slides, order[1..]);
    let gotos = |e: &&&Event| matches!(e, Event::Action(Action::Goto { .. }, _));
    let count = events.iter().filter(gotos).count();
    assert_eq!(count, order.len(), "no move twice");
    let next = |i: usize| set[0].slides.get(i + 1).map_or("", |s| &s.text);
    let around: Vec<String> = (order.iter())
        .map(|&i| format!("{} {}", set[0].slides[i].text, next(i)))
        .collect();
    assert!(told == around, "each move once, with the slide after it");
    assert_eq!(log.matches(r#""kind":"reader""#).count(), order.len() - 1);
    (rules, log)
}

/// Two Sundays leave out the second slide, so the third expects that: the slide after
/// it comes with two words, not with three. A replay takes the memory the service ran with and makes
/// the same moves, also when it has grown since; without it, or with another, it is refused.
#[test]
fn a_replay_takes_the_memory_of_its_service() {
    let set = made_up_set();
    let [files, before] = [(); 2].map(|_| tempfile::tempdir().unwrap());
    let [files, before] = [&files, &before].map(|dir| dir.path());
    let service = |folder: &Path| {
        let folder = folder.to_str();
        sung(&set, ReaderConfig::default(), folder, &[0, 2, 3])
    };
    let (rules, first) = service(files);
    assert_eq!(rules, [FAR, NEXT]);
    replay_agrees_with(&first, set.clone(), files.to_str());
    for day in ["2026-10-04", "2026-10-11"] {
        learn(&first, &set, files, day);
    }
    // Newer files lie beside it now. It ran without them.
    replay_agrees_with(&first, set.clone(), files.to_str());
    learn(&first, &set, before, "2026-10-04");
    let older = Vec::from_iter(std::fs::read_dir(files).unwrap().map(|x| x.unwrap().path()));
    let (rules, log) = service(files);
    assert_eq!(rules, [NEXT, NEXT]);
    replay_agrees_with(&log, set.clone(), files.to_str());
    learn(&log, &set, files, "2026-10-18");
    assert_eq!(std::fs::read_dir(files).unwrap().count(), older.len() + 1);
    replay_agrees_with(&log, set.clone(), files.to_str());
    let refused = |log: &str, folder: Option<&Path>| {
        let folder = folder.and_then(|f| f.to_str());
        let error = events::replay(log, set.clone(), folder).unwrap_err();
        assert!(error.contains("--framework"), "{error}");
    };
    refused(&log, None);
    refused(&log, Some(before));
    // One of the older files says something else.
    let text = std::fs::read_to_string(&older[0]).unwrap();
    std::fs::write(&older[0], text.replace("2026-10-", "2026-09-")).unwrap();
    refused(&log, Some(files));
    // A log from before the reader knows of no memory.
    let old = std::fs::read_to_string(SESSION).unwrap();
    let error = events::replay(&old, songs(), files.to_str()).unwrap_err();
    assert!(error.contains("--framework"), "{error}");
}

/// What `voxxad` learns while it listens is what `voxxa-eval learn` takes from its log, byte
/// for byte.
#[test]
fn a_live_run_and_its_log_teach_the_same() {
    let (set, day) = (made_up_set(), "2026-10-04");
    let [live, late] = [(); 2].map(|_| tempfile::tempdir().unwrap());
    let (_, log) = sung(&set, ReaderConfig::default(), None, &[0, 2, 3]);
    learn(&log, &set, late.path(), day);
    let start = windows(&log, &set).unwrap().0;
    let learner = Learner::new(&set, &start, day, Store::new(live.path().into())).unwrap();
    // Each line as the sink of `voxxad` hands it on.
    let (heard, learning) = learning(|| Ok(Some(learner)), (), |_, _, _| {});
    for line in log.lines() {
        let line: Line = serde_json::from_str(line).unwrap();
        heard.send((line.t, line.window().into())).unwrap();
    }
    drop(heard);
    learning.join().unwrap().unwrap();
    let text = |folder: &Path| {
        let files = std::fs::read_dir(folder).unwrap();
        let read = |file: std::io::Result<std::fs::DirEntry>| std::fs::read(file.unwrap().path());
        Vec::from_iter(files.map(|file| read(file).unwrap()))
    };
    assert_eq!(text(live.path()), text(late.path()));
    assert_eq!(text(live.path()).len(), 1);
}

/// What the start line says of the memory: the time up to which files count, how many runs they hold,
/// and a mark that changes with them. Lines that cannot be read are named and count as none.
#[test]
fn the_start_line_marks_the_memory() {
    let set = made_up_set();
    let folder = tempfile::tempdir().unwrap();
    let known = |before| memory(Some(folder.path()), &set, before);
    let (orders, none, bad) = memory(None, &set, soon());
    assert!(orders.is_empty() && none.is_null() && bad.is_none());
    let (orders, empty, bad) = known(7);
    assert_eq!((orders.len(), &empty["runs"]), (set.len(), &json!(0)));
    assert_eq!(empty["before"], 7);
    assert!(bad.is_none(), "a church that never sang is no error");
    let (_, log) = sung(&set, ReaderConfig::default(), None, &[0, 2, 3]);
    learn(&log, &set, folder.path(), "2026-10-04");
    let later = soon();
    let one = known(later).1;
    assert_eq!(one["runs"], 1);
    assert_ne!(one["fnv1a"], empty["fnv1a"]);
    assert_eq!(known(later).1, one, "the same files, the same mark");
    assert_eq!(known(7).1, empty, "the file is younger");
    learn(&log, &set, folder.path(), "2026-10-11");
    let two = known(soon()).1;
    assert_ne!(two["fnv1a"], one["fnv1a"]);
    let bad = "{\"sung\": \"iguronu\"}\niguronu\n";
    std::fs::write(folder.path().join("sung-2026-10-11-5.jsonl"), bad).unwrap();
    let (orders, broken, bad) = known(soon());
    assert_eq!((orders.len(), &broken["fnv1a"]), (set.len(), &two["fnv1a"]));
    let bad = bad.unwrap();
    assert!(
        bad.contains("sung-2026-10-11-5.jsonl, line 1 (2 in all)"),
        "{bad}"
    );
    assert!(!bad.contains("iguronu"), "it may be a heard word");
}

/// A recogniser that keeps what it is told of the slides around the shown one.
struct Told<'a, R> {
    inner: R,
    told: &'a mut Vec<String>,
}

impl<R: Recognizer> Recognizer for Told<'_, R> {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        self.inner.feed(pcm16k)
    }
    fn bias(&mut self, text: &str) {
        self.told.push(text.into());
        self.inner.bias(text)
    }
    fn hop(&self) -> Duration {
        self.inner.hop()
    }
    fn gate(&mut self, open: bool) {
        self.inner.gate(open)
    }
}

/// A `window` line gives every word of the hop's 5 s and when it started in the
/// stream, in ms. The script says both; the log is read as any script would read it.
#[test]
fn a_window_line_gives_every_word_and_its_start_in_the_stream() {
    let (script, (_, log, _)) = a_word_every_half_second();
    let windows: Vec<serde_json::Value> = (log.lines())
        .map(|l| serde_json::from_str(l).unwrap())
        .filter(|l: &serde_json::Value| l["type"] == "window")
        .collect();
    assert!(windows.len() >= 15, "{} windows", windows.len());
    for window in windows {
        let end = window["t"].as_u64().unwrap();
        let held: Vec<(u64, &str)> = (script.iter().enumerate())
            .map(|(i, word)| (i as u64 * 500, word.as_str()))
            .filter(|(at, _)| (end.saturating_sub(5000)..end).contains(at))
            .collect();
        let (at, text): (Vec<u64>, Vec<&str>) = held.into_iter().unzip();
        assert_eq!(window["at"], json!(at), "the window at {end} ms");
        assert_eq!(window["text"], json!(text.join(" ")));
    }
}

/// Replay gives the conductor what the loop gave it, input by input at the same
/// times, the windows included, and a hop's window comes before its words. (`speech` is left out:
/// the log keeps the last one before each line.)
#[test]
fn replay_feeds_the_conductor_every_window_the_loop_fed_it() {
    let (_, (events, log, _)) = a_word_every_half_second();
    let live: Vec<(u64, Input)> = (events.into_iter())
        .filter_map(|(t, e)| match e {
            Event::Input(input) if input != Input::Speech => Some((t, input)),
            _ => None,
        })
        .collect();
    let again: Vec<(u64, Input)> = (log.lines())
        .map(|l| serde_json::from_str::<Line>(l).unwrap())
        .filter_map(|l| Some((l.t, events::input(&l.kind).unwrap()?)))
        .filter(|(_, input)| *input != Input::Speech)
        .collect();
    assert_eq!(again, live);
    let mut heard = 0;
    for pair in live.windows(2) {
        if let (t, Input::Heard(_)) = &pair[1] {
            assert!(
                matches!(&pair[0], (at, Input::Window(_)) if at == t),
                "{pair:?}"
            );
            heard += 1;
        }
    }
    assert!(heard >= 5, "{heard} hops with new words");
    replay_agrees(&log, songs());
}

/// The committed logs' windows have no times. They still read, and are no input.
#[test]
fn a_window_line_without_times_is_no_conductor_input() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    let windows: Vec<Kind> = (log.lines())
        .map(|l| serde_json::from_str::<Line>(l).unwrap().kind)
        .filter(|k| matches!(k, Kind::Window { .. }))
        .collect();
    assert!(windows.len() >= 20, "{} windows", windows.len());
    assert!(windows.iter().all(|k| events::input(k) == Ok(None)));
}

/// A window with more words than times, or fewer, was not written by voxxa. Replay
/// stops at it and names the line, with counts and never a word.
#[test]
fn replay_stops_at_a_window_whose_words_and_times_do_not_match() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    let n = (log.lines())
        .position(|l| l.contains(r#""type":"window""#))
        .unwrap();
    for (at, want) in [
        ("[]", "3 words, 0 times"),
        ("[1,2,3,4]", "3 words, 4 times"),
    ] {
        let window = format!(r#"{{"v":1,"t":0,"type":"window","text":"a b c","at":{at}}}"#);
        let mut lines: Vec<&str> = log.lines().collect();
        lines[n] = &window;
        let err = replay(&lines.join("\n"), songs()).unwrap_err();
        assert_eq!(err, format!("session line {}: {want}", n + 1));
    }
}

/// Records the stream time (ms) of every decode; hears one word.
struct Times {
    fed: std::rc::Rc<std::cell::Cell<u64>>,
    at: Vec<u64>,
}

impl Decode for Times {
    fn decode(&mut self, _: &[f32], _: Option<&str>) -> anyhow::Result<Vec<Word>> {
        self.at.push(self.fed.get() / 16);
        Ok(vec![("amen".into(), 0.0, 0.9)])
    }
}

/// The lag is measured from the last time the loop
/// found the queue empty, not from the session start. A device stall (no
/// audio for 3 s while the wall clock runs on, as after a driver hiccup or
/// dropped samples) must not close the gate for the rest of the session:
/// once audio flows again, every hop with speech is decoded.
#[test]
fn a_device_stall_does_not_close_the_gate_for_the_rest_of_the_session() {
    let verse = wav_16k_mono(SPEECH_WAV);
    let audio = [quiet(1), verse.clone(), verse, quiet(2)].concat();
    let chunks: Vec<Vec<f32>> = audio.chunks(1600).map(<[f32]>::to_vec).collect();
    // The stall comes after 1 s of silence and 10 s of the first verse.
    let split = 110;
    let stalled_at = split as u64 * 100;
    // How far the wall clock is ahead of the audio (ms), and the clock
    // readings since the stall began.
    let ahead = Arc::new(AtomicU64::new(0));
    let readings = Arc::new(AtomicUsize::new(0));
    let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(0);
    let feeder = {
        let (ahead, readings) = (ahead.clone(), readings.clone());
        std::thread::spawn(move || {
            for chunk in &chunks[..split] {
                tx.send(chunk.clone()).unwrap();
            }
            // The device stalls: 3 s of wall time pass with no audio, while
            // the loop reads the clock and finds the queue empty ...
            ahead.store(3000, SeqCst);
            while readings.load(SeqCst) < 3 {
                std::thread::sleep(Duration::from_millis(1));
            }
            // ... then audio flows again, 3 s behind the wall clock.
            for chunk in &chunks[split..] {
                tx.send(chunk.clone()).unwrap();
            }
        })
    };
    let base = Instant::now();
    let clock = |samples: u64| {
        let ahead = ahead.load(SeqCst);
        if ahead > 0 {
            readings.fetch_add(1, SeqCst);
        }
        base + Duration::from_millis(samples / 16 + ahead)
    };
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let times = Times {
        fed: fed.clone(),
        at: Vec::new(),
    };
    let mut recognizer = Clocked {
        inner: Rolling::new(times),
        fed,
    };
    let conductor = Mutex::new(Some(Conductor::new(songs(), SmartConfig::default())));
    let vad = Mutex::new(VadEngine::new());
    let run = AtomicBool::new(true);
    listen::run(
        rx,
        &run,
        &vad,
        None,
        &conductor,
        &mut recognizer,
        clock,
        |_, _| {},
    );
    feeder.join().unwrap();

    let decoded = &recognizer.inner.decoder().at;
    let hops = hops_with_speech(&audio, 1000);
    let after: Vec<u64> = hops.iter().copied().filter(|&t| t > stalled_at).collect();
    assert!(after.len() >= 8, "{hops:?}");
    let decoded_after: Vec<u64> = (decoded.iter().copied())
        .filter(|&t| t > stalled_at)
        .collect();
    assert_eq!(decoded_after, after, "decodes after the stall");
    // Before the stall the loop was never behind: every hop with speech.
    assert_eq!(decoded, &hops, "{decoded:?}");
}

/// A decoder that takes `ms` of the wall clock for each window.
struct Lasting<D> {
    inner: D,
    ms: u64,
    wall: std::rc::Rc<std::cell::Cell<u64>>,
    decoded: std::rc::Rc<std::cell::Cell<bool>>,
}

impl<D: Decode> Decode for Lasting<D> {
    fn decode(&mut self, window: &[f32], hint: Option<&str>) -> anyhow::Result<Vec<Word>> {
        self.wall.set(self.wall.get() + self.ms);
        self.decoded.set(true);
        self.inner.decode(window, hint)
    }
}

/// A loop on a wall clock, as on a Sunday: 600 ms of sound wait when it begins, each decode takes
/// 700 ms while the sound goes on, and after 6 s the device loses 3 s. The events, each with the
/// moment of the stream that was sounding in the room then, in ms.
fn on_a_wall_clock(reader: ReaderConfig) -> Vec<(u64, Event)> {
    let words = (0..26).map(|i| (format!("iguronu{i}"), 1.0 + i as f32 / 2.0));
    on_a_wall_clock_sung(reader, songs(), words.collect()).0
}

/// The same with this set and these words sung, the last one just before the end; also its log.
fn on_a_wall_clock_sung(
    reader: ReaderConfig,
    set: Vec<Song>,
    words: Vec<(String, f32)>,
) -> (Vec<(u64, Event)>, String) {
    const START: u64 = 5000;
    let audio = [quiet(1), speech(words[words.len() - 1].1 - 0.5)].concat();
    let chunks: Vec<Vec<f32>> = audio.chunks(1600).map(<[f32]>::to_vec).collect();
    // The stream's 0 ms on the wall clock, before the loss and after it.
    let zero = |chunk: usize| START - 600 + if chunk < 60 { 0 } else { 3000 };
    let captured = |chunk: usize| zero(chunk) + 100 * (chunk as u64 + 1);
    let wall = std::rc::Rc::new(std::cell::Cell::new(START));
    let decoded = std::rc::Rc::new(std::cell::Cell::new(false));
    let fed = std::rc::Rc::new(std::cell::Cell::new(0));
    let scripted = Scripted {
        words,
        fed: fed.clone(),
    };
    let mut recognizer = Clocked {
        inner: Rolling::new(Lasting {
            inner: scripted,
            ms: 700,
            wall: wall.clone(),
            decoded: decoded.clone(),
        }),
        fed,
    };
    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    // Hands over the sound that is captured while the loop waits for it.
    let (next, waited_for) = mpsc::channel::<Vec<f32>>();
    let late = tx.clone();
    let feeder = std::thread::spawn(move || {
        for chunk in waited_for {
            std::thread::sleep(Duration::from_millis(2));
            late.send(chunk).unwrap();
        }
    });
    let base = Instant::now();
    let (mut sent, mut out) = (0, Some((tx, next)));
    let clock = |samples: u64| {
        let now = wall.get();
        if !decoded.take() {
            let received = samples as usize / 1600;
            while sent < chunks.len() && captured(sent) <= now {
                out.as_ref().unwrap().0.send(chunks[sent].clone()).unwrap();
                sent += 1;
            }
            if sent == chunks.len() {
                out = None;
            } else if sent == received {
                // Nothing waits: the loop finds that out, and time goes on until the next sound.
                out.as_ref().unwrap().1.send(chunks[sent].clone()).unwrap();
                wall.set(captured(sent));
                sent += 1;
            }
        }
        base + Duration::from_millis(now)
    };
    let config = SmartConfig {
        reader: Some(reader),
        ..SmartConfig::default()
    };
    let start = json!({ "config": config, "setlist": fingerprint(&set) });
    let mut log = format!("{}\n", Line::new(0, status("start", Some(start))).to_json());
    let mut recorder = Recorder::new(base + Duration::from_millis(START));
    let conductor = Mutex::new(Some(Conductor::new(set, config)));
    let vad = Mutex::new(VadEngine::new());
    let mut events = Vec::new();
    let run = AtomicBool::new(true);
    let ends = wall.clone();
    let sink = |now: Instant, event: Event| {
        if !matches!(event, Event::Mic(_)) {
            for line in recorder.lines(now, &event) {
                log.push_str(&line.to_json());
                log.push('\n');
            }
        }
        let now = now.duration_since(base).as_millis() as u64;
        assert!(now <= ends.get());
        let lost = now >= captured(60);
        events.push((now - zero([0, 60][usize::from(lost)]), event));
    };
    listen::run(
        rx,
        &run,
        &vad,
        None,
        &conductor,
        &mut recognizer,
        clock,
        sink,
    );
    feeder.join().unwrap();
    (events, log)
}

/// A move by the pace of the song comes by the clock that the loop handed over. A replay of the
/// log makes the same moves at the same times, at file speed and on a wall clock that is not the
/// stream's: here it is 0.6 s off, and 3.6 s after the loss.
#[test]
fn the_moves_by_the_pace_replay() {
    let set = one_part();
    // Sung twice: the second time each step is known, but for the way back to the start.
    let order = [0, 1, 2, 3, 0, 1, 2, 3];
    let by_pace = |rules: &[u8]| rules.iter().filter(|&&rule| rule == PACE).count();
    let (rules, log) = sung(&set, paced(), None, &order);
    assert_eq!(by_pace(&rules), 3, "{rules:?}");
    replay_agrees(&log, set.clone());
    let words = order.map(|i| set[0].slides[i].text.as_str()).join(" ");
    let words = words.split_whitespace().enumerate();
    let words = words.map(|(i, word)| (word.to_string(), 1.0 + i as f32 / 2.0));
    let (events, log) = on_a_wall_clock_sung(paced(), set.clone(), words.collect());
    let rule = |(_, e): &(u64, Event)| match e {
        Event::Trace(Trace::Reader(why)) => Some(why.rule),
        _ => None,
    };
    let rules = Vec::from_iter(events.iter().filter_map(rule));
    assert_eq!(by_pace(&rules), 3, "{rules:?}");
    replay_agrees(&log, set.clone());
    // Without the clock lines there is no pace: a replay needs them.
    let clock = |l: &&str| !l.contains(r#""type":"clock""#);
    let without = Vec::from_iter(log.lines().filter(clock)).join("\n");
    let moves = events::replay(&without, set, None).unwrap();
    let moves = moves.iter().map(Line::to_json);
    let moves = Vec::from_iter(moves.filter(|l| outputs(&l.as_str())));
    assert!(moves != Vec::from_iter(log.lines().filter(outputs)));
}

/// Right before each window the conductor is told which moment of the audio stream now is.
/// It is the moment that sounds in the room, less at most one chunk that is not handed over yet. The
/// sound that waited at the start, the decodes and the sound the device lost do not change it. Lost is
/// here more than the loop is behind. When the device loses less than that, nothing tells the loop
/// before its queue is empty again, and until then the moment told is later than the room's.
#[test]
fn the_conductor_is_told_which_moment_of_the_stream_now_is() {
    let events = on_a_wall_clock(paced());
    let mut windows = 0;
    for (i, (room, event)) in events.iter().enumerate() {
        if let Event::Input(Input::Window(_)) = event {
            windows += 1;
            let (at, Event::Input(Input::Clock(told))) = &events[i - 1] else {
                panic!("the clock comes first");
            };
            let told = told.as_millis() as u64;
            assert_eq!(at, room);
            assert!(told <= *room && *room < told + 100, "{told} at {room}");
        }
    }
    assert!(windows >= 8, "{windows} windows");
    let clocks = |(_, e): &&(u64, Event)| matches!(e, Event::Input(Input::Clock(_)));
    assert_eq!(events.iter().filter(clocks).count(), windows);
}

/// Without the pace nobody asks for that moment: no input, no line in the log.
#[test]
fn without_the_pace_the_conductor_is_told_no_moment() {
    let (ahead, off) = (
        ReaderConfig {
            pace: false,
            ..paced()
        },
        ReaderConfig {
            ahead: false,
            ..paced()
        },
    );
    for reader in [ReaderConfig::default(), ahead, off] {
        let events = on_a_wall_clock(reader);
        let clocks = |(_, e): &&(u64, Event)| matches!(e, Event::Input(Input::Clock(_)));
        assert_eq!(events.iter().filter(clocks).count(), 0);
    }
    let (_, log) = sung(&one_part(), ReaderConfig::default(), None, &[0, 1, 2, 3]);
    assert!(!log.contains(r#""type":"clock""#));
}

fn paced() -> ReaderConfig {
    ReaderConfig {
        ahead: true,
        pace: true,
        ..ReaderConfig::default()
    }
}

/// The log keeps that moment, in ms of the stream, on a line of its own before the window's, and a
/// replay hands it over again.
#[test]
fn a_clock_line_gives_a_replay_the_moment_of_the_stream() {
    let (_, log) = sung(&one_part(), paced(), None, &[0, 1, 2, 3]);
    let lines: Vec<serde_json::Value> = (log.lines())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let mut windows = 0;
    for pair in lines.windows(2) {
        assert_eq!(pair[0]["type"] == "clock", pair[1]["type"] == "window");
        if pair[1]["type"] == "window" {
            windows += 1;
            // A file has one clock: the time of a line is the moment of the stream.
            let t = pair[1]["t"].as_u64().unwrap();
            assert_eq!(pair[0], json!({ "v": 1, "t": t, "type": "clock", "at": t }));
        }
    }
    assert!(windows >= 5, "{windows} windows");
    let kind = Kind::Clock { at: 7012 };
    let told = Input::Clock(Duration::from_millis(7012));
    assert_eq!(events::input(&kind), Ok(Some(told)));
    assert!(!Line::new(0, kind).on_stdout());
}

/// Records every text the loop asks the recogniser to bias towards.
struct Biased<R> {
    inner: R,
    asked: Vec<String>,
}

impl<R: Recognizer> Recognizer for Biased<R> {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        self.inner.feed(pcm16k)
    }
    fn bias(&mut self, text: &str) {
        self.asked.push(text.to_string());
        self.inner.bias(text)
    }
    fn hop(&self) -> Duration {
        self.inner.hop()
    }
    fn gate(&mut self, open: bool) {
        self.inner.gate(open)
    }
}

/// After each goto the loop biases the recogniser
/// towards the slide it shows and the slide after it (`voxxad --bias`
/// then passes that text to Whisper), and at no other time.
#[test]
fn after_every_goto_the_loop_biases_towards_that_slide_and_the_next() {
    let v = verses();
    let answer = |n: usize| {
        Ok(match n {
            0 => v[0].clone(),
            2 => v[1].clone(),
            _ => String::new(),
        })
    };
    let mut recognizer = Biased {
        inner: Rolling::new(Numbered {
            answer,
            windows: Vec::new(),
        }),
        asked: Vec::new(),
    };
    let (events, _, _) = listen_with_recognizer(songs(), &service(), &mut recognizer, |_, _| {});
    let want: Vec<String> = (events.iter())
        .filter_map(|(_, e)| match e {
            Event::Action(
                Action::Goto {
                    slide_text,
                    next_slide_text,
                    ..
                },
                _,
            ) => Some(format!(
                "{slide_text} {}",
                next_slide_text.as_deref().unwrap_or_default()
            )),
            _ => None,
        })
        .collect();
    assert!(want.len() >= 2, "{want:?}");
    assert!(want[0].starts_with(&v[0]), "{want:?}");
    assert!(want[0].ends_with(&v[1]), "{want:?}");
    assert_eq!(recognizer.asked, want);
}

/// `voxxad --bias` turns biasing on, and nothing else does
/// (Whisper may echo its prompt, so it is off by default).
#[test]
fn voxxad_biases_whisper_only_with_the_bias_flag() {
    let args = |flags: &[&str]| cli::parse_args(flags.iter().map(|f| f.to_string())).unwrap();
    let plain = args(&["--setlist", SETLIST, "--stdin-audio", "x.wav", "--shadow"]);
    assert!(!cli::recognizer(&plain, Silent).bias_enabled);
    let biased = args(&["--setlist", SETLIST, "--bias"]);
    assert!(cli::recognizer(&biased, Silent).bias_enabled);
}

/// `--input <json>` reaches the input chain: two seconds of silence give
/// level lines with the flag and none without it; a bad value is refused.
#[test]
fn input_flag_reaches_the_chain() {
    let parse = |flags: &[&str]| cli::parse_args(flags.iter().map(|f| f.to_string()));
    assert!(parse(&["--shadow"]).unwrap().input.is_none());
    assert!(parse(&["--input", "{gain_db"]).is_err());
    let levels = |flags: &[&str]| {
        let (tx, rx) = mpsc::channel();
        for _ in 0..20 {
            tx.send(vec![0.0f32; 1600]).unwrap();
        }
        drop(tx);
        let base = Instant::now();
        let clock = |samples: u64| base + Duration::from_millis(samples / 16);
        let conductor = Mutex::new(Some(Conductor::new(songs(), SmartConfig::default())));
        let vad = Mutex::new(VadEngine::new());
        let mut count = 0;
        let sink = |_: Instant, e: Event| count += usize::from(matches!(e, Event::Trace(_)));
        let input = parse(flags).unwrap().input;
        let silent = &mut Rolling::new(Silent);
        let run = AtomicBool::new(true);
        listen::run(rx, &run, &vad, input, &conductor, silent, clock, sink);
        count
    };
    assert_eq!(levels(&["--input", r#"{"gain_db":6}"#]), 2);
    assert_eq!(levels(&["--shadow"]), 0);
}

/// Every decoder flag parses, no flag keeps what Whisper
/// ran before the flags, and a bad value is refused (named, never a panic).
#[test]
fn decoder_flags_parse_and_default_to_what_whisper_ran_before() {
    let parse = |flags: &[&str]| cli::parse_args(flags.iter().map(|f| f.to_string()));
    let none = DecoderSettings::default();
    assert_eq!(parse(&["--shadow"]).unwrap().decoder, none);
    let wire = json!({ "reuse_state": false, "temperature_inc": null, "max_tokens": null,
        "n_threads": null, "audio_ctx": null });
    assert_eq!(serde_json::to_value(&none).unwrap(), wire);
    let all = parse(&[
        "--reuse-state",
        "--temperature-inc",
        "0",
        "--max-tokens",
        "48",
        "--n-threads",
        "2",
        "--audio-ctx",
        "300",
    ]);
    let want = DecoderSettings {
        reuse_state: true,
        temperature_inc: Some(0.0),
        max_tokens: Some(48),
        n_threads: Some(2),
        audio_ctx: Some(300),
    };
    assert_eq!(all.unwrap().decoder, want);
    for one in [
        ["--max-tokens", "0"],
        ["--n-threads", "x"],
        ["--n-threads", "65"],
        ["--audio-ctx", "-1"],
        ["--audio-ctx", "1501"],
        ["--audio-ctx", "70000"],
        ["--temperature-inc", "-0.1"],
        ["--temperature-inc", "0.001"],
        ["--temperature-inc", "1e-12"],
        ["--temperature-inc", "nan"],
        ["--temperature-inc", "inf"],
        ["--temperature-inc", "x"],
    ] {
        let err = parse(&one).err().unwrap_or_default();
        assert!(err.starts_with(one[0]), "{one:?}: {err:?}");
    }
    // The edges whisper.cpp still takes are accepted.
    let edges = [
        "--n-threads",
        "64",
        "--audio-ctx",
        "1500",
        "--temperature-inc",
        "0.01",
    ];
    let edges = parse(&edges).unwrap().decoder;
    let got = (edges.n_threads, edges.audio_ctx, edges.temperature_inc);
    assert_eq!(got, (Some(64), Some(1500), Some(0.01)));
    assert_eq!(
        parse(&["--n-threads"]).err().unwrap(),
        "--n-threads needs a value"
    );
}

/// A replay takes no decoder flag, like `--shadow` and `--bias`.
#[test]
fn replay_refuses_the_decoder_flags() {
    for flags in [&["--reuse-state"][..], &["--max-tokens", "48"]] {
        let mut args = vec!["--replay", SESSION, "--setlist", SETLIST];
        args.extend(flags);
        let (stdout, ok) = voxxad(&args);
        assert!(!ok && stdout.contains("--replay takes only"), "{stdout}");
    }
}

/// The new `decoder` and `card_tries` keys on the start line and the `passes` and `amber` keys
/// on the stop line change nothing a replay does: the committed logs have
/// none of them and replay unchanged, and a log with them replays the same.
#[test]
fn replay_ignores_the_decoder_and_pass_keys_of_the_start_and_stop_lines() {
    let log = std::fs::read_to_string(SESSION).unwrap();
    let (first, rest) = log.split_once('\n').unwrap();
    let mut start: serde_json::Value = serde_json::from_str(first).unwrap();
    assert!(
        start["info"].get("decoder").is_none(),
        "a log from before the flags"
    );
    assert!(
        start["info"].get("card_tries").is_none(),
        "a log without card tries"
    );
    start["info"]["decoder"] = serde_json::to_value(DecoderSettings::default()).unwrap();
    start["info"]["card_tries"] = json!(3);
    let passes = json!({ "n": 40, "median": 410, "p95": 1180, "max": 1300 });
    let stop = status("stop", Some(json!({ "passes": passes, "amber": true })));
    let stop = Line::new(99_000, stop).to_json();
    let with = format!("{start}\n{}\n{stop}\n", rest.trim_end());
    assert_eq!(
        replay(&with, songs()).unwrap(),
        replay(&log, songs()).unwrap()
    );
}

/// The app's decoder is exactly what voxxad's booth flags parse to.
/// Base and Small hear 512 frames (10.24 s) of the encoder's 1,500; Tiny is known to get worse and
/// the larger ones are unmeasured, so they keep whisper.cpp's own.
#[test]
fn the_apps_decoder_is_voxxads_booth_flags() {
    let booth = "--temperature-inc 0 --max-tokens 48 --reuse-state";
    for (model, frames) in [
        (WhisperModel::Tiny, ""),
        (WhisperModel::Base, " --audio-ctx 512"),
        (WhisperModel::Small, " --audio-ctx 512"),
        (WhisperModel::Medium, ""),
        (WhisperModel::LargeV3Turbo, ""),
    ] {
        let flags = format!("{booth}{frames}");
        let parsed = cli::parse_args(flags.split(' ').map(String::from)).unwrap();
        assert_eq!(parsed.decoder, DecoderSettings::app(&model), "{model:?}");
    }
}
