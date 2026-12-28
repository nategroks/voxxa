//! The input chain (gain, 100 Hz high-pass,
//! level and hum numbers, the `degraded` flag) and the 300-4,000 Hz energy
//! gate in `vad/`. Every signal is made up in memory (sines and hiss); no
//! recording is read. Run with `cargo test --features cli`.

#[allow(dead_code)]
#[path = "../src/cli/voxxad/events.rs"]
mod events;

use events::{fingerprint, replay, status, Kind, Line, Recorder};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use voxxa_lib::input::{InputChain, InputConfig, Level};
use voxxa_lib::listen::{self, Event, Trace};
use voxxa_lib::transcription::{Decode, Rolling, Word};
use voxxa_lib::{Conductor, Setlist, SmartConfig, Song, VadEngine};

const RATE: f64 = 16_000.0;

/// `freqs` summed, equal parts, `db` dBFS rms in all.
fn tone(freqs: &[f64], db: f64, secs: f64) -> Vec<f32> {
    let a = 10f64.powf(db / 20.0) * (2.0 / freqs.len() as f64).sqrt();
    (0..(secs * RATE) as usize)
        .map(|n| {
            let sum: f64 = freqs
                .iter()
                .map(|f| (std::f64::consts::TAU * f * n as f64 / RATE).sin())
                .sum();
            (a * sum) as f32
        })
        .collect()
}

/// White hiss at `db` dBFS rms (xorshift, fixed seed).
fn hiss(db: f64, secs: f64) -> Vec<f32> {
    let (mut x, a) = (0x2545_f491_u32, 10f64.powf(db / 20.0) * 3f64.sqrt());
    (0..(secs * RATE) as usize)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            ((f64::from(x) / f64::from(u32::MAX) * 2.0 - 1.0) * a) as f32
        })
        .collect()
}

fn rms_db(x: &[f32]) -> f64 {
    10.0 * (x.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / x.len() as f64).log10()
}

/// The conditioned audio and every level line, with the audio in 100 ms chunks as `voxxad` sends it.
fn through(config: InputConfig, audio: &[f32]) -> (Vec<f32>, Vec<Level>) {
    let mut chain = InputChain::new(config);
    let (mut out, mut levels) = (audio.to_vec(), Vec::new());
    for chunk in out.chunks_mut(1600) {
        levels.extend(chain.process(chunk));
    }
    (out, levels)
}

#[test]
fn high_pass_removes_60hz_hum() {
    let hum = tone(&[60.0], -30.0, 3.0);
    let (out, _) = through(InputConfig::default(), &hum);
    let drop = rms_db(&hum[16000..]) - rms_db(&out[16000..]);
    assert!(drop > 17.0, "60 Hz fell only {drop:.1} dB");
    // A voice-band tone passes untouched, and the gain lifts it by exactly its dB.
    let voice = tone(&[440.0], -30.0, 3.0);
    let gain = InputConfig {
        gain_db: 12.0,
        ..Default::default()
    };
    let (out, _) = through(gain, &voice);
    let lift = rms_db(&out[16000..]) - rms_db(&voice[16000..]);
    assert!((lift - 12.0).abs() < 0.3, "gain +12 dB gave {lift:.2} dB");
}

#[test]
fn a_wild_gain_cannot_poison_the_numbers_or_the_audio() {
    for gain_db in [1e30_f32, -1e30, 0.0] {
        let config = InputConfig {
            gain_db,
            band_gate_db: None,
        };
        let (out, levels) = through(config, &tone(&[440.0], -30.0, 2.0));
        assert!(
            out.iter().all(|s| s.is_finite() && s.abs() <= 4.0),
            "{gain_db}"
        );
        let l = levels[1];
        assert!(
            [l.peak_db, l.rms_db, l.floor_db, l.hum_60]
                .iter()
                .all(|v| v.is_finite()),
            "{l:?}"
        );
        assert!(l.peak_db <= 0.0 && (0.0..=1.0).contains(&l.hum_60), "{l:?}");
    }
}

#[test]
fn a_level_line_reports_the_feed_once_per_second() {
    let gain = InputConfig {
        gain_db: 12.0,
        ..Default::default()
    };
    let (_, levels) = through(gain, &tone(&[440.0], -34.0, 2.5));
    assert_eq!(levels.len(), 2, "one line per whole second of audio");
    let l = levels[1];
    assert!(
        (l.rms_db + 22.0).abs() < 0.2 && (l.peak_db + 19.0).abs() < 0.3,
        "{l:?}"
    );
    // A tone with no quiet block has no floor to speak of: the floor is the tone's own level, which is degraded.
    assert!(
        (l.floor_db + 22.0).abs() < 0.5 && l.degraded && l.why == 1,
        "{l:?}"
    );
    assert!(l.hum_60 + l.hum_180 + l.hum_300 + l.hum_420 < 0.01, "{l:?}");
    // Digital silence is no floor and no hum, and not degraded.
    let (_, quiet) = through(InputConfig::default(), &[0.0; 32000]);
    assert_eq!(
        (quiet[1].floor_db, quiet[1].hum_60, quiet[1].degraded),
        (-120.0, 0.0, false)
    );
}

#[test]
fn degraded_flag_from_hum_share_and_floor() {
    let second = |audio: Vec<f32>| through(InputConfig::default(), &audio).1[1];
    // A quiet room (-60 dBFS) is not degraded.
    let clean = second(hiss(-60.0, 2.0));
    assert!(!clean.degraded && clean.why == 0, "{clean:?}");
    // Hum with a low floor: the share, not the level, flags it (reason 2).
    let hum = second(tone(&[60.0, 180.0], -55.0, 2.0));
    assert!(
        hum.hum_60 > 0.45 && hum.hum_180 > 0.45 && hum.floor_db < -50.0,
        "{hum:?}"
    );
    assert!(hum.degraded && hum.why == 2, "{hum:?}");
    // Hiss above the limit with no hum: the floor flags it (reason 1).
    let loud = second(hiss(-45.0, 2.0));
    assert!(loud.degraded && loud.why == 1, "{loud:?}");
    // A mute (digital silence) half a second long leaves the floor where it was: the seconds after it stay reason 1.
    let muted = [hiss(-45.0, 2.0), vec![0.0; 8000], hiss(-45.0, 1.5)].concat();
    let muted = through(InputConfig::default(), &muted).1;
    assert!(
        muted[2..].iter().all(|l| l.degraded && l.why == 1),
        "{muted:?}"
    );
    // The limits, as the guide for a degraded feed gives them.
    assert_eq!(
        (InputConfig::FLOOR_LIMIT_DB, InputConfig::HUM_LIMIT),
        (-50.0, 0.5)
    );
}

/// `InputChain::degraded()` is for a trigger that is not built yet, one that hears where a line begins: true
/// while any reason holds, so the trigger does not arm and words move the slide.
/// This pins that contract: the flag follows the feed second by second and the third reason (band energy in
/// the 200 ms before a line begins, which that trigger will note) holds until the next level line.
#[test]
fn onset_disarmed_while_degraded() {
    let armed = |chain: &InputChain, words_armed: bool| words_armed && !chain.degraded();
    let mut chain = InputChain::new(InputConfig::default());
    let seconds = |chain: &mut InputChain, audio: Vec<f32>| {
        let flags: Vec<bool> = (audio.chunks(16000))
            .map(|s| chain.process(&mut s.to_vec()).map(|l| l.degraded).unwrap())
            .collect();
        (flags, armed(chain, true))
    };
    assert_eq!(
        seconds(&mut chain, hiss(-60.0, 2.0)),
        (vec![false, false], true)
    );
    assert_eq!(
        seconds(&mut chain, tone(&[60.0, 180.0], -55.0, 1.0)),
        (vec![true], false)
    );
    assert_eq!(seconds(&mut chain, hiss(-60.0, 1.0)), (vec![false], true));
    chain.note_band_before_onset();
    assert!(chain.degraded() && !armed(&chain, true), "noted at once");
    assert_eq!(
        seconds(&mut chain, hiss(-60.0, 1.0)),
        (vec![true], false),
        "that second still carries it"
    );
    assert_eq!(
        seconds(&mut chain, hiss(-60.0, 1.0)),
        (vec![false], true),
        "and the next is clean"
    );
}

fn speaking(vad: &mut VadEngine, audio: &[f32]) -> bool {
    audio.chunks(1600).for_each(|c| vad.process(c));
    vad.is_in_speech()
}

#[test]
fn energy_gate_or_silero_opens_on_band_energy() {
    let mut vad = VadEngine::new();
    vad.set_band_gate(Some(-45.0));
    // A steady 400 + 800 + 1,200 Hz tone is no speech to Silero, but it is band energy over the gate.
    assert!(
        speaking(&mut vad, &tone(&[400.0, 800.0, 1200.0], -35.0, 1.0)),
        "the gate did not open"
    );
    // One broken sample does not shut it for the rest of the session.
    vad.process(&[f32::NAN; 512]);
    assert!(!speaking(&mut vad, &[0.0; 16000]));
    assert!(
        speaking(&mut vad, &tone(&[400.0, 800.0, 1200.0], -35.0, 1.0)),
        "a NaN shut the gate"
    );
    // Silence closes it again, and hum alone (mains hum at 60, 180, 300 and 420 Hz, -60 dBFS) never opens it.
    assert!(!speaking(&mut vad, &[0.0; 16000 * 2]));
    let mut vad = VadEngine::new();
    vad.set_band_gate(Some(-45.0));
    assert!(!speaking(
        &mut vad,
        &tone(&[60.0, 180.0, 300.0, 420.0], -60.0, 2.0)
    ));
}

#[test]
fn energy_gate_off_by_default() {
    // The same tone that opens the gate does nothing to an engine that was never given one, or whose gate was cleared.
    let tone = tone(&[400.0, 800.0, 1200.0], -35.0, 1.0);
    assert!(!speaking(&mut VadEngine::new(), &tone));
    let mut vad = VadEngine::new();
    vad.set_band_gate(Some(-45.0));
    vad.set_band_gate(None);
    assert!(!speaking(&mut vad, &tone));
    assert_eq!(
        InputConfig::default().band_gate_db,
        None,
        "the chain's own config has no gate either"
    );
    // A session with no config clears a gate an earlier session left on a shared engine (the GUI keeps one).
    let shared = Mutex::new(VadEngine::new());
    shared.blocking_lock().set_band_gate(Some(-45.0));
    let (_, rx) = mpsc::channel();
    let (run, conductor) = (AtomicBool::new(true), Mutex::new(None));
    let hears = &mut Rolling::new(Hears);
    listen::run(
        rx,
        &run,
        &shared,
        None,
        &conductor,
        hears,
        |_| Instant::now(),
        |_, _| {},
    );
    assert!(!speaking(&mut shared.into_inner(), &tone), "a stale gate");
}

/// Answers every hop with no words.
struct Hears;

impl Decode for Hears {
    fn decode(&mut self, _: &[f32], _: Option<&str>) -> anyhow::Result<Vec<Word>> {
        Ok(Vec::new())
    }
}

fn songs() -> Vec<Song> {
    let text = std::fs::read_to_string("tests/fixtures/voxxad/three-songs-setlist.json").unwrap();
    serde_json::from_str::<Setlist>(&text).unwrap().setlist
}

/// The shared loop at file speed over `audio`, as `voxxad` records it: the session log, and whether stdout saw a trace line.
fn session(audio: &[f32], input: Option<InputConfig>) -> (String, bool) {
    let (tx, rx) = mpsc::channel();
    audio
        .chunks(1600)
        .for_each(|c| tx.send(c.to_vec()).unwrap());
    drop(tx);
    let base = Instant::now();
    let clock = |samples: u64| base + Duration::from_millis(samples / 16);
    let setlist = songs();
    let start = json!({ "config": SmartConfig::default(), "setlist": fingerprint(&setlist) });
    let conductor = Mutex::new(Some(Conductor::new(setlist, SmartConfig::default())));
    let vad = Mutex::new(VadEngine::new());
    let mut log = format!("{}\n", Line::new(0, status("start", Some(start))).to_json());
    let (mut recorder, mut on_stdout) = (Recorder::new(base), false);
    let sink = |now: Instant, event: Event| {
        for line in recorder.lines(now, &event) {
            on_stdout |= matches!(line.kind, Kind::Trace(_)) && line.on_stdout();
            log.push_str(&line.to_json());
            log.push('\n');
        }
    };
    let run = AtomicBool::new(true);
    listen::run(
        rx,
        &run,
        &vad,
        input,
        &conductor,
        &mut Rolling::new(Hears),
        clock,
        sink,
    );
    (log, on_stdout)
}

/// What a replay must reproduce: the live run's action lines and conductor state lines.
fn outputs(line: &&str) -> bool {
    line.contains(r#""type":"action""#) || line.contains(r#""blank":"#)
}

fn replays_the_same_outputs(log: &str) {
    let again: Vec<String> = (replay(log, songs(), None).unwrap().iter())
        .map(Line::to_json)
        .collect();
    let again: Vec<&str> = again.iter().map(String::as_str).filter(outputs).collect();
    assert_eq!(again, log.lines().filter(outputs).collect::<Vec<_>>());
}

/// A made-up service: bursts of a voice-like tone with gaps of hiss, 8 s.
fn bursts() -> Vec<f32> {
    let burst = tone(&[400.0, 800.0, 1200.0], -30.0, 1.5);
    [
        hiss(-60.0, 1.0),
        burst.clone(),
        hiss(-60.0, 1.5),
        burst,
        hiss(-60.0, 2.5),
    ]
    .concat()
}

#[test]
fn input_chain_off_replays_byte_identical() {
    // No config: the loop never touches a sample and writes no trace line, so a log is what it was without the chain.
    let (log, _) = session(&bursts(), None);
    assert!(
        !log.contains(r#""type":"trace""#),
        "a trace line with the chain off"
    );
    assert_eq!(
        session(&bursts(), None).0,
        log,
        "the same audio gave another log"
    );
    replays_the_same_outputs(&log);
    // With the chain on the log gains one level line a second, and replay skips them: same outputs again.
    let (on, _) = session(&bursts(), Some(InputConfig::default()));
    assert_eq!(
        on.lines()
            .filter(|l| l.contains(r#""kind":"level""#))
            .count(),
        8
    );
    replays_the_same_outputs(&on);
}

#[test]
fn level_line_is_numbers_only() {
    let gain = InputConfig {
        gain_db: 12.0,
        band_gate_db: Some(-45.0),
    };
    let (log, on_stdout) = session(&bursts(), Some(gain));
    assert!(!on_stdout, "a trace line reached stdout");
    // The gate hears the bursts, so speech lines sit next to the level lines, and `t` never goes back.
    assert!(log.contains(r#""type":"speech""#));
    let t: Vec<u64> = (log.lines())
        .map(|l| serde_json::from_str::<Line>(l).unwrap().t)
        .collect();
    assert!(t.windows(2).all(|w| w[0] <= w[1]), "t went back: {t:?}");
    let traces: Vec<Line> = (log.lines())
        .map(|l| serde_json::from_str::<Line>(l).unwrap())
        .filter(|l| matches!(l.kind, Kind::Trace(_)))
        .collect();
    assert_eq!(traces.len(), 8);
    assert_eq!(
        traces.iter().map(|l| l.t).collect::<Vec<_>>(),
        [1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000]
    );
    for line in traces {
        let Kind::Trace(Trace::Level(level)) = &line.kind else {
            panic!("{line:?}")
        };
        let wire: Value = serde_json::from_str(&line.to_json()).unwrap();
        let keys: Vec<&str> = wire
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        for key in [
            "v", "t", "type", "kind", "peak_db", "rms_db", "floor_db", "hum_60", "hum_180",
            "hum_300", "hum_420", "degraded", "why",
        ] {
            assert!(keys.contains(&key), "{key} missing from {keys:?}");
        }
        for (key, value) in wire.as_object().unwrap() {
            let text = value.is_string();
            assert_eq!(text, key == "type" || key == "kind", "{key}: {value}");
        }
        assert!(
            level.peak_db.is_finite() && level.rms_db.is_finite() && level.floor_db.is_finite()
        );
    }
}
