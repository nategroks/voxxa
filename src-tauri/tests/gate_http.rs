//! The Companion's HTTP start through the window's check, its reply codes, and
//! the router, all with the app replaced by fakes. S5 asserts
//! outcomes only: the reply code, whether a session started, and each `gate_verdict` flag's kind,
//! cause and action, within the limits `flags.rs` sets; never the words.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tower::ServiceExt;
use voxxa_lib::flags::{Flag, ManualBy, MAX_DETAIL, MAX_TEXT};
use voxxa_lib::gate::http::{http_start, reply, router, Act, Answer, Api, Booth, Ctx, Outcome};
use voxxa_lib::gate::{Following, Gate, FOLLOWING_MSG, NO_READY_MSG, REPLY_CAP};
use voxxa_lib::position::anchor::{CANT_READ, NO_SLIDE_KNOWN, OUTSIDE_SET};
use voxxa_lib::position::manual::enter_manual;
use voxxa_lib::position::{start::Press, STOP_FIRST};
use voxxa_lib::{PresenterKind, Sent, Sessions};

/// What the fake window does with `gate-check`: nothing (it never begins a check), begin a check
/// and never answer, or run a check that ends `ready` after `secs` and answer it so.
#[derive(Clone, Copy, Default, Debug)]
enum Window {
    #[default]
    Never,
    Hangs,
    /// A rehearsal runs: its last pass takes so many seconds, then the check is Ready.
    After(u64),
    Answers {
        ready: bool,
        secs: u64,
        closed: bool,
        timed_out: bool,
    },
}

/// The window answering `ready` after `secs`.
fn answers(ready: bool, secs: u64) -> Window {
    Window::Answers {
        ready,
        secs,
        closed: false,
        timed_out: false,
    }
}

/// The app replaced: the gate's record, where voxxa stands, the window's script, the starts that
/// ran to their end past `admit`, a start's scripted failure, how long a start takes after `admit`
/// (the hand-back, the re-slice, the mic open), the tickets asked and the flags raised.
#[derive(Default)]
struct Fake {
    gate: Arc<Gate>,
    sent: tokio::sync::Mutex<Sent>,
    sessions: Sessions,
    mode: Mutex<Option<Following>>,
    window: Mutex<Window>,
    asked: Mutex<Vec<u64>>,
    started: AtomicU32,
    fails: Mutex<Option<String>>,
    slow: Mutex<Duration>,
    flags: Mutex<Vec<Flag>>,
}

impl Booth for Fake {
    fn gate(&self) -> &Gate {
        &self.gate
    }
    async fn following(&self) -> Following {
        self.mode.lock().unwrap().unwrap_or(Following::Off)
    }
    async fn press(&self) -> Press {
        Press::now(&self.sent, &self.sessions).await
    }
    async fn start(&self, at: Press) -> Result<(), String> {
        at.stands(&self.sent, &self.sessions).await?;
        if let Some(e) = self.fails.lock().unwrap().clone() {
            return Err(e);
        }
        let mode = self.following().await;
        self.gate.admit(Instant::now(), mode)?;
        let slow = *self.slow.lock().unwrap();
        tokio::time::sleep(slow).await;
        self.started.fetch_add(1, SeqCst);
        Ok(())
    }
    fn ask(&self, ticket: u64) {
        self.asked.lock().unwrap().push(ticket);
        let gate = self.gate.clone();
        match *self.window.lock().unwrap() {
            Window::Never => {}
            Window::Hangs => {
                tokio::spawn(async move {
                    let _check = gate.checking();
                    tokio::time::sleep(Duration::from_secs(3_600)).await;
                });
            }
            Window::After(secs) => {
                tokio::spawn(async move {
                    let over = tokio::time::sleep(Duration::from_secs(secs));
                    let check = gate.checking_after(over).await.unwrap();
                    let ready = check.done(true, PresenterKind::Keystroke, None);
                    gate.answer(Answer {
                        ticket,
                        ready,
                        ..Answer::default()
                    });
                });
            }
            Window::Answers {
                ready,
                secs,
                closed,
                timed_out,
            } => {
                tokio::spawn(async move {
                    let check = gate.checking();
                    tokio::time::sleep(Duration::from_secs(secs)).await;
                    check.done(ready, PresenterKind::Keystroke, None);
                    let sentence = "the band's sentence".into();
                    gate.answer(Answer {
                        ticket,
                        ready,
                        sentence,
                        closed,
                        timed_out,
                    });
                });
            }
        }
    }
    fn flag(&self, flag: Flag) {
        self.flags.lock().unwrap().push(flag);
    }
}

impl Fake {
    fn with(window: Window) -> Arc<Fake> {
        let f = Arc::new(Fake::default());
        *f.window.lock().unwrap() = window;
        f
    }
    /// The `gate_verdict` causes raised, each checked against the contract for its cause.
    fn causes(&self) -> Vec<&'static str> {
        let flags = self.flags.lock().unwrap().clone();
        flags.iter().map(verdict_cause).collect()
    }
}

/// The rows, literal: the `gate_verdict` cause and its action.
fn verdict_cause(f: &Flag) -> &'static str {
    let cause = f.cause.expect("a gate_verdict has a cause");
    let action = match cause {
        "ready" => None,
        "not_ready" => Some("open_check"),
        "timed_out" | "not_opened" => Some("listen"),
        other => panic!("no such cause {other}"),
    };
    assert_eq!((f.kind, f.action), ("gate_verdict", action), "{cause}");
    assert!(f.text.chars().count() <= MAX_TEXT, "{cause}");
    assert!(f.detail.clone().unwrap_or_default().chars().count() <= MAX_DETAIL);
    cause
}

/// One Companion start to its reply.
async fn press(f: &Arc<Fake>) -> (StatusCode, Option<String>) {
    reply(http_start(f.clone()).await)
}

#[tokio::test(start_paused = true)]
async fn a_fresh_ready_starts_at_once_and_following_is_refused() {
    // A fresh Ready starts at once (204) from Off or Manual, with the
    // `ready` flag and no window; following answers 409 with no flag.
    for mode in [Following::Off, Following::Manual] {
        let f = Fake::with(Window::Never);
        *f.mode.lock().unwrap() = Some(mode);
        f.gate.checking().done(true, PresenterKind::Keystroke, None);
        assert_eq!(press(&f).await.0, StatusCode::NO_CONTENT, "{mode:?}");
        assert_eq!(f.started.load(SeqCst), 1, "{mode:?}");
        assert_eq!(f.causes(), ["ready"]);
        assert!(
            f.asked.lock().unwrap().is_empty(),
            "no check on the fast path"
        );
    }
    let f = Fake::with(answers(true, 1));
    *f.mode.lock().unwrap() = Some(Following::On);
    assert_eq!(
        press(&f).await,
        (StatusCode::CONFLICT, Some(FOLLOWING_MSG.into()))
    );
    assert!(f.causes().is_empty() && f.asked.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_companion_that_hangs_up_mid_start_loses_only_the_reply() {
    // Hyper drops a handler whose client closed its socket
    // mid-request. A fast-path start dropped there would stop at its await point: in the app, after
    // the hand-back's end of the old session (voxxa Off), or after `begin` with no loop. The start runs on
    // a task of its own, as the waiter's does, so it runs to its end and raises `ready`.
    let f = Fake::with(Window::Never);
    f.gate.checking().done(true, PresenterKind::Keystroke, None);
    *f.slow.lock().unwrap() = Duration::from_secs(3);
    let hung_up = tokio::time::timeout(Duration::from_secs(1), http_start(f.clone())).await;
    assert!(hung_up.is_err(), "the caller hung up mid-start");
    assert_eq!(f.started.load(SeqCst), 0, "the start still running");
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!((f.started.load(SeqCst), f.causes()), (1, vec!["ready"]));
}

#[tokio::test(start_paused = true)]
async fn a_start_that_fails_after_ready_answers_409_for_a_guard_and_500_otherwise() {
    // A start guard ("No setlist loaded") is a refusal; the mic failing is a 500.
    // Neither raises a flag: nothing about the check went wrong.
    for (error, code) in [
        (
            "No setlist loaded. Load a setlist first.",
            StatusCode::CONFLICT,
        ),
        (
            "the input device could not be opened",
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    ] {
        let f = Fake::with(Window::Never);
        f.gate.checking().done(true, PresenterKind::Keystroke, None);
        *f.fails.lock().unwrap() = Some(error.into());
        assert_eq!(press(&f).await, (code, Some(error.into())));
        assert!(f.causes().is_empty());
    }
}

#[tokio::test(start_paused = true)]
async fn a_start_refused_at_the_reanchor_answers_409_with_the_not_ready_flag() {
    // A refusal at the re-anchor is a start refusal like any other,
    // 409 with its sentence and the `not_ready` flag (Open the check), on the fast path and after
    // the window's Ready; never the 500 of a start that failed after Ready (the mic, the model).
    for error in [CANT_READ, NO_SLIDE_KNOWN, OUTSIDE_SET] {
        let f = Fake::with(Window::Never);
        *f.mode.lock().unwrap() = Some(Following::Manual);
        f.gate.checking().done(true, PresenterKind::Keystroke, None);
        *f.fails.lock().unwrap() = Some(error.into());
        let refused = (StatusCode::CONFLICT, Some(error.into()));
        assert_eq!(press(&f).await, refused, "the fast path");
        assert_eq!((f.started.load(SeqCst), f.causes()), (0, vec!["not_ready"]));
        let f = Fake::with(answers(true, 1));
        *f.mode.lock().unwrap() = Some(Following::Manual);
        *f.fails.lock().unwrap() = Some(error.into());
        assert_eq!(press(&f).await, refused, "after the window's Ready");
        assert_eq!((f.started.load(SeqCst), f.causes()), (0, vec!["not_ready"]));
    }
}

#[tokio::test(start_paused = true)]
async fn with_no_fresh_ready_the_window_runs_the_check_and_its_verdict_decides() {
    // Ready → the backend starts (204, `ready`); Not ready → 409 with the
    // band's sentence (`not_ready`); a check past 20 s → 409 (`timed_out`); the page closed at the
    // booth or the guide open → 409 and no flag. Never a 500.
    let f = Fake::with(answers(true, 3));
    assert_eq!(press(&f).await.0, StatusCode::NO_CONTENT);
    assert_eq!((f.started.load(SeqCst), f.causes()), (1, vec!["ready"]));
    assert_eq!(f.asked.lock().unwrap().len(), 1);
    let f = Fake::with(answers(false, 3));
    let refused = (StatusCode::CONFLICT, Some("the band's sentence".into()));
    assert_eq!(press(&f).await, refused);
    assert_eq!((f.started.load(SeqCst), f.causes()), (0, vec!["not_ready"]));
    for (closed, timed_out, cause) in [(false, true, vec!["timed_out"]), (true, false, vec![])] {
        let f = Fake::with(Window::Answers {
            ready: false,
            secs: 1,
            closed,
            timed_out,
        });
        assert_eq!(press(&f).await, refused);
        assert_eq!((f.started.load(SeqCst), f.causes()), (0, cause));
    }
}

#[tokio::test(start_paused = true)]
async fn a_window_that_never_begins_the_check_answers_503_and_nothing_starts_later() {
    // No check running at gate-check and none begun within 5 s → 503, `not_opened`.
    // A check that ended before gate-check is not one running.
    let f = Fake::with(Window::Never);
    f.gate
        .checking()
        .done(false, PresenterKind::Keystroke, None);
    let began = tokio::time::Instant::now();
    let (code, body) = press(&f).await;
    assert_eq!(code, StatusCode::SERVICE_UNAVAILABLE);
    assert!(body.is_some_and(|b| !b.is_empty()));
    assert!(
        began.elapsed() < Duration::from_secs(6),
        "{:?}",
        began.elapsed()
    );
    assert_eq!(f.causes(), ["not_opened"]);
    // The ticket is dropped: a later check that ends Ready starts nothing.
    f.gate.checking().done(true, PresenterKind::Keystroke, None);
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(f.started.load(SeqCst), 0);
    // A check already running at gate-check counts as begun: no 503.
    let f = Fake::with(Window::Never);
    let _check = f.gate.checking();
    let held = f.clone();
    let reply = tokio::spawn(async move { press(&held).await });
    tokio::time::sleep(Duration::from_secs(6)).await;
    f.gate.answer(Answer {
        ticket: f.asked.lock().unwrap()[0],
        ready: false,
        sentence: "the band's sentence".into(),
        ..Answer::default()
    });
    assert_eq!(reply.await.unwrap().0, StatusCode::CONFLICT);
}

#[tokio::test(start_paused = true)]
async fn a_companion_start_during_a_rehearsal_waits_for_its_end_and_then_starts() {
    // The window opened the check in time, though the check itself still waits.
    let f = Fake::with(Window::After(8));
    assert_eq!(press(&f).await, (StatusCode::NO_CONTENT, None));
    assert_eq!((f.started.load(SeqCst), f.causes()), (1, vec!["ready"]));
}

#[tokio::test(start_paused = true)]
async fn past_the_20_s_cap_the_reply_is_202_and_the_waiter_still_starts_on_ready() {
    // The check runs past `REPLY_CAP`, so the caller gets 202; the
    // waiter goes on, starts on the window's Ready and raises `ready` then.
    let f = Fake::with(answers(true, 25));
    let began = tokio::time::Instant::now();
    assert_eq!(press(&f).await, (StatusCode::ACCEPTED, None));
    assert_eq!(began.elapsed(), REPLY_CAP, "replied at the cap");
    assert_eq!(f.started.load(SeqCst), 0);
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert_eq!((f.started.load(SeqCst), f.causes()), (1, vec!["ready"]));
    // A check that began and never answers: 202 at the cap, then the ticket expires at 60 s with
    // `timed_out`, and nothing starts.
    let f = Fake::with(Window::Hangs);
    assert_eq!(press(&f).await.0, StatusCode::ACCEPTED);
    tokio::time::sleep(Duration::from_secs(45)).await;
    assert_eq!((f.started.load(SeqCst), f.causes()), (0, vec!["timed_out"]));
}

#[tokio::test(start_paused = true)]
async fn a_second_companion_start_during_the_first_check_answers_202_and_one_session_starts() {
    // One ticket at a time; the second press gets 202 at once, with no second
    // check; the first gets 204 when the window says Ready.
    let f = Fake::with(answers(true, 3));
    let first = tokio::spawn({
        let f = f.clone();
        async move { press(&f).await }
    });
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(press(&f).await, (StatusCode::ACCEPTED, None), "the second");
    assert_eq!(first.await.unwrap().0, StatusCode::NO_CONTENT);
    assert_eq!(
        (f.asked.lock().unwrap().len(), f.started.load(SeqCst)),
        (1, 1)
    );
    // After it, a new press with the Ready still fresh takes the fast path: one more session would
    // be the gate's `Following` in the app; here, a start, and no second check.
    assert_eq!(press(&f).await.0, StatusCode::NO_CONTENT);
    assert_eq!(f.asked.lock().unwrap().len(), 1);
}

/// What a person does at the PC while the window runs the check of a Companion's start.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Person {
    Stop,
    Off,
    Next,
}

#[tokio::test(start_paused = true)]
async fn a_stop_or_off_during_the_check_of_a_companion_start_answers_409() {
    // The request is the press: what a person stops from then on ends it, wherever voxxa stood. Else
    // voxxa would open the microphone right after somebody had turned it off. A hand Next stops nothing.
    use Person::{Next, Off, Stop};
    let cases: [(Following, &[Person], u16); 6] = [
        (Following::Off, &[Stop], 409),
        (Following::Off, &[Off], 409),
        (Following::Manual, &[Stop], 409),
        (Following::Manual, &[Off], 409),
        (Following::Manual, &[Off, Stop], 409),
        (Following::Manual, &[Next], 204),
    ];
    for (mode, does, code) in cases {
        let f = Fake::with(answers(true, 3));
        *f.mode.lock().unwrap() = Some(mode);
        let mic = tokio::sync::Mutex::new(Silent);
        let person = async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            for it in does {
                let running = *f.mode.lock().unwrap() == Some(Following::Manual);
                let mut sent = f.sent.lock().await;
                match it {
                    Stop => drop(enter_manual(&mut sent, 3, 2, running, ManualBy::Stop)),
                    Next => drop(enter_manual(&mut sent, 3, 2, running, ManualBy::Moved)),
                    Off => {
                        f.sessions.off(&mic).await;
                        *f.mode.lock().unwrap() = Some(Following::Off);
                    }
                }
            }
        };
        let (answer, ()) = tokio::join!(press(&f), person);
        let why = (code == 409).then(|| String::from(STOP_FIRST));
        let want = (StatusCode::from_u16(code).unwrap(), why);
        assert_eq!(answer, want, "{mode:?}, {does:?}");
        let started = u32::from(code == 204);
        assert_eq!(f.started.load(SeqCst), started, "{mode:?}, {does:?}");
    }
}

/// A microphone nobody opens.
struct Silent;

impl voxxa_lib::position::start::Mic for Silent {
    type Sound = ();
    fn open(&mut self) -> Result<(), String> {
        panic!("no start here reaches the microphone")
    }
    fn close(&mut self) {}
}

#[tokio::test(start_paused = true)]
async fn only_the_windows_first_answer_for_a_ticket_counts() {
    // The first result answers the ticket; a second answer for it changes nothing.
    let f = Fake::with(Window::Never);
    let held = f.clone();
    let reply = tokio::spawn(async move { press(&held).await });
    tokio::time::sleep(Duration::from_secs(1)).await;
    f.gate.checking().done(true, PresenterKind::Keystroke, None);
    let ticket = f.asked.lock().unwrap()[0];
    for ready in [false, true] {
        f.gate.answer(Answer {
            ticket,
            ready,
            ..Answer::default()
        });
    }
    assert_eq!(reply.await.unwrap().0, StatusCode::CONFLICT);
    assert_eq!(f.started.load(SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn the_window_saying_ready_starts_nothing_when_the_backends_record_says_not_ready() {
    // Both must say Ready. The page answers Ready for a check the backend recorded
    // Not ready; the start's own `admit` refuses (409), so no session starts.
    let f = Fake::with(Window::Never);
    let held = f.clone();
    let reply = tokio::spawn(async move { press(&held).await });
    tokio::time::sleep(Duration::from_secs(1)).await;
    f.gate
        .checking()
        .done(false, PresenterKind::Keystroke, None);
    f.gate.answer(Answer {
        ticket: f.asked.lock().unwrap()[0],
        ready: true,
        ..Answer::default()
    });
    assert_eq!(
        reply.await.unwrap(),
        (StatusCode::CONFLICT, Some(NO_READY_MSG.into()))
    );
    assert_eq!(f.started.load(SeqCst), 0);
}

#[test]
fn each_outcome_maps_to_its_reply_code() {
    // The table, literal.
    let cases = [
        (Outcome::Started, 204, false),
        (Outcome::Running, 202, false),
        (Outcome::Refused("why".into()), 409, true),
        (Outcome::NotOpened, 503, true),
        (Outcome::Failed("mic".into()), 500, true),
    ];
    for (outcome, code, body) in cases {
        let label = format!("{outcome:?}");
        let (got, sentence) = reply(outcome);
        assert_eq!((got.as_u16(), sentence.is_some()), (code, body), "{label}");
    }
}

#[test]
fn a_companion_move_while_following_enters_manual_with_the_moved_flag() {
    // Next, Previous or Blank from the HTTP API (source 1) while a
    // session follows puts voxxa in Manual with `manual` / `moved`; while Off, the move only.
    let mut sent = Sent::default();
    let (op, flag) = enter_manual(&mut sent, 3, 1, true, ManualBy::Moved);
    let flag = flag.expect("the manual flag");
    assert_eq!(
        (op, sent.following(), flag.kind, flag.cause),
        (3, 2, "manual", Some("moved"))
    );
    let mut off = Sent::default();
    assert_eq!(
        enter_manual(&mut off, 3, 1, false, ManualBy::Moved),
        (0, None)
    );
    assert_eq!(off.following(), 0);
}

/// S11's fake app: counts every call a route makes, and answers `/listen/start` with `start`.
#[derive(Clone, Default)]
struct Counted {
    calls: Arc<Mutex<Vec<String>>>,
    start: Option<(u16, Option<&'static str>)>,
}

impl Api for Counted {
    async fn snapshot(&self) -> Value {
        self.calls.lock().unwrap().push("state".into());
        json!({ "following": 0 })
    }
    async fn act(&self, a: Act) -> (StatusCode, Option<String>) {
        let call = match a {
            Act::Step(delta) => format!("step {delta}"),
            Act::Blank => "blank".into(),
            Act::Listen => "start".into(),
        };
        self.calls.lock().unwrap().push(call);
        let (code, body) = self
            .start
            .filter(|_| a == Act::Listen)
            .unwrap_or((204, None));
        (StatusCode::from_u16(code).unwrap(), body.map(String::from))
    }
}

const TOKEN: &str = "0123456789abcdef0123";

/// One request through the router in-process, with the token and the loopback host unless `bare`.
async fn send(api: &Counted, method: &str, path: &str, bare: bool) -> (StatusCode, Value) {
    let app = router(Ctx {
        api: api.clone(),
        token: TOKEN.into(),
        port: 7575,
    });
    let mut req = Request::builder().method(method).uri(path);
    req = req.header("host", "127.0.0.1:7575");
    if !bare {
        req = req.header("authorization", format!("Bearer {TOKEN}"));
    }
    let res = app.oneshot(req.body(Body::empty()).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), 4096).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn the_removed_routes_answer_404_and_touch_nothing() {
    // `/pause`, `/resume`, `/panic` and `/listen/stop`, each with a valid token,
    // answer 404 and make no call into the app.
    let api = Counted::default();
    for path in ["pause", "resume", "panic", "listen/stop"] {
        let (code, _) = send(&api, "POST", &format!("/api/v1/{path}"), false).await;
        assert_eq!(code, StatusCode::NOT_FOUND, "{path}");
    }
    assert!(api.calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_four_actions_and_state_reach_the_app_behind_the_token() {
    // The routes that stay, each behind the token (401 and no call without it), and the
    // start's code and sentence passed through as the gate decided them (no 500 for a refusal).
    let api = Counted::default();
    assert_eq!(
        send(&api, "POST", "/api/v1/next", true).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert!(api.calls.lock().unwrap().is_empty());
    assert_eq!(
        send(&api, "GET", "/api/v1/state", false).await.0,
        StatusCode::OK
    );
    for path in ["next", "prev", "blank", "listen/start"] {
        let (code, _) = send(&api, "POST", &format!("/api/v1/{path}"), false).await;
        assert_eq!(code, StatusCode::NO_CONTENT, "{path}");
    }
    let calls = api.calls.lock().unwrap().clone();
    assert_eq!(calls, ["state", "step 1", "step -1", "blank", "start"]);
    for (code, body) in [
        (202, None),
        (409, Some("the band's sentence")),
        (503, Some("no check")),
    ] {
        let api = Counted {
            start: Some((code, body)),
            ..Counted::default()
        };
        let (got, json) = send(&api, "POST", "/api/v1/listen/start", false).await;
        assert_eq!(got.as_u16(), code);
        assert_eq!(json.get("error").and_then(Value::as_str), body, "{code}");
    }
}
