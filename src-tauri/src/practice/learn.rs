//! The learner: which slides were sung, and when. It gets the words the recogniser wrote and nothing
//! else: not the slide on the screen, not a move, not what was expected. So voxxa cannot learn its own
//! mistakes, and a session and its log teach the same.

use super::carry::{Last, GONE};
use super::store::{Kind, Run, Store, Sung, VERSION};
use crate::aligner::evidence::reader::{find, Found, Set};
use crate::session::{heard_by, Session};
use crate::{aligner::Song, listen::Event, readiness::manifest::fnv1a_json, setsource::Slot};
use serde_json::Value;
use std::{collections::BTreeMap, io, mem::take, path::PathBuf, sync::mpsc, thread, time::Instant};
use time::OffsetDateTime;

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
    /// When a slide of the set was heard last, in ms of the session; 0 before the first.
    pub heard: u64,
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
        // Nobody sings the credits, or a slide that is switched off.
        let mut sung = songs.to_vec();
        let slides = sung.iter_mut().flat_map(|song| &mut song.slides);
        (slides.filter(|x| x.kind.is_some())).for_each(|x| x.text.clear());
        Some(Learner {
            store,
            set: Set::new(&sung),
            runs: songs.iter().map(run).collect(),
            now: BTreeMap::new(),
            heard: 0,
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
            (self.now, self.heard) = (now, t);
        }
    }

    /// The runs as they are by now, the song that is being sung too.
    pub fn all(&self) -> Vec<Run> {
        let by_now = |(song, run)| self.now.get(&song).unwrap_or(run).clone();
        self.runs.iter().enumerate().map(by_now).collect()
    }

    /// Whether each song that is over is in a file.
    pub fn saved(&self) -> bool {
        self.store.saved()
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

type Words = mpsc::Sender<(u64, String)>;
/// The learner's thread: an error when a song is in no file.
pub type Saved = thread::JoinHandle<io::Result<()>>;

/// Learn on a thread of its own, so that no move waits for it or for the disk. The learner is made
/// there too. It gets the time and the words of each window, and ends when the sender goes. After each
/// line it is shown to `each`, with that line. What went wrong is in the log by its kind only: the text
/// of an error may name a folder. The thread lets go of `held` when the last song is saved.
pub fn learning(
    learner: impl FnOnce() -> io::Result<Option<Learner>> + Send + 'static,
    held: impl Send + 'static,
    mut each: impl FnMut(&Learner, u64, &str) + Send + 'static,
) -> (Words, Saved) {
    let (heard, windows) = mpsc::channel::<(u64, String)>();
    let learn = move || {
        let _held = held;
        let Some(mut learner) = learner()? else {
            return Ok(());
        };
        for (t, text) in windows {
            learner.window(t, &text);
            each(&learner, t, &text);
        }
        learner.end()
    };
    let told = |e: &io::Error| log::warn!("[PRACTICE] not saved: {}", e.kind());
    (heard, thread::spawn(move || learn().inspect_err(told)))
}

/// The day of a session that begins now, by this PC's clock.
pub fn today() -> String {
    let now = OffsetDateTime::now_utc().to_offset(Session::local_offset());
    now.date().to_string()
}

/// What the app calls with each event of its loop: it learns as `voxxad` does, from the same lines.
/// The session has this `start` line and `began` then. When another set goes in, or a word of it is
/// put right, the learner before saves the open song with its words, and a new one begins.
pub fn live(
    start: Value,
    began: Instant,
    folder: impl Fn() -> Result<PathBuf, String> + Clone + Send + 'static,
    last: Last,
) -> impl FnMut(Instant, &Event, &Slot) {
    let day = today();
    let (mut lines, mut set, mut heard) = (Session::without_file(began), String::new(), None);
    move |now, event, slot| {
        // An edit holds the slot while it writes a file, and no move may wait for that.
        let slot = slot.try_lock();
        let built = (slot.as_deref().ok()).and_then(Option::as_ref);
        if let Some(built) = built.filter(|built| built.fnv1a != set) {
            set = built.fnv1a.clone();
            let (songs, start, day) = (built.songs.clone(), start.clone(), day.clone());
            let folder = folder.clone();
            let learner = move || {
                let folder = folder().map_err(|_| io::ErrorKind::NotFound)?;
                Ok(Learner::new(&songs, &start, &day, Store::new(folder)))
            };
            heard = Some(learning(learner, last.clone(), |_, _, _| {}).0);
        }
        for line in lines.lines(now, event) {
            let _ = (heard.as_ref()).map(|heard| heard.send((line.t, line.window().into())));
        }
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
