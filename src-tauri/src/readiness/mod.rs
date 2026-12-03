//! Sunday readiness (ADR-034; its own row, founder FA-111): the loop's heartbeats and the
//! off-thread watchdog, the hold and stop post-state's re-arm rule, the service manifest, the
//! health check behind the page and `voxxad --check-ready`, and the canary. Nothing here opens a
//! microphone or presses a key on its own; the check binds no presenter and starts no loop.

pub mod canary;
pub mod check;
pub mod cli;
pub mod gui;
pub mod heartbeat;
pub mod manifest;
pub mod remote;
pub mod watchdog;

pub use heartbeat::{observe, Heartbeat, Timed};

use crate::dispatch::Sent;
use crate::listen::Event;
use crate::transcription::Recognizer;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::SeqCst};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Instant;

/// The refusal of a Songs start after STOP FOLLOWING with no check since (ADR-034 § 2).
pub const REARM_MSG: &str =
    "Following stopped and no check has run since: choose Songs and read the check page first.";

/// What the app shares between the loop, the watchdog, the routes and the page: the live
/// heartbeat, the last check's answer, and whether a check has run since the last STOP FOLLOWING.
#[derive(Default)]
pub struct Shared {
    pub heartbeat: Arc<Heartbeat>,
    health: AtomicU8,
    can_start: AtomicBool,
    checked_since_stop: AtomicBool,
    /// Resume pressed: the watchdog drops its reasons on its next tick; a condition that
    /// persists trips again.
    resume: AtomicBool,
}

impl Shared {
    /// 0 before any check, then 1 green, 2 amber, 3 red: `/state`'s `health`.
    pub fn health(&self) -> u8 {
        self.health.load(SeqCst)
    }

    /// A check ran: its health code and whether Start Songs is allowed by it (only a red
    /// Slides-app row blocks, FA-62).
    pub fn checked(&self, health: u8, can_start: bool) {
        self.health.store(health, SeqCst);
        self.can_start.store(can_start, SeqCst);
        self.checked_since_stop.store(true, SeqCst);
    }

    /// An operator code as `Sent::follow` applied it: Resume (2) reaches the watchdog; STOP
    /// FOLLOWING (3) asks for a check before the next re-arm.
    pub fn operator(&self, op: u8) {
        match op {
            2 => self.resume.store(true, SeqCst),
            3 => self.checked_since_stop.store(false, SeqCst),
            _ => {}
        }
    }

    pub fn take_resume(&self) -> bool {
        self.resume.swap(false, SeqCst)
    }

    /// May Off then Songs re-arm (`rearm_requires_green_check`)? Always, unless following is
    /// stopped (2) and no check has run since the stop, or the last one did not allow Start.
    pub fn rearm(&self, following: u8) -> Result<(), String> {
        let passed = self.checked_since_stop.load(SeqCst) && self.can_start.load(SeqCst);
        (following != 2 || passed)
            .then_some(())
            .ok_or_else(|| REARM_MSG.into())
    }

    /// The watchdog thread for one session, against this state and the real system checks.
    pub fn watch(
        self: &Arc<Self>,
        sent: Arc<tokio::sync::Mutex<Sent>>,
        run: Arc<AtomicBool>,
    ) -> JoinHandle<()> {
        watchdog::spawn(self.clone(), sent, run, remote::is_remote_session)
    }

    /// The sink wrapper over this state's heartbeat.
    pub fn observe<S: FnMut(Instant, Event)>(&self, sink: S) -> impl FnMut(Instant, Event) {
        observe(self.heartbeat.clone(), sink)
    }

    /// The recogniser wrapper over this state's heartbeat.
    pub fn timed<R: Recognizer>(&self, inner: R) -> Timed<R> {
        Timed::new(inner, self.heartbeat.clone())
    }

    /// The audio channel through the relay that stamps each chunk as it is captured.
    pub fn relay(&self, rx: Receiver<Vec<f32>>) -> Receiver<Vec<f32>> {
        self.heartbeat.relay(rx)
    }
}
