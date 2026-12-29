//! The learner (`practice::learn`): which slides were sung and when, from the words the
//! recogniser wrote and from nothing else, in a session and from its log; which song a shared chorus
//! belongs to; what a pause breaks; when a run is saved; and `voxxa-eval learn` from the outside. No
//! lyrics here: the words are drawn by a fixed rule. Files are written in a temporary folder only.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{atomic::AtomicBool, mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use std::{fs, process::Command};
use voxxa_lib::evidence::reader::{Order, ReaderConfig};
use voxxa_lib::listen::{self, Event, Heard, Input};
use voxxa_lib::position::HELD_MSG;
use voxxa_lib::practice::carry::{known, knows, recall, Last};
use voxxa_lib::practice::learn::{learning, live, Learner};
use voxxa_lib::practice::store::{folder, read, Kind, Run, Store, Sung};
use voxxa_lib::session::{self, fingerprint, status, Act, Kind as LineKind, Line, Session};
use voxxa_lib::setsource::{write_set, BuiltSet, Slot};
use voxxa_lib::transcription::{Hypothesis, Recognizer};
use voxxa_lib::{
    gui_sink, init_logger, recent_log, Action, Conductor, Slide, SmartConfig, Song, VadEngine,
};

#[path = "common/common_words.rs"]
mod common_words;
#[path = "common/made_up.rs"]
mod made_up;
use common_words::Voice;
use made_up::made_up;

/// Words a slide.
const WORDS: usize = 6;
const DAY: &str = "2027-01-03";
const LATER: &str = "2027-01-10";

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

/// The first `n` words of a slide, and the words from the `n`th on.
fn opening(slide: &str, n: usize) -> String {
    Vec::from_iter(slide.split(' ').take(n)).join(" ")
}

fn from(slide: &str, n: usize) -> String {
    Vec::from_iter(slide.split(' ').skip(n)).join(" ")
}

/// Windows: the second each ends, and its words.
type Windows = Vec<(u64, String)>;

/// These slides, each heard whole at its second.
fn whole(heard: &[(u64, &String)]) -> Windows {
    (heard.iter())
        .map(|&(at, slide)| (at, slide.clone()))
        .collect()
}

/// The start line of a session with this set, as `voxxad` writes it.
fn started(set: &[Song]) -> Value {
    json!({
        "mode": "device", "version": "9.9.9", "model": "ggml-small.bin", "bias": false,
        "setlist": fingerprint(set),
    })
}

/// A log of these windows. After each comes what voxxa did: a tick, and a move to a slide that is
/// `moved` further than the last.
fn log_of(start: &Value, windows: &Windows, moved: usize) -> String {
    let mut lines = vec![Line::new(0, status("start", Some(start.clone())))];
    for (n, (at, text)) in windows.iter().enumerate() {
        let (t, slide) = (at * 1_000, n * moved);
        let (text, at) = (text.clone(), None);
        lines.push(Line::new(t, LineKind::Window { text, at }));
        lines.push(Line::new(t, LineKind::Tick));
        let act = Act::Goto {
            song: 0,
            slide,
            global: slide,
            title: "Made up".into(),
        };
        lines.extend((moved > 0).then(|| Line::new(t, LineKind::Action(act))));
    }
    lines.iter().map(|line| line.to_json() + "\n").collect()
}

/// A memory in a folder of its own.
struct Memory(tempfile::TempDir);

impl Memory {
    fn new() -> Memory {
        Memory(tempfile::tempdir().unwrap())
    }

    /// What a session on this day teaches that begins with this line.
    fn learner(&self, set: &[Song], start: &Value, day: &str) -> Learner {
        Learner::new(set, start, day, Store::new(self.0.path().into())).unwrap()
    }

    /// Learn from the log of these windows.
    fn learn(&self, set: &[Song], windows: &Windows, day: &str) {
        self.learn_log(set, &log_of(&started(set), windows, 0), day);
    }

    /// As `voxxa-eval learn` does.
    fn learn_log(&self, set: &[Song], log: &str, day: &str) {
        let (start, windows, _) = session::windows(log, set).unwrap();
        let mut learner = self.learner(set, &start, day);
        for (t, text) in windows {
            learner.window(t, &text);
        }
        learner.end().unwrap();
    }

    fn runs(&self) -> Vec<Run> {
        let (runs, skipped) = read(self.0.path(), None);
        assert!(skipped.is_empty(), "{skipped:?}");
        runs
    }

    /// What the files hold, the oldest first.
    fn text(&self) -> String {
        let files = fs::read_dir(self.0.path()).unwrap();
        let mut files = Vec::from_iter(files.map(|file| file.unwrap().path()));
        files.sort();
        (files.iter())
            .map(|file| fs::read_to_string(file).unwrap())
            .collect()
    }

    /// The slides that were sung of the song with this title, one after the other.
    fn way(&self, title: &str) -> Vec<usize> {
        let runs = self.runs();
        let run = runs.iter().find(|run| run.title == title);
        run.map_or(Vec::new(), |run| run.sung.iter().map(|x| x.slide).collect())
    }

    fn order(&self, song: &Song) -> Order {
        recall(&self.runs(), std::slice::from_ref(song)).remove(0)
    }
}

/// What is expected after these slides were shown, the last one now.
fn after(order: &Order, shown: &[usize]) -> (Vec<usize>, bool) {
    let mut order = order.clone();
    let next = |&slide| order.next(slide, None, &ReaderConfig::default());
    shown.iter().map(next).last().unwrap()
}

// Which song.

/// Three songs with one chorus X. The third begins with it.
fn with_one_chorus() -> ([String; 7], [Song; 3]) {
    let all: [String; 7] = slides();
    let [a, b, d, e, f, g, x] = &all;
    let set = [
        song("One", &[a, x, b]),
        song("Two", &[d, x, e]),
        song("Three", &[x, f, g]),
    ];
    (all, set)
}

#[test]
fn songs_with_one_chorus_keep_their_own_steps_in_any_order() {
    let (all, set) = with_one_chorus();
    let [a, b, d, e, f, g, x] = &all;
    let ways: [&[&String]; 3] = [&[a, x, b, x], &[d, x, e], &[x, f, x, g]];
    // Between two songs somebody speaks for a minute.
    let sung = |order: [usize; 3]| {
        let mut windows = Vec::new();
        for (n, song) in order.into_iter().enumerate() {
            let way = ways[song].iter().enumerate();
            windows.extend(way.map(|(i, &slide)| (100 * n as u64 + 9 * i as u64, slide.clone())));
        }
        windows
    };
    let known = [[0, 1, 2], [2, 0, 1]].map(|order| {
        let memory = Memory::new();
        let set = order.map(|song| set[song].clone());
        memory.learn(&set, &sung(order), DAY);
        assert_eq!(memory.runs().len(), 3);
        assert_eq!(memory.way("One"), [0, 1, 2, 1]);
        assert_eq!(memory.way("Two"), [0, 1, 2]);
        assert_eq!(memory.way("Three"), [0, 1, 0, 2]);
        with_one_chorus().1.map(|song| memory.order(&song))
    });
    assert_eq!(format!("{:?}", known[0]), format!("{:?}", known[1]));
    let [one, two, three] = &known[0];
    assert_eq!(after(one, &[0, 1]), (vec![2], false));
    assert_eq!(after(two, &[0, 1]), (vec![2], false));
    assert_eq!(after(three, &[0]), (vec![1, 2], false));
}

#[test]
fn on_equal_words_the_song_being_sung_goes_on() {
    let (all, set) = with_one_chorus();
    let [_, _, d, e, f, _, x] = &all;
    let memory = Memory::new();
    // The second song and its chorus, though the first song has it too; then the third begins at
    // once: nobody can tell whose chorus the last one is.
    let windows = whole(&[(0, d), (9, x), (18, e), (27, x), (36, f), (45, x)]);
    memory.learn(&set, &windows, DAY);
    assert!(memory.way("One").is_empty());
    assert_eq!(memory.way("Two"), [0, 1, 2, 1]);
    assert_eq!(memory.way("Three"), [1, 0]);
}

#[test]
fn a_chorus_that_no_own_slide_follows_goes_to_the_first_song_that_has_it() {
    let (all, set) = with_one_chorus();
    let ([a, x], memory) = ([&all[0], &all[6]], Memory::new());
    let other = song("Other", &[a]);
    let set = [&[other][..], &set[1..]].concat();
    // The session ends on it, or a song comes that does not have it.
    memory.learn(&set, &whole(&[(0, x)]), DAY);
    memory.learn(&set, &whole(&[(0, x), (9, a)]), LATER);
    let runs = memory.runs();
    let told = |run: &Run| (run.day.clone(), run.title.clone(), run.sung.len());
    let told = Vec::from_iter(runs.iter().map(told));
    assert_eq!(told.len(), 3);
    for run in [(DAY, "Two", 1), (LATER, "Two", 1), (LATER, "Other", 1)] {
        assert!(told.contains(&(run.0.into(), run.1.into(), run.2)));
    }
}

/// A few words of another song in between do not end a song, and a song that comes back goes on.
#[test]
fn a_song_keeps_its_order_across_a_window_of_another() {
    let [a, b, c, d, e] = &slides();
    let set = [song("One", &[a, b, c]), song("Two", &[d, e])];
    let memory = Memory::new();
    let windows = whole(&[(0, a), (5, d), (9, b), (18, c)]);
    memory.learn(&set, &windows, DAY);
    assert_eq!(memory.way("One"), [0, 1, 2]);
    assert_eq!(memory.runs().len(), 2);
}

#[test]
fn a_song_that_stands_twice_in_the_set_is_one() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b, c, d]), song("Again", &[a, c, b, d])];
    let memory = Memory::new();
    let first = [(0, a), (9, b), (18, c), (27, d)];
    let second = [(100, a), (109, c), (118, b), (127, d)];
    let windows = whole(&[first, second].concat());
    memory.learn(&set, &windows, DAY);
    assert_eq!(memory.runs().len(), 1);
    assert_eq!(memory.way("One"), [0, 1, 2, 3, 0, 2, 1, 3]);
    // Both know both ways.
    for (order, way) in [(&set[0], [0, 2, 1, 3]), (&set[1], [0, 1, 2, 3])] {
        let order = memory.order(order);
        assert_eq!(after(&order, &way[..2]).0, [way[2]]);
        assert_eq!(after(&order, &way[..3]).0, [way[3]]);
    }
}

// Which slide.

#[test]
fn a_slide_is_sung_with_three_of_its_words_and_a_point_ahead() {
    let [a, b, c, d] = &slides();
    // The slides 1 and 2 begin with the same four words.
    let c = &format!("{} {}", opening(b, 4), opening(c, 2));
    let set = [song("One", &[a, b, c, d])];
    let way = |second: String| {
        let memory = Memory::new();
        memory.learn(&set, &vec![(0, a.clone()), (9, second)], DAY);
        memory.way("One")
    };
    assert_eq!(way(opening(d, 2)), [0]);
    assert_eq!(way(opening(d, 3)), [0, 3]);
    // Nobody knows which one is sung before they part: level, then 5 against 4.
    assert_eq!(way(opening(b, 4)), [0]);
    assert_eq!(way(opening(b, 5)), [0, 1]);
    // One word was left out: 4.5 against 4.
    assert_eq!(way(format!("{} {}", opening(b, 4), from(b, 5))), [0]);
}

/// Three words of a slide are often said in a sermon, or sung in another song. So a song begins with
/// as many as the reader asks for before it shows one: six, or four at the opening of a slide.
#[test]
fn a_song_begins_with_six_words_or_with_the_first_four_of_a_slide() {
    let [a, b, c, d] = &slides();
    let long = &format!("{c} {d}");
    let set = [song("One", &[a, b]), song("Two", &[long])];
    let middle = |n: usize| opening(&from(long, 4), n);
    for sung_before in [None, Some((0, a.clone()))] {
        let began = |words: String| {
            let memory = Memory::new();
            let windows = Vec::from_iter(sung_before.clone().into_iter().chain([(5, words)]));
            memory.learn(&set, &windows, DAY);
            memory.way("Two") == [0]
        };
        assert!(!began(middle(5)) && began(middle(6)));
        assert!(!began(opening(long, 3)) && began(opening(long, 4)));
    }
}

#[test]
fn a_slide_sung_again_counts_after_four_seconds_and_from_its_opening() {
    let [a, b, c] = &slides();
    let set = [song("One", &[a, b, c])];
    let way = |waited: u64, words: String| {
        let memory = Memory::new();
        let mut learner = memory.learner(&set, &started(&set), DAY);
        for (t, text) in [(0, a), (10_000, b), (10_000 + waited, &words), (20_000, c)] {
            learner.window(t, text);
        }
        learner.end().unwrap();
        memory.way("One")
    };
    assert_eq!(way(4_000, b.clone()), [0, 1, 2]);
    assert_eq!(way(4_001, b.clone()), [0, 1, 1, 2]);
    assert_eq!(way(4_001, from(b, 2)), [0, 1, 2]);
}

#[test]
fn of_a_chorus_that_is_printed_twice_it_is_the_copy_that_comes_next() {
    let [a, x, c] = &slides();
    let set = [song("One", &[a, x, c, x])];
    let memory = Memory::new();
    let windows = whole(&[(0, a), (9, x), (18, c), (27, x), (36, a), (45, x)]);
    memory.learn(&set, &windows, DAY);
    assert_eq!(memory.way("One"), [0, 1, 2, 3, 0, 1]);
}

#[test]
fn a_line_tells_when_each_slide_was_heard_and_which_of_its_words() {
    let [a, b] = &slides();
    let set = [song("One", &[a, b])];
    let memory = Memory::new();
    // The window slides over the first slide and on to the second; its fifth word was not heard.
    let heard = format!("{} {}", opening(a, 4), from(a, 5));
    let windows = vec![
        (2, opening(a, 4)),
        (4, heard),
        (6, format!("{} {}", from(a, 4), opening(b, 3))),
        (8, b.clone()),
    ];
    memory.learn(&set, &windows, DAY);
    let [run] = &memory.runs()[..] else {
        panic!("one run")
    };
    let sung = |slide, first, last, words: &[usize]| Sung {
        slide,
        first,
        last,
        words: words.iter().copied().collect(),
    };
    let first = sung(0, 2_000, 4_000, &[0, 1, 2, 3, 5]);
    let second = sung(1, 6_000, 8_000, &[0, 1, 2, 3, 4, 5]);
    assert_eq!(run.sung, [first, second]);
    assert_eq!((run.day.as_str(), run.kind), (DAY, Kind::Service));
    assert_eq!(run.title, "One");
    assert_eq!(run.by, "9.9.9, ggml-small.bin");
    assert_eq!(run.slides, [a.clone(), b.clone()]);
}

#[test]
fn credits_and_slides_that_are_off_are_not_sung() {
    for kind in ["credit", "off"] {
        let [a, b, other] = &slides();
        let mut set = [song("One", &[a, b, other])];
        set[0].slides[2].kind = Some(kind.into());
        let memory = Memory::new();
        let windows = whole(&[(0, a), (9, b), (18, other)]);
        memory.learn(&set, &windows, DAY);
        assert_eq!(memory.way("One"), [0, 1]);
        assert_eq!(memory.runs()[0].slides.len(), 3, "the words are kept");
    }
}

/// Talk, a prayer, a song that is not in the set: nothing of it is kept, and no word of it stands in
/// the file when it was heard beside a slide.
#[test]
fn only_words_of_the_songs_are_kept() {
    let [a, b, talk] = &slides();
    let set = [song("One", &[a, b])];
    let memory = Memory::new();
    memory.learn(&set, &whole(&[(0, talk), (9, talk)]), DAY);
    assert_eq!(files(memory.0.path()).len(), 0);
    let windows = vec![(0, format!("{} {a}", from(talk, 3))), (9, b.clone())];
    memory.learn(&set, &windows, DAY);
    assert_eq!(memory.way("One"), [0, 1]);
    let text = memory.text();
    assert!(!talk.split(' ').any(|word| text.contains(word)));
}

// Pauses.

#[test]
fn a_pause_of_a_minute_gives_one_run_and_no_step_across_it() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b, c, d])];
    let memory = Memory::new();
    let windows = whole(&[(0, a), (9, b), (69, d), (78, c)]);
    memory.learn(&set, &windows, DAY);
    assert_eq!(memory.runs().len(), 1);
    assert_eq!(memory.way("One"), [0, 1, 3, 2]);
    let order = memory.order(&set[0]);
    assert_eq!(after(&order, &[0]), (vec![1], false));
    assert_eq!(after(&order, &[0, 1]), (vec![], false));
    assert_eq!(after(&order, &[3]), (vec![2], false));
    // The run was saved in the pause, and then again, whole.
    let text = memory.text();
    let ids = text
        .lines()
        .map(|line| serde_json::from_str::<Run>(line).unwrap().id);
    let ids = Vec::from_iter(ids);
    assert_eq!((ids.len(), &ids[0]), (2, &ids[1]));
}

/// It went on in the middle of the slide before the pause, so the time of the pause must be there.
#[test]
fn a_slide_that_goes_on_after_a_minute_comes_up_anew() {
    let [a, b, more, c] = &slides();
    let b = &format!("{b} {more}");
    let set = [song("One", &[a, b, c])];
    let memory = Memory::new();
    let windows = vec![
        (0, a.clone()),
        (9, b.clone()),
        (69, from(b, 4)),
        (75, c.clone()),
    ];
    memory.learn(&set, &windows, DAY);
    assert_eq!(memory.way("One"), [0, 1, 1, 2]);
}

#[test]
fn a_restart_from_the_chorus_is_a_step_in_a_service_and_none_in_a_rehearsal() {
    let [a, chorus, bridge] = &slides();
    let set = [song("One", &[a, chorus, bridge])];
    let next = |mode: &str| {
        let (memory, mut start) = (Memory::new(), started(&set));
        start["mode"] = json!(mode);
        let windows = whole(&[
            (0, a),
            (9, chorus),
            (18, bridge),
            (26, chorus),
            (35, bridge),
        ]);
        memory.learn_log(&set, &log_of(&start, &windows, 0), DAY);
        after(&memory.order(&set[0]), &[2]).0
    };
    assert_eq!(next("device"), [1]);
    assert!(next("rehearsal").is_empty());
}

// Days, copies, hints.

#[test]
fn a_step_is_sure_on_the_second_day() {
    let [a, b, c] = &slides();
    let set = [song("One", &[a, b, c])];
    let memory = Memory::new();
    let sung = |from: u64| whole(&[(from, a), (from + 9, c)]);
    let sure = || after(&memory.order(&set[0]), &[0]);
    memory.learn(&set, &sung(0), DAY);
    // A second service on the same day.
    memory.learn(&set, &sung(1), DAY);
    assert_eq!((memory.runs().len(), sure()), (2, (vec![2], false)));
    memory.learn(&set, &sung(0), LATER);
    assert_eq!((memory.runs().len(), sure()), (3, (vec![2], true)));
}

#[test]
fn a_log_that_is_learned_twice_counts_once() {
    let [a, b] = &slides();
    let set = [song("One", &[a, b])];
    let memory = Memory::new();
    let windows = whole(&[(0, a), (9, b)]);
    memory.learn(&set, &windows, DAY);
    let (runs, first) = (memory.runs(), memory.text());
    memory.learn(&set, &windows, DAY);
    assert_eq!((memory.runs(), runs.len()), (runs, 1));
    assert_eq!(
        memory.text(),
        first.repeat(2),
        "nothing that was there changed"
    );
}

/// The log ends before the song did, as after a power cut, or somebody learns from it during the
/// service: the longer run stays, whichever of the two files is the younger.
#[test]
fn a_log_that_lacks_the_end_of_a_song_takes_nothing_away() {
    let [a, b, c, d, e] = &slides();
    let set = [song("One", &[a, b, c, d, e])];
    let all = whole(&[(0, a), (9, b), (18, c), (27, d), (36, e)]);
    for order in [[5, 3], [3, 5]] {
        let memory = Memory::new();
        for heard in order {
            memory.learn(&set, &all[..heard].to_vec(), DAY);
        }
        assert_eq!(memory.runs().len(), 1);
        assert_eq!(memory.way("One"), [0, 1, 2, 3, 4]);
        assert_eq!(after(&memory.order(&set[0]), &[2]).0, [3]);
    }
}

/// The learner asks for three right words, so a slide of two is never heard, however often it is
/// sung. The step across it is no proof that it was left out.
#[test]
fn a_step_across_a_slide_of_two_words_is_never_sure() {
    let [a, b, c, d] = &slides();
    let short = &opening(b, 2);
    let set = [song("One", &[a, short, c, d])];
    let memory = Memory::new();
    for day in [DAY, LATER] {
        memory.learn(&set, &whole(&[(0, a), (5, short), (9, c), (18, d)]), day);
    }
    assert_eq!(memory.way("One"), [0, 2, 3]);
    let order = memory.order(&set[0]);
    let next = |shown| {
        let mut order = order.clone();
        order.next(shown, Some(shown + 1), &ReaderConfig::default())
    };
    // The next in print comes first, as without the memory.
    assert_eq!(next(0), (vec![1, 2], false));
    assert_eq!(next(2), (vec![3], true));
}

#[test]
fn other_moves_change_nothing_that_is_learned() {
    let [a, b, c] = &slides();
    let set = [song("One", &[a, b, c])];
    let windows = whole(&[(0, a), (9, c), (18, b)]);
    let [still, one, two] = [0, 1, 2].map(|moved| {
        let (memory, log) = (Memory::new(), log_of(&started(&set), &windows, moved));
        memory.learn_log(&set, &log, DAY);
        memory.text()
    });
    assert!(!still.is_empty() && still == one && one == two);
}

#[test]
fn a_session_with_a_hint_teaches_nothing() {
    let [a, b] = &slides();
    let set = [song("One", &[a, b])];
    let mut start = started(&set);
    let learner = |start: &Value| Learner::new(&set, start, DAY, Store::default());
    assert!(learner(&start).is_some());
    start["bias"] = json!(true);
    assert!(learner(&start).is_none());
}

// Saving, while the session runs.

#[test]
fn a_session_and_its_log_teach_the_same() {
    let (all, set) = with_one_chorus();
    let [a, b, d, e, f, g, x] = &all;
    let windows = whole(&[
        (3, x),
        (12, f),
        (21, x),
        (30, g),
        (130, a),
        (139, x),
        (239, b),
        (248, d),
        (257, x),
        (266, e),
    ]);
    let (live, late) = (Memory::new(), Memory::new());
    let mut learner = live.learner(&set, &started(&set), DAY);
    // A session has a tick five times a second, and a log need not be read with them.
    for t in (0..300_000).step_by(200) {
        for (_, text) in windows.iter().filter(|(at, _)| at * 1_000 == t) {
            learner.window(t, text);
        }
        learner.window(t, "");
    }
    learner.end().unwrap();
    late.learn(&set, &windows, DAY);
    assert_eq!(live.runs().len(), 3);
    assert_eq!(live.text(), late.text());
}

#[test]
fn a_run_is_saved_before_the_next_song_ends() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b]), song("Two", &[c, d])];
    let memory = Memory::new();
    let mut learner = memory.learner(&set, &started(&set), DAY);
    let mut saved_after = |t: u64, text: &str| {
        learner.window(t, text);
        Vec::from_iter(memory.runs().into_iter().map(|run| run.title)).len()
    };
    assert_eq!(saved_after(0, a), 0);
    assert_eq!(saved_after(9_000, b), 0);
    assert_eq!(saved_after(18_000, c), 1);
    assert_eq!(memory.way("One"), [0, 1]);
    // Nothing but talk, or silence, for 40 s.
    assert_eq!(saved_after(57_999, "zzz"), 1);
    assert_eq!(saved_after(58_000, ""), 2);
    assert_eq!(memory.way("Two"), [0]);
}

/// A song and a longer version of it: only slides that both have were sung, and then comes the
/// sermon. The song is in a file 40 s later, as any other.
#[test]
fn a_song_that_another_one_holds_is_saved_after_40_seconds_too() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b, c]), song("Longer", &[a, b, c, d])];
    let memory = Memory::new();
    let mut learner = memory.learner(&set, &started(&set), DAY);
    for (t, slide) in [(0, a), (9_000, b), (18_000, c)] {
        learner.window(t, slide);
    }
    learner.window(57_999, "");
    assert_eq!(memory.runs().len(), 0);
    learner.window(58_000, "");
    assert_eq!(memory.way("One"), [0, 1, 2]);
    // It counts for both of them, for they have the same slides.
    for song in &set {
        assert_eq!(after(&memory.order(song), &[0, 1]).0, [2]);
    }
    learner.window(60_000, d);
    learner.end().unwrap();
    assert_eq!((memory.runs().len(), memory.way("Longer")), (2, vec![3]));
}

/// The session's log cannot be opened, for its folder is a file; the memory has a place of its own.
#[test]
fn without_a_log_the_run_is_saved() {
    let [a, b] = &slides();
    let set = [song("One", &[a, b])];
    let memory = Memory::new();
    let logs = tempfile::tempdir().unwrap();
    let blocked = logs.path().join("logs");
    fs::write(&blocked, "").unwrap();
    let log = Session::open(
        Some(&blocked),
        Session::local_offset(),
        Instant::now(),
        false,
    );
    assert!(log.is_err());
    // As `voxxad` goes on: every line is there for the learner, and written nowhere.
    let base = Instant::now();
    let mut log = Session::without_file(base);
    let mut learner = memory.learner(&set, &started(&set), DAY);
    for (at, slide) in [(0, a), (9, b)] {
        let word = |text: &str| Heard {
            text: text.into(),
            at: 0,
        };
        let words = Vec::from_iter(slide.split(' ').map(word));
        let now = base + Duration::from_secs(at);
        for line in log.record(now, &Event::Input(Input::Window(words))) {
            learner.window(line.t, line.window());
        }
    }
    learner.end().unwrap();
    assert_eq!(memory.way("One"), [0, 1]);
    assert_eq!(files(logs.path()), [blocked]);
}

#[test]
fn a_run_that_could_not_be_written_is_in_a_file_after_the_next_song() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b]), song("Two", &[c, d])];
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("practice");
    // A file stands where the folder should be.
    fs::write(&folder, "").unwrap();
    let store = Store::new(folder.clone());
    let mut learner = Learner::new(&set, &started(&set), DAY, store).unwrap();
    learner.window(0, a);
    learner.window(9_000, b);
    learner.window(18_000, c);
    assert!(folder.is_file(), "the first song could not be written");
    fs::remove_file(&folder).unwrap();
    learner.window(27_000, d);
    learner.window(67_000, "");
    let (runs, skipped) = read(&folder, None);
    assert_eq!((runs.len(), skipped.len()), (2, 0));
}

/// The end says when something is in no file.
#[test]
fn the_end_tells_that_nothing_could_be_saved() {
    let [a, b] = &slides();
    let set = [song("One", &[a, b])];
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("practice");
    fs::write(&folder, "").unwrap();
    let store = Store::new(folder);
    let mut learner = Learner::new(&set, &started(&set), DAY, store).unwrap();
    learner.window(0, a);
    learner.window(9_000, b);
    assert!(learner.end().is_err());
}

/// What the card of a rehearsal shows: after each window which songs are known, the one that is being
/// sung too, though it is in no file yet.
#[test]
fn after_each_window_it_tells_what_is_known_by_now() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b, c, d])];
    let memory = Memory::new();
    let learner = memory.learner(&set, &started(&set), DAY);
    let (tell, told) = mpsc::channel();
    let files = memory.0.path().to_path_buf();
    let each = move |learner: &Learner, t, text: &str| {
        let known = knows(&learner.all(), &set)[0];
        assert!(read(&files, None).0.is_empty(), "nothing is saved yet");
        tell.send((t, text.len(), learner.heard, known)).unwrap();
    };
    let (heard, thread) = learning(|| Ok(Some(learner)), (), each);
    let talk = "zzz yyy";
    let windows = [(1, talk), (2, a), (3, ""), (11, b), (12, talk), (20, c)];
    for (at, text) in windows {
        heard.send((at * 1_000, text.into())).unwrap();
    }
    drop(heard);
    thread.join().unwrap().unwrap();
    // The time and the words of the window, when a slide was heard last, and the song's code: seven
    // in ten of the slides are the third of four.
    let of = |slide: &str| slide.len();
    let expected = [
        (1_000, of(talk), 0, 1),
        (2_000, of(a), 2_000, 2),
        (3_000, 0, 2_000, 2),
        (11_000, of(b), 11_000, 2),
        (12_000, of(talk), 11_000, 2),
        (20_000, of(c), 20_000, 0),
    ];
    assert_eq!(Vec::from_iter(told), expected);
    assert_eq!(memory.way("One"), [0, 1, 2]);
}

#[test]
fn it_tells_whether_a_song_waits_to_be_saved() {
    let [a, b, c, d] = &slides();
    let set = [song("One", &[a, b]), song("Two", &[c, d])];
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("practice");
    // A file stands where the folder should be.
    fs::write(&folder, "").unwrap();
    let store = Store::new(folder.clone());
    let mut learner = Learner::new(&set, &started(&set), DAY, store).unwrap();
    learner.window(0, a);
    assert!(learner.saved(), "a song that is being sung does not wait");
    learner.window(9_000, c);
    assert!(!learner.saved());
    fs::remove_file(&folder).unwrap();
    learner.window(18_000, d);
    assert!(!learner.saved(), "it is tried again with the next song");
    learner.window(58_000, "");
    assert!(learner.saved());
    assert_eq!(read(&folder, None).0.len(), 2);
}

// In the app.

type Learn = Box<dyn FnMut(Instant, &Event, &Slot)>;

/// The app's loop as its learner sees it: the set in its slot, and what the loop reports.
struct App {
    last: Last,
    set: Slot,
    began: Instant,
    learn: Learn,
}

impl App {
    fn new(set: &[Song], memory: &Memory) -> App {
        let folder = memory.0.path().to_path_buf();
        App::with(set, move || Ok(folder.clone()))
    }

    fn with(
        set: &[Song],
        folder: impl Fn() -> Result<PathBuf, String> + Clone + Send + 'static,
    ) -> App {
        let (began, last) = (Instant::now(), Last::default());
        App {
            set: Slot::new(Some(BuiltSet::plain(set.to_vec()))),
            began,
            learn: Box::new(live(started(set), began, folder, last.clone())),
            last,
        }
    }

    /// Each window, and a tick after it.
    fn hears(&mut self, windows: &Windows) {
        for (at, text) in windows {
            let now = self.began + Duration::from_secs(*at);
            for input in [window(text), Input::Tick] {
                (self.learn)(now, &Event::Input(input), &self.set);
            }
        }
    }
}

fn window(text: &str) -> Input {
    let word = |text: &str| Heard {
        text: text.into(),
        at: 0,
    };
    Input::Window(text.split(' ').map(word).collect())
}

impl Memory {
    /// The runs, once there are so many: in the app nobody waits for the thread that saves them.
    #[track_caller]
    fn saved(&self, runs: usize) -> Vec<Run> {
        let began = Instant::now();
        while self.runs().len() < runs && began.elapsed().as_secs() < 20 {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(self.runs().len(), runs);
        self.runs()
    }
}

#[test]
fn the_app_and_voxxad_write_the_same_lines() {
    let (all, set) = with_one_chorus();
    let [a, b, d, _, _, _, x] = &all;
    let windows = whole(&[(0, a), (9, x), (18, b), (100, d), (109, x)]);
    let (memory, voxxads) = (Memory::new(), Memory::new());
    let mut app = App::new(&set, &memory);
    app.hears(&windows);
    drop(app);
    let runs = memory.saved(2);
    // As the sink of `voxxad` hands its lines on.
    let learner = voxxads.learner(&set, &started(&set), &runs[0].day);
    let (heard, thread) = learning(|| Ok(Some(learner)), (), |_, _, _| {});
    let began = Instant::now();
    let mut log = Session::without_file(began);
    for (at, text) in &windows {
        let now = began + Duration::from_secs(*at);
        for line in log.record(now, &Event::Input(window(text))) {
            heard.send((line.t, line.window().into())).unwrap();
        }
    }
    drop(heard);
    thread.join().unwrap().unwrap();
    assert_eq!(voxxads.saved(2), runs);
    assert_eq!(voxxads.text(), memory.text());
}

/// What the set holds is kept beside each run, so the open song is saved with the words it was sung
/// with, and the new set begins a run of its own.
#[test]
fn a_new_set_closes_the_open_song_with_its_old_words() {
    let (all, set) = with_one_chorus();
    let [a, b, d, _, _, _, x] = &all;
    let memory = Memory::new();
    let mut app = App::new(&set[..1], &memory);
    app.hears(&whole(&[(0, a), (9, x), (18, b)]));
    *app.set.lock().unwrap() = Some(BuiltSet::plain(set[1..].to_vec()));
    app.hears(&whole(&[(100, d), (109, x)]));
    let runs = memory.saved(1);
    assert_eq!((runs[0].title.as_str(), runs[0].sung.len()), ("One", 3));
    drop(app);
    let runs = memory.saved(2);
    assert!(runs
        .iter()
        .any(|run| run.title == "Two" && run.sung.len() == 2));
}

/// The same after a word was put right: a song's words name its lines, and the old words go with
/// what was sung to them.
#[test]
fn a_corrected_word_does_too() {
    let (all, set) = with_one_chorus();
    let [a, b, _, _, _, _, x] = &all;
    let right = b.replacen(&opening(b, 1), "putright", 1);
    let memory = Memory::new();
    let mut app = App::new(&set, &memory);
    app.hears(&whole(&[(0, a), (9, x)]));
    let put_right = song("One", &[a, x, &right]);
    *app.set.lock().unwrap() = Some(BuiltSet::plain(vec![put_right]));
    app.hears(&whole(&[(18, &right), (27, x)]));
    drop(app);
    let mut runs = memory.saved(2);
    runs.sort_by_key(|run| run.sung[0].first);
    assert_eq!((&runs[0].slides[2], &runs[1].slides[2]), (b, &right));
    let sung = |run: &Run| Vec::from_iter(run.sung.iter().map(|x| x.slide));
    assert_eq!([sung(&runs[0]), sung(&runs[1])], [[0, 1], [2, 1]]);
}

#[test]
fn a_refresh_that_changes_nothing_goes_on() {
    let (all, set) = with_one_chorus();
    let [a, b, _, _, _, _, x] = &all;
    let memory = Memory::new();
    let mut app = App::new(&set, &memory);
    app.hears(&whole(&[(0, a), (9, x)]));
    let again = BuiltSet {
        built_at: "2027-01-03T10:00:00-06:00".into(),
        agrees: true,
        ..BuiltSet::plain(set.to_vec())
    };
    *app.set.lock().unwrap() = Some(again);
    app.hears(&whole(&[(18, b)]));
    drop(app);
    assert_eq!(memory.saved(1)[0].sung.len(), 3);
}

/// Nothing is lost of a first song when voxxa ends in the second one.
#[test]
fn the_first_song_is_saved_while_the_second_is_sung() {
    let (all, set) = with_one_chorus();
    let [a, _, d, _, _, _, x] = &all;
    let memory = Memory::new();
    let mut app = App::new(&set, &memory);
    app.hears(&whole(&[(0, a), (9, x), (50, d)]));
    assert_eq!(memory.saved(1)[0].title, "One");
    drop(app);
}

/// The folder can be on a disk that sleeps or on another PC. It answers here only after everything
/// was heard, and then the run is there.
#[test]
fn nothing_waits_for_a_folder_that_hangs() {
    let (all, set) = with_one_chorus();
    let [a, _, _, _, _, _, x] = &all;
    let (memory, answers) = (Memory::new(), Arc::new(Mutex::new(())));
    let hangs = answers.lock().unwrap();
    let (folder, waits) = (memory.0.path().to_path_buf(), answers.clone());
    let mut app = App::with(&set, move || {
        drop(waits.lock());
        Ok(folder.clone())
    });
    app.hears(&whole(&[(0, a), (9, x)]));
    drop(app);
    assert!(memory.runs().is_empty());
    drop(hangs);
    assert_eq!(memory.saved(1)[0].sung.len(), 2);
}

/// Off and a new start on one day, or a rehearsal before the service: what follows is expected, and
/// it is not sure, for that takes two days.
#[test]
fn two_sessions_of_a_day_are_one_day() {
    let (all, set) = with_one_chorus();
    let [a, b, _, _, _, _, x] = &all;
    let memory = Memory::new();
    for runs in [1, 2] {
        let mut app = App::new(&set, &memory);
        // The third slide before the chorus, as nobody would expect from the page.
        app.hears(&whole(&[(runs, a), (runs + 9, b), (runs + 18, x)]));
        drop(app);
        memory.saved(runs as usize);
    }
    assert_eq!(files(memory.0.path()).len(), 2);
    let order = memory.order(&set[0]);
    assert_eq!(after(&order, &[0]), (vec![2], false));
}

/// `church.json` names a folder that is not there, for example a drive that is not plugged in. A
/// second folder would be a second memory, so nothing is learned, and the log says so once.
#[test]
fn a_church_folder_that_is_gone_teaches_nothing() {
    init_logger();
    let (all, set) = with_one_chorus();
    let [a, _, d, _, _, _, x] = &all;
    let dir = tempfile::tempdir().unwrap();
    let [local, roaming, gone] = ["local", "roaming", "gone"].map(|name| dir.path().join(name));
    fs::create_dir_all(roaming.join("voxxa")).unwrap();
    let church = json!({ "church_root": gone }).to_string();
    fs::write(roaming.join("voxxa").join("church.json"), church).unwrap();
    let roots = (local.clone(), roaming);
    let mut app = App::with(&set, move || folder(&roots.0, &roots.1));
    app.hears(&whole(&[(0, a), (9, x), (50, d)]));
    drop(app);
    let told = || {
        let log = recent_log().into_iter();
        log.filter(|line| line.contains("[PRACTICE]")).count()
    };
    let began = Instant::now();
    while told() == 0 && began.elapsed().as_secs() < 20 {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(told(), 1);
    assert!(!local.exists() && !gone.exists());
}

/// Off, and the next start at once: the last song is still being written, here on a disk that takes
/// 300 ms. The start waits for it.
#[tokio::test]
async fn a_start_right_after_off_knows_the_last_song() {
    let (all, set) = with_one_chorus();
    let [a, b, _, _, _, _, x] = &all;
    let memory = Memory::new();
    let folder = memory.0.path().to_path_buf();
    let slow = folder.clone();
    let mut app = App::with(&set, move || {
        std::thread::sleep(Duration::from_millis(300));
        Ok(slow.clone())
    });
    app.hears(&whole(&[(0, a), (9, x), (18, b)]));
    let App { last, learn, .. } = app;
    drop(learn);
    let known = known(&set, || Ok(folder), &last, true).await;
    let known = Vec::from_iter(known.iter().map(|song| song.1));
    assert_eq!(known, [0, 1, 1]);
}

/// Writes these windows, one for each second of sound.
struct Sings(std::vec::IntoIter<String>, f32);

impl Recognizer for Sings {
    fn feed(&mut self, _: &[f32]) -> Vec<Hypothesis> {
        let (text, start) = (self.0.next().unwrap(), self.1);
        self.1 += 1.0;
        let words = text.split(' ').enumerate();
        let words = words.map(|(i, word)| (word.to_string(), start + i as f32 * 0.1, 0.9));
        vec![Hypothesis {
            words: words.collect(),
            end: self.1,
            error: None,
        }]
    }
    fn bias(&mut self, _: &str) {}
    fn hop(&self) -> Duration {
        Duration::from_secs(1)
    }
}

/// After STOP the loop listens on and no move goes out, and what was sung is learned all the same:
/// so a rehearsal can teach without a slide that moves.
#[test]
fn it_learns_on_after_stop() {
    let (all, set) = with_one_chorus();
    let [a, b, _, _, _, _, x] = &all;
    let memory = Memory::new();
    let App {
        set: slot,
        began,
        mut learn,
        ..
    } = App::new(&set, &memory);
    let conductor = Conductor::new(set.to_vec(), SmartConfig::default());
    let conductor = tokio::sync::Mutex::new(Some(conductor));
    let (sound, rx) = mpsc::channel();
    let sung = Vec::from([a, a, a, x, x, x, b, b, b].map(String::from));
    (sung.iter()).for_each(|_| sound.send(vec![0.0f32; 16_000]).unwrap());
    drop(sound);
    let mut refused = 0;
    let mut send = |action: Action, _, _| {
        refused += usize::from(matches!(action, Action::Goto { .. }));
        Err(HELD_MSG.into())
    };
    listen::run(
        rx,
        &AtomicBool::new(true),
        &tokio::sync::Mutex::new(VadEngine::new()),
        None,
        &conductor,
        &mut Sings(sung.into_iter(), 0.0),
        |samples| began + Duration::from_millis(samples / 16),
        |now, event| {
            learn(now, &event, &slot);
            gui_sink(event, &mut |_, _| {}, &mut send);
        },
    );
    drop(learn);
    assert!(refused > 0, "a move was tried");
    memory.saved(1);
    assert_eq!(memory.way("One"), [0, 1, 2]);
}

/// The listening loop of the app is built in one command, which no test can call. It learns from
/// each event before the event moves a slide, so a slides app that is slow takes no word away, and
/// each line says which version heard it.
#[test]
fn the_app_learns_before_it_sends() {
    let commands = include_str!("../src/commands/mod.rs");
    let start = commands.split("async fn start_listening_with_state").nth(1);
    let start = start.unwrap().split("\n}\n").next().unwrap();
    assert!(start.contains(r#""version": env!("CARGO_PKG_VERSION")"#));
    let live = "learn::live(info.clone(), Instant::now(), store::this_pc, last)";
    assert!(start.contains("let last = state.sessions.learned.clone();") && start.contains(live));
    let (_, sink) = start
        .split_once("readiness.observe(|now, event| {")
        .unwrap();
    let first = sink.trim_start().lines().next().unwrap();
    assert_eq!(first, "learn(now, &event, &sessions.set);");
    assert!(sink.contains("gui_sink(event, "));
}

// After the service: `voxxa-eval learn`.

/// The binary is built only with `--features cli` (see `tests/voxxa_eval.rs`).
fn eval(args: &[&str]) -> (Option<i32>, String, String) {
    if !cfg!(feature = "cli") {
        panic!("run: cargo test --features cli");
    }
    let exe = env!("CARGO_BIN_EXE_voxxa-eval");
    let out = Command::new(exe).args(args).output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.code(), text(&out.stdout), text(&out.stderr))
}

/// The files of a folder, by name.
fn files(folder: &Path) -> Vec<PathBuf> {
    let files = fs::read_dir(folder).into_iter().flatten();
    let mut files = Vec::from_iter(files.map(|file| file.unwrap().path()));
    files.sort();
    files
}

/// `voxxa-eval learn` after the score: the log of a service, its set beside it, and the folder. It
/// prints numbers and a day, one file more is in the folder, and the log can go.
#[test]
fn voxxa_eval_learns_the_log_of_a_service() {
    let (all, set) = with_one_chorus();
    let [a, b, d, e, f, g, x] = &all;
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| dir.path().join(name).to_str().unwrap().to_string();
    let (list, folder) = (path("set.json"), path("practice"));
    fs::write(&list, json!({ "setlist": set }).to_string()).unwrap();
    let log = |name: &str, set: &[Song], windows: &Windows| {
        fs::write(path(name), log_of(&started(set), windows, 1)).unwrap();
        path(name)
    };
    let sung = whole(&[
        (0, d),
        (9, x),
        (18, e),
        (100, x),
        (109, f),
        (118, x),
        (127, g),
    ]);
    let service = log("session-20270103-0955.jsonl", &set, &sung);
    let learn = |log: &str| eval(&["learn", log, "--setlist", &list, "--framework", &folder]);
    let told = "2027-01-03: 5 steps in 2 of 3 songs, 0 lines of the log skipped\n";
    assert_eq!(learn(&service), (Some(0), told.into(), String::new()));
    assert_eq!(files(Path::new(&folder)).len(), 1);
    let (runs, _) = read(Path::new(&folder), None);
    assert!(runs.len() == 2 && runs.iter().all(|run| run.day == DAY));
    let first = fs::read(&files(Path::new(&folder))[0]).unwrap();
    // Again: the same numbers, and nothing counts twice.
    assert_eq!(learn(&service), (Some(0), told.into(), String::new()));
    assert_eq!(read(Path::new(&folder), None).0, runs);
    let all_files = files(Path::new(&folder));
    assert_eq!(all_files.len(), 2);
    assert_eq!(fs::read(&all_files[0]).unwrap(), first);

    // The log of a recording teaches too, and the answer says what it was: its day is the one on
    // which it was played.
    let played = path("session-20270104-1200.jsonl");
    let text = fs::read_to_string(&service).unwrap();
    fs::write(&played, text.replace(r#""device""#, r#""file""#)).unwrap();
    let other = path("other");
    let args = [&played, "--setlist", &list, "--framework", &other];
    let (code, stdout, _) = eval(&[&["learn"], &args[..]].concat());
    let told = "a recording played on 2027-01-04: 5 steps in 2 of 3 songs, 0 lines";
    assert!(code == Some(0) && stdout.starts_with(told), "{stdout}");

    // Refused, with a reason, and no word and no title.
    let no_day = log("copy.jsonl", &set, &sung);
    let other = log("session-20270110-0955.jsonl", &set[..1], &sung);
    let app = log("session-20270117-0955.jsonl", &set, &Vec::new());
    let torn = path("session-20270124-0955.jsonl");
    // The first line names the set.
    let cut = text.find('\n').unwrap() / 2;
    fs::write(&torn, &text[..cut]).unwrap();
    let hint = path("session-20270131-0955.jsonl");
    fs::write(&hint, text.replace(r#""bias":false"#, r#""bias":true"#)).unwrap();
    for (log, want) in [
        (no_day, "date"),
        (other, "different setlist"),
        (app, "no windows"),
        (torn, "line 1 "),
        (hint, "--bias"),
    ] {
        let (code, stdout, stderr) = learn(&log);
        assert_eq!((code, stdout.as_str()), (Some(2), ""));
        assert!(stderr.contains(want), "{stderr}");
        let words = [a, b, d, e, f, g, x].map(|slide| opening(slide, 1));
        let titles = ["One", "Two", "Three"].map(String::from);
        assert!(!(words.iter().chain(&titles)).any(|word| stderr.contains(word.as_str())));
    }
    assert_eq!(files(Path::new(&folder)), all_files);
    let (code, _, stderr) = eval(&["learn", &service, "--framework", &folder]);
    assert!(code == Some(2) && stderr.contains("--setlist"), "{stderr}");
    // It could not be saved, so the log must not go yet.
    let blocked = path("blocked");
    fs::write(&blocked, "").unwrap();
    let args = [
        "learn",
        &service,
        "--setlist",
        &list,
        "--framework",
        &blocked,
    ];
    let (code, stdout, stderr) = eval(&args);
    assert_eq!((code, stdout.as_str()), (Some(2), ""));
    assert!(stderr.contains("not saved"), "{stderr}");
}

/// The app's own set file, such as the one that `voxxad --set-from-freeshow` names in its first line,
/// teaches the same as the list that `voxxad` read.
#[test]
fn voxxa_eval_learns_with_the_set_file_the_app_writes() {
    let (all, mut set) = with_one_chorus();
    // As the app and the kit number them: on through the whole set.
    let slides = set.iter_mut().flat_map(|song| &mut song.slides);
    slides.enumerate().for_each(|(id, slide)| slide.id = id);
    let [_, _, d, e, _, _, x] = &all;
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("session-20270103-0955.jsonl");
    let sung = whole(&[(0, d), (9, x), (18, e)]);
    fs::write(&log, log_of(&started(&set), &sung, 0)).unwrap();
    let list = dir.path().join("setlist.json");
    fs::write(&list, json!({ "setlist": set }).to_string()).unwrap();
    let app = write_set(&BuiltSet::plain(set.to_vec()), dir.path()).unwrap();
    let texts = [&list, &app].map(|file| {
        let memory = Memory::new();
        let paths = [&log, file, memory.0.path()].map(|path| path.to_str().unwrap());
        let [log, file, folder] = paths;
        let (code, stdout, stderr) =
            eval(&["learn", log, "--setlist", file, "--framework", folder]);
        assert_eq!((code, stderr.as_str()), (Some(0), ""));
        assert!(stdout.starts_with("2027-01-03: 2 steps in 1 of 3 songs"));
        memory.text()
    });
    assert!(!texts[0].is_empty() && texts[0] == texts[1]);
    // A file that is no set at all is refused, and what it says is not quoted.
    fs::write(&list, r#"{ "setlist": "iguronu" }"#).unwrap();
    let paths = [&log, &list, dir.path()].map(|path| path.to_str().unwrap());
    let (code, _, stderr) = eval(&[
        "learn",
        paths[0],
        "--setlist",
        paths[1],
        "--framework",
        paths[2],
    ]);
    assert!(
        code == Some(2) && stderr.contains("not a setlist"),
        "{stderr}"
    );
    assert!(!stderr.contains("iguronu"));
}

/// A power cut, a hard stop or a full disk leaves such lines. Each costs only itself, and the answer
/// says how many there were. The first line must be whole: it names the set.
#[test]
fn a_line_that_was_cut_costs_only_itself() {
    let (all, set) = with_one_chorus();
    let [_, _, d, e, _, _, x] = &all;
    let whole = log_of(&started(&set), &whole(&[(0, d), (9, x), (18, e)]), 0);
    let dir = tempfile::tempdir().unwrap();
    let list = dir.path().join("setlist.json");
    fs::write(&list, json!({ "setlist": set }).to_string()).unwrap();
    let learn = |bytes: &[u8]| {
        let (memory, log) = (
            Memory::new(),
            dir.path().join("session-20270103-0955.jsonl"),
        );
        fs::write(&log, bytes).unwrap();
        let paths = [&log, &list, memory.0.path()].map(|path| path.to_str().unwrap());
        let [log, list, folder] = paths;
        let (code, stdout, stderr) =
            eval(&["learn", log, "--setlist", list, "--framework", folder]);
        (code, stdout, stderr, memory.way("Two"))
    };
    let tick = Line::new(9_000, LineKind::Tick).to_json();
    let half = &tick[..tick.len() / 2];
    let end = whole.len() - 9;
    for (what, log, cut) in [
        ("whole", whole.clone().into_bytes(), 0),
        ("the last line is cut", whole.as_bytes()[..end].to_vec(), 1),
        ("zeros at the end", [whole.as_bytes(), &[0; 64]].concat(), 1),
        (
            "a tick is torn",
            whole.replacen(&tick, half, 1).into_bytes(),
            1,
        ),
        // The bytes of a letter that was cut in two are no text at all.
        (
            "a letter is torn",
            [whole.as_bytes(), b"{\"v\":1,\"\xc3"].concat(),
            1,
        ),
    ] {
        let (code, stdout, stderr, way) = learn(&log);
        assert_eq!((code, stderr.as_str()), (Some(0), ""), "{what}");
        let told = format!("2027-01-03: 2 steps in 1 of 3 songs, {cut} lines of the log skipped\n");
        assert_eq!((stdout, way), (told, vec![0, 1, 2]), "{what}");
    }
    let first = whole.find('\n').unwrap();
    let (code, stdout, stderr, way) = learn(&whole.as_bytes()[first + 1..]);
    assert_eq!((code, stdout.as_str(), way.len()), (Some(2), "", 0));
    assert!(stderr.contains("start"), "{stderr}");
}

// How long it takes.

/// One window of 15 words, with ten songs of the length and the common words of real ones. The
/// listening loop calls it. By hand, in a release build:
/// `cargo test --release --features cli --test practice_learn window_takes -- --nocapture`.
#[test]
fn one_window_takes_a_few_milliseconds() {
    let mut voice = Voice::new(3);
    let texts = Vec::from_iter((0..10).map(|_| {
        let count = 8 + voice.below(5);
        let slides = voice.song(count);
        Vec::from_iter(slides.iter().map(|words| words.join(" ")))
    }));
    let set = Vec::from_iter(
        (texts.iter()).map(|slides| song("Made up", &Vec::from_iter(slides.iter()))),
    );
    let sung = Vec::from_iter(texts.iter().flatten().flat_map(|slide| slide.split(' ')));
    let memory = Memory::new();
    let mut learner = memory.learner(&set, &started(&set), DAY);
    let (mut windows, mut ticks) = (Vec::new(), Vec::new());
    for (n, window) in sung.windows(15).step_by(2).enumerate() {
        for (text, times) in [(window.join(" "), &mut windows), ("".into(), &mut ticks)] {
            let start = Instant::now();
            learner.window(n as u64 * 1_000, &text);
            times.push(start.elapsed());
        }
    }
    for (what, times) in [("window", &mut windows), ("tick", &mut ticks)] {
        times.sort();
        let (count, middle) = (times.len(), times[times.len() / 2]);
        let slowest = times[count - 1];
        println!("one {what}: {middle:?} in the middle of {count}, {slowest:?} at most");
        assert!(middle.as_millis() < 100, "{middle:?}");
    }
}
