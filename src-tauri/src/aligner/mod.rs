//! The state machine that follows the singing and decides when a slide moves or goes blank.
//!
//! Drives slide control via three inputs:
//!   - VAD speech / silence events (per audio frame)
//!   - Whisper transcript chunks (every ~5 s when speech is present)
//!   - Periodic tick (every ~100 ms) for time-based transitions
//!
//! Emits `Action` values that the audio loop dispatches through the active
//! [`crate::presenters::PresentationController`]: `Goto` (move to a specific
//! global slide), `Blank`, `Unblank`, or `Noop`.

pub mod evidence;

use evidence::reader::{Reader, ReaderConfig, Set, Why};
use evidence::{ratio::partial_ratio, EvidenceConfig, Section, Tracker};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slide {
    pub id: usize,
    pub text: String,
    /// `"credit"` on a credit slide (the `.txt` importer), `"off"` on
    /// one that is switched off in FreeShow; absent and then not written on every
    /// other slide, so old setlists and session logs serialise byte for byte (like
    /// `sections`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

impl Slide {
    /// A lyric slide: no `kind`.
    pub fn new(id: usize, text: String) -> Self {
        Self {
            id,
            text,
            kind: None,
        }
    }
    /// Switched off in FreeShow: it keeps its number there and its words in the set, and is never
    /// a target.
    pub fn is_off(&self) -> bool {
        self.kind.as_deref() == Some("off")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Song {
    pub title: String,
    pub slides: Vec<Slide>,
    /// Optional section labels; absent in older setlists and
    /// then not written, so their JSON and replay fingerprint are unchanged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sections: Vec<Section>,
}

impl Song {
    /// The first slide from `from` on that is not switched off.
    pub fn on_from(&self, from: usize) -> Option<usize> {
        (from..self.slides.len()).find(|&i| !self.slides[i].is_off())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Setlist {
    pub setlist: Vec<Song>,
}

/// Where the follower is in the service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineState {
    /// No song detected; audience output blanked, scanning every setlist song.
    Listening,
    /// Inside a song, output is showing the active slide.
    Singing,
    /// Mid-song silence between verses — slide held, output still showing.
    InterVerseSilence,
    /// Mid-song speech that doesn't match any setlist song — output blanked.
    BlankHold,
}

/// Tunable parameters. The defaults are in `Default` below.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartConfig {
    pub silence_to_blank_secs: f64,
    pub unrecognized_speech_to_blank_secs: f64,
    pub song_confidence_floor: f64,
    pub song_second_max: f64,
    /// Absolute minimum partial-ratio score (0–100) the top candidate must
    /// reach before we'll commit to a song. Guards against the case where
    /// softmax-relative confidence is high but every candidate is a poor
    /// absolute match (random speech, instrumental intro, etc.): a
    /// wrong blank is better than a wrong slide.
    pub min_song_match: f64,
    pub min_song_dwell_secs: f64,
    pub slide_advance_debounce_ms: u64,
    pub min_advance_match: f64,
    /// partial_ratio the new transcript needs to start a song or re-show
    /// lyrics. Stricter than an advance: short worship phrases score 70-81.
    pub min_start_match: f64,
    pub advance_margin: f64,
    pub max_buffer_words: usize,
    pub softmax_temperature: f64,
    /// Position tracking within a song. `slide_advance_debounce_ms`
    /// and `advance_margin` are kept for old logs and settings but unused:
    /// `evidence.min_dwell_ms` and `evidence.margin` replace them.
    #[serde(default)]
    pub evidence: EvidenceConfig,
    /// The reader of whole windows. None by default, and in what the window gets:
    /// the older rule alone, and a config without a word of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reader: Option<ReaderConfig>,
}

impl SmartConfig {
    /// This config as the app may run it: with the reader, whose settings come from here alone,
    /// whatever the window has stored. The app moves slides, so the moves at the end of a slide,
    /// before a word of the next is heard, and the quicker way back from the dark are off. They are
    /// for `voxxad`'s shadow run. This is the one place that says so.
    pub fn for_app(mut self) -> Self {
        let reader = self.reader.insert(ReaderConfig::default());
        (reader.ahead, reader.pace, reader.warm) = (false, false, 0.0);
        self
    }
}

impl Default for SmartConfig {
    fn default() -> Self {
        Self {
            silence_to_blank_secs: 3.0,
            unrecognized_speech_to_blank_secs: 5.0,
            song_confidence_floor: 0.60,
            song_second_max: 0.40,
            min_song_match: 40.0,
            min_song_dwell_secs: 8.0,
            slide_advance_debounce_ms: 1500,
            min_advance_match: 70.0,
            min_start_match: 85.0,
            advance_margin: 10.0,
            max_buffer_words: 40,
            softmax_temperature: 12.0,
            evidence: EvidenceConfig::default(),
            reader: None,
        }
    }
}

/// Imperative action the state machine asks the audio loop to perform on the
/// active presenter driver.
#[derive(Debug, Clone)]
pub enum Action {
    Noop,
    /// Move audience output to a specific slide. `global_index` is the index in
    /// the flat setlist; drivers that lack `goto_slide` get translated to a run
    /// of next/prev keys by the dispatcher.
    Goto {
        song_index: usize,
        slide_in_song: usize,
        global_index: usize,
        slide_text: String,
        /// Next slide's text (or `None` at the end of the song). Threaded
        /// through to the slide-advanced UI event so the Stage Display can
        /// show the Next panel without a follow-up backend query.
        next_slide_text: Option<String>,
        song_title: String,
    },
    Blank,
    Unblank,
}

impl Action {
    /// The words a move brings close: its slide's and the next one's.
    pub fn around(&self) -> Option<String> {
        let Action::Goto {
            slide_text,
            next_slide_text,
            ..
        } = self
        else {
            return None;
        };
        let next = next_slide_text.as_deref().unwrap_or_default();
        Some(format!("{slide_text} {next}"))
    }
}

/// One word of an [`Input::Window`]: its text and when it started, in ms of the audio stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    pub text: String,
    pub at: u64,
}

/// One input to the conductor. The listening loop and `voxxad --replay` both
/// apply inputs through [`Conductor::apply`], so a session log that records
/// every input, with its time, reproduces every action.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// The periodic tick that drives time-based transitions.
    Tick,
    /// VAD says someone is speaking.
    Speech,
    /// Every word of one decoded hop's window, before stitching; the hop's `Heard`, if it has
    /// one, comes right after it. For the reader ([`evidence::reader`]); without one it changes
    /// nothing.
    Window(Vec<Heard>),
    /// Which moment of the audio stream, by which words are timed, now is: right before each window,
    /// for a reader that knows the pace of the songs ([`Conductor::takes`]).
    Clock(Duration),
    /// A recogniser transcript.
    Heard(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct SongScore {
    pub song_index: usize,
    pub raw_score: f64,
    pub probability: f64,
}

/// Most songs a setlist may hold. Every transcript is scored against every
/// song (about 70 ms per song in release), so a whole EasyWorship library
/// would delay slide control by minutes. 50 songs take about 3.5 s, longer
/// than the 1-2 s between transcripts with the hop: the bound then
/// rests on the loop's lag gate, which counts this time and skips hops
/// instead of queueing audio.
pub const MAX_SETLIST_SONGS: usize = 50;

/// Reject setlists the conductor cannot follow, before loading them. An
/// empty setlist leaves the conductor in Listening forever; a song with zero
/// slides commits internally but can't fire a Goto.
pub fn check_setlist(songs: &[Song]) -> Result<(), String> {
    if songs.is_empty() {
        return Err("Setlist is empty — no songs to load.".into());
    }
    if songs.len() > MAX_SETLIST_SONGS {
        return Err(format!(
            "This library has {} songs; pick today's songs (at most {MAX_SETLIST_SONGS}).",
            songs.len()
        ));
    }
    songs.iter().try_for_each(evidence::check_sections)?;
    match songs.iter().find(|s| s.slides.is_empty()) {
        Some(bad) => Err(format!(
            "Song \"{}\" has no slides — every song needs at least one.",
            bad.title
        )),
        None => Ok(()),
    }
}

pub struct Conductor {
    songs: Vec<Song>,
    /// `song_offsets[i]` = global index of the first slide of song i.
    song_offsets: Vec<usize>,
    total_slides: usize,
    config: SmartConfig,

    state: MachineState,
    is_blank: bool,
    state_since: Instant,

    current_song: Option<usize>,
    current_slide_in_song: usize,
    song_started_at: Option<Instant>,

    buffer_words: Vec<String>,

    last_speech: Option<Instant>,
    /// The voice detector has given a mark: from then on it says what a voice is, not the words.
    marked: bool,
    /// The operator put this slide up and none of its song's words came since: no silence
    /// clock runs, for a band may play for a minute before anyone sings.
    unsung: bool,
    last_advance: Option<Instant>,
    /// When the first transcript that does not match the current song came
    /// in (None after a match). Unmatched transcripts for
    /// `unrecognized_speech_to_blank_secs` blank.
    unmatched_since: Option<Instant>,
    /// More than one unmatched transcript came since `unmatched_since`.
    unmatched_again: bool,

    /// Most recent per-song softmax scores. Refreshed on every on_transcript
    /// call so the UI can render confidence bars in real time. Empty before
    /// the first transcript arrives.
    last_scores: Vec<SongScore>,
    /// Where in the current song the room is.
    tracker: Tracker,
    /// The reader of whole windows, when `config.reader` is there.
    reader: Option<Reader>,
}

impl Conductor {
    /// A slide that is switched off has no words here, and one without words is never heard, shown
    /// by its words or held.
    pub fn new(mut songs: Vec<Song>, config: SmartConfig) -> Self {
        let slides = songs.iter_mut().flat_map(|song| &mut song.slides);
        (slides.filter(|slide| slide.is_off())).for_each(|slide| slide.text.clear());
        let mut song_offsets = Vec::with_capacity(songs.len());
        let mut total = 0usize;
        for s in &songs {
            song_offsets.push(total);
            total += s.slides.len();
        }
        let now = Instant::now();
        let reader = (config.reader.clone()).map(|cfg| Reader::new(None, cfg, &songs));
        Self {
            songs,
            song_offsets,
            total_slides: total,
            config,
            state: MachineState::Listening,
            is_blank: true,
            state_since: now,
            current_song: None,
            current_slide_in_song: 0,
            song_started_at: None,
            buffer_words: Vec::new(),
            last_speech: None,
            marked: false,
            unsung: false,
            last_advance: None,
            unmatched_since: None,
            unmatched_again: false,
            last_scores: Vec::new(),
            tracker: Tracker::default(),
            reader,
        }
    }

    /// Most recent per-song confidences. Cheap clone — at most one entry per
    /// song in the setlist.
    pub fn last_scores(&self) -> &[SongScore] {
        &self.last_scores
    }

    /// Map song index → title for the UI's confidence display.
    pub fn song_titles(&self) -> Vec<String> {
        self.songs.iter().map(|s| s.title.clone()).collect()
    }

    pub fn state(&self) -> MachineState {
        self.state
    }
    pub fn is_blank(&self) -> bool {
        self.is_blank
    }
    pub fn total_slides(&self) -> usize {
        self.total_slides
    }
    pub fn current_index(&self) -> usize {
        match self.current_song {
            Some(s) => self.song_offsets[s] + self.current_slide_in_song,
            None => 0,
        }
    }
    /// Index of the song the conductor is currently committed to, or `None`
    /// if it hasn't detected one yet (state == Listening at startup).
    pub fn current_song(&self) -> Option<usize> {
        self.current_song
    }
    pub fn current_song_title(&self) -> Option<&str> {
        self.current_song
            .and_then(|i| self.songs.get(i).map(|s| s.title.as_str()))
    }
    /// The bound a Goto must stay under: how many slides the loaded
    /// setlist defines for its song (0 for a song outside the setlist), so
    /// `dispatch::drive` refuses any other target before a request is sent;
    /// `None` for an action with no song.
    pub fn bound(&self, action: &Action) -> Option<usize> {
        match action {
            Action::Goto { song_index: i, .. } => {
                Some(self.songs.get(*i).map_or(0, |s| s.slides.len()))
            }
            _ => None,
        }
    }

    /// Hot-swap tuning thresholds without losing position. Useful when the
    /// operator is dialing in smart-blanking mid-rehearsal.
    pub fn set_config(&mut self, cfg: SmartConfig) {
        log::info!("[CONDUCTOR] config updated");
        let running = self.reader.take();
        self.reader = (cfg.reader.clone()).map(|cfg| Reader::new(running, cfg, &self.songs));
        self.config = cfg;
    }

    /// Operator-initiated jump to a specific song. Resets to the song's
    /// first slide that is on, clears the rolling transcript buffer (so a previous
    /// song's lyrics don't pollute matching), and arms the dwell clock so
    /// the conductor won't immediately re-detect a different song.
    /// Returns the Goto action the audio loop should dispatch; `Noop`, and the
    /// place stays, for a song without a slide to go to.
    pub fn jump_to_song(&mut self, song_idx: usize, now: Instant) -> Action {
        let first = self.songs.get(song_idx).and_then(|song| song.on_from(0));
        first.map_or(Action::Noop, |slide| self.start_song(song_idx, slide, now))
    }

    /// The song and slide at a set-global index; `None` out of range.
    fn place(&self, global: usize) -> Option<(usize, usize)> {
        let song = self.song_offsets.iter().rposition(|&o| o <= global)?;
        let slide = global - self.song_offsets[song];
        (slide < self.songs[song].slides.len()).then_some((song, slide))
    }

    /// Replace one slide's text (the operator's inline edit) without moving:
    /// the current song, slide and blank state are kept. `false` when
    /// `global` is out of range.
    pub fn update_slide_text(&mut self, global: usize, text: String) -> bool {
        let Some((song, slide)) = self.place(global) else {
            return false;
        };
        let slide = &mut self.songs[song].slides[slide];
        slide.text = if slide.is_off() { "".into() } else { text };
        if let Some(reader) = &mut self.reader {
            reader.set = Set::new(&self.songs);
        }
        true
    }

    /// Apply one [`Input`] at `now`: the only way the loop and replay drive
    /// the conductor.
    pub fn apply(&mut self, input: &Input, now: Instant) -> Action {
        let Some(mut reader) = self.reader.take() else {
            return self.step(input, now);
        };
        let action = reader.apply(self, input, now);
        self.reader = Some(reader);
        action
    }

    /// Why the reader moved, when the last input made it move: a trace line's numbers.
    pub fn reader_move(&self) -> Option<Why> {
        self.reader.as_ref()?.moved
    }

    /// One input by today's rule alone.
    fn step(&mut self, input: &Input, now: Instant) -> Action {
        match input {
            Input::Tick => self.tick(now),
            Input::Speech => {
                self.on_speech(now);
                Action::Noop
            }
            Input::Window(_) | Input::Clock(_) => Action::Noop,
            Input::Heard(text) => self.on_transcript(text, now),
        }
    }

    /// Notify the machine that VAD says the user is speaking.
    ///
    /// Only records the time, and that a mark came. `voxxad` relies on this: its session log keeps
    /// the last `speech` before each tick or transcript and drops the rest.
    /// If this ever does more, log every speech input.
    pub fn on_speech(&mut self, now: Instant) {
        (self.last_speech, self.marked) = (Some(now), true);
    }

    /// Off then Songs inside a song: the silence and unmatched clocks start at `now`, so the
    /// first ticks do not blank the slide off a clock that ran while listening was off. Nor is
    /// anything due that was then, and the new stream's times are not the old one's.
    pub fn resume(&mut self, now: Instant) {
        self.hears_anew(now);
        self.unsung &= !self.in_a_song();
    }

    /// Another listener, after seconds in which nothing was heard: the clocks start anew as for
    /// `resume`, but a slide that a person put up stays until something is sung.
    pub fn hears_anew(&mut self, now: Instant) {
        (self.reader.iter_mut()).for_each(|r| (r.due, r.pace.now) = ([None; 2], None));
        if self.in_a_song() {
            self.last_speech = Some(now);
            (self.unmatched_since, self.unmatched_again) = (None, false);
        }
    }

    fn in_a_song(&self) -> bool {
        use MachineState::{InterVerseSilence, Singing};
        matches!(self.state, Singing | InterVerseSilence)
    }

    /// The start from Manual anchors on the slide the operator left in the app.
    /// Nothing is sent (the Goto is dropped), nothing has been heard since the hand-back (no
    /// silence clock until words of the song), and on a cleared output the conductor counts
    /// itself blank, so a matched line of the slide puts it back; a line of another slide shows that
    /// one.
    pub fn anchor(&mut self, song: usize, slide: usize, now: Instant, cleared: bool) {
        let _ = self.start_song(song, slide, now);
        (self.last_speech, self.is_blank, self.unsung) = (None, cleared, true);
        // On the slide it was on already, the reader sees no move: neither the words before count,
        // nor what was due by them, nor that voxxa may have emptied the screen first.
        (self.reader.iter_mut()).for_each(|r| (r.since, r.due, r.own) = (r.next, [None; 2], false));
    }

    /// Time-based transitions. Call regularly (~100 ms is fine).
    pub fn tick(&mut self, now: Instant) -> Action {
        // Nothing heard yet is not silence: no silence rule runs off a clock that
        // never started, so a slide the operator put up before any sound stays.
        let since_speech = match self.last_speech {
            Some(t) => now.saturating_duration_since(t),
            None => Duration::ZERO,
        };
        // Unmatched speech goes on after a second unmatched transcript: a
        // short prayer may give no transcript 5 s after its first one.
        let limit = Duration::from_secs_f64(self.config.unrecognized_speech_to_blank_secs);
        let unmatched = self.unmatched_since.map_or(Duration::ZERO, |t| now - t);
        if !self.is_blank
            && self.unmatched_again
            && unmatched >= limit
            && since_speech < Duration::from_secs_f64(self.config.silence_to_blank_secs)
        {
            return self.blank_hold(now);
        }

        match self.state {
            _ if self.unsung => {}
            MachineState::Singing => {
                if since_speech >= Duration::from_secs_f64(self.config.silence_to_blank_secs) {
                    self.transition(MachineState::InterVerseSilence, now);
                }
            }
            MachineState::InterVerseSilence => {
                if since_speech >= limit && !self.is_blank {
                    return self.blank_hold(now);
                }
            }
            MachineState::Listening | MachineState::BlankHold => {
                if !self.is_blank {
                    self.is_blank = true;
                    return Action::Blank;
                }
            }
        }
        Action::Noop
    }

    /// Process a fresh Whisper transcript.
    pub fn on_transcript(&mut self, text: &str, now: Instant) -> Action {
        // The recogniser listens on for 5 s after the detector's last mark, and may write anything
        // there: once there are marks, words are no voice, and the silence clock runs on from the
        // last mark. They do start it where they bring the lyrics back, and
        // for the first words since a hand-back.
        let runs = self.marked && !self.is_blank && !self.unsung;
        self.last_speech = self.last_speech.filter(|_| runs).or(Some(now));
        // Whisper turns music and applause into 1-3 words ("Amen."), and a
        // short string scores ~100 against any song.
        if text.split_whitespace().count() < 4 {
            return Action::Noop;
        }

        for w in text.split_whitespace() {
            self.buffer_words.push(w.to_lowercase());
        }
        self.tracker.hear(text);
        if self.buffer_words.len() > self.config.max_buffer_words {
            let drop = self.buffer_words.len() - self.config.max_buffer_words;
            self.buffer_words.drain(..drop);
        }
        // While nothing is shown, only the newest words may start a song: a
        // prayer before it must not dilute the buffer.
        let words = &self.buffer_words;
        let from = words.len().saturating_sub(text.split_whitespace().count());
        let buffer_text = words[if self.is_blank { from } else { 0 }..].join(" ");

        let scores = self.score_all_songs(&buffer_text);
        self.last_scores = scores.clone();
        if scores.is_empty() {
            return Action::Noop;
        }

        let top = &scores[0];
        let second_p = scores.get(1).map(|s| s.probability).unwrap_or(0.0);
        // Two-gate confidence: relative (softmax distribution) AND absolute
        // (raw partial-ratio score). The absolute gate stops a near-tie of
        // poor matches from masquerading as a confident detection.
        let confident = top.probability >= self.config.song_confidence_floor
            && second_p <= self.config.song_second_max
            && top.raw_score >= self.config.min_song_match;
        // With one song p is always 1.0: the new words must read as the song.
        let confident =
            confident && self.matches_song(top.song_index, text, self.config.min_start_match);

        log::info!(
            "[CONDUCTOR] top={} p={:.2} raw={:.1} second_p={:.2} confident={} state={:?}",
            top.song_index,
            top.probability,
            top.raw_score,
            second_p,
            confident,
            self.state
        );

        // No song committed yet — wait for high confidence before showing anything.
        let Some(current) = self.current_song else {
            if confident {
                let slide = self.best_slide(top.song_index, &buffer_text);
                return self.start_song(top.song_index, slide, now);
            }
            return Action::Noop;
        };

        // Already in a song. Check whether the service moved on to a different song
        // (top winner differs AND min dwell satisfied).
        let dwell = Duration::from_secs_f64(self.config.min_song_dwell_secs);
        let started = self.song_started_at;
        let dwelled = started.is_some_and(|t| now.saturating_duration_since(t) >= dwell);
        if confident && top.song_index != current && dwelled {
            let slide = self.best_slide(top.song_index, &buffer_text);
            return self.start_song(top.song_index, slide, now);
        }

        let showing = matches!(
            self.state,
            MachineState::Singing | MachineState::InterVerseSilence
        ) && !self.is_blank;

        // Follow the position within the current song. While the lyrics are
        // off nothing moves inside it; the re-show below picks the slide.
        if showing {
            let advance = self.follow(now);
            if !matches!(advance, Action::Noop) {
                return advance;
            }
        }

        // Keeping lyrics up needs the advance bar; re-showing them, the start
        // bar. Sung words are often misheard, so the newest words count too,
        // whatever texts they came in: more of them to re-show.
        let cfg = &self.config;
        let (text_bar, words) = if showing {
            (cfg.min_advance_match, evidence::KEEP_WORDS)
        } else {
            (cfg.min_start_match, evidence::SHOW_WORDS)
        };
        let heard = &self.buffer_words;
        let line = |s| evidence::line_match(heard, words, s) >= cfg.evidence.line_match;
        let alone = self.matches_song(current, text, text_bar);
        let fits = alone || self.songs.get(current).is_some_and(line);

        // Words that do not match the current song never re-show its lyrics.
        // A few seconds of them may be a shout-out or a misheard line; when
        // nothing has matched for `unrecognized_speech_to_blank_secs` the
        // service moved on (prayer, sermon), so blank, even though VAD keeps
        // hearing speech: here, or on a tick after a second unmatched one.
        // Time, not a count: transcripts come every 1-3 s.
        if !fits {
            self.unmatched_again = self.unmatched_since.is_some();
            let since = *self.unmatched_since.get_or_insert(now);
            let limit = Duration::from_secs_f64(self.config.unrecognized_speech_to_blank_secs);
            if showing && now.saturating_duration_since(since) >= limit {
                return self.blank_hold(now);
            }
            return Action::Noop;
        }
        (self.unmatched_since, self.unsung) = (None, false);

        // We matched the current song but didn't advance: singing again. After
        // a blank, show the slide the newest words are on, for the room may
        // have sung on: this text's when it matched alone, for the words before
        // it may be a prayer's. After inter-verse silence the slide is still
        // up, so a goto would only show it twice.
        if self.is_blank || self.state != MachineState::Singing {
            let was_blank = std::mem::replace(&mut self.is_blank, false);
            self.transition(MachineState::Singing, now);
            if !was_blank {
                return Action::Noop;
            }
            let words = match alone {
                true => text.split_whitespace().count(),
                false => evidence::WINDOW_WORDS,
            };
            let from = self.buffer_words.len().saturating_sub(words);
            let newest = self.buffer_words[from..].join(" ");
            let to = self.best_slide(current, &newest);
            self.tracker.brought_back(&self.songs[current], to);
            self.current_slide_in_song = to;
            if let Some(g) = self.goto_action_for_current() {
                return g;
            }
            return Action::Unblank;
        }

        Action::Noop
    }

    /// The transcript reads as a line of song `i` (partial_ratio >= `bar`);
    /// ordinary speech already scores 40-50 against any whole song.
    fn matches_song(&self, i: usize, text: &str, bar: f64) -> bool {
        let song = self.songs.get(i);
        song.is_some_and(|s| partial_ratio(&text.to_lowercase(), &lyrics(s)) >= bar)
    }

    /// Blank the output and hold. The rolling buffer is cleared so the words
    /// heard before the blank cannot bring the lyrics back afterwards.
    fn blank_hold(&mut self, now: Instant) -> Action {
        self.transition(MachineState::BlankHold, now);
        self.is_blank = true;
        self.buffer_words.clear();
        self.unmatched_since = None;
        Action::Blank
    }

    fn score_all_songs(&self, buffer_text: &str) -> Vec<SongScore> {
        let mut raw: Vec<(usize, f64)> = self
            .songs
            .iter()
            .enumerate()
            .map(|(i, s)| (i, partial_ratio(buffer_text, &lyrics(s))))
            .collect();
        raw.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let t = self.config.softmax_temperature.max(0.001);
        let max = raw.first().map(|x| x.1).unwrap_or(0.0);
        let exps: Vec<f64> = raw.iter().map(|x| ((x.1 - max) / t).exp()).collect();
        let sum: f64 = exps.iter().sum();
        let sum = if sum > 0.0 { sum } else { 1.0 };

        raw.into_iter()
            .zip(exps)
            .map(|((i, s), e)| SongScore {
                song_index: i,
                raw_score: s,
                probability: e / sum,
            })
            .collect()
    }

    /// Ask the tracker where in the song the newest words are;
    /// a move is a goto, at most one per `evidence.min_dwell_ms`.
    fn follow(&mut self, now: Instant) -> Action {
        let Some(song) = self.current_song else {
            return Action::Noop;
        };
        let (cfg, from) = (&self.config.evidence, self.current_slide_in_song);
        let dwell = Duration::from_millis(cfg.min_dwell_ms);
        let dwelled = (self.last_advance).is_none_or(|t| now.saturating_duration_since(t) >= dwell);
        match (self.tracker).decide(song, &self.songs[song], from, cfg, dwelled) {
            Some(to) => self.show(to, now),
            None => Action::Noop,
        }
    }

    /// Move to slide `to` of the current song, by its words.
    fn show(&mut self, to: usize, now: Instant) -> Action {
        self.current_slide_in_song = to;
        self.buffer_words.clear();
        (self.unmatched_since, self.unsung) = (None, false);
        self.last_advance = Some(now);
        self.is_blank = false;
        self.transition(MachineState::Singing, now);
        self.goto_action_for_current().unwrap_or(Action::Noop)
    }

    /// The slide of `song_idx` that best matches the recent words, so a song
    /// detected mid-way (after a restart or a dropout) starts where the room
    /// is. Empty slides are never chosen; ties go to the earlier slide, in the
    /// current song to the current slide, then the next one after it.
    fn best_slide(&self, song_idx: usize, buffer_text: &str) -> usize {
        let here = self.current_song == Some(song_idx);
        let from = usize::from(here) * self.current_slide_in_song;
        let slides = &self.songs[song_idx].slides;
        let mut best = (from, f64::MIN);
        for i in (from..slides.len()).chain(0..from) {
            if slides[i].text.trim().is_empty() {
                continue;
            }
            let score = partial_ratio(buffer_text, &slides[i].text.to_lowercase());
            if score > best.1 {
                best = (i, score);
            }
        }
        best.0
    }

    fn start_song(&mut self, song_idx: usize, slide: usize, now: Instant) -> Action {
        log::info!(
            "[CONDUCTOR] start song {} ({}) at slide {slide}",
            song_idx,
            self.songs[song_idx].title
        );
        self.current_song = Some(song_idx);
        self.current_slide_in_song = slide;
        self.song_started_at = Some(now);
        self.buffer_words.clear();
        (self.unmatched_since, self.unsung) = (None, false);
        (self.last_advance, self.is_blank) = (Some(now), false);
        self.transition(MachineState::Singing, now);
        self.goto_action_for_current().unwrap_or(Action::Noop)
    }

    fn goto_action_for_current(&self) -> Option<Action> {
        let song_index = self.current_song?;
        let song = self.songs.get(song_index)?;
        let slide = song.slides.get(self.current_slide_in_song)?;
        let global = self.song_offsets[song_index] + self.current_slide_in_song;
        let next = song.on_from(self.current_slide_in_song + 1);
        let next_slide_text = next.map(|i| song.slides[i].text.clone());
        Some(Action::Goto {
            song_index,
            slide_in_song: self.current_slide_in_song,
            global_index: global,
            slide_text: slide.text.clone(),
            next_slide_text,
            song_title: song.title.clone(),
        })
    }

    /// Notify the conductor that audience output was blanked outside its
    /// control (operator hit the tray Blank, the manual Blank button, or the
    /// HTTP API /blank route). Without this the conductor's `is_blank` stays
    /// false, the on_transcript "currently blanked → unblank" branch never
    /// fires, and the audience output stays blank through the next verse
    /// until something else triggers a Goto. The words heard before it must not
    /// bring the lyrics back, as in `blank_hold`. The reader sees no change when
    /// voxxa had emptied the screen already, so it is told.
    pub fn notify_external_blank(&mut self) {
        self.is_blank = true;
        self.buffer_words.clear();
        (self.reader.iter_mut()).for_each(|r| (r.fresh, r.own) = (r.next, false));
    }

    /// The opposite of [`Conductor::notify_external_blank`]: the
    /// Blank this conductor emitted was refused because the app could not be read, so nothing
    /// was cleared. It counts no blank, and waits in `InterVerseSilence` with the silence clock
    /// restarted at `now`: the blank comes again only by its own rules, never on the next tick.
    /// The buffer and `unmatched_since` stay cleared, as `blank_hold` left them.
    pub fn blank_refused(&mut self, now: Instant) {
        (self.is_blank, self.last_speech) = (false, Some(now));
        self.transition(MachineState::InterVerseSilence, now);
    }

    /// With the reader on, a Goto or Unblank that was refused never went: back
    /// to what is up, `global` in the set and `blank` over it. The words that asked for it still
    /// count, and the dwell it started does not, so the next window that can sends it again. A screen
    /// that stayed dark has been dark since it went dark.
    pub fn goto_refused(&mut self, global: Option<usize>, blank: bool) {
        let at = global.and_then(|global| self.place(global));
        let Some(r) = &mut self.reader else { return };
        self.is_blank = blank || at.is_none();
        (r.seen, (self.last_advance, r.dark_since)) = ((at, self.is_blank), r.before);
        self.current_song = at.map(|(song, _)| song);
        self.current_slide_in_song = at.map_or(0, |(_, slide)| slide);
        self.tracker.at = None;
    }

    /// Operator-initiated manual step within the current song, over slides that
    /// are switched off. Bounded by the song's slides. Returns the Goto action
    /// for the new position, or `Noop` if we're not in a song (so the caller can
    /// fall back to a raw presenter keystroke) or if no slide that is on is left
    /// that way.
    pub fn manual_step(&mut self, delta: i32, now: Instant) -> Action {
        let Some(song) = self.current_song.and_then(|i| self.songs.get(i)) else {
            return Action::Noop;
        };
        let here = self.current_slide_in_song;
        let way: Vec<usize> = match delta > 0 {
            true => (here + 1..song.slides.len()).collect(),
            false => (0..here).rev().collect(),
        };
        let on = way.into_iter().filter(|&i| !song.slides[i].is_off());
        let Some(to) = on.take(delta.unsigned_abs() as usize).last() else {
            return Action::Noop;
        };
        self.current_slide_in_song = to;
        self.last_advance = Some(now);
        self.unmatched_since = None;
        self.is_blank = false;
        self.transition(MachineState::Singing, now);
        // Operator overrode the conductor — drop the rolling buffer so a
        // stale half-verse doesn't trigger a competing auto-advance.
        self.buffer_words.clear();
        self.goto_action_for_current().unwrap_or(Action::Noop)
    }

    fn transition(&mut self, to: MachineState, now: Instant) {
        if to != self.state {
            log::info!("[CONDUCTOR] {:?} → {:?}", self.state, to);
            self.state = to;
            self.state_since = now;
        }
    }
}

/// The whole song as one lower-case text.
fn lyrics(song: &Song) -> String {
    let slides: Vec<&str> = song.slides.iter().map(|s| s.text.as_str()).collect();
    slides.join(" ").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    // The songs are the sample songs, whose words are drawn by a rule (scripts/fixtures/made_up_songs.py).
    // The talk is made up too, and has the songs' small words in it, as talk in a service does.

    fn mk_setlist() -> Vec<Song> {
        vec![
            Song {
                title: "Song A".into(),
                slides: vec![
                    Slide::new(
                        0,
                        "Iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe".into(),
                    ),
                    Slide::new(
                        1,
                        "Akoyi belileno ketez uza bidir ugayavise ove jave mavivez ziz jax ove duzisulan uza tigaf odapobub".into(),
                    ),
                    Slide::new(
                        2,
                        "Ixe sekiyorok iqa umekelape iji odapobub uqij iduketul atipereg fupinaba odapobub vejujaz gusef balayelel epufe ziz"
                            .into(),
                    ),
                ],
                sections: Vec::new(),
            },
            Song {
                title: "Song D".into(),
                slides: vec![
                    Slide::new(3, "Opolov jivu ojo ufefop labef ilimabi".into()),
                    Slide::new(4, "Uxoj ajiq yofuya turijizuk mobip esomav ixe xuj vosekulo ukozezeti".into()),
                ],
                sections: Vec::new(),
            },
            Song {
                title: "Song E".into(),
                slides: vec![
                    Slide::new(
                        5,
                        "Pofeye iji uqu siboy jax evu vobemo iji odapobub uqij likomo dubunole esomav".into(),
                    ),
                    Slide::new(
                        6,
                        "Ufefop zixi rimivuve utumul betura ixe siguv xuj ufefop dideyib ronogira".into(),
                    ),
                ],
                sections: Vec::new(),
            },
        ]
    }

    fn cfg_with_dwell(min_dwell_secs: f64) -> SmartConfig {
        SmartConfig {
            min_song_dwell_secs: min_dwell_secs,
            ..Default::default()
        }
    }

    #[test]
    fn starts_in_listening_and_blank() {
        let c = Conductor::new(mk_setlist(), SmartConfig::default());
        assert_eq!(c.state(), MachineState::Listening);
        assert!(c.is_blank());
        assert_eq!(c.current_index(), 0);
        assert!(c.current_song_title().is_none());
    }

    #[test]
    fn confident_match_commits_to_song() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let now = Instant::now();
        // A long lyric line from song 0 should be a clear winner.
        let action = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            now,
        );
        match action {
            Action::Goto {
                song_index,
                slide_in_song,
                ..
            } => {
                assert_eq!(song_index, 0);
                assert_eq!(slide_in_song, 0);
            }
            other => panic!("expected Goto, got {other:?}"),
        }
        assert_eq!(c.state(), MachineState::Singing);
        assert!(!c.is_blank());
        assert_eq!(c.current_song_title(), Some("Song A"));
    }

    #[test]
    fn unmatched_speech_stays_listening() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        // Words that don't appear in any setlist song. The absolute-min
        // partial_ratio gate (min_song_match) must reject this even if the
        // softmax favours one candidate.
        let action = c.on_transcript(
            "kufoga tezumi uza lodebaf rimoga uza vopiku depogal",
            Instant::now(),
        );
        assert!(matches!(action, Action::Noop));
        assert_eq!(c.state(), MachineState::Listening);
        assert!(c.is_blank());
    }

    #[test]
    fn silence_to_blank_then_to_blank_hold() {
        let mut c = Conductor::new(mk_setlist(), cfg_with_dwell(8.0));
        let t0 = Instant::now();
        // Get into SINGING.
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            t0,
        );
        assert_eq!(c.state(), MachineState::Singing);
        // 4 s later, no speech → InterVerseSilence (slide held, not yet blanked).
        let action = c.tick(t0 + Duration::from_secs(4));
        assert!(matches!(action, Action::Noop));
        assert_eq!(c.state(), MachineState::InterVerseSilence);
        assert!(!c.is_blank());
        // Another tick past unrecognized_speech_to_blank → BlankHold + Blank action.
        let action = c.tick(t0 + Duration::from_secs(10));
        assert!(matches!(action, Action::Blank));
        assert_eq!(c.state(), MachineState::BlankHold);
        assert!(c.is_blank());
    }

    #[test]
    fn dwell_blocks_immediate_resong_switch() {
        // Tight dwell test: enter song 0, then *immediately* fire a song-1
        // matching transcript; the conductor must NOT switch yet because
        // min_song_dwell hasn't elapsed.
        let mut c = Conductor::new(mk_setlist(), cfg_with_dwell(8.0));
        let t0 = Instant::now();
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            t0,
        );
        assert_eq!(c.current_song_title(), Some("Song A"));
        // Right after, sing a line of song 1.
        let _ = c.on_transcript(
            "uxoj ajiq yofuya turijizuk mobip esomav ixe xuj vosekulo ukozezeti",
            t0 + Duration::from_millis(500),
        );
        assert_eq!(
            c.current_song_title(),
            Some("Song A"),
            "dwell window should hold us in the original song"
        );
    }

    #[test]
    fn dwell_satisfied_allows_song_switch() {
        let mut c = Conductor::new(mk_setlist(), cfg_with_dwell(2.0));
        let t0 = Instant::now();
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            t0,
        );
        // After dwell expires, a song-1 match SHOULD switch.
        let _ = c.on_transcript(
            "uxoj ajiq yofuya turijizuk mobip esomav ixe xuj vosekulo ukozezeti",
            t0 + Duration::from_secs(5),
        );
        assert_eq!(c.current_song_title(), Some("Song D"));
    }

    #[test]
    fn jump_to_song_overrides_state() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        // Establish that we're nowhere.
        assert!(c.current_song_title().is_none());
        let action = c.jump_to_song(2, t0);
        match action {
            Action::Goto {
                song_index,
                slide_in_song,
                ..
            } => {
                assert_eq!(song_index, 2);
                assert_eq!(slide_in_song, 0);
            }
            other => panic!("expected Goto from jump_to_song, got {other:?}"),
        }
        assert_eq!(c.current_song_title(), Some("Song E"));
        assert_eq!(c.state(), MachineState::Singing);
        assert!(!c.is_blank());
    }

    #[test]
    fn jump_out_of_range_is_noop() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let action = c.jump_to_song(99, Instant::now());
        assert!(matches!(action, Action::Noop));
        assert!(c.current_song_title().is_none());
    }

    #[test]
    fn config_hot_swap_keeps_position() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            Instant::now(),
        );
        let before_song = c.current_song_title().map(String::from);
        let before_index = c.current_index();
        c.set_config(SmartConfig {
            silence_to_blank_secs: 10.0,
            ..Default::default()
        });
        assert_eq!(c.current_song_title().map(String::from), before_song);
        assert_eq!(c.current_index(), before_index);
    }

    #[test]
    fn manual_step_within_song_advances() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        // Get into song 0, slide 0.
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            t0,
        );
        assert_eq!(c.current_index(), 0);
        let action = c.manual_step(1, t0 + Duration::from_millis(100));
        match action {
            Action::Goto {
                song_index,
                slide_in_song,
                global_index,
                ..
            } => {
                assert_eq!(song_index, 0);
                assert_eq!(slide_in_song, 1);
                assert_eq!(global_index, 1);
            }
            other => panic!("expected Goto, got {other:?}"),
        }
        assert_eq!(c.current_index(), 1);
    }

    #[test]
    fn manual_step_clamped_at_song_end() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            t0,
        );
        // Song 0 has 3 slides; step forward 5 times — last 3 must be clamped.
        for _ in 0..5 {
            c.manual_step(1, t0);
        }
        assert_eq!(c.current_index(), 2, "clamped to last slide of song");
    }

    #[test]
    fn manual_step_outside_song_is_noop() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let action = c.manual_step(1, Instant::now());
        assert!(matches!(action, Action::Noop));
    }

    #[test]
    fn goto_action_carries_next_slide_text() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        // Land on song 0 slide 0 — next slide is song 0 slide 1.
        let action = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            Instant::now(),
        );
        match action {
            Action::Goto {
                next_slide_text, ..
            } => {
                let next = next_slide_text.expect("song 0 slide 1 exists");
                assert!(next.contains("Akoyi belileno ketez uza"));
            }
            other => panic!("expected Goto, got {other:?}"),
        }
    }

    #[test]
    fn goto_action_next_text_none_at_song_end() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            t0,
        );
        // Step to the last slide (index 2 of 3).
        c.manual_step(1, t0);
        let action = c.manual_step(1, t0);
        match action {
            Action::Goto {
                next_slide_text, ..
            } => {
                assert!(next_slide_text.is_none(), "no next slide at song end");
            }
            other => panic!("expected Goto, got {other:?}"),
        }
    }

    #[test]
    fn external_blank_recovers_on_next_match() {
        // Operator (or tray, or HTTP API) blanks externally mid-song. The
        // conductor's next on_transcript with a matching lyric must emit an
        // unblank — otherwise the audience stays blank through the rest of
        // the verse.
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            t0,
        );
        assert!(!c.is_blank());
        // Simulate the operator hitting Blank externally.
        c.notify_external_blank();
        assert!(c.is_blank());
        // Now feed another transcript that still matches the same song. The
        // conductor must respond with either a Goto (to re-show the slide)
        // or Unblank. Either way, output should be visible after.
        let action = c.on_transcript(
            "Akoyi belileno ketez uza bidir ugayavise ove jave mavivez ziz jax ove duzisulan uza tigaf odapobub",
            t0 + Duration::from_secs(2),
        );
        assert!(
            matches!(action, Action::Goto { .. } | Action::Unblank),
            "expected Goto or Unblank, got {action:?}"
        );
        assert!(
            !c.is_blank(),
            "conductor should have cleared its blank flag"
        );
    }

    fn example_setlist() -> Vec<Song> {
        let json = include_str!("../../../setlist.example.json");
        serde_json::from_str::<Setlist>(json).unwrap().setlist
    }

    const VERSE_1: &str = "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe";

    #[test]
    fn prayer_after_blank_keeps_the_lyrics_off() {
        // Song, 10 s of silence (blank), then a prayer.
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        assert!(matches!(c.on_transcript(VERSE_1, t0), Action::Goto { .. }));
        let blanks = (1..=50)
            .map(|i| c.tick(t0 + Duration::from_millis(200 * i)))
            .filter(|a| matches!(a, Action::Blank))
            .count();
        assert_eq!(blanks, 1);
        assert!(c.is_blank());
        let action = c.on_transcript(
            "peguda ixe sotamir lufeko ove jadimub iji rekopag uza mofidel ziz kutabom daroliv pesugam",
            t0 + Duration::from_secs(11),
        );
        assert!(matches!(action, Action::Noop), "got {action:?}");
        assert!(c.is_blank(), "a prayer must not re-show the lyrics");
    }

    #[test]
    fn words_heard_before_a_blank_cannot_bring_the_lyrics_back() {
        // Two lines on slide 1 leave lyric words in the
        // rolling buffer; after the silence blank, a prayer must not re-show
        // the song on the strength of those old words.
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        assert!(matches!(c.on_transcript(VERSE_1, t0), Action::Goto { .. }));
        let line2 = "akoyi belileno ketez uza bidir ugayavise ove jave mavivez ziz jax ove duzisulan uza tigaf odapobub";
        let _ = c.on_transcript(line2, t0 + Duration::from_secs(5));
        let t1 = t0 + Duration::from_secs(5);
        let blanked = (1..=60)
            .map(|i| c.tick(t1 + Duration::from_millis(200 * i)))
            .any(|a| matches!(a, Action::Blank));
        assert!(blanked && c.is_blank());
        let prayer = "peguda ixe sotamir lufeko ove jadimub iji rekopag uza mofidel ziz kutabom daroliv pesugam";
        let action = c.on_transcript(prayer, t1 + Duration::from_secs(13));
        assert!(matches!(action, Action::Noop), "got {action:?}");
        assert!(c.is_blank());
    }

    #[test]
    fn continuous_unmatched_speech_blanks() {
        // The pastor talks straight after the last song. VAD
        // hears speech all the time, so the silence timer never fires.
        let cfg = SmartConfig::default();
        let limit = Duration::from_secs_f64(cfg.unrecognized_speech_to_blank_secs);
        let mut c = Conductor::new(example_setlist(), cfg);
        let t0 = Instant::now();
        let _ = c.on_transcript(VERSE_1, t0);
        let sermon = [
            "hufadi tolem jax gurobik sedo uza pokil nusab ove lomidag fesuk dobu",
            "ixe tulem gasobi rumaf dogit uqu besalon kufo rim evu gudap iji lofet sakub",
            "tepid ove nalogu bisek uza rofim jax dulapes ojo mukit gofa ziz sebolan",
        ];
        let tick = Duration::from_millis(200);
        let mut first_unmatched = None;
        let mut blanked_at = None;
        for step in 1..=600u32 {
            let now = t0 + tick * step;
            c.on_speech(now);
            let mut action = Action::Noop;
            if step % 25 == 0 {
                first_unmatched.get_or_insert(now);
                action = c.on_transcript(sermon[(step / 25) as usize % 3], now);
            }
            if matches!(action, Action::Blank) || matches!(c.tick(now), Action::Blank) {
                blanked_at = Some(now);
                break;
            }
        }
        let start = first_unmatched.unwrap();
        let blanked = blanked_at.expect("never blanked");
        assert!(
            blanked - start <= limit + tick,
            "after {:?}",
            blanked - start
        );
        assert!(c.is_blank());
    }

    #[test]
    fn one_interjection_mid_song_does_not_blank() {
        // The leader shouts between lines while the room keeps singing; the
        // next transcript is at least 5 s away, so one stray line must not
        // blank the lyrics in the meantime.
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        assert!(matches!(c.on_transcript(VERSE_1, t0), Action::Goto { .. }));
        let shout = c.on_transcript(
            "rofim ziz golut xuj pemak dobu lumotagav",
            t0 + Duration::from_secs(5),
        );
        assert!(matches!(shout, Action::Noop), "got {shout:?}");
        for i in 26..=50u32 {
            let now = t0 + Duration::from_millis(200 * u64::from(i));
            c.on_speech(now);
            let action = c.tick(now);
            assert!(!matches!(action, Action::Blank), "blanked at {i}");
        }
        assert!(!c.is_blank());
    }

    #[test]
    fn a_shout_out_shorter_than_the_blank_limit_does_not_blank() {
        // Transcripts now come every 1-2 s: a 4.8 s shout-out mid
        // song is several unmatched transcripts in a row, still no blank.
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        assert!(matches!(c.on_transcript(VERSE_1, t0), Action::Goto { .. }));
        let shout = [
            "rofim ziz golut",
            "xuj pemak dobu",
            "lumotagav sel",
            "kub ete lom",
        ];
        let shout = shout.map(|s| format!("{s} {s}"));
        for ms in [2000, 3600, 5200, 6800] {
            let now = t0 + Duration::from_millis(ms);
            let line = &shout[(ms as usize - 2000) / 1600];
            let action = c.on_transcript(line, now);
            assert!(matches!(action, Action::Noop), "{line}: {action:?}");
        }
        assert!(!c.is_blank());
        // 5 s of them blank.
        let action = c.on_transcript(&shout[0], t0 + Duration::from_millis(7000));
        assert!(matches!(action, Action::Blank), "{action:?}");
    }

    fn slide_of(action: &Action) -> Option<(usize, usize)> {
        match action {
            Action::Goto {
                song_index,
                slide_in_song,
                ..
            } => Some((*song_index, *slide_in_song)),
            _ => None,
        }
    }

    #[test]
    fn song_detected_mid_way_starts_at_the_matching_slide() {
        // Listening (re)starts during verse 3.
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let verse_3 = "zamibiyo umuliru uliga opamasud voqa nikeyena varepuro obalu jax uqu yiyegut iqa iji \
                       iji jegis ozekayo ayiyuka odapobub osivemali iqa afukay evu odapobub lebane jax velolo ikupafovo ejifoz";
        let action = c.on_transcript(verse_3, Instant::now());
        assert_eq!(slide_of(&action), Some((0, 2)));
    }

    #[test]
    fn inline_edit_keeps_position_and_advances_by_one() {
        // Editing the current slide used to reload the setlist.
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        let _ = c.on_transcript(VERSE_1, t0);
        let _ = c.manual_step(1, t0);
        assert!(c.update_slide_text(1, "Ixe sekiyorok iqa umekelape iji".into()));
        assert_eq!((c.current_song(), c.current_index()), (Some(0), 1));
        assert!(!c.is_blank());
        let action = c.on_transcript(
            "zamibiyo umuliru uliga opamasud voqa nikeyena varepuro obalu jax uqu yiyegut iqa iji",
            t0 + Duration::from_secs(3),
        );
        assert_eq!(slide_of(&action), Some((0, 2)));
        assert!(!c.update_slide_text(99, String::new()));
    }

    #[test]
    fn empty_slides_are_never_matched() {
        // Importers keep empty slides as placeholders.
        let mut songs = example_setlist();
        songs[0].slides.insert(1, Slide::new(99, String::new()));
        let mut c = Conductor::new(songs, SmartConfig::default());
        let t0 = Instant::now();
        assert_eq!(slide_of(&c.on_transcript(VERSE_1, t0)), Some((0, 0)));
        // The next lyric skips the placeholder (slide 1) and lands on slide 2.
        let action = c.on_transcript(
            "ixe sekiyorok iqa umekelape iji odapobub uqij iduketul atipereg fupinaba odapobub vejujaz gusef balayelel epufe ziz",
            t0 + Duration::from_secs(3),
        );
        assert_eq!(slide_of(&action), Some((0, 2)));
        // No words: every slide ties, and a tie stays on the current one.
        assert_eq!(c.best_slide(0, ""), 2);
    }

    #[test]
    fn whole_libraries_are_refused_as_a_setlist() {
        // An EasyWorship import used to load every song.
        let song = example_setlist().remove(0);
        let at_most = vec![song.clone(); MAX_SETLIST_SONGS];
        assert_eq!(check_setlist(&at_most), Ok(()));
        let err = check_setlist(&vec![song; MAX_SETLIST_SONGS + 1]).unwrap_err();
        assert!(err.contains("pick today's songs"), "{err}");
        assert!(check_setlist(&[]).is_err());
    }

    #[test]
    fn short_transcripts_never_start_a_song() {
        // partial_ratio of a 1-3 word transcript is ~100 against any song.
        for text in ["Uza", "kevamak", "Rofim.", "Nudodo ziz.", "Iji ove jax."] {
            let mut c = Conductor::new(example_setlist(), SmartConfig::default());
            let action = c.on_transcript(text, Instant::now());
            assert!(matches!(action, Action::Noop), "{text}: {action:?}");
        }
    }

    #[test]
    fn short_transcripts_after_a_blank_keep_the_lyrics_off() {
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let t0 = Instant::now();
        assert!(matches!(c.on_transcript(VERSE_1, t0), Action::Goto { .. }));
        let _ = c.tick(t0 + Duration::from_secs(4));
        assert!(matches!(
            c.tick(t0 + Duration::from_secs(11)),
            Action::Blank
        ));
        for text in ["uza", "ixe", "Jax"] {
            let action = c.on_transcript(text, t0 + Duration::from_secs(12));
            assert!(matches!(action, Action::Noop), "{text}: {action:?}");
            assert!(c.is_blank(), "{text}");
        }
    }

    #[test]
    fn an_announcement_never_starts_the_only_song() {
        // One song makes softmax p = 1.0, so only the absolute gates can refuse.
        for song in example_setlist() {
            let mut c = Conductor::new(vec![song], SmartConfig::default());
            let text = "Tulem sobika rumafel, dogit nusab uza pokil.";
            let action = c.on_transcript(text, Instant::now());
            assert!(matches!(action, Action::Noop), "{action:?}");
        }
    }

    #[test]
    fn a_misheard_lyric_line_still_starts_the_right_slide() {
        let t0 = Instant::now();
        let mut c = Conductor::new(vec![example_setlist().remove(1)], SmartConfig::default());
        let action = c.on_transcript("Ixe ajasa ove, hobezi alobe ideday agodej ziz.", t0);
        assert_eq!(slide_of(&action), Some((0, 0)));
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let action = c.on_transcript("Ivadogob ekagaputi urunad fulamu azomubodu ijej igade", t0);
        assert_eq!(slide_of(&action), Some((2, 2)));
    }

    #[test]
    fn worship_phrases_never_start_a_song_or_re_show_lyrics() {
        // Noise like this scores 71-73 against Song C, a line of it that was misheard 96.
        let phrase = "Rofim ziz, nipip opozuju iji!";
        let t0 = Instant::now();
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let action = c.on_transcript(phrase, t0);
        assert!(matches!(action, Action::Noop), "{action:?}");
        assert!(matches!(c.on_transcript(VERSE_1, t0), Action::Goto { .. }));
        let _ = c.tick(t0 + Duration::from_secs(4));
        assert!(matches!(
            c.tick(t0 + Duration::from_secs(11)),
            Action::Blank
        ));
        let action = c.on_transcript(phrase, t0 + Duration::from_secs(12));
        assert!(matches!(action, Action::Noop), "{action:?}");
        assert!(c.is_blank());
        let mut c = Conductor::new(vec![example_setlist().remove(2)], SmartConfig::default());
        let action = c.on_transcript("Golut pemak nipip opozuju iji.", t0);
        assert!(matches!(action, Action::Noop), "{action:?}");
    }

    #[test]
    fn worship_phrases_during_a_blank_never_advance_to_the_next_slide() {
        // The in-song advance needs the start bar too.
        let t0 = Instant::now();
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let line = "Ivadogob ekagaputi urunad fulamu azomubodu ijej igade mebum eginu";
        assert_eq!(slide_of(&c.on_transcript(line, t0)), Some((2, 2)));
        let blanks = (1..=80)
            .map(|i| c.tick(t0 + Duration::from_millis(200 * i)))
            .filter(|a| matches!(a, Action::Blank))
            .count();
        assert_eq!(blanks, 1);
        let phrases = [
            "Rofim ziz, nipip opozuju iji!",
            "Golut pemak nipip opozuju iji.",
            "Nipip opozuju iji, lumotagav",
            "Golut nipip opozuju iji, nipip opozuju iji sobatel rukim",
        ];
        for (s, phrase) in (17..).zip(phrases) {
            let action = c.on_transcript(phrase, t0 + Duration::from_secs(s));
            assert!(matches!(action, Action::Noop), "{phrase}: {action:?}");
            assert!(c.is_blank(), "{phrase}");
        }
        let line = "Odonerovi buteb bonil ovov tapovepuv jixo iqa yanek";
        let action = c.on_transcript(line, t0 + Duration::from_secs(22));
        assert_eq!(slide_of(&action), Some((2, 3)));
        assert!(!c.is_blank());
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let line = "Zamibiyo umuliru, uliga opamasud voqa nikeyena varepuro Obalu jax uqu yiyegut";
        assert_eq!(slide_of(&c.on_transcript(line, t0)), Some((0, 2)));
        assert!(
            (1..=80).any(|i| matches!(c.tick(t0 + Duration::from_millis(200 * i)), Action::Blank))
        );
        let action = c.on_transcript(
            "Aqi iji iqa uyasij golut depam uza rof",
            t0 + Duration::from_secs(17),
        );
        assert!(matches!(action, Action::Noop) && c.is_blank(), "{action:?}");
    }

    #[test]
    fn a_loose_line_mid_song_keeps_the_lyrics_up() {
        // Keeping lyrics up uses the advance bar (70), not the start bar (85).
        let t0 = Instant::now();
        let mut c = Conductor::new(example_setlist(), SmartConfig::default());
        let line = "Abisa ukudo omiyo ove ronabubo azeq, ipuna zesag buteb bafevarar";
        assert_eq!(slide_of(&c.on_transcript(line, t0)), Some((2, 0)));
        for s in [1, 2] {
            let _ = c.on_transcript("Rofim ziz, nipip opozuju iji!", t0 + Duration::from_secs(s));
        }
        assert!(!c.is_blank());
    }

    #[test]
    fn last_scores_populated_after_transcript() {
        let mut c = Conductor::new(mk_setlist(), SmartConfig::default());
        assert!(c.last_scores().is_empty());
        let _ = c.on_transcript(
            "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
            Instant::now(),
        );
        let scores = c.last_scores();
        assert_eq!(scores.len(), 3, "one entry per song in the setlist");
        // The top entry must be song 0 (Song A).
        assert_eq!(scores[0].song_index, 0);
        // Probabilities sum to ~1 (softmax).
        let total: f64 = scores.iter().map(|s| s.probability).sum();
        assert!((total - 1.0).abs() < 1e-6);
    }
}
