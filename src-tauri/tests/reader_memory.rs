//! The reader on the memory of earlier days: which slide a song expects next
//! (`evidence::reader::Order`), and the conductor that reads it. How the order is worked out of the runs
//! is in `practice_carry.rs`. No lyrics here: the words are drawn by a fixed rule.

use serde_json::json;
use std::time::{Duration, Instant};
use voxxa_lib::evidence::reader::{Order, ReaderConfig, END, FAR, NEXT};
use voxxa_lib::listen::{Heard, Input};
use voxxa_lib::{Action, Conductor, Slide, SmartConfig, Song};

#[path = "common/made_up.rs"]
mod made_up;
use made_up::made_up;

/// Words a slide.
const WORDS: usize = 6;

fn song(title: &str, slides: &[String]) -> Song {
    let slides = slides.iter().enumerate();
    Song {
        title: title.into(),
        slides: slides.map(|(i, s)| Slide::new(i, s.clone())).collect(),
        sections: Vec::new(),
    }
}

/// `n` slides of made-up words, no word twice; `skip` slides are left out before them.
fn slides(skip: usize, n: usize) -> Vec<String> {
    let words = made_up((skip + n) * WORDS);
    let slides = words.chunks(WORDS).skip(skip);
    slides.map(|w| w.join(" ")).collect()
}

fn cfg() -> ReaderConfig {
    ReaderConfig::default()
}

/// A song of six slides that was sung before: ways through it, and on how many days each.
struct Known {
    slides: Vec<String>,
    order: Order,
}

impl Known {
    fn new(ways: &[(&[usize], u32)]) -> Known {
        Known::with(slides(0, 6), ways)
    }

    fn with(slides: Vec<String>, ways: &[(&[usize], u32)]) -> Known {
        let words = |slide: &String| Vec::from_iter(slide.split_whitespace().map(String::from));
        let mut order = Order::new(&Vec::from_iter(slides.iter().map(words)));
        for (n, (way, days)) in ways.iter().enumerate() {
            for day in 0..*days {
                // A slide the song does not have, as after a change of its words.
                let sung = way.iter().map(|&i| Some(i).filter(|&i| i < slides.len()));
                order.learn(&format!("{n}-{day}"), sung);
            }
        }
        Known { slides, order }
    }

    /// What is expected after these slides were shown, the last one now; the next in print is given.
    fn after(&self, shown: &[usize], print: Option<usize>) -> (Vec<usize>, bool) {
        let mut order = self.order.clone();
        let next = |&slide| order.next(slide, print, &cfg());
        shown.iter().map(next).last().unwrap()
    }
}

#[test]
fn a_song_nobody_learned_expects_the_next_in_print() {
    let new = Known::new(&[]);
    assert_eq!(new.after(&[0], Some(1)), (vec![1], false));
    // The last slide of the last song: nothing is expected.
    assert_eq!(new.after(&[5], None), (vec![], false));
}

#[test]
fn the_memory_goes_first_when_it_was_seen_twice_and_in_four_of_five() {
    let sure = |ways: &[(&[usize], u32)]| Known::new(ways).after(&[0], Some(1));
    // Once: the next in print keeps the first place.
    assert_eq!(sure(&[(&[0, 3], 1)]), (vec![1, 3], false));
    assert_eq!(sure(&[(&[0, 3], 2)]), (vec![3, 1], true));
    // Three of four, four of five.
    let of = |days| sure(&[(&[0, 3], days), (&[0, 4], 1)]);
    assert_eq!(of(3), (vec![3, 4, 1], false));
    assert_eq!(of(4), (vec![3, 4, 1], true));
    // It has seen the next in print too: once something else, then twice.
    let of = |days| sure(&[(&[0, 3], days), (&[0, 1], days)]);
    assert_eq!(of(1), (vec![1, 3], false));
    assert_eq!(of(2), (vec![1, 3], false), "level: the earlier slide");
    assert_eq!(sure(&[(&[0, 3], 2), (&[0, 1], 1)]), (vec![3, 1], false));
}

#[test]
fn two_slides_at_most_come_from_the_memory() {
    let known = Known::new(&[(&[0, 5], 4), (&[0, 4], 3), (&[0, 3], 2)]);
    assert_eq!(known.after(&[0], Some(1)), (vec![5, 4, 1], false));
    assert_eq!(known.after(&[0], None), (vec![5, 4], false));
}

#[test]
fn the_longest_history_with_one_leading_answer_counts() {
    let known = Known::new(&[
        (&[0, 1, 2, 3], 2),
        (&[1, 2, 4], 3),
        (&[2, 5], 6),
        // Level after three: two decide.
        (&[3, 1, 2, 0], 2),
        (&[3, 1, 2, 1], 2),
    ]);
    let after = |shown: &[usize]| known.after(shown, None).0.first().copied();
    assert_eq!(after(&[0, 1, 2]), Some(3));
    assert_eq!(after(&[5, 0, 1, 2]), Some(3));
    assert_eq!(after(&[4, 1, 2]), Some(4));
    assert_eq!(after(&[4, 2]), Some(5));
    assert_eq!(after(&[3, 1, 2]), Some(4));
    assert_eq!(after(&[4]), None);
    // A slide that stays up is one step.
    assert_eq!(after(&[0, 1, 1, 2, 2]), Some(3));
}

/// A memory with an answer that names no slide: this must not panic.
#[test]
fn a_memory_that_names_nothing_leaves_the_next_in_print() {
    let known = Known::new(&[(&[0, 9], 5), (&[1, 2, 9], 5), (&[2, 3], 2)]);
    assert_eq!(known.after(&[0], Some(1)), (vec![1], false));
    assert_eq!(known.after(&[0], None), (vec![], false));
    assert_eq!(known.after(&[1, 2], Some(5)), (vec![3, 5], false));
}

#[test]
fn slides_with_the_same_words_are_one() {
    let [a, b, c] = &slides(0, 3)[..] else {
        panic!()
    };
    // The chorus is printed after each verse.
    let printed = [a, b, c, b].map(String::clone).to_vec();
    let known = Known::with(printed, &[(&[0, 1, 2, 1], 2), (&[2, 1, 0], 2)]);
    assert_eq!(known.after(&[0, 1, 2], Some(3)), (vec![3], true));
    assert_eq!(known.after(&[2, 3], None), (vec![0], true));
    assert_eq!(known.after(&[2, 1, 3], None), (vec![0], true));
}

/// A conductor with a song of six slides in two parts, 0 to 2 and 3 to 5, that reads `known`.
fn conductor(known: &Known, reader: ReaderConfig) -> Conductor {
    conductor_without(None, known, reader)
}

/// The same, but this slide of the song is switched off in FreeShow.
fn conductor_without(off: Option<usize>, known: &Known, reader: ReaderConfig) -> Conductor {
    let mut song = song("Made up", &known.slides);
    (off.iter()).for_each(|&i| song.slides[i].kind = Some("off".into()));
    let parts = json!([{ "kind": "verse", "slides": [0, 1, 2] }, { "kind": "chorus", "slides": [3, 4, 5] }]);
    song.sections = serde_json::from_value(parts).unwrap();
    let other = self::song("Other", &slides(6, 2));
    let config = SmartConfig {
        reader: Some(reader),
        ..SmartConfig::default()
    };
    let mut c = Conductor::new(vec![song, other], config);
    // Of the other song nothing is known.
    c.remember(vec![known.order.clone(), Order::default()]);
    c
}

/// The words, 200 ms apart, as the window that ends at `ms`.
fn window(words: &[&str], ms: u64) -> Input {
    let first = ms - 200 * words.len() as u64;
    let word = |(i, text): (usize, &&str)| Heard {
        text: text.to_string(),
        at: first + 200 * i as u64,
    };
    Input::Window(words.iter().enumerate().map(word).collect())
}

fn slide(action: Action) -> Option<usize> {
    match action {
        Action::Goto { slide_in_song, .. } => Some(slide_in_song),
        _ => None,
    }
}

#[test]
fn the_slide_the_memory_expects_comes_with_two_words() {
    let heard = |known: &Known| {
        let t0 = Instant::now();
        let mut c = conductor(known, cfg());
        c.anchor(0, 0, t0, false);
        let words: Vec<&str> = known.slides[4].split(' ').collect();
        let two = c.apply(&window(&words[..2], 10_000), t0 + Duration::from_secs(10));
        let rule = c.reader_move().map(|why| why.rule);
        let three = c.apply(
            &window(&words[..3], 10_200),
            t0 + Duration::from_millis(10_200),
        );
        let far = c.reader_move().map(|why| why.rule);
        (slide(two), rule, slide(three), far)
    };
    let known = Known::new(&[(&[0, 4], 1)]);
    assert_eq!(heard(&known), (Some(4), Some(NEXT), None, None));
    let other = Known::new(&[(&[0, 3], 1)]);
    assert_eq!(heard(&other), (None, None, Some(4), Some(FAR)));
}

/// On one day of six the learner heard slide 4 after slide 0, and nobody sang it there. It stays one of
/// the slides that are expected, beside the next in print, which keeps the first place. It still needs
/// words of its own: two while a slide shows, and out of the dark three of five, its first ones.
#[test]
fn a_slide_misheard_on_one_day_still_needs_its_own_words() {
    let known = Known::new(&[(&[0, 1, 2], 5), (&[0, 4], 1)]);
    assert_eq!(known.after(&[0], Some(1)), (vec![1, 4], true));
    let talk = slides(20, 1).remove(0);
    let heard = |others: usize, own: usize, dark: bool| {
        let (t0, mut c) = (Instant::now(), conductor(&known, cfg()));
        c.anchor(0, 0, t0, dark);
        let others = talk.split(' ').take(others);
        let words = Vec::from_iter(others.chain(known.slides[4].split(' ').take(own)));
        slide(c.apply(&window(&words, 10_000), t0 + Duration::from_secs(10)))
    };
    assert_eq!(heard(4, 1, false), None);
    assert_eq!(heard(3, 2, false), Some(4));
    assert_eq!(heard(3, 2, true), None);
    assert_eq!(heard(2, 3, true), Some(4));
}

/// A church's first Sunday: its folder is empty, and the reader moves as it does without a memory.
#[test]
fn without_a_folder_the_reader_moves_as_without_a_memory() {
    let new = Known::new(&[]);
    let moves = |memory: bool| {
        let (t0, mut c) = (Instant::now(), conductor(&new, cfg()));
        c.remember(if memory {
            vec![new.order.clone(); 2]
        } else {
            Vec::new()
        });
        c.anchor(0, 0, t0, false);
        let sung = [1, 2, 4, 1, 3, 5, 0, 1].into_iter();
        let heard = sung.flat_map(|slide| [(slide, 1), (slide, 2), (slide, 3), (slide, 6)]);
        let went = heard.zip(1..).map(|((slide, words), n)| {
            let words = Vec::from_iter(new.slides[slide].split(' ').take(words));
            let window = window(&words, n * 3_000);
            let went = c.apply(&window, t0 + Duration::from_secs(n * 3));
            (self::slide(went), c.reader_move().map(|why| why.rule))
        });
        Vec::from_iter(went)
    };
    let without = moves(false);
    assert!(without.iter().filter(|went| went.0.is_some()).count() >= 5);
    assert_eq!(moves(true), without);
}

/// The operator saves a setting while voxxa listens: what it knows of the songs stays.
#[test]
fn a_saved_setting_keeps_the_memory() {
    let known = Known::new(&[(&[0, 4], 2)]);
    let (t0, mut c) = (Instant::now(), conductor(&known, cfg()));
    c.anchor(0, 0, t0, false);
    c.set_config(SmartConfig {
        reader: Some(cfg()),
        ..SmartConfig::default()
    });
    let words: Vec<&str> = known.slides[4].split(' ').collect();
    let went = c.apply(&window(&words[..2], 10_000), t0 + Duration::from_secs(10));
    assert_eq!(slide(went), Some(4));
}

/// With `ahead`: the slide the memory is sure of, in another part too; else the next in print, in the
/// same part.
#[test]
fn at_the_end_of_a_slide_a_sure_memory_leads_to_any_part() {
    let ended = |ways: &[(&[usize], u32)], shown: usize| {
        let known = Known::new(ways);
        let reader = ReaderConfig {
            ahead: true,
            ..cfg()
        };
        let (t0, mut c) = (Instant::now(), conductor(&known, reader));
        let at = |ms| t0 + Duration::from_millis(ms);
        c.anchor(0, shown, t0, false);
        let words: Vec<&str> = known.slides[shown].split(' ').collect();
        assert_eq!(slide(c.apply(&window(&words, 10_000), at(10_000))), None);
        let went = slide(c.apply(&Input::Tick, at(10_500)));
        let rule = c.reader_move().map(|why| why.rule);
        assert_eq!(rule, went.map(|_| END));
        went
    };
    assert_eq!(ended(&[], 0), Some(1));
    assert_eq!(ended(&[], 2), None, "the next in print is in another part");
    assert_eq!(ended(&[(&[2, 3], 2)], 2), Some(3));
    assert_eq!(ended(&[(&[2, 5], 2)], 2), Some(5));
    assert_eq!(ended(&[(&[2, 5], 1)], 2), None);
    assert_eq!(
        ended(&[(&[0, 4], 1)], 0),
        Some(1),
        "seen once: the next in print"
    );
    // Something else was seen twice, in two of three: nobody knows, inside the part or out of it.
    assert_eq!(ended(&[(&[0, 4], 2), (&[0, 1], 1)], 0), None);
    assert_eq!(ended(&[(&[0, 2], 2), (&[0, 1], 1)], 0), None);
    // After the last slide nothing is expected; nor when the memory names a slide that is gone.
    assert_eq!(ended(&[], 5), None);
    assert_eq!(ended(&[(&[5, 9], 3)], 5), None);
    // The slide is sung again: it stays.
    assert_eq!(ended(&[(&[0, 0], 4), (&[0, 1], 1)], 0), None);
}

/// Something else was seen once: the move inside the part comes first, over a slide that is off too.
#[test]
fn a_step_over_an_off_slide_is_a_move_inside_the_part() {
    let known = Known::new(&[(&[0, 4], 1)]);
    let reader = ReaderConfig {
        ahead: true,
        ..cfg()
    };
    let (t0, mut c) = (Instant::now(), conductor_without(Some(1), &known, reader));
    let at = |ms| t0 + Duration::from_millis(ms);
    c.anchor(0, 0, t0, false);
    let words: Vec<&str> = known.slides[0].split(' ').collect();
    c.apply(&window(&words, 10_000), at(10_000));
    assert_eq!(slide(c.apply(&Input::Tick, at(10_500))), Some(2));
}

/// The learner cannot hear a slide of two words, so it knows only the step across it. With `ahead`
/// voxxa goes to the short slide, as without the memory, and jumps over none.
#[test]
fn at_the_end_of_a_slide_nothing_leads_across_one_of_two_words() {
    let ended = |ways: &[(&[usize], u32)], short: usize, shown: usize| {
        let mut slides = slides(0, 6);
        slides[short] = slides[short]
            .split(' ')
            .take(2)
            .collect::<Vec<_>>()
            .join(" ");
        let (known, reader) = (
            Known::with(slides, ways),
            ReaderConfig {
                ahead: true,
                ..cfg()
            },
        );
        let (t0, mut c) = (Instant::now(), conductor(&known, reader));
        let at = |ms| t0 + Duration::from_millis(ms);
        c.anchor(0, shown, t0, false);
        let words: Vec<&str> = known.slides[shown].split(' ').collect();
        c.apply(&window(&words, 10_000), at(10_000));
        slide(c.apply(&Input::Tick, at(10_500)))
    };
    assert_eq!(ended(&[], 1, 0), Some(1));
    assert_eq!(ended(&[(&[0, 2, 3], 2)], 1, 0), Some(1));
    // Further away, with others between.
    assert_eq!(ended(&[(&[0, 4], 2)], 2, 0), Some(1));
    // Back to the first slide: the short one stands right after the slide shown.
    assert_eq!(ended(&[(&[3, 0], 2)], 4, 3), Some(4));
    // From the last slide back to the first: none stands beside them in print.
    assert_eq!(ended(&[(&[5, 0], 2)], 1, 5), Some(0));
    // The short one stands right before the slide that came next: it may lead into it.
    assert_eq!(ended(&[(&[5, 3], 2)], 2, 5), None);
    assert_eq!(ended(&[(&[5, 3], 2)], 1, 5), Some(3));
    // A slide without words is not sung, and hides nothing.
    let mut slides = slides(0, 6);
    slides[1] = String::new();
    let known = Known::with(slides, &[(&[0, 2, 3], 2)]);
    assert_eq!(known.after(&[0], Some(2)), (vec![2], true));
}

#[test]
fn another_song_ends_the_history() {
    // After the slides 0 and 1 it is 4; after 1 alone it is 5 or 3.
    let known = Known::new(&[(&[0, 1, 4], 2), (&[1, 5], 4), (&[1, 3], 3)]);
    let expects = |between: Option<usize>| {
        let t0 = Instant::now();
        let mut c = conductor(&known, cfg());
        let words: Vec<&str> = known.slides[4].split(' ').collect();
        let mut show = |song, slide, secs| {
            let now = t0 + Duration::from_secs(secs);
            c.anchor(song, slide, now, false);
            c.apply(&window(&["zzz"], secs * 1000), now);
        };
        show(0, 0, 10);
        between.into_iter().for_each(|slide| show(1, slide, 20));
        show(0, 1, 30);
        slide(c.apply(&window(&words[..2], 40_000), t0 + Duration::from_secs(40)))
    };
    assert_eq!(expects(None), Some(4));
    assert_eq!(expects(Some(0)), None, "slide 5 or 3 is expected now");
}
