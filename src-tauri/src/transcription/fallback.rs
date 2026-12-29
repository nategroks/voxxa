//! What follows a fault of the graphics card. The smallest model listens on the
//! processor from the next pass on. Beside it, on a thread of its own, the card gets a new helper, and
//! as soon as that one is ready it takes the next pass. So something always listens, and nobody waits.

use super::gpu::{self, Backend, LIMIT, SLOWEST_MS};
use super::helper::{lock, Helper};
use super::{TranscriptionEngine, WhisperModel};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The third fault within this time leaves the card alone: each try takes time on the card from the
/// slides app. A load, or a press of "Songs" this long after the last fault, tries it again.
const WITHIN: Duration = Duration::from_secs(600);
/// After the first start that was too slow.
const WAIT: Duration = Duration::from_secs(5);

/// The processor listens because the card failed. The window's status reads it here, never under the
/// engine's lock.
pub static CARD_FAILED: AtomicBool = AtomicBool::new(false);

/// Another listener: a `trace` line of the session log, numbers only.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Change {
    /// 1 the card failed and the processor listens, 0 the card listens again.
    pub action: u8,
    /// Why: 1 the helper ended or said that it would, 2 no answer in time, 3 an answer that is none.
    pub reason_code: u8,
    /// Ms from the start of the pass that failed until the processor could listen, or since then.
    pub value: u64,
    /// Which one listens now, its place in `WhisperModel::ALL`; -1 when none could be opened.
    pub model: i8,
    /// Its `InUse::pass_ms`.
    #[serde(skip)]
    pub pass_ms: Option<u128>,
}

/// How long the card is left alone after a new helper that answered, but was too slow: the PC is busy, no
/// card is broken, and that passes. Each wait is twice the one before; `waits` of them were there already.
/// None when the next start would come more than ten minutes after the way back began, at the fault or
/// at a press of "Songs" long after it; `so_far` is how long ago that was.
pub fn next_wait(waits: u32, so_far: Duration) -> Option<Duration> {
    let wait = WAIT * 2u32.pow(waits);
    (so_far + wait <= WITHIN).then_some(wait)
}

/// When the card failed in a pass, or a new helper did not get ready.
#[derive(Default)]
pub struct Faults(Vec<Instant>);

impl Faults {
    /// Writes one down. Whether the card gets another try.
    pub fn another_try(&mut self, now: Instant) -> bool {
        (self.0).retain(|&at| now.saturating_duration_since(at) <= WITHIN);
        self.0.push(now);
        self.0.len() < 3
    }

    fn long_past(&self, now: Instant) -> bool {
        self.0.last().is_some_and(|&at| at + WITHIN < now)
    }
}

/// The way back to the card.
#[derive(Default)]
pub(super) struct Back {
    faults: Faults,
    /// The model that was loaded, once the card has failed.
    pub(super) loaded: Option<WhisperModel>,
    /// The model that goes on the card.
    model: WhisperModel,
    /// The new helper, and the ms of its pass.
    ready: Option<(u128, Helper)>,
    /// Since when the processor listens.
    since: Option<Instant>,
}

/// The check before "Songs" has a helper that is ready listen from here on, so it says what the session
/// will have. While one runs its loop does that, and hears of it. No try of the card begins here.
pub fn before_songs(engine: &tokio::sync::Mutex<TranscriptionEngine>, running: bool) {
    if let (false, Ok(mut engine)) = (running, engine.try_lock()) {
        engine.come_back();
    }
}

impl TranscriptionEngine {
    /// After a fault, in the pass that `began` then: the helper is of no use any more, and the smallest
    /// model opens on the processor.
    pub(super) fn fall_back(&mut self, fault: ErrorKind, began: Instant) {
        self.helper = None;
        let failed = self.current_model.clone().unwrap_or_default();
        let mut back = lock(&self.back);
        back.loaded.get_or_insert(failed.clone());
        back.model = failed.clone();
        // Base needs half the room of Small on the card.
        if failed == WhisperModel::Small && self.is_model_downloaded(&WhisperModel::Base) {
            back.model = WhisperModel::Base;
        }
        let another = back.faults.another_try(Instant::now());
        drop(back);
        if another {
            self.way_back();
        }
        let opened = self.open(&gpu::ladder(&self.model_dir, &failed), None);
        if opened.is_err() {
            self.empty(); // or the check and "Songs" would take the dead helper for a listener
        }
        CARD_FAILED.store(true, SeqCst);
        lock(&self.back).since = Some(Instant::now());
        let ms = began.elapsed().as_millis();
        log::warn!("the graphics card failed ({fault:?}); the processor after {ms} ms: {opened:?}");
        self.changed = Some(Change {
            action: 1,
            reason_code: match fault {
                ErrorKind::TimedOut => 2,
                ErrorKind::InvalidData => 3,
                _ => 1,
            },
            value: ms as u64,
            model: opened.map_or(-1, |()| self.place()),
            pass_ms: None,
        });
    }

    /// Of the model that listens, in `WhisperModel::ALL`.
    fn place(&self) -> i8 {
        let place = |m| WhisperModel::ALL.iter().position(|a| a == m);
        self.current_model().and_then(place).map_or(-1, |i| i as i8)
    }

    pub(super) fn after_a_fault(&self) -> bool {
        !lock(&self.back).faults.0.is_empty()
    }

    /// Whether the processor listens while a way back is under way. That one holds the record until it
    /// ends, and a helper that it left there takes the next pass.
    pub(super) fn bridges(&self) -> bool {
        let under_way = Arc::strong_count(&self.back) > 1 || lock(&self.back).ready.is_some();
        self.helper.is_none() && under_way
    }

    /// Starts a new helper, and another one while the faults allow it. One that does not keep up may not
    /// listen, as at a load, but it is no fault: the next one comes after a wait. A load ends this, a wait
    /// too: its turn comes later, so nothing starts here any more, and its `back` is a new one.
    fn way_back(&self) {
        let (Some(card), back) = (self.card.clone(), Arc::clone(&self.back)) else {
            return;
        };
        let model = lock(&back).model.clone();
        let (turn, decoder) = (card.turn(), self.decoder_for(&model));
        let (began, mut waits) = (Instant::now(), 0);
        std::thread::spawn(move || loop {
            let started = card.start(turn, &model, LIMIT);
            let timed = started.and_then(|mut h| Ok((h.faster_of_two(&decoder)?, h)));
            let wait = match timed {
                Ok(new) if new.0 <= SLOWEST_MS => break lock(&back).ready = Some(new),
                Ok((ms, slow)) => {
                    drop(slow); // its process ends, and the card is free in the wait
                    log::warn!("the new helper on the graphics card is too slow: {ms} ms");
                    waits += 1;
                    next_wait(waits - 1, began.elapsed())
                }
                Err(ErrorKind::Interrupted) => break,
                Err(fault) => {
                    log::warn!("the graphics card got no new helper ({fault:?})");
                    let another = lock(&back).faults.another_try(Instant::now());
                    another.then_some(Duration::ZERO)
                }
            };
            let Some(wait) = wait else { break };
            std::thread::sleep(wait);
        });
    }

    /// The new helper listens from here on, if it is ready.
    pub(super) fn come_back(&mut self) {
        let mut back = lock(&self.back);
        let Some((ms, helper)) = back.ready.take() else {
            return;
        };
        let (model, since) = (back.model.clone(), back.since);
        drop(back);
        self.on_card(model.clone(), helper);
        self.note(model, Backend::Vulkan, Some(ms));
        self.changed = Some(Change {
            value: since.map_or(0, |at| at.elapsed().as_millis() as u64),
            model: self.place(),
            pass_ms: Some(ms),
            ..Change::default()
        });
    }

    /// A press of "Songs": a helper that is ready takes the session, and a card that was left alone
    /// long ago gets another try, beside it. None while a way back is under way: a second one would end
    /// its helper, and that would be written down as a fault.
    pub fn songs(&mut self, now: Instant) {
        self.come_back();
        self.changed = None; // the session's first line has the model that listens now
        if self.helper.is_none() && !self.bridges() && lock(&self.back).faults.long_past(now) {
            self.way_back();
        }
    }
}
