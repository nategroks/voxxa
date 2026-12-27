//! The reader (`evidence::reader`), a pure function: one window of heard words in,
//! one decision out. Every rule is tried one word below its bar and at it. No lyrics here: the words
//! are drawn by a fixed rule.

use std::time::{Duration, Instant};
use voxxa_lib::evidence::reader::{read, Decision, Move, ReaderConfig, Scene, Set, Why};
use voxxa_lib::evidence::reader::{BACK, BEGIN, END, FAR, NEXT};
use voxxa_lib::{Slide, Song};

#[path = "common/made_up.rs"]
mod made_up;
use made_up::made_up;

const SONGS: usize = 3;
const SLIDES: usize = 4;
const WORDS: usize = 8;

/// Three songs of four slides of eight words, no word twice, and words that are in none of them.
struct Room {
    words: Vec<String>,
    set: Set,
}

impl Room {
    fn new() -> Room {
        let words = made_up(SONGS * SLIDES * WORDS + 20);
        let slides: Vec<Vec<String>> = (words.chunks(WORDS).map(<[String]>::to_vec)).collect();
        let songs: Vec<Vec<Vec<String>>> = (slides[..SONGS * SLIDES].chunks(SLIDES))
            .map(<[Vec<String>]>::to_vec)
            .collect();
        let set = Set::new(&songs.iter().map(|s| song(s)).collect::<Vec<_>>());
        Room { words, set }
    }

    /// Words `from..to` of one slide, as sung.
    fn sung(&self, song: usize, slide: usize, from: usize, to: usize) -> Vec<String> {
        let first = (song * SLIDES + slide) * WORDS;
        self.words[first + from..first + to].to_vec()
    }

    /// `n` words that are in no song.
    fn talk(&self, n: usize) -> Vec<String> {
        self.words[SONGS * SLIDES * WORDS..][..n].to_vec()
    }
}

fn song(slides: &[Vec<String>]) -> Song {
    Song {
        title: "Made up".into(),
        slides: (slides.iter().enumerate())
            .map(|(i, words)| Slide::new(i, words.join(" ")))
            .collect(),
        sections: Vec::new(),
    }
}

/// A set written out: songs, each with its slides.
fn set(songs: &[&[&str]]) -> Set {
    let slides = |s: &&[&str]| -> Vec<Vec<String>> { s.iter().map(|t| split(t)).collect() };
    Set::new(&songs.iter().map(|s| song(&slides(s))).collect::<Vec<_>>())
}

fn split(text: &str) -> Vec<String> {
    text.split_whitespace().map(String::from).collect()
}

/// Song 0 shows slide 1 and slide 2 is expected: the scene most rules start from.
fn lit(words: &[String]) -> Scene<'_> {
    Scene {
        words,
        recent: words.len(),
        at: Some((0, 1)),
        dark: false,
        cold: false,
        left: None,
        expected: &[2],
    }
}

fn dark(words: &[String]) -> Scene<'_> {
    Scene {
        dark: true,
        ..lit(words)
    }
}

fn cfg() -> ReaderConfig {
    ReaderConfig::default()
}

fn moved(song: usize, slide: usize, rule: u8, right: u16, score: f32) -> Decision {
    let why = Why { rule, right, score };
    Decision::Move(Move { song, slide, why })
}

fn is_move(decision: &Decision) -> bool {
    matches!(decision, Decision::Move(_))
}

#[test]
fn the_settings_are_the_approved_ones_and_a_log_may_leave_any_out() {
    let c: ReaderConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(c, cfg());
    assert_eq!((c.key, c.far, c.keep, c.skip, c.deep), (2, 3, 3, 1, 2));
    assert_eq!((c.back, c.back_open, c.begin, c.begin_open), (4, 2, 6, 4));
    assert_eq!((c.floor, c.share, c.agree), (5, 0.5, 4));
    assert_eq!((c.dwell, c.song_dwell), (1.5, 8.0));
    // The move at the end of a slide is off.
    assert_eq!(
        (c.ahead, c.tail_ms, c.tail_score, c.cold),
        (false, 500, 2.5, 60.0)
    );
    // So is the quicker way back from the dark.
    assert_eq!((c.warm, c.again), (0.0, 3));
}

#[test]
fn the_expected_slide_comes_with_two_of_its_words() {
    let room = Room::new();
    let mut words = room.sung(0, 1, 4, 8);
    words.extend(room.sung(0, 2, 0, 1));
    assert!(!is_move(&read(&room.set, &lit(&words), &cfg())), "one word");
    words.extend(room.sung(0, 2, 1, 2));
    // Six words in a row, four of them on the shown slide, and 0.6 for being expected.
    let want = moved(0, 2, NEXT, 2, 6.6);
    assert_eq!(read(&room.set, &lit(&words), &cfg()), want);
}

#[test]
fn a_slide_that_is_not_expected_needs_three() {
    let room = Room::new();
    for (to, want) in [(2, None), (3, Some(moved(0, 3, FAR, 3, 3.0)))] {
        let words = room.sung(0, 3, 0, to);
        let got = read(&room.set, &lit(&words), &cfg());
        assert_eq!(Some(got).filter(is_move), want, "{to} words");
    }
}

/// What was sung before the last two words is over, or was never this slide.
#[test]
fn a_slide_ends_in_the_windows_last_two_words() {
    let room = Room::new();
    let read = |other: usize| {
        let mut words = room.sung(0, 3, 0, 3);
        words.extend(room.talk(other));
        read(&room.set, &lit(&words), &cfg())
    };
    assert_eq!(read(1), moved(0, 3, FAR, 3, 3.0));
    assert!(!is_move(&read(2)));
    // A last word that the slide has too does not bring its opening back.
    let (opening, last) = (room.sung(0, 3, 0, 3), room.sung(0, 3, 7, 8));
    let words = [opening, room.talk(3), last].concat();
    assert!(!is_move(&self::read(&room.set, &lit(&words), &cfg())));
}

/// Words further into a slide are those of someone who sings it already, or a line two slides share.
#[test]
fn the_words_must_lie_at_the_slides_opening() {
    let room = Room::new();
    let goes = |slide, from, to| {
        let words = room.sung(0, slide, from, to);
        is_move(&read(&room.set, &lit(&words), &cfg()))
    };
    // Expected: one word may be skipped, not two.
    assert!(goes(2, 1, 3));
    assert!(!goes(2, 2, 4));
    // Not expected: two more.
    assert!(goes(3, 3, 6));
    assert!(!goes(3, 4, 7));
}

#[test]
fn another_slide_must_beat_the_shown_one_by_a_point() {
    // The next slide opens with two words the shown one has too.
    let set = set(&[&[
        "zzz",
        "ab cd ef gh",
        "ab cd mno prs",
        "ab cd tuv wxy",
        "ef gh tuv",
    ]]);
    let at = |text: &str, expected: &'static [usize]| {
        let words = split(text);
        let scene = Scene {
            expected,
            ..lit(&words)
        };
        read(&set, &scene, &cfg())
    };
    assert!(!is_move(&at("ab cd", &[2])), "2.6 against 2");
    assert_eq!(at("ab cd mno", &[2]), moved(0, 2, NEXT, 3, 3.6));
    // Not expected and nothing for free: 3 against 2 is just enough.
    assert_eq!(at("ab cd tuv", &[2]), moved(0, 3, FAR, 3, 3.0));
}

#[test]
fn a_slide_with_the_same_words_is_no_move() {
    let set = set(&[&["zzz", "ab cd ef gh", "ab cd ef gh"]]);
    for text in ["ab cd", "ab cd ef", "ef gh ab cd"] {
        let words = split(text);
        assert!(!is_move(&read(&set, &lit(&words), &cfg())), "{text}");
    }
}

#[test]
fn another_song_takes_over_with_six_words() {
    let room = Room::new();
    let words = room.sung(2, 1, 1, 7);
    assert_eq!(
        read(&room.set, &lit(&words), &cfg()),
        moved(2, 1, BEGIN, 6, 6.0)
    );
    let words = room.sung(2, 1, 1, 6);
    assert_eq!(read(&room.set, &lit(&words), &cfg()), Decision::Nothing);
}

/// The room may be in the middle of a song: the words at the end of the slide before count, in the
/// light and in the dark. A picture between the two is not the slide before.
#[test]
fn another_song_may_begin_across_two_slides() {
    let room = Room::new();
    let words = [room.sung(2, 1, 6, 8), room.sung(2, 2, 0, 4)].concat();
    let want = moved(2, 2, BEGIN, 6, 6.0);
    assert_eq!(read(&room.set, &lit(&words), &cfg()), want);
    assert_eq!(read(&room.set, &dark(&words), &cfg()), want);
    let words = &words[1..];
    assert!(!is_move(&read(&room.set, &lit(words), &cfg())), "five");
    let set = set(&[
        &["zzz", "yyy", "xxx"],
        &["ab cd ef gh", "...", "mno prs tuv wxy"],
    ]);
    let words = split("ef gh mno prs tuv wxy");
    let want = moved(1, 2, BEGIN, 6, 6.0);
    assert_eq!(read(&set, &lit(&words), &cfg()), want, "a picture");
}

#[test]
fn another_song_waits_while_three_words_of_this_one_are_heard() {
    let set = set(&[&["zzz", "ab cd ef gh"], &["mno prs tuv wxy ab cd ef"]]);
    let words = split("mno prs tuv wxy ab cd");
    let scene = Scene {
        expected: &[],
        ..lit(&words)
    };
    assert_eq!(read(&set, &scene, &cfg()), moved(1, 0, BEGIN, 6, 6.0));
    // The lead over the shown slide is read: 6 against 2.
    let far = ReaderConfig {
        other: 4.5,
        ..cfg()
    };
    assert!(!is_move(&read(&set, &scene, &far)));
    let words = split("mno prs tuv wxy ab cd ef");
    let scene = Scene {
        expected: &[],
        ..lit(&words)
    };
    assert_eq!(read(&set, &scene, &cfg()), Decision::Keep);
}

/// Six right words among many wrong ones are chance: at most two may be wrong or skipped.
#[test]
fn another_songs_words_must_stand_close_together() {
    let room = Room::new();
    let goes = |wrong, scene: fn(&[String]) -> Scene<'_>| {
        let mut words = room.sung(2, 1, 0, 3);
        words.extend(room.talk(wrong));
        words.extend(room.sung(2, 1, 3, 6));
        is_move(&read(&room.set, &scene(&words), &cfg()))
    };
    for scene in [lit, dark] {
        assert!(goes(2, scene));
        assert!(!goes(3, scene));
    }
}

#[test]
fn three_words_of_the_song_keep_the_slide_up() {
    let room = Room::new();
    let words = room.sung(0, 1, 2, 5);
    assert_eq!(read(&room.set, &lit(&words), &cfg()), Decision::Keep);
    let words = room.sung(0, 1, 2, 4);
    assert_eq!(read(&room.set, &lit(&words), &cfg()), Decision::Nothing);
}

/// The last word of the slide, heard with 2.5 points: three right words, one skipped between them.
#[test]
fn the_end_of_the_slide_is_its_last_word_with_two_and_a_half_points() {
    let room = Room::new();
    let ends = |heard: &[usize]| {
        let words: Vec<String> = (heard.iter())
            .flat_map(|&k| room.sung(0, 1, k, k + 1))
            .collect();
        read(&room.set, &lit(&words), &cfg())
    };
    let end = |right, score| {
        let why = Why {
            rule: END,
            right,
            score,
        };
        let (song, slide) = (0, 2);
        Decision::End(Move { song, slide, why })
    };
    assert_eq!(ends(&[5, 6, 7]), end(3, 3.0));
    assert_eq!(ends(&[4, 6, 7]), end(3, 2.5));
    assert_eq!(ends(&[3, 4, 7]), Decision::Keep, "two points");
    assert_eq!(ends(&[6, 7]), Decision::Nothing, "two words");
    assert_eq!(ends(&[4, 5, 6]), Decision::Keep, "the last word is missing");
}

#[test]
fn a_line_the_slide_also_has_earlier_is_not_its_end() {
    let set = set(&[&["zzz", "ab cd ef gh ab cd ef", "mno prs"]]);
    let words = split("ab cd ef");
    assert_eq!(read(&set, &lit(&words), &cfg()), Decision::Keep);
    let words = split("gh ab cd ef");
    assert!(matches!(read(&set, &lit(&words), &cfg()), Decision::End(_)));
}

/// The end of the last slide, and nothing comes next: this must not panic.
#[test]
fn with_nothing_expected_the_end_of_a_slide_only_keeps_it() {
    let room = Room::new();
    let words = room.sung(2, 3, 4, 8);
    // Nothing; a slide the song does not have, kept from another song or another set.
    for expected in [&[][..], &[4][..], &[99][..]] {
        let scene = Scene {
            at: Some((2, 3)),
            expected,
            ..lit(&words)
        };
        assert_eq!(
            read(&room.set, &scene, &cfg()),
            Decision::Keep,
            "{expected:?}"
        );
    }
    // Nor one with no words: a picture.
    let set = set(&[&["zzz", "ab cd ef gh", " .. "]]);
    let words = split("ef gh");
    let low = ReaderConfig {
        tail_score: 2.0,
        ..cfg()
    };
    assert_eq!(read(&set, &lit(&words), &low), Decision::Nothing);
}

#[test]
fn a_place_outside_the_set_answers_nothing() {
    let room = Room::new();
    let words = room.sung(0, 2, 0, 8);
    for at in [(0, 4), (7, 0)] {
        let lit = Scene {
            at: Some(at),
            ..lit(&words)
        };
        assert_eq!(
            read(&room.set, &lit, &cfg()),
            Decision::Nothing,
            "lit {at:?}"
        );
        let dark = Scene { dark: true, ..lit };
        assert!(
            is_move(&read(&room.set, &dark, &cfg())),
            "dark {at:?}: eight words start a song"
        );
    }
    // No words, no songs, no place.
    let nowhere = Scene {
        at: None,
        ..dark(&[])
    };
    assert_eq!(read(&room.set, &nowhere, &cfg()), Decision::Nothing);
    assert_eq!(read(&room.set, &lit(&[]), &cfg()), Decision::Nothing);
    assert_eq!(
        read(&Set::new(&[]), &dark(&words), &cfg()),
        Decision::Nothing
    );
}

#[test]
fn from_a_slide_with_no_words_the_song_goes_on_as_from_any_other() {
    let set = set(&[&["ab cd ef gh", "...", "mno prs tuv wxy"]]);
    let words = split("mno prs");
    assert_eq!(
        read(&set, &lit(&words), &cfg()),
        moved(0, 2, NEXT, 2, 2.6),
        "the picture is shown"
    );
}

#[test]
fn in_the_dark_five_words_are_the_least() {
    let room = Room::new();
    let goes = |n: usize| {
        let words = room.sung(0, 1, 2, 2 + n);
        is_move(&read(&room.set, &dark(&words), &cfg()))
    };
    assert!(!goes(4));
    assert!(goes(5));
}

#[test]
fn the_song_sung_last_comes_back_with_four_words() {
    let room = Room::new();
    let heard = |n: usize| [room.talk(5 - n), room.sung(0, 3, 2, 2 + n)].concat();
    let words = heard(4);
    assert_eq!(
        read(&room.set, &dark(&words), &cfg()),
        moved(0, 3, BACK, 4, 4.6)
    );
    let words = heard(3);
    assert_eq!(read(&room.set, &dark(&words), &cfg()), Decision::Nothing);
}

/// The bar at an opening is 2, but half of the window must be the slide's and 5 words are the
/// least, so with these settings 3 are needed.
#[test]
fn at_the_opening_of_the_shown_or_the_expected_slide_fewer_bring_it_back() {
    let room = Room::new();
    let heard = |slide, n: usize| {
        let words = [room.talk(5 - n), room.sung(0, slide, 0, n)].concat();
        read(&room.set, &dark(&words), &cfg())
    };
    assert_eq!(heard(1, 3), moved(0, 1, BACK, 3, 3.6), "the shown slide");
    assert_eq!(heard(2, 3), moved(0, 2, BACK, 3, 3.6), "the expected one");
    assert_eq!(heard(2, 2), Decision::Nothing, "two words of five");
    assert_eq!(heard(3, 3), Decision::Nothing, "neither of them");
    let low = ReaderConfig {
        share: 0.2,
        ..cfg()
    };
    let words = |n: usize| [room.talk(5 - n), room.sung(0, 2, 0, n)].concat();
    assert!(is_move(&read(&room.set, &dark(&words(2)), &low)));
    assert!(!is_move(&read(&room.set, &dark(&words(1)), &low)));
}

#[test]
fn any_other_song_starts_with_six_words() {
    let room = Room::new();
    let words = room.sung(2, 0, 0, 6);
    assert_eq!(
        read(&room.set, &dark(&words), &cfg()),
        moved(2, 0, BEGIN, 6, 6.0)
    );
    // Five start nothing, but they are some song's words: today's rule may read them.
    let words = room.sung(2, 0, 0, 5);
    assert_eq!(read(&room.set, &dark(&words), &cfg()), Decision::Keep);
}

#[test]
fn the_next_song_of_the_set_starts_with_four_at_its_very_first_words() {
    let room = Room::new();
    let heard = |song, slide, from: usize, n: usize| {
        let words = [room.talk(5 - n), room.sung(song, slide, from, from + n)].concat();
        read(&room.set, &dark(&words), &cfg())
    };
    assert_eq!(heard(1, 0, 0, 4), moved(1, 0, BEGIN, 4, 4.0));
    assert!(!is_move(&heard(1, 0, 0, 3)), "three words");
    assert!(!is_move(&heard(1, 1, 0, 4)), "its second slide");
    assert!(!is_move(&heard(1, 0, 2, 4)), "not its first words");
    assert!(!is_move(&heard(2, 0, 0, 4)), "the song after it");
    // Before any song, the next one is the first of the set.
    let words = [room.talk(1), room.sung(0, 0, 0, 4)].concat();
    let start = Scene {
        at: None,
        expected: &[],
        ..dark(&words)
    };
    assert_eq!(read(&room.set, &start, &cfg()), moved(0, 0, BEGIN, 4, 4.0));
}

#[test]
fn half_of_the_words_must_be_the_winning_slides() {
    let room = Room::new();
    let goes = |other| {
        let words = [room.talk(other), room.sung(2, 0, 0, 6)].concat();
        is_move(&read(&room.set, &dark(&words), &cfg()))
    };
    assert!(goes(6));
    assert!(!goes(7));
}

#[test]
fn a_song_must_lead_any_other_by_a_point_but_not_the_one_sung_last() {
    // Two songs with a line in common; the second has one word more of it.
    let a = set(&[
        &["zzz"],
        &["ab cd ef gh mno prs"],
        &["ab cd ef gh mno prs tuv"],
    ]);
    let after_first = |words, at| Scene {
        at: Some((at, 0)),
        expected: &[],
        ..dark(words)
    };
    let words = split("ab cd ef gh mno prs");
    assert!(
        !is_move(&read(&a, &after_first(&words, 0), &cfg())),
        "level"
    );
    let more = split("ab cd ef gh mno prs tuv");
    assert_eq!(
        read(&a, &after_first(&more, 0), &cfg()),
        moved(2, 0, BEGIN, 7, 7.0)
    );
    // Half a point is not enough: the other song has one word more in the middle of the line.
    let near = set(&[
        &["zzz"],
        &["ab cd ef tuv gh mno prs"],
        &["ab cd ef gh mno prs"],
    ]);
    assert!(
        !is_move(&read(&near, &after_first(&words, 0), &cfg())),
        "6 against 5.5"
    );
    // The song sung last wins a level score.
    assert_eq!(
        read(&a, &after_first(&words, 2), &cfg()),
        moved(2, 0, BACK, 6, 6.6)
    );
}

/// The setting `cold` tells the conductor when to say so.
#[test]
fn after_a_long_time_in_the_dark_the_song_sung_last_counts_like_any_other() {
    let room = Room::new();
    let cold = |n: usize| {
        let words = [room.talk(6 - n), room.sung(0, 3, 0, n)].concat();
        let scene = Scene {
            cold: true,
            ..dark(&words)
        };
        read(&room.set, &scene, &cfg())
    };
    assert!(!is_move(&cold(5)));
    assert_eq!(cold(6), moved(0, 3, BACK, 6, 6.0));
}

#[test]
fn after_a_blank_only_the_words_heard_since_count() {
    let room = Room::new();
    let words = room.sung(2, 0, 0, 8);
    for (recent, goes) in [(0, false), (5, false), (6, true), (99, true)] {
        let scene = Scene {
            recent,
            ..dark(&words)
        };
        assert_eq!(
            is_move(&read(&room.set, &scene, &cfg())),
            goes,
            "{recent} words since"
        );
    }
}

/// The move at the end of a slide came too early: the room still sings the slide it left.
#[test]
fn the_slide_just_left_comes_back_with_three_words_heard_since() {
    let room = Room::new();
    let words = room.sung(0, 0, 2, 8);
    let back = |recent, left| {
        let scene = Scene {
            recent,
            left,
            ..lit(&words)
        };
        read(&room.set, &scene, &cfg())
    };
    // From anywhere in it.
    assert_eq!(back(3, Some(0)), moved(0, 0, FAR, 3, 3.0));
    assert!(!is_move(&back(2, Some(0))));
    // Any other slide would need them at its opening.
    let words = room.sung(0, 0, 5, 8);
    assert!(!is_move(&read(&room.set, &lit(&words), &cfg())));
}

/// Whisper mishears sung words: two words of 4 letters or more are the same when 65 % of their
/// letters stand in the same order.
#[test]
fn a_misheard_word_counts_from_sixty_five_percent() {
    let twenty = "abcdefghijklmnopqrst";
    let set = set(&[&["zzz", "yyy", &format!("{twenty} mno")]]);
    let goes = |heard: String| {
        let words = split(&format!("{heard} mno"));
        is_move(&read(&set, &lit(&words), &cfg()))
    };
    // 13 and then 12 of 20 letters are right: 0.65 and 0.60.
    assert!(goes(format!("{}{}", &twenty[..13], "z".repeat(7))));
    assert!(!goes(format!("{}{}", &twenty[..12], "z".repeat(8))));
    // Three letters are too few to judge.
    let short = self::set(&[&["zzz", "yyy", "abcd mno", "www", "abc prs"]]);
    let goes = |text| {
        let words = split(text);
        let scene = Scene {
            expected: &[2, 4],
            ..lit(&words)
        };
        is_move(&read(&short, &scene, &cfg()))
    };
    assert!(goes("abcx mno"));
    assert!(!goes("abx prs"));
}

#[test]
fn the_windows_last_word_may_be_cut_from_three_letters_on() {
    let set = set(&[&["zzz", "yyy", "mno abcdefgh wxy", "www"]]);
    let goes = |text| {
        let words = split(text);
        is_move(&read(&set, &lit(&words), &cfg()))
    };
    assert!(goes("mno abc"));
    assert!(!goes("mno ab"));
    assert!(!goes("mno abc www"), "only the last word can be cut");
}

/// Today's rule gets a hop's text in the dark only when four words of one slide are in the window.
#[test]
fn four_words_of_any_slide_let_todays_rule_read_in_the_dark() {
    let room = Room::new();
    let heard = |n: usize| {
        let words = [room.talk(8), room.sung(2, 2, 2, 2 + n)].concat();
        read(&room.set, &dark(&words), &cfg())
    };
    assert_eq!(heard(4), Decision::Keep);
    assert_eq!(heard(3), Decision::Nothing);
    // The whole window counts here, also the words from before the blank.
    let words = room.sung(2, 2, 2, 6);
    let scene = Scene {
        recent: 0,
        ..dark(&words)
    };
    assert_eq!(read(&room.set, &scene, &cfg()), Decision::Keep);
}

/// 60 songs of 200 words are more than any set a church shows. Once with no word twice, so that every
/// heard word is compared with 12 000; once with the same small words on every slide, so that every
/// slide is a place the window may end. The limit is 10 ms as it ships, for the middle one of 200
/// windows; a build with no optimisation reads fewer and is allowed more, enough to catch a slow way.
/// The times: `cargo test --release --test reader sixty -- --nocapture`.
#[test]
fn sixty_songs_are_read_in_under_ten_milliseconds() {
    let mut seed = 5_u64;
    let mut word = || -> String {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let mut n = seed >> 20;
        (0..3 + seed % 7)
            .map(|_| {
                n /= 26;
                char::from(b'a' + (n % 26) as u8)
            })
            .collect()
    };
    let different: Vec<Vec<String>> = (0..600)
        .map(|_| (0..20).map(|_| word()).collect())
        .collect();
    let mut alike = different.clone();
    for slide in &mut alike {
        for (k, small) in ["ab", "cd", "ef", "gh", "mn"].iter().enumerate() {
            slide[k * 4 + 3] = (*small).into();
        }
    }
    let (limit, windows) = if cfg!(debug_assertions) {
        (1000, 9)
    } else {
        (10, 200)
    };
    for (name, slides) in [("different", different), ("alike", alike)] {
        let songs: Vec<Song> = slides.chunks(10).map(song).collect();
        let set = Set::new(&songs);
        let words: Vec<String> = [&slides[300][..5], &slides[599][..]].concat();
        for scene in [
            lit(&words),
            dark(&words),
            // Nothing wins: the whole window is compared again.
            Scene {
                recent: 4,
                ..dark(&words)
            },
        ] {
            let mut took: Vec<Duration> = (0..windows)
                .map(|_| {
                    let start = Instant::now();
                    std::hint::black_box(read(&set, &scene, &cfg()));
                    start.elapsed()
                })
                .collect();
            took.sort();
            let (median, worst) = (took[windows / 2], took[windows - 1]);
            let (dark, recent) = (scene.dark, scene.recent);
            println!("{name}, dark {dark}, {recent} words: median {median:?}, worst {worst:?}");
            assert!(median < Duration::from_millis(limit), "{name}: {took:?}");
        }
    }
}
