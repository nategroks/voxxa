//! The recogniser seam: any engine that turns a 16 kHz
//! stream into timed words. Whisper sits behind it as [`Rolling`], a 5 s
//! window decoded once or twice a second ([`hop_for`]).

use super::fallback::Change;
use crate::aligner::Heard;
use anyhow::Result;
use serde::Serialize;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// A session whose p95 pass time is over this many ms is amber.
pub const SLOW_PASS_MS: u32 = 1000;

/// The ms of audio between two decodes, by the timed pass of the model in use
/// (`InUse::pass_ms`; none on the processor): half a second where a pass of
/// silence takes 300 ms or less, for a sung one takes up to 200 ms longer
/// (`gpu.rs`) and the next is due then; else a second.
pub fn hop_for(pass_ms: Option<u128>) -> u64 {
    match pass_ms {
        Some(..=300) => 500,
        _ => 1000,
    }
}

/// Wall-clock ms per decoder pass over a session, by nearest rank. whisper-rs
/// 0.13 exposes no encode or decode time and no fallback count: not measured.
#[derive(Debug, PartialEq, Serialize)]
pub struct PassTimes {
    pub n: usize,
    pub median: u32,
    pub p95: u32,
    pub max: u32,
}

impl PassTimes {
    /// Sorts `v` in place.
    pub fn of(v: &mut [u32]) -> Self {
        v.sort_unstable();
        // Rank ceil(q n / 100); no pass is 0.
        let at = |q: usize| (v.get((v.len() * q).div_ceil(100).wrapping_sub(1))).map_or(0, |&m| m);
        PassTimes {
            n: v.len(),
            median: at(50),
            p95: at(95),
            max: at(100),
        }
    }
}

/// Samples per second of the stream every recogniser is fed.
pub const RATE: u64 = 16_000;

/// A word, its start in stream seconds, and a confidence from 0 to 1.
pub type Word = (String, f32, f32);

/// What a recogniser heard in one hop.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hypothesis {
    /// In order. Starts are stream time (samples fed / 16,000), not window
    /// time.
    pub words: Vec<Word>,
    /// Stream time, in seconds, where the decoded audio ends.
    pub end: f32,
    /// The hop's inference failed; `words` is empty.
    pub error: Option<String>,
}

impl Hypothesis {
    /// The words joined by spaces.
    pub fn text(&self) -> String {
        let words: Vec<&str> = self.words.iter().map(|w| w.0.as_str()).collect();
        words.join(" ")
    }

    /// The words as the conductor takes them, each start in whole ms.
    pub fn heard(&self) -> Vec<Heard> {
        (self.words.iter())
            .map(|(text, start, _)| Heard {
                text: text.clone(),
                at: (f64::from(*start) * 1000.0).round() as u64,
            })
            .collect()
    }
}

/// One segment's words: `text` (the segment's whole text) split on
/// whitespace, timed by `tokens` (text, start in seconds, probability).
/// A token led by a space, and the first token, starts a word: the word
/// takes its start and the mean probability of the word's tokens. Token
/// text can be cut inside a UTF-8 character, so only its leading space is
/// trusted. If the counts differ, the words left over take the last known
/// start and probability.
pub fn words_from_tokens(text: &str, tokens: &[(String, f32, f32)]) -> Vec<Word> {
    let mut starts: Vec<(f32, f32, f32)> = Vec::new(); // start, sum of p, tokens
    for (piece, t0, p) in tokens.iter().filter(|t| !t.0.trim().is_empty()) {
        match starts.last_mut() {
            Some(w) if !piece.starts_with(' ') => (w.1, w.2) = (w.1 + p, w.2 + 1.0),
            _ => starts.push((*t0, *p, 1.0)),
        }
    }
    (text.split_whitespace().enumerate())
        .map(|(i, word)| {
            let last = starts.last().copied().unwrap_or((0.0, 0.0, 1.0));
            let (t, p, n) = starts.get(i).copied().unwrap_or(last);
            (word.to_string(), t, p / n)
        })
        .collect()
}

/// The fewest words the conductor reads in a transcript
/// (`Conductor::on_transcript` drops shorter ones).
pub const MIN_WORDS: usize = 4;
/// The sound in one window of [`Rolling`]. For so long after a word a window may hold it.
pub const WINDOW: Duration = Duration::from_secs(5);
/// Words the stitcher remembers: more than a window holds.
const KEEP: usize = 32;
/// Words that start less than this many seconds apart belong together: one line that is sung on, or
/// one word that two passes placed a little differently.
const TOGETHER: f32 = 1.5;
/// So long without a mark may be a pause; the time between two marks of one line is shorter.
const PAUSE: Duration = Duration::from_secs(1);

/// Turns overlapping hypotheses into what the conductor hears.
/// Consecutive windows share 4 s of audio or more, so each
/// hypothesis starts with words already heard; only the words after them
/// are new. New words are held until there are [`MIN_WORDS`] of them, so
/// the conductor gets each word once, in order, every 1 to 3 s of singing.
#[derive(Debug, Default)]
pub struct Stitcher {
    /// The words heard so far (the latest [`KEEP`]), each as the newest window
    /// has it: the one before may have cut it. At two passes a second most
    /// windows cut a word, and words kept as first heard would soon line up
    /// with nothing.
    heard: Vec<Word>,
    /// How many of the last ones are not yet handed on.
    held: usize,
    /// The longest time without a mark of the detector since the last hypothesis.
    silent: Duration,
}

impl Stitcher {
    /// The detector has marked no voice for so long: the loop says it with every chunk of sound.
    pub fn silence(&mut self, silent: Duration) {
        self.silent = self.silent.max(silent);
    }

    /// The text to hand the conductor for the words of one hypothesis, whose window ends at `end`,
    /// or `None` while fewer than [`MIN_WORDS`] new words are held.
    pub fn next(&mut self, words: &[Word], end: f32) -> Option<String> {
        let silent = std::mem::take(&mut self.silent);
        // No mark for a whole window: a line sung again is new. Words that this window still holds are
        // not, for the room may have sung on where no mark came. One word at its old time says so: a
        // window's first words may be timed seconds too early.
        let long = silent >= WINDOW;
        let known = overlap(&self.heard, words, if long { TOGETHER } else { f32::MAX });
        if long && known == 0 {
            let first = words.first().map_or(f32::MAX, |w| w.1);
            self.heard.retain(|w| w.1 + TOGETHER > first);
            self.held = self.held.min(self.heard.len());
        }
        // Words that wait for a fourth end with a pause: no mark and no next word. Before the next
        // line they would only say that the room is still on the old one. The later of a word's two
        // times counts.
        let next = words.get(known).map_or(end, |w| w.1);
        let last = self.heard.last().into_iter().chain(words[..known].last());
        if silent >= PAUSE && last.fold(0.0, |t, w| w.1.max(t)) + TOGETHER < next {
            self.held = 0;
        }
        if known < words.len() {
            // New words follow, so the overlap reaches the last word heard.
            self.heard.truncate(self.heard.len() - known);
            self.heard.extend_from_slice(words);
            self.held += words.len() - known;
        }
        let text = (self.held >= MIN_WORDS).then(|| {
            let new = self.heard.len() - std::mem::take(&mut self.held);
            let text: Vec<&str> = self.heard[new..].iter().map(|w| w.0.as_str()).collect();
            text.join(" ")
        });
        self.heard.drain(..self.heard.len().saturating_sub(KEEP));
        text
    }
}

/// How many leading words of `new` repeat the end of `sent`. `new[0]` is
/// lined up with each word of `sent` in turn; the line-up where the most
/// words agree (ignoring case and punctuation, and at least half of those
/// compared) wins, and of equal ones the line-up whose word times agree
/// best. Whisper may mishear a word cut by the window edge, so not every
/// word has to agree. One of those that agree has to stand less than
/// `within` seconds from its old time.
pub fn overlap(sent: &[Word], new: &[Word], within: f32) -> usize {
    let key = |w: &Word| -> String {
        (w.0.chars().filter(|c| c.is_alphanumeric()))
            .flat_map(char::to_lowercase)
            .collect()
    };
    let keys = |words: &[Word]| words.iter().map(key).collect::<Vec<_>>();
    let (sent_keys, new_keys) = (keys(sent), keys(new));
    let mut best = (0, f32::MAX, 0); // words that agree, time gap, overlap
    for (i, at) in sent.iter().enumerate() {
        let len = (sent.len() - i).min(new.len());
        let same = (0..len).filter(|&k| sent_keys[i + k] == new_keys[k]);
        let off = |k: usize| (sent[i + k].1 - new[k].1).abs();
        let (near, agree) = (same.clone().any(|k| off(k) < within), same.count());
        let gap = new.first().map_or(0.0, |w| (at.1 - w.1).abs());
        if near && agree * 2 >= len && (agree > best.0 || agree == best.0 && gap < best.1) {
            best = (agree, gap, len);
        }
    }
    best.2
}

/// The recogniser. `feed` gets every sample of the stream once, in
/// order.
pub trait Recognizer {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis>;
    /// Text the next decodes may be biased towards (the slides around the
    /// current one).
    fn bias(&mut self, text: &str);
    /// Audio between two decodes. The loop skips one while it is further behind.
    fn hop(&self) -> Duration;
    /// While closed, audio still enters the stream but nothing is decoded:
    /// the loop closes it on silence and while it is behind.
    /// Engines that cost little may ignore it.
    fn gate(&mut self, _open: bool) {}
    /// Whether the last [`feed`](Recognizer::feed) ended with another listener: what was heard before
    /// it says nothing of what comes.
    fn changed(&self) -> Option<Change> {
        None
    }
}

/// Decodes one window of audio into words timed from the window's start.
pub trait Decode {
    fn decode(&mut self, window: &[f32], prompt: Option<&str>) -> Result<Vec<Word>>;
    /// Whether another listener takes over from here on; said once.
    fn changed(&mut self) -> Option<Change> {
        None
    }
}

impl Decode for super::TranscriptionEngine {
    fn decode(&mut self, window: &[f32], prompt: Option<&str>) -> Result<Vec<Word>> {
        self.words(window, prompt)
    }
    fn changed(&mut self) -> Option<Change> {
        self.changed.take()
    }
}

/// The GUI's shared engine: locked per decode, not per chunk, so model
/// commands are not held up between hops.
impl Decode for Arc<Mutex<super::TranscriptionEngine>> {
    fn decode(&mut self, window: &[f32], prompt: Option<&str>) -> Result<Vec<Word>> {
        self.blocking_lock().words(window, prompt)
    }
    fn changed(&mut self) -> Option<Change> {
        self.blocking_lock().changed.take()
    }
}

/// A rolling window over the stream, decoded once per hop while the gate is
/// open. Several hop boundaries in one `feed` give one decode, of the newest
/// window.
pub struct Rolling<D> {
    decode: D,
    pub window_ms: u64,
    pub hop_ms: u64,
    /// Pass the text given to [`Recognizer::bias`] to the engine (Whisper's
    /// `initial_prompt`). Off by default: it may hallucinate.
    pub bias_enabled: bool,
    prompt: Option<String>,
    window: Vec<f32>,
    fed: u64,
    next_hop: u64,
    open: bool,
    changed: Option<Change>,
    /// Wall-clock ms of every decoder pass so far.
    pub pass_ms: Vec<u32>,
}

impl<D: Decode> Rolling<D> {
    /// A 5 s window and a 1 s hop, unbiased, gate open.
    pub fn new(decode: D) -> Self {
        Rolling {
            decode,
            window_ms: WINDOW.as_millis() as u64,
            hop_ms: 1000,
            bias_enabled: false,
            prompt: None,
            window: Vec::new(),
            fed: 0,
            next_hop: 0,
            open: true,
            changed: None,
            pass_ms: Vec::new(),
        }
    }

    /// Samples fed so far.
    pub fn fed(&self) -> u64 {
        self.fed
    }

    pub fn decoder(&self) -> &D {
        &self.decode
    }
}

impl<D: Decode> Recognizer for Rolling<D> {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        self.changed = None;
        let hop = (self.hop_ms * RATE / 1000).max(1);
        let keep = (self.window_ms * RATE / 1000) as usize;
        if self.next_hop == 0 {
            self.next_hop = hop;
        }
        self.window.extend_from_slice(pcm16k);
        self.fed += pcm16k.len() as u64;
        let over = self.window.len().saturating_sub(keep);
        self.window.drain(..over);
        if self.fed < self.next_hop {
            return Vec::new();
        }
        // The next boundary after everything fed: hops that fell inside
        // this call are not decoded one by one.
        self.next_hop = (self.fed / hop + 1) * hop;
        if !self.open {
            return Vec::new();
        }
        let start = (self.fed - self.window.len() as u64) as f32 / RATE as f32;
        let end = self.fed as f32 / RATE as f32;
        let prompt = self.prompt.as_deref().filter(|_| self.bias_enabled);
        let began = Instant::now();
        let decoded = self.decode.decode(&self.window, prompt);
        let ms = began.elapsed().as_millis() as u32;
        log::info!("Pass {ms} ms");
        self.pass_ms.push(ms);
        self.changed = self.decode.changed();
        if let Some(change) = &self.changed {
            self.hop_ms = hop_for(change.pass_ms);
        }
        let hypothesis = match decoded {
            Ok(words) if words.is_empty() => return Vec::new(),
            Ok(words) => Hypothesis {
                // Whisper's token times are a heuristic: late tokens can
                // land past the window or before the word ahead of them.
                // Clamp each to the window and never before the last word.
                words: (words.into_iter())
                    .scan(0.0f32, |last, (w, t, c)| {
                        *last = t.max(*last).min(end - start);
                        Some((w, start + *last, c))
                    })
                    .collect(),
                end,
                error: None,
            },
            Err(e) => Hypothesis {
                end,
                error: Some(e.to_string()),
                ..Hypothesis::default()
            },
        };
        vec![hypothesis]
    }

    fn bias(&mut self, text: &str) {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        self.prompt = Some(text).filter(|t| !t.is_empty());
    }

    fn hop(&self) -> Duration {
        Duration::from_millis(self.hop_ms)
    }

    fn gate(&mut self, open: bool) {
        self.open = open;
    }

    fn changed(&self) -> Option<Change> {
        self.changed.clone()
    }
}
