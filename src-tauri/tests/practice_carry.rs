//! Today's slides lined up with the runs of earlier days (`practice::carry`), and what is
//! expected next (`evidence::reader::Order`): every change a person can make to a set, and the hard cases,
//! then 3,000 songs changed at random and ten years of files. No lyrics here: the words are
//! drawn by a fixed rule. Files are written in a temporary folder only.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};
use voxxa_lib::evidence::reader::{Order, ReaderConfig};
use voxxa_lib::practice::carry::{line_up, place, recall};
use voxxa_lib::practice::store::{read, Kind, Run, Sung, VERSION};
use voxxa_lib::{Slide, Song};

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
        let is = line_up(&text(&old), &today);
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
