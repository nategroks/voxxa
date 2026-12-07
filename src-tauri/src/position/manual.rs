//! A hand move puts voxxa in Manual (T-06, FD-27): Next, Back one or a song jump through voxxa, a
//! move made in the presentation app itself, and every STOP press go through one step that applies
//! STOP and decides the `manual` flag; and what the listening loop does with a move the driver
//! refused (`after_send`).

use crate::aligner::Action;
use crate::commands::operator_trace;
use crate::dispatch::Sent;
use crate::flags::{self, Flag, ManualBy};
use crate::presenters::TIMEOUT_MSG;
use crate::{session, AppState};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed, Ordering::SeqCst};
use std::time::Instant;
use tauri::Manager;
use tokio::sync::Mutex;

/// Is voxxa in Manual (STOP)? A lock-free mirror of `Sent`'s STOP, stored by `Sent::follow`, its
/// one writer, on every code wherever it runs (one app per process).
pub static MANUAL: AtomicBool = AtomicBool::new(false);

/// The flag at the decision (round 6): a STOP from a person or the app (never the probe's, 3)
/// while a session runs and the mirror says voxxa is not in Manual yet.
pub fn manual_flag(manual: bool, running: bool, op: u8, source: u8, by: ManualBy) -> Option<Flag> {
    (running && op == 3 && source != 3 && !manual).then(|| flags::manual(by))
}

/// `follow` over `sent` (round 6, G-0017 item 2, "show delay notice asap"): the `manual` flag is
/// decided from the mirror and emitted at once, before the wait for the `Sent` lock a voxxa send in
/// flight holds; the step runs when that send returns, and nothing cancels it. The step's own flag
/// goes only if none went before the wait: a re-arm that landed between the mirror's read and the
/// lock makes it later, never lost and never twice. Returns the code the step applied.
pub async fn follow_in(
    sent: &Mutex<Sent>,
    running: bool,
    (op, source, by): (u8, u8, ManualBy),
    emit: impl Fn(&Flag),
) -> u8 {
    let early = manual_flag(MANUAL.load(Relaxed), running, op, source, by);
    if let Some(flag) = &early {
        emit(flag);
    }
    let (op, flag) = enter_manual(&mut *sent.lock().await, op, source, running, by);
    if let (None, Some(flag)) = (&early, &flag) {
        emit(flag);
    }
    op
}

/// The step (H2): STOP or another `Sent::follow` code from `source` (0 a key, 1 the HTTP API, 2
/// the screen, 3 the presenter probe, 4 the presentation app). A hand move applies STOP only while
/// a session runs and voxxa is not in Manual yet; otherwise it changes nothing and returns 0, so it
/// writes no line. The `manual` flag comes only on the change into STOP, while a session runs, and
/// never for the probe's STOP (its loss has its own flag).
pub fn enter_manual(
    sent: &mut Sent,
    op: u8,
    source: u8,
    running: bool,
    by: ManualBy,
) -> (u8, Option<Flag>) {
    let stopped = sent.following() == 2;
    if by == ManualBy::Moved && (!running || stopped) {
        return (0, None);
    }
    let op = sent.follow(op);
    let into = op == 3 && !stopped && running && source != 3;
    (op, into.then(|| flags::manual(by)))
}

/// The app's side of the step (H2): `AppState`'s `Sent`, the GUI's `flag` event at the decision,
/// then, once the step applied a code, the readiness note and the `operator` trace, as
/// `set_following` made them before. A hand move while Off or already in Manual writes none.
pub async fn follow(app: &tauri::AppHandle, op: u8, source: u8, by: ManualBy) {
    let state = app.state::<AppState>();
    let running = state.sessions.is_running();
    let emit = |flag: &Flag| super::emit(app, flag);
    let op = follow_in(&state.sent, running, (op, source, by), emit).await;
    if op > 0 {
        state.readiness.operator(op);
        operator_trace(app, op, source);
    }
}

/// A hand move (FD-27): Next, Back one or a song jump through voxxa (0 a key, 1 the HTTP API, 2
/// the screen), or a move made in the presentation app (4). Manual only while a session runs.
pub async fn hand_move(app: &tauri::AppHandle, source: u8) {
    follow(app, 3, source, ManualBy::Moved).await;
}

/// The listening loop's own look at a move the driver refused, after `dispatch` returned (no
/// presenter or `Sent` lock held). In one short `Sent` lock: a send with no reply in time marks one
/// timeout for the probe and sets its short hold (round 6), and `refused` reads the code. Then a
/// refusal for a failed read (5) leaves the mark count in the driver's record, and a refused
/// conductor Blank is taken back (round 5); a refusal over a hand move (4) puts voxxa in Manual.
pub async fn after_send(app: &tauri::AppHandle, action: &Action, r: &Result<(), String>) {
    let Err(e) = r else { return };
    let (state, code) = (app.state::<AppState>(), session::refusal_code(e));
    let (manual, sent) = {
        let mut sent = state.sent.lock().await;
        if timed_out(r) && state.sessions.is_running() {
            super::MARKED.store(true, SeqCst);
            super::WANTED.store(true, SeqCst);
            sent.hold_unsure(true);
        }
        (refused(&mut sent, code), *sent)
    };
    if code == 5 {
        state.presenter.lock().await.unread(&sent);
    }
    if rolls_back(code, action) {
        if let Some(c) = state.conductor.lock().await.as_mut() {
            c.blank_refused(Instant::now());
        }
    }
    if manual {
        hand_move(app, 4).await;
    }
}

/// A listening-loop move refused with `code` (`session::refusal_code`, round 2): 5, the check
/// could not read the app, holds every automatic Goto (ADR-025 § 2, FA-102); 4, moved in the app,
/// returns true, the cue for Manual, with the position as it was. Any other code does neither.
pub fn refused(sent: &mut Sent, code: u8) -> bool {
    if code == 5 {
        sent.mark_position_uncertain();
    }
    code == 4
}

/// Did the listening loop's send get no reply in time (round 6, G-0017 item 1)? Read in the error
/// as it reaches the loop. A refused send keeps its own text, and the check's failed read is
/// `UNREAD_MSG`, so neither counts.
pub fn timed_out(r: &Result<(), String>) -> bool {
    r.as_ref().is_err_and(|e| e.contains(TIMEOUT_MSG))
}

/// Is the refused conductor move taken back (round 5, G-0017 item 4)? Only a Blank refused because
/// the app could not be read (5): it never went, so the conductor must not count itself blank.
pub fn rolls_back(code: u8, action: &Action) -> bool {
    code == 5 && matches!(action, Action::Blank)
}
