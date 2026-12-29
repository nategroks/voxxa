//! The loop's heartbeats. The readiness module wraps what already flows: the audio
//! channel (a relay thread stamps each chunk as it is captured, so a decoder that blocks the loop
//! cannot hide a live feed), the event sink (voice, windows, words, the level line) and the
//! recogniser (each pass timed). `listen.rs` publishes nothing itself, and the GUI and `voxxad`
//! feed the same numbers. Every stamp is the wall clock: the watchdog compares against it.

use super::watchdog::Change;
use crate::listen::{Event, Input, Trace, SPOKE};
use crate::transcription::{fallback, Hypothesis, Recognizer};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// A `feed` that took at least this long decoded (a chunk that only joined the window takes
/// microseconds).
const PASS_MIN: Duration = Duration::from_millis(5);
/// Pass times kept for the p95 (at most this many; 30 s hold 30, or 60 at two passes a second).
const PASSES_KEPT: usize = 200;

/// The numbers the watchdog reads, each the wall-clock time it was last seen.
#[derive(Debug, Clone, Copy, Default)]
pub struct Beat {
    pub chunk: Option<Instant>,
    /// The last decoded window. In a silence the last tick: nobody waits for a window then.
    pub window: Option<Instant>,
    pub voice: Option<Instant>,
    pub words: Option<Instant>,
    /// The audio source closed (end of file, device lost): no gap is counted after it.
    pub closed: bool,
    /// The last second's RMS and floor in dBFS from the `level` line, when the input chain is on.
    pub rms_db: Option<f32>,
    pub floor_db: Option<f32>,
    /// The last `Mic` event's RMS (every session, input chain or not): the Manual check's live
    /// level when `rms_db` is `None`.
    pub mic_rms: Option<f32>,
}

#[derive(Default)]
pub struct Heartbeat {
    beat: Mutex<Beat>,
    /// (when it ended, how long it took in ms) per decoder pass.
    passes: Mutex<Vec<(Instant, u32)>>,
    /// The watchdog's changes not yet in the session log; the sink wrapper drains them.
    pending: Mutex<Vec<Change>>,
    /// Relays started: the newest is the session's.
    sessions: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Heartbeat {
    pub fn beat(&self) -> Beat {
        *lock(&self.beat)
    }

    /// Stamp what one loop event tells: voice, a decoded window, words, the level line.
    pub fn see(&self, event: &Event) {
        let now = Instant::now();
        let mut b = lock(&self.beat);
        match event {
            Event::Input(Input::Speech) => b.voice = Some(now),
            Event::Input(Input::Window(_)) => b.window = Some(now),
            // The loop goes on, so no pass hangs, and so long after a voice none comes that could still answer it. A
            // pass without a word sends no window: a cough would else be waited for until somebody sings again.
            Event::Input(Input::Tick) if b.voice.is_some_and(|v| now - v > SPOKE) => {
                b.window = Some(now)
            }
            Event::Input(Input::Heard(_)) => b.words = Some(now),
            Event::Trace(Trace::Level(l)) => {
                (b.rms_db, b.floor_db) = (Some(l.rms_db), Some(l.floor_db))
            }
            Event::Mic(m) => b.mic_rms = Some(m.rms),
            _ => {}
        }
    }

    /// The audio channel through a relay thread: each chunk is stamped as it arrives from the
    /// capture, before the loop takes it, and the source's close is noted. A session starts from a
    /// fresh heartbeat (the app keeps one for its life), and only its own relay's close counts.
    pub fn relay(self: &Arc<Self>, rx: Receiver<Vec<f32>>) -> Receiver<Vec<f32>> {
        let (tx, out) = channel();
        let (hb, session) = (self.clone(), self.sessions.fetch_add(1, SeqCst) + 1);
        *lock(&self.beat) = Beat::default();
        lock(&self.passes).clear();
        thread::spawn(move || {
            for chunk in rx {
                lock(&hb.beat).chunk = Some(Instant::now());
                if tx.send(chunk).is_err() {
                    break;
                }
            }
            let current = hb.sessions.load(SeqCst) == session;
            lock(&hb.beat).closed |= current;
        });
        out
    }

    pub fn pass(&self, ended: Instant, ms: u32) {
        let mut p = lock(&self.passes);
        p.push((ended, ms));
        let over = p.len().saturating_sub(PASSES_KEPT);
        p.drain(..over);
    }

    /// The p95 pass time in ms over the passes that ended within `window` of `now`; `None` with none.
    pub fn p95_ms(&self, now: Instant, window: Duration) -> Option<u32> {
        let mut recent: Vec<u32> = (lock(&self.passes).iter())
            .filter(|(ended, _)| now.saturating_duration_since(*ended) <= window)
            .map(|&(_, ms)| ms)
            .collect();
        recent.sort_unstable();
        let i = (95 * recent.len()).div_ceil(100).max(1);
        recent.get(i - 1).copied()
    }

    pub fn push_change(&self, change: Change) {
        lock(&self.pending).push(change);
    }

    pub fn take_changes(&self) -> Vec<Change> {
        std::mem::take(&mut lock(&self.pending))
    }
}

/// The sink wrapper: every event is seen first, and the watchdog's pending changes go through
/// the inner sink as `trace` events of `kind: watchdog` before it (one thread writes the log).
pub fn observe<S: FnMut(Instant, Event)>(
    hb: Arc<Heartbeat>,
    mut sink: S,
) -> impl FnMut(Instant, Event) {
    move |now, event| {
        hb.see(&event);
        for change in hb.take_changes() {
            sink(now, Event::Trace(Trace::Watchdog(change)));
        }
        sink(now, event);
    }
}

/// The recogniser wrapper: a `feed` that decoded is one pass, timed on the wall clock.
pub struct Timed<R: Recognizer> {
    pub inner: R,
    pub(super) hb: Arc<Heartbeat>,
}

impl<R: Recognizer> Recognizer for Timed<R> {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        let began = Instant::now();
        let out = self.inner.feed(pcm16k);
        let took = began.elapsed();
        // One that ended with another listener says nothing of how fast that one is, and with the card
        // back the times of the processor say nothing any more.
        match self.changed() {
            Some(change) if change.action == 0 => lock(&self.hb.passes).clear(),
            None if took >= PASS_MIN => self.hb.pass(Instant::now(), took.as_millis() as u32),
            _ => {}
        }
        out
    }
    fn bias(&mut self, text: &str) {
        self.inner.bias(text)
    }
    fn hop(&self) -> Duration {
        self.inner.hop()
    }
    fn gate(&mut self, open: bool) {
        self.inner.gate(open)
    }
    fn changed(&self) -> Option<fallback::Change> {
        self.inner.changed()
    }
}
