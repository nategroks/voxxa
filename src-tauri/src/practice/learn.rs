//! The learner: which slides were sung, and when. It gets the words the recogniser wrote and nothing
//! else: not the slide on the screen, not a move, not what was expected. So voxxa cannot learn its own
//! mistakes, and a session and its log teach the same.

use super::carry::GONE;
use super::store::{Kind, Run, Store, Sung, VERSION};
use crate::aligner::evidence::reader::{find, Found, Set};
use crate::{aligner::Song, readiness::manifest::fnv1a_json, session::heard_by};
use serde_json::Value;
use std::{collections::BTreeMap, io, mem::take};

/// Heard from its opening more than so long after it was last heard, a slide is sung again, in ms.
const AGAIN: u64 = 4_000;

/// What one session teaches.
pub struct Learner {
    store: Store,
    set: Set,
    /// One for each song of the set. A song that comes back goes on in its run: when the lines are
    /// read, the time between two slides tells what broke it off.
    pub runs: Vec<Run>,
    /// The song that is being sung, with its run up to now. They are several after a slide that they
    /// share, until one of them is heard on a slide of its own.
    now: BTreeMap<usize, Run>,
}

impl Learner {
    /// For a session on this `day` that begins with this `start` line. None when the recogniser was
    /// given a hint.
    pub fn new(songs: &[Song], start: &Value, day: &str, store: Store) -> Option<Learner> {
        let (rehearsal, by) = heard_by(start)?;
        let run = |song: &Song| Run {
            v: VERSION,
            id: String::new(),
            day: day.into(),
            kind: [Kind::Service, Kind::Rehearsal][usize::from(rehearsal)],
            title: song.title.clone(),
            by: by.clone(),
            slides: song.slides.iter().map(|slide| slide.text.clone()).collect(),
            sung: Vec::new(),
        };
        // Nobody sings the credits.
        let mut sung = songs.to_vec();
        let slides = sung.iter_mut().flat_map(|song| &mut song.slides);
        (slides.filter(|x| x.kind.as_deref() == Some("credit"))).for_each(|x| x.text.clear());
        Some(Learner {
            store,
            set: Set::new(&sung),
            runs: songs.iter().map(run).collect(),
            now: BTreeMap::new(),
        })
    }

    /// The words of one window, heard at `t` ms of the session; none when only time went on.
    pub fn window(&mut self, t: u64, text: &str) {
        let late = |run: &Run| run.sung.last().is_some_and(|last| t >= last.last + GONE);
        let gone = self.now.values().all(late);
        let sings = |song| !gone && self.now.contains_key(&song);
        let found = find(&self.set, text, sings);
        if gone || found.iter().any(|x| !sings(x.song)) {
            self.leave();
        }
        let before = |song| self.now.get(&song).unwrap_or(&self.runs[song]).clone();
        let now = BTreeMap::from_iter(found.iter().map(|x| (x.song, sung(before(x.song), x, t))));
        if !now.is_empty() {
            self.now = now;
        }
    }

    /// The song is over, or was not heard for so long that its run is saved. Of several that share
    /// all that was heard it is the first.
    fn leave(&mut self) {
        if let Some((song, mut run)) = take(&mut self.now).pop_first() {
            let began = (&run.slides, run.sung[0].first);
            run.id = format!("{}-{}", run.day, fnv1a_json(&began));
            self.runs[song] = run.clone();
            // One that cannot be written waits in the store for the next.
            let _ = self.store.append(run);
        }
    }

    /// The session is over, or the set is another one. An error means that a song is in no file.
    pub fn end(&mut self) -> io::Result<()> {
        self.leave();
        self.store.save()
    }
}

/// The run with this slide heard at `t`: it goes on, or it comes up.
fn sung(mut run: Run, found: &Found, t: u64) -> Run {
    // Heard from its opening it is sung again sooner.
    let most = [GONE - 1, AGAIN][usize::from(found.opening)];
    let goes_on = |last: &mut Sung| found.slides.contains(&last.slide) && t <= last.last + most;
    // Of a chorus that is printed twice it is the copy that comes next in print, else the first.
    let next = run.sung.last().map_or(0, |last| last.slide + 1);
    let mut now = run.sung.pop_if(goes_on).unwrap_or(Sung {
        slide: [found.slides[0], next][usize::from(found.slides.contains(&next))],
        first: t,
        ..Sung::default()
    });
    now.last = t;
    now.words.extend(&found.words);
    run.sung.push(now);
    run
}
