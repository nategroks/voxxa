//! The start gate (`voxxa_lib::gate`). S1 the pure rule over its whole
//! cross product, S2 the blocking list, S3 the gate's record through its own methods,
//! S10 (the Manual re-arm's input step, timing and branch), S12 the model hash it keeps. S4's
//! races are `tests/gate_start.rs`; S5, S6 and S11 (the HTTP start and router) `tests/gate_http.rs`.
//! Expected values are written as literal rows, never recomputed with the gate's own predicate.

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use voxxa_lib::flags::{MAX_DETAIL, MAX_TEXT};
use voxxa_lib::gate::{allows, decide, inputs, model_hash, Following, Gate, Step};
use voxxa_lib::gate::{Verdict, Way, CHECK_TIMEOUT, FOLLOWING_MSG, NO_READY_MSG, TIMED_OUT};
use voxxa_lib::readiness::check::{evaluate, App, Inputs, Row};
use voxxa_lib::readiness::heartbeat::Beat;
use voxxa_lib::transcription::{self, TranscriptionEngine};
use voxxa_lib::{PresenterKind, Sent, Sessions};

/// The app's engine, behind the lock the live loop's decoder takes for each pass.
type Engine = tokio::sync::Mutex<TranscriptionEngine>;

/// The gate's epoch in every S1 state: a change after a Ready left that Ready one or two behind.
const EPOCH: u64 = 7;

/// One check state as `decide` sees it: the last verdict (ready, age in ms, epoch
/// behind the gate's). C1's running check has cleared the last one; C5a-g, C6 and C7 differ only
/// in why they are Not ready, which S2 and S3 pin; C8 and C9 only in their non-blocking rows.
fn state(id: &str) -> Option<(bool, u64, u64)> {
    match id {
        "C0" | "C1" => None,
        "C2" | "C8" | "C9" => Some((true, 0, 0)),
        "C2'" => Some((true, 59_999, 0)),
        "C3" => Some((true, 60_000, 0)),
        "C3'" => Some((true, 3_600_000, 0)),
        // A load, a Refresh, a STOP in a session, a mic change: one bump; a reconnect: two.
        "C4a" | "C4b" | "C4d" | "C4e" => Some((true, 0, 1)),
        "C4c" => Some((true, 0, 2)),
        _ => Some((false, 0, 0)),
    }
}

/// The expected outcome per cell, one row per state. Columns: the window way, then HTTP;
/// within each, Off, Following and Manual; within each, no ticket pending, then one pending.
/// S Start, R Refuse, C RunCheck, P CheckRunning, F Following.
const CELLS: [(&str, &str); 22] = [
    ("C0", "RRFFRR CPFFCP"),
    ("C1", "RRFFRR CPFFCP"),
    ("C2", "SSFFSS SPFFSP"),
    ("C2'", "SSFFSS SPFFSP"),
    ("C3", "RRFFRR CPFFCP"),
    ("C3'", "RRFFRR CPFFCP"),
    ("C4a", "RRFFRR CPFFCP"),
    ("C4b", "RRFFRR CPFFCP"),
    ("C4c", "RRFFRR CPFFCP"),
    ("C4d", "RRFFRR CPFFCP"),
    ("C4e", "RRFFRR CPFFCP"),
    ("C5a", "RRFFRR CPFFCP"),
    ("C5b", "RRFFRR CPFFCP"),
    ("C5c", "RRFFRR CPFFCP"),
    ("C5d", "RRFFRR CPFFCP"),
    ("C5e", "RRFFRR CPFFCP"),
    ("C5f", "RRFFRR CPFFCP"),
    ("C5g", "RRFFRR CPFFCP"),
    ("C6", "RRFFRR CPFFCP"),
    ("C7", "RRFFRR CPFFCP"),
    ("C8", "SSFFSS SPFFSP"),
    ("C9", "SSFFSS SPFFSP"),
];

fn letter(step: Step) -> char {
    match step {
        Step::Start => 'S',
        Step::Refuse => 'R',
        Step::RunCheck => 'C',
        Step::CheckRunning => 'P',
        Step::Following => 'F',
    }
}

#[test]
fn every_way_in_against_every_check_state_and_mode() {
    // Way 2 x state 22 x following 3 x ticket 2 = 264 cells.
    let now = Instant::now() + Duration::from_secs(7_200);
    let mut cells = 0;
    for (id, row) in CELLS {
        let last = state(id).map(|(ready, age, behind)| Verdict {
            ready,
            at: now - Duration::from_millis(age),
            epoch: EPOCH - behind,
        });
        let mut got = String::new();
        for way in [Way::Window, Way::Http] {
            for mode in [Following::Off, Following::On, Following::Manual] {
                for pending in [false, true] {
                    got.push(letter(decide(way, last, EPOCH, now, mode, pending)));
                    cells += 1;
                }
            }
            got.push(' ');
        }
        assert_eq!(got.trim_end(), row, "{id}");
    }
    assert_eq!(cells, 264);
}

#[test]
fn a_ready_counts_under_60_s_and_not_at_60() {
    // "under 60 s" is `now - at < 60 s`, pinned at both sides of the edge.
    let at = Instant::now();
    let ready = Some(Verdict {
        ready: true,
        at,
        epoch: 0,
    });
    let start = |ms| {
        decide(
            Way::Window,
            ready,
            0,
            at + Duration::from_millis(ms),
            Following::Off,
            false,
        )
    };
    assert_eq!(start(59_999), Step::Start);
    assert_eq!(start(60_000), Step::Refuse);
}

/// Six rows, all green, then `row` set to `code`.
fn rows(row: usize, code: u8) -> [Row; 6] {
    let mut rows = [Row {
        code: 0,
        value: None,
        extra: None,
    }; 6];
    rows[row].code = code;
    rows
}

#[test]
fn only_the_blocking_rows_refuse_a_start() {
    // Per row, the codes that block (false) and the ones that stay under Ready (true).
    // Rows: 0 Sound, 1 Slides app, 2 Songs, 3 Practice, 4 the key test, 5 Log.
    let table: [(usize, u8, bool); 22] = [
        (0, 1, true),
        (0, 2, true),
        (0, 3, true),
        (0, 5, true),
        (1, 0, true),
        (1, 1, true),
        (1, 2, true),
        (1, 3, false),
        (1, 4, false),
        (1, 5, true),
        (2, 0, true),
        (2, 2, true),
        (2, 3, false),
        (2, 6, false),
        (2, 7, false),
        (2, 8, true),
        (2, 9, false),
        (3, 1, true),
        (3, 2, true),
        (4, 3, true),
        (4, 5, true),
        (5, 3, true),
    ];
    for (row, code, allowed) in table {
        assert_eq!(allows(&rows(row, code)), allowed, "row {row} code {code}");
    }
}

/// A check that ends Ready, with no slides app saved.
fn ready(gate: &Gate) {
    gate.checking().done(true, PresenterKind::Keystroke, None);
}

/// `admit` now, from Off or Manual: the window's start.
fn admit(gate: &Gate, mode: Following) -> Result<(), String> {
    gate.admit(Instant::now(), mode)
}

#[test]
fn a_check_records_ready_only_when_it_ends_ready() {
    // A check that fails or times out (its guard dropped
    // without `done`) leaves no older Ready behind; a Not ready ends one too.
    let gate = Gate::default();
    assert_eq!(admit(&gate, Following::Off), Err(NO_READY_MSG.into()), "C0");
    ready(&gate);
    assert_eq!(admit(&gate, Following::Off), Ok(()), "C2");
    assert_eq!(admit(&gate, Following::Manual), Ok(()), "re-arm");
    assert_eq!(admit(&gate, Following::On), Err(FOLLOWING_MSG.into()));
    drop(gate.checking());
    assert_eq!(admit(&gate, Following::Off), Err(NO_READY_MSG.into()), "C6");
    ready(&gate);
    let running = gate.checking();
    assert!(
        admit(&gate, Following::Off).is_err(),
        "C1: the running check cleared it"
    );
    running.done(false, PresenterKind::Keystroke, None);
    assert!(admit(&gate, Following::Off).is_err(), "C5");
}

#[test]
fn a_stop_in_a_session_voids_the_ready_and_one_with_no_session_does_not() {
    // STOP (op 3) while a session runs needs a check since;
    // the check page's key test with no session leaves the Ready standing.
    let gate = Gate::default();
    ready(&gate);
    gate.operator(3, false);
    assert_eq!(admit(&gate, Following::Manual), Ok(()), "no session");
    gate.operator(3, true);
    assert!(admit(&gate, Following::Manual).is_err(), "C4d");
    ready(&gate);
    assert_eq!(
        admit(&gate, Following::Manual),
        Ok(()),
        "a check since the STOP"
    );
    let during = gate.checking();
    gate.operator(3, true);
    during.done(true, PresenterKind::Keystroke, None);
    assert!(
        admit(&gate, Following::Manual).is_err(),
        "a STOP while the check ran"
    );
    // Other codes (HOLD, the re-arm, the watchdog's) void nothing.
    ready(&gate);
    for op in [1, 2, 4, 5, 6] {
        gate.operator(op, true);
    }
    assert_eq!(admit(&gate, Following::Manual), Ok(()));
}

#[tokio::test]
async fn a_load_refresh_or_reconnect_voids_the_ready_and_a_check_that_overlapped_it() {
    // A change bumps the epoch as it begins and again as its
    // guard drops, so a check that began before it or during it lands stale.
    let gate = Gate::default();
    ready(&gate);
    drop(gate.changing().await);
    assert!(admit(&gate, Following::Off).is_err(), "C4");
    let before = gate.checking();
    let guard = gate.changing().await;
    before.done(true, PresenterKind::Keystroke, None);
    drop(guard);
    assert!(admit(&gate, Following::Off).is_err(), "while it ran");
    let guard = gate.changing().await;
    ready(&gate);
    drop(guard);
    assert!(admit(&gate, Following::Off).is_err(), "during it");
    ready(&gate);
    assert_eq!(admit(&gate, Following::Off), Ok(()), "a check after it");
}

#[tokio::test]
async fn a_check_that_comes_while_a_rehearsal_starts_counts_when_it_is_over() {
    // The rehearsal's own start is a change. The check waits for it, and only what comes
    // after counts: with one record it would be void, and nobody could start.
    let gate = Gate::default();
    ready(&gate);
    let starts = gate.changing().await;
    let (gone, over) = tokio::sync::oneshot::channel::<()>();
    let check = gate.checking_after(async { drop(over.await) });
    let rehearsal = async {
        tokio::task::yield_now().await;
        assert!(admit(&gate, Following::Off).is_err(), "while it waits");
        drop(starts);
        gone.send(()).unwrap();
    };
    let (check, ()) = tokio::join!(check, rehearsal);
    let check = check.unwrap();
    assert!(admit(&gate, Following::Off).is_err(), "not yet done");
    check.done(true, PresenterKind::Keystroke, None);
    assert_eq!(admit(&gate, Following::Off), Ok(()));
}

#[tokio::test(start_paused = true)]
async fn a_check_does_not_wait_for_ever_for_a_rehearsal_to_end() {
    let gate = Gate::default();
    ready(&gate);
    let began = tokio::time::Instant::now();
    let check = gate.checking_after(std::future::pending()).await;
    assert_eq!(check.err().as_deref(), Some(TIMED_OUT));
    assert_eq!(began.elapsed(), CHECK_TIMEOUT);
    assert!(admit(&gate, Following::Off).is_err(), "Not ready");
}

#[test]
fn a_check_is_ready_only_when_the_saved_app_is_the_connected_one() {
    // Every app that voxxa connects to, against every driver that can be the active
    // one. The rows are green in all of them; the arrow keys' driver stands in when a connect failed.
    let connects = [
        ("pro_presenter7_rest", PresenterKind::ProPresenter7Rest),
        ("pro_presenter7_ws", PresenterKind::ProPresenter7Ws),
        ("pro_presenter6_ws", PresenterKind::ProPresenter6Ws),
        ("free_show", PresenterKind::FreeShow),
        ("open_lp_v2", PresenterKind::OpenLpV2),
        ("open_song", PresenterKind::OpenSong),
    ];
    let gate = Gate::default();
    let admitted = |active, saved| {
        let said = gate.checking().done(true, active, saved);
        let got = admit(&gate, Following::Off).is_ok();
        assert_eq!(said, got, "the window is told what the gate holds");
        assert_eq!(got, admit(&gate, Following::Manual).is_ok(), "re-arm");
        got
    };
    for &active in PresenterKind::all() {
        for (saved, kind) in connects {
            let got = admitted(active, Some(saved));
            assert_eq!(got, active == kind, "{saved} saved, {active:?} active");
        }
        assert!(admitted(active, None), "nothing saved, {active:?} active");
    }
    assert!(admitted(PresenterKind::Keystroke, Some("keystroke")));
    assert!(!admitted(PresenterKind::Keystroke, Some("an app of later")));
    // Not ready stays Not ready on the right app.
    let check = gate.checking();
    assert!(!check.done(false, PresenterKind::FreeShow, Some("free_show")));
    assert!(admit(&gate, Following::Off).is_err());
}

#[test]
fn a_mic_chosen_while_voxxa_changes_slides_is_not_the_one_in_use_and_the_message_says_so() {
    // In Manual STOP is not on the screen, and the big button begins with the new microphone.
    let gate = Gate::default();
    let said = |at| {
        let flag = gate.mic(true, at, Some("Desk USB")).expect("a flag");
        flag.text
    };
    let changed = "The microphone was changed to Desk USB.";
    let still_old = "You chose Desk USB, but I still use the old microphone.";
    assert_eq!(said(Following::On), still_old);
    assert_eq!(said(Following::Manual), changed);
    ready(&gate);
    assert_eq!(said(Following::Off), changed);
}

#[test]
fn a_mic_change_voids_the_ready_and_is_flagged_only_when_something_was_checked() {
    // A different device voids a Ready; the flag
    // goes when a Ready counted or a session runs; the launch restore and the same device raise
    // nothing, and the same device changes nothing.
    let flagged = |flag: Option<voxxa_lib::flags::Flag>| {
        let flag = flag.expect("the audio_input_changed flag");
        assert_eq!(
            (flag.kind, flag.cause, flag.action),
            ("audio_input_changed", None, Some("open_check"))
        );
        assert!(flag.text.chars().count() <= MAX_TEXT);
        assert!(flag.detail.unwrap_or_default().chars().count() <= MAX_DETAIL);
    };
    let gate = Gate::default();
    assert_eq!(
        gate.mic(true, Following::Off, Some("Desk USB input")),
        None,
        "the first pick"
    );
    ready(&gate);
    assert_eq!(
        gate.mic(false, Following::Off, Some("Desk USB input")),
        None,
        "the same"
    );
    assert_eq!(
        admit(&gate, Following::Off),
        Ok(()),
        "the same voids nothing"
    );
    flagged(gate.mic(true, Following::Off, Some("Laptop microphone")));
    assert!(admit(&gate, Following::Off).is_err(), "C4e");
    assert!(gate.new_mic().is_none(), "no session: no old capture");
    flagged(gate.mic(true, Following::On, None));
    assert!(
        gate.new_mic().is_some(),
        "the session's capture is the old mic"
    );
    ready(&gate);
    gate.operator(3, true);
    assert!(gate.new_mic().is_some(), "a STOP keeps it");
    gate.operator(4, true);
    assert!(gate.new_mic().is_none(), "the start's op 4 ends it");
}

#[tokio::test(start_paused = true)]
async fn a_check_that_runs_past_20_s_ends_with_an_error_and_records_not_ready() {
    // The check's gathering is cut at `CHECK_TIMEOUT`; the guard then drops without
    // `done`, so no older Ready is left behind. One that finishes in time is passed through.
    let gate = Gate::default();
    let gathering = |secs| async move {
        tokio::time::sleep(Duration::from_secs(secs)).await;
        Ok::<u64, String>(secs)
    };
    let check = gate.checking();
    assert_eq!(check.timed(gathering(19)).await, Ok(19));
    check.done(true, PresenterKind::Keystroke, None);
    assert_eq!(admit(&gate, Following::Off), Ok(()));
    let check = gate.checking();
    let began = tokio::time::Instant::now();
    assert!(check.timed(gathering(30)).await.is_err());
    assert_eq!(
        began.elapsed(),
        CHECK_TIMEOUT,
        "cut at the limit, not later"
    );
    drop(check);
    assert_eq!(admit(&gate, Following::Off), Err(NO_READY_MSG.into()));
}

/// What the check gathers on a healthy booth, as the probe hands it over: the pinned mic, FreeShow
/// answering, five songs voxxa moves, the folders writable. The level is the sampler's, if any.
fn healthy(level: Option<f32>) -> Inputs {
    Inputs {
        device: Some("Desk USB input".into()),
        devices: vec!["Desk USB input".into()],
        peak_db: level,
        floor_db: level.map(|_| -70.0),
        app: App {
            kind: "freeshow".into(),
            answering: Some(true),
            ..Default::default()
        },
        songs: 5,
        statuses: vec![0; 5],
        hold: 0,
        sessions_writable: true,
        reports_writable: true,
        ..Default::default()
    }
}

/// The time a slow read takes here: an estimate, not a measured one.
const READ: Duration = Duration::from_millis(150);

/// One live decoder pass: a slow pass with the app's decoder.
const PASS: Duration = Duration::from_millis(530);

/// The live loop's decoder while a verse is sung in Manual: the
/// engine's lock held for a whole pass (`Decode for Arc<Mutex<TranscriptionEngine>>`), pass after
/// pass while `run` holds. It returns once the first pass holds the lock.
fn decoding(engine: &Arc<Engine>, run: &Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
    let (engine, run) = (engine.clone(), run.clone());
    let (held, first) = std::sync::mpsc::channel();
    let decoder = std::thread::spawn(move || {
        while run.load(SeqCst) {
            let _pass = engine.blocking_lock();
            let _ = held.send(());
            std::thread::sleep(PASS);
        }
    });
    first.recv().unwrap();
    decoder
}

/// An engine with no model, which no test can load: S10 times its lock, not a decode.
fn engine() -> Arc<Engine> {
    Arc::new(Engine::new(TranscriptionEngine::with_model_dir(
        std::env::temp_dir(),
    )))
}

/// What one re-arm from Manual did: the input step's inputs, the seconds the sampler was asked
/// for, how long the press took, `following()` when the old session ended (if it ended), and
/// whether a new session began.
struct Rearm {
    got: Inputs,
    sampled: Vec<Duration>,
    took: Duration,
    ended_in: Option<u8>,
    began: bool,
}

/// One re-arm from Manual, with fakes for the slow reads: the FreeShow request, the check's model
/// file, the check's input step (the device list and the model hash's kept-hash read, or the
/// sampler when it asks for seconds), the verdict, `admit`, then the Manual branch on a real
/// `Sessions`: op 4 in place while the gate's mic-changed bit is clear; after a mic change, the
/// old session's end (`Sessions::stop`), the counted op 4, then a new session's
/// `begin`. Op 4 goes through `Sent::rearm` with the count noted after `admit`,
/// and the gate, as the app applies it (`position::rearm`). The model file is the app's own read
/// (`transcription::loaded_model`); the engine's lock is taken where the app's start takes it.
/// The branch is `position::start`'s; `tests/gate_start.rs` runs its races.
fn rearm(
    gate: &Gate,
    sent: &mut Sent,
    (sessions, engine): (&Sessions, &Engine),
    beat: Beat,
    answering: bool,
) -> Rearm {
    let press = Instant::now();
    let sampled = Mutex::new(Vec::new());
    let check = gate.checking();
    std::thread::sleep(READ); // the FreeShow request
    let _model = transcription::loaded_model();
    let live = gate.live(sessions.is_running(), || beat);
    let got = inputs(live, Instant::now(), |seconds| {
        std::thread::sleep(2 * READ); // the device list, the kept hash
        if !seconds.is_zero() {
            sampled.lock().unwrap().push(seconds);
            return healthy(Some(-14.0));
        }
        healthy(None)
    });
    let mut report = got.clone();
    report.app.answering = Some(answering);
    check.done(evaluate(&report).can_start, PresenterKind::FreeShow, None);
    let (mut ended_in, mut began) = (None, false);
    if gate.admit(Instant::now(), Following::Manual).is_ok() {
        let noted = sent.stops();
        let in_place = gate.new_mic().is_none();
        if !in_place {
            // `arm`, off the in-place branch only, before the old session ends. It answers "no
            // model" here (none can load in a test); S10 times its lock, not its answer.
            let _ = tauri::async_runtime::block_on(transcription::arm(engine));
            ended_in = Some(sent.following());
            sessions.stop();
        }
        let op = sent.rearm(noted).unwrap();
        gate.operator(op, sessions.is_running());
        began = !in_place && sessions.begin(|| Ok(())).is_ok();
    }
    Rearm {
        got,
        sampled: sampled.into_inner().unwrap(),
        took: press.elapsed(),
        ended_in,
        began,
    }
}

#[test]
fn start_listening_from_manual_with_healthy_inputs_rearms_within_1_s_on_the_live_level() {
    // In Manual the check opens no sampler and reads the live session's level
    // (the `Mic` event's RMS: the app's beats carry no `rms_db`), then the same gate re-arms the
    // session in place (op 4, no second session), all under 1 s of the press, while the session
    // decodes pass after pass under the engine's lock.
    let gate = Gate::default();
    let sessions = Sessions::default();
    let (_, run) = sessions.begin(|| Ok(())).unwrap();
    let engine = engine();
    let decoder = decoding(&engine, &run);
    let mut sent = Sent::default();
    sent.follow(3);
    gate.operator(3, true);
    let beat = Beat {
        chunk: Some(Instant::now()),
        mic_rms: Some(0.1),
        ..Default::default()
    };
    let booth = (&sessions, &*engine);
    let r = rearm(&gate, &mut sent, booth, beat, true);
    assert_eq!(r.sampled, Vec::<Duration>::new(), "no sampler in Manual");
    assert_eq!(r.got.peak_db, Some(-20.0), "20 log10 of the live RMS");
    assert_eq!(r.got.floor_db, None, "no floor from the live level");
    assert_eq!(sent.following(), 0, "re-armed in place");
    assert!(run.load(SeqCst), "the same session runs on");
    assert!(r.ended_in.is_none() && !r.began, "no second session");
    assert!(r.took < Duration::from_secs(1), "{:?}", r.took);
    // A beat whose last chunk is 2 s old is no level; the Sound row reads none.
    let mut sent = Sent::default();
    sent.follow(3);
    let stale = Beat {
        chunk: Some(Instant::now() - Duration::from_millis(2_500)),
        rms_db: Some(-12.0),
        ..Default::default()
    };
    let r = rearm(&gate, &mut sent, booth, stale, true);
    assert_eq!(r.got.peak_db, None, "a stale beat");
    // With the input chain on, its own RMS line is the level.
    let chain = Beat {
        chunk: Some(Instant::now()),
        rms_db: Some(-12.0),
        mic_rms: Some(0.1),
        ..Default::default()
    };
    let r = rearm(&gate, &mut Sent::default(), booth, chain, true);
    assert_eq!(r.got.peak_db, Some(-12.0));
    // A blocking row (FreeShow not answering): Not ready, nothing re-arms.
    let mut sent = Sent::default();
    sent.follow(3);
    rearm(&gate, &mut sent, booth, beat, false);
    assert_eq!(sent.following(), 2, "no re-arm past a blocking row");
    sessions.stop();
    decoder.join().unwrap();
}

#[test]
fn the_heartbeat_keeps_the_mic_events_rms() {
    // The app's sessions run with no input chain, so the live level is the `Mic`
    // event's RMS (every 33 ms), kept beside the beat.
    use voxxa_lib::listen::{Event, MicLevel};
    let hb = voxxa_lib::readiness::Heartbeat::default();
    assert_eq!(hb.beat().mic_rms, None);
    hb.see(&Event::Mic(MicLevel {
        peak: 0.5,
        rms: 0.25,
    }));
    assert_eq!(hb.beat().mic_rms, Some(0.25));
}

#[test]
fn after_a_mic_change_the_manual_check_samples_the_selected_mic_and_a_new_session_begins() {
    // The session's capture is the old mic,
    // so the check takes the full 10 s sample of the selected one, and the start ends the old
    // session while it is still in Manual, then op 4 and a new session on the selected mic: never
    // a re-arm in place on the old capture.
    let gate = Gate::default();
    let sessions = Sessions::default();
    let (_, old) = sessions.begin(|| Ok(())).unwrap();
    let beat = Beat {
        chunk: Some(Instant::now()),
        mic_rms: Some(0.1),
        ..Default::default()
    };
    let _ = gate.mic(true, Following::Manual, Some("Laptop microphone"));
    let mut sent = Sent::default();
    sent.follow(3);
    let r = rearm(&gate, &mut sent, (&sessions, &*engine()), beat, true);
    assert_eq!(
        r.sampled,
        [Duration::from_secs(10)],
        "the selected mic sampled"
    );
    assert_eq!(
        r.got.peak_db,
        Some(-14.0),
        "the sample's level, not the old capture's"
    );
    assert_eq!(
        r.ended_in,
        Some(2),
        "the old session ended in Manual: no op 4 in place on the old capture"
    );
    assert!(!old.load(SeqCst), "the old session's run ended");
    assert!(r.began && sessions.is_running(), "a new session began");
    assert_eq!(sent.following(), 0, "op 4 before the new session's begin");
    assert!(
        gate.new_mic().is_none(),
        "the new session holds the selected mic"
    );
}

/// S12's three files: A and B the same length, C another; each SHA-256 computed outside voxxa.
const A: (&[u8], &str) = (
    b"voxxa-model-a",
    "ee0f798f20de1c8f310bde008d573fe9cd8b2b14cd3ef8742327d5faf0fb25e6",
);
const B: (&[u8], &str) = (
    b"voxxa-model-b",
    "e910889ea9e42e1bf065a37ed9531b9900696a35a5b129502da78cfc098f2997",
);
const C: (&[u8], &str) = (
    b"voxxa-model-c-longer",
    "dca976a91445b1cffa0853f226e9734802d5eccc50108b81155d204f0381e203",
);

#[test]
fn the_model_hash_is_kept_until_the_files_size_or_time_changes() {
    // One read of the file's metadata per check; the file is hashed again only when its
    // size or modified time changed. In order: kept, a new time, a new size.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("model.bin");
    let t1 = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let t2 = t1 + Duration::from_secs(60);
    let write = |(bytes, _): (&[u8], &str), at: SystemTime| {
        std::fs::write(&path, bytes).unwrap();
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(at).unwrap();
    };
    write(A, t1);
    assert_eq!(model_hash(&path).as_deref(), Some(A.1));
    write(B, t1);
    assert_eq!(
        model_hash(&path).as_deref(),
        Some(A.1),
        "kept: same size and time"
    );
    write(B, t2);
    assert_eq!(model_hash(&path).as_deref(), Some(B.1), "a new time");
    write(C, t2);
    assert_eq!(model_hash(&path).as_deref(), Some(C.1), "a new size");
    assert_eq!(model_hash(&dir.path().join("none.bin")), None, "no file");
}
