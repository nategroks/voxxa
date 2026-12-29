//! The conductor's use of the reader: the waits, the words heard since the screen
//! last changed without words, the slide a move at its end just left, and today's rule beside it.
//! What no move may pass (STOP, HOLD, Manual, an uncertain position, the set's bounds) stays where it
//! is for every move: `dispatch::drive` and `position::anchor::send_on`.

use super::{pace::Pace, read, Decision, Move, Order, ReaderConfig, Scene, Set, Why, BEGIN};
use crate::aligner::evidence::{sections::same_section, tokens};
use crate::aligner::{Action, Conductor, Heard, Input, MachineState, Slide, Song};
use std::time::{Duration, Instant};

/// A new word starts at least this long, in ms, after the ones before it. No two passes place a word at
/// quite the same time.
pub const APART: u64 = 200;
/// How far back a window reaches, in ms.
const WINDOW: u64 = 5000;

type Place = Option<(usize, usize)>;

/// The reader and what it remembers from one input to the next.
#[derive(Default)]
pub struct Reader {
    pub cfg: ReaderConfig,
    pub set: Set,
    /// The order each song was sung in on earlier days; none before `remember`.
    pub memory: Vec<Order>,
    pub pace: Pace,
    /// A word that starts from here on, in ms of the audio stream, has not been heard yet. Old and new
    /// are told by time: the next pass may hear an old word another way.
    pub next: u64,
    /// `next` when the screen last changed without words: a blank, or a move at the end of a slide.
    pub fresh: u64,
    /// `next` when someone else last moved the slide: the words before were sung to the slide they
    /// left, and say nothing about theirs.
    pub since: u64,
    /// The place, and whether the screen was dark, when it last looked.
    pub seen: (Place, bool),
    /// When the slide had last moved, and since when the screen was dark, before the newest input.
    pub before: (Option<Instant>, Option<Instant>),
    pub dark_since: Option<Instant>,
    /// It was voxxa that emptied the screen, and no person has cleared it since.
    pub own: bool,
    /// The slide a move at its end just left.
    left: Place,
    /// That slide once it is back: it is not left at its end again before another move.
    barred: Place,
    /// The moves at the end of a slide, and when each is due: after its last word, and by its pace.
    pub due: [Option<(Instant, Move)>; 2],
    /// Today's rule does not get this hop's text.
    deaf: bool,
    /// The move the last input made.
    pub moved: Option<Why>,
}

impl Reader {
    /// One that runs already gets the settings and keeps what it remembers, but for a move that waits
    /// at a slide's end: `ahead` may be off now.
    pub fn new(running: Option<Reader>, cfg: ReaderConfig, songs: &[Song]) -> Reader {
        let first = || Reader {
            set: Set::new(songs),
            seen: (None, true),
            ..Reader::default()
        };
        let mut reader = running.unwrap_or_else(first);
        (reader.cfg, reader.due) = (cfg, [None; 2]);
        reader
    }

    /// One input, with today's rule beside the reader.
    pub fn apply(&mut self, c: &mut Conductor, input: &Input, now: Instant) -> Action {
        (self.moved, self.before) = (None, (c.last_advance, self.dark_since));
        // Nothing may move on a sound: the loop throws its answer away, and the log keeps only the
        // last of many. What is due then comes with the next input, at most a tick later.
        self.hears(input, now);
        if matches!(input, Input::Speech | Input::Clock(_)) {
            return c.step(input, now);
        }
        // Someone moved it. Today's rule hears of it at once and not with its next text, so that
        // both know the slide the operator left.
        if let Some((song, slide)) = c.here().filter(|_| c.here() != self.seen.0) {
            // Of several such moves in a row, that is the one the room sang, not one passed through.
            let here = c.tracker.at.is_some_and(|(s, _)| s == song);
            let sung = c.tracker.left.filter(|&left| here && left != slide);
            c.tracker.at = self.seen.0;
            c.tracker.moved_by_other(song, &c.songs[song], slide);
            c.tracker.left = sung.or(c.tracker.left);
            self.since = self.next;
        }
        self.look(c, now, false);
        // A window has its say on the pace first: on a slow PC it is late, and may say that the slide
        // is still sung. What is due then comes with the next input.
        let ways = 2 - usize::from(matches!(input, Input::Window(_)));
        let due = (self.due.into_iter().take(ways).flatten()).filter(|(at, _)| now >= *at);
        let left = (due.min_by_key(|x| x.0)).map(|(_, to)| self.leave(c, to, now));
        let action = match input {
            Input::Window(words) => self.window(c, words, now),
            // One input gives one action: today's tick waits for the next one.
            _ if left.is_some() => Action::Noop,
            Input::Heard(_) if self.deaf => Action::Noop,
            _ => c.step(input, now),
        };
        self.look(c, now, true);
        (left.filter(|_| matches!(action, Action::Noop))).unwrap_or(action)
    }

    /// Before an input, what someone else changed since the last one; after it, what it changed.
    fn look(&mut self, c: &Conductor, now: Instant, own: bool) {
        if c.here() != self.seen.0 {
            self.arrived(c);
        }
        let dark = c.is_blank || c.current_song.is_none();
        if dark && !self.seen.1 {
            (self.fresh, self.left, self.due) = (self.next, None, [None; 2]);
            self.own = own;
        }
        self.seen.1 = dark;
        self.dark_since = dark.then(|| self.dark_since.unwrap_or(now));
    }

    /// The conductor moved, whoever moved it.
    fn arrived(&mut self, c: &Conductor) {
        (self.seen.0, self.due) = (c.here(), [None; 2]);
        self.barred = self.left.take().filter(|left| Some(*left) == self.seen.0);
    }

    fn window(&mut self, c: &mut Conductor, window: &[Heard], now: Instant) -> Action {
        for word in window {
            // Earlier than any window reaches: a new session, whose stream counts from 0 again.
            if word.at + WINDOW + APART < self.next {
                (self.next, self.fresh, self.since, self.pace.now) = (0, 0, 0, None);
            }
            self.next = self.next.max(word.at + APART);
        }
        let from = |mark| window.iter().filter(move |w| w.at >= mark);
        let recent = from(self.fresh).map(|w| tokens(&w.text).len()).sum();
        let words: Vec<String> = from(self.since).flat_map(|w| tokens(&w.text)).collect();
        let (at, dark) = self.seen;
        let secs = |t: Instant| now.saturating_duration_since(t).as_secs_f64();
        // The slide that comes next in print, or after a chorus the one after its verse.
        let print = at.and_then(|(song, slide)| c.tracker.next(&c.songs[song], slide));
        let (mut expected, mut sure) = (Vec::from_iter(print), false);
        for (song, order) in self.memory.iter_mut().enumerate() {
            match at {
                Some((s, i)) if s == song => (expected, sure) = order.next(i, print, &self.cfg),
                // Another song's order starts anew.
                _ => order.trail.clear(),
            }
        }
        let scene = Scene {
            words: &words,
            recent,
            at,
            dark,
            cold: self.cfg.cold > 0.0 && self.dark_since.is_some_and(|t| secs(t) >= self.cfg.cold),
            left: self.left.map(|(_, slide)| slide),
            expected: &expected,
        };
        // The song stopped a moment ago: fewer words say that it goes on than that it began in talk.
        let mut cfg = self.cfg.clone();
        if self.own && self.dark_since.is_some_and(|t| secs(t) < cfg.warm) {
            (cfg.floor, cfg.back) = (cfg.again, cfg.again);
        }
        let decision = read(&self.set, &scene, &cfg);
        let waited = |least: f64| dark || c.last_advance.is_none_or(|t| secs(t) >= least);
        // By its last words a slide goes to the next in print in the same part of the song, or to the
        // one that earlier days are sure of. By its pace less is enough: `paced` says what.
        let on = |(s, i): (usize, usize)| {
            let next = c.songs[s].on_from(i + 1);
            next.is_some_and(|n| expected.starts_with(&[n]) && same_section(&c.songs[s], i, n))
        };
        let rested = at != self.barred && waited(self.cfg.dwell);
        let mut free = [rested && (sure || at.is_some_and(on)), rested];
        self.paced(&scene, window, &mut free);
        // While the screen is dark, today's rule hears nothing beside words that are no song's, nor
        // the last words of a slide that its pace has left.
        self.deaf = dark && decision == Decision::Nothing || self.next < self.fresh;
        match decision {
            Decision::Move(to) => {
                let begins = to.why.rule == BEGIN;
                let least = [self.cfg.dwell, self.cfg.song_dwell][usize::from(begins)];
                // The operator always wins: not back to the slide they left, or to its
                // repeat, before the room sings theirs.
                let slides = &self.set.songs[to.song];
                let same = |left| slides.get(left) == slides.get(to.slide);
                let back = !begins && !dark && c.tracker.left.is_some_and(same);
                if !back && waited(least) {
                    return self.go(c, to, now);
                }
            }
            Decision::End(to) => {
                c.keep(now);
                if self.cfg.ahead && free[0] {
                    self.due[0].get_or_insert((now + Duration::from_millis(self.cfg.tail_ms), to));
                }
            }
            Decision::Keep if !dark => c.keep(now),
            Decision::Keep | Decision::Nothing => {}
        }
        Action::Noop
    }

    fn go(&mut self, c: &mut Conductor, to: Move, now: Instant) -> Action {
        let action = c.go(to, now);
        self.arrived(c);
        (self.moved, self.deaf) = (Some(to.why), true);
        action
    }

    /// The move at the end of a slide. Its last words are still in the next windows, so only words
    /// heard from now on may bring it back; after a move by the pace they are still sung for a while.
    fn leave(&mut self, c: &mut Conductor, to: Move, now: Instant) -> Action {
        let (from, _) = (self.seen.0, self.left.take());
        let action = self.go(c, to, now);
        (self.fresh, self.left) = (self.next.max(self.until(to, now)), from);
        action
    }
}

/// What the reader asks of the conductor.
impl Conductor {
    /// What is known of the order of each song, for the reader. The way up to now stays: what comes
    /// after a repeated chorus hangs on it.
    pub fn remember(&mut self, memory: Vec<Order>) {
        let Some(r) = &mut self.reader else { return };
        let old = std::mem::replace(&mut r.memory, memory);
        (r.memory.iter_mut().zip(old)).for_each(|(new, old)| new.trail = old.trail);
        for (order, song) in r.memory.iter_mut().zip(&self.songs) {
            order.off = song.slides.iter().map(Slide::is_off).collect();
        }
    }

    /// Lyrics up and the reader on: a refused move has put the conductor back, and if the app took
    /// that move after all, the screen is ahead (`position::manual::step_on`).
    pub fn may_lag(&self) -> bool {
        self.reader.is_some() && !self.is_blank
    }

    fn here(&self) -> Place {
        Some((self.current_song?, self.current_slide_in_song))
    }

    /// The room sings the shown song, by its words. Where a slide comes up from the dark they start the
    /// silence clock: no mark may have come for some seconds, and the slide would go dark at once.
    fn keep(&mut self, now: Instant) {
        if std::mem::take(&mut self.unsung) || self.is_blank {
            self.last_speech = Some(now);
        }
        (self.unmatched_since, self.unmatched_again) = (None, false);
        if self.state == MachineState::InterVerseSilence {
            self.transition(MachineState::Singing, now);
        }
    }

    fn go(&mut self, to: Move, now: Instant) -> Action {
        self.keep(now);
        let song = &self.songs[to.song];
        if let Some(from) = self.here().filter(|from| from.0 == to.song) {
            self.tracker.read_on(song, from, to.slide);
            return self.show(to.slide, now);
        }
        self.tracker.at = None;
        self.tracker.moved_by_other(to.song, song, to.slide);
        self.start_song(to.song, to.slide, now)
    }
}
