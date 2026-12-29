//! Today's slides lined up with the runs of earlier days (`practice::carry`), and what is
//! expected next (`evidence::reader::Order`): every change a person can make to a set, and the hard cases,
//! then 3,000 songs changed at random and ten years of files. No lyrics here: the words are
//! drawn by a fixed rule. Files are written in a temporary folder only.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use voxxa_lib::evidence::reader::{Order, ReaderConfig};
use voxxa_lib::practice::carry::{self, line_up, place, recall, Last};
use voxxa_lib::practice::store::{read, Kind, Run, Store, Sung, VERSION};
use voxxa_lib::{init_logger, recent_log, Slide, Song};

#[path = "common/common_words.rs"]
mod common_words;
#[path = "common/made_up.rs"]
mod made_up;
use common_words::Voice;
use made_up::made_up;

/// The slides of the first song, twelve words each: A, B, C (the chorus) and D; then E, F and so on.
fn slides<const N: usize>() -> [String; N] {
    let words = made_up(N * 12);
    std::array::from_fn(|n| words[n * 12..][..12].join(" "))
}

/// A slide with one word corrected.
fn corrected(slide: &str, at: usize) -> String {
    let mut words = Vec::from_iter(slide.split(' '));
    words[at] = "corrected";
    words.join(" ")
}

/// A slide cut in two after `at` words.
fn cut(slide: &str, at: usize) -> [String; 2] {
    let words = Vec::from_iter(slide.split(' '));
    [words[..at].join(" "), words[at..].join(" ")]
}

fn join(a: &str, b: &str) -> String {
    format!("{a} {b}")
}

fn song(slides: &[String]) -> Song {
    let slides = slides.iter().enumerate();
    Song {
        title: "Made up".into(),
        slides: slides.map(|(i, s)| Slide::new(i, s.clone())).collect(),
        sections: Vec::new(),
    }
}

fn sung(slides: impl IntoIterator<Item = usize>) -> Vec<Sung> {
    let one = |(n, slide)| Sung {
        slide,
        first: n as u64 * 9_000,
        last: n as u64 * 9_000 + 8_000,
        words: Default::default(),
    };
    slides.into_iter().enumerate().map(one).collect()
}

/// A song of these slides, sung in this order on a day of October.
fn run(day: u32, slides: &[String], order: &[usize]) -> Run {
    Run {
        v: VERSION,
        id: format!("made-up-{day}"),
        day: format!("2026-10-{day:02}"),
        kind: Kind::Service,
        title: "Made up".into(),
        by: "0.1.0, ggml-small.bin".into(),
        slides: slides.to_vec(),
        sung: sung(order.iter().copied()),
    }
}

/// The same on two days: from then on a step is sure.
fn two_days(slides: &[String], order: &[usize]) -> Vec<Run> {
    vec![run(4, slides, order), run(11, slides, order)]
}

fn known(runs: &[Run], today: &[String]) -> Order {
    recall(runs, &[song(today)]).remove(0)
}

/// What is expected after these slides were shown, the last one now; `print` is the next in print.
fn after(order: &Order, shown: &[usize], print: Option<usize>) -> (Vec<usize>, bool) {
    let mut order = order.clone();
    let next = |&slide| order.next(slide, print, &ReaderConfig::default());
    shown.iter().map(next).last().unwrap()
}

/// Each step of this way through today's slides is known, and sure.
#[track_caller]
fn sure_of(order: &Order, way: &[usize]) {
    for n in 1..way.len() {
        let (next, sure) = after(order, &way[..n], None);
        assert_eq!((next.first(), sure), (Some(&way[n]), true), "step {n}");
    }
}

/// Nothing is known of what follows any of the first `slides` slides.
fn is_new(order: &Order, slides: usize) -> bool {
    (0..slides).all(|n| after(order, &[n], None) == (vec![], false))
}

// Every change a person can make to a set. One run: A B C D C.

#[test]
fn a_slide_that_was_split_goes_on_in_its_second_half() {
    let [a, b, c, d] = slides();
    let old = [a.clone(), b.clone(), c.clone(), d.clone()];
    let [a1, a2] = cut(&a, 6);
    let today = [a1, a2, b, c, d];
    let once = known(&[run(4, &old, &[0, 1, 2, 3, 2])], &today);
    assert_eq!(after(&once, &[0], None), (vec![1], false));
    assert_eq!(after(&once, &[0, 1], None), (vec![2], false));
    let twice = known(&two_days(&old, &[0, 1, 2, 3, 2]), &today);
    sure_of(&twice, &[0, 1, 2, 3, 4, 3]);
}

#[test]
fn a_step_inside_two_joined_slides_is_none() {
    let [a, b, c, d] = slides();
    let old = [a.clone(), b.clone(), c.clone(), d.clone()];
    let order = known(&two_days(&old, &[0, 1, 2, 3, 2]), &[join(&a, &b), c, d]);
    sure_of(&order, &[0, 1, 2, 1]);
    assert_eq!(after(&order, &[0], None).0, [1]);
}

#[test]
fn a_corrected_word_changes_nothing() {
    let [a, b, c, d] = slides();
    let old = [a.clone(), b.clone(), c.clone(), d.clone()];
    let today = [a, corrected(&b, 4), c, d];
    sure_of(
        &known(&two_days(&old, &[0, 1, 2, 3, 2]), &today),
        &[0, 1, 2, 3, 2],
    );
}

#[test]
fn a_dropped_slide_is_elsewhere_and_known_again_when_it_returns() {
    let [a, b, c, d] = slides();
    let old = [a, b, c, d];
    let mut runs = two_days(&old, &[0, 1, 2, 3, 2]);
    let order = known(&runs, &old[..3]);
    sure_of(&order, &[0, 1, 2]);
    assert_eq!(after(&order, &[0, 1, 2], None), (vec![], false));
    // "Elsewhere" was right as often as A was: A is expected, and not sure.
    runs.extend([18, 25].map(|day| run(day, &old, &[0, 1, 2, 0])));
    assert_eq!(
        after(&known(&runs, &old[..3]), &[0, 1, 2], None),
        (vec![0], false)
    );
    sure_of(&known(&runs[..2], &old), &[0, 1, 2, 3, 2]);
}

#[test]
fn a_chorus_printed_twice_in_a_row_goes_on_in_its_second_copy() {
    let [a, b, c] = slides();
    let old = [a.clone(), c.clone(), b.clone()];
    for second in [c.clone(), corrected(&c, 7)] {
        let today = [a.clone(), c.clone(), second, b.clone()];
        // Nothing comes after it here, so no neighbour tells which copy it was.
        sure_of(&known(&two_days(&old, &[0, 1, 1]), &today), &[0, 1, 2]);
    }
}

#[test]
fn a_chorus_printed_twice_is_expected_where_it_comes_next_in_print() {
    let [a, b, c, d] = slides();
    let old = [a.clone(), b.clone(), c.clone(), d.clone()];
    let today = [a, b, c.clone(), d, c];
    for old in [&old[..], &today] {
        sure_of(
            &known(&two_days(old, &[0, 1, 2, 3, 2]), &today),
            &[0, 1, 2, 3, 4],
        );
    }
}

#[test]
fn a_chorus_printed_twice_and_corrected_in_one_copy_keeps_both_places() {
    let [a, b, c, d] = slides();
    let once = [a.clone(), b.clone(), c.clone(), d.clone()];
    let twice = [a.clone(), b.clone(), c.clone(), d.clone(), c.clone()];
    let new = corrected(&c, 7);
    let first = [a.clone(), b.clone(), new.clone(), d.clone(), c.clone()];
    let second = [a, b, c, d, new];
    for old in [&once[..], &twice] {
        for today in [&first, &second] {
            sure_of(
                &known(&two_days(old, &[0, 1, 2, 3, 2]), today),
                &[0, 1, 2, 3, 4],
            );
        }
    }
}

#[test]
fn a_moved_slide_keeps_the_sung_order_and_a_new_one_the_printed() {
    let [a, b, c, d, e] = slides();
    let old = [a.clone(), b.clone(), c.clone(), d.clone()];
    let order = known(&two_days(&old, &[0, 1, 2, 3, 2]), &[d, a, b, c, e]);
    sure_of(&order, &[1, 2, 3, 0, 3]);
    assert_eq!(after(&order, &[4], None), (vec![], false));
    assert_eq!(after(&order, &[4], Some(0)), (vec![0], false));
}

#[test]
fn one_or_two_words_joined_to_a_neighbour_are_a_part_of_it() {
    let [a, b, c, d, t] = slides();
    for size in [1, 2] {
        let t = &cut(&t, size)[0];
        let old = [&a, &b, t, &c, &d].map(String::clone);
        let runs = two_days(&old, &[0, 1, 2, 3, 4]);
        for today in [
            [a.clone(), b.clone(), join(t, &c), d.clone()],
            [a.clone(), join(&b, t), c.clone(), d.clone()],
        ] {
            let order = known(&runs, &today);
            sure_of(&order, &[0, 1, 2, 3]);
            assert_eq!(after(&order, &[0, 1, 2], None).0, [3]);
        }
    }
}

// The hard cases.

#[test]
fn four_or_five_words_cut_in_two_are_both_found() {
    let [a, b, s] = slides();
    for (size, at) in [(4, 2), (5, 2), (5, 3)] {
        let s = &cut(&s, size)[0];
        let old = [a.clone(), s.clone(), b.clone()];
        let [s1, s2] = cut(s, at);
        let today = [a.clone(), s1, s2, b.clone()];
        sure_of(&known(&two_days(&old, &[0, 1, 2]), &today), &[0, 1, 2, 3]);
    }
}

#[test]
fn three_words_with_one_corrected_are_found_between_their_neighbours() {
    let [a, b, s] = slides();
    let s = &cut(&s, 3)[0];
    for at in 0..3 {
        let today = [a.clone(), corrected(s, at), b.clone()];
        let old = [a.clone(), s.clone(), b.clone()];
        sure_of(&known(&two_days(&old, &[0, 1, 2]), &today), &[0, 1, 2]);
    }
}

/// A slide that was found helps the ones before it as it helps the ones behind it.
#[test]
fn two_short_slides_are_found_in_front_of_a_song_as_at_its_end() {
    let [a, b, c, s, t] = slides();
    let [s, t] = [&s, &t].map(|slide| cut(slide, 4)[0].clone());
    let new = [&s, &t].map(|slide| corrected(slide, 2));
    let [s2, t2] = &new;
    let front = [s.clone(), t.clone(), a.clone(), b.clone(), c.clone()];
    let today = [s2.clone(), t2.clone(), a.clone(), b.clone(), c.clone()];
    sure_of(
        &known(&two_days(&front, &[0, 1, 2, 3, 4]), &today),
        &[0, 1, 2, 3, 4],
    );
    let behind = [a.clone(), b.clone(), c.clone(), s, t];
    let today = [a, b, c, s2.clone(), t2.clone()];
    sure_of(
        &known(&two_days(&behind, &[0, 1, 2, 3, 4]), &today),
        &[0, 1, 2, 3, 4],
    );
}

#[test]
fn a_few_words_count_only_beside_a_slide_that_was_found() {
    let [a, b, s, e, f, g] = slides();
    let s = &cut(&s, 4)[0];
    let old = [a.clone(), b.clone(), s.clone()];
    let runs = two_days(&old, &[0, 1, 2]);
    // Two of its four words are new.
    let new = join(&cut(s, 2)[0], &cut(&g, 2)[0]);
    let beside = known(&runs, &[a.clone(), b.clone(), new.clone()]);
    sure_of(&beside, &[0, 1, 2]);
    let far = known(&runs, &[a, b, e, f, new]);
    assert_eq!(after(&far, &[0, 1], None), (vec![], false));
}

#[test]
fn of_two_copies_it_is_the_one_whose_neighbour_was_sung() {
    let [a, b, c, d] = slides();
    let old = [a.clone(), c.clone(), b.clone(), d.clone()];
    let today = [a, c.clone(), b, corrected(&c, 7), d];
    // It began with the chorus, and D came after it: that is the second copy.
    sure_of(&known(&two_days(&old, &[1, 3, 0]), &today), &[3, 4, 0]);
}

#[test]
fn two_verses_that_differ_in_a_word_are_not_two_copies() {
    let [a, c, d] = slides();
    let song = [a.clone(), c, corrected(&a, 7), d];
    // The first verse was sung twice and the second one not, though it stands before D.
    let order = known(&two_days(&song, &[0, 1, 0, 3]), &song);
    assert_eq!(after(&order, &[0, 1], None), (vec![0], true));
    assert_eq!(after(&order, &[0, 1, 0], None), (vec![3], true));
    let order = known(&two_days(&song, &[0, 1, 0, 1, 2, 3]), &song);
    assert_eq!(after(&order, &[0, 1], None), (vec![0, 2], false));
    assert_eq!(after(&order, &[0, 1, 0, 1], None), (vec![2], true));
}

#[test]
fn a_new_verse_two_words_apart_is_not_a_copy() {
    let [a, c, d] = slides();
    let new = corrected(&corrected(&a, 7), 9);
    let order = known(
        &two_days(&[a.clone(), c.clone(), d.clone()], &[0, 1, 0, 2]),
        &[a, c, new, d],
    );
    assert_eq!(after(&order, &[0, 1], None), (vec![0], true));
    assert_eq!(after(&order, &[0, 1, 0], None), (vec![3], true));
}

#[test]
fn slides_too_short_to_fit_do_not_make_a_known_song_new() {
    let [a, b, c, d] = slides();
    let song = [
        a,
        cut(&b, 2)[0].clone(),
        cut(&c, 1)[0].clone(),
        cut(&d, 2)[0].clone(),
    ];
    sure_of(
        &known(&two_days(&song, &[0, 1, 2, 3]), &song),
        &[0, 1, 2, 3],
    );
}

#[test]
fn two_songs_with_one_chorus_are_known_by_their_own_runs() {
    let [a1, a2, a3, c, b1, b2, b3] = slides();
    let (a, b) = ([a1, a2, a3, c.clone()], [b1, b2, b3, c]);
    let way = [0, 3, 1, 3, 2, 3];
    let (of_a, of_b) = (two_days(&a, &way), two_days(&b, &way));
    let both = [of_a.clone(), of_b.clone()].concat();
    let orders = recall(&both, &[song(&a), song(&b)]);
    let alone = [known(&of_a, &a), known(&of_b, &b)];
    assert_eq!(format!("{orders:?}"), format!("{alone:?}"));
    assert_eq!(after(&orders[1], &[0, 3], None), (vec![1], true));
}

#[test]
fn the_same_slides_in_two_orders_are_told_apart_once_they_differ() {
    let song: [String; 4] = slides();
    let mut runs = two_days(&song, &[0, 1, 2, 3]);
    runs.extend([18, 25].map(|day| run(day, &song, &[0, 2, 1, 3])));
    let order = known(&runs, &song);
    assert_eq!(after(&order, &[0], None), (vec![1, 2], false));
    assert_eq!(after(&order, &[0, 1], None), (vec![2], true));
    assert_eq!(after(&order, &[0, 2], None), (vec![1], true));
}

#[test]
fn what_three_slides_leave_open_the_last_one_may_tell() {
    let song: [String; 4] = slides();
    let ways: [&[usize]; 4] = [&[0, 1, 2], &[0, 1, 3], &[2, 1, 3], &[2, 1, 3]];
    let runs = Vec::from_iter((1..).zip(ways).map(|(day, way)| run(day, &song, way)));
    let order = known(&runs, &song);
    assert_eq!(after(&order, &[0, 1], None), (vec![3, 2], false));
    assert_eq!(after(&order, &[2, 1], None), (vec![3], true));
}

#[test]
fn a_medley_of_two_known_songs_is_known_but_for_the_step_between() {
    let all: [String; 8] = slides();
    let runs = [
        two_days(&all[..4], &[0, 1, 2, 3]),
        two_days(&all[4..], &[0, 1, 2, 1, 3]),
    ];
    let order = known(&runs.concat(), &all);
    sure_of(&order, &[0, 1, 2, 3]);
    sure_of(&order, &[4, 5, 6, 5, 7]);
    assert_eq!(after(&order, &[2, 3], None), (vec![], false));
    assert_eq!(after(&order, &[2, 3], Some(4)), (vec![4], false));
    // And the other way round: learned in the medley, sung alone.
    let medley = two_days(&all, &[0, 1, 2, 3, 4, 5, 6, 5, 7]);
    sure_of(&known(&medley, &all[4..]), &[0, 1, 2, 1, 3]);
}

#[test]
fn verses_in_another_order_each_week_are_expected_and_never_sure() {
    let song: [String; 4] = slides();
    let weeks = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let week = |(day, [x, y, z]): (u32, [usize; 3])| run(day, &song, &[x, 3, y, 3, z, 3]);
    let order = known(&Vec::from_iter((1..).zip(weeks).map(week)), &song);
    for verse in 0..3 {
        let (next, sure) = after(&order, &[verse, 3], None);
        assert!(next.len() == 2 && next.iter().all(|&slide| slide < 3));
        assert!(!sure);
    }
}

#[test]
fn counts_are_of_days() {
    let song: [String; 3] = slides();
    let mut same_day = two_days(&song, &[0, 1, 2]);
    same_day[1].day = same_day[0].day.clone();
    same_day[1].kind = Kind::Rehearsal;
    let once = known(&same_day, &song);
    assert_eq!(after(&once, &[0], None), (vec![1], false));
    // Right on four of five days is sure, on three of four it is not.
    let other = run(1, &song, &[0, 2, 1]);
    let days = |days: std::ops::Range<u32>| days.map(|day| run(day, &song, &[0, 1, 2]));
    let five = Vec::from_iter(days(2..6).chain([other.clone()]));
    assert_eq!(after(&known(&five, &song), &[0], None), (vec![1, 2], true));
    let four = Vec::from_iter(days(2..5).chain([other]));
    assert_eq!(after(&known(&four, &song), &[0], None), (vec![1, 2], false));
}

/// What was sung again and again on one day is expected before the next slide in print. Sure it is
/// not: that takes a second day.
#[test]
fn a_way_back_sung_twice_on_one_day_is_expected_and_not_sure() {
    let song: [String; 3] = slides();
    let expected = |way: &[usize]| {
        let order = known(&[run(4, &song, way)], &song);
        after(&order, &[1], Some(2))
    };
    assert_eq!(expected(&[0, 1, 0, 1, 0]), (vec![0, 2], false));
    assert_eq!(expected(&[0, 1, 0]), (vec![2, 0], false));
}

#[test]
fn a_repeat_is_a_step_and_the_same_slide_going_on_is_none() {
    let [a, b, c] = slides();
    let song = [a, b, c];
    let order = known(&two_days(&song, &[0, 1, 1, 2]), &song);
    assert_eq!(after(&order, &[0, 1], None).0, [1, 2]);
}

#[test]
fn ten_days_outlast_a_new_bridge_and_a_run_with_a_missed_slide() {
    let all: [String; 5] = slides();
    let mut runs = Vec::from_iter((1..=10).map(|day| run(day, &all[..4], &[0, 1, 2, 3, 2])));
    runs.push(run(11, &all, &[0, 2, 3, 4, 2]));
    let order = known(&runs, &all);
    sure_of(&order, &[0, 1, 2, 3, 2]);
    assert_eq!(after(&order, &[4], None), (vec![2], false));
}

#[test]
fn a_song_cut_to_a_half_or_a_third_is_still_known() {
    let old: [String; 9] = slides();
    let runs = two_days(&old, &[0, 1, 2, 3, 4, 5, 6, 7, 8]);
    sure_of(&known(&runs, &old[..4]), &[0, 1, 2, 3]);
    sure_of(&known(&runs, &old[..3]), &[0, 1, 2]);
}

#[test]
fn another_title_set_model_and_version_give_the_same_answer() {
    let [a, b, c, d, e, f] = slides();
    let ours = [a, b, c, d];
    let runs = two_days(&ours, &[0, 1, 2, 3, 2]);
    let mut others = runs.clone();
    for run in &mut others {
        run.title = "Another".into();
        run.by = "9.9.9, ggml-large.bin".into();
        run.id = format!("another-{}", run.id);
        run.kind = Kind::Rehearsal;
    }
    let set = [song(&[e, f]), song(&ours)];
    let there = recall(&others, &set);
    assert!(is_new(&there[0], 2));
    sure_of(&there[1], &[0, 1, 2, 3, 2]);
    assert_eq!(
        format!("{:?}", there[1]),
        format!("{:?}", known(&runs, &ours))
    );
}

// Pauses. A file holds the times, so where a song was broken off is worked out when it is read.

/// Slides heard from one second of the session to another, on a day of October.
fn timed(day: u32, kind: Kind, slides: &[String], heard: &[(usize, u64, u64)]) -> Run {
    let one = |&(slide, first, last): &(usize, u64, u64)| Sung {
        slide,
        first: first * 1_000,
        last: last * 1_000,
        words: Default::default(),
    };
    Run {
        kind,
        sung: heard.iter().map(one).collect(),
        ..run(day, slides, &[])
    }
}

#[test]
fn forty_seconds_without_a_song_break_its_history() {
    let song: [String; 5] = slides();
    let knows = |pause: u64| {
        let (third, fourth) = (18 + pause, 28 + pause);
        let heard = [
            (0, 0, 8),
            (1, 10, 18),
            (4, third, third + 8),
            (2, fourth, fourth + 8),
        ];
        let runs = [4, 11].map(|day| timed(day, Kind::Service, &song, &heard));
        known(&runs, &song)
    };
    sure_of(&knows(39), &[0, 1, 4, 2]);
    let order = knows(40);
    sure_of(&order, &[0, 1]);
    sure_of(&order, &[4, 2]);
    assert_eq!(after(&order, &[0, 1], None), (vec![], false));
}

#[test]
fn in_a_rehearsal_a_window_without_the_song_breaks_its_history() {
    let song: [String; 4] = slides();
    // The bridge, a pause, and the chorus: the band starts again.
    let heard = |pause: u64| [(3, 0, 8), (2, 8 + pause, 16 + pause)];
    let next = |kind: Kind, pause: u64| {
        let order = known(&[timed(4, kind, &song, &heard(pause))], &song);
        after(&order, &[3], None).0
    };
    assert_eq!(next(Kind::Rehearsal, 4), [2]);
    assert!(next(Kind::Rehearsal, 5).is_empty());
    assert_eq!(next(Kind::Service, 5), [2]);
}

#[test]
fn in_a_rehearsal_a_pause_breaks_no_step_that_is_printed_or_known() {
    let song: [String; 4] = slides();
    let rehearsal = |heard: &[(usize, u64, u64)]| timed(11, Kind::Rehearsal, &song, heard);
    let printed = rehearsal(&[(1, 0, 8), (2, 30, 38)]);
    assert_eq!(after(&known(&[printed], &song), &[1], None).0, [2]);
    // A service had it before: the second day makes it sure.
    let runs = [run(4, &song, &[3, 2]), rehearsal(&[(3, 0, 8), (2, 30, 38)])];
    sure_of(&known(&runs, &song), &[3, 2]);
}

// `known`: the folder of this PC, read for today's songs.

/// A folder with these runs, each in a file of its own.
fn folder(runs: &[Run]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for run in runs {
        let mut store = Store::new(dir.path().into());
        store.append(run.clone()).unwrap();
    }
    dir
}

/// What the folder knows of each of these songs: 0 it is known, 1 not heard, 2 in part.
async fn knows(dir: &TempDir, songs: &[Song]) -> Vec<u8> {
    let folder = dir.path().to_path_buf();
    let known = carry::known(songs, || Ok(folder), &Last::default(), true).await;
    known.into_iter().map(|song| song.1).collect()
}

/// One set of codes for the check, `voxxad` and the rehearsal: 0 known, 1 not heard, 2 in part. The days
/// count together.
#[tokio::test]
async fn seven_of_ten_slides_make_a_song_known_and_fewer_a_part_of_it() {
    let all: [String; 14] = slides();
    let (ours, other) = all.split_at(10);
    let songs = [song(ours), song(other)];
    let mut runs = vec![run(4, ours, &[0, 1, 2, 1])];
    for (more, code) in [(vec![3], 2), (vec![2, 3, 4, 5], 2), (vec![6], 0)] {
        runs.push(run(7 + runs.len() as u32, ours, &more));
        assert_eq!(knows(&folder(&runs), &songs).await, [code, 1]);
        assert_eq!(carry::knows(&runs, &songs), [code, 1]);
    }
    assert_eq!(knows(&folder(&[]), &songs).await, [1, 1]);
}

/// Printed after each verse, the chorus is still one slide to learn: here four in five and not seven
/// in eight, or three in five and not six in eight.
#[tokio::test]
async fn a_chorus_printed_twice_counts_once() {
    let [a, b, c, d, x] = slides();
    let printed = [&a, &x, &b, &x, &c, &x, &d, &x].map(String::clone);
    let today = [song(&printed)];
    let old = [a, b, c, d, x];
    let heard = |way: &[usize]| folder(&[run(4, &old, way)]);
    assert_eq!(knows(&heard(&[0, 4, 1, 4]), &today).await, [2]);
    assert_eq!(knows(&heard(&[0, 4, 1, 4, 2]), &today).await, [0]);
}

/// Nobody sings the credits, and the learner hears no slide of one or two words. A song with nothing
/// else can never be learned, and counts as not heard.
#[tokio::test]
async fn credits_and_short_slides_do_not_count() {
    let [a, b, c, credit] = slides();
    let mut today = song(&[a.clone(), "jadimub tolem".into(), b.clone(), c, credit]);
    today.slides[4].kind = Some("credit".into());
    let mut only_credits = today.clone();
    only_credits.slides.drain(2..4);
    only_credits.slides.remove(0);
    let songs = [today, only_credits];
    let heard = |way: &[usize]| {
        let slides = Vec::from_iter(songs[0].slides.iter().map(|slide| slide.text.clone()));
        folder(&[run(4, &slides, way)])
    };
    assert_eq!(knows(&heard(&[0, 2]), &songs).await, [2, 1]);
    assert_eq!(knows(&heard(&[0, 2, 3]), &songs).await, [0, 1]);
}

/// A slide that is off today: earlier days sang it, and no step leads there. Of a chorus that is there
/// twice it is the copy that is on. A song of which the rest was heard is known.
#[tokio::test]
async fn no_step_leads_to_a_slide_that_is_off() {
    let [a, b, c] = slides();
    let printed = [a.clone(), c.clone(), b.clone(), c.clone()];
    let mut today = song(&printed);
    let runs = two_days(&printed, &[0, 1, 2, 3]);
    let of = |today: &Song| recall(&runs, std::slice::from_ref(today)).remove(0);
    assert_eq!(after(&of(&today), &[2], None), (vec![3], true));
    today.slides[3].kind = Some("off".into());
    assert_eq!(after(&of(&today), &[2], None), (vec![1], true));
    today.slides[1].kind = Some("off".into());
    assert_eq!(after(&of(&today), &[2], None), (vec![], false));
    let mut rest = song(&[a.clone(), b, c]);
    rest.slides[1..]
        .iter_mut()
        .for_each(|x| x.kind = Some("off".into()));
    let heard = folder(&[run(4, &[a], &[0])]);
    assert_eq!(knows(&heard, &[rest]).await, [0]);
}

/// This song with these slides switched off.
fn off(slides: &[String], off: &[usize]) -> Song {
    let mut song = song(slides);
    off.iter()
        .for_each(|&i| song.slides[i].kind = Some("off".into()));
    song
}

/// The code of this song, on which the check, `voxxad` and the rehearsal, which looks only through the
/// runs of today's songs, agree.
async fn code(runs: &[Run], today: &Song) -> u8 {
    let songs = std::slice::from_ref(today);
    let codes = knows(&folder(runs), songs).await;
    assert_eq!(carry::knows(runs, songs), codes);
    assert_eq!(carry::knows(&carry::only(runs, songs), songs), codes);
    codes[0]
}

/// Somebody switches slides off in the slides app, or on again. It takes back nothing that was heard:
/// a song that is known is not asked for again. Of one that is known in part the slides that are on
/// may be enough, and where nothing is on there is nothing to ask for.
#[tokio::test]
async fn a_song_that_is_known_stays_known_when_slides_are_switched_off() {
    let all: [String; 10] = slides();
    let every = Vec::from_iter(0..10);
    let (known, part) = ([run(4, &all, &every[..7])], [run(4, &all, &every[..3])]);
    for which in [&[][..], &[2], &[7, 8, 9], &[0, 1, 2, 3, 4, 5], &every] {
        assert_eq!(code(&known, &off(&all, which)).await, 0, "{which:?}");
    }
    let says = [
        (&[][..], 2),
        (&[2], 2),
        (&every[..3], 2),
        (&every[4..], 0),
        (&every, 0),
    ];
    for (which, says) in says {
        assert_eq!(code(&part, &off(&all, which)).await, says, "{which:?}");
    }
    assert_eq!(code(&[], &off(&all, &[2])).await, 1);
    assert_eq!(code(&[], &off(&all, &every)).await, 0);
}

/// Rehearsed with a slide off that is on again on Sunday: what was heard counts then too. Only a song
/// of which too little is left is known in part, until that slide was sung.
#[tokio::test]
async fn a_slide_that_is_on_again_is_all_that_is_missing() {
    let all: [String; 10] = slides();
    let sung = Vec::from_iter((0..10).filter(|&i| i != 4));
    let runs = [run(4, &all, &sung)];
    assert_eq!(code(&runs, &off(&all, &[4])).await, 0);
    assert_eq!(code(&runs, &song(&all)).await, 0);
    let mut runs = vec![run(4, &all[..3], &[0, 2])];
    assert_eq!(code(&runs, &off(&all[..3], &[1])).await, 0);
    assert_eq!(code(&runs, &song(&all[..3])).await, 2);
    runs.push(run(5, &all[..3], &[1]));
    assert_eq!(code(&runs, &song(&all[..3])).await, 0);
}

/// Whether a run is the song's is told by all the words that are printed, off or on: not by the few that
/// are left on, which another song may share, nor against them, when the rest of the song is new.
#[tokio::test]
async fn a_switch_makes_no_run_another_songs() {
    let all: [String; 12] = slides();
    let runs = two_days(&all[..8], &[0, 1, 2, 3, 4, 5, 6, 7]);
    let today = off(&all, &[0, 1, 2, 3, 4, 5]);
    assert_eq!(code(&runs, &song(&all)).await, 2);
    assert_eq!(code(&runs, &today).await, 2);
    assert_eq!(
        after(&recall(&runs, &[today]).remove(0), &[6], None),
        (vec![7], true)
    );
    // Another song, with the chorus of this one.
    let other = [run(4, &[&all[8..], &all[..1]].concat(), &[0, 4, 1, 4])];
    assert_eq!(code(&other, &song(&all[..4])).await, 1);
    assert_eq!(code(&other, &off(&all[..4], &[1, 2, 3])).await, 1);
}

/// Somebody corrects a slide in a copy of it and switches the old one off: what was heard of the old one
/// was heard of the copy.
#[tokio::test]
async fn a_corrected_copy_of_a_slide_that_is_off_is_known() {
    let printed: [String; 3] = slides();
    let runs = two_days(&printed, &[0, 1, 2]);
    let [a, b, c] = printed;
    let copy = corrected(&corrected(&b, 5), 9);
    let today = off(&[a, b, copy, c], &[1]);
    assert_eq!(code(&runs, &today).await, 0);
    let order = recall(&runs, &[today]).remove(0);
    assert_eq!(after(&order, &[0], None), (vec![2], true));
    assert_eq!(after(&order, &[0, 2], None), (vec![3], true));
}

/// The disk sleeps, or the folder is on a PC that is off. A start waits two seconds and goes on, with
/// what was read last; the first time that is nothing, and still there is an answer for each song.
#[tokio::test]
async fn a_folder_that_hangs_is_left_after_two_seconds() {
    let all: [String; 6] = slides();
    let (ours, other) = all.split_at(3);
    let songs = [song(ours), song(other)];
    let dir = folder(&[run(4, ours, &[0, 2, 1])]);
    let last = Last::default();
    // The folder answers when its sender is gone.
    let ask = |hangs: Option<mpsc::Receiver<()>>| {
        let dir = dir.path().to_path_buf();
        let folder = move || {
            let _ = hangs.map(|hangs| hangs.recv());
            Ok(dir)
        };
        carry::known(&songs, folder, &last, true)
    };
    let [(one, first), (two, second)] = [mpsc::channel(), mpsc::channel()];
    let began = Instant::now();
    let nothing = ask(Some(first)).await;
    let took = began.elapsed().as_millis();
    assert!((2_000..4_000).contains(&took), "{took} ms");
    assert_eq!([nothing[0].1, nothing[1].1], [1, 1]);
    assert!(is_new(&nothing[0].0, 3));
    let read = ask(None).await;
    assert_eq!([read[0].1, read[1].1], [0, 1]);
    let held = ask(Some(second)).await;
    assert_eq!(format!("{held:?}"), format!("{read:?}"));
    drop((one, two));
}

/// `church.json` names a folder that is gone, or the folder cannot be listed: that is not an empty
/// memory. A folder that is not there yet is one.
#[tokio::test]
async fn a_folder_that_cannot_be_read_takes_nothing_away() {
    let ours: [String; 3] = slides();
    let songs = [song(&ours)];
    let (dir, last) = (folder(&[run(4, &ours, &[0, 2, 1])]), Last::default());
    let ask = |folder: Result<PathBuf, String>| carry::known(&songs, || folder, &last, true);
    let read = ask(Ok(dir.path().into())).await;
    assert_eq!(read[0].1, 0);
    let no_folder = dir.path().join("no-folder");
    std::fs::write(&no_folder, "").unwrap();
    for gone in [Err("church.json: made up".into()), Ok(no_folder)] {
        assert_eq!(format!("{:?}", ask(gone).await), format!("{read:?}"));
    }
    let new = ask(Ok(dir.path().join("new"))).await;
    assert!(new[0].1 == 1 && is_new(&new[0].0, 3));
}

/// Another program holds one file while voxxa reads, as a backup does: what was read of it before
/// counts on, beside all that can be read now. A line that is damaged for good holds nothing up.
#[tokio::test]
async fn a_file_that_cannot_be_read_takes_nothing_away() {
    let all: [String; 6] = slides();
    let (ours, other) = all.split_at(3);
    let songs = [song(ours), song(other)];
    let (dir, last) = (tempfile::tempdir().unwrap(), Last::default());
    let path = |day: u32| {
        dir.path()
            .join(format!("sung-2026-10-{day:02}-{day}.jsonl"))
    };
    let save =
        |day, run: Run| std::fs::write(path(day), serde_json::to_vec(&run).unwrap()).unwrap();
    let ask = || {
        let folder = dir.path().to_path_buf();
        carry::known(&songs, || Ok(folder), &last, true)
    };
    std::fs::write(path(1), "{\"v\":1,").unwrap();
    // The same day twice, the second time without its end.
    let whole = run(4, ours, &[0, 2, 1]);
    let sung = whole.sung[..1].to_vec();
    save(
        5,
        Run {
            sung,
            ..whole.clone()
        },
    );
    save(4, whole);
    save(11, run(11, ours, &[0]));
    let read = ask().await;
    assert_eq!([read[0].1, read[1].1], [0, 1]);
    // On every system a folder in its place is a file that cannot be read.
    std::fs::rename(path(4), dir.path().join("held")).unwrap();
    std::fs::create_dir(path(4)).unwrap();
    assert_eq!(format!("{:?}", ask().await), format!("{read:?}"));
    save(18, run(18, other, &[0, 1, 2]));
    let more = ask().await;
    assert_eq!(format!("{:?}", more[0]), format!("{:?}", read[0]));
    assert_eq!(more[1].1, 0, "what was sung since then counts");
    // When all can be read, the folder alone says it: a day that a person moved out is gone.
    std::fs::remove_file(path(1)).unwrap();
    std::fs::remove_dir(path(4)).unwrap();
    let now = ask().await;
    assert_eq!([now[0].1, now[1].1], [2, 0]);
}

/// A power cut left half a line in one file.
#[tokio::test]
async fn a_damaged_line_costs_only_itself() {
    let ours: [String; 3] = slides();
    let dir = folder(&[run(4, &ours, &[0, 2, 1])]);
    std::fs::write(dir.path().join("sung-2026-10-11-1000.jsonl"), "{\"v\":1,").unwrap();
    assert_eq!(knows(&dir, &[song(&ours)]).await, [0]);
}

/// The help file holds the log. A count or a fixed sentence is all that it says of the folder, however
/// the reading went: no path, no file, no title and no word.
#[tokio::test]
async fn the_log_of_the_reading_names_nothing() {
    init_logger();
    let ours: [String; 3] = slides();
    let dir = folder(&[run(4, &ours, &[0, 2, 1])]);
    std::fs::write(dir.path().join("sung-2026-10-11-1000.jsonl"), "{\"v\":1,").unwrap();
    let no_folder = dir.path().join("no-folder");
    std::fs::write(&no_folder, "").unwrap();
    for folder in [Ok(dir.path().into()), Ok(no_folder), Err("made up".into())] {
        carry::known(&[song(&ours)], || folder, &Last::default(), true).await;
    }
    let log = recent_log().into_iter();
    let told = log.filter_map(|line| Some(line.split_once("[PRACTICE] ")?.1.to_string()));
    let told = BTreeSet::from_iter(told);
    let failed = "earlier days could not be read: what was read last counts";
    assert!(told.contains("1 earlier songs read, 1 lines skipped"));
    assert!(told.contains(failed));
    let count = |line: &str| {
        let words = line
            .split(' ')
            .map(|word| word.parse::<usize>().map_or(word, |_| "n"));
        Vec::from_iter(words).join(" ")
    };
    let other = |line: &&String| count(line) != "n earlier songs read, n lines skipped";
    assert!(
        told.iter().filter(other).all(|line| line == failed),
        "{told:?}"
    );
}

/// The thread that writes the last song after Off holds `last`. A start right after Off waits for it,
/// for one second at most; in Manual a learner is at work and not at its end, and nobody waits.
#[tokio::test]
async fn the_last_song_before_off_counts() {
    let ours: [String; 3] = slides();
    let songs = [song(&ours)];
    // The thread is done before the start reads, or 300 ms after it began to; then in Manual.
    for (late, idle) in [(0, true), (300, true), (300, false)] {
        let (dir, last) = (folder(&[]), Last::default());
        let (path, held, run) = (
            dir.path().to_path_buf(),
            last.clone(),
            run(4, &ours, &[0, 1]),
        );
        let writes = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(late));
            Store::new(path).append(run).unwrap();
            drop(held);
        });
        std::thread::sleep(Duration::from_millis(if late == 0 { 200 } else { 0 }));
        let path = dir.path().to_path_buf();
        let known = carry::known(&songs, || Ok(path), &last, idle).await;
        assert_eq!(is_new(&known[0].0, 3), !idle, "{late} ms, {idle}");
        writes.join().unwrap();
    }
    // A disk that hangs in that thread costs half of the time, and the folder is read all the same.
    let (dir, last) = (folder(&[run(4, &ours, &[0, 1])]), Last::default());
    let (_held, path, began) = (last.clone(), dir.path().to_path_buf(), Instant::now());
    let known = carry::known(&songs, || Ok(path), &last, true).await;
    let took = began.elapsed().as_millis();
    assert!((1_000..2_000).contains(&took), "{took} ms");
    assert!(!is_new(&known[0].0, 3));
}

/// The slides as a set has them.
fn text(song: &[Vec<String>]) -> Vec<String> {
    song.iter().map(|words| words.join(" ")).collect()
}

#[test]
fn a_song_nobody_sang_is_new_beside_a_hundred_known_ones() {
    let mut voice = Voice::new(5);
    let song_of = |voice: &mut Voice| {
        let slides = 4 + voice.below(9);
        text(&voice.song(slides))
    };
    let known: Vec<Run> = (0..100)
        .map(|_| {
            let slides = song_of(&mut voice);
            run(4, &slides, &Vec::from_iter(0..slides.len()))
        })
        .collect();
    let new = Vec::from_iter((0..50).map(|_| song(&song_of(&mut voice))));
    for (n, (order, song)) in recall(&known, &new).iter().zip(&new).enumerate() {
        assert!(is_new(order, song.slides.len()), "new song {n}");
    }
}

/// The runs that are of none of today's songs may be left out, and every answer stays the same: also of
/// a song whose slides were changed since.
#[test]
fn what_is_known_of_todays_songs_is_in_their_own_runs() {
    let mut voice = Voice::new(32);
    let old = Vec::from_iter((0..40).map(|_| {
        let slides = 4 + voice.below(9);
        voice.song(slides)
    }));
    let days = (1..=3).flat_map(|day| old.iter().map(move |song| (day, text(song))));
    let runs = days.map(|(day, slides)| run(day, &slides, &Vec::from_iter(0..slides.len() / 2)));
    let runs = Vec::from_iter(runs);
    let today = Vec::from_iter(old[..5].iter().map(|old| {
        let new = changed(&mut voice, old).into_iter();
        let words = |slide: Vec<Word>| Vec::from_iter(slide.into_iter().map(|word| word.0));
        song(&text(&Vec::from_iter(new.map(words))))
    }));
    let ours = carry::only(&runs, &today);
    assert!((5..60).contains(&ours.len()), "{} runs", ours.len());
    assert_eq!(carry::knows(&ours, &today), carry::knows(&runs, &today));
    let all = |runs: &[Run]| format!("{:?}", recall(runs, &today));
    assert!(all(&ours) == all(&runs));
}

/// A word of a changed song, and the old slide it is from.
type Word = (String, Option<usize>);

/// One word in eight corrected; of the slides 8 % dropped, 17 % cut in two, 10 % joined to the one
/// before; after 5 % a new one; and in every fifth song one slide moved.
fn changed(voice: &mut Voice, old: &[Vec<String>]) -> Vec<Vec<Word>> {
    let mut new: Vec<Vec<Word>> = Vec::new();
    for (n, slide) in old.iter().enumerate() {
        let mut words = Vec::from_iter(slide.iter().map(|word| (word.clone(), Some(n))));
        for word in &mut words {
            if voice.chance(1.0 / 8.0) {
                word.0 = format!("{}corrected", word.0);
            }
        }
        match voice.below(100) {
            0..8 => continue,
            8..25 if words.len() > 3 => {
                let second = words.split_off(words.len() / 2);
                new.extend([words, second]);
            }
            25..35 if !new.is_empty() => new.last_mut().unwrap().extend(words),
            _ => new.push(words),
        }
        if voice.chance(0.05) {
            new.push(voice.words(8).into_iter().map(|w| (w, None)).collect());
        }
    }
    if new.len() > 2 && voice.chance(0.2) {
        let slide = new.remove(voice.below(new.len()));
        new.insert(voice.below(new.len() + 1), slide);
    }
    new
}

/// Of the old slides that still have words in today's song at least 97 % are found, and at most
/// 1 % are taken for a slide with other words. A verse that is another one but for a word or two
/// counts on its own: which of them it is, a corrected word can hide.
#[test]
fn m0_three_thousand_songs_changed_at_random() {
    let mut voice = Voice::new(1919);
    let [mut all, mut found, mut other, mut near] = [0; 4];
    for _ in 0..3_000 {
        let slides = 4 + voice.below(9);
        let old = voice.song(slides);
        let new = changed(&mut voice, &old);
        let today = Vec::from_iter(
            (new.iter()).map(|slide| Vec::from_iter(slide.iter().map(|word| word.0.clone()))),
        );
        let sung = sung(0..old.len());
        let is = line_up(&text(&old), &today, &today);
        let placed = is.map_or(Vec::new(), |is| place(&is, &sung));
        for (n, words) in old.iter().enumerate() {
            let from = |slide: &[Word], is: &dyn Fn(usize) -> bool| {
                slide.iter().any(|word| word.1.is_some_and(is))
            };
            if !new.iter().any(|slide| from(slide, &|k| k == n)) {
                continue;
            }
            // The slides it is; none of its own when it goes on in the one before.
            let own = |x: &&(&Sung, Option<usize>)| x.0.slide == n;
            let mut is = Vec::from_iter(placed.iter().filter(own).map(|x| x.1));
            if is.is_empty() {
                let before = placed.iter().rfind(|x| x.0.slide < n);
                is.extend(before.map(|x| x.1));
            }
            let is = BTreeSet::from_iter(is.into_iter().flatten());
            let right = |&j: &usize| from(&new[j], &|k| old[k] == *words);
            let alike = |&j: &usize| {
                let same = words.iter().filter(|w| today[j].contains(w)).count();
                5 * same >= 3 * words.len().min(today[j].len())
            };
            all += 1;
            found += usize::from(is.iter().any(right));
            near += usize::from(is.iter().any(|j| !right(j) && alike(j)));
            other += usize::from(is.iter().any(|j| !right(j) && !alike(j)));
        }
    }
    let share = |n: usize| 100.0 * n as f64 / all as f64;
    let [found, other, near] = [found, other, near].map(share);
    println!("changed at random: {all} slides, found {found:.2} %, other words {other:.2} %, near {near:.2} %");
    assert!(found >= 97.0, "found {found:.2} %");
    assert!(other <= 1.0, "other words {other:.2} %");
    assert!(near <= 2.0, "near {near:.2} %");
}

/// So many services of five songs, out of a hundred, each in a file of its own; then ten of them are
/// today's set. How long it takes to read the files and to line them up.
fn m6(files: usize) -> Duration {
    let mut voice = Voice::new(6);
    let songs = Vec::from_iter((0..100).map(|_| {
        let slides = 4 + voice.below(9);
        text(&voice.song(slides))
    }));
    let folder = tempfile::tempdir().unwrap();
    for file in 0..files {
        let mut lines = String::new();
        for n in 0..5 {
            // The first ten come in turn, so that all of today's songs have a day.
            let of = if n == 0 { file % 10 } else { voice.below(100) };
            let slides = &songs[of];
            let mut run = run(1, slides, &Vec::from_iter(0..slides.len()));
            (run.id, run.day) = (format!("{file}-{n}"), format!("day {file}"));
            lines += &(serde_json::to_string(&run).unwrap() + "\n");
        }
        let name = format!("sung-2026-10-04-{}.jsonl", 1_000_000 + file);
        std::fs::write(folder.path().join(name), lines).unwrap();
    }
    let today = Vec::from_iter(songs[..10].iter().map(|slides| song(slides)));
    let start = Instant::now();
    let (runs, bad) = read(folder.path(), None);
    let reading = start.elapsed().as_millis();
    let orders = recall(&runs, &today);
    let took = start.elapsed();
    assert_eq!((runs.len(), bad.len()), (files * 5, 0));
    let new = |(order, song): (&Order, &Song)| is_new(order, song.slides.len());
    assert!(!orders.iter().zip(&today).any(new));
    let all = took.as_millis();
    println!("ten years: {files} files in {all} ms, {reading} of them to read");
    took
}

/// The small form: a hundredth of the work of the full one, with a limit that only a rule gone wild
/// breaks.
#[test]
fn m6_twenty_files_are_lined_up_soon() {
    assert!(m6(20) < Duration::from_secs(10));
}

/// The full one: ten years of files. By hand, in a release build, on the PC that will run voxxa:
/// `cargo test --release --features cli --test practice_carry -- --ignored --nocapture`.
#[test]
#[ignore = "a time that only a release build on the PC that runs voxxa tells"]
fn m6_ten_years_of_files_are_lined_up_in_a_second() {
    assert!(m6(1_000) < Duration::from_secs(1));
}
