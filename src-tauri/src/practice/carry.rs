//! Lining up: which of today's slides the slides of an old run are, so that a corrected word, another
//! cut or another order costs nothing that was learned. Nothing of it is stored: a better rule reads
//! the same runs again.

use super::store::{Kind, Run, Sung};
use crate::aligner::evidence::{ratio, reader::Order, tokens};
use crate::aligner::Song;
use std::{cmp::Reverse, collections::BTreeMap, collections::BTreeSet};

/// A slide's words.
type Slide = Vec<String>;
/// For each slide of an old song what it is today: its parts in print order, and for each part the
/// copies that it may be, as of a chorus that is printed twice. No part: today's song lacks it.
type LinedUp = Vec<Vec<Vec<usize>>>;

/// Words that two slides which fit have side by side.
const BESIDE: usize = 3;
/// A song that was not heard for so long starts anew, in ms.
pub const GONE: u64 = 40_000;
/// One whole window, in ms.
const WINDOW: u64 = 5_000;

/// What the memory knows of each of today's songs. Every run that is the song's adds to it.
pub fn recall(runs: &[Run], songs: &[Song]) -> Vec<Order> {
    let known = |song: &Song| {
        let today = Vec::from_iter(song.slides.iter().map(|slide| tokens(&slide.text)));
        // A song has the same words on most days, and they are lined up once.
        let (mut order, mut lined_up) = (Order::new(&today), BTreeMap::new());
        for run in runs {
            let is = (lined_up.entry(&run.slides)).or_insert_with(|| line_up(&run.slides, &today));
            let Some(is) = is else { continue };
            // Whether the song went on from the one slide to the other. In a rehearsal the band stops
            // and starts again where it likes: there a window without the song is a stop, unless the
            // next slide in print comes after it or a step that is known.
            let on = |a: &Sung, b: &Sung| {
                let gap = b.first.saturating_sub(a.last);
                let near = gap < WINDOW || run.kind == Kind::Service || b.slide == a.slide + 1;
                gap < GONE && (near || order.knows(&is[a.slide].concat(), &is[b.slide].concat()))
            };
            for sung in Vec::from_iter(run.sung.chunk_by(on)) {
                order.sung(&run.day, &place(is, sung), |x| [x.first, x.last]);
            }
        }
        order
    };
    songs.iter().map(known).collect()
}

/// What a run sang, each time with the slide of today; `None` is one that today's song lacks.
pub fn place<'a>(is: &LinedUp, sung: &'a [Sung]) -> Vec<(&'a Sung, Option<usize>)> {
    let (mut placed, lacking) = (Vec::<(&Sung, _)>::new(), Vec::new());
    for (i, now) in sung.iter().enumerate() {
        let after = (sung.get(i + 1)).map_or(Vec::new(), |next| is[next.slide].concat());
        let parts = &is[now.slide];
        for copies in (parts.iter()).chain(parts.is_empty().then_some(&lacking)) {
            // It is the copy that the slide sung next stands after, else the next one in print.
            let before = placed.last().and_then(|x| x.1);
            let key = |&k: &usize| (!after.contains(&(k + 1)), Some(k) <= before, k);
            let part = copies.iter().copied().min_by_key(key);
            // Two old slides that are one today: the second goes on in it, and is no step.
            let on = |x: &(&Sung, _)| x.1 == part && x.0.slide < now.slide;
            let goes_on = placed.last().is_some_and(on);
            placed.extend((!goes_on).then_some((now, part)));
        }
    }
    placed
}

/// The slides `old` of a run in today's; nothing when it is another song's. It is this one's when most
/// of its slides fit today's, or most of today's fit its: a song may have been cut short. Slides with
/// the same words count once, and those too short to fit any do not count.
pub fn line_up(old: &[String], today: &[Slide]) -> Option<LinedUp> {
    let old = Vec::from_iter(old.iter().map(|slide| tokens(slide)));
    // Which old slide fits which of today's, and how many words they share.
    let mut fits = BTreeMap::new();
    for (n, a) in old.iter().enumerate() {
        let fit = |(j, b): (usize, &Slide)| Some(((n, j), fit(a, b))).filter(|x| x.1 > 0);
        fits.extend(today.iter().enumerate().filter_map(fit));
    }
    let most = |slides: &[Slide], fits: &dyn Fn(usize) -> bool| {
        let all = (slides.iter().enumerate()).filter(|(_, words)| words.len() >= BESIDE);
        let all = BTreeSet::from_iter(all.map(|(n, words)| (words, fits(n))));
        2 * all.iter().filter(|x| x.1).count() > all.len()
    };
    let ours = most(&old, &|n| fits.keys().any(|x| x.0 == n));
    if !ours && !most(today, &|j| fits.keys().any(|x| x.1 == j)) {
        return None;
    }
    // Each song as one text: the neighbours of a slide say where it is, and each word counts once.
    let of = |song: &[Slide]| Vec::from_iter((0..song.len()).flat_map(|n| vec![n; song[n].len()]));
    let (a, b, mut shared) = (of(&old), of(today), BTreeMap::new());
    let (x, y) = (old.concat(), today.concat());
    for (i, j) in ratio::lcs_pairs(x.len(), y.len(), |i, j| x[i] == y[j]) {
        *shared.entry((a[i], b[j])).or_insert(0) += 1;
    }
    // Beside a slide that was found half of the words is enough, however few they are.
    let mut found = Vec::from_iter(fits.keys().copied());
    let mut is = vec![BTreeSet::new(); old.len()];
    // There and back: it helps the slides behind it and the ones before it.
    for (&(n, j), words) in shared.iter().chain(shared.iter().rev()) {
        let beside = |x: &(usize, usize)| x.0.abs_diff(n) < 2 && x.1.abs_diff(j) < 2;
        if 2 * words >= old[n].len().min(today[j].len()) && found.iter().any(beside) {
            found.push((n, j));
            is[n].insert(j);
        }
    }
    // One that was moved, or a chorus that is printed less often today, stands where it fits best.
    for (n, is) in is.iter_mut().enumerate() {
        let mine = fits.range((n, 0)..(n + 1, 0));
        let best = mine.max_by_key(|(&(_, j), &words)| (words, Reverse(j)));
        let lost = !is.iter().any(|&j| fits.contains_key(&(n, j)));
        if let Some((&(_, best), _)) = best.filter(|_| lost) {
            *is = BTreeSet::from([best]);
        }
    }
    // A copy is at most one word apart, and not itself another slide of the old song.
    let copy = |n: usize, j: usize, k: usize| {
        let shared = fit(&today[j], &today[k]);
        let other = |(is, words): (&BTreeSet<_>, &Slide)| is.contains(&k) && *words != old[n];
        let apart = today[j].len().max(today[k].len()) - shared;
        j == k || shared > 0 && apart < 2 && !is.iter().zip(&old).any(other)
    };
    let copies = |n, j| Vec::from_iter((0..today.len()).filter(|&k| copy(n, j, k)));
    let parts = |(n, is): (usize, &BTreeSet<_>)| is.iter().map(|&j| copies(n, j)).collect();
    Some(is.iter().enumerate().map(parts).collect())
}

/// How many words two slides share in order when they fit, else 0. They fit with 60 % of the shorter
/// one's words, and with three side by side: common words alone would make a new song an old one.
fn fit(a: &[String], b: &[String]) -> usize {
    let beside = (a.windows(BESIDE)).any(|x| b.windows(BESIDE).any(|y| x == y));
    let shared = if beside { ratio::lcs_length(a, b) } else { 0 };
    shared * usize::from(5 * shared >= 3 * a.len().min(b.len()))
}
