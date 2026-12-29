//! Where the presentation app is and whether it answers: the reconnect rule,
//! the short automatic hold on `Sent`, and the presenter probe ([`probe`]) with its app wiring.

pub mod anchor;
pub mod manual;
pub mod probe;
pub mod start;

pub use crate::dispatch::{HELD_MSG, UNCERTAIN_MSG};
pub use crate::presenters::{
    Answer, Baseline, Here, PingError, Pinger, MOVED_MSG, TIMEOUT_MSG, UNREAD_MSG,
};
pub use anchor::reanchor;

use crate::commands::{set_following, GuiEvent};
use crate::flags::{self, Flag};
use crate::presenters::{keystroke::process_paths, PresentationController};
use crate::{session, AppState, Conductor};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::Arc;
use tauri::{Emitter, Manager};
use tokio::sync::Mutex;

// The `Sent` methods of the reconnect rule and the probe. Outside `dispatch.rs` they reach STOP, the holds and
// the uncertain position only through their public writers, which they do not call; they write only `unsure`.
impl crate::dispatch::Sent {
    /// May the presentation app be reconnected? Refused while a session runs and voxxa follows
    /// (`following()` 0, or 1 under a short automatic watchdog hold); allowed in Manual or Off.
    /// A read only: nothing changes.
    pub fn may_reconnect(&self, running: bool) -> Result<(), String> {
        if running && self.following() < 2 {
            return Err("Stop following first, then connect.".into());
        }
        Ok(())
    }
    /// After the new driver is swapped in: nothing has been sent to it yet, so the sent slide is
    /// forgotten; STOP, the holds and the uncertain position are kept (a person's next move ends it).
    pub fn reconnect(&mut self) {
        (self.global, self.song, self.blank, self.late_key) = (None, None, false, false);
    }
    /// Is every conductor move held: STOP, the watchdog's hold, or the probe's
    /// short automatic hold? `drive` refuses a conductor move while it is.
    pub fn held(&self) -> bool {
        self.following() > 0 || self.unsure.on
    }
    /// A session's probe takes the short hold's ticket as it starts (through
    /// [`take_ticket`]): the hold is off, and from then on only this ticket writes it, so an older
    /// session's probe that ends late cannot.
    pub fn unsure_ticket(&mut self) -> u32 {
        let ticket = self.unsure.ticket.wrapping_add(1);
        self.unsure = Unsure { on: false, ticket };
        ticket
    }
    /// The probe's short automatic hold, set at a first timeout and lifted by the
    /// next clean answer or the probe's exit, written with its session's ticket; a write with an
    /// older ticket is ignored. `following()` does not read it.
    pub fn hold_unsure(&mut self, ticket: u32, on: bool) {
        if ticket == self.unsure.ticket {
            self.unsure.on = on;
        }
    }
    /// The probe's clean read after the check's failed one: it lifts the
    /// check's own hold, through the one clearer, only while no mark has come since (`count` is the
    /// mark count `after_send` stored); a later hold waits for a person.
    pub fn reread(&mut self, count: u32) {
        if self.marks == count {
            self.confirm_position();
        }
    }
    /// How many STOPs `Sent::follow` has applied: a start notes it right after
    /// `admit`, so a STOP or a hand move that lands later wins over the start.
    pub fn stops(&self) -> u32 {
        self.stops
    }
    /// No STOP since the count `noted` after `admit`; else "STOP came first".
    pub fn unstopped(&self, noted: u32) -> Result<(), String> {
        (self.stops == noted)
            .then_some(())
            .ok_or_else(|| STOP_FIRST.into())
    }
    /// The counted op 4: the re-arm, only while no STOP came since `noted`, under
    /// this one `Sent` lock. Returns the code applied, as `follow` does.
    pub fn rearm(&mut self, noted: u32) -> Result<u8, String> {
        self.unstopped(noted)?;
        Ok(self.follow(4))
    }
}

/// A start refused because a STOP or a hand move landed after its `admit`.
pub const STOP_FIRST: &str =
    "You pressed “STOP”, so I didn't start. When you want me, press “Let voxxa change slides”.";

/// `Sent`'s short hold (`unsure`): whether it is on, and the ticket of the session whose probe
/// writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Unsure {
    on: bool,
    ticket: u32,
}

/// The probe for one Songs session, until `run` is cleared. Each tick it reads the connected
/// app's line under a `try_lock`, keeping the last one while a move holds the presenter lock, so it
/// takes a reconnected app's line on its next tick and never waits behind a send. First
/// the driver's record starts the session with no baseline and no latch: no probe watched
/// the app while no session ran. That waits for the presenter lock as a send does, never cutting
/// one in flight. The tokio lock serves waiters in order and the listening loop starts after this
/// returns, so the reset comes before the loop's first send in practice; nothing enforces it.
/// Before all that, a mark an earlier session left is dropped: the loop has not started,
/// so no send of this session has marked yet.
pub fn spawn(app: &tauri::AppHandle, run: Arc<AtomicBool>, anchored: bool) {
    clear_mark();
    let presenter = app.state::<AppState>().presenter.clone();
    let fresh = presenter.clone();
    let mut last = None;
    let target = move || {
        if let Ok(p) = presenter.try_lock() {
            last = p.pinger().map(|line| (line, p.kind().display_name()));
        }
        last.clone()
    };
    let mut sink = AppSink {
        app: app.clone(),
        ticket: 0,
    };
    tauri::async_runtime::spawn(async move {
        fresh.lock().await.new_session(anchored);
        probe::watch(target, process_paths, &mut sink, &run).await;
    });
}

/// The short hold the probe wants now, as `ticket << 1 | on` with its session's ticket: a write that
/// waited for the `Sent` lock copies it, and a listening-loop send with no reply in time sets it too.
/// Only the session holding the ticket changes it, so an older session's
/// probe that ends late cannot; `begin` takes it for a new session under the `Sent` lock, so under
/// that lock it always carries `Sent`'s ticket. One app per process.
static WANTED: AtomicU64 = AtomicU64::new(0);

/// `ticket`'s session wants the short hold `on`: the bit flips only from this ticket's other value,
/// so a write with an older ticket, once a newer session took it, changes nothing.
fn want(ticket: u32, on: bool) {
    let was = (u64::from(ticket) << 1) | u64::from(!on);
    let _ = WANTED.compare_exchange(was, was ^ 1, SeqCst, SeqCst);
}

/// A listening-loop send got no reply in time, under the `Sent` lock: the short hold
/// goes on for the session holding the ticket, and is what that session wants now, so a probe
/// write that waited for the lock does not undo it.
fn hold_now(sent: &mut crate::dispatch::Sent) {
    let ticket = sent.unsure.ticket;
    want(ticket, true);
    sent.hold_unsure(ticket, true);
}

/// A listening-loop send got no reply in time: one timeout, taken at the probe's
/// next ask. A mark is its session's: only a send of a running session sets it, only a
/// running session's probe takes it, and a session's start drops one left untaken.
static MARKED: AtomicBool = AtomicBool::new(false);

/// A listening-loop send got no reply in time, under the `Sent` lock, while its own session runs
/// (`run`, its loop's flag): one timeout marked and the short hold on now. A send of an old loop
/// that returns after Off marks and holds nothing, even once a new session runs.
pub fn send_timed_out(sent: &mut crate::dispatch::Sent, run: &AtomicBool) {
    if run.load(SeqCst) {
        MARKED.store(true, SeqCst);
        hold_now(sent);
    }
}

/// A session starts (`spawn`): a mark an earlier session left untaken is dropped.
pub fn clear_mark() {
    MARKED.store(false, SeqCst);
}

/// Takes the mark, if any: the app sink's `marked()`.
pub fn take_mark() -> bool {
    MARKED.swap(false, SeqCst)
}

/// A session's probe takes the short hold's ticket as it starts, under the `Sent` lock,
/// and returns it. The hold starts on only when a send of this session already timed out:
/// that send's hold is kept through the probe's first second, and the first ask still takes the
/// mark and counts it. `WANTED` takes the new ticket with the same value.
pub fn take_ticket(sent: &mut crate::dispatch::Sent) -> u32 {
    let marked = MARKED.load(SeqCst);
    let ticket = sent.unsure_ticket();
    sent.hold_unsure(ticket, marked);
    WANTED.store((u64::from(ticket) << 1) | u64::from(marked), SeqCst);
    ticket
}

/// The app's counted op 4 on the parts: `Sent::rearm` under one `Sent` lock. With the
/// output still blank the conductor is told again: a line heard in Manual after a Blank by hand made
/// it count itself up while its move was refused, and the same slide sung would then send nothing.
/// `Sent.blank` knows only what voxxa sent, so the app is asked first, under the presenter
/// lock the caller holds: a person may have put a slide up there since. Both locks at once after
/// that, the conductor's first as `reanchor_on` takes them, so no line the loop hears falls between
/// the two.
pub async fn rearm_on(
    p: &dyn PresentationController,
    (conductor, sent): (&Mutex<Option<Conductor>>, &Mutex<crate::dispatch::Sent>),
    noted: u32,
) -> Result<u8, String> {
    // `Sent` is let go before the app is asked: a STOP never waits for the answer.
    let blank = sent.lock().await.blank;
    let up = blank && matches!(p.current_state().await, Ok(s) if s.is_blank == Some(false));
    let mut c = conductor.lock().await;
    let mut sent = sent.lock().await;
    let op = sent.rearm(noted)?;
    sent.blank &= !up;
    if let Some(c) = c.as_mut().filter(|_| sent.blank) {
        c.notify_external_blank();
    }
    Ok(op)
}

/// [`rearm_on`] in the app, then the readiness note and the screen's `operator` trace, as
/// `set_following(app, 4, 2)` made them.
pub async fn rearm(app: &tauri::AppHandle, noted: u32) -> Result<(), String> {
    let state = app.state::<AppState>();
    let p = state.presenter.lock().await;
    let op = rearm_on(p.as_ref(), (&state.conductor, &state.sent), noted).await?;
    drop(p);
    state.readiness.operator(op, state.sessions.is_running());
    crate::commands::operator_trace(app, op, 2);
    Ok(())
}

/// One `flag` event to the GUI (the gate's flags too).
pub(crate) fn emit(app: &tauri::AppHandle, flag: &Flag) {
    if let GuiEvent::Emit(name, payload) = flags::flag_event(flag) {
        let _ = app.emit_str(name, payload);
    }
}

/// The app's side of the probe: the `session-started` event (the flags' session clear), the `flag`
/// event, the session log's `status` line, STOP through `set_following` (source 3, the probe), the
/// short hold on `Sent` with this session's ticket, and the hand move from the app (source 4),
/// the check's hold lifted and the timed-out send's mark.
struct AppSink {
    app: tauri::AppHandle,
    /// This session's ticket on the short hold, taken in `begin`.
    ticket: u32,
}

#[async_trait::async_trait]
impl probe::Sink for AppSink {
    async fn begin(&mut self) {
        let _ = self.app.emit("session-started", ());
        let sent = self.app.state::<AppState>().sent.clone();
        self.ticket = take_ticket(&mut *sent.lock().await);
    }
    async fn stop(&mut self) {
        set_following(&self.app, 3, 3).await;
    }
    fn log(&mut self, state: &'static str, reason_code: Option<u8>) {
        let info = reason_code.map(|code| serde_json::json!({ "reason_code": code }));
        session::status_into(&self.app.state::<AppState>().sessions.log, state, info);
    }
    fn flag(&mut self, flag: Flag) {
        emit(&self.app, &flag);
    }
    /// In place when the `Sent` lock is free. Only when a move holds it, a spawned write copies the
    /// latest wanted value under the lock, so a late write never undoes a later one and the probe
    /// never waits. A send already waiting for the lock may still go out ahead of that write.
    fn hold(&mut self, on: bool) {
        want(self.ticket, on);
        let sent = self.app.state::<AppState>().sent.clone();
        if let Ok(mut s) = sent.try_lock() {
            return s.hold_unsure(self.ticket, on);
        }
        let ticket = self.ticket;
        tauri::async_runtime::spawn(async move {
            let mut s = sent.lock().await;
            s.hold_unsure(ticket, WANTED.load(SeqCst) & 1 == 1);
        });
    }
    async fn moved(&mut self) {
        manual::hand_move(&self.app, 4).await;
    }
    async fn reread(&mut self, count: u32) {
        self.app.state::<AppState>().sent.lock().await.reread(count);
    }
    fn marked(&mut self) -> bool {
        take_mark()
    }
}
