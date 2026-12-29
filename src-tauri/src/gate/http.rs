//! The Companion's HTTP surface: four actions and `/state`, in a router
//! generic over what it reaches in the app, and the start through the window's check.

use super::{decide, Following, Gate, Step, Way, CHECK_OPEN, FOLLOWING_MSG, NO_READY_MSG};
use super::{NO_SETLIST, REPLY_CAP};
use crate::flags::{gate_verdict, Flag, Verdict};
use crate::position::{anchor::REFUSALS, start::Press, STOP_FIRST};
use crate::transcription::gpu::GETTING_READY;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A ticket waits this long for the window's answer, looking this often.
const EXPIRY: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(50);
/// The sentence when a ticket expires with no verdict.
const EXPIRED: &str = "The check didn't finish. Nothing started.";
/// The start's refusals that are guards (409 over HTTP), not failures after Ready (500).
/// `GETTING_READY` is one too.
const GUARDS: [&str; 4] = [NO_SETLIST, NO_READY_MSG, FOLLOWING_MSG, STOP_FIRST];
/// The 503's sentence.
pub const NOT_OPENED: &str = "My window didn't begin the check within 5 seconds. Nothing started.";

/// The window's answer to `gate-check` (the `gate-verdict` event): `closed` for the page closed at
/// the booth or the set-up guide open, `timed_out` for a check past `CHECK_TIMEOUT`.
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Answer {
    pub ticket: u64,
    pub ready: bool,
    pub sentence: String,
    pub closed: bool,
    pub timed_out: bool,
}

/// A Companion start's ticket: its number, and the checks begun and running at `gate-check`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ticket {
    id: u64,
    began: u64,
    open: bool,
}

/// What a Companion start came to.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Started,
    Running,
    Refused(String),
    NotOpened,
    Failed(String),
}

/// The reply for `/listen/start`: started 204, check running 202, refused 409,
/// the window never began the check 503, the start failed after Ready 500; each refusal with its
/// sentence.
pub fn reply(o: Outcome) -> (StatusCode, Option<String>) {
    match o {
        Outcome::Started => (StatusCode::NO_CONTENT, None),
        Outcome::Running => (StatusCode::ACCEPTED, None),
        Outcome::Refused(why) => (StatusCode::CONFLICT, Some(why)),
        Outcome::NotOpened => (StatusCode::SERVICE_UNAVAILABLE, Some(NOT_OPENED.into())),
        Outcome::Failed(why) => (StatusCode::INTERNAL_SERVER_ERROR, Some(why)),
    }
}

/// What the Companion start reaches in the app (the tests pass fakes).
pub trait Booth: Send + Sync + 'static {
    fn gate(&self) -> &Gate;
    fn following(&self) -> impl Future<Output = Following> + Send;
    /// The press this request is, taken before the window checks for it.
    fn press(&self) -> impl Future<Output = Press> + Send;
    /// `start_listening_with_state`: `admit` again under `ARMING`, for the press `at`.
    fn start(&self, at: Press) -> impl Future<Output = Result<(), String>> + Send;
    /// Show the main window without the keyboard and emit `gate-check {ticket}`.
    fn ask(&self, ticket: u64);
    fn flag(&self, flag: Flag);
}

/// `POST /api/v1/listen/start`: following is refused; a fresh Ready starts at once;
/// a pending ticket answers 202; otherwise the window runs the check, and the reply waits for its
/// verdict up to `REPLY_CAP` (202 past it) while the waiter goes on to start on a Ready. Both
/// starts run on a task of their own: a caller that hangs up (hyper drops its handler) loses only
/// the reply, never part of a start. A STOP or an Off from the request on ends it, wherever voxxa
/// stood: nobody at the PC pressed the button that would start it after that.
pub async fn http_start<B: Booth>(b: Arc<B>) -> Outcome {
    let at = b.press().await;
    let mode = b.following().await;
    match b.gate().request(Instant::now(), mode) {
        (Step::Following, _) => Outcome::Refused(FOLLOWING_MSG.into()),
        (Step::Start, _) => {
            let start = tokio::spawn(async move { started(&*b, b.start(at).await) });
            start.await.unwrap_or(Outcome::Running)
        }
        (_, Some(t)) => {
            b.ask(t.id);
            let waiter = tokio::spawn(async move { wait(&*b, t, at).await });
            match tokio::time::timeout(REPLY_CAP, waiter).await {
                Ok(Ok(outcome)) => outcome,
                _ => Outcome::Running,
            }
        }
        _ => Outcome::Running,
    }
}

/// The waiter: the window's answer for `t`, a 503 when no check began within `CHECK_OPEN`, or the
/// ticket's expiry; the ticket is dropped after, so nothing starts later.
async fn wait<B: Booth>(b: &B, t: Ticket, at: Press) -> Outcome {
    let since = tokio::time::Instant::now();
    let outcome = loop {
        let (answer, opened) = b.gate().heard(t);
        if let Some(a) = answer {
            break verdict(b, a, at).await;
        }
        if since.elapsed() >= CHECK_OPEN && !opened {
            b.flag(gate_verdict(Verdict::NotOpened));
            break Outcome::NotOpened;
        }
        if since.elapsed() >= EXPIRY {
            b.flag(gate_verdict(Verdict::TimedOut));
            break Outcome::Refused(EXPIRED.into());
        }
        tokio::time::sleep(POLL).await;
    };
    b.gate().close();
    outcome
}

/// The window's verdict: Ready starts (through `admit` again, so both must say Ready); Not ready
/// is refused with the band's sentence and its flag, except a page closed or the guide open.
async fn verdict<B: Booth>(b: &B, a: Answer, at: Press) -> Outcome {
    if a.ready {
        return started(b, b.start(at).await);
    }
    if !a.closed {
        let v = [Verdict::NotReady, Verdict::TimedOut][usize::from(a.timed_out)];
        b.flag(gate_verdict(v));
    }
    Outcome::Refused(a.sentence)
}

/// A start's result: started, with the `ready` flag; a refusal at the re-anchor is a Not ready, a
/// start refusal like any other, with the `not_ready` flag; another start guard is a
/// refusal; anything else failed after Ready (the mic, the model). Neither of the last two raises
/// a flag.
fn started<B: Booth>(b: &B, r: Result<(), String>) -> Outcome {
    let (outcome, flag) = match r {
        Ok(()) => (Outcome::Started, Some(Verdict::Ready)),
        Err(e) if REFUSALS.contains(&e.as_str()) => (Outcome::Refused(e), Some(Verdict::NotReady)),
        Err(e) if e == GETTING_READY || GUARDS.contains(&&*e) => (Outcome::Refused(e), None),
        Err(e) => (Outcome::Failed(e), None),
    };
    flag.into_iter().for_each(|v| b.flag(gate_verdict(v)));
    outcome
}

impl Gate {
    /// The Companion start's decision and, for `RunCheck`, its ticket, in one lock.
    fn request(&self, now: Instant, mode: Following) -> (Step, Option<Ticket>) {
        let mut g = self.lock();
        let step = decide(Way::Http, g.last, g.epoch, now, mode, g.ticket.is_some());
        if step != Step::RunCheck {
            return (step, None);
        }
        g.tickets += 1;
        let (id, began, open) = (g.tickets, g.began, g.running > 0);
        g.ticket = Some(Ticket { id, began, open });
        (step, g.ticket)
    }
    /// The window's `gate-verdict`: kept only for the pending ticket, and only the first.
    pub fn answer(&self, a: Answer) {
        let mut g = self.lock();
        if g.ticket.is_some_and(|t| t.id == a.ticket) && g.answer.is_none() {
            g.answer = Some(a);
        }
    }
    /// The answer for `t`, if any, and whether a check ran at `gate-check` or began since.
    fn heard(&self, t: Ticket) -> (Option<Answer>, bool) {
        let mut g = self.lock();
        (g.answer.take(), t.open || g.began > t.began)
    }
    fn close(&self) {
        let mut g = self.lock();
        (g.ticket, g.answer) = (None, None);
    }
}

/// A POST route's action: Next (1) or Previous (-1), Blank, "Let voxxa change slides".
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Step(i32),
    Blank,
    Listen,
}

/// What the routes reach in the app (the tests pass a fake; the app's is in `http_api/`).
pub trait Api: Clone + Send + Sync + 'static {
    /// `GET /api/v1/state`'s body.
    fn snapshot(&self) -> impl Future<Output = Value> + Send;
    /// The action's reply: its code and, for a refusal or a failure, the sentence.
    fn act(&self, a: Act) -> impl Future<Output = (StatusCode, Option<String>)> + Send;
}

/// The routes' state: what they reach, the bearer token, the loopback port.
#[derive(Clone)]
pub struct Ctx<A> {
    pub api: A,
    pub token: String,
    pub port: u16,
}

/// A refusal's code and `{"error": sentence}`.
type Fail = (StatusCode, Json<Value>);

fn fail(code: StatusCode, why: impl ToString) -> Fail {
    (code, Json(json!({ "error": why.to_string() })))
}

/// Every route's guard, first (`http_api::authorize`): 403 for a browser, 401 without the token.
fn check<A>(c: &Ctx<A>, h: &HeaderMap) -> Result<(), Fail> {
    crate::http_api::authorize(h, c.port, &c.token).map_err(|code| match code {
        StatusCode::FORBIDDEN => fail(code, "browser requests are not accepted"),
        _ => fail(code, "invalid or missing bearer token"),
    })
}

/// The routes: next, previous, blank, the start, and the read-only `/state`.
pub fn router<A: Api>(ctx: Ctx<A>) -> Router {
    let on = |a: Act| post(move |c: State<Ctx<A>>, h: HeaderMap| act(c, h, a));
    Router::new()
        .route("/api/v1/state", get(snapshot::<A>))
        .route("/api/v1/next", on(Act::Step(1)))
        .route("/api/v1/prev", on(Act::Step(-1)))
        .route("/api/v1/blank", on(Act::Blank))
        .route("/api/v1/listen/start", on(Act::Listen))
        .with_state(ctx)
}

async fn snapshot<A: Api>(State(c): State<Ctx<A>>, h: HeaderMap) -> Result<Json<Value>, Fail> {
    check(&c, &h)?;
    Ok(Json(c.api.snapshot().await))
}

async fn act<A: Api>(State(c): State<Ctx<A>>, h: HeaderMap, a: Act) -> Result<StatusCode, Fail> {
    check(&c, &h)?;
    match c.api.act(a).await {
        (code, None) => Ok(code),
        (code, Some(why)) => Err(fail(code, why)),
    }
}
