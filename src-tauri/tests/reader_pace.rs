//! The pace of a song, remembered (`evidence::reader::pace`). When the next slide is due by a
//! word of this one, the conductor that shows it then, and what the files of earlier days and the
//! session teach. The clock and the replay are in `voxxad_events.rs`, what no move may pass in
//! `dispatch.rs`. No lyrics here: the words are drawn by a fixed rule.

use std::time::{Duration, Instant};
use voxxa_lib::evidence::reader::{
    pace::{due, PACE},
    Order, ReaderConfig, BACK, END, FAR, NEXT,
};
use voxxa_lib::listen::{Heard, Input};
use voxxa_lib::practice::carry::recall;
use voxxa_lib::practice::store::{self as practice, Run};
use voxxa_lib::{Action, Conductor, Slide, SmartConfig, Song};

#[path = "common/made_up.rs"]
mod made_up;
use made_up::made_up;

/// Words a slide.
const WORDS: usize = 8;
/// The stream is this far behind the wall clock, in ms: sound the device lost before.
const LOST: u64 = 2_000;
/// How long after it was sung a word is in a window, in ms, at the least.
const PASS: u64 = 1_000;

// The rule.

/// A slide of 9 words, sung in 8 s, the next one 10 s after its first word; it began at 100 s.
#[test]
fn the_word_that_was_sung_says_when_the_next_slide_is_due() {
    let (own, whole) = (8_000, 10_000);
    let sung = |word: u64| 100_000 + word * 1_000;
    // Whichever word of the second half it is, the answer is the same: 0.3 s before 110 s.
    for word in 4..9 {
        let at = sung(word as u64);
        assert_eq!(due(at, (word, 9), (whole, own)), Some(109_700), "{word}");
    }
    // One sung later than the pace says moves it on, one sung sooner back.
    assert_eq!(due(sung(6) + 900, (6, 9), (whole, own)), Some(110_600));
    assert_eq!(due(sung(6) - 900, (6, 9), (whole, own)), Some(108_800));
    // In the first half nothing is due.
    for word in 0..4 {
        let at = sung(word as u64);
        assert_eq!(due(at, (word, 9), (whole, own)), None, "{word}");
    }
}

#[test]
fn a_short_slide_and_odd_times_have_an_answer_too() {
    // A slide of one word is at its last one.
    assert_eq!(due(50_000, (0, 1), (4_000, 0)), Some(53_700));
    // Of two words the first is the first half.
    assert_eq!(due(50_000, (0, 2), (4_000, 1_000)), None);
    assert_eq!(due(50_000, (1, 2), (4_000, 1_000)), Some(52_700));
    // Of eight the fourth is short of the middle, the fifth past it.
    assert_eq!(due(50_000, (3, 8), (7_000, 7_000)), None);
    assert_eq!(due(50_000, (4, 8), (7_000, 7_000)), Some(52_700));
    // Its own time not known.
    assert_eq!(
        due(50_000, (4, 8), (7_000, 0)),
        None,
        "7 s after it: a pause"
    );
    assert_eq!(due(50_000, (4, 8), (5_000, 0)), Some(54_700));
    // The next one began before this one ended.
    assert_eq!(due(50_000, (7, 8), (6_000, 7_000)), Some(48_700));
    assert_eq!(due(50_000, (4, 8), (6_000, 7_000)), Some(51_700));
    // Before the stream began.
    assert_eq!(due(500, (7, 8), (1_500, 7_000)), Some(0));
}

/// Over 6 s from the last word of the one to the first of the other: the band plays, and no two
/// services do that alike.
#[test]
fn a_step_over_a_pause_is_not_used() {
    assert_eq!(due(50_000, (7, 8), (10_000, 4_000)), Some(55_700));
    assert_eq!(due(50_000, (7, 8), (10_001, 4_000)), None);
}

/// Nor from any other word, however slow the song is: one heard so long ago does not say that the
/// slide is still sung.
#[test]
fn a_word_of_long_before_the_next_slide_does_not_tell_when_it_comes() {
    assert_eq!(due(50_000, (4, 8), (10_000, 7_000)), Some(55_700));
    assert_eq!(due(50_000, (4, 8), (10_001, 7_000)), None);
}

// The conductor. All times are ms of the audio stream.

fn cfg() -> ReaderConfig {
    ReaderConfig {
        ahead: true,
        pace: true,
        ..ReaderConfig::default()
    }
}

/// `n` slides of made-up words, no word twice.
fn slides(n: usize) -> Vec<String> {
    let words = made_up(n * WORDS);
    words.chunks(WORDS).map(|w| w.join(" ")).collect()
}

/// A song of one part.
fn song(slides: &[String]) -> Song {
    let all = Vec::from_iter(0..slides.len());
    let slides = slides.iter().enumerate();
    Song {
        title: "Made up".into(),
        slides: slides.map(|(i, s)| Slide::new(i, s.clone())).collect(),
        sections: serde_json::from_value(serde_json::json!([{ "kind": "verse", "slides": all }]))
            .unwrap(),
    }
}

/// The same with each slide a part of its own, of these kinds.
fn parts(kinds: [&str; 5]) -> Song {
    let part = |(i, kind)| serde_json::json!({ "kind": kind, "slides": [i] });
    let all = Vec::from_iter(kinds.iter().enumerate().map(part));
    let sections = serde_json::from_value(all.into()).unwrap();
    Song {
        sections,
        ..song(&slides(5))
    }
}

/// A slide of the song, and when its first and its last word came.
type Sung = (usize, u64, u64);

/// What earlier days know of the song: each its slides.
fn known(slides: &[String], days: &[&[Sung]]) -> Order {
    let words = |slide: &String| Vec::from_iter(slide.split_whitespace().map(String::from));
    let mut order = Order::new(&Vec::from_iter(slides.iter().map(words)));
    for (n, day) in days.iter().enumerate() {
        let sung = Vec::from_iter(day.iter().map(|x| ([x.1, x.2], Some(x.0))));
        order.sung(&format!("day {n}"), &sung, |times| *times);
    }
    order
}

/// One day: from slide 1 to slide 2 in 6 s, and its own words 4.2 s of them.
const STEP: &[Sung] = &[(1, 10_000, 14_200), (2, 16_000, 20_200)];

/// A conductor that shows a slide, and all that is sung.
struct Room {
    c: Conductor,
    slides: Vec<String>,
    said: Vec<Heard>,
    t0: Instant,
    /// Up to when the time went by.
    now: u64,
    /// The words sung before this were handed to today's rule.
    told: u64,
}

impl Room {
    fn new(slides: Vec<String>, shown: usize, cfg: ReaderConfig, days: &[&[Sung]]) -> Room {
        let order = (!days.is_empty()).then(|| known(&slides, days));
        Room::remembering(slides, shown, cfg, order)
    }

    fn remembering(
        slides: Vec<String>,
        shown: usize,
        cfg: ReaderConfig,
        order: Option<Order>,
    ) -> Room {
        Room::of(song(&slides), shown, cfg, order)
    }

    fn of(sung: Song, shown: usize, cfg: ReaderConfig, order: Option<Order>) -> Room {
        let other = song(
            &made_up(40 + 2 * WORDS)[40..]
                .chunks(WORDS)
                .map(|w| w.join(" "))
                .collect::<Vec<_>>(),
        );
        let config = SmartConfig {
            reader: Some(cfg),
            ..SmartConfig::default()
        };
        let slides = sung.slides.iter().map(|slide| slide.text.clone()).collect();
        let mut c = Conductor::new(vec![sung, other], config);
        if let Some(order) = order {
            c.remember(vec![order, Order::default()]);
        }
        let t0 = Instant::now();
        c.anchor(0, shown, t0, false);
        Room {
            c,
            slides,
            said: Vec::new(),
            t0,
            now: 9_000,
            told: 0,
        }
    }

    /// Slide 1 of five is up, and one day knows the step to slide 2.
    fn known(cfg: ReaderConfig) -> Room {
        Room::new(slides(5), 1, cfg, &[STEP])
    }

    /// Words `from..to` of a slide are sung, the first one at `at`, one every `step` ms.
    fn sing(&mut self, slide: usize, (from, to): (usize, usize), at: u64, step: u64) {
        let words = self.slides[slide].split(' ').skip(from).take(to - from);
        let word = |(i, text): (usize, &str)| Heard {
            text: text.into(),
            at: at + step * i as u64,
        };
        let words = Vec::from_iter(words.enumerate().map(word));
        self.said.extend(words);
    }

    /// `n` words that are in no song, the first one at `at`, one every `step` ms.
    fn talk(&mut self, n: u64, at: u64, step: u64) {
        let word = |i| Heard {
            text: "zzz".into(),
            at: at + step * i,
        };
        self.said.extend((0..n).map(word));
    }

    fn apply(&mut self, input: &Input, ms: u64) -> Option<(u64, String, u8)> {
        let action = self
            .c
            .apply(input, self.t0 + Duration::from_millis(LOST + ms));
        let rule = self.c.reader_move().map_or(0, |why| why.rule);
        match action {
            Action::Noop => None,
            Action::Goto {
                song_index,
                slide_in_song,
                ..
            } => Some((ms, format!("{song_index}/{slide_in_song}"), rule)),
            other => Some((ms, format!("{other:?}").to_lowercase(), rule)),
        }
    }

    /// The window that is ready at `ms`, with the moment of the stream as the loop hands it over, and
    /// after it the words that are new in it.
    fn window(&mut self, ms: u64) -> Option<(u64, String, u8)> {
        let told = self.apply(&Input::Clock(Duration::from_millis(ms)), ms);
        assert_eq!(told, None, "the clock alone moves nothing");
        let end = ms - PASS;
        let inside = |w: &&Heard| w.at < end && w.at + 5000 >= end;
        let words = Vec::from_iter(self.said.iter().filter(inside).cloned());
        let new = words.iter().filter(|w| w.at >= self.told);
        let new = Vec::from_iter(new.map(|w| w.text.clone())).join(" ");
        self.told = end;
        let went = self.apply(&Input::Window(words), ms);
        let heard = (!new.is_empty()).then(|| self.apply(&Input::Heard(new), ms));
        went.or(heard.flatten())
    }

    /// Time goes by up to `to`, a tick every 200 ms and a window every second: the moves, each with its
    /// time and the reader's rule.
    fn until(&mut self, to: u64) -> Vec<(u64, String, u8)> {
        let mut went = Vec::new();
        while self.now < to {
            self.now += 200;
            // The voice is heard at once, the words only with a window.
            let voice = |w: &Heard| w.at <= self.now && w.at + 800 > self.now;
            if self.said.iter().any(voice) {
                assert_eq!(self.apply(&Input::Speech, self.now), None);
            }
            went.extend(self.apply(&Input::Tick, self.now));
            if self.now.is_multiple_of(1000) {
                went.extend(self.window(self.now));
            }
        }
        went
    }
}

fn went(ms: u64, slide: &str, rule: u8) -> (u64, String, u8) {
    (ms, format!("0/{slide}"), rule)
}

/// Slide 1 is sung as on the day before: its words from 10.0 to 14.2 s, the next one would begin at 16.
fn sung_through(cfg: ReaderConfig, days: &[&[Sung]]) -> Vec<(u64, String, u8)> {
    let mut room = Room::new(slides(5), 1, cfg, days);
    room.sing(1, (0, 8), 10_000, 600);
    room.until(17_000)
}

/// Due at 15.7 s, and the tick after it makes the move. The last word is in a window at 16 s, so the
/// move at the slide's end comes at 16.5.
#[test]
fn the_next_slide_comes_at_the_remembered_moment() {
    assert_eq!(sung_through(cfg(), &[STEP]), [went(15_800, "2", PACE)]);
    let end = [went(16_600, "2", END)];
    let ahead = ReaderConfig {
        pace: false,
        ..cfg()
    };
    assert_eq!(sung_through(ahead, &[STEP]), end, "without the pace");
    let alone = ReaderConfig {
        ahead: false,
        ..cfg()
    };
    assert_eq!(sung_through(alone, &[STEP]), [], "without `ahead`");
    // Nobody saw this step: another one was, or none.
    assert_eq!(sung_through(cfg(), &[]), end);
    let other: &[Sung] = &[(1, 10_000, 14_200), (3, 16_000, 20_200)];
    assert_eq!(
        sung_through(cfg(), &[other]),
        end,
        "the next in print was not"
    );
    // A pause that day, or no time for a slide: not a pace.
    let pause: &[Sung] = &[(1, 10_000, 14_200), (2, 20_201, 24_000)];
    assert_eq!(sung_through(cfg(), &[pause]), end);
    let cut: &[Sung] = &[(1, 10_000, 11_000), (2, 11_499, 14_000)];
    assert_eq!(sung_through(cfg(), &[cut]), end);
    // Two days know another way: the first one expected, and only that.
    assert_eq!(
        sung_through(cfg(), &[other, other]),
        [went(15_800, "3", PACE)]
    );
}

/// Of several times the middle one counts, of an even number the lower.
#[test]
fn of_several_times_the_middle_one_counts() {
    let day = |whole: u64| [(1, 10_000, 14_200), (2, 10_000 + whole, 30_000)];
    let after = |wholes: &[u64]| {
        let days = Vec::from_iter(wholes.iter().map(|&whole| day(whole)));
        let days = Vec::from_iter(days.iter().map(|day| &day[..]));
        sung_through(cfg(), &days).remove(0).0
    };
    assert_eq!(after(&[5_600]), 15_400);
    assert_eq!(after(&[5_600, 5_800, 6_200]), 15_600);
    assert_eq!(after(&[6_200, 5_600, 5_800]), 15_600);
    assert_eq!(after(&[5_600, 6_200]), 15_400);
}

/// Time alone moves nothing: it takes three words of the slide, the last of them in its second half.
/// Three, whatever score the last word of a slide is asked for.
#[test]
fn without_three_words_and_the_second_half_nothing_is_due() {
    let after = |words: &[(usize, usize)]| {
        let mut room = Room::known(ReaderConfig {
            tail_score: 1.0,
            ..cfg()
        });
        for &(from, to) in words {
            room.sing(1, (from, to), 10_000 + 600 * from as u64, 600);
        }
        room.until(40_000).iter().filter(|x| x.2 != 0).count()
    };
    assert_eq!(after(&[]), 0);
    assert_eq!(after(&[(0, 4)]), 0, "the first half");
    assert_eq!(after(&[(3, 5)]), 0, "two words");
    assert_eq!(after(&[(2, 5)]), 1, "three, to the fifth");
}

/// The singer holds a note: the words after it say when, as long as nothing was due before.
#[test]
fn a_held_note_moves_it_on() {
    let day: &[Sung] = &[(1, 10_000, 14_200), (2, 18_000, 22_000)];
    let mut room = Room::new(slides(5), 1, cfg(), &[day]);
    room.sing(1, (0, 5), 10_000, 600);
    let mut held = Room::new(slides(5), 1, cfg(), &[day]);
    held.sing(1, (0, 5), 10_000, 600);
    held.sing(1, (5, 7), 14_500, 600);
    assert_eq!(room.until(18_000), [went(17_800, "2", PACE)]);
    assert_eq!(held.until(19_200), [went(19_200, "2", PACE)]);
}

/// The singer stops in the middle of the slide, and the leader talks: the newest words are not the
/// slide's any more, so nothing is due, though the pace had said when.
#[test]
fn talk_ends_a_move_that_is_due() {
    let slow: &[Sung] = &[(1, 10_000, 18_400), (2, 20_000, 28_000)];
    let mut room = Room::new(slides(5), 1, cfg(), &[slow]);
    room.sing(1, (0, 5), 10_000, 600);
    room.talk(12, 13_000, 400);
    assert_eq!(room.until(18_000), []);
}

/// In singing the recogniser writes wrong words all the time. A few of them after the fifth word leave
/// the move where it was, up to seven; the eighth, in the test above, ends it.
#[test]
fn a_few_misheard_words_leave_a_move_that_is_due() {
    let slow: &[Sung] = &[(1, 10_000, 18_400), (2, 20_000, 28_000)];
    for wrong in [3, 7] {
        let mut room = Room::new(slides(5), 1, cfg(), &[slow]);
        room.sing(1, (0, 5), 10_000, 600);
        room.talk(wrong, 13_000, 400);
        assert_eq!(room.until(18_000), [went(17_400, "2", PACE)], "{wrong}");
    }
}

/// The stream counts from 0 again: whatever was sung before, nobody sings it now.
#[test]
fn a_new_stream_ends_a_move_that_is_due() {
    for (anew, moves) in [(false, vec![went(15_800, "2", PACE)]), (true, vec![])] {
        let mut room = Room::known(cfg());
        room.sing(1, (0, 5), 10_000, 600);
        assert_eq!(room.until(15_000), []);
        room.said.clear();
        room.talk(u64::from(anew), 1_000, 0);
        let window = Input::Window(room.said.clone());
        assert_eq!(room.apply(&window, 15_000), None);
        assert_eq!(room.until(17_000), moves, "{anew}");
    }
}

/// Or the recogniser fails while the voice goes on: no window comes that says how old the words are.
#[test]
fn a_voice_without_a_window_does_not_move_a_slow_song_on() {
    let slow: &[Sung] = &[(1, 10_000, 31_000), (2, 33_000, 50_000)];
    let mut room = Room::new(slides(5), 1, cfg(), &[slow]);
    room.sing(1, (0, 5), 10_000, 1_000);
    assert_eq!(room.until(16_000), []);
    for ms in (16_200..30_000).step_by(200) {
        assert_eq!(room.apply(&Input::Speech, ms), None);
        assert_eq!(room.apply(&Input::Tick, ms), None);
    }
}

/// Talk has common words too. Three of the slide's, in order but with others between them, are no
/// singing: the same score as at the last word is asked for.
#[test]
fn three_words_of_the_slide_apart_in_talk_are_not_enough() {
    let mut room = Room::known(cfg());
    room.talk(4, 10_000, 800);
    for (word, at) in [(1, 10_400), (3, 11_200), (5, 12_000)] {
        room.sing(1, (word, word + 1), at, 0);
    }
    room.said.sort_by_key(|w| w.at);
    assert_eq!(room.until(17_000), []);
}

/// On a slow PC no tick comes while a window is decoded, and what was due by the one before is late.
/// The new window has its say first.
#[test]
fn a_window_sets_the_time_before_the_move_is_made() {
    for (sixth, moves) in [(14_500, 17_200), (12_900, 16_200)] {
        let mut room = Room::known(cfg());
        room.sing(1, (0, 5), 10_000, 600);
        room.sing(1, (5, 6), sixth, 600);
        // By the fifth word it is due at 15.7 s, by the sixth at 17.2 or at 15.6.
        assert_eq!(room.until(15_000), []);
        room.now = 16_000;
        assert_eq!(room.window(16_000), None);
        assert_eq!(room.until(18_000), [went(moves, "2", PACE)]);
    }
}

/// The song's slides are parts of their own. Out of a part it goes only where more than half of the
/// earlier days went, of those that came the same way: else the words decide. The move at the last word
/// asks for more, and still does when the pace knows no time.
#[test]
fn out_of_a_part_it_goes_only_when_earlier_days_are_sure() {
    let other: &[Sung] = &[(1, 10_000, 14_200), (3, 16_000, 20_200)];
    let pause: &[Sung] = &[(1, 10_000, 14_200), (2, 20_201, 24_000)];
    let after = |days: &[&[Sung]], pace: bool| {
        let order = known(&slides(5), days);
        let cfg = ReaderConfig { pace, ..cfg() };
        let mut room = Room::of(parts(["verse"; 5]), 1, cfg, Some(order));
        room.sing(1, (0, 8), 10_000, 600);
        room.sing(3, (0, 8), 16_000, 600);
        room.until(20_000)
    };
    let level = &[STEP, other][..];
    for (what, days) in [("one against one", level), ("a pause", &[pause][..])] {
        assert_eq!(after(days, true), after(days, false), "{what}");
    }
    for days in [&[STEP][..], &[STEP, STEP, other], &[STEP, STEP]] {
        let first = after(days, true).remove(0);
        assert_eq!(first, went(15_800, "2", PACE), "{}", days.len());
    }
}

/// On one day the chorus led to slide 2 the first time and to slide 3 the second time. That is one day
/// against none each time, for the way to the chorus was another one.
#[test]
fn out_of_a_chorus_it_goes_where_that_day_went_the_same_way() {
    let day: &[Sung] = &[
        (0, 4_000, 8_200),
        (1, 10_000, 14_200),
        (2, 16_000, 20_200),
        (1, 22_000, 26_200),
        (3, 28_000, 32_200),
    ];
    for (from, step, next) in [(0, 1, "2"), (2, -1, "3")] {
        let song = parts(["verse", "chorus", "verse", "bridge", "verse"]);
        let mut room = Room::of(song, from, cfg(), Some(known(&slides(5), &[day])));
        assert_eq!(room.until(10_000), []);
        (room.c).manual_step(step, room.t0 + Duration::from_millis(LOST + 10_000));
        room.sing(1, (0, 8), 10_000, 600);
        assert_eq!(room.until(17_000), [went(15_800, next, PACE)], "{from}");
    }
}

/// Slide 0 was sung, and slide 1 after it. Slide 2 came next, if the song did not end there.
const WENT_ON: &[Sung] = &[(0, 4_000, 8_200), (1, 10_000, 14_200), (2, 16_000, 20_200)];
/// Or slide 3 did.
const TO_3: &[Sung] = &[(0, 4_000, 8_200), (1, 10_000, 14_200), (3, 16_000, 20_200)];

/// Each slide is a part of its own. Slide 1 comes after the slide `from` and is sung as on [`STEP`]: how it
/// goes on, as far as earlier days know the song.
fn out_of_slide_1(from: usize, order: Order, pace: bool) -> Vec<(u64, String, u8)> {
    let cfg = ReaderConfig { pace, ..cfg() };
    let mut room = Room::of(parts(["verse"; 5]), from, cfg, Some(order));
    assert_eq!(room.until(10_000), []);
    let now = room.t0 + Duration::from_millis(LOST + 10_000);
    room.c.manual_step(1 - from as i32, now);
    room.sing(1, (0, 8), 10_000, 600);
    room.until(19_000)
}

/// On some days the song ended on slide 1. They count with those that went on: out of the part the pace goes
/// only where more than half of them all went.
#[test]
fn a_day_on_which_the_song_ended_there_speaks_against_going_on() {
    for ([on, to_3, ended], goes) in [
        ([1, 0, 0], true),
        ([1, 0, 1], false),
        ([1, 0, 3], false),
        ([1, 0, 9], false),
        ([2, 0, 1], true),
        ([2, 1, 0], true),
        ([2, 1, 1], false),
        ([3, 1, 1], true),
        ([3, 1, 2], false),
        // Two days that agree are enough for the move at the last word, which does not count the ended
        // ones, and where that one may go the pace may.
        ([2, 0, 9], true),
    ] {
        let ended_there = vec![&WENT_ON[..2]; ended];
        let days = [vec![WENT_ON; on], vec![TO_3; to_3], ended_there].concat();
        let moves = Vec::from_iter(goes.then(|| went(15_800, "2", PACE)));
        let runs = (1..).zip(&days).map(|(n, day)| run(n, &slides(5), day));
        let files = recall(&Vec::from_iter(runs), &[song(&slides(5))]).remove(0);
        for order in [known(&slides(5), &days), files] {
            // Today it came from slide 0 as on those days, or from slide 4 as on none.
            for from in [0, 4] {
                let went = out_of_slide_1(from, order.clone(), true);
                assert_eq!(went, moves, "{on}, {to_3} and {ended} days, from {from}");
            }
        }
    }
    // That move comes as it always did.
    let days = [vec![WENT_ON; 2], vec![&WENT_ON[..2]; 9]].concat();
    let went_on = out_of_slide_1(0, known(&slides(5), &days), false);
    assert_eq!(went_on, [went(16_600, "2", END)]);
}

/// A day that ended on another slide says nothing about this one, and one that came to it another way only
/// when no day came as today.
#[test]
fn a_day_that_ended_elsewhere_does_not_count() {
    let zero: &[Sung] = &[(0, 4_000, 8_200)];
    let three: &[Sung] = &[(0, 4_000, 8_200), (3, 10_000, 14_200)];
    let another_way: &[Sung] = &[(3, 4_000, 8_200), (1, 10_000, 14_200)];
    let order = known(&slides(5), &[WENT_ON, zero, three, another_way]);
    let paced = [went(15_800, "2", PACE)];
    assert_eq!(out_of_slide_1(0, order.clone(), true), paced);
    assert_eq!(out_of_slide_1(4, order, true), []);
    let order = known(&slides(5), &[WENT_ON, zero, three]);
    assert_eq!(out_of_slide_1(4, order, true), paced);
}

/// Two services on one day are one day, however often the song ended there on it. A day that also went on
/// counts on both sides.
#[test]
fn a_day_on_which_it_ended_there_twice_counts_once() {
    let end = &WENT_ON[..2];
    let goes = |days: &[(u32, &[Sung])]| {
        let runs = days.iter().map(|&(day, sung)| run(day, &slides(5), sung));
        let order = recall(&Vec::from_iter(runs), &[song(&slides(5))]).remove(0);
        out_of_slide_1(0, order, true) == [went(15_800, "2", PACE)]
    };
    let four = [(4, WENT_ON), (11, WENT_ON), (18, WENT_ON), (19, TO_3)];
    assert!(goes(&[&four[..], &[(25, end), (25, end)]].concat()));
    assert!(!goes(&[&four[..], &[(25, end), (26, end)]].concat()));
    assert!(!goes(&[(4, end), (4, WENT_ON)]));
}

/// The learner never hears a slide of two words. Here one stands right before the slide that came next
/// that day, and may have been sung on the way: nothing is due, as at the last word.
#[test]
fn no_pace_leads_across_a_slide_of_two_words() {
    let day: &[Sung] = &[(4, 10_000, 14_200), (3, 16_000, 20_200)];
    for (short, moves) in [(false, vec![went(15_800, "3", PACE)]), (true, vec![])] {
        let mut words = slides(5);
        if short {
            words[2] = words[2].split(' ').take(2).collect::<Vec<_>>().join(" ");
        }
        let mut room = Room::new(words, 4, cfg(), &[day]);
        room.sing(4, (0, 8), 10_000, 600);
        assert_eq!(room.until(17_000), moves, "{short}");
    }
}

/// What only this session did is no day that agrees: it says how long the step takes, and that is
/// enough inside a part. Nor does a day agree that went elsewhere from here.
#[test]
fn this_session_alone_does_not_lead_out_of_a_part() {
    let other: &[Sung] = &[(1, 10_000, 14_200), (3, 16_000, 20_200)];
    let inside = [went(27_000, "1", FAR), went(29_800, "2", PACE)];
    for (song, days, back) in [
        (song(&slides(5)), &[][..], &inside[..]),
        (parts(["verse"; 5]), &[], &inside[..1]),
        (parts(["verse"; 5]), &[other], &inside[..1]),
    ] {
        let mut room = Room::of(song, 1, cfg(), Some(known(&slides(5), days)));
        for (slide, at) in [(1, 10_000), (2, 16_000), (1, 24_000)] {
            room.sing(slide, (0, 8), at, 600);
        }
        room.until(23_800);
        assert_eq!(room.until(30_000), back);
    }
}

/// The next slide begins right after this one, and today the last words come late: the slide went early,
/// and three of its words are still sung. Neither the reader nor today's rule takes them for a way
/// back, nor for its copy further on. Sung again from its beginning, it comes back.
#[test]
fn the_last_words_do_not_bring_the_slide_back_and_its_beginning_does() {
    let mut printed = slides(5);
    printed[4] = printed[1].clone();
    let near: &[Sung] = &[(1, 10_000, 14_200), (2, 14_500, 18_700)];
    for copy in [false, true] {
        let slides = if copy { printed.clone() } else { slides(5) };
        let mut room = Room::new(slides, 1, cfg(), &[near]);
        room.sing(1, (0, 5), 10_000, 600);
        room.sing(1, (5, 8), 15_000, 800);
        assert_eq!(room.until(18_000), [went(14_200, "2", PACE)], "copy {copy}");
        // 2.5 s after the move the words count again.
        room.sing(1, (0, 4), 18_300, 400);
        let back = room.until(22_000);
        assert_eq!(back.len(), 1, "{back:?}");
        assert_eq!((back[0].0, &back[0].1[..]), (21_000, "0/1"));
        assert!([NEXT, FAR].contains(&back[0].2));
    }
}

/// Both slides end with the same line. After a move by the pace the last words are the first slide's:
/// they do not end the next one too, neither for the reader nor for today's rule.
#[test]
fn the_same_last_line_does_not_end_the_next_slide_as_well() {
    let mut words = slides(5);
    let tail = words[1].split(' ').skip(4).collect::<Vec<_>>().join(" ");
    let head = words[2].split(' ').take(4).collect::<Vec<_>>().join(" ");
    words[2] = format!("{head} {tail}");
    let near: &[Sung] = &[(1, 10_000, 14_200), (2, 14_500, 18_700)];
    let mut room = Room::new(words, 1, cfg(), &[near]);
    room.sing(1, (0, 5), 10_000, 600);
    room.sing(1, (5, 8), 14_900, 500);
    room.sing(2, (0, 8), 16_600, 600);
    // Slide 2 ends at 20.8 s; that word is in the window at 22 s.
    assert_eq!(
        room.until(24_000),
        [went(14_200, "2", PACE), went(22_600, "3", END)]
    );
}

/// Five slides of eight words, of which slides 1 and 2 end with the same four.
fn two_end_alike() -> Vec<String> {
    let mut words = slides(5);
    let tail = words[1].split(' ').skip(4).collect::<Vec<_>>().join(" ");
    let head = words[2].split(' ').take(4).collect::<Vec<_>>().join(" ");
    words[2] = format!("{head} {tail}");
    words
}

/// Slide 1 is sung, and the word before its last line is misheard as the one that slide 2 has there. Then
/// slides 2 and 3 are sung. All of it `late` ms later than the first time against the one window a second.
fn one_word_misheard(late: u64) -> Vec<(u64, String, u8)> {
    let day: &[Sung] = &[
        (1, 10_000, 14_200),
        (2, 14_500, 18_700),
        (3, 20_000, 24_200),
    ];
    let mut room = Room::new(two_end_alike(), 1, cfg(), &[day]);
    room.sing(1, (0, 3), 10_000, 600);
    room.sing(2, (3, 4), 11_800, 600);
    room.sing(1, (4, 5), 12_400, 600);
    room.sing(1, (5, 8), 14_800, 600);
    room.sing(2, (0, 8), 17_000, 600);
    room.sing(3, (0, 8), 22_500, 600);
    room.said.iter_mut().for_each(|word| word.at += late);
    room.until(26_000)
}

/// So the line fits slide 2 half a point better, while slide 1 is still sung. Slide 3 waits until slide 2 was
/// sung. This is one place of the windows: here none holds the misheard word without a right one before it.
#[test]
fn a_misheard_word_before_the_same_last_line_does_not_lead_two_slides_on() {
    assert_eq!(
        one_word_misheard(0),
        [went(14_200, "2", PACE), went(22_200, "3", PACE)]
    );
}

/// **A known fault, not what is wanted:** in most other places of the windows slide 3 is up while slide 2 is
/// sung. No rule was changed for it, so this says what the rules do.
#[test]
fn once_the_words_before_it_are_gone_the_misheard_word_still_does() {
    // Slide 2 is sung from 17.3 s. The window at 18 s holds the misheard word and no right one before it:
    // the line fits slide 2 a whole point better.
    assert_eq!(
        one_word_misheard(300),
        [went(14_600, "2", PACE), went(18_000, "3", PACE)]
    );
    // From 17.8 s. The window at 18 s still holds a right one, so nothing is due by the pace. The move at
    // the last word asks for a better fit and for no lead.
    assert_eq!(
        one_word_misheard(800),
        [
            went(15_000, "2", PACE),
            went(18_600, "3", END),
            went(21_000, "2", FAR),
            went(25_000, "3", NEXT)
        ]
    );
}

/// One word of its own before that line is enough: then the room sings slide 2, and the next one is due.
#[test]
fn one_word_more_than_the_slide_before_has_is_enough() {
    let day: &[Sung] = &[
        (1, 10_000, 14_200),
        (2, 14_500, 18_700),
        (3, 20_000, 24_200),
    ];
    let mut room = Room::new(two_end_alike(), 1, cfg(), &[day]);
    room.sing(1, (0, 8), 10_000, 600);
    room.sing(2, (4, 8), 16_500, 600);
    room.sing(2, (3, 8), 22_000, 600);
    assert_eq!(
        room.until(28_000),
        [went(14_200, "2", PACE), went(25_400, "3", PACE)]
    );
}

/// The slide it left is printed again after the next one, and its last five words come in one text:
/// today's rule reads texts from four words on, and would go on to that copy.
#[test]
fn todays_rule_does_not_hear_the_last_words_after_the_move() {
    let words = made_up(60);
    let mut slides = Vec::from_iter(words.chunks(12).map(|w| w.join(" ")));
    slides[3] = slides[1].clone();
    let near: &[Sung] = &[(1, 10_000, 14_400), (2, 14_700, 19_100)];
    let mut room = Room::new(slides, 1, cfg(), &[near]);
    room.sing(1, (0, 7), 10_000, 400);
    room.sing(1, (7, 12), 15_000, 200);
    room.sing(2, (0, 12), 17_000, 400);
    // Slide 2 ends at 21.4 s; that word is in the window at 23 s.
    let moves = room.until(24_000);
    assert_eq!(moves, [went(14_400, "2", PACE), went(23_600, "3", END)]);
}

/// Both moves are due before the next tick: the earlier one is made.
#[test]
fn of_the_two_moves_the_earlier_is_made() {
    // The last word is in a window at 16 s, so the move after it is due at 16.5.
    for (whole, rule) in [(6_740, PACE), (6_860, END)] {
        let day = [(1, 10_000, 14_200), (2, 10_000 + whole, 40_000)];
        assert_eq!(sung_through(cfg(), &[&day]), [went(16_600, "2", rule)]);
    }
}

/// From one slide to the next in 40 s at the most: over that the song was left in between.
#[test]
fn a_step_of_over_forty_seconds_does_not_count() {
    let after = |whole: u64| {
        let day = [(1, 10_000, 49_000), (2, 10_000 + whole, 60_000)];
        sung_through(cfg(), &[&day])
    };
    assert_eq!(after(40_000), [went(16_000, "2", PACE)]);
    assert_eq!(after(40_001), [went(16_600, "2", END)]);
}

/// The next slide has the same words: they are one slide, and its pace says nothing between the two.
#[test]
fn from_a_slide_to_its_copy_there_is_no_pace() {
    let mut words = slides(5);
    words[2] = words[1].clone();
    let mut room = Room::new(words, 1, cfg(), &[STEP]);
    room.sing(1, (0, 8), 10_000, 600);
    let moves = room.until(17_000);
    assert!(moves.iter().all(|x| x.2 != PACE), "{moves:?}");
}

/// While a move is due: the operator's hand, his Blank, another song, or other settings end it.
#[test]
fn what_the_operator_does_ends_a_move_that_is_due() {
    type Does = fn(&mut Room);
    let cases: [(&str, bool, Does); 9] = [
        ("nothing", true, |_| {}),
        ("Next", false, |r| {
            r.c.manual_step(1, r.t0 + Duration::from_millis(LOST + r.now));
        }),
        ("Back", false, |r| {
            r.c.manual_step(-1, r.t0 + Duration::from_millis(LOST + r.now));
        }),
        ("Blank", false, |r| r.c.notify_external_blank()),
        ("another song", false, |r| {
            r.c.jump_to_song(1, r.t0 + Duration::from_millis(LOST + r.now));
        }),
        ("a hand-back on the same slide", false, |r| {
            let now = r.t0 + Duration::from_millis(LOST + r.now);
            r.c.anchor(0, 1, now, false);
        }),
        // Ten minutes later, and the new session's stream has none of the old words.
        ("Off and Songs", false, |r| {
            r.said.clear();
            r.t0 += Duration::from_secs(600);
            r.c.resume(r.t0 + Duration::from_millis(LOST + r.now));
        }),
        // What it hears itself may make a move due again; what the other one heard does not.
        ("another listener", false, |r| {
            r.said.clear();
            (r.c).hears_anew(r.t0 + Duration::from_millis(LOST + r.now));
        }),
        ("the pace off", false, |r| {
            let reader = Some(ReaderConfig {
                pace: false,
                ..cfg()
            });
            r.c.set_config(SmartConfig {
                reader,
                ..SmartConfig::default()
            });
        }),
    ];
    for (what, goes, does) in cases {
        let mut room = Room::known(cfg());
        room.sing(1, (0, 5), 10_000, 600);
        // The fifth word was heard at 14 s: the move is due at 15.7.
        assert_eq!(room.until(15_000), [], "{what}");
        does(&mut room);
        let paced = |x: &&(u64, String, u8)| x.2 == PACE;
        let moves = room.until(18_000);
        assert_eq!(
            moves.iter().filter(paced).count(),
            usize::from(goes),
            "{what}"
        );
    }
}

/// Not so soon after the move before.
#[test]
fn the_pace_waits_for_the_dwell() {
    for (dwell, moves) in [(1.5, vec![went(15_800, "2", PACE)]), (20.0, vec![])] {
        let mut room = Room::new(slides(5), 0, ReaderConfig { dwell, ..cfg() }, &[STEP]);
        (room.c).manual_step(1, room.t0 + Duration::from_millis(LOST + 9_000));
        room.sing(1, (0, 8), 10_000, 600);
        assert_eq!(room.until(17_000), moves, "{dwell} s");
    }
}

/// The operator takes the slide back: it is not left by its pace again before another move.
#[test]
fn a_slide_taken_back_by_hand_is_not_left_by_the_pace_again() {
    let mut room = Room::known(cfg());
    room.sing(1, (0, 8), 10_000, 600);
    assert_eq!(room.until(16_000), [went(15_800, "2", PACE)]);
    let now = room.t0 + Duration::from_millis(LOST + 16_000);
    room.c.manual_step(-1, now);
    room.sing(1, (0, 8), 17_000, 600);
    let moves = room.until(24_000);
    assert!(moves.iter().all(|x| x.2 != PACE), "{moves:?}");
}

// What the files of earlier days teach.

/// This song sung on a day of October, as its file has it.
fn run(day: u32, slides: &[String], sung: &[Sung]) -> Run {
    let one = |&(slide, first, last): &Sung| practice::Sung {
        slide,
        first,
        last,
        words: Default::default(),
    };
    Run {
        v: practice::VERSION,
        id: format!("made-up-{day}"),
        day: format!("2026-10-{day:02}"),
        kind: practice::Kind::Service,
        title: "Made up".into(),
        by: "0.1.0, ggml-small.bin".into(),
        slides: slides.to_vec(),
        sung: sung.iter().map(one).collect(),
    }
}

/// A slide is up, and what these runs know of the song.
fn after_runs(runs: &[Run], slides: Vec<String>, shown: usize) -> Room {
    let order = recall(runs, &[song(&slides)]).remove(0);
    Room::remembering(slides, shown, cfg(), Some(order))
}

#[test]
fn the_files_of_one_day_are_enough_and_of_several_the_middle_counts() {
    let s = slides(5);
    let day = |day: u32, whole: u64| {
        let sung = [(1, 10_000, 14_200), (2, 10_000 + whole, 30_000)];
        run(day, &s, &sung)
    };
    let after = |runs: &[Run]| {
        let mut room = after_runs(runs, s.clone(), 1);
        room.sing(1, (0, 8), 10_000, 600);
        room.until(17_000)
    };
    assert_eq!(after(&[day(4, 6_000)]), [went(15_800, "2", PACE)]);
    let two = [day(4, 5_600), day(11, 6_000)];
    assert_eq!(after(&two), [went(15_400, "2", PACE)]);
    let three = [day(4, 6_400), day(11, 5_600), day(18, 6_000)];
    assert_eq!(after(&three), [went(15_800, "2", PACE)]);
    // Nobody knows when it ends: another song has the run.
    let other = made_up(80)[40..]
        .chunks(WORDS)
        .map(|w| w.join(" "))
        .collect::<Vec<_>>();
    let foreign = [run(4, &other, &[(1, 10_000, 14_200), (2, 16_000, 20_200)])];
    assert_eq!(after(&foreign), [went(16_600, "2", END)]);
}

/// One slide of that day is two today: to its first half the pace is known. When the second began
/// nobody knows, so the steps to it and from it are not used.
#[test]
fn a_slide_split_since_then_is_known_up_to_its_first_half() {
    let s = slides(4);
    let old = [s[0].clone(), format!("{} {}", s[1], s[2]), s[3].clone()];
    let sung = [(0, 4_000, 8_000), (1, 10_000, 19_000), (2, 21_000, 25_000)];
    let mut room = after_runs(&[run(4, &old, &sung)], s, 0);
    for (slide, at) in [(0, 10_000), (1, 16_400), (2, 22_000)] {
        room.sing(slide, (0, 8), at, 600);
    }
    let moves = [
        went(16_000, "1", PACE),
        went(22_600, "2", END),
        went(28_600, "3", END),
    ];
    assert_eq!(room.until(29_000), moves);
}

/// Two slides of that day are one today: it takes as long as both.
#[test]
fn a_slide_joined_since_then_is_never_left_too_soon() {
    let s = slides(4);
    let today = vec![s[0].clone(), format!("{} {}", s[1], s[2]), s[3].clone()];
    let sung = [
        (0, 4_000, 8_000),
        (1, 10_000, 14_200),
        (2, 15_000, 19_200),
        (3, 21_000, 25_000),
    ];
    let mut room = after_runs(&[run(4, &s, &sung)], today, 1);
    // Sixteen words, the last one at 19 s: no move before it.
    room.sing(1, (0, 16), 10_000, 600);
    let moves = room.until(23_000);
    assert_eq!(moves.len(), 1, "{moves:?}");
    assert!(moves[0].0 > 19_000 && moves[0].1 == "0/2", "{moves:?}");
}

/// The chorus was printed once and is printed twice today: its second copy has the pace too.
#[test]
fn a_copy_of_the_chorus_has_its_pace() {
    let s = slides(4);
    let sung = [
        (1, 10_000, 14_200),
        (2, 16_000, 20_200),
        (3, 22_000, 26_200),
    ];
    let today = [0, 1, 2, 3, 1, 2].map(|i: usize| s[i].clone()).to_vec();
    let mut room = after_runs(&[run(4, &s, &sung)], today, 4);
    room.sing(4, (0, 8), 10_000, 600);
    assert_eq!(room.until(17_000), [went(15_800, "5", PACE)]);
}

// What a session teaches.

/// The chorus has two slides and is printed twice. The first time nobody knows its pace: the second
/// slide comes at the end of the first. The second time it comes at the moment the first time took.
fn chorus_twice(gap: u64, days: &[&[Sung]]) -> Vec<(u64, String, u8)> {
    let words = slides(4);
    let printed = [0, 1, 2, 3, 1, 2].map(|i: usize| words[i].clone()).to_vec();
    let mut room = Room::new(printed, 1, cfg(), days);
    // Each slide 4.2 s; `gap` between the chorus's two slides the first time, 1.8 s else.
    let starts = [
        10_000,
        14_200 + gap,
        20_200 + gap,
        26_200 + gap,
        32_200 + gap,
    ];
    for (slide, at) in (1..6).zip(starts) {
        room.sing(slide, (0, 8), at, 600);
    }
    room.until(starts[4] + 2_000)
}

#[test]
fn a_chorus_sung_again_comes_with_the_pace_of_the_first_time() {
    let moves = chorus_twice(1_800, &[]);
    let rules = Vec::from_iter(moves.iter().map(|x| (&x.1[..], x.2)));
    assert_eq!(
        rules,
        [("0/2", END), ("0/3", END), ("0/4", END), ("0/5", PACE)],
        "{moves:?}"
    );
    // The chorus begins at 28 s and took 6 s to its second slide: due at 33.7.
    assert_eq!(moves[3].0, 33_800);
}

/// The band played for 7 s between them the first time, and the screen went dark: that is no pace.
#[test]
fn a_pause_in_the_first_chorus_is_no_pace_for_the_second() {
    let moves = chorus_twice(7_000, &[]);
    let rules = Vec::from_iter(moves.iter().map(|x| (&x.1[..], x.2)));
    let after = [("0/2", BACK), ("0/3", END), ("0/4", END), ("0/5", END)];
    assert_eq!(rules[..2], [("0/2", END), ("blank", 0)], "{moves:?}");
    assert_eq!(rules[2..], after, "{moves:?}");
}

/// Slide 1 again from 30 s on, as it was sung first: when slide 2 comes, and by which rule. Slide 1 is
/// back at 34 s at the latest and stays 1.5 s, so what is due before 36 s comes with the window then.
fn again(mut room: Room) -> (u64, u8) {
    room.until(29_000);
    room.sing(1, (0, 8), 30_000, 600);
    let moves = room.until(38_000);
    let next = moves.iter().rfind(|x| x.1 == "0/2");
    next.map(|x| (x.0, x.2)).expect("it comes")
}

/// The first word of slide 2 was not heard: it is reckoned 0.4 s before the second.
#[test]
fn a_first_word_that_was_not_heard_is_reckoned() {
    let mut room = Room::new(slides(5), 1, cfg(), &[]);
    room.sing(1, (0, 8), 10_000, 600);
    room.sing(2, (1, 8), 16_600, 600);
    // It took 6.2 s: due at 35.9. With the word that was heard first it would be 36.3.
    assert_eq!(again(room), (36_000, PACE));
}

/// The operator went on before the slide was sung to its end: its last words still tell how long it is.
#[test]
fn the_slide_is_followed_to_its_last_word_after_the_screen_has_left_it() {
    let mut room = Room::new(slides(5), 1, cfg(), &[]);
    room.sing(1, (0, 8), 10_000, 600);
    room.sing(2, (0, 8), 16_000, 600);
    assert_eq!(room.until(13_000), []);
    let at = room.t0 + Duration::from_millis(LOST + room.now);
    room.c.manual_step(1, at);
    // Due at 35.7. Up to its last word before the move it would be later than the end, at 36.5.
    assert_eq!(again(room), (36_000, PACE));
}

/// Slide 2 begins with the last words of slide 1, and for a while only those are in the window: they
/// may be of either, so nobody knows yet when slide 2 began.
#[test]
fn words_of_both_slides_do_not_say_when_the_next_one_began() {
    let mut words = slides(5);
    let tail = words[1].split(' ').skip(4).collect::<Vec<_>>().join(" ");
    let rest = words[2].split(' ').skip(4).collect::<Vec<_>>().join(" ");
    words[2] = format!("{tail} {rest}");
    let mut room = Room::new(words, 1, cfg(), &[]);
    room.sing(1, (0, 4), 10_000, 600);
    room.sing(1, (4, 8), 16_000, 600);
    room.sing(2, (0, 8), 20_000, 600);
    // It took 10 s and 7.8 of its own: due at 36.1.
    assert_eq!(again(room), (36_200, PACE));
}

/// Slides 2 and 3 begin with the same three words, and the room goes from 1 to 3 both times. voxxa
/// shows 2 for a moment, but nobody sang it: that step is not learned.
#[test]
fn a_slide_that_was_only_shown_teaches_no_step() {
    let mut words = slides(5);
    let head = words[2].split(' ').take(3).collect::<Vec<_>>().join(" ");
    let rest = words[3].split(' ').skip(3).collect::<Vec<_>>().join(" ");
    words[3] = format!("{head} {rest}");
    let mut room = Room::new(words, 1, cfg(), &[]);
    for (slide, at) in [(1, 10_000), (3, 16_000), (1, 22_000), (3, 28_000)] {
        room.sing(slide, (0, 8), at, 600);
    }
    let moves = room.until(33_000);
    assert!(moves.iter().any(|x| x.1 == "0/3"), "{moves:?}");
    assert!(moves.iter().all(|x| x.2 != PACE), "{moves:?}");
}

/// Five slides, and these two begin with the same `n` words.
fn two_begin_alike([a, b]: [usize; 2], n: usize) -> Vec<String> {
    let mut words = slides(5);
    let head = words[a].split(' ').take(n).collect::<Vec<_>>().join(" ");
    let rest = words[b].split(' ').skip(n).collect::<Vec<_>>().join(" ");
    words[b] = format!("{head} {rest}");
    words
}

/// The room goes from slide 1 to 2, and slide 3, which begins as 2 does, is put up by hand for a
/// moment. Nobody sang it: the step from 1 to 2 is learned all the same.
#[test]
fn a_slide_that_was_only_shown_does_not_hide_the_step() {
    let mut room = Room::new(two_begin_alike([2, 3], 3), 1, cfg(), &[]);
    room.sing(1, (0, 8), 10_000, 600);
    room.sing(2, (0, 8), 16_000, 600);
    room.until(16_000);
    (room.c).manual_step(2, room.t0 + Duration::from_millis(LOST + 16_000));
    assert_eq!(again(room), (36_000, PACE));
}

/// Slide 3 was sung between the two, and only its first words were not heard. That is no step from 1
/// to 2.
#[test]
fn a_slide_whose_first_words_were_not_heard_stands_between_the_two() {
    let mut room = Room::new(slides(5), 1, cfg(), &[]);
    room.sing(1, (0, 8), 10_000, 600);
    room.sing(3, (3, 8), 14_400, 200);
    room.sing(2, (0, 8), 16_000, 600);
    room.until(15_400);
    (room.c).manual_step(2, room.t0 + Duration::from_millis(LOST + 15_400));
    assert_eq!(again(room), (36_600, END));
}

/// No more of slide 1 is heard than the six words that slide 4 has too. It is up and sung, and its pace is
/// known: it goes on by it.
#[test]
fn a_slide_that_begins_like_another_goes_on_by_its_pace() {
    let mut room = Room::new(two_begin_alike([1, 4], 6), 1, cfg(), &[STEP]);
    room.sing(1, (0, 6), 10_000, 600);
    assert_eq!(room.until(17_000), [went(15_800, "2", PACE)]);
}

/// It teaches its own step from its first word on, when the seventh has told the two apart.
#[test]
fn a_slide_that_begins_like_another_teaches_its_step_once_it_leads() {
    let mut room = Room::new(two_begin_alike([1, 4], 6), 1, cfg(), &[]);
    room.sing(1, (0, 8), 10_000, 600);
    room.sing(2, (0, 8), 16_000, 600);
    assert_eq!(again(room), (36_000, PACE));
}

/// A slide without words is up, as for a solo: nothing is found on it, and nothing breaks.
#[test]
fn a_slide_without_words_teaches_nothing() {
    let mut words = slides(5);
    words[1] = String::new();
    let mut room = Room::new(words, 1, cfg(), &[]);
    room.sing(0, (0, 8), 9_100, 300);
    assert_eq!(room.until(12_000), [went(11_000, "0", FAR)]);
}

/// A new session counts its stream from 0 again: the slide sung last in the one before is not the
/// one before its first, however near their times are.
#[test]
fn a_new_session_does_not_go_on_from_the_last_one() {
    let mut room = Room::new(slides(5), 1, cfg(), &[]);
    room.sing(1, (0, 8), 10_000, 600);
    let talk = "zzz".into();
    room.said.push(Heard {
        text: talk,
        at: 22_000,
    });
    room.until(24_000);
    // Slide 1 began at 10 s of the old stream, slide 2 begins at 16 s of the new one.
    (room.said, room.now, room.told) = (Vec::new(), 14_000, 0);
    room.t0 += Duration::from_secs(100);
    room.c.anchor(
        0,
        2,
        room.t0 + Duration::from_millis(LOST + room.now),
        false,
    );
    room.sing(2, (0, 8), 16_000, 600);
    room.until(23_000);
    room.c.anchor(
        0,
        1,
        room.t0 + Duration::from_millis(LOST + room.now),
        false,
    );
    room.sing(1, (0, 6), 26_000, 600);
    let moves = room.until(33_000);
    assert!(moves.iter().all(|x| x.2 != PACE), "{moves:?}");
}

/// Off after a short sound check, then Songs: the new stream's first words come later in it than the
/// last ones came in the old. Their times alone do not tell the two apart. Slide 1 was the last one
/// then, or the one before it.
#[test]
fn off_and_songs_do_not_go_on_from_the_last_session() {
    for off in [16_000, 21_000] {
        let mut room = Room::new(slides(5), 1, cfg(), &[]);
        room.sing(1, (0, 8), 10_000, 600);
        room.sing(3, (0, 8), 16_000, 600);
        room.until(off);
        room.said.clear();
        (room.now, room.told) = (12_000, 0);
        room.t0 += Duration::from_secs(600);
        (room.c).resume(room.t0 + Duration::from_millis(LOST + room.now));
        room.sing(2, (0, 8), 16_000, 600);
        room.sing(1, (0, 6), 26_000, 600);
        let moves = room.until(33_000);
        assert!(moves.iter().any(|x| x.1 == "0/1"), "{off}: {moves:?}");
        assert!(moves.iter().all(|x| x.2 != PACE), "{off}: {moves:?}");
    }
}

/// Earlier days and this session count together: the middle one of the three.
#[test]
fn the_session_counts_with_the_days_before() {
    let slow = |whole: u64| [(1, 10_000, 14_200), (2, 10_000 + whole, 40_000)];
    let days = [slow(6_600), slow(6_400)];
    let moves = chorus_twice(1_800, &[&days[0], &days[1]]);
    // First by the days, the lower of two (6.4 s), then of 6.0, 6.4 and 6.6 the middle one.
    assert_eq!((moves[0].0, moves[0].2), (16_200, PACE), "{moves:?}");
    assert_eq!((moves[3].0, moves[3].2), (34_200, PACE), "{moves:?}");
}

/// The next slide begins with the words this one ends with. After a move by the pace those words are
/// this one's: they neither teach a wrong pace nor send the next slide on.
#[test]
fn the_last_words_of_a_slide_are_not_the_first_of_the_next() {
    let mut words = slides(5);
    let tail = words[1].split(' ').skip(4).collect::<Vec<_>>().join(" ");
    let rest = words[2].split(' ').skip(4).collect::<Vec<_>>().join(" ");
    words[2] = format!("{tail} {rest}");
    let days: &[Sung] = &[
        (1, 10_000, 14_200),
        (2, 16_000, 20_200),
        (3, 22_000, 26_000),
    ];
    let mut room = Room::new(words, 1, cfg(), &[days]);
    // The fifth word on time, the last three late: they are heard when the next slide is up.
    room.sing(1, (0, 5), 10_000, 600);
    room.sing(1, (5, 8), 14_800, 500);
    room.sing(2, (0, 8), 17_000, 600);
    let moves = room.until(24_000);
    // Slide 3 is due 6 s after slide 2 began, less 0.3.
    assert_eq!(moves, [went(15_800, "2", PACE), went(22_800, "3", PACE)]);
}
