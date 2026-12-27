//! Voice Activity Detection.
//!
//! Primary backend: Silero VAD via the `voice_activity_detector` crate, which
//! bundles the Silero ONNX model and links ONNX Runtime at build time. We feed
//! it fixed 512-sample windows at 16 kHz (the size Silero v5
//! documents), as they came and lifted toward one loudness (`level.rs`), and apply hysteresis (`vad_speech_enter_prob: 0.60`,
//! `vad_speech_exit_prob: 0.35`) to convert per-frame probabilities into a
//! stable speech / silence signal.
//!
//! Fallback backend: simple RMS-energy threshold. Used only when Silero fails
//! to initialise (rare — typically only on platforms ORT doesn't support).

mod level;

use crate::input::{cascade, Biquad};
pub use level::Leveller;
use std::f32::consts::FRAC_1_SQRT_2 as BUTTERWORTH_Q;
use voice_activity_detector::VoiceActivityDetector;

// The hysteresis: enter high, leave low.
const ENTER_THRESHOLD: f32 = 0.60;
const EXIT_THRESHOLD: f32 = 0.35;
const ENERGY_THRESHOLD: f32 = 0.005; // RMS — used only by the fallback path

const WINDOW_SIZE: usize = 512; // 32 ms at 16 kHz (Silero v5 expectation)
const SAMPLE_RATE: u32 = 16_000;

/// Speech in milliseconds before declaring an utterance has started. Suppresses single-frame false positives.
/// A sum with any quiet between, on purpose: a voice under a louder band passes `ENTER_THRESHOLD` only now and
/// then, and a count that starts again after 300 ms of quiet loses it.
const MIN_SPEECH_MS: u64 = 250;
/// Trailing silence in milliseconds that ends an utterance.
const MIN_SILENCE_MS: u64 = 300;

enum Backend {
    /// Silero on the feed as it came and on the lifted feed; the surer of the two counts. The lifted one alone can
    /// hear the first line after a quiet room seconds late. The energy fallback has no levelling: every window it
    /// lifted would be speech.
    Silero(Box<[VoiceActivityDetector; 2]>, Leveller),
    Energy,
}

pub struct VadEngine {
    backend: Backend,
    /// Hysteresis state — `true` once a frame crosses the enter threshold and we
    /// haven't crossed the exit threshold since.
    is_speech: bool,
    /// Audio leftover from the previous `process()` call that didn't fill a
    /// full window. Carried forward so we never lose samples on chunk seams.
    pending: Vec<f32>,
    /// Samples of contiguous silence since the last speech frame.
    silence_samples: usize,
    /// Samples of speech since the last utterance ended (independent of `is_speech` latch).
    speech_samples: usize,
    /// The band energy gate: its level in dBFS and the 300 Hz high-pass and 4,000 Hz low-pass. `None` = off.
    gate: Option<(f32, [Biquad; 2])>,
}

impl Default for VadEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl VadEngine {
    pub fn new() -> Self {
        // The crate loads the model once for both.
        let silero = || {
            VoiceActivityDetector::builder()
                .sample_rate(SAMPLE_RATE)
                .chunk_size(WINDOW_SIZE)
                .build()
        };
        let backend = match silero().and_then(|v| Ok([v, silero()?])) {
            Ok(v) => {
                log::info!("[VAD] Silero backend ready");
                Backend::Silero(Box::new(v), Leveller::default())
            }
            Err(e) => {
                log::warn!("[VAD] Silero init failed ({e}); falling back to RMS energy");
                Backend::Energy
            }
        };
        Self {
            backend,
            is_speech: false,
            pending: Vec::with_capacity(WINDOW_SIZE * 2),
            silence_samples: 0,
            speech_samples: 0,
            gate: None,
        }
    }

    /// The energy gate: a window also counts as speech when its
    /// 300-4,000 Hz band is above `db` dBFS. OR'd with Silero's answer, never replacing it; `None` = off.
    pub fn set_band_gate(&mut self, db: Option<f32>) {
        let band = [
            Biquad::new(true, 300.0, BUTTERWORTH_Q),
            Biquad::new(false, 4000.0, BUTTERWORTH_Q),
        ];
        self.gate = db.map(|db| (db, band));
    }

    fn band_open(&mut self, window: &[f32]) -> bool {
        let Some((db, band)) = &mut self.gate else {
            return false;
        };
        let sumsq: f32 = (window.iter()).map(|&s| cascade(band, s).powi(2)).sum();
        10.0 * (sumsq / window.len() as f32).max(1e-12).log10() > *db
    }

    /// Whether the VAD currently believes the user is speaking.
    pub fn is_in_speech(&self) -> bool {
        self.is_speech
    }

    /// Feed a chunk of f32 mono 16 kHz audio; `is_in_speech` tells what it changed.
    pub fn process(&mut self, samples: &[f32]) {
        self.pending.extend_from_slice(samples);

        while self.pending.len() >= WINDOW_SIZE {
            // Drain a single window. Using drain avoids the per-chunk allocation
            // that `clone_from_slice` would force.
            let window: Vec<f32> = self.pending.drain(..WINDOW_SIZE).collect();

            if self.classify_frame(&window) {
                self.speech_samples += window.len();
                self.silence_samples = 0;
            } else {
                self.silence_samples += window.len();
                let min_silence = (MIN_SILENCE_MS as usize * SAMPLE_RATE as usize) / 1000;
                if self.is_speech && self.silence_samples >= min_silence {
                    self.is_speech = false;
                    self.speech_samples = 0;
                }
            }
        }
    }

    /// Run the backend on a 512-sample window and update the hysteresis state.
    /// Returns whether the new latched `is_speech` is true.
    fn classify_frame(&mut self, window: &[f32]) -> bool {
        debug_assert_eq!(window.len(), WINDOW_SIZE);
        // A NaN or an infinity would stay in the detector, the running level and the gate's filters for good, so a
        // window with one counts as silence.
        let broken = !window.iter().map(|s| s * s).sum::<f32>().is_finite();
        let window: &[f32] = if broken { &[0.0; WINDOW_SIZE] } else { window };

        let raw_above = match &mut self.backend {
            Backend::Silero(v, leveller) => {
                let [came, lifted] = &mut **v;
                let prob: f32 = (came.predict(window.iter().copied()))
                    .max(lifted.predict(leveller.apply(window)));
                // Schmitt-trigger hysteresis: once latched into speech, we stay
                // until we cross the lower threshold, so isolated dips between
                // syllables don't pop us out.
                if self.is_speech {
                    prob >= EXIT_THRESHOLD
                } else {
                    prob > ENTER_THRESHOLD
                }
            }
            Backend::Energy => {
                let energy = rms_energy(window);
                energy > ENERGY_THRESHOLD
            }
        };

        // Every window goes through the gate so its filters stay continuous.
        let band = self.band_open(window);
        let raw_above = raw_above || band;

        // Promote to is_speech only once we've held a positive read for the
        // minimum-speech duration. Prevents single-frame noise blips from
        // tripping the conductor.
        if raw_above {
            let min_speech = (MIN_SPEECH_MS as usize * SAMPLE_RATE as usize) / 1000;
            if !self.is_speech && self.speech_samples + WINDOW_SIZE >= min_speech {
                self.is_speech = true;
            }
        }
        // The mark is not taken off here: that's `process()`'s job once
        // `silence_samples` crosses `MIN_SILENCE_MS`.
        raw_above
    }

    pub fn reset(&mut self) {
        self.is_speech = false;
        self.pending.clear();
        self.silence_samples = 0;
        self.speech_samples = 0;
        if let Backend::Silero(v, leveller) = &mut self.backend {
            v.iter_mut().for_each(|v| v.reset());
            *leveller = Leveller::default();
        }
    }
}

fn rms_energy(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}
