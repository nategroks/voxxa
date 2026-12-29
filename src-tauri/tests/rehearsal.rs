//! A rehearsal (`rehearsal::listen`): the loop of a service with nothing behind it that could move a
//! slide. What it learns, what it tells the card, and how it ends. The recogniser, the sound and
//! the clock are the test's own; no microphone is opened. No lyrics here: the words are drawn by a fixed
//! rule. Files are written in a temporary folder only.

use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::{fs, io};
use voxxa_lib::evidence::reader::ReaderConfig;
use voxxa_lib::practice::carry::{self, recall};
use voxxa_lib::practice::learn::{today, Learner, Saved};
use voxxa_lib::practice::store::{read, Kind, Run, Store, Sung};
use voxxa_lib::rehearsal::{self, begin, over, Lesson, ASKED, MIC, QUIET};
use voxxa_lib::transcription::{Hypothesis, Recognizer};
use voxxa_lib::{hotkeys, Slide, Song, VadEngine};

#[path = "common/common_words.rs"]
mod common_words;
#[path = "common/made_up.rs"]
mod made_up;
#[path = "common/source.rs"]
mod source;
use common_words::Voice;
use made_up::made_up;

/// Words a slide.
const WORDS: usize = 6;
/// Words that are on no slide.
const TALK: &str = "zzz yyy xxx www";
const MINUTE: u64 = 60_000;

/// Slides of made-up words, no word twice.
fn slides<const N: usize>() -> [String; N] {
    let words = made_up(N * WORDS);
    std::array::from_fn(|n| words[n * WORDS..][..WORDS].join(" "))
}

fn song(title: &str, slides: &[&String]) -> Song {
    let slides = slides.iter().enumerate();
    Song {
        title: title.into(),
        slides: slides
            .map(|(i, text)| Slide::new(i, text.to_string()))
            .collect(),
        sections: Vec::new(),
    }
}

/// Writes what the test has it hear, one window for each piece of sound, and none in silence. The clock
/// goes on while it works, as in a slow pass: it is done at the ms of the rehearsal that the test names.
struct Ears {
    windows: Receiver<(u64, String)>,
    fed: u64,
    moved: Arc<AtomicU64>,
}

impl Recognizer for Ears {
    fn feed(&mut self, sound: &[f32]) -> Vec<Hypothesis> {
        self.fed += sound.len() as u64;
        let (at, text) = self.windows.recv().unwrap();
        self.moved.store(at - self.fed / 16, SeqCst);
        let word = |word: &str| (word.to_string(), at as f32 / 1000.0, 0.9);
        let words = Vec::from_iter(text.split_whitespace().map(word));
        let heard = Hypothesis {
            words,
            end: at as f32 / 1000.0,
            error: None,
        };
        Vec::from_iter((!text.is_empty()).then_some(heard))
    }
    fn bias(&mut self, _: &str) {}
    fn hop(&self) -> Duration {
        Duration::from_secs(1)
    }
}

/// A rehearsal of the test, with its sound still open.
struct Rehearsal {
    run: Arc<rehearsal::Run>,
    windows: Sender<(u64, String)>,
    sound: Sender<Vec<f32>>,
    told: Receiver<(&'static str, Value)>,
    listens: JoinHandle<Saved>,
}

impl Rehearsal {
    fn new(set: &[Song], folder: &Path) -> Rehearsal {
        Rehearsal::with(set, folder, Vec::new(), 0)
    }

    /// `before` was sung on other days. The clock goes on by `idle` ms each time the loop asks for the
    /// time and no sound has come since.
    fn with(set: &[Song], folder: &Path, before: Vec<Run>, idle: u64) -> Rehearsal {
        let run = rehearsal::Run::new(7);
        let (windows, heard) = channel();
        let (sound, rx) = channel();
        let (tell, told) = channel();
        let moved = Arc::new(AtomicU64::new(0));
        let mut ears = Ears {
            windows: heard,
            fed: 0,
            moved: moved.clone(),
        };
        let lesson = Lesson {
            songs: set.to_vec(),
            known: Arc::new(Mutex::new(before)),
            start: json!({ "mode": "rehearsal", "version": "9.9.9", "model": "ggml-small.bin" }),
            folder: folder.to_path_buf(),
        };
        let (began, mut last, mine) = (Instant::now(), None, run.clone());
        let clock = move |samples: u64| {
            if last.replace(samples) == Some(samples) {
                moved.fetch_add(idle, SeqCst);
            }
            began + Duration::from_millis(samples / 16 + moved.load(SeqCst))
        };
        let tell = move |name, event| drop(tell.send((name, event)));
        let listens = thread::spawn(move || {
            let vad = tokio::sync::Mutex::new(VadEngine::new());
            rehearsal::listen(rx, &mine, &vad, &mut ears, clock, lesson, tell)
        });
        Rehearsal {
            run,
            windows,
            sound,
            told,
            listens,
        }
    }

    /// At this ms the recogniser has written these words, or found none.
    fn hears(&self, at: u64, text: &str) {
        self.windows.send((at, text.into())).unwrap();
        // 10 ms of sound.
        self.sound.send(vec![0.0; 160]).unwrap();
    }

    /// Everything that is told until a card is like this one; that card is the last.
    #[track_caller]
    fn until(&self, like: impl Fn(&Value) -> bool) -> Vec<(&'static str, Value)> {
        let mut all = Vec::new();
        loop {
            let told = self.told.recv_timeout(Duration::from_secs(20));
            all.push(told.expect("no such card came in 20 s"));
            let (name, event) = all.last().unwrap();
            if *name == "rehearsal" && like(event) {
                return all;
            }
        }
    }

    /// Waits for the end that comes by itself, with the sound still open.
    #[track_caller]
    fn ended(&self) -> u8 {
        let began = Instant::now();
        while self.run.on.load(SeqCst) {
            assert!(began.elapsed().as_secs() < 20, "it goes on");
            thread::sleep(Duration::from_millis(10));
        }
        self.run.why()
    }

    /// It has worked through all that was heard and goes on: a song of the set that nobody sang before
    /// was the last thing that was sung, and its code has changed.
    #[track_caller]
    fn goes_on_after(&self, at: u64, (song, slide): (usize, &str)) {
        self.hears(at, slide);
        self.until(|card| card["songs"][song] != 1);
        assert_eq!((self.run.on.load(SeqCst), self.run.why()), (true, 0));
    }

    /// The sound ends. Why the rehearsal is over, and whether all of it was saved.
    fn over(self) -> (u8, io::Result<()>) {
        drop(self.sound);
        let saved = self.listens.join().unwrap();
        (self.run.why(), saved.join().unwrap())
    }
}

/// The codes of the songs on each card, each time they change.
fn codes(told: &[(&'static str, Value)]) -> Vec<Value> {
    let cards = told.iter().filter(|(name, _)| *name == "rehearsal");
    let mut codes = Vec::from_iter(cards.map(|(_, card)| card["songs"].clone()));
    codes.dedup();
    codes
}

// What is learned.

#[test]
fn a_song_is_known_when_it_was_sung_and_the_file_says_rehearsal() {
    let [a, b, c, d, e, f, g] = &slides();
    let set = [
        song("One", &[a, b]),
        song("Two", &[c, d]),
        song("Three", &[e, f, g]),
    ];
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::new(&set, folder.path());
    let sung = [a, b, c, d, e, f, g];
    for (at, slide) in (1..).zip(sung) {
        rehearsal.hears(at * 9_000, slide);
    }
    let told = rehearsal.until(|card| card["songs"] == json!([0, 0, 0]));
    let expected = [
        json!([2, 1, 1]),
        json!([0, 1, 1]),
        json!([0, 2, 1]),
        json!([0, 0, 1]),
        json!([0, 0, 2]),
        json!([0, 0, 0]),
    ];
    assert_eq!(codes(&told), expected);
    let (why, saved) = rehearsal.over();
    assert_eq!(why, MIC);
    saved.unwrap();
    let (mut runs, skipped) = read(folder.path(), None);
    assert!(skipped.is_empty());
    runs.sort_by_key(|run| run.sung[0].first);
    let titles = Vec::from_iter(runs.iter().map(|run| run.title.as_str()));
    assert_eq!(titles, ["One", "Two", "Three"]);
    for run in &runs {
        assert_eq!((run.kind, &run.day), (Kind::Rehearsal, &today()));
        assert_eq!(run.by, "9.9.9, ggml-small.bin");
    }
    let times = Vec::from_iter(runs[2].sung.iter().map(|x| (x.slide, x.first)));
    assert_eq!(times, [(0, 45_000), (1, 54_000), (2, 63_000)]);
}

/// Half of the song on another day and the rest today: together it is known.
#[test]
fn what_was_learned_on_other_days_counts() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b, c, d])];
    let sung = |slide| Sung {
        slide,
        words: (0..WORDS).collect(),
        ..Sung::default()
    };
    let before = Run {
        v: 1,
        id: "2027-01-03-1".into(),
        day: "2027-01-03".into(),
        kind: Kind::Service,
        title: "One".into(),
        by: "9.9.9, ggml-small.bin".into(),
        slides: [a, b, c, d].map(String::clone).into(),
        sung: vec![sung(0), sung(1)],
    };
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::with(&set, folder.path(), vec![before], 0);
    rehearsal.hears(1_000, TALK);
    rehearsal.hears(9_000, c);
    let told = rehearsal.until(|card| card["songs"] == json!([0]));
    assert_eq!(codes(&told), [json!([2]), json!([0])]);
}

/// Slides are switched off in the slides app. A song that is known from another day is not asked for
/// again, nor one of which nothing is on. What was rehearsed with a slide off counts when it is on again.
#[test]
fn nothing_is_asked_for_because_a_slide_is_off() {
    let [a, b, c, d, e, f, g, h] = &slides();
    let whole = [
        song("Known", &[a, b, c, d]),
        song("Off", &[e]),
        song("New", &[f, g, h]),
    ];
    let mut set = whole.clone();
    for (song, slide) in [(0, 0), (1, 0), (2, 1)] {
        set[song].slides[slide].kind = Some("off".into());
    }
    let before = tempfile::tempdir().unwrap();
    let service = json!({ "mode": "gui" });
    let store = Store::new(before.path().into());
    let mut learner = Learner::new(&whole, &service, "2027-01-03", store).unwrap();
    for (at, slide) in (1..).zip([a, b, c]) {
        learner.window(at * 9_000, slide);
    }
    learner.end().unwrap();
    let before = read(before.path(), None).0;
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::with(&set, folder.path(), before.clone(), 0);
    for (at, words) in (1..).zip([TALK, f, h]) {
        rehearsal.hears(at * 9_000, words);
    }
    let told = rehearsal.until(|card| card["songs"] == json!([0, 0, 0]));
    let expected = [json!([0, 0, 1]), json!([0, 0, 2]), json!([0, 0, 0])];
    assert_eq!(codes(&told), expected);
    rehearsal.over().1.unwrap();
    // On Sunday all of them are on: only what nobody ever sang is missing.
    let runs = [before, read(folder.path(), None).0].concat();
    assert_eq!(carry::knows(&runs, &set), [0, 0, 0]);
    assert_eq!(carry::knows(&runs, &whole), [0, 1, 2]);
}

/// The band breaks off after the second slide and begins again with the fourth. In a service that is the
/// way of the song.
#[test]
fn where_the_band_stops_and_starts_again_is_no_step() {
    let [a, b, c, d, e] = &slides();
    let set = [song("One", &[a, b, c, d, e])];
    let windows = [(5_000, a), (14_000, b), (34_000, d), (43_000, e)];
    // What the memory expects after the first slide, and after the second.
    let expected = |folder: &Path| {
        let mut order = recall(&read(folder, None).0, &set).remove(0);
        [0, 1].map(|slide| order.next(slide, None, &ReaderConfig::default()).0)
    };
    let [rehearsed, sunday] = [(); 2].map(|_| tempfile::tempdir().unwrap());
    let rehearsal = Rehearsal::new(&set, rehearsed.path());
    let service = json!({ "mode": "gui" });
    let store = Store::new(sunday.path().into());
    let mut service = Learner::new(&set, &service, &today(), store).unwrap();
    for (at, slide) in windows {
        rehearsal.hears(at, slide);
        service.window(at, slide);
    }
    rehearsal.over().1.unwrap();
    service.end().unwrap();
    assert_eq!(expected(rehearsed.path()), [vec![1], vec![]]);
    assert_eq!(expected(sunday.path()), [vec![1], vec![3]]);
}

/// How well the songs are known is asked after each window in which they sing, on the thread that also
/// saves them. A memory of many songs must not hold it back: the check that follows the last song would
/// not find that one in the folder yet.
#[test]
fn a_large_memory_does_not_hold_back_the_learner() {
    let all: [String; 15] = slides();
    let songs = Vec::from_iter(all.chunks(3).map(Vec::from_iter));
    let set = Vec::from_iter(songs.iter().map(|slides| song("Today", slides)));
    let mut voice = Voice::new(32);
    let other = |voice: &mut Voice| Vec::from_iter(voice.song(10).iter().map(|x| x.join(" ")));
    let run = |(n, slides)| Run {
        v: 1,
        id: format!("2027-01-03-{n}"),
        day: "2027-01-03".into(),
        kind: Kind::Service,
        title: "Another day".into(),
        by: "9.9.9, ggml-small.bin".into(),
        slides,
        sung: vec![Sung::default()],
    };
    let before = (0..150).map(|_| other(&mut voice)).enumerate().map(run);
    let before = Vec::from_iter(before);
    let began = Instant::now();
    carry::knows(&before, &set);
    let once = began.elapsed();
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::with(&set, folder.path(), before, 0);
    let began = Instant::now();
    for (window, slide) in (1..=60).zip(all.iter().cycle()) {
        rehearsal.hears(window * 1_000, slide);
    }
    rehearsal.over().1.unwrap();
    let took = began.elapsed();
    println!("the memory once: {once:?}, 60 windows: {took:?}");
    assert!(took < 20 * once, "{took:?}, and once is {once:?}");
}

// What it tells.

#[test]
fn the_window_gets_two_kinds_of_events_and_no_word() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b]), song("Two", &[c, d])];
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::new(&set, folder.path());
    for (at, text) in (1..).zip([TALK, a, b, "", c, TALK, d]) {
        rehearsal.hears(at * 9_000, text);
    }
    let mut told = rehearsal.until(|card| card["songs"] == json!([0, 0]));
    // Six windows with words so far. No tick comes while the loop is behind the sound, and one as soon
    // as it has caught up.
    told.extend(rehearsal.until(|_| true));
    let (mut cards, mut levels) = (0, 0);
    for (name, event) in &told {
        let fields = event.as_object().unwrap();
        let names = Vec::from_iter(fields.keys().map(String::as_str));
        match *name {
            "rehearsal" => {
                assert_eq!(names, ["end", "n", "saved", "silent", "singing", "songs"]);
                assert_eq!((&event["end"], &event["n"]), (&json!(0), &json!(7)));
                assert!(["saved", "silent", "singing"].map(|x| event[x].is_boolean()) == [true; 3]);
                let songs = event["songs"].as_array().unwrap();
                assert!(songs.len() == 2 && songs.iter().all(Value::is_u64));
                cards += 1;
            }
            "rehearsal-level" => {
                assert_eq!(names, ["peak", "rms"]);
                assert!(fields.values().all(Value::is_number));
                levels += 1;
            }
            other => panic!("{other}"),
        }
    }
    assert!(cards > 6 && levels > 3, "{cards} cards, {levels} levels");
}

/// `silent` after 60 s without a word, `singing` until 10 s after a slide of the set.
#[test]
fn it_tells_whether_anybody_sings() {
    let [a, b] = &slides();
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::new(&[song("One", &[a, b])], folder.path());
    let expected = [
        // The ms, what is heard; silent, singing. A tick comes every 200 ms.
        (5_000, "", false, false),
        (59_800, "", false, false),
        (60_000, "", true, false),
        (61_000, TALK, false, false),
        (120_800, "", false, false),
        (121_000, "", true, false),
        (130_000, a, false, true),
        (139_800, TALK, false, true),
        (140_000, "", false, false),
    ];
    for (at, text, silent, singing) in expected {
        rehearsal.hears(at, text);
        // One card for the words, and one for the time that went on.
        for _ in 0..1 + usize::from(!text.is_empty()) {
            let card = rehearsal.until(|_| true).pop().unwrap().1;
            let told = (&card["silent"], &card["singing"]);
            assert_eq!(told, (&json!(silent), &json!(singing)), "at {at} ms");
        }
    }
}

/// A file stands where the folder should be, as when the disk is full: the card says so while they sing
/// on, and so does the end.
#[test]
fn it_tells_when_a_song_could_not_be_saved() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b]), song("Two", &[c, d])];
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("practice");
    fs::write(&folder, "").unwrap();
    let rehearsal = Rehearsal::new(&set, &folder);
    for (at, slide) in (1..).zip([a, b, c]) {
        rehearsal.hears(at * 9_000, slide);
    }
    let told = rehearsal.until(|card| card["saved"] == false);
    let card = &told.last().unwrap().1;
    assert_eq!(
        card["songs"],
        json!([0, 2]),
        "with the first slide of the second song"
    );
    assert!(rehearsal.run.on.load(SeqCst), "it goes on");
    assert!(rehearsal.over().1.is_err());
}

// How it ends.

#[test]
fn after_20_minutes_without_a_song_of_the_set_it_ends_by_itself() {
    let [a, b] = &slides();
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::new(&[song("One", &[a, b])], folder.path());
    for minute in 1..=21 {
        rehearsal.hears(minute * MINUTE, TALK);
    }
    assert_eq!(rehearsal.ended(), QUIET);
    // The sound that ends after it does not change why.
    let (why, saved) = rehearsal.over();
    assert_eq!(why, QUIET);
    saved.unwrap();
}

#[test]
fn a_song_of_the_set_begins_the_20_minutes_again() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b]), song("Two", &[c, d])];
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::new(&set, folder.path());
    for minute in 1..=34 {
        rehearsal.hears(minute * MINUTE, if minute == 15 { a } else { TALK });
    }
    rehearsal.goes_on_after(35 * MINUTE - 1, (1, c));
    assert_eq!(rehearsal.over().0, MIC);
}

/// A microphone that was unplugged: the sound stops and its channel stays open.
#[test]
fn five_seconds_without_any_sound_end_it() {
    let [a, b] = &slides();
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::with(&[song("One", &[a, b])], folder.path(), Vec::new(), 200);
    assert_eq!(rehearsal.ended(), MIC);
    let told = rehearsal.told.iter();
    assert_eq!(told.filter(|(name, _)| *name == "rehearsal").count(), 25);
}

/// On a slow PC a pass takes 6 s, and the sound of that time waits behind it.
#[test]
fn a_slow_pass_is_not_a_lost_microphone() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b]), song("Two", &[c, d])];
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::new(&set, folder.path());
    for pass in 1..=30 {
        rehearsal.hears(pass * 6_000, TALK);
    }
    rehearsal.goes_on_after(186_000, (1, c));
}

/// The recogniser crashes: nobody hears any more, as when the sound is gone. Whoever called comes back and
/// can close the microphone, and what was heard before is saved.
#[test]
fn a_crash_ends_it_like_a_lost_microphone() {
    let [a, b] = &slides();
    let folder = tempfile::tempdir().unwrap();
    let rehearsal = Rehearsal::new(&[song("One", &[a, b])], folder.path());
    rehearsal.goes_on_after(1_000, (0, a));
    let Rehearsal {
        run,
        windows,
        sound,
        listens,
        ..
    } = rehearsal;
    // The test's recogniser panics when it has nothing more to write.
    drop(windows);
    sound.send(vec![0.0; 160]).unwrap();
    let saved = listens.join().expect("the crash went through");
    saved.join().unwrap().unwrap();
    assert_eq!((run.on.load(SeqCst), run.why()), (false, MIC));
    assert_eq!(read(folder.path(), None).0.len(), 1);
}

#[test]
fn it_ends_when_the_sound_is_gone_and_the_first_reason_counts() {
    let [a, b] = &slides();
    let set = [song("One", &[a, b])];
    let folder = tempfile::tempdir().unwrap();
    let lost = Rehearsal::new(&set, folder.path());
    lost.hears(1_000, a);
    assert_eq!(lost.over().0, MIC);
    // A person ends it. The sound is still there, and nobody has to close it first.
    let Rehearsal {
        run,
        sound,
        listens,
        ..
    } = Rehearsal::new(&set, folder.path());
    assert_eq!((run.on.load(SeqCst), run.why()), (true, 0));
    run.end(ASKED);
    listens.join().unwrap().join().unwrap().unwrap();
    drop(sound);
    run.end(QUIET);
    assert_eq!((run.on.load(SeqCst), run.why()), (false, ASKED));
}

// Who waits for whom. One rehearsal runs in a process, and the mark on the keys is one too, so these
// tests go one after the other.

static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Long enough for whoever waits to look again.
async fn a_look() {
    tokio::time::sleep(Duration::from_millis(200)).await;
}

/// Whether it goes on, and why not.
fn state(held: &rehearsal::Held) -> (bool, u8) {
    (held.run.on.load(SeqCst), held.run.why())
}

#[tokio::test]
async fn a_check_waits_until_the_rehearsal_has_given_everything_back() {
    let _one = ONE.lock().await;
    let nobody = tokio::time::timeout(Duration::from_millis(20), over());
    nobody.await.expect("none runs: back at once");
    let held = begin(1).await;
    assert_eq!(state(&held), (true, 0));
    let check = tokio::spawn(over());
    a_look().await;
    assert_eq!(state(&held), (false, ASKED));
    assert!(!check.is_finished(), "its last pass still runs");
    // It does not wait for one that is asked for since, and does not end it.
    let next = tokio::spawn(begin(2));
    a_look().await;
    assert!(!next.is_finished(), "one at a time");
    drop(held);
    check.await.unwrap();
    assert_eq!(state(&next.await.unwrap()), (true, 0));
}

/// The one before is in its last pass when the next is asked for. Who ends that one now, by "Done" or
/// STOP, must not find it listening a moment later with no card on the screen.
#[tokio::test]
async fn a_stop_ends_a_rehearsal_that_still_waits_for_the_one_before() {
    let _one = ONE.lock().await;
    for stopped in [false, true] {
        let before = begin(1).await;
        let next = tokio::spawn(begin(2));
        a_look().await;
        assert_eq!(state(&before), (false, ASKED), "the next one ends it");
        assert!(!next.is_finished(), "and waits for it");
        if stopped {
            rehearsal::stop();
        }
        drop(before);
        let expected = [(true, 0), (false, ASKED)][usize::from(stopped)];
        assert_eq!(state(&next.await.unwrap()), expected);
    }
}

/// It is ended while it still starts: whatever it waited for comes too late.
#[tokio::test]
async fn what_a_start_waited_for_does_not_count_once_it_was_ended() {
    let run = rehearsal::Run::new(1);
    assert_eq!(run.wait(async { "the folder" }).await, Ok("the folder"));
    let ended = run.wait(async { run.end(ASKED) }).await;
    assert!(ended.is_err());
    assert!(run.wait(async {}).await.is_err());
}

/// A folder on a PC that is off, or a model that is at work: a start may stand in one wait for seconds.
/// Who ends it then, as a check does, does not wait for that too.
#[tokio::test]
async fn a_start_that_was_ended_gives_its_place_back_at_once() {
    let _one = ONE.lock().await;
    let held = begin(1).await;
    let start = tokio::spawn(async move {
        let waited = held.run.wait(std::future::pending::<()>()).await;
        drop(held);
        waited
    });
    a_look().await;
    assert!(!start.is_finished());
    let check = tokio::time::timeout(Duration::from_secs(2), over());
    check.await.expect("it still waits");
    assert!(start.await.unwrap().is_err());
    // Ended just before it begins to wait.
    let run = rehearsal::Run::new(2);
    run.end(ASKED);
    let late = run.wait(std::future::pending::<()>());
    let late = tokio::time::timeout(Duration::from_secs(2), late).await;
    assert!(late.expect("it waits all the same").is_err());
}

/// "Done", and whatever closes the card.
#[tokio::test]
async fn done_ends_the_rehearsal() {
    let _one = ONE.lock().await;
    let held = begin(1).await;
    rehearsal::end_rehearsal().await;
    assert_eq!(state(&held), (false, ASKED));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_keys_stay_bound_for_the_whole_rehearsal_and_go_before_the_next_check() {
    let _one = ONE.lock().await;
    let released = || {
        let mut ran = false;
        hotkeys::release(|| ran = true);
        ran
    };
    let mut held = begin(1).await;
    let [unbound, checks] = [(); 2].map(|_| Arc::new(AtomicBool::new(false)));
    let (seen, early) = (unbound.clone(), checks.clone());
    let unbind = move || {
        thread::sleep(Duration::from_millis(200));
        assert!(
            !early.load(SeqCst),
            "a check that binds them now loses them"
        );
        hotkeys::release(|| seen.store(true, SeqCst));
    };
    held.keys = Some((hotkeys::hold(|| ()), Box::new(unbind)));
    assert!(!released(), "the check page closes: the keys stay");
    let check = tokio::spawn(async move {
        over().await;
        checks.store(true, SeqCst);
    });
    a_look().await;
    drop(held);
    assert!(unbound.load(SeqCst) && released());
    check.await.unwrap();
    // A rehearsal that is refused before it took the keys leaves those of a service alone.
    let held = begin(2).await;
    let service = hotkeys::hold(|| ());
    drop(held);
    assert!(!released(), "the service's");
    drop(service);
}

// What only a command does. No test can call one: it needs the whole app.

/// Where each piece of code stands in a source; each must be there.
#[track_caller]
fn places<const N: usize>(source: &str, pieces: [&str; N]) -> [usize; N] {
    pieces.map(|piece| source.find(piece).unwrap_or_else(|| panic!("no {piece}")))
}

#[test]
fn a_rehearsal_starts_in_an_order_that_no_check_and_no_service_can_slip_into() {
    let source = source::code(include_str!("../src/rehearsal.rs"));
    let start = source::function(&source, "start_rehearsal");
    let order = [
        "free()?;",
        "begin(n).await",
        "gate.changing()",
        "hotkeys::keep(",
        "idle.clone().lock_owned()",
        "transcription::arm(",
        "store::this_pc()",
        "carry::known(",
        "state.audio.lock()",
        "audio.start()",
        "drop((audio, changing))",
        "spawn_blocking(",
        "listen(",
        ".stop()",
        ".reset()",
        "drop(idle)",
        "drop(held)",
        ".join()",
    ];
    let places = places(start, order);
    assert!(places.is_sorted(), "{places:?}");
    // Refused in a service before anything waits, and once more when it had to wait for a start.
    assert!(start.contains("let free = || (!sessions.is_running())"));
    assert!(places[0] < start.find(".await").unwrap());
    let waits = &start[places[2]..places[9]];
    assert!(waits.contains("free()?;"));
    // Each wait looks whether the rehearsal was ended meanwhile.
    let ended = "run.wait(state.readiness.gate.changing())";
    assert!(start.contains(ended) && waits.matches(".await").count() == 5);
    assert_eq!(start.matches("run.wait(").count(), 5);
    assert_eq!(source.matches("audio.start()").count(), 1);
    // Whoever holds a second one is taken for a learner at work, and half of the time goes by.
    let reads = &start[..places[8]];
    assert!(reads.contains("&sessions.learned") && !reads.contains("learned.clone()"));
}

/// The card's own way to the service: the rehearsal gives its keys back, the check takes ten seconds and
/// more, and voxxa starts by itself after it. A pedal that says STOP is heard all the way.
#[test]
fn the_pedal_is_heard_from_the_rehearsal_to_the_start() {
    let gui = source::code(include_str!("../src/readiness/gui.rs"));
    let check = source::function(&gui, "check_ready");
    let order = [
        "crate::rehearsal::over()",
        "hotkeys::bind(&app);",
        ".timed(gathering)",
    ];
    let places = places(check, order);
    assert!(places.is_sorted(), "{places:?}");
}

/// Off closes the microphone, whoever listens. The rehearsal is ended first: it would take the silence for
/// a cable that came out, or open the microphone after the Off.
#[test]
fn an_off_ends_a_rehearsal_before_it_closes_the_microphone() {
    let commands = source::code(include_str!("../src/commands/mod.rs"));
    let off = source::function(&commands, "stop_listening");
    let places = places(off, ["crate::rehearsal::stop();", ".await"]);
    assert!(places.is_sorted(), "{places:?}");
}

#[test]
fn a_check_ends_a_rehearsal_first_and_so_does_every_stop_but_a_hand_move() {
    let gui = source::code(include_str!("../src/readiness/gui.rs"));
    let check = source::function(&gui, "check_ready");
    assert!(check.contains("checking_after(crate::rehearsal::over()).await?"));
    assert!(!check.contains("checking("));
    let manual = source::code(include_str!("../src/position/manual.rs"));
    let follow = source::function(&manual, "follow");
    let stop = "if op == 3 && by != ManualBy::Moved {\n        crate::rehearsal::stop();";
    let [stop, first] = places(&follow.replace("\r\n", "\n"), [stop, ".await"]);
    assert!(
        stop < first,
        "the lock it waits for can be held for seconds"
    );
    let lib = source::code(include_str!("../src/lib.rs"));
    places(
        &lib,
        ["rehearsal::start_rehearsal,", "rehearsal::end_rehearsal,"],
    );
}

/// Its last word says whether every song is in a file. And with the window gone nobody could end it.
#[test]
fn a_rehearsal_ends_with_its_window_and_tells_whether_its_songs_are_saved() {
    let source = source::code(include_str!("../src/rehearsal.rs"));
    let start = source::function(&source, "start_rehearsal");
    let start = Vec::from_iter(start.split_whitespace()).join(" ");
    let order = [
        "if window.get_webview_window(\"main\").is_none() { stop(); } let _ = window.emit(",
        "json!({ \"n\": n, \"end\": why, \"saved\": saved })",
        "let show = tell.clone();",
        "store::this_pc().map_err(|_| NOWHERE)?",
        "let saved = matches!(saved.join(), Ok(Ok(())));",
        "show(\"rehearsal\", last(run.why(), saved));",
        "Err(why) if why == NOWHERE || run.why() > 0 =>",
        "tell(\"rehearsal\", last(ASKED, why != NOWHERE))",
    ];
    let places = places(&start, order);
    assert!(places.is_sorted(), "{places:?}");
}

// It cannot reach a slide.

/// The decider of a rehearsal has no songs, so it can name no slide, and the file knows nothing that
/// sends one.
#[test]
fn nothing_in_a_rehearsal_can_reach_a_slide() {
    let source = source::code(include_str!("../src/rehearsal.rs"));
    for word in [
        "dispatch",
        "presenter",
        "state.sent",
        "state.conductor",
        "Sent",
    ] {
        assert!(!source.contains(word), "{word}");
    }
    assert_eq!(source.matches("Conductor::new(").count(), 1);
    let listen = source::function(&source, "listen");
    assert!(listen.contains("Conductor::new(Vec::new(), "));
}
