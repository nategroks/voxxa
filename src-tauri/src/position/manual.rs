//! A hand move puts voxxa in Manual: Next, Back one or a song jump through voxxa, a
//! move made in the presentation app itself, and every STOP press go through one step that applies
//! STOP and decides the `manual` flag; the operator's Next and Back one on the parts (`step_on`);
//! and what the listening loop does with a move the driver refused (`after_send`).

use super::anchor::{holds, By};
use crate::aligner::Action;
use crate::commands::operator_trace;
use crate::dispatch::{Sent, HELD_MSG};
use crate::flags::{self, Flag, ManualBy};
use crate::gate::Gate;
use crate::presenters::{CtlError, PresentationController, TIMEOUT_MSG};
use crate::{session, AppState, Conductor};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed, Ordering::SeqCst};
use std::time::Instant;
use tauri::Manager;
use tokio::sync::Mutex;

/// The operator's Next or Back one (`delta` 1 or -1) on the parts, as `commands::manual_step`
/// sends it. Under STOP or an automatic hold (the watchdog's or the probe's short one) the
/// follower keeps aligning ahead of the screen, so the step is one raw key from the slide on screen
/// (`dispatch::step`): no slide or song the follower picked goes out.
/// Else the conductor's step, confirmed first (a key that fails part-way sets the flag
/// again), then sent through `send_on` as the operator's step (`By::Step`): if the listening loop
/// moves the conductor between the press and its send, the press still goes out,
/// and the hand move after it puts voxxa in Manual. While the position is uncertain and the
/// reader is on ([`Conductor::may_lag`]) the conductor may stand one slide behind the screen: it
/// takes its step, and what goes out is one raw key, right wherever the screen is. So it is after a
/// late key, whose doubt this step does not end (`Sent::confirm_position`). Returns the
/// result and the Goto to tell the GUI with the set's slide count and whether it went out.
pub async fn step_on(
    pres: &Mutex<Box<dyn PresentationController>>,
    (conductor, sent): (&Mutex<Option<Conductor>>, &Mutex<Sent>),
    delta: i32,
    focused: bool,
) -> (Result<(), String>, Option<(Action, usize, bool)>) {
    let (held, uncertain, late) = {
        let sent = sent.lock().await;
        (sent.held(), sent.position_uncertain(), sent.late_key)
    };
    let (step, raw) = match conductor.lock().await.as_mut() {
        Some(c) if !held => {
            let raw = uncertain && (late || c.may_lag());
            let action = c.manual_step(delta, Instant::now());
            (Some((action, c.total_slides())), raw)
        }
        _ => (None, true),
    };
    let step = step.filter(|(a, _)| !matches!(a, Action::Noop));
    let Some((action, total)) = step.clone().filter(|_| !raw) else {
        // No active song, held, or nobody knows what is up: one raw key, recorded in `sent`.
        let p = pres.lock().await;
        let r = crate::dispatch::step(p.as_ref(), &mut *sent.lock().await, delta, focused).await;
        let tell = step
            .filter(|_| r.is_ok())
            .map(|(a, total)| (a, total, true));
        return (r.map_err(|e| e.to_string()), tell);
    };
    sent.lock().await.confirm_position();
    let parts = (conductor, sent);
    let (r, tell) = super::anchor::send_on(pres, parts, &action, (focused, By::Step)).await;
    (r, tell.map(|moved| (action, total, moved)))
}

/// The Resume card's answer ([`Sent::resume`]). It is about the screen of the moment it was given, so
/// it does not wait for a send in flight, which holds the lock: a Next that ends without an answer in
/// time leaves a doubt of its own. Then nothing changes, and the card asks again.
pub fn answer(sent: &Mutex<Sent>, slide: i64, delta: i64) -> bool {
    sent.try_lock().is_ok_and(|mut s| s.resume(slide, delta))
}

/// Is voxxa in Manual (STOP)? A lock-free mirror of `Sent`'s STOP, stored by `Sent::follow`, its
/// one writer, on every code wherever it runs (one app per process).
pub static MANUAL: AtomicBool = AtomicBool::new(false);

/// How many STOPs are pressed and not applied yet: each waits for the `Sent` lock, which a voxxa
/// send in flight holds until its last read.
static WAITING: AtomicUsize = AtomicUsize::new(0);

/// One of them, counted until it is applied or nobody waits for it any more.
struct Waits;

impl Drop for Waits {
    fn drop(&mut self) {
        WAITING.fetch_sub(1, SeqCst);
    }
}

/// Is the send in flight voxxa's own, and not a person's press? There is one at a time: it holds the
/// `Sent` lock.
static OWN: AtomicBool = AtomicBool::new(false);

/// A send begins, voxxa's `own` or a person's.
pub fn begins(own: bool) {
    OWN.store(own, SeqCst);
}

/// While a STOP waits, a send of voxxa's own sends nothing more: `dispatch` asks before each request,
/// and a driver that reads the app first asks again after that read, which can take seconds. A hand
/// move is no such STOP: it would refuse the next press of the same hand.
pub fn unless_stopped() -> Result<(), CtlError> {
    match OWN.load(SeqCst) && WAITING.load(SeqCst) > 0 {
        true => Err(CtlError::Other(HELD_MSG.into())),
        false => Ok(()),
    }
}

/// The end of a send. One that a STOP ended after a request had brought a slide `up` (its place in
/// the set, its song) records that slide, on a lit screen: the next step counts from it.
pub fn stopped(
    sent: &mut Sent,
    up: Option<(i64, usize)>,
    r: Result<(), CtlError>,
) -> Result<(), CtlError> {
    r.inspect_err(|_| {
        if let (Some((global, song)), Err(_)) = (up, unless_stopped()) {
            (sent.global, sent.song, sent.blank) = (Some(global), Some(song), false);
        }
    })
}

/// The flag at the decision: a STOP from a person or the app (never the probe's, 3)
/// while a session runs and the mirror says voxxa is not in Manual yet.
pub fn manual_flag(manual: bool, running: bool, op: u8, source: u8, by: ManualBy) -> Option<Flag> {
    (running && op == 3 && source != 3 && !manual).then(|| flags::manual(by))
}

/// `follow` over `sent`: the `manual` flag is
/// decided from the mirror and emitted at once, before the wait for the `Sent` lock a voxxa send in
/// flight holds; the step runs when that send returns, and nothing cancels it. Meanwhile that send
/// begins no further request ([`unless_stopped`]). The step's own flag
/// goes only if none went before the wait: a re-arm that landed between the mirror's read and the
/// lock makes it later, never lost and never twice. Returns the code the step applied.
pub async fn follow_in(
    sent: &Mutex<Sent>,
    gate: &Gate,
    running: bool,
    (op, source, by): (u8, u8, ManualBy),
    emit: impl Fn(&Flag),
) -> u8 {
    let was = MANUAL.load(Relaxed);
    let early = manual_flag(was, running, op, source, by);
    if let Some(flag) = &early {
        emit(flag);
    }
    let waits = (op == 3 && by == ManualBy::Stop).then(|| {
        WAITING.fetch_add(1, SeqCst);
        Waits
    });
    let (op, flag) = enter_manual(&mut *sent.lock().await, op, source, running, by);
    drop(waits);
    if let (None, Some(flag)) = (&early, &flag) {
        emit(flag);
    }
    // A mic chosen while voxxa changed the slides: its message ends with "press STOP". In Manual,
    // whoever put voxxa there, it says what it says for a mic chosen there.
    if let Some(mic) = gate.new_mic().filter(|_| op == 3 && running && !was) {
        emit(&mic);
    }
    op
}

/// The step: STOP or another `Sent::follow` code from `source` (0 a key, 1 the HTTP API, 2
/// the screen, 3 the presenter probe, 4 the presentation app). A hand move, or other songs going in,
/// applies STOP only while a session runs and voxxa is not in Manual yet; otherwise it
/// changes nothing and returns 0, so it writes no line. The `manual` flag comes only on the change
/// into STOP, while a session runs, and never for the probe's STOP (its loss has its own flag). A
/// hand move in Manual still counts as a STOP for a start in progress: STOP
/// applied again changes nothing else.
pub fn enter_manual(
    sent: &mut Sent,
    op: u8,
    source: u8,
    running: bool,
    by: ManualBy,
) -> (u8, Option<Flag>) {
    let stopped = sent.following() == 2;
    if by != ManualBy::Stop && (!running || stopped) {
        if running {
            sent.follow(3);
        }
        return (0, None);
    }
    let op = sent.follow(op);
    let pressed = op == 3 && by == ManualBy::Stop && source != 3;
    sent.presses = sent.presses.wrapping_add(u32::from(pressed));
    let into = op == 3 && !stopped && running && source != 3;
    (op, into.then(|| flags::manual(by)))
}

/// The app's side of the step: `AppState`'s `Sent`, the GUI's `flag` event at the decision,
/// then, once the step applied a code, the readiness note and the `operator` trace, as
/// `set_following` made them before. A hand move while Off or already in Manual writes none.
pub async fn follow(app: &tauri::AppHandle, op: u8, source: u8, by: ManualBy) {
    // Before the lock below, which a send to the slides app may hold for seconds. A slide that a
    // person moves ends no rehearsal.
    if op == 3 && by != ManualBy::Moved {
        crate::rehearsal::stop();
    }
    let state = app.state::<AppState>();
    let running = state.sessions.is_running();
    let emit = |flag: &Flag| super::emit(app, flag);
    let gate = &state.readiness.gate;
    let op = follow_in(&state.sent, gate, running, (op, source, by), emit).await;
    if op > 0 {
        state.readiness.operator(op, running);
        operator_trace(app, op, source);
    }
}

/// A hand move: Next, Back one or a song jump through voxxa (0 a key, 1 the HTTP API, 2
/// the screen), or a move made in the presentation app (4). Manual only while a session runs.
pub async fn hand_move(app: &tauri::AppHandle, source: u8) {
    follow(app, 3, source, ManualBy::Moved).await;
}

/// The listening loop's own look at a move the driver refused, after `dispatch` returned (no
/// presenter or `Sent` lock held). In one short `Sent` lock: a send with no reply in time marks one
/// timeout for the probe ([`probed`]) and sets its short hold while its own session (`run`, the
/// loop's flag) runs, and `refused` reads the code. Then a refusal for a failed read (5)
/// leaves the mark count in the driver's record, and the conductor takes its move back
/// (`take_back`); a refusal over a hand move (4) puts voxxa in Manual.
pub async fn after_send(
    app: &tauri::AppHandle,
    action: &Action,
    r: &Result<(), String>,
    run: &AtomicBool,
) {
    let Err(e) = r else { return };
    let (state, code) = (app.state::<AppState>(), session::refusal_code(e));
    let probed = probed(&state.presenter, r).await;
    let (manual, sent) = {
        let mut sent = state.sent.lock().await;
        if probed {
            super::send_timed_out(&mut sent, run);
        }
        (refused(&mut sent, code), *sent)
    };
    if code == 5 {
        state.presenter.lock().await.unread(&sent);
    }
    take_back(&state.conductor, sent, action, code).await;
    if manual {
        hand_move(app, 4).await;
    }
}

/// A move of the listening loop refused with `code`, as the conductor sees it: a Blank by
/// [`rolls_back`]; a Goto or Unblank puts a conductor with a reader back on what `Sent` says is up,
/// so the next window can send it again. Not under STOP, where the conductor
/// runs ahead of the screen; not when the slide was moved in the app (4), which the
/// start from Manual reads; and not once an anchor or a hand move has moved the conductor on. `sent` is a
/// copy: another send may hold the lock for seconds, and the conductor never waits for that.
pub async fn take_back(
    conductor: &Mutex<Option<Conductor>>,
    sent: Sent,
    action: &Action,
    code: u8,
) {
    let blank = rolls_back(code, action);
    let up = matches!(action, Action::Goto { .. } | Action::Unblank);
    let up = up && code != 4 && sent.following() != 2;
    if !blank && !up {
        return;
    }
    let mut c = conductor.lock().await;
    let Some(c) = c.as_mut() else { return };
    if blank {
        c.blank_refused(Instant::now());
    } else if holds(c, action) {
        let global = sent.global.and_then(|global| usize::try_from(global).ok());
        c.goto_refused(global, sent.blank);
    }
}

/// A listening-loop move refused with `code` (`session::refusal_code`): 5, the check
/// could not read the app, holds every automatic Goto; 4, moved in the app,
/// returns true, the cue for Manual, with the position as it was. Any other code does neither.
pub fn refused(sent: &mut Sent, code: u8) -> bool {
    if code == 5 {
        sent.mark_position_uncertain();
    }
    code == 4
}

/// Did the listening loop's send get no reply in time? Read in the error
/// as it reaches the loop. A refused send keeps its own text, and the check's failed read is
/// `UNREAD_MSG`, so neither counts.
pub fn timed_out(r: &Result<(), String>) -> bool {
    r.as_ref().is_err_and(|e| e.contains(TIMEOUT_MSG))
}

/// Is a send with no reply in time the probe's to decide? Only when it has a line to the app:
/// nothing else lifts the short hold again.
pub async fn probed(pres: &Mutex<Box<dyn PresentationController>>, r: &Result<(), String>) -> bool {
    timed_out(r) && pres.lock().await.pinger().is_some()
}

/// Is the refused conductor move taken back? Only a Blank refused because
/// the app could not be read (5): it never went, so the conductor must not count itself blank.
pub fn rolls_back(code: u8, action: &Action) -> bool {
    code == 5 && matches!(action, Action::Blank)
}
