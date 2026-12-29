//! Lining up: which of today's slides the slides of an old run are, so that a corrected word, another
//! cut or another order costs nothing that was learned. Nothing of it is stored: a better rule reads
//! the same runs again.

use super::store::{once, read, Kind, Run, Sung};
use crate::aligner::evidence::{ratio, reader::Order, tokens};
use crate::aligner::Song;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use std::{cmp::Reverse, collections::BTreeMap, collections::BTreeSet, path::PathBuf, thread};
use tokio::{task::spawn_blocking, time::timeout};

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

/// The runs that were read last. Each learner holds it for as long as it lives.
pub type Last = Arc<Mutex<Vec<Run>>>;

/// How long a start waits for the folder: it may be on a disk that sleeps, or on another PC.
const WAIT: Duration = Duration::from_secs(2);

/// What the memory in this folder knows of each of today's songs, and its code (see [`knows`]). A folder
/// that fails, or does not answer in time, takes nothing away: then the runs that were read
/// `last` count. When a file of it cannot be read, as while a backup holds it, they count beside those
/// that can. While no session runs (`idle`) a learner that lives still writes the last song of the
/// session before: half of the time is for it.
pub async fn known(
    songs: &[Song],
    folder: impl FnOnce() -> Result<PathBuf, String> + Send + 'static,
    last: &Last,
    idle: bool,
) -> Vec<(Order, u8)> {
    let (learner, began) = (Arc::downgrade(last), Instant::now());
    let reads = spawn_blocking(move || {
        while idle && learner.strong_count() > 1 && began.elapsed() < WAIT / 2 {
            thread::sleep(Duration::from_millis(10));
        }
        let (runs, skipped) = read(&folder().ok()?, None);
        (!runs.is_empty() || skipped.is_empty()).then_some((runs, skipped.len()))
    });
    let read = timeout(WAIT, reads).await;
    let (songs, last) = (songs.to_vec(), last.clone());
    let known = move || {
        let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
        // No path, file or title: the log goes into the help file.
        match read {
            Ok(Ok(Some((runs, skipped)))) => {
                let count = runs.len();
                log::info!("[PRACTICE] {count} earlier songs read, {skipped} lines skipped");
                // One line that is damaged for good must not keep out what was sung since.
                let before = last.drain(..).filter(|_| skipped > 0);
                *last = once(before.chain(runs).collect());
            }
            _ => log::warn!("[PRACTICE] earlier days could not be read: what was read last counts"),
        }
        songs.iter().map(|song| one(&last, song)).collect()
    };
    spawn_blocking(known).await.unwrap_or_default()
}

/// What the memory knows of each of today's songs.
pub fn recall(runs: &[Run], songs: &[Song]) -> Vec<Order> {
    songs.iter().map(|song| one(runs, song).0).collect()
}

/// How well voxxa knows each of today's songs, the same code everywhere: 0 it is known, 1 nothing of it
/// was heard, 2 a part of it.
pub fn knows(runs: &[Run], songs: &[Song]) -> Vec<u8> {
    songs.iter().map(|song| one(runs, song).1).collect()
}

/// The runs that are of one of today's songs; the others say nothing of them. To look through a large
/// memory takes a second, so whoever asks again and again asks these.
pub fn only(runs: &[Run], songs: &[Song]) -> Vec<Run> {
    let (today, mut seen) = (Vec::from_iter(songs.iter().map(words)), BTreeMap::new());
    let is_one = |old: &Vec<String>| today.iter().any(|song| line_up(old, song, song).is_some());
    let mut ours = |old| *seen.entry(old).or_insert_with(|| is_one(old));
    Vec::from_iter(runs.iter().filter(|run| ours(&run.slides)).cloned())
}

/// All the words that a song prints, off or on.
fn words(song: &Song) -> Vec<Slide> {
    song.slides.iter().map(|x| tokens(&x.text)).collect()
}

/// The order of one song, and its code. No step leads to a slide that is switched off. A switch takes
/// back nothing that was heard: the song is known when it is so with the slides that are on, or would be
/// with all of them, and also when nothing is left on that voxxa could learn.
fn one(runs: &[Run], song: &Song) -> (Order, u8) {
    let printed = words(song);
    let on = (song.slides.iter()).map(|x| tokens(if x.is_off() { "" } else { &x.text }));
    let on = Vec::from_iter(on);
    let seen = |today: &[Slide]| heard(runs, song, &printed, today);
    let (order, now) = seen(&on);
    let all = if on == printed { now } else { seen(&printed).1 };
    let known = |[heard, of]: [usize; 2]| 10 * heard >= 7 * of;
    let code = match all {
        [_, 0] => 1,
        _ if known(now) || known(all) => 0,
        [heard, _] => 1 + u8::from(heard > 0),
    };
    (order, code)
}

/// The order of the slides `today`, to which every run that is the song's adds, and how many of them were
/// heard, of how many. Those with the same words are one; the credits, slides that are off, and slides
/// too short to be heard, do not count.
fn heard(runs: &[Run], song: &Song, printed: &[Slide], today: &[Slide]) -> (Order, [usize; 2]) {
    // A song has the same words on most days, and they are lined up once.
    let (mut order, mut lined_up) = (Order::new(today), BTreeMap::new());
    let mut heard = BTreeSet::new();
    for run in runs {
        let is =
            (lined_up.entry(&run.slides)).or_insert_with(|| line_up(&run.slides, printed, today));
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
            let placed = place(is, sung);
            heard.extend(placed.iter().filter_map(|x| Some(&today[x.1?])));
            order.sung(&run.day, &placed, |x| [x.first, x.last]);
        }
    }
    let all = (today.iter().zip(&song.slides))
        .filter(|(words, slide)| words.len() >= BESIDE && slide.kind.as_deref() != Some("credit"));
    let all = BTreeSet::from_iter(all.map(|x| x.0));
    (order, [all.intersection(&heard).count(), all.len()])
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
/// the same words count once, and those too short to fit any do not count. All that is `printed` today
/// tells whose run it is, off or on; then it is lined up with `today`, which has no words where a slide
/// is off.
pub fn line_up(old: &[String], printed: &[Slide], today: &[Slide]) -> Option<LinedUp> {
    let old = Vec::from_iter(old.iter().map(|slide| tokens(slide)));
    // Which old slide fits which of today's, and how many words they share.
    let mut fits = BTreeMap::new();
    for (n, a) in old.iter().enumerate() {
        let fit = |(j, b): (usize, &Slide)| Some(((n, j), fit(a, b))).filter(|x| x.1 > 0);
        fits.extend(printed.iter().enumerate().filter_map(fit));
    }
    let most = |slides: &[Slide], fits: &dyn Fn(usize) -> bool| {
        let all = (slides.iter().enumerate()).filter(|(_, words)| words.len() >= BESIDE);
        let all = BTreeSet::from_iter(all.map(|(n, words)| (words, fits(n))));
        2 * all.iter().filter(|x| x.1).count() > all.len()
    };
    let ours = most(&old, &|n| fits.keys().any(|x| x.0 == n));
    if !ours && !most(printed, &|j| fits.keys().any(|x| x.1 == j)) {
        return None;
    }
    fits.retain(|x, _| !today[x.1].is_empty());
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
