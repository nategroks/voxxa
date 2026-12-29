//! The listening loop: audio → VAD → recogniser → conductor.
//! One function for the GUI (`commands::start_listening_with_state`)
//! and for `voxxad`; each passes its own clock, recogniser and event sink.

pub use crate::aligner::{check_setlist, Heard, Input};
use crate::aligner::{Action, Conductor, MachineState};
pub use crate::session::Trace;
use crate::transcription::recognizer::{Recognizer, Stitcher, RATE, WINDOW};
use crate::vad::VadEngine;
use serde::Serialize;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, RecvTimeoutError::*};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Serialize, Clone)]
pub struct MicLevel {
    /// Peak amplitude in this window, 0.0–1.0. Clipped to 1.0 if the mic is hot.
    pub peak: f32,
    /// RMS energy in the same window, before the VAD's own levelling (`vad/level.rs`).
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
    /// A `trace` line: numbers only, session log only.
    Trace(Trace),
}

const TICK_EVERY: Duration = Duration::from_millis(200);
// ~33 Hz UI updates — fast enough to look live, cheap enough to ignore.
const MIC_EMIT_EVERY: Duration = Duration::from_millis(33);
/// The recogniser listens on for this much audio after the detector's last mark, at any hop: the
/// detector misses singing over a band. It is `Rolling`'s
/// window, so after it no window holds a word from before that mark.
pub(crate) const SPOKE: Duration = WINDOW;

/// How the loop `listen` ended: whether the device was lost, and whether it crashed. A crash is a lost
/// device too, unless voxxa was off by then: `run` is read right after it. What the crash itself says is
/// not logged, for it can hold words that were sung.
pub fn caught(run: &AtomicBool, listen: impl FnOnce() -> bool) -> (bool, bool) {
    let crashed = |_| {
        log::error!("[LISTEN] the listening loop stopped by itself");
        (run.load(SeqCst), true)
    };
    catch_unwind(AssertUnwindSafe(listen)).map_or_else(crashed, |lost| (lost, false))
}

/// Run until `run` clears (a stop: returns false) or the audio channel closes
/// while `run` is still set (device loss or end of file: returns true).
/// `clock` maps the number of 16 kHz samples received so far to the time the
/// conductor sees; `recognizer` gets every chunk and hands back hypotheses.
/// `input` is the input chain's config: `None` leaves every sample alone.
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
    // Then nothing captured waits, so that tells too when the stream was at
    // 0 ms, by this clock. Sound the device still holds makes it a little
    // late. Sound it loses while the loop is behind makes it early by that
    // much, until the queue is next empty. Not from `caught_up`: that is 0
    // where sound waited before the loop began.
    let (mut spoke_at, mut caught_up, mut zero) = (None, Duration::ZERO, start);
    // Windows overlap: the conductor hears only what each hop adds.
    let mut stitcher = Stitcher::default();
    // The pass due at the last whole second was skipped: the loop was behind.
    let mut late = false;
    // The input chain (gain, 100 Hz high-pass, level lines) and the VAD's band gate, only when configured.
    let mut chain = crate::input::InputChain::start(input, &mut vad.blocking_lock());
    let (mut peak_window, mut sumsq_window, mut samples_window) = (0.0f32, 0.0f64, 0usize);
    // Apply one input under the conductor lock, only while this loop's run is on, read under that
    // lock (Off, or the hand-back's anchor, ends it there). The input is logged inside,
    // so one the run check discards never reaches the log. `extra` reads more state
    // under the same lock (the detection rows).
    let apply = |input: Input,
                 now,
                 sink: &mut dyn FnMut(Instant, Event),
                 extra: &mut dyn FnMut(&Conductor)| {
        let mut cl = conductor.blocking_lock();
        let live = cl.as_mut().filter(|c| run.load(SeqCst) && c.takes(&input));
        live.map_or((Action::Noop, None), |c| {
            let action = c.apply(&input, now);
            sink(now, Event::Input(input));
            if let Some(why) = c.reader_move() {
                sink(now, Event::Trace(Trace::Reader(why)));
            }
            extra(c);
            (action, Some(c.total_slides()))
        })
    };

    while run.load(SeqCst) {
        let now = clock(received);
        // How far the loop is behind the audio. On a sample clock this is
        // always 0, so a file-speed run never skips a hop.
        let stream = Duration::from_millis(received / 16);
        let lag = (now - start).saturating_sub(stream);
        let behind = lag.saturating_sub(caught_up) > recognizer.hop();

        // Periodic tick — drives time-based transitions (silence → blank). While the loop is
        // behind there may be a voice in the sound that waits: a slow pass is no silence.
        if now.duration_since(last_tick) >= TICK_EVERY && !behind {
            last_tick = now;
            let (action, total) = apply(Input::Tick, now, &mut sink, &mut |_| {});
            (action.around().iter()).for_each(|text| recognizer.bias(text));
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

        let next = rx.try_recv().or_else(|_| {
            (caught_up, zero) = (lag, now.checked_sub(stream).unwrap_or(start));
            rx.recv_timeout(Duration::from_millis(100))
        });
        let mut samples = match next {
            Ok(samples) => samples,
            Err(Timeout) => continue,
            Err(Disconnected) => {
                // Stop also closes the channel; only a loss while this
                // session should still run is a device loss.
                let disconnected = run.load(SeqCst);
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
            apply(Input::Speech, now, &mut sink, &mut |_| {});
        }
        // Stamped at the second's end, so after this chunk's speech: the log's `t` never goes back.
        if let Some(level) = level {
            sink(clock(received), Event::Trace(Trace::Level(level)));
        }
        // Decode only while speech is recent, and skip hops (never catch up) while more than a
        // hop behind. The stitcher hears of the silence: it says which words are forgotten.
        let silent = Duration::from_millis((received - spoke_at.unwrap_or(0)) / 16);
        let recent = spoke_at.is_some() && silent < SPOKE;
        stitcher.silence(silent);
        let open = recent && lag.saturating_sub(caught_up) <= recognizer.hop();
        recognizer.gate(open);
        let whole = received / RATE > (received - samples.len() as u64) / RATE;
        late = if whole { recent && !open } else { late };
        let heard = recognizer.feed(&samples);
        // For seconds nobody listened: a line may be sung again since, and no clock may count them.
        if let Some(change) = recognizer.changed() {
            let now = clock(received);
            stitcher.silence(WINDOW);
            (conductor.blocking_lock().iter_mut()).for_each(|c| c.hears_anew(now));
            sink(now, Event::Trace(Trace::Listener(change)));
        }
        for hypothesis in heard {
            // The end of the hop's audio; on a wall clock, when its text is ready.
            let now = clock(received);
            if let Some(e) = hypothesis.error {
                log::error!("Transcription error: {e}");
                sink(now, Event::Error(e));
                continue;
            }
            // The words are timed in the stream, and the sound went on while they were decoded.
            apply(Input::Clock(now - zero), now, &mut sink, &mut |_| {});
            // One window per decoded hop, whatever the stitcher holds back. Its answer is a move
            // of the reader or nothing.
            let (window, mut dark) = (Input::Window(hypothesis.heard()), false);
            let (action, total) = apply(window, now, &mut sink, &mut |c| dark = c.is_blank());
            if let Some(text) = action.around() {
                recognizer.bias(&text);
                sink(now, Event::Action(action, total));
            }
            // While the screen is dark the conductor hears what it would at one pass a second: only
            // the newest text may start a song then, and a shorter one passes the start bar by
            // chance more often, in talk too (its note on talk). A half second
            // counts when the whole one before it was skipped, or a slow card might start nothing.
            if dark && !whole && !late {
                continue;
            }
            // What this hop adds; this text is logged and applied, so
            // replay needs no recogniser.
            let Some(text) = stitcher.next(&hypothesis.words, hypothesis.end) else {
                continue;
            };
            // A count, never the words, at any level: the log is the
            // diagnostics report's ring buffer.
            log::info!("Heard {} words", text.split_whitespace().count());
            let mut rows = Vec::new();
            let (action, total) = apply(Input::Heard(text), now, &mut sink, &mut |c| {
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
            (action.around().iter()).for_each(|text| recognizer.bias(text));
            sink(now, Event::Action(action, total));
        }
    }
    false
}
