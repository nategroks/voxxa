//! V14 task 1g (FA-114; ADR-013): the app's own session log through
//! `voxxa_lib::session`, shared with `voxxad`. The file name rule and the
//! second log in one minute, the 14-day sweep, the app's numbers-only rule (no
//! `hypothesis` or `window` line, so no heard word reaches disk from it) against
//! `voxxad`'s full log, the operator line, the start and stop lines. Placeholder
//! words only; a temporary folder, never the data directory.

use serde_json::json;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use time::macros::format_description;
use time::{Date, Month, OffsetDateTime, UtcOffset};
use voxxa_lib::listen::{Event, Input, Trace};
use voxxa_lib::session::{
    close, dispatch_into, expired, flush_into, hold_into, operator_into, refusal_code, status_into,
    trace_dispatch, Kind, Line, Operator, Session, Slot,
};
use voxxa_lib::transcription::recognizer::PassTimes;
use voxxa_lib::MachineState;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("voxxa-session-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_moves_fate_is_a_numbers_only_dispatch_line_after_its_action() {
    // V21: an action is held through its dispatch and written after it; the move's fate (sent or
    // refused, with a reason code) is one `dispatch` trace line right after it, numbers only.
    let dir = temp_dir("dispatch");
    let base = Instant::now();
    let slot: Slot = std::sync::Mutex::new(Some(
        Session::open(Some(&dir), UtcOffset::UTC, base, true).unwrap(),
    ));
    let path = slot.lock().unwrap().as_ref().unwrap().path.clone();
    let now = base + Duration::from_millis(100);
    hold_into(&slot, now, &Event::Action(voxxa_lib::Action::Blank, None));
    dispatch_into(&slot, &voxxa_lib::Action::Blank, 0, 1); // refused, held
    flush_into(&slot);
    let lines: Vec<String> = fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let act = lines
        .iter()
        .position(|l| l.contains("\"type\":\"action\""))
        .unwrap();
    let disp = lines
        .iter()
        .position(|l| l.contains("\"kind\":\"dispatch\""))
        .unwrap();
    assert!(
        disp > act,
        "the dispatch line sits after its action line:\n{lines:?}"
    );
    assert!(lines[disp].contains("\"result\":0") && lines[disp].contains("\"reason_code\":1"));
    let v: serde_json::Value = serde_json::from_str(&lines[disp]).unwrap();
    assert!(
        v.as_object()
            .unwrap()
            .values()
            .all(|x| x.as_str().is_none_or(|s| s == "trace" || s == "dispatch")),
        "a dispatch line carries numbers only: {}",
        lines[disp]
    );
    // The reason code of an unclassified error is 3 (other); a sent move is 0.
    assert_eq!(refusal_code("some other presenter error"), 3);
    let _ = fs::remove_dir_all(&dir);
}

/// A log in a temporary folder, and its path.
fn open_log(name: &str) -> (PathBuf, Slot, PathBuf, Instant) {
    let dir = temp_dir(name);
    let base = Instant::now();
    let slot: Slot = std::sync::Mutex::new(Some(
        Session::open(Some(&dir), UtcOffset::UTC, base, true).unwrap(),
    ));
    let path = slot.lock().unwrap().as_ref().unwrap().path.clone();
    (dir, slot, path, base)
}

#[test]
fn a_noop_has_no_fate_line_and_each_move_has_one() {
    // V21 review: the loop's tick sends `Action::Noop` every 200 ms (listen.rs); it has no `action`
    // line, so it has no `dispatch` line either. A move keeps exactly one, after its action line.
    let (dir, slot, path, base) = open_log("noop");
    for i in 1..=5u64 {
        let now = base + Duration::from_millis(200 * i);
        hold_into(&slot, now, &Event::Action(voxxa_lib::Action::Noop, None));
        trace_dispatch(&slot, &voxxa_lib::Action::Noop, &Ok(()));
        flush_into(&slot);
    }
    let now = base + Duration::from_millis(1200);
    hold_into(&slot, now, &Event::Action(voxxa_lib::Action::Blank, None));
    trace_dispatch(&slot, &voxxa_lib::Action::Blank, &Ok(()));
    flush_into(&slot);
    let text = fs::read_to_string(&path).unwrap();
    let count = |k: &str| text.lines().filter(|l| l.contains(k)).count();
    assert_eq!(
        (count("\"type\":\"action\""), count("\"kind\":\"dispatch\"")),
        (1, 1),
        "one action, one fate line, none for the five ticks:\n{text}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_apps_stop_line_carries_passes_as_voxxad_writes_them() {
    // V21 review: `passes` on the app's stop line is `PassTimes` over every pass of the session,
    // the shape `voxxad` writes and `voxxa-eval`'s service report reads (n, median, p95, max).
    let (dir, slot, path, _) = open_log("passes");
    close(&slot, "stopped", PassTimes::of(&mut [9200, 2300, 1800]));
    let text = fs::read_to_string(&path).unwrap();
    let stop: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    assert_eq!(
        stop["info"]["passes"],
        json!({ "n": 3, "median": 2300, "p95": 9200, "max": 9200 }),
        "{text}"
    );
    assert_eq!(stop["info"]["reason"], "stopped");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_apps_log_keeps_no_heard_word_and_voxxads_keeps_every_line() {
    let dir = temp_dir("numbers");
    let base = Instant::now();
    let mut app = Session::open(Some(&dir), UtcOffset::UTC, base, true).unwrap();
    let mut cli = Session::open(Some(&dir), UtcOffset::UTC, base, false).unwrap();
    let name = |s: &Session| s.path.file_name().unwrap().to_string_lossy().to_string();
    assert!(name(&app).starts_with("session-") && name(&app).ends_with(".jsonl"));
    assert_ne!(app.path, cli.path, "the second log this minute takes -2");
    let events = [
        Event::Input(Input::Speech),
        Event::Input(Input::Tick),
        Event::Window("alpha bravo".into()),
        Event::Input(Input::Heard("alpha bravo".into())),
        Event::State(MachineState::Singing, false),
        Event::Error("presenter: refused".into()),
    ];
    for (i, event) in events.iter().enumerate() {
        let now = base + Duration::from_millis(100 * (i as u64 + 1));
        app.record(now, event);
        cli.record(now, event);
    }
    app.operator(1, 2);
    app.stop(json!({}), "stopped");
    let app_text = fs::read_to_string(&app.path).unwrap();
    let cli_text = fs::read_to_string(&cli.path).unwrap();
    assert!(
        !app_text.contains("alpha bravo"),
        "a heard word in the app's log:\n{app_text}"
    );
    for kind in ["\"type\":\"hypothesis\"", "\"type\":\"window\""] {
        assert!(!app_text.contains(kind), "{kind} in the app's log");
        assert!(cli_text.contains(kind), "{kind} missing from voxxad's log");
    }
    for kept in [
        "\"type\":\"speech\"",
        "\"type\":\"tick\"",
        "\"state\":\"singing\"",
        "\"type\":\"error\"",
    ] {
        assert!(
            app_text.contains(kept),
            "{kept} missing from the app's log:\n{app_text}"
        );
    }
    let op = app_text
        .lines()
        .find(|l| l.contains("\"kind\":\"operator\""))
        .unwrap();
    let op: Line = serde_json::from_str(op).unwrap();
    let want = Operator {
        kind_code: 1,
        source: 2,
    };
    assert_eq!(op.kind, Kind::Trace(Trace::Operator(want)));
    assert!(app_text
        .lines()
        .last()
        .unwrap()
        .contains("\"state\":\"stop\""));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn opening_a_session_sweeps_logs_older_than_14_days_and_keeps_other_files() {
    let dir = temp_dir("sweep");
    fs::create_dir_all(&dir).unwrap();
    let old = dir.join("session-20200101-1000.jsonl");
    let other = dir.join("notes.txt");
    fs::write(&old, "x").unwrap();
    fs::write(&other, "x").unwrap();
    let s = Session::open(Some(&dir), UtcOffset::UTC, Instant::now(), true).unwrap();
    assert!(!old.exists(), "the old log is swept");
    assert!(other.exists() && s.path.exists());
    let today = Date::from_calendar_date(2026, Month::December, 3).unwrap();
    assert!(expired("session-20200101-1000.jsonl", today));
    assert!(!expired("notes.txt", today));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_start_line_carries_the_path_and_version_and_the_stop_line_the_reason() {
    let dir = temp_dir("startstop");
    let mut s = Session::open(Some(&dir), UtcOffset::UTC, Instant::now(), true).unwrap();
    let start = s.start(json!({ "mode": "gui", "shadow": false }));
    assert_eq!(start.t, 0);
    let stop = s.stop(json!({}), "device_lost");
    assert_eq!(stop.t, s.last_t());
    let text = fs::read_to_string(&s.path).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["state"], "start");
    assert_eq!(lines[0]["info"]["mode"], "gui");
    assert!(lines[0]["info"]["log"]
        .as_str()
        .unwrap()
        .ends_with(".jsonl"));
    assert_eq!(lines[0]["info"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(lines[1]["state"], "stop");
    assert_eq!(lines[1]["info"]["reason"], "device_lost");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_apps_lines_are_built_before_the_dispatch_and_written_after_it() {
    // V14 review, finding 5 (FA-104): no disk write waits in front of a key. The
    // app builds an event's lines in memory, its rule applied, before the
    // event's dispatch (`gui_sink`) and writes them after it.
    let dir = temp_dir("after");
    let base = Instant::now();
    let open = Session::open(Some(&dir), UtcOffset::UTC, base, true).unwrap();
    let path = open.path.clone();
    let slot: Slot = std::sync::Mutex::new(Some(open));
    let heard = Event::Input(Input::Heard("alpha bravo".into()));
    let tick = Event::Input(Input::Tick);
    hold_into(&slot, base + Duration::from_millis(100), &heard);
    hold_into(&slot, base + Duration::from_millis(200), &tick);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "",
        "nothing on disk yet"
    );
    flush_into(&slot);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"type\":\"tick\"") && !text.contains("alpha"));
    let none: Slot = std::sync::Mutex::new(None);
    hold_into(&none, base, &tick);
    flush_into(&none);
    // The app's sink: held, dispatched, written, in that order.
    let src = include_str!("../src/commands/mod.rs");
    let at = |s: &str| src.find(s).unwrap();
    assert!(at("session::hold_into(") < at("gui_sink(event,"));
    assert!(at("gui_sink(event,") < at("session::flush_into("));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_app_stamps_in_its_offset_and_t_never_goes_back() {
    // The stamp the lane removed (V14 review): it compared a synthetic event
    // clock with the operator line's wall clock. The app stamps both on one
    // clock, `Instant::now()` since the session opened, and names the file in
    // the given offset. An event's lines are held through its dispatch, and an
    // operator line that lands meanwhile writes them first: `t` never goes back.
    let dir = temp_dir("stamp");
    let offset = UtcOffset::from_hms(5, 30, 0).unwrap();
    let stamp = || {
        let fmt = format_description!("[year][month][day]-[hour][minute]");
        OffsetDateTime::now_utc()
            .to_offset(offset)
            .format(fmt)
            .unwrap()
    };
    let before = stamp();
    let open = Session::open(Some(&dir), offset, Instant::now(), true).unwrap();
    let after = stamp();
    let name = open.path.file_name().unwrap().to_string_lossy().to_string();
    assert!(
        [before, after]
            .iter()
            .any(|s| name == format!("session-{s}.jsonl")),
        "{name}"
    );
    let path = open.path.clone();
    let slot: Slot = std::sync::Mutex::new(Some(open));
    // An automatic move's line, held while its keys go; a HOLD lands meanwhile.
    hold_into(&slot, Instant::now(), &Event::Input(Input::Tick));
    std::thread::sleep(Duration::from_millis(20));
    operator_into(&slot, 1, 0);
    flush_into(&slot);
    let singing = Event::State(MachineState::Singing, false);
    hold_into(&slot, Instant::now(), &singing);
    flush_into(&slot);
    operator_into(&slot, 2, 0);
    let lines: Vec<serde_json::Value> = fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let kinds: Vec<&str> = lines.iter().map(|l| l["type"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["tick", "trace", "status", "trace"]);
    let t: Vec<u64> = lines.iter().map(|l| l["t"].as_u64().unwrap()).collect();
    assert!(t.windows(2).all(|w| w[0] <= w[1]), "t went back: {t:?}");
    assert!(
        t[1] >= t[0] + 20,
        "one clock for events and operator lines: {t:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_probes_presenter_lost_line_is_one_numbers_only_status_line() {
    // T-03 (US-76, FD-42): a loss writes one `status` line `presenter_lost` carrying its cause's
    // number, nothing else; with no log open nothing is written and nothing fails.
    let (dir, slot, path, base) = open_log("presenter-lost");
    // A loop event's line is held while its move is sent; the probe's line lands meanwhile and
    // writes it first, so `t` never goes back.
    hold_into(&slot, base, &Event::Input(Input::Tick));
    status_into(&slot, "presenter_lost", Some(json!({ "reason_code": 4 })));
    let text = fs::read_to_string(&path).unwrap();
    let lost: Vec<&str> = (text.lines())
        .filter(|l| l.contains("presenter_lost"))
        .collect();
    assert_eq!(lost.len(), 1, "one presenter_lost line: {text}");
    let line: serde_json::Value = serde_json::from_str(lost[0]).unwrap();
    assert_eq!(line["type"], "status");
    assert_eq!(line["state"], "presenter_lost");
    assert_eq!(line["info"], json!({ "reason_code": 4 }), "numbers only");
    let (tick, status) = (text.find("\"type\":\"tick\""), text.find("presenter_lost"));
    assert!(tick.is_some_and(|t| Some(t) < status), "held first");
    status_into(&std::sync::Mutex::new(None), "presenter_lost", None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_refusal_over_a_move_in_the_app_is_4_and_one_for_a_failed_read_is_5() {
    // T-06: the `dispatch` line's `reason_code` gains 4, moved in the app (the backstop and the
    // check), and 5, the check could not read the app (round 2), also inside a wrapped error.
    use voxxa_lib::position::{MOVED_MSG, UNREAD_MSG};
    assert_eq!(refusal_code(&format!("presenter: {MOVED_MSG}")), 4);
    assert_eq!(refusal_code(&format!("presenter: {UNREAD_MSG}")), 5);
}
