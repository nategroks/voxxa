//! The listening loop: audio → VAD → recogniser → conductor (ADR-013,
//! ADR-014). One function for the GUI (`commands::start_listening_with_state`)
//! and for `voxxad`; each passes its own clock, recogniser and event sink.

pub use crate::aligner::{check_setlist, Input};
use crate::aligner::{Action, Conductor, MachineState};
use crate::transcription::{Recognizer, Stitcher};
use crate::vad::VadEngine;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError::*};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Serialize, Clone)]
pub struct MicLevel {
    /// Peak amplitude in this window, 0.0–1.0. Clipped to 1.0 if the mic is hot.
    pub peak: f32,
    /// RMS energy in the same window — what the VAD effectively sees.
    pub rms: f32,
}

/// One row of the conductor's per-song confidence table, denormalised with
/// the song title so the frontend can render without a second lookup.
#[derive(Debug, Serialize, Clone)]
pub struct DetectionRow {
    pub song_index: usize,
    pub song_title: String,
    pub probability: f64,
    pub raw_score: f64,
}

/// What the loop reports, in order, each with the clock reading it happened at.
pub enum Event {
    /// A conductor input, reported just before the conductor gets it.
    Input(Input),
    /// The conductor's answer to that input, with the setlist's slide count.
    Action(Action, Option<usize>),
    /// The conductor's state after a tick, when it changed.
    State(MachineState, bool),
    Mic(MicLevel),
    /// Top song candidates after a transcript.
    Detection(Vec<DetectionRow>),
    /// The recogniser failed on one hop; the loop goes on.
    Error(String),
    /// The whole text of one decoded hop's window, before stitching. Not a
    /// conductor input: the stitched `Input::Heard` that may follow is.
    Window(String),
    /// A `trace` line (ADR-003 amendment 1): numbers only, session log only.
    Trace(Trace),
}

/// The `trace` kinds, one variant each, its numbers in the emitting module's struct (ADR-003 amendment 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trace {
    Level(crate::input::Level),
    Watchdog(crate::readiness::watchdog::Change),
    /// The operator's HOLD, STOP FOLLOWING, move or confirm (V14; the app's session log).
    Operator(crate::session::Operator),
    /// The fate of one conductor move after dispatch (V21; numbers only): `result` 1 sent,
    /// 0 refused; `reason_code` 0 sent, 1 held, 2 position uncertain, 3 other, 4 moved in the
    /// app, 5 the check could not read the app (T-06).
    Dispatch {
        result: u8,
        reason_code: u8,
    },
}

const TICK_EVERY: Duration = Duration::from_millis(200);
// ~33 Hz UI updates — fast enough to look live, cheap enough to ignore.
const MIC_EMIT_EVERY: Duration = Duration::from_millis(33);
/// The recogniser decodes only after speech within this much audio, and not
/// while the loop is more than this far behind the audio (ADR-014).
const HOP: Duration = Duration::from_secs(1);
/// `Rolling`'s window: after this much silence no window holds a word from
/// before it.
const WINDOW: Duration = Duration::from_secs(5);

/// Run until `run` clears (a stop: returns false) or the audio channel closes
/// while `run` is still set (device loss or end of file: returns true).
/// `clock` maps the number of 16 kHz samples received so far to the time the
/// conductor sees; `recognizer` gets every chunk and hands back hypotheses.
/// `input` is the input chain's config (V3b): `None` leaves every sample alone.
#[allow(clippy::too_many_arguments)] // one more than clippy's 7; the callers name each
pub fn run(
    rx: Receiver<Vec<f32>>,
    run: &AtomicBool,
    vad: &Mutex<VadEngine>,
    input: Option<crate::input::InputConfig>,
    conductor: &Mutex<Option<Conductor>>,
    recognizer: &mut impl Recognizer,
    mut clock: impl FnMut(u64) -> Instant,
    mut sink: impl FnMut(Instant, Event),
) -> bool {
    let (mut last_state, mut last_blank) = (MachineState::Listening, true);
    let mut received: u64 = 0;
    let start = clock(0);
    let (mut last_tick, mut last_mic_emit) = (start, start);
    // Audio received at the last speech, and the lag behind the audio the
    // last time the queue was empty (device latency, dropped samples).
    let (mut spoke_at, mut caught_up) = (None, Duration::ZERO);
    // Windows overlap: the conductor hears only what each hop adds.
    let mut stitcher = Stitcher::default();
    // The input chain (gain, 100 Hz high-pass, level lines) and the VAD's band gate, only when configured.
    let mut chain = crate::input::InputChain::start(input, &mut vad.blocking_lock());
    let (mut peak_window, mut sumsq_window, mut samples_window) = (0.0f32, 0.0f64, 0usize);
    // Apply one input under the conductor lock; `extra` reads more state
    // under the same lock (the detection rows).
    let apply = |input: Input, now, extra: &mut dyn FnMut(&Conductor)| {
        let mut cl = conductor.blocking_lock();
        cl.as_mut().map_or((Action::Noop, None), |c| {
            let action = c.apply(&input, now);
            extra(c);
            (action, Some(c.total_slides()))
        })
    };

    while run.load(Ordering::SeqCst) {
        let now = clock(received);

        // Periodic tick — drives time-based transitions (silence → blank).
        if now.duration_since(last_tick) >= TICK_EVERY {
            last_tick = now;
            sink(now, Event::Input(Input::Tick));
            let (action, total) = apply(Input::Tick, now, &mut |_| {});
            sink(now, Event::Action(action, total));
            let snap = conductor
                .blocking_lock()
                .as_ref()
                .map(|c| (c.state(), c.is_blank()));
            if let Some((s, b)) = snap.filter(|&snap| snap != (last_state, last_blank)) {
                sink(now, Event::State(s, b));
                (last_state, last_blank) = (s, b);
            }
        }

        // How far the loop is behind the audio. On a sample clock this is
        // always 0, so a file-speed run never skips a hop.
        let lag = (now - start).saturating_sub(Duration::from_millis(received / 16));
        let next = rx.try_recv().or_else(|_| {
            caught_up = lag;
            rx.recv_timeout(Duration::from_millis(100))
        });
        let mut samples = match next {
            Ok(samples) => samples,
            Err(Timeout) => continue,
            Err(Disconnected) => {
                // Stop also closes the channel; only a loss while this
                // session should still run is a device loss.
                let disconnected = run.load(Ordering::SeqCst);
                log::warn!("[AUDIO] capture channel closed (device lost: {disconnected})");
                return disconnected;
            }
        };
        received += samples.len() as u64;
        let level = chain.as_mut().and_then(|c| c.process(&mut samples));
        // Mic level: peak + sum-of-squares across the emission window, so
        // operators can verify mic signal at a glance.
        for &s in &samples {
            peak_window = peak_window.max(s.abs());
            sumsq_window += (s as f64) * (s as f64);
        }
        samples_window += samples.len();
        if now.duration_since(last_mic_emit) >= MIC_EMIT_EVERY {
            // An empty window has a zero sum, so its RMS is 0.
            let rms = (sumsq_window / samples_window.max(1) as f64).sqrt() as f32;
            let peak = peak_window.min(1.0);
            sink(now, Event::Mic(MicLevel { peak, rms }));
            (peak_window, sumsq_window, samples_window) = (0.0, 0.0, 0);
            last_mic_emit = now;
        }

        let speaking = {
            let mut v = vad.blocking_lock();
            v.process(&samples);
            v.is_in_speech()
        };
        if speaking {
            spoke_at = Some(received);
            sink(now, Event::Input(Input::Speech));
            apply(Input::Speech, now, &mut |_| {});
        }
        // Stamped at the second's end, so after this chunk's speech: the log's `t` never goes back.
        if let Some(level) = level {
            sink(clock(received), Event::Trace(Trace::Level(level)));
        }
        // Decode only after speech in the last hop, and skip hops (never
        // catch up) while more than a hop behind.
        let silent = Duration::from_millis((received - spoke_at.unwrap_or(0)) / 16);
        let recent = spoke_at.is_some() && silent < HOP;
        if !recent {
            stitcher.pause(spoke_at.is_none() || silent >= WINDOW);
        }
        recognizer.gate(recent && lag.saturating_sub(caught_up) <= HOP);
        for hypothesis in recognizer.feed(&samples) {
            // The end of the hop's audio; on a wall clock, when its text is ready.
            let now = clock(received);
            if let Some(e) = hypothesis.error {
                log::error!("Transcription error: {e}");
                sink(now, Event::Error(e));
                continue;
            }
            // One line per decoded hop, whatever the stitcher holds back.
            sink(now, Event::Window(hypothesis.text()));
            // What this hop adds; this text is logged and applied, so
            // replay needs no recogniser.
            let Some(text) = stitcher.next(&hypothesis.words) else {
                continue;
            };
            // A count, never the words, at any level: the log is the
            // diagnostics report's ring buffer (#102, ADR-018).
            log::info!("Heard {} words", text.split_whitespace().count());
            sink(now, Event::Input(Input::Heard(text.clone())));
            let mut rows = Vec::new();
            let (action, total) = apply(Input::Heard(text), now, &mut |c| {
                let titles = c.song_titles();
                // Top 5 candidates is enough — beyond that the UI bars get noisy.
                rows = (c.last_scores().iter().take(5))
                    .map(|s| DetectionRow {
                        song_index: s.song_index,
                        song_title: titles.get(s.song_index).cloned().unwrap_or_default(),
                        probability: s.probability,
                        raw_score: s.raw_score,
                    })
                    .collect();
            });
            if !rows.is_empty() {
                sink(now, Event::Detection(rows));
            }
            // Bias the next decodes towards the slides around this one.
            if let Action::Goto {
                slide_text,
                next_slide_text,
                ..
            } = &action
            {
                let next = next_slide_text.as_deref().unwrap_or_default();
                recognizer.bias(&format!("{slide_text} {next}"));
            }
            sink(now, Event::Action(action, total));
        }
    }
    false
}
