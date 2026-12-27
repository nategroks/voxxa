//! The reader. It looks at every word of the newest 5 s of sound, finds where in
//! the set they end, and says which slide that is. Today's rule (`Tracker::decide`) hears each word
//! once, when the stitcher hands it on; the reader sees the same words again in every window, with
//! what Whisper has put right since, so a few of them are enough.
//!
//! A pure function: no clock, no I/O, no conductor.

mod conduct;
mod order;
pub mod pace;

pub(in crate::aligner) use conduct::Reader;
pub use order::Order;

use super::{ratio, tokens};
use crate::aligner::{Slide, Song};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};

/// Declares [`ReaderConfig`]: each number once, with what it means and its default.
macro_rules! settings {
    ($($(#[$doc:meta])* $name:ident: $kind:ty = $default:expr,)*) => {
        /// Every number of the rules. Stored in `SmartConfig.reader`, so a session log records the
        /// values it ran with. "Right words" are words of the window that stand in the slide, in order.
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct ReaderConfig { $($(#[$doc])* pub $name: $kind,)* }
        impl Default for ReaderConfig {
            fn default() -> Self { Self { $($name: $default,)* } }
        }
    };
}

settings! {
    /// Share of the letters two words must have in common, in order, to be the same word.
    alike: f64 = 0.65,
    /// Letters both need for that; shorter words must be equal.
    alike_from: usize = 4,
    /// Letters the window's last word needs to count as the beginning of a slide's word.
    cut_from: usize = 3,
    /// What a word skipped or wrong costs; a right one is worth 1.
    miss: f64 = 0.5,
    /// An alignment ends in this many of the window's last words.
    end: usize = 2,

    /// Right words the expected slide needs.
    key: usize = 2,
    /// Right words any other slide of the song needs.
    far: usize = 3,
    /// Words of the slide's opening that may be skipped.
    skip: usize = 1,
    /// How many more on a slide that is not expected.
    deep: usize = 2,
    /// How far a slide must lead the shown one.
    lead: f64 = 1.0,
    /// What the expected slide and, in the dark, the song sung last get for free.
    favour: f64 = 0.6,
    /// Right words of the song that keep its slide up and other songs away.
    keep: usize = 3,
    /// How far another song must lead the shown slide.
    other: f64 = 2.0,

    /// In the dark: the fewest words that say anything.
    floor: usize = 5,
    /// In the dark: the share of them that must be the winning slide's.
    share: f64 = 0.5,
    /// In the dark: how far a song must lead every other. The song sung last need not.
    dark_lead: f64 = 1.0,
    /// Right words that bring the song sung last back.
    back: usize = 4,
    /// The same at the opening of the shown or an expected slide.
    back_open: usize = 2,
    /// Right words that start another song.
    begin: usize = 6,
    /// The same at the first words of the next song of the set.
    begin_open: usize = 4,
    /// Points the wrong and skipped words between a song's right words may cost.
    slack: f64 = 1.0,
    /// Seconds in the dark after which the song sung last counts like any other; 0 is never.
    cold: f64 = 60.0,
    /// Seconds after the lyrics went away in which `again` stands in place of `floor` for every song
    /// and in place of `back` for the song sung last; 0 is never. `back_open` and `begin_open` stay:
    /// at an opening two right words of three heard bring the song back.
    warm: f64 = 0.0,
    again: usize = 3,
    /// Right words of one slide without which today's rule reads nothing in the dark.
    agree: usize = 4,

    /// Least seconds between two moves.
    dwell: f64 = 1.5,
    /// Least seconds from a move to another song.
    song_dwell: f64 = 8.0,

    /// The move at the end of a slide, before a word of the next one is heard. For a run that moves
    /// no slides.
    ahead: bool = false,
    /// The score that says the slide's last word was sung.
    tail_score: f64 = 2.5,
    /// How long after it that move comes.
    tail_ms: u64 = 500,
    /// The same move at the moment that the pace of earlier days, or of this session, says ([`pace`]).
    /// It needs `ahead`.
    pace: bool = false,

    /// On how many days a slide must have come next to be sure of it.
    mem_seen: u32 = 2,
    /// And in what share of the cases.
    mem_share: f64 = 0.8,
    /// How often another one must have, on one day or on several, to stand before the next in print.
    mem_other: u32 = 2,
    /// The most slides expected from them; the next in print comes on top.
    mem_most: usize = 2,
}

/// The rules, as a trace line names them: the expected slide.
pub const NEXT: u8 = 1;
/// Another slide of the song.
pub const FAR: u8 = 2;
/// Back from the dark, in the song sung last.
pub const BACK: u8 = 3;
/// Another song.
pub const BEGIN: u8 = 4;
/// The end of a slide.
pub const END: u8 = 5;

/// Why a move was made. Numbers only: it is written to the session log.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Why {
    pub rule: u8,
    pub right: u16,
    pub score: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub song: usize,
    pub slide: usize,
    pub why: Why,
}

/// What one window says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Decision {
    /// This slide is sung now.
    Move(Move),
    /// The shown slide was sung to its end; this one is expected next.
    End(Move),
    /// The words are the shown song's: its slide stays. In the dark: they are some song's, so
    /// today's rule may read them too.
    Keep,
    Nothing,
}

/// One window and what the conductor knows beside it.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    /// The window's words, through [`tokens`].
    pub words: &'a [String],
    /// How many of the last ones were heard since the screen last changed without words.
    pub recent: usize,
    /// The song and slide shown, or in the dark the ones shown last.
    pub at: Option<(usize, usize)>,
    pub dark: bool,
    /// Dark for so long that the song sung last counts like any other.
    pub cold: bool,
    /// The slide a move at its end just left.
    pub left: Option<usize>,
    /// The slides that may come next, the likeliest first; none is an answer too.
    pub expected: &'a [usize],
}

/// The set's words, split and numbered once, for every window is compared with all of them.
#[derive(Debug, Default)]
pub struct Set {
    /// `songs[song][slide]`: the slide's words, each as its number.
    songs: Vec<Vec<Vec<usize>>>,
    /// The number of each different word of the set.
    words: HashMap<String, usize>,
    /// The letters of each word, as numbers too.
    spelt: Vec<Vec<usize>>,
    letters: HashMap<char, usize>,
}

impl Set {
    pub fn new(songs: &[Song]) -> Set {
        let mut set = Set::default();
        let mut number = |word: String| {
            let next = set.words.len();
            *set.words.entry(word).or_insert(next)
        };
        let mut slide = |s: &Slide| tokens(&s.text).into_iter().map(&mut number).collect();
        let song = |song: &Song| song.slides.iter().map(&mut slide).collect();
        set.songs = songs.iter().map(song).collect();
        set.spelt = vec![Vec::new(); set.words.len()];
        for (word, &n) in &set.words {
            for c in word.chars() {
                let next = set.letters.len();
                set.spelt[n].push(*set.letters.entry(c).or_insert(next));
            }
        }
        set
    }

    /// For each heard word, which words of the set it is: the same, misheard, or cut by the
    /// window's edge.
    fn compare(&self, heard: &[String], cfg: &ReaderConfig) -> Vec<Vec<bool>> {
        let one = |(i, word): (usize, &String)| {
            let len = word.chars().count();
            // Where each letter of the set stands in the heard word, one bit a place.
            let mut places = vec![0; self.letters.len()];
            for (at, c) in word.chars().take(LETTERS).enumerate() {
                if let Some(&n) = self.letters.get(&c) {
                    places[n] |= 1 << at;
                }
            }
            let alike = |letters: &Vec<usize>| {
                let (shorter, both) = (len.min(letters.len()), (len + letters.len()) as f64);
                let enough = |common: usize| 2.0 * common as f64 / both >= cfg.alike;
                // Most words end at the second test: too different in length.
                (cfg.alike_from <= shorter && len <= LETTERS && enough(shorter))
                    && enough(common(&places, letters))
            };
            let mut is: Vec<bool> = self.spelt.iter().map(alike).collect();
            self.words.get(word).into_iter().for_each(|&n| is[n] = true);
            if i + 1 == heard.len() && len >= cfg.cut_from {
                let whole = self.words.iter().filter(|(w, _)| w.starts_with(word));
                whole.for_each(|(_, &n)| is[n] = true);
            }
            is
        };
        heard.iter().enumerate().map(one).collect()
    }
}

/// The most letters of a heard word that are compared, one bit each. Whisper writes a longer "word"
/// only for a sound held on; it must be equal to count.
const LETTERS: usize = 64;

/// How many letters two words have in common, in order. The step of `ratio.rs`, for one word of up to
/// 64 letters: a set has thousands of words, and its lists would take most of the time.
fn common(places: &[u64], letters: &[usize]) -> usize {
    let step = |row: u64, &n: &usize| row.wrapping_add(row & places[n]) | (row & !places[n]);
    letters.iter().fold(u64::MAX, step).count_zeros() as usize
}

/// Where the window ends in the set: the best way to lay its last words along a slide.
#[derive(Debug, Clone, Copy, Default)]
struct Place {
    song: usize,
    slide: usize,
    /// The word of the slide it ends on.
    at: usize,
    score: f64,
    /// Right words in the slide.
    right: usize,
    /// Right words in the slide before it.
    before: usize,
}

/// The higher score; the earlier place of two that are level.
fn better(a: Place, b: Place) -> Place {
    [a, b][usize::from(b.score > a.score)]
}

/// For each word of `slide`, read on from `context`: the best alignment of the window that ends on
/// it, in the window's last words. A right word is worth 1, a skipped or a wrong one costs
/// `cfg.miss`, and a bad beginning is dropped.
fn ends(heard: &[Vec<bool>], context: &[usize], slide: &[usize], cfg: &ReaderConfig) -> Vec<Place> {
    // No word of the slide is among the last heard: nothing ends here, as on most slides of a set.
    let last = &heard[heard.len().saturating_sub(cfg.end)..];
    if !slide.iter().any(|&word| last.iter().any(|is| is[word])) {
        return vec![Place::default(); slide.len()];
    }
    let text = [context, slide].concat();
    let mut out = vec![Place::default(); text.len()];
    // `row[j]`: the best alignment up to this heard word that ends on or before word `j` of the text.
    let mut row = out.clone();
    for (i, is) in heard.iter().enumerate() {
        // What stood before both words, and before this word of the text.
        let (mut both, mut left) = (Place::default(), Place::default());
        for (j, (cell, &word)) in row.iter_mut().zip(&text).enumerate() {
            let above = *cell;
            if is[word] {
                let here = usize::from(j >= context.len());
                (both.right, both.before) = (both.right + here, both.before + 1 - here);
            }
            // A right word, or a wrong one; then a heard word skipped, or one of the slide's.
            let cost = if is[word] { -1.0 } else { cfg.miss };
            let mut best = Place::default();
            // Copied only when it wins: this runs some 10 000 times for a window.
            for (from, cost) in [(&both, cost), (&above, cfg.miss), (&left, cfg.miss)] {
                let score = from.score - cost;
                if score > best.score {
                    best = Place { score, ..*from };
                }
            }
            if is[word] && i + cfg.end >= heard.len() && best.score > out[j].score {
                let at = j.saturating_sub(context.len());
                out[j] = Place { at, ..best };
            }
            (both, left, *cell) = (above, best, best);
        }
    }
    out.split_off(context.len())
}

/// The best place on each slide of the set, read on from the slide before it.
fn places(set: &Set, heard: &[Vec<bool>], cfg: &ReaderConfig) -> Vec<Place> {
    let mut all = Vec::new();
    for (song, slides) in set.songs.iter().enumerate() {
        let mut before = &[][..];
        for (slide, words) in (slides.iter().enumerate()).filter(|(_, words)| !words.is_empty()) {
            let ends = ends(heard, before, words, cfg).into_iter();
            let best = ends.filter(|p| p.right > 0).reduce(better);
            all.extend(best.map(|p| Place { song, slide, ..p }));
            before = words;
        }
    }
    all
}

/// So many right words of a slide the learner asks for.
const HEARD: usize = 3;

/// A slide that was sung at the end of a window.
pub(crate) struct Found {
    pub song: usize,
    /// The slide and its repeats, which have the same words.
    pub slides: Vec<usize>,
    /// Which of its words were heard, by their places in it.
    pub words: Vec<usize>,
    /// They were its first ones.
    pub opening: bool,
}

/// What was sung at the end of a window, for the learner: a slide with three of its words there, or
/// more when its song is not being sung `now`, and a point ahead of every other slide of its song.
/// Songs that share a slide are all found; beside one that is being sung the others do not count.
pub(crate) fn find(set: &Set, window: &str, now: impl Fn(usize) -> bool) -> Vec<Found> {
    let cfg = ReaderConfig::default();
    let heard = set.compare(&tokens(window), &cfg);
    let all = places(set, &heard, &cfg);
    let best = all.iter().copied().fold(Place::default(), better);
    let text = |p: &Place| &set.songs[p.song][p.slide];
    // A song that stands twice in the set, in whatever order, is one.
    let song = |song: usize| BTreeSet::from_iter(&set.songs[song]);
    let twice = |p: &Place| (0..p.song).any(|other| song(other) == song(p.song));
    let level = |p: &Place| p.score >= best.score || text(p) == text(&best);
    // Three words are soon said in a sermon, or sung in another song. So a song begins here with as
    // many as in the reader.
    let begin = |p: &Place| [cfg.begin, cfg.begin_open][usize::from(p.at <= p.right)];
    let sung = |p: &Place| p.right >= if now(p.song) { HEARD } else { begin(p) };
    let mut found = Vec::from_iter((all.iter()).filter(|p| sung(p) && level(p) && !twice(p)));
    if found.iter().any(|p| now(p.song)) {
        found.retain(|p| now(p.song));
    }
    let near = |p: &Place, x: &Place| x.song == p.song && x.score + 1.0 > p.score;
    found.retain(|p| !(all.iter()).any(|x| near(p, x) && text(x) != text(p)));
    found.dedup_by_key(|p| p.song);
    let one = |p: &Place| {
        let (slides, text) = (&set.songs[p.song], text(p));
        let pairs = ratio::lcs_pairs(p.at + 1, heard.len(), |i, j| heard[j][text[i]]);
        Found {
            song: p.song,
            slides: (0..slides.len()).filter(|&i| slides[i] == *text).collect(),
            words: pairs.iter().map(|x| x.0).take(p.right).collect(),
            opening: p.at <= p.right,
        }
    };
    found.into_iter().map(one).collect()
}

/// What the window says. `Nothing` for a place outside the set, as one kept from another set.
pub fn read(set: &Set, scene: &Scene, cfg: &ReaderConfig) -> Decision {
    let heard = set.compare(scene.words, cfg);
    let some_songs = || (places(set, &heard, cfg).iter()).any(|p| p.right >= cfg.agree);
    let keep = || some_songs().then_some(Decision::Keep);
    let decision = match scene.dark {
        false => lit(set, &heard, scene, cfg),
        true => dark(set, recent(&heard, scene), scene, cfg).or_else(keep),
    };
    decision.unwrap_or(Decision::Nothing)
}

fn recent<'a>(heard: &'a [Vec<bool>], scene: &Scene) -> &'a [Vec<bool>] {
    &heard[heard.len() - scene.recent.min(heard.len())..]
}

fn to(p: Place, rule: u8, right: usize) -> Move {
    let (song, slide, right, score) = (p.song, p.slide, right as u16, p.score as f32);
    let why = Why { rule, right, score };
    Move { song, slide, why }
}

/// While a slide shows.
fn lit(set: &Set, heard: &[Vec<bool>], scene: &Scene, cfg: &ReaderConfig) -> Option<Decision> {
    let (song, shown) = scene.at?;
    let slides = set.songs.get(song)?;
    let here = slides.get(shown)?;
    let on_it = ends(heard, &[], here, cfg);
    // The most right words on any slide of the song.
    let mut read = on_it.iter().map(|p| p.right).max().unwrap_or(0);
    let mut stay = on_it.into_iter().fold(Place::default(), better);
    let mut best = Place::default();
    // Same words, same slide: the shown one, or its repeat.
    let other = |words: &Vec<usize>| !words.is_empty() && words != here;
    for (slide, words) in (slides.iter().enumerate()).filter(|(_, words)| other(words)) {
        let expected = scene.expected.contains(&slide);
        // The room still sings the slide a move at its end just left: its words since then bring it
        // back, from anywhere in it. The words before them are the ones that ended it. A move by the
        // pace comes before the last of them, and they are a printed copy's words too.
        let left = |x: usize| x == slide || cfg.pace && slides.get(x) == Some(words);
        let (window, before, need, skip, favour) = match (scene.left.is_some_and(left), expected) {
            (true, _) => (recent(heard, scene), &[][..], cfg.far, words.len(), 0.0),
            (_, true) => (heard, &here[..], cfg.key, cfg.skip, cfg.favour),
            _ => (heard, &here[..], cfg.far, cfg.skip + cfg.deep, 0.0),
        };
        for mut p in ends(window, before, words, cfg) {
            read = read.max(p.right);
            if p.right >= need && p.at < p.right + skip {
                (p.song, p.slide, p.score) = (song, slide, p.score + favour);
                best = better(best, p);
            }
        }
    }
    if best.right > 0 && best.score >= stay.score + cfg.lead {
        let rule = [FAR, NEXT][usize::from(scene.expected.contains(&best.slide))];
        return Some(Decision::Move(to(best, rule, best.right)));
    }
    if read < cfg.keep {
        let others = (places(set, heard, cfg).into_iter()).filter(|p| p.song != song);
        let p = others.fold(Place::default(), better);
        let right = p.right + p.before;
        let close = p.score >= right as f64 - cfg.slack;
        if right >= cfg.begin && close && p.score >= stay.score + cfg.other {
            return Some(Decision::Move(to(p, BEGIN, right)));
        }
    }
    // Of two level places the earlier one is the better, so here the last word leads every other.
    let ended = stay.at + 1 == here.len() && stay.score >= cfg.tail_score;
    // The memory may expect the shown slide itself, sung again: it stays.
    let next = (scene.expected.first()).filter(|&&next| slides.get(next).is_some_and(other));
    if let (true, Some(&next)) = (ended, next) {
        (stay.song, stay.slide) = (song, next);
        return Some(Decision::End(to(stay, END, stay.right)));
    }
    (read >= cfg.keep).then_some(Decision::Keep)
}

/// While the screen is dark: the song sung last comes back, or any song starts.
fn dark(set: &Set, recent: &[Vec<bool>], scene: &Scene, cfg: &ReaderConfig) -> Option<Decision> {
    if recent.len() < cfg.floor {
        return None;
    }
    let sung_last = scene.at.map(|(song, _)| song);
    let last = sung_last.filter(|_| !scene.cold);
    let mut all = places(set, recent, cfg);
    let of_last = all.iter_mut().filter(|p| last == Some(p.song));
    of_last.for_each(|p| p.score += cfg.favour);
    let p = all.iter().copied().reduce(better)?;
    let others = all.iter().filter(|other| other.song != p.song);
    let second = others.map(|p| p.score).fold(0.0, f64::max);
    let right = p.right + p.before;
    let opening = p.before == 0 && p.at <= p.right;
    let known = scene.at == Some((p.song, p.slide)) || scene.expected.contains(&p.slide);
    let first = set.songs[p.song].iter().position(|words| !words.is_empty()) == Some(p.slide);
    let planned = p.song == sung_last.map_or(0, |song| song + 1);
    let (need, lead) = match last == Some(p.song) {
        true if opening && known => (cfg.back_open, 0.0),
        true => (cfg.back, 0.0),
        false if opening && first && planned => (cfg.begin_open, cfg.dark_lead),
        false => (cfg.begin, cfg.dark_lead),
    };
    let wins = right >= need
        && p.score >= right as f64 - cfg.slack
        && p.score >= second + lead
        && right as f64 / recent.len() as f64 >= cfg.share;
    let rule = [BEGIN, BACK][usize::from(sung_last == Some(p.song))];
    wins.then(|| Decision::Move(to(p, rule, right)))
}
