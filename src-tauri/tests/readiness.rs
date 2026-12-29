//! The readiness row (the off-thread watchdog, the hold and
//! stop post-state, the service manifest, `--check-ready`). Fake drivers, a fake clock (the
//! `Instant`s are chosen) and a fake recogniser only: never the installed
//! voxxa, the real Presenter or the real FreeShow (the stub on a loopback port
//! of its own); the RDP value is injected; the canary is a committed
//! spoken prayer, and that test skips without the Tiny model (CI has none).

#[allow(dead_code)]
#[path = "common/freeshow_stub.rs"]
mod freeshow_stub;

use freeshow_stub::{State, Stub};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use voxxa_lib::evidence::reader::Order;
use voxxa_lib::gate::Following;
use voxxa_lib::input::InputConfig;
use voxxa_lib::listen::{self, Event, Trace};
use voxxa_lib::readiness::canary;
use voxxa_lib::readiness::check::{evaluate, statuses, App, CanaryResult, Inputs};
use voxxa_lib::readiness::cli::plan_is_today;
use voxxa_lib::readiness::heartbeat::{observe, Beat, Heartbeat};
use voxxa_lib::readiness::manifest::{backend_name, Diff, Manifest};
use voxxa_lib::readiness::watchdog::{self, Change, Watchdog, WatchdogConfig};
use voxxa_lib::readiness::Shared;
use voxxa_lib::setsource::SetCheck;
use voxxa_lib::transcription::{fallback, gpu::Backend, Hypothesis, Recognizer};
use voxxa_lib::{
    Conductor, PresenterKind, Sent, Setlist, SmartConfig, Song, TranscriptionEngine, VadEngine,
    WhisperModel,
};

const PASSWORD: &str = "stub-password";
const SETLIST: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/voxxad/three-songs-setlist.json"
);

fn voxxad_exe() -> &'static str {
    if !cfg!(feature = "cli") {
        panic!("run: cargo test --features cli");
    }
    env!("CARGO_BIN_EXE_voxxad")
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn hold(code: u8, value: f64) -> Change {
    Change {
        reason_code: code,
        value,
        action: 1,
    }
}

/// Everything green: a pinned device, FreeShow answering on loopback only, five songs that voxxa knows,
/// a fresh manifest, the HOLD test seen, both folders writable, no remote session.
fn green() -> Inputs {
    Inputs {
        device: Some("Desk USB input".into()),
        devices: vec!["Desk USB input".into(), "Laptop microphone".into()],
        peak_db: Some(-12.0),
        floor_db: Some(-60.0),
        hum: None,
        app: App {
            kind: "freeshow".into(),
            answering: Some(true),
            ..Default::default()
        },
        songs: 5,
        plan_date_ok: Some(true),
        statuses: vec![0; 5],
        manifest: Some(Diff::default()),
        manifest_age_days: Some(1.0),
        hold: 0,
        sessions_writable: true,
        reports_writable: true,
        remote: false,
        reboot_pending: Some(false),
        vram_mib: Some(800),
        canary: Some(CanaryResult {
            pass_ms: Some(400),
            expected_ms: Some(420),
            actions_ok: true,
        }),
        set: None,
    }
}

fn songs() -> Vec<Song> {
    let setlist: Setlist =
        serde_json::from_str(&std::fs::read_to_string(SETLIST).unwrap()).unwrap();
    setlist.setlist
}

/// The row "Songs I know" in the app: one entry for each song of the page, from what the memory
/// says. A song without an answer is new, so a folder that is late never makes the row green. One that
/// voxxa knows in part is not known either, and the page can tell it from the others.
#[test]
fn a_song_without_an_answer_is_new() {
    let row = |known: &[u8]| {
        let known = known.iter().map(|&code| (Order::default(), code));
        let report = evaluate(&Inputs {
            songs: 3,
            statuses: statuses(3, Vec::from_iter(known)),
            manifest: None,
            manifest_age_days: None,
            ..green()
        });
        let page = report.json();
        json!([page["rows"][3], page["new"], page["part"]])
    };
    let all_new = json!([[1, 3.0, 3.0], [0, 1, 2], []]);
    assert_eq!(row(&[]), all_new);
    assert_eq!(row(&[1]), all_new);
    assert_eq!(row(&[0]), json!([[1, 2.0, 3.0], [1, 2], []]));
    assert_eq!(row(&[1, 2, 0]), json!([[1, 2.0, 3.0], [0, 1], [1]]));
    assert_eq!(row(&[0, 0, 0]), json!([[0, null, null], [], []]));
    // The page's check, which no test can call, asks about the songs that the page holds, beside the
    // slides app, and before the check of the sound.
    let page = include_str!("../src/readiness/gui.rs");
    let (before, _) = page.split_once("spawn_blocking").unwrap();
    assert!(before.contains("let known = setsource::known_app(&state, &songs);"));
    assert!(before.contains("tokio::join!(setsource::check_app(&state), known)"));
    assert!(before.contains("let statuses = check::statuses(songs.len(), known);"));
    assert!(page.contains("Inputs { set, statuses, ..i }"));
}

/// The watchdog's hold (codes 5 and 6) is the only hold
/// there is: it reads as holding, a stop outranks it and survives its
/// clear, and the re-arm (4) clears both; 2, the stale-hold clear, clears it too.
#[test]
fn the_watchdogs_hold_is_the_one_hold_left() {
    let mut sent = Sent::default();
    assert_eq!(sent.follow(5), 5);
    assert_eq!(sent.following(), 1, "a watchdog hold reads as holding");
    assert_eq!(sent.follow(6), 6);
    assert_eq!(sent.following(), 0);
    // HOLD's codes (0 toggled, 1 on) hold nothing any more.
    sent.follow(0);
    sent.follow(1);
    assert_eq!(sent.following(), 0, "no operator HOLD");
    // The stale-hold clear releases the watchdog's hold; a persisting condition re-holds.
    sent.follow(5);
    sent.follow(2);
    assert_eq!(sent.following(), 0);
    // A stop outranks the hold and survives its clear; the re-arm clears both.
    sent.follow(5);
    sent.follow(3);
    assert_eq!(sent.following(), 2);
    sent.follow(6);
    assert_eq!(sent.following(), 2);
    sent.follow(5);
    sent.follow(4);
    assert_eq!(sent.following(), 0, "the re-arm clears both");
}

/// Voice heard after the last window and no window for the stall window: `decoder_stall`
/// holds; a window again clears it by itself after `clear_ms`; a persisting stall
/// re-trips; silence is no stall. `stall_ms` is pinned (the default is 20 s).
#[test]
fn watchdog_holds_when_no_window_while_voice_and_self_clears() {
    let t0 = Instant::now();
    let config = WatchdogConfig {
        stall_ms: 8000,
        clear_ms: 1000,
        ..Default::default()
    };
    let mut dog = Watchdog::new(config, t0);
    let beat = Beat {
        chunk: Some(t0 + ms(8400)),
        window: Some(t0 + ms(500)),
        voice: Some(t0 + ms(1000)),
        ..Default::default()
    };
    assert!(
        dog.tick(t0 + ms(8400), &beat, None, false).is_empty(),
        "7.4 s after the voice is not yet a stall"
    );
    let beat = Beat {
        chunk: Some(t0 + ms(9000)),
        ..beat
    };
    assert_eq!(
        dog.tick(t0 + ms(9000), &beat, None, false),
        [hold(2, 8000.0)]
    );
    assert!(dog.holding() && dog.active(2));
    // A decoded window again is healthy; the watchdog clears decoder_stall itself after clear_ms.
    let healthy = |t: u64| Beat {
        chunk: Some(t0 + ms(t)),
        window: Some(t0 + ms(t)),
        voice: Some(t0 + ms(1000)),
        ..Default::default()
    };
    assert!(dog
        .tick(t0 + ms(10_000), &healthy(10_000), None, false)
        .is_empty());
    assert!(dog.holding(), "healthy, not yet for clear_ms");
    let cleared = dog.tick(t0 + ms(11_100), &healthy(11_000), None, false);
    assert_eq!(
        (cleared.len(), cleared[0].reason_code, cleared[0].action),
        (1, 2, 0)
    );
    assert!(cleared[0].value >= 1000.0);
    assert!(!dog.holding());
    // A stall that persists holds again (the resume rule): voice after the last window, none for 8 s.
    let stall = Beat {
        chunk: Some(t0 + ms(30_000)),
        window: Some(t0 + ms(11_000)),
        voice: Some(t0 + ms(20_000)),
        ..Default::default()
    };
    assert_eq!(
        dog.tick(t0 + ms(30_000), &stall, None, false),
        [hold(2, 10_000.0)]
    );
    // Voice before the last window is silence since: nothing is owed, no stall.
    dog.resume();
    assert!(dog
        .tick(t0 + ms(31_000), &healthy(31_000), None, false)
        .is_empty());
    assert!(!dog.holding());
}

/// Nobody sings for a while: before the service, in a prayer, while the desk is muted. The listener has nothing
/// to do then, so its last window is old when the next song begins. That is no stall: the slides of the
/// song's first ten seconds would be held. A listener that then really hangs is still found.
#[test]
fn the_first_voice_after_a_silence_is_no_stall() {
    let t0 = Instant::now();
    let at = |t: u64| Some(t0 + ms(t));
    // The last window (none yet, or 300 s before), then a voice from 301.3 s on that no window answers.
    for window in [None, at(1000)] {
        let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
        let beat = |t: u64, voice, window| Beat {
            chunk: at(t),
            voice,
            window,
            ..Default::default()
        };
        // It ticks through the silence, as it does in a service. An old voice has its answer.
        let old = window.and(at(900));
        for t in (1500..=301_000).step_by(500) {
            let quiet = dog.tick(t0 + ms(t), &beat(t, old, window), None, false);
            assert!(quiet.is_empty(), "silence at {t}: {quiet:?}");
        }
        let first = dog.tick(
            t0 + ms(301_300),
            &beat(301_300, at(301_290), window),
            None,
            false,
        );
        assert!(first.is_empty() && !dog.holding(), "{first:?}");
        // The voice goes on and no window comes: held 20 s after that voice, not before.
        for t in (301_500..321_000).step_by(500) {
            let on = dog.tick(t0 + ms(t), &beat(t, at(t), window), None, false);
            assert!(on.is_empty(), "voice at {t}: {on:?}");
        }
        assert_eq!(
            dog.tick(
                t0 + ms(321_500),
                &beat(321_500, at(321_500), window),
                None,
                false
            ),
            [hold(2, 20_210.0)]
        );
    }
}

/// A cough or a hum is a voice for the detector, and the listener finds no word in it, so no window ever answers
/// it. The real loop listens on for five seconds after a voice. From then on nobody waits for that one any more: else
/// the slides would be held in the silence, and still when the next song begins. Until then the count goes on, also
/// over a breath: a singer whose words can't be made out is what this hold tells.
#[test]
fn a_voice_without_words_is_waited_for_until_it_is_over() {
    let shared = Arc::new(Shared::default());
    let run = Arc::new(AtomicBool::new(true));
    let (tx, rx) = mpsc::channel();
    let rx = shared.relay(rx);
    let loop_thread = std::thread::spawn({
        let (shared, run) = (shared.clone(), run.clone());
        move || {
            let conductor = Conductor::new(songs(), SmartConfig::default());
            let conductor = tokio::sync::Mutex::new(Some(conductor));
            let vad = tokio::sync::Mutex::new(VadEngine::new());
            // The gate on the level makes a voice of a plain tone.
            let input = Some(InputConfig {
                band_gate_db: Some(-40.0),
                ..Default::default()
            });
            let (mut ears, sink) = (shared.timed(Sleeper(ms(10))), shared.observe(|_, _| {}));
            let clock = |_| Instant::now();
            listen::run(rx, &run, &vad, input, &conductor, &mut ears, clock, sink)
        }
    });
    // `n` pieces of 100 ms each, as fast as a microphone gives them.
    let sound = |loud: f32, n: usize| {
        for _ in 0..n {
            let tone = |i: u16| loud * (std::f32::consts::TAU * f32::from(i) / 16.0).sin();
            tx.send(Vec::from_iter((0..1600).map(tone))).unwrap();
            std::thread::sleep(ms(100));
        }
    };
    // Whether the slides would be held if things stayed as they are for 20 s.
    let waits = || {
        let (now, beat) = (Instant::now(), shared.heartbeat.beat());
        let mut dog = Watchdog::new(WatchdogConfig::default(), now);
        for t in [0, 20_000] {
            dog.tick(now + ms(t), &beat, None, false);
        }
        dog.active(2)
    };
    sound(0.0, 5);
    assert!(!waits(), "no voice yet");
    sound(0.3, 10);
    assert!(waits(), "a voice, and no words");
    sound(0.0, 20);
    assert!(waits(), "a breath is not the end");
    let over = (0..100).any(|_| {
        sound(0.0, 1);
        !waits()
    });
    assert!(over, "12 s of silence, and the voice is still waited for");
    run.store(false, Ordering::SeqCst);
    loop_thread.join().unwrap();
}

/// The defaults fit a 4-core PC: slow at 4 s (4 × HOP),
/// stall at 20 s; the other thresholds are unchanged.
#[test]
fn watchdog_defaults_fit_a_4_core_pc() {
    let d = WatchdogConfig::default();
    assert_eq!((d.slow_p95_ms, d.stall_ms), (4000, 20_000));
    assert_eq!(
        (d.gap_ms, d.sound_no_words_ms, d.clear_ms),
        (2000, 30_000, 10_000)
    );
}

/// The hold's name for `get_status`: 2 STOP, else the watchdog's reason (the code the
/// thread set), 0 none; `follow` clears the reason with the flag. 1, the operator's HOLD, never
/// comes again.
#[test]
fn hold_reason_names_the_hold() {
    let mut sent = Sent::default();
    assert_eq!(sent.hold_reason(), 0);
    sent.follow(5);
    sent.set_watchdog_reason(4);
    assert_eq!(
        (sent.following(), sent.hold_reason()),
        (1, 4),
        "a named watchdog hold"
    );
    sent.follow(6);
    assert_eq!(sent.hold_reason(), 0, "cleared with the flag");
    sent.follow(1);
    assert_eq!(sent.hold_reason(), 0, "no operator HOLD to name");
    sent.follow(5);
    sent.set_watchdog_reason(5);
    sent.follow(3);
    assert_eq!(sent.hold_reason(), 2, "a stop outranks every hold");
    // The re-arm drops the stop, the watchdog flag and its reason.
    sent.follow(4);
    assert_eq!(sent.hold_reason(), 0);
}

/// Pass times whose p95 over the window passes 1,500 ms: `slow` holds; the
/// clear comes by itself once the window holds only fast passes for `clear_ms`.
#[test]
fn watchdog_holds_when_pass_time_p95_over_1500ms() {
    let t0 = Instant::now();
    let config = WatchdogConfig {
        p95_window_ms: 5000,
        clear_ms: 1000,
        slow_p95_ms: 1500,
        ..Default::default()
    };
    let hb = Heartbeat::default();
    let window = ms(config.p95_window_ms);
    for i in 0..10 {
        hb.pass(t0 + ms(1000 + i * 100), 1600);
    }
    assert_eq!(hb.p95_ms(t0 + ms(2000), window), Some(1600));
    let mut dog = Watchdog::new(config, t0);
    let beat = Beat {
        chunk: Some(t0 + ms(2000)),
        ..Default::default()
    };
    let p95 = hb.p95_ms(t0 + ms(2000), window);
    assert_eq!(
        dog.tick(t0 + ms(2000), &beat, p95, false),
        [hold(3, 1600.0)]
    );
    // Fast passes only inside the window: healthy from t0 + 9 s; the clear after clear_ms.
    for i in 0..10 {
        hb.pass(t0 + ms(8000 + i * 100), 300);
    }
    let at = |t: u64| hb.p95_ms(t0 + ms(t), window);
    assert_eq!(at(9000), Some(300));
    let beat = Beat {
        chunk: Some(t0 + ms(9000)),
        ..Default::default()
    };
    assert!(dog.tick(t0 + ms(9000), &beat, at(9000), false).is_empty());
    assert!(dog.holding(), "healthy, not yet for clear_ms");
    let beat = Beat {
        chunk: Some(t0 + ms(10_500)),
        ..Default::default()
    };
    let cleared = dog.tick(t0 + ms(10_500), &beat, at(10_500), false);
    assert_eq!(cleared.len(), 1);
    assert_eq!((cleared[0].reason_code, cleared[0].action), (3, 0));
    assert!(cleared[0].value >= 1000.0);
    assert!(!dog.holding());
    // No pass inside the window: nothing to measure.
    assert_eq!(hb.p95_ms(t0 + ms(100_000), window), None);
}

/// The limits are times, so at two passes a second they hold the slide where they do at
/// one, to within a hop: never for healthy passes, 20 s after a decoder's last window, and at the first
/// pass of one that is always slow. One thing takes longer. `slow` is a share of the passes (p95), and
/// twice the passes hide a stuck one better: the second of 4.5 s within 30 s holds at one pass a second,
/// at two it takes a third, and holds while that one runs.
#[test]
fn the_watchdogs_limits_mean_the_same_at_two_passes_a_second() {
    // When (ms) and why 90 s of speech are first held. A pass is due every `hop` ms, starts once the
    // one before it has ended and takes `cost(start)`; the loop skips what it is behind with.
    let first_hold = |hop: u64, cost: &dyn Fn(u64) -> u64| {
        let t0 = Instant::now();
        let hb = Heartbeat::default();
        let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
        let (mut due, mut start, mut heard) = (hop, hop, 0);
        for t in (500..=90_000).step_by(500) {
            while start + cost(start) <= t {
                heard = start + cost(start);
                hb.pass(t0 + ms(heard), cost(start) as u32);
                due = (due + hop).max(heard.saturating_sub(hop).next_multiple_of(hop));
                start = due.max(heard);
            }
            let (now, window) = (Some(t0 + ms(t)), Some(t0 + ms(heard)));
            let beat = Beat {
                chunk: now,
                voice: now,
                window,
                words: window,
                ..Default::default()
            };
            let p95 = hb.p95_ms(t0 + ms(t), ms(30_000));
            if let Some(held) = dog.tick(t0 + ms(t), &beat, p95, false).first() {
                return Some((t, held.reason_code));
            }
        }
        None
    };
    let both = |cost: &dyn Fn(u64) -> u64| [1000, 500].map(|hop| first_hold(hop, cost));
    assert_eq!(both(&|_| 270), [None, None]);
    // Its last window ends at 19,270 and at 19,770 ms.
    let hangs = |start| [270, 1_000_000][usize::from(start >= 20_000)];
    assert_eq!(both(&hangs), [Some((39_500, 2)), Some((40_000, 2))]);
    assert_eq!(both(&|_| 4500), [Some((5500, 3)), Some((5000, 3))]);
    let stuck = |start| [270, 4500][usize::from([40_000, 50_000, 60_000].contains(&start))];
    assert_eq!(both(&stuck), [Some((54_500, 3)), Some((63_500, 3))]);
}

/// RMS over the floor by 10 dB for 30 s with no words: `sound_no_words`
/// holds; words restart the span; only Resume clears it.
#[test]
fn watchdog_holds_on_sound_without_words_30s() {
    let t0 = Instant::now();
    let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
    let loud = |t: u64| Beat {
        chunk: Some(t0 + ms(t)),
        rms_db: Some(-20.0),
        floor_db: Some(-60.0),
        ..Default::default()
    };
    assert!(dog.tick(t0, &loud(0), None, false).is_empty());
    assert!(dog
        .tick(t0 + ms(29_000), &loud(29_000), None, false)
        .is_empty());
    assert_eq!(
        dog.tick(t0 + ms(30_000), &loud(30_000), None, false),
        [hold(4, 30.0)]
    );
    assert!(
        dog.tick(t0 + ms(40_000), &loud(40_000), None, false)
            .is_empty(),
        "no second hold line"
    );
    assert!(dog.holding());
    // Quiet for clear_ms (10 s) is healthy, so the watchdog clears sound_no_words itself.
    let quiet_at = |t: u64| Beat {
        chunk: Some(t0 + ms(t)),
        rms_db: Some(-58.0),
        floor_db: Some(-60.0),
        ..Default::default()
    };
    assert!(dog
        .tick(t0 + ms(45_000), &quiet_at(45_000), None, false)
        .is_empty());
    assert!(dog.holding(), "healthy, not yet for clear_ms");
    let cleared = dog.tick(t0 + ms(55_500), &quiet_at(55_500), None, false);
    assert_eq!(
        (cleared.len(), cleared[0].reason_code, cleared[0].action),
        (1, 4, 0)
    );
    assert!(!dog.holding());
    dog.resume();
    // Words inside the span restart it: 31 s of sound with words at 25 s is 6 s without words.
    let mut with_words = loud(31_000);
    with_words.words = Some(t0 + ms(25_000));
    assert!(dog
        .tick(t0 + ms(31_000), &with_words, None, false)
        .is_empty());
    assert!(!dog.holding());
    // Sound within 10 dB of the floor is not "sound".
    let mut quiet = loud(70_000);
    quiet.rms_db = Some(-55.0);
    assert!(dog.tick(t0 + ms(70_000), &quiet, None, false).is_empty());
    // Without the level line (the input chain off) the signal never fires.
    let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
    let none = Beat {
        chunk: Some(t0 + ms(90_000)),
        ..Default::default()
    };
    assert!(dog.tick(t0 + ms(90_000), &none, None, false).is_empty());
}

/// No audio chunk for 2 s: `audio_gap` holds (with its gap in ms); 10 s of
/// chunks clear it by itself; a closed source is never a gap.
#[test]
fn watchdog_holds_on_audio_gap_2s() {
    let t0 = Instant::now();
    let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
    let chunk = |t: u64| Beat {
        chunk: Some(t0 + ms(t)),
        ..Default::default()
    };
    assert!(dog.tick(t0 + ms(1900), &chunk(0), None, false).is_empty());
    assert_eq!(
        dog.tick(t0 + ms(2100), &chunk(0), None, false),
        [hold(1, 2100.0)]
    );
    assert!(dog.active(1));
    // Chunks again: healthy from 3 s on; the clear 10 s later.
    assert!(dog
        .tick(t0 + ms(3000), &chunk(2900), None, false)
        .is_empty());
    assert!(dog
        .tick(t0 + ms(12_900), &chunk(12_800), None, false)
        .is_empty());
    assert!(dog.holding());
    let cleared = dog.tick(t0 + ms(13_100), &chunk(13_000), None, false);
    assert_eq!(
        (cleared.len(), cleared[0].reason_code, cleared[0].action),
        (1, 1, 0)
    );
    assert!(cleared[0].value >= 10_000.0);
    assert!(!dog.holding());
    // The file ended or the device was lost: the source is closed, no gap is counted.
    let closed = Beat {
        chunk: Some(t0 + ms(13_000)),
        closed: true,
        ..Default::default()
    };
    assert!(dog.tick(t0 + ms(60_000), &closed, None, false).is_empty());
    // No chunk ever: the gap counts from the start.
    let mut fresh = Watchdog::new(WatchdogConfig::default(), t0);
    assert_eq!(
        fresh.tick(t0 + ms(2500), &Beat::default(), None, false),
        [hold(1, 2500.0)]
    );
}

/// A recogniser whose every feed sleeps: the loop thread is blocked in the decoder.
struct Sleeper(Duration);

impl Recognizer for Sleeper {
    fn feed(&mut self, _: &[f32]) -> Vec<Hypothesis> {
        std::thread::sleep(self.0);
        Vec::new()
    }
    fn bias(&mut self, _: &str) {}
    fn hop(&self) -> Duration {
        ms(500)
    }
}

/// The loop skips by the recogniser's own hop, also through the heartbeat's wrapper.
#[test]
fn the_heartbeat_wrapper_passes_the_hop_on() {
    assert_eq!(Shared::default().timed(Sleeper(ms(0))).hop(), ms(500));
}

/// A recogniser whose second feed ends with another listener: 1 the graphics card failed, 0 it is back.
struct Failing(u8, u8);

impl Recognizer for Failing {
    fn feed(&mut self, _: &[f32]) -> Vec<Hypothesis> {
        self.0 += 1;
        std::thread::sleep(ms([20, 200][usize::from(self.0 > 1)]));
        Vec::new()
    }
    fn bias(&mut self, _: &str) {}
    fn hop(&self) -> Duration {
        ms(500)
    }
    fn changed(&self) -> Option<fallback::Change> {
        (self.0 == 2).then(|| fallback::Change {
            action: self.1,
            ..Default::default()
        })
    }
}

/// A pass of 6 s that ended with a fault says nothing of how fast the next listener is, and must not hold the
/// slide for 30 s.
#[test]
fn the_pass_in_which_the_card_failed_is_not_in_the_watchdogs_times() {
    let shared = Shared::default();
    let mut timed = shared.timed(Failing(0, 1));
    let mut slow = || {
        timed.feed(&[]);
        let p95 = shared.heartbeat.p95_ms(Instant::now(), ms(30_000));
        (p95 >= Some(200), timed.changed().is_some())
    };
    assert_eq!(slow(), (false, false));
    assert_eq!(slow(), (false, true));
    assert_eq!(slow(), (true, false), "as slow, and no fault");
}

/// The processor was too slow and the slide is held. Once the card listens again its own times count, so the hold
/// ends after the ten good seconds, and not when the last slow pass is half a minute old. Nothing is forgotten when the
/// card fails: else one slow pass of the processor would be enough for a hold.
#[test]
fn the_slow_passes_of_the_processor_are_forgotten_when_the_card_is_back() {
    for (action, held) in [(0, false), (1, true)] {
        let shared = Shared::default();
        let t0 = Instant::now();
        (0..3).for_each(|_| shared.heartbeat.pass(t0, 4300));
        let p95 = |now| shared.heartbeat.p95_ms(now, ms(30_000));
        let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
        dog.tick(t0, &Beat::default(), p95(t0), false);
        assert!(dog.active(3));
        shared.timed(Failing(1, action)).feed(&[]);
        for s in [1, 11] {
            let now = t0 + ms(s * 1000);
            dog.tick(now, &Beat::default(), p95(now), false);
        }
        assert_eq!(dog.active(3), held, "{action}");
    }
}

/// The real loop with a recogniser that sleeps 400 ms per chunk: the relay
/// stamps the eight chunks as they arrive, then nothing arrives while the
/// loop is inside `feed`, and the watchdog thread holds (`Sent::follow(5)`)
/// while the loop thread is still blocked. Its lines reach the sink after the
/// block, and the flag is released when the session ends.
#[test]
fn watchdog_runs_while_decoder_blocks() {
    let shared = Arc::new(Shared::default());
    let sent = Arc::new(tokio::sync::Mutex::new(Sent::default()));
    let run = Arc::new(AtomicBool::new(true));
    let seen: Arc<Mutex<Vec<Change>>> = Arc::default();
    let (tx, rx) = mpsc::channel();
    let rx = shared.heartbeat.relay(rx);
    for _ in 0..8 {
        tx.send(vec![0.0f32; 16_000]).unwrap();
    }
    let loop_thread = std::thread::spawn({
        let (shared, run, seen) = (shared.clone(), run.clone(), seen.clone());
        move || {
            let song: Song = serde_json::from_value(json!({ "title": "Alpha Hymn", "slides": [{ "id": 0, "text": "alpha bravo charlie" }] })).unwrap();
            let conductor =
                tokio::sync::Mutex::new(Some(Conductor::new(vec![song], SmartConfig::default())));
            let vad = tokio::sync::Mutex::new(VadEngine::new());
            let base = Instant::now();
            let clock = move |n: u64| base + Duration::from_millis(n / 16);
            let sink = observe(shared.heartbeat.clone(), |_, event| {
                if let Event::Trace(Trace::Watchdog(c)) = event {
                    seen.lock().unwrap().push(c);
                }
            });
            listen::run(
                rx,
                &run,
                &vad,
                None,
                &conductor,
                &mut Sleeper(ms(400)),
                clock,
                sink,
            );
        }
    });
    let config = WatchdogConfig {
        gap_ms: 300,
        tick_ms: 50,
        clear_ms: 200,
        ..Default::default()
    };
    let dog = watchdog::spawn_with(config, shared.clone(), sent.clone(), run.clone(), || false);
    let held = (0..30).find(|_| {
        std::thread::sleep(ms(100));
        sent.blocking_lock().following() == 1
    });
    assert!(
        held.is_some(),
        "the watchdog held within 3 s while the loop was blocked"
    );
    assert!(
        !loop_thread.is_finished(),
        "the loop was still inside the decoder"
    );
    // The hold's line reaches the sink with the loop's next event (the chunk after the hold).
    let logged = |c: &Change| c.reason_code == 1 && c.action == 1;
    let drained = (0..30).find(|_| {
        std::thread::sleep(ms(100));
        seen.lock().unwrap().iter().any(logged)
    });
    assert!(
        drained.is_some(),
        "the hold line reached the sink: {:?}",
        seen.lock().unwrap()
    );
    run.store(false, Ordering::SeqCst);
    drop(tx);
    loop_thread.join().unwrap();
    dog.join().unwrap();
    assert_eq!(
        sent.blocking_lock().following(),
        0,
        "released at the session's end"
    );
}

/// Wait up to `ms` for `cond`, polled every 10 ms.
fn until(ms: u64, mut cond: impl FnMut() -> bool) -> bool {
    (0..ms / 10).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        cond()
    })
}

/// The app keeps one `Shared` for its life, so each session's relay starts the heartbeat afresh:
/// the last session's close, voice and windows do not carry over (a closed source would turn
/// `audio_gap` off for the rest of the day; a stale voice that no window answered would trip
/// `decoder_stall` at once). A late close from the last session's relay does not reach the new one.
#[test]
fn each_session_starts_from_a_fresh_heartbeat() {
    let shared = Shared::default();
    let (tx, rx) = mpsc::channel();
    let out = shared.relay(rx);
    tx.send(vec![0.0f32; 160]).unwrap();
    out.recv().unwrap();
    (shared.heartbeat).see(&Event::Input(listen::Input::Window(Vec::new())));
    let b = shared.heartbeat.beat();
    assert!(b.window.is_some() && b.words.is_none(), "{b:?}");
    shared.heartbeat.see(&Event::Input(listen::Input::Speech));
    drop((tx, out));
    assert!(
        until(2000, || shared.heartbeat.beat().closed),
        "the first source closed"
    );
    // The next session: nothing of the last one is left.
    let (tx2, rx2) = mpsc::channel::<Vec<f32>>();
    let (tx3, rx3) = mpsc::channel::<Vec<f32>>();
    let _old = shared.relay(rx3);
    let _new = shared.relay(rx2);
    let b = shared.heartbeat.beat();
    assert!(
        !b.closed && b.chunk.is_none() && b.voice.is_none() && b.window.is_none(),
        "{b:?}"
    );
    drop(tx3);
    std::thread::sleep(ms(300));
    assert!(
        !shared.heartbeat.beat().closed,
        "an older relay's close does not end this session"
    );
    // So the new session's watchdog sees a gap again.
    let t0 = Instant::now();
    let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
    let beat = shared.heartbeat.beat();
    assert_eq!(
        dog.tick(t0 + ms(2500), &beat, None, false),
        [hold(1, 2500.0)]
    );
    drop(tx2);
}

/// Resume (`/resume`, HOLD off) releases the watchdog's flag in `Sent`; when the cause is still
/// there the watchdog trips again on its next tick and must hold the slide again, not only log it.
#[test]
fn resume_while_the_cause_persists_holds_again() {
    let shared = Arc::new(Shared::default());
    let sent = Arc::new(tokio::sync::Mutex::new(Sent::default()));
    let run = Arc::new(AtomicBool::new(true));
    let config = WatchdogConfig {
        tick_ms: 20,
        gap_ms: 600_000,
        ..Default::default()
    };
    // A remote session that does not end: reason 5, cleared only by Resume.
    let dog = watchdog::spawn_with(config, shared.clone(), sent.clone(), run.clone(), || true);
    assert!(
        until(2000, || sent.blocking_lock().following() == 1),
        "held"
    );
    // Resume as `set_following(2)` applies it: `Sent` first, then the readiness state.
    let op = sent.blocking_lock().follow(2);
    shared.operator(op, true);
    assert_eq!(sent.blocking_lock().following(), 0);
    assert!(
        until(2000, || sent.blocking_lock().following() == 1),
        "the persisting cause holds the slide again"
    );
    let lines = shared.heartbeat.take_changes();
    let holds = lines.iter().filter(|c| c.reason_code == 5 && c.action == 1);
    assert_eq!(holds.count(), 2, "{lines:?}");
    run.store(false, Ordering::SeqCst);
    dog.join().unwrap();
    assert_eq!(
        sent.blocking_lock().following(),
        0,
        "released at the session's end"
    );
}

/// The trace line is numbers only, under `kind: watchdog`.
#[test]
fn the_watchdog_trace_line_carries_numbers_only() {
    let line = serde_json::to_value(Trace::Watchdog(hold(3, 1620.0))).unwrap();
    assert_eq!(
        line,
        json!({ "kind": "watchdog", "reason_code": 3, "value": 1620.0, "action": 1 })
    );
    let event = hold(1, 2100.0).event(1_764_000_000_000);
    assert_eq!(event["kind"], "watchdog");
    assert_eq!(
        event
            .as_object()
            .unwrap()
            .values()
            .filter(|v| !v.is_number())
            .count(),
        1
    );
}

/// After STOP FOLLOWING in a session, the big button re-arms only on a Ready
/// since the stop (the re-arm is the gate's rule,
/// every cell in `tests/gate.rs`); the operator codes reach the gate through
/// here. The health code stays `/state`'s; Resume reaches the watchdog once.
#[test]
fn a_stop_in_a_session_needs_a_ready_since_and_resume_reaches_the_watchdog() {
    let shared = Shared::default();
    let manual = || shared.gate.admit(Instant::now(), Following::Manual);
    shared
        .gate
        .checking()
        .done(true, PresenterKind::Keystroke, None);
    shared.operator(2, true);
    assert!(manual().is_ok(), "Resume voids nothing");
    shared.operator(3, true);
    assert!(
        manual().is_err(),
        "every stop in a session asks for a check"
    );
    shared.checked(2);
    assert_eq!(shared.health(), 2);
    shared
        .gate
        .checking()
        .done(true, PresenterKind::Keystroke, None);
    assert!(manual().is_ok(), "a Ready since the stop re-arms");
    assert!(shared.take_resume() && !shared.take_resume());
}

/// The big button is the way past the
/// watchdog's hold. A watchdog hold, then STOP, then the big button through the gate and its
/// counted op 4, applied as the app applies it (`Sent::rearm`, then `Shared::operator`): on a
/// Ready verdict the re-arm clears the watchdog's hold and resets the watchdog (the `resume` flag);
/// on Not ready no op 4 runs and both stay as they were.
#[test]
fn the_rearm_after_a_watchdog_hold_clears_it_only_on_ready() {
    for ready in [true, false] {
        let (shared, mut sent) = (Shared::default(), Sent::default());
        sent.follow(5);
        let op = sent.follow(3);
        shared.operator(op, true);
        let before = sent;
        shared
            .gate
            .checking()
            .done(ready, PresenterKind::FreeShow, None);
        if shared.gate.admit(Instant::now(), Following::Manual).is_ok() {
            let noted = sent.stops();
            let op = sent.rearm(noted).unwrap();
            shared.operator(op, true);
        }
        match ready {
            true => assert_eq!(sent.following(), 0, "the watchdog's hold went with STOP"),
            false => assert_eq!(sent, before, "no op 4: STOP and the watchdog's hold stand"),
        }
        assert_eq!(shared.take_resume(), ready, "watchdog reset, {ready}");
    }
}

/// The manifest diff: another build, backend or FreeShow version is red. Another voice model alone is a
/// note: what voxxa learned with the old one counts all the same. The file round-trips and holds hashes
/// and indices only.
#[test]
fn manifest_mismatch_is_red_for_the_build_and_a_note_for_the_model() {
    let songs = songs();
    let now = |version: &str, model: &str, freeshow: &str| {
        let (config, freeshow) = (SmartConfig::default(), Some(freeshow.into()));
        let mut m = Manifest::now(
            version,
            model.into(),
            &config,
            &songs,
            freeshow,
            None,
            1_000,
        );
        m.backend = "cpu".into();
        m
    };
    let old = now("0.1.0", "abc123", "1.6.7");
    assert_eq!(old.songs.len(), 3);
    assert!(old.songs.iter().all(|s| s.fp.len() == 16));
    // The check itself: the `manifest` row, its number saying which (1 build, 2 model, 4 backend,
    // 8 FreeShow), and the top line, which is as red as the worst row; an ordinary Start stays allowed.
    let checked = |now: &Manifest| {
        let report = evaluate(&Inputs {
            manifest: Some(old.diff(now)),
            ..green()
        });
        assert!(report.can_start);
        let lines = report.lines();
        format!("{}, {}", lines[10], lines[11])
    };
    let mut backend = old.clone();
    backend.backend = "another".into();
    for (now, says) in [
        (old.clone(), "manifest 0 0 green, top 1 1 green"),
        (
            now("0.2.0", "abc123", "1.6.7"),
            "manifest 3 1 red, top 3 1 red",
        ),
        (
            now("0.1.0", "other", "1.6.7"),
            "manifest 1 2 amber, top 2 1 amber",
        ),
        (backend, "manifest 3 4 red, top 3 1 red"),
        (
            now("0.1.0", "abc123", "1.6.8"),
            "manifest 3 8 red, top 3 1 red",
        ),
        (
            now("0.2.0", "other", "1.6.7"),
            "manifest 3 3 red, top 3 1 red",
        ),
    ] {
        assert_eq!(checked(&now), says);
    }
    // Written and read back; the file holds no title or word.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("m.json");
    old.write(&path).unwrap();
    assert_eq!(Manifest::read(&path).unwrap(), old);
    let text = std::fs::read_to_string(&path).unwrap();
    let mut v: Value = serde_json::from_str(&text).unwrap();
    let mut strings = Vec::new();
    collect_strings(&v, &mut strings);
    for s in &strings {
        assert!(s.len() <= 16, "{s:?}");
        assert!(!s.contains(' '), "{s:?}");
    }
    assert!(!songs.iter().any(|s| text.contains(&s.title)));
    // One from the time when it also said which songs were confirmed: it opens, and says that no more.
    v["songs"][0]["practice_fp"] = json!("0123456789abcdef");
    v["songs"][0]["status"] = json!("promoted");
    std::fs::write(&path, v.to_string()).unwrap();
    assert_eq!(Manifest::read(&path).unwrap(), old);
}

/// The manifest names where the model ran: a rehearsal on the graphics card and a service on the processor
/// differ. A check that loads no model cannot know it, and what nobody knows is no difference.
#[test]
fn a_rehearsal_on_the_card_and_a_service_on_the_processor_differ() {
    let now = |backend: Option<Backend>, old: Option<&Manifest>| {
        let config = SmartConfig::default();
        let mut m = Manifest::now("0.1.0", "abc123".into(), &config, &[], None, old, 1_000);
        m.backend = backend_name(backend, old);
        m
    };
    let rehearsal = now(Some(Backend::Vulkan), None);
    let service = now(Some(Backend::Cpu), Some(&rehearsal));
    assert_eq!([&*rehearsal.backend, &*service.backend], ["vulkan", "cpu"]);
    let diff = rehearsal.diff(&service);
    assert!(diff.backend && diff.red, "{diff:?}");
    let unknown = now(None, None);
    for (then, today) in [
        (&rehearsal, &now(Some(Backend::Vulkan), Some(&rehearsal))),
        (&rehearsal, &now(None, Some(&rehearsal))),
        (&rehearsal, &unknown),
        (&unknown, &service),
    ] {
        assert_eq!(then.diff(today), Diff::default(), "{then:?} {today:?}");
    }
    // The trial recording runs through a `voxxad` with a model, whose start line says where.
    let start = json!({ "type": "status", "state": "start", "info": { "backend": "vulkan" } });
    let heard = |line: &Value| canary::parse(&line.to_string(), 0).backend;
    assert_eq!(heard(&start).as_deref(), Some("vulkan"));
    assert_eq!(heard(&json!({ "type": "status", "state": "stop" })), None);
}

fn collect_strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) => out.push(s.clone()),
        Value::Array(a) => a.iter().for_each(|x| collect_strings(x, out)),
        Value::Object(m) => m.values().for_each(|x| collect_strings(x, out)),
        _ => {}
    }
}

/// `SM_REMOTESESSION` injected as true: the hidden row is red, the page's
/// health is red, and the watchdog holds with reason 5; never by opening a
/// remote session.
#[test]
fn remote_session_is_red() {
    let report = evaluate(&Inputs {
        remote: true,
        ..green()
    });
    assert_eq!(
        (report.hidden[0].code, report.hidden[0].value),
        (3, Some(1.0))
    );
    assert_eq!(report.hidden[0].colour(0), "red");
    assert_eq!(report.health, 3);
    assert!(
        report.can_start,
        "the Slides-app row is green: the tech lead's row does not block"
    );
    assert!(
        report.lines().iter().any(|l| l == "remote_session 3 1 red"),
        "{:?}",
        report.lines()
    );
    let fine = evaluate(&green());
    assert_eq!((fine.hidden[0].code, fine.health), (0, 1));
    let t0 = Instant::now();
    let mut dog = Watchdog::new(WatchdogConfig::default(), t0);
    let beat = Beat {
        chunk: Some(t0),
        ..Default::default()
    };
    assert_eq!(dog.tick(t0, &beat, None, true), [hold(5, 1.0)]);
    let beat = Beat {
        chunk: Some(t0 + ms(60_000)),
        ..Default::default()
    };
    assert!(
        dog.tick(t0 + ms(60_000), &beat, None, false).is_empty(),
        "clears on Resume only"
    );
    dog.resume();
    assert!(!dog.holding());
    let later = Beat {
        chunk: Some(t0 + ms(61_000)),
        ..Default::default()
    };
    assert_eq!(
        dog.tick(t0 + ms(61_000), &later, None, true),
        [hold(5, 1.0)]
    );
}

/// No device, or one the host does not list, is a red Sound row; "Default" is a note when it gives a
/// level (Windows may choose another one next time) and red when it gives none; a listed name with a
/// sample is green, quiet or hum.
#[test]
fn the_default_input_is_a_note_while_it_gives_a_level() {
    let sound = |i: Inputs| evaluate(&i).rows[0];
    assert_eq!(
        sound(Inputs {
            device: None,
            ..green()
        })
        .code,
        3
    );
    assert_eq!(
        sound(Inputs {
            device: Some("Default".into()),
            ..green()
        })
        .code,
        5
    );
    let default = evaluate(&Inputs {
        device: Some("default".into()),
        peak_db: Some(-30.0),
        ..green()
    });
    assert_eq!(
        (default.rows[0].code, default.health, default.can_start),
        (5, 2, true),
        "the wrong input comes before a quiet one"
    );
    assert_eq!(
        sound(Inputs {
            device: Some("Default".into()),
            peak_db: None,
            ..green()
        })
        .code,
        3,
        "nothing heard"
    );
    assert_eq!(
        sound(Inputs {
            device: Some("Webcam".into()),
            ..green()
        })
        .code,
        3
    );
    assert_eq!(
        sound(Inputs {
            peak_db: None,
            ..green()
        })
        .code,
        3,
        "no sample is red"
    );
    assert_eq!(sound(green()).code, 0);
    assert_eq!(sound(green()).value, Some(-12.0));
    assert_eq!(
        sound(Inputs {
            peak_db: Some(-30.0),
            ..green()
        })
        .code,
        1,
        "quiet"
    );
    assert_eq!(
        sound(Inputs {
            floor_db: Some(-35.0),
            ..green()
        })
        .code,
        2,
        "the floor within 30 dB is hum"
    );
    assert_eq!(
        sound(Inputs {
            hum: Some(true),
            ..green()
        })
        .code,
        2
    );
    let report = evaluate(&Inputs {
        device: None,
        ..green()
    });
    assert_eq!(
        (report.health, report.can_start),
        (3, true),
        "a red mic does not block Start"
    );
    assert_eq!(report.rows[0].colour(0), "red");
}

/// The page's rule and the printed lines: the worst colour wins, grey is a
/// note, only a red Slides-app row disables Start; Practice is never red.
#[test]
fn the_rows_colours_and_the_top_line() {
    let g = evaluate(&green());
    assert_eq!(g.rows.map(|r| r.code), [0, 0, 0, 0, 0, 0]);
    assert_eq!((g.health, g.can_start), (1, true));
    assert_eq!(g.lines().last().unwrap(), "top 1 1 green");
    let not_yet = evaluate(&Inputs { hold: 5, ..green() });
    assert_eq!((not_yet.rows[4].colour(4), not_yet.health), ("grey", 2));
    let app_down = evaluate(&Inputs {
        app: App {
            kind: "freeshow".into(),
            answering: Some(false),
            ..Default::default()
        },
        ..green()
    });
    assert_eq!(
        (app_down.rows[1].code, app_down.can_start, app_down.health),
        (3, false, 3)
    );
    let lan = evaluate(&Inputs {
        app: App {
            kind: "freeshow".into(),
            answering: Some(true),
            lan_answers: true,
            ..Default::default()
        },
        ..green()
    });
    assert_eq!((lan.rows[1].code, lan.can_start), (2, true));
    let presenter = evaluate(&Inputs {
        app: App {
            kind: "freeshow".into(),
            answering: Some(true),
            presenter_running: true,
            ..Default::default()
        },
        ..green()
    });
    assert_eq!(
        presenter.rows[1].code, 0,
        "the sentence of 1 is for voxxa's own keys; FreeShow answers, Presenter open or not"
    );
    // Another app that only gets key presses: nothing tells voxxa whether it is there.
    let blind = evaluate(&Inputs {
        app: App {
            kind: "keys".into(),
            ..Default::default()
        },
        ..green()
    });
    assert_eq!(
        (blind.rows[1].code, blind.health, blind.can_start),
        (5, 2, true)
    );
    let keys = evaluate(&Inputs {
        app: App {
            kind: "keystroke".into(),
            presenter_running: true,
            ..Default::default()
        },
        ..green()
    });
    assert_eq!((keys.rows[1].code, keys.can_start), (1, true));
    let elevated = evaluate(&Inputs {
        app: App {
            kind: "keystroke".into(),
            presenter_running: true,
            elevated: Some(true),
            ..Default::default()
        },
        ..green()
    });
    assert_eq!((elevated.rows[1].code, elevated.can_start), (4, false));
    let no_songs = evaluate(&Inputs {
        songs: 0,
        statuses: Vec::new(),
        ..green()
    });
    assert_eq!((no_songs.rows[2].code, no_songs.rows[3].code), (3, 2));
    let last_week = evaluate(&Inputs {
        plan_date_ok: Some(false),
        ..green()
    });
    assert_eq!(last_week.rows[2].code, 2);
    let one = evaluate(&Inputs {
        statuses: vec![0, 0, 0, 0, 1],
        ..green()
    });
    assert_eq!((one.rows[2].code, one.rows[3].code), (0, 1));
    // The set against FreeShow now. Missing before changed before long, each with its
    // count; no songs loaded still wins. Missing and changed are red and block Start
    // (`can_start` is the gate's list); long slides are a note. The CLI line carries code and count.
    let set = |missing: usize, changed, long| {
        evaluate(&Inputs {
            set: Some(SetCheck {
                missing: (2..2 + missing).collect(),
                late: 0,
                changed,
                long,
            }),
            ..green()
        })
    };
    let missing = set(2, 1, 1);
    assert_eq!(
        (missing.rows[2].code, missing.rows[2].value),
        (6, Some(2.0))
    );
    assert_eq!(
        (missing.rows[2].colour(2), missing.health, missing.can_start),
        ("red", 3, false)
    );
    assert_eq!(missing.lines()[2], "songs 6 2 red");
    assert_eq!(
        missing.json()["missing"],
        json!([2, 3]),
        "places in the list, no title"
    );
    let changed = set(0, 3, 1);
    assert_eq!(
        (changed.rows[2].code, changed.rows[2].value),
        (7, Some(3.0))
    );
    let long = set(0, 0, 4);
    assert_eq!((long.rows[2].code, long.rows[2].value), (8, Some(4.0)));
    assert_eq!((changed.health, changed.can_start), (3, false));
    assert_eq!(
        (long.health, long.can_start),
        (2, true),
        "a slide over 3 lines never blocks Start"
    );
    assert_eq!(long.lines()[2], "songs 8 4 amber");
    let agreed = set(0, 0, 0);
    assert_eq!(
        (agreed.rows[2].code, agreed.health),
        (0, 1),
        "a set that agrees is the green row"
    );
    let empty = evaluate(&Inputs {
        songs: 0,
        statuses: Vec::new(),
        set: Some(SetCheck {
            missing: vec![0],
            ..SetCheck::default()
        }),
        ..green()
    });
    assert_eq!(empty.rows[2].code, 3, "no songs loaded comes first");
    // Songs FreeShow sent no answer for: red and no start, after the missing ones and before the
    // changed ones. A FreeShow that does not answer at all is the row above alone.
    let late = |missing: usize, answering| {
        evaluate(&Inputs {
            app: App {
                kind: "freeshow".into(),
                answering,
                ..App::default()
            },
            set: Some(SetCheck {
                missing: (0..missing).collect(),
                late: 2,
                changed: 1,
                long: 1,
            }),
            ..green()
        })
    };
    let some = late(0, Some(true));
    assert_eq!(
        (some.lines()[2].as_str(), some.health),
        ("songs 9 2 red", 3)
    );
    assert!(!some.can_start);
    assert_eq!(late(1, Some(true)).rows[2].code, 6);
    let closed = late(0, Some(false));
    assert_eq!((closed.rows[1].code, closed.rows[2].code), (3, 0));
    assert!(!closed.can_start);
    let log = evaluate(&Inputs {
        reports_writable: false,
        ..green()
    });
    assert_eq!((log.rows[5].code, log.health), (3, 3));
    let vram = evaluate(&Inputs {
        vram_mib: Some(1900),
        ..green()
    });
    assert_eq!((vram.hidden[2].code, vram.health), (3, 3));
    let slow = evaluate(&Inputs {
        canary: Some(CanaryResult {
            pass_ms: Some(700),
            expected_ms: Some(400),
            actions_ok: true,
        }),
        ..green()
    });
    assert_eq!(slow.hidden[3].code, 3, "1.5 x the manifest's pass time");
    let wrong = evaluate(&Inputs {
        canary: Some(CanaryResult {
            pass_ms: Some(400),
            expected_ms: Some(400),
            actions_ok: false,
        }),
        ..green()
    });
    assert_eq!(wrong.hidden[3].code, 3);
    let not_measured = evaluate(&Inputs {
        vram_mib: None,
        canary: None,
        reboot_pending: None,
        ..green()
    });
    assert_eq!(not_measured.health, 1);
    assert_eq!(
        not_measured.json()["hidden"][2],
        json!(["vram_mib", 0, Value::Null])
    );
    // The page's shape.
    let v = g.json();
    assert_eq!(v["rows"].as_array().unwrap().len(), 6);
    assert_eq!(v["rows"][0], json!([0, -12.0, Value::Null]));
    assert_eq!((&v["new"], &v["missing"]), (&json!([]), &json!([])));
    assert_eq!(
        one.json()["new"],
        json!([4]),
        "a place in the list, no title"
    );
    assert_eq!(v["health"], 1);
    // Every printed line is a name, a code, a number or "-", and a colour.
    for line in g.lines() {
        let parts: Vec<&str> = line.split(' ').collect();
        assert_eq!(parts.len(), 4, "{line}");
        assert!(parts[1].parse::<u8>().is_ok(), "{line}");
        assert!(parts[2] == "-" || parts[2].parse::<f64>().is_ok(), "{line}");
    }
    assert_eq!(g.lines().len(), 12);
}

/// The date check and the canary's parser.
#[test]
fn the_plan_date_and_the_canary_parser() {
    let today = time::Date::from_calendar_date(2026, time::Month::December, 3).unwrap();
    assert_eq!(
        plan_is_today(
            &Path::new("services").join("2026-12-03-1000.setlist.json"),
            today
        ),
        Some(true)
    );
    assert_eq!(
        plan_is_today(Path::new("20261203-1000.json"), today),
        Some(true)
    );
    assert_eq!(
        plan_is_today(Path::new("2026-11-26-1000.setlist.json"), today),
        Some(false)
    );
    assert_eq!(
        plan_is_today(Path::new("three-songs-setlist.json"), today),
        None
    );
    let stdout = "{\"v\":1,\"t\":100,\"type\":\"action\",\"action\":\"goto\",\"song\":1,\"slide\":0,\"global\":4,\"title\":\"x\"}\n\
        {\"v\":1,\"t\":200,\"type\":\"hypothesis\",\"text\":\"alpha\"}\n\
        {\"v\":1,\"t\":300,\"type\":\"action\",\"action\":\"goto\",\"song\":1,\"slide\":1,\"global\":5,\"title\":\"x\"}\n\
        {\"v\":1,\"t\":400,\"type\":\"status\",\"state\":\"stop\",\"info\":{\"passes\":{\"n\":2,\"median\":410,\"p95\":930,\"max\":930}}}\n";
    let c = canary::parse(stdout, 1234);
    assert_eq!(c.actions, [(1, 0), (1, 1)]);
    assert_eq!((c.pass_p95_ms, c.wall_ms), (Some(930), 1234));
}

/// `voxxad --check-ready` on a made-up church (the example setlist, the
/// FreeShow stub on its own loopback port, temp folders, injected system
/// values): every item prints a code, a number and a colour, the stub sees
/// the two getters of a connect and no move, the manifest is written and then
/// diffed, and `--rdp 1` turns the hidden row red. Nothing was ever sung here.
#[test]
fn check_ready_dispatches_nothing() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("manifest.json");
    let run = |extra: &[&str]| {
        let mut args: Vec<String> = [
            "--check-ready",
            "--setlist",
            SETLIST,
            "--presenter",
            "freeshow",
            "--host",
            "localhost",
            "--seconds",
            "0",
            "--rdp",
            "0",
            "--vram-mib",
            "500",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        args.extend(["--port".to_string(), stub.port().to_string()]);
        args.extend([
            "--log-dir".to_string(),
            dir.path().to_str().unwrap().to_string(),
        ]);
        args.extend([
            "--report-dir".to_string(),
            dir.path().to_str().unwrap().to_string(),
        ]);
        args.extend([
            "--framework".to_string(),
            dir.path().join("practice").to_str().unwrap().to_string(),
        ]);
        args.extend(extra.iter().map(|s| s.to_string()));
        let out = Command::new(voxxad_exe())
            .args(&args)
            .env("VOXXA_FS_KEY", PASSWORD)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let first = run(&["--write-manifest", manifest.to_str().unwrap()]);
    let mut lines: Vec<&str> = first.lines().collect();
    assert_eq!(lines.len(), 13, "{first}");
    // What was read of the memory: the times a song was sung, and the lines that could not be read.
    assert_eq!(lines.remove(11), "framework 0 0", "{first}");
    for line in &lines {
        let parts: Vec<&str> = line.split(' ').collect();
        assert_eq!(parts.len(), 4, "{line}");
        assert!(
            parts[1].parse::<u8>().is_ok() && (parts[2] == "-" || parts[2].parse::<f64>().is_ok()),
            "{line}"
        );
    }
    assert!(lines.contains(&"slides_app 0 1 green"), "{first}");
    assert!(
        lines.contains(&"sound 3 - red"),
        "no device is pinned: {first}"
    );
    assert!(lines.contains(&"hold_test 1 0 amber"), "{first}");
    assert!(lines.contains(&"log 0 1 green"), "{first}");
    assert!(lines.contains(&"manifest 0 - green"), "{first}");
    assert!(lines.contains(&"remote_session 0 0 green"), "{first}");
    assert!(lines.contains(&"vram_mib 0 500 green"), "{first}");
    assert!(
        lines.contains(&"practice 1 3 amber") && lines.contains(&"songs 0 3 green"),
        "nothing was sung yet, so all three are new: {first}"
    );
    assert!(lines.last().unwrap().starts_with("top 3 1 red"), "{first}");
    // The check asked FreeShow the two getters of a connect and moved nothing.
    let actions = stub.actions();
    assert_eq!(actions, ["get_output", "get_shows"], "{actions:?}");
    // The manifest written holds the songs by fingerprint. The second run diffs it; every song is still
    // new, since no manifest says what voxxa knows.
    let m = Manifest::read(&manifest).unwrap();
    assert_eq!(m.songs.len(), 3);
    let second = run(&["--manifest", manifest.to_str().unwrap()]);
    assert!(
        second.contains("practice 1 3 amber") && second.contains("songs 0 3 green"),
        "{second}"
    );
    assert!(second.contains("manifest 0 0 green"), "{second}");
    assert_eq!(stub.actions().len(), 4, "a connect per run, nothing else");
    // A rehearsal on another build: the manifest line is red (1) and so is the top line.
    let mut other = m.clone();
    other.version = "0.0.1".into();
    other.write(&manifest).unwrap();
    let third = run(&["--manifest", manifest.to_str().unwrap()]);
    assert!(third.contains("manifest 3 1 red"), "{third}");
    assert!(third.lines().last().unwrap().starts_with("top 3 1 red"));
    // `--rdp 1`: the hidden row is red; `--json` is the page's shape.
    let remote = run(&["--rdp", "1", "--json"]);
    let v: Value = serde_json::from_str(remote.trim()).unwrap();
    assert_eq!(v["hidden"][0], json!(["remote_session", 3, 1.0]));
    assert_eq!(v["health"], 3);
    assert_eq!(v["rows"].as_array().unwrap().len(), 6);
    assert_eq!(v["new"], json!([0, 1, 2]));
    // Presenter as the app: the keys-only row is amber when the process runs, red when it does not.
    let keys = run(&["--presenter", "keystroke"]);
    assert!(
        keys.contains("slides_app 3 0 red") || keys.contains("slides_app 1 1 amber"),
        "{keys}"
    );
}

/// What voxxa knows of a song is what it heard of it: with a folder in which all three were sung the row
/// is green, though the manifest names none of them. A line that cannot be read is counted, not hidden.
#[test]
fn check_ready_knows_the_songs_that_were_sung() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name).to_str().unwrap().to_string();
    let set: Setlist = serde_json::from_str(&std::fs::read_to_string(SETLIST).unwrap()).unwrap();
    let mut lines = String::from("not a line of ours\n");
    for (n, song) in set.setlist.iter().enumerate() {
        let sung = |slide| json!({ "slide": slide, "first": 9_000 * slide, "last": 9_000 * slide + 8_000, "words": [] });
        let run = json!({
            "v": 1, "id": format!("sung-{n}"), "day": "2027-01-03", "kind": "rehearsal",
            "title": "", "by": "another model",
            "slides": Vec::from_iter(song.slides.iter().map(|slide| &slide.text)),
            "sung": Vec::from_iter((0..song.slides.len()).map(sung)),
        });
        lines += &format!("{run}\n");
    }
    std::fs::create_dir(at("practice")).unwrap();
    std::fs::write(at("practice/sung-2027-01-03-1000.jsonl"), lines).unwrap();
    // Of a rehearsal with another voice model, and other songs.
    let (config, build) = (SmartConfig::default(), env!("CARGO_PKG_VERSION"));
    let old = Manifest::now(build, "another".into(), &config, &[], None, None, 1_000);
    old.write(Path::new(&at("manifest.json"))).unwrap();
    let run = |extra: &[&str]| {
        let out = Command::new(voxxad_exe())
            .args(["--check-ready", "--setlist", SETLIST, "--seconds", "0"])
            .args(["--rdp", "0", "--log-dir", &at(""), "--report-dir", &at("")])
            .args(["--manifest", &at("manifest.json")])
            .args(["--framework", &at("practice")])
            .args(extra)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let text = run(&[]);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[3].starts_with("practice 0 "), "{text}");
    assert_eq!(
        lines[10..12],
        ["manifest 1 2 amber", "framework 3 1"],
        "{text}"
    );
    let page: Value = serde_json::from_str(&run(&["--json"])).unwrap();
    assert_eq!([&page["new"], &page["part"]], [&json!([]), &json!([])]);
    assert_eq!(page["framework"], json!([3, 1]));
}

/// A committed spoken prayer, its lines as the set's slides, through the live
/// build and follower, in the budget, its actions and pass time written to the manifest and matched on
/// the next check. Skips without the Tiny model (CI has none). It needs a quiet computer: beside other
/// heavy work it can go over its time. Then run it alone (CONTRIBUTING.md, Run the tests).
#[test]
fn the_canary_replays_the_spoken_prayer_within_budget() {
    let engine = TranscriptionEngine::new();
    if !engine.is_model_downloaded(&WhisperModel::Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not in {:?}", engine.model_dir());
        return;
    }
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/voxxad");
    let recording: PathBuf = (std::fs::read_dir(&fixtures).unwrap().flatten())
        .map(|e| e.path())
        .find(|p| p.file_stem().and_then(|s| s.to_str()) == Some("prayer-second-voice"))
        .expect("the committed spoken prayer");
    let dir = tempfile::tempdir().unwrap();
    // The prayer written for voxxa: what the voice says.
    let set = json!({ "setlist": [{ "title": "Prayer", "slides": [
        { "id": 0, "text": "Let us pray.\nFather, thank you for this morning and for everyone gathered here." },
        { "id": 1, "text": "Quiet our hearts as we listen, and help us to love one another this week.\nWe ask this in the name of Jesus. Amen." },
    ] }] });
    let setlist = dir.path().join("setlist.json");
    std::fs::write(&setlist, set.to_string()).unwrap();
    let manifest = dir.path().join("manifest.json");
    let base = [
        "--check-ready",
        "--setlist",
        setlist.to_str().unwrap(),
        "--model",
        "tiny",
        "--seconds",
        "0",
        "--rdp",
        "0",
        "--budget",
        "90",
    ];
    let run = |extra: &[&str]| {
        let mut args: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        args.extend([
            "--canary".to_string(),
            recording.to_str().unwrap().to_string(),
        ]);
        for folder in ["--log-dir", "--report-dir", "--framework"] {
            args.extend([folder.to_string(), dir.path().to_str().unwrap().to_string()]);
        }
        args.extend(extra.iter().map(|s| s.to_string()));
        let began = Instant::now();
        let out = Command::new(voxxad_exe()).args(&args).output().unwrap();
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            began.elapsed(),
        )
    };
    // The budget here is three times the check's default of 30 s: the other tests of this file run at
    // the same time, and the canary's two Whisper runs share the cores with them.
    let (first, took) = run(&["--write-manifest", manifest.to_str().unwrap()]);
    let slow = "run this test alone on a quiet computer (CONTRIBUTING.md)";
    assert!(took < Duration::from_secs(120), "{took:?}: {slow}");
    let canary = first
        .lines()
        .find(|l| l.starts_with("canary_ms "))
        .expect(&first);
    assert!(
        canary.starts_with("canary_ms 0 ") && canary.ends_with(" green"),
        "{canary}: {slow}"
    );
    let m = Manifest::read(&manifest).unwrap();
    assert!(cfg!(feature = "gpu-vulkan") || m.backend == "cpu", "{m:?}");
    assert!(
        !m.canary_actions.is_empty(),
        "the recording moved the follower"
    );
    assert!(m.canary_actions.iter().all(|&(song, _)| song == 0));
    let (second, _) = run(&["--manifest", manifest.to_str().unwrap()]);
    let again = second
        .lines()
        .find(|l| l.starts_with("canary_ms "))
        .expect(&second);
    assert!(
        again.starts_with("canary_ms 0 "),
        "the same actions on the second run: {again}"
    );
}
