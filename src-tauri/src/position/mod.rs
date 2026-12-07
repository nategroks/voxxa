//! Where the presentation app is and whether it answers (ADR-036's row). T-03: the reconnect rule,
//! the short automatic hold on `Sent`, and the presenter probe ([`probe`]) with its app wiring.

pub mod manual;
pub mod probe;

pub use crate::dispatch::{HELD_MSG, UNCERTAIN_MSG};
pub use crate::presenters::{
    Answer, Baseline, PingError, Pinger, MOVED_MSG, TIMEOUT_MSG, UNREAD_MSG,
};

use crate::commands::{set_following, GuiEvent};
use crate::flags::{self, Flag};
use crate::presenters::keystroke::process_paths;
use crate::{session, AppState};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use tauri::{Emitter, Manager};

// The `Sent` methods T-03 adds, here and not in `dispatch.rs` (the wiring row, T-03 § 6). Outside
// `dispatch.rs` they reach STOP, the holds and the uncertain position only through their public
// writers, which they do not call; they write only `unsure`, the field T-03 adds.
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
    /// forgotten; STOP, the holds and the uncertain position are kept.
    pub fn reconnect(&mut self) {
        (self.global, self.song, self.blank) = (None, None, false);
    }
    /// Is every conductor move held: a person's HOLD or STOP, the watchdog's hold, or the probe's
    /// short automatic hold? `drive` refuses a conductor move while it is.
    pub fn held(&self) -> bool {
        self.following() > 0 || self.unsure
    }
    /// The probe's short automatic hold (T-03, FA-102), set at a first timeout and lifted by the
    /// next clean answer or the probe's exit. `following()` does not read it.
    pub fn hold_unsure(&mut self, on: bool) {
        self.unsure = on;
    }
    /// The probe's clean read after the check's failed one (T-06 rounds 2 and 4): it lifts the
    /// check's own hold, through the one clearer, only while no mark has come since (`count` is the
    /// mark count `after_send` stored); a later hold waits for a person (FA-102, ADR-025 § 2).
    pub fn reread(&mut self, count: u32) {
        if self.marks == count {
            self.confirm_position();
        }
    }
}

/// The probe for one Songs session (T-03), until `run` is cleared. Each tick it reads the connected
/// app's line under a `try_lock`, keeping the last one while a move holds the presenter lock, so it
/// takes a reconnected app's line on its next tick and never waits behind a send. First (T-06
/// review) the driver's record starts the session with no baseline and no latch: no probe watched
/// the app while no session ran. That waits for the presenter lock as a send does, never cutting
/// one in flight. The tokio lock serves waiters in order and the listening loop starts after this
/// returns, so the reset comes before the loop's first send in practice; nothing enforces it.
pub fn spawn(app: &tauri::AppHandle, run: Arc<AtomicBool>) {
    let presenter = app.state::<AppState>().presenter.clone();
    let fresh = presenter.clone();
    let mut last = None;
    let target = move || {
        if let Ok(p) = presenter.try_lock() {
            last = p.pinger().map(|line| (line, p.kind().display_name()));
        }
        last.clone()
    };
    let mut sink = AppSink { app: app.clone() };
    tauri::async_runtime::spawn(async move {
        fresh.lock().await.new_session();
        probe::watch(target, process_paths, &mut sink, &run).await;
    });
}

/// The short hold the probe wants now: a write that waited for the `Sent` lock copies it, and a
/// listening-loop send with no reply in time sets it too (T-06 round 6). One app per process.
static WANTED: AtomicBool = AtomicBool::new(false);
/// A listening-loop send got no reply in time (T-06 round 6): one timeout, taken at the probe's
/// next ask.
static MARKED: AtomicBool = AtomicBool::new(false);

/// One `flag` event to the GUI.
fn emit(app: &tauri::AppHandle, flag: &Flag) {
    if let GuiEvent::Emit(name, payload) = flags::flag_event(flag) {
        let _ = app.emit_str(name, payload);
    }
}

/// The app's side of the probe: the `session-started` event (the flags' session clear), the `flag`
/// event, the session log's `status` line, STOP through `set_following` (source 3, the probe), the
/// short hold on `Sent`, and T-06's hand move from the app (source 4), the check's hold lifted and
/// the timed-out send's mark.
struct AppSink {
    app: tauri::AppHandle,
}

#[async_trait::async_trait]
impl probe::Sink for AppSink {
    fn begin(&mut self) {
        let _ = self.app.emit("session-started", ());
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
        WANTED.store(on, SeqCst);
        let sent = self.app.state::<AppState>().sent.clone();
        if let Ok(mut s) = sent.try_lock() {
            return s.hold_unsure(on);
        }
        tauri::async_runtime::spawn(async move {
            sent.lock().await.hold_unsure(WANTED.load(SeqCst));
        });
    }
    async fn moved(&mut self) {
        manual::hand_move(&self.app, 4).await;
    }
    async fn reread(&mut self, count: u32) {
        self.app.state::<AppState>().sent.lock().await.reread(count);
    }
    fn marked(&mut self) -> bool {
        MARKED.swap(false, SeqCst)
    }
}
