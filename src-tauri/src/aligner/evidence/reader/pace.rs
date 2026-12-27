//! The pace of a song, remembered. The recogniser writes a slide's last word 1 to 2 s after
//! it was sung, so a move that waits for it is late. From one service to the next a slide takes about
//! the same time: once its second half is heard, the time of a word tells when the next slide begins.
//!
//! No clock of its own: words are timed in the audio stream, and which moment of it `now` is comes
//! from the listening loop, for a silence after the newest word cannot be told from the words.

use super::{better, conduct::APART, ends, to, Move, Order, Place, Reader, Scene, HEARD};
use crate::aligner::evidence::{ratio::lcs_pairs, tokens};
use crate::aligner::{Conductor, Heard, Input};
use std::{collections::BTreeMap, collections::BTreeSet, time::Duration, time::Instant};

/// The rule as a trace line names it, after the reader's five: the end of a slide by its pace.
pub const PACE: u8 = 6;

/// The next slide comes so long before its first word is due, in ms.
const EARLY: u64 = 300;
/// From the word to the next slide it is no longer than this. A longer pause is the band's, and no two
/// services have it alike; and a word heard longer ago does not say that the slide is still sung.
const PAUSE: u64 = 6_000;
/// So long after a move by the pace the words may still be the last ones of the slide it left.
const LATE: u64 = 2_500;
/// A few words after the slide's newest one are misheard: in singing that happens all the time. So
/// many are other words, and the singer has stopped or gone elsewhere. The eighth word of slow talk
/// comes too late for that: there only [`PAUSE`] says how old the slide's word may be.
const OTHER: usize = 8;
/// What a word missing before the first one heard took.
const WORD: u64 = 400;
/// The shortest and the longest step that counts.
const STEP: std::ops::RangeInclusive<u64> = 1_500..=40_000;

/// How long a step took, in ms: from the first word of a slide to the first of the next (`whole`), and
/// to its own last one (`own`).
type Took = (u64, u64);
/// What each step from the one slide to the other took, each time. Slides with the same words are one,
/// by the number of the first.
pub type Steps<Slide> = BTreeMap<(Slide, Slide), Vec<Took>>;
/// On which days a song ended, by the slides sung last: three, two and one, as a step looks back.
pub type Ended = BTreeMap<Vec<Option<usize>>, BTreeSet<String>>;
/// A slide being sung, with its song: when its first word came, if that was heard, and its newest; and
/// whether it ever led each slide with other words. One that never did was only shown.
type Sung = ((usize, usize), Option<u64>, u64, bool);

/// What the reader remembers for the pace.
#[derive(Default)]
pub struct Pace {
    /// When the audio stream was at 0 ms.
    zero: Option<Instant>,
    /// The slide the room sings, and the one before it.
    pub now: Option<Sung>,
    before: Option<Sung>,
    /// What the steps of this session took, by song and slide.
    steps: Steps<(usize, usize)>,
}

/// When the next slide is due, in ms of the stream, by word `k` of `n` that was sung `at`. Nothing in
/// the first half of the slide, for there the pace says too little, and nothing over a pause.
pub fn due(at: u64, (k, n): (usize, usize), (whole, own): Took) -> Option<u64> {
    let (k, last) = (k as u64, n.saturating_sub(1) as u64);
    let sung = own * k / last.max(1);
    (2 * k >= last && whole <= sung + PAUSE).then(|| (at + whole).saturating_sub(sung + EARLY))
}

/// The step from a slide with these first and last words to one whose first word came at `next`.
fn took(first: u64, last: u64, next: u64) -> Option<Took> {
    let whole = next.checked_sub(first).filter(|whole| STEP.contains(whole));
    whole.map(|whole| (whole, last.saturating_sub(first)))
}

impl Order {
    /// The song ended on this `day`, on the slide sung last.
    pub(super) fn end(&mut self, day: &str) {
        for before in self.before() {
            self.ended.entry(before).or_default().insert(day.into());
        }
        self.trail.clear();
    }

    /// On how many days it ended after these slides.
    pub(super) fn ended(&self, before: &[Option<usize>]) -> u32 {
        self.ended.get(before).map_or(0, |days| days.len() as u32)
    }

    /// Add what was sung on this `day`, one after the other, each with its first and last moment.
    pub fn sung<T>(&mut self, day: &str, sung: &[(T, Option<usize>)], times: fn(&T) -> [u64; 2]) {
        self.learn(day, sung.iter().map(|x| x.1));
        for i in 1..sung.len() {
            let ([first, last], [next, _]) = (times(&sung[i - 1].0), times(&sung[i].0));
            // The second part of a slide that was split since then has the times of the whole one: when
            // it began nobody knows.
            let part = i > 1 && times(&sung[i - 2].0)[0] == first;
            if let (Some(a), Some(b), false) = (sung[i - 1].1, sung[i].1, part) {
                let times = self.took.entry((self.same[a], self.same[b]));
                times.or_default().extend(took(first, last, next));
            }
        }
    }
}

impl Reader {
    /// The loop tells the moment of the stream right before each window.
    pub fn hears(&mut self, input: &Input, now: Instant) {
        if let Input::Clock(stream) = input {
            self.pace.zero = now.checked_sub(*stream);
        }
    }

    /// A window while lyrics are up: what it teaches, and the move that is due by it. `free` says
    /// whether a move may be made at the last word, and by the pace. None may, not even at the last
    /// word, while the words may be the ones of the slide before.
    pub fn paced(&mut self, scene: &Scene, window: &[Heard], free: &mut [bool; 2]) -> Option<()> {
        // What is due stays until a newer word of the slide says it anew, or other words are sung.
        let other = |x: Sung| window.iter().filter(|w| w.at >= x.2 + APART).count() >= OTHER;
        (self.due[1]).take_if(|_| self.pace.now.is_none_or(other));
        let (song, shown) = scene.at.filter(|_| self.cfg.ahead && self.cfg.pace)?;
        let slides = self.set.songs.get(song).filter(|_| !scene.dark)?;
        let same = |slide| slides.iter().position(|x| Some(x) == slides.get(slide));
        let (slide, heard) = (same(shown)?, self.set.compare(scene.words, &self.cfg));
        let (here, text) = ((song, slide), &slides[slide]);
        let recent = window.iter().filter(|w| w.at >= self.since);
        let times = Vec::from_iter(recent.flat_map(|w| vec![w.at; tokens(&w.text).len()]));
        // The best place on a slide, and when the word it ends on was sung.
        let on = |slide: usize| {
            let ends = ends(&heard, &[], &slides[slide], &self.cfg).into_iter();
            let p = ends.fold(Place::default(), better);
            let ended = |is: &Vec<bool>| slides[slide].get(p.at).is_some_and(|&word| is[word]);
            (p, heard.iter().rposition(ended).map_or(0, |i| times[i]))
        };
        let (p, at) = on(slide);
        // The slide before may still be sung, and end as this one begins or ends: words that are as
        // good on it teach nothing about this one.
        let old = (self.pace.now).filter(|x| x.0 .0 == song && x.0 .1 != slide);
        let (before, last) = old.map_or_else(Default::default, |x| on(x.0 .1));
        let goes_on = old.filter(|_| before.right > 1 && before.score > p.score);
        self.pace.now = goes_on.map(|x| (x.0, x.1, last, x.3)).or(self.pace.now);
        free[0] &= p.score > before.score;
        let mut p = Some(p).filter(|p| p.right > 1 && p.score > before.score)?;
        if self.pace.now.is_none_or(|x| x.0 != here) {
            // The last line of the slide before may be this one's too, and a misheard word then speaks for
            // this one. So the room sings it once it leads that slide by as much as a move needs.
            (p.score >= before.score + self.cfg.lead).then_some(())?;
            let left = self.pace.now.replace((here, None, at, false));
            // One that was only shown hides no step: the slide sung before it is still the one before.
            if left.is_none_or(|x| x.3) {
                self.pace.before = left;
            }
        }
        // That a slide is up does not say that it is sung: voxxa may have been wrong. No step begins or
        // ends with it before it leads each slide with other words by as much as one that is moved to.
        let now = self.pace.now.as_mut()?;
        let leads = |i| slides[i] == *text || on(i).0.score + self.cfg.lead <= p.score;
        let led = now.1.is_none() && (0..slides.len()).all(leads);
        (now.2, now.3) = (at, now.3 || led);
        if led && p.at <= p.right {
            // Of a word heard twice the later time: the lists run backwards.
            let end = heard.len() - 1;
            let pairs = lcs_pairs(p.at + 1, end + 1, |i, j| heard[end - j][text[p.at - i]]);
            let (i, j) = pairs[pairs.len() - p.right];
            let first = *(now.1).insert(times[end - j].saturating_sub(WORD * (p.at - i) as u64));
            // Nobody asks for a step from another song.
            if let Some((from, Some(began), last, _)) = self.pace.before {
                (self.pace.steps.entry((from, here)).or_default()).extend(took(began, last, first));
            }
        }
        // Time alone moves no slide, and words far apart in talk are no singing: the score of a last
        // word is asked for too.
        let sung = p.right >= HEARD && p.score >= self.cfg.tail_score;
        let (zero, next) = (self.pace.zero.filter(|_| sung)?, *scene.expected.first()?);
        // Only a slide that followed this one before.
        let to_it = same(next).filter(|&next| next != slide)?;
        let order = self.memory.get(song);
        let days = order.and_then(|x| x.took.get(&(slide, to_it)));
        let today = self.pace.steps.get(&(here, (song, to_it)));
        let mut took = Vec::from_iter(days.into_iter().chain(today).flatten());
        took.sort();
        // Of several the middle one, of an even number the lower.
        let middle = **took.get(took.len().saturating_sub(1) / 2)?;
        // Out of a part of the song the move at the last word asks for several days that agree. Here more
        // than half of those that came the same way are enough, so one alone is; this session is not. A
        // day on which the song ended on this slide is one of them: nobody sings after the last slide,
        // so nothing would mend a wrong one.
        let most = order.is_some_and(|x| x.most == Some(next));
        let free = free[0] || free[1] && most;
        let due = due(at, (p.at, text.len()), middle).filter(|_| free);
        (p.song, p.slide) = (song, next);
        self.due[1] = due.map(|due| (zero + Duration::from_millis(due), to(p, PACE, p.right)));
        Some(())
    }

    /// Words sung before this moment of the stream may be the last ones of the slide that `by` left.
    pub fn until(&self, by: Move, now: Instant) -> u64 {
        let zero = self.pace.zero.filter(|_| by.why.rule == PACE);
        zero.map_or(0, |zero| (now - zero).as_millis() as u64 + LATE)
    }
}

impl Conductor {
    /// Whether this input is for it. Only the pace asks which moment of the stream now is: without it
    /// a session log holds what it always held.
    pub fn takes(&self, input: &Input) -> bool {
        let paced = |r: &Reader| r.cfg.ahead && r.cfg.pace;
        !matches!(input, Input::Clock(_)) || self.reader.as_ref().is_some_and(paced)
    }
}
