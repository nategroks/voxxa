//! Sunday readiness: the loop's heartbeats and the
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

/// What the app shares between the loop, the watchdog, the routes and the page: the live
/// heartbeat, the last check's health, and the start gate's record (the re-arm after STOP
/// FOLLOWING needs a Ready since, as every start does).
#[derive(Default)]
pub struct Shared {
    pub heartbeat: Arc<Heartbeat>,
    health: AtomicU8,
    pub gate: Arc<crate::gate::Gate>,
    /// The watchdog's hold was cleared by a person: the re-arm (4), or Resume's code (2). The
    /// watchdog drops its reasons on its next tick; a condition that persists trips again.
    resume: AtomicBool,
}

impl Shared {
    /// 0 before any check, then 1 green, 2 amber, 3 red: `/state`'s `health`.
    pub fn health(&self) -> u8 {
        self.health.load(SeqCst)
    }

    /// A check ran: its health code.
    pub fn checked(&self, health: u8) {
        self.health.store(health, SeqCst);
    }

    /// An operator code as `Sent::follow` applied it, with whether a session runs: the re-arm (4)
    /// resets the watchdog; the gate takes
    /// every code (STOP voids a Ready, the re-arm ends a mic change).
    pub fn operator(&self, op: u8, running: bool) {
        if matches!(op, 2 | 4) {
            self.resume.store(true, SeqCst);
        }
        self.gate.operator(op, running);
    }

    pub fn take_resume(&self) -> bool {
        self.resume.swap(false, SeqCst)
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
        let hb = self.heartbeat.clone();
        Timed { inner, hb }
    }

    /// The audio channel through the relay that stamps each chunk as it is captured.
    pub fn relay(&self, rx: Receiver<Vec<f32>>) -> Receiver<Vec<f32>> {
        self.heartbeat.relay(rx)
    }
}
