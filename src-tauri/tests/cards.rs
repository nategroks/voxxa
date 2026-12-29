//! What the window says of the PC's graphics card, on made-up lists of cards and made-up answers: no
//! card and no model is needed here.

use std::io::ErrorKind::{Other, TimedOut};
use voxxa_lib::transcription::cards::{self, best, card, found, heard, named, Card, Found};
use voxxa_lib::transcription::gpu::Said;

const NVIDIA: (&str, &str) = (
    "NVIDIA GeForce GTX 960",
    r"PCI\VEN_10DE&DEV_1401&SUBSYS_00000000&REV_A1",
);
const INTEL: (&str, &str) = (
    "Intel(R) UHD Graphics 630",
    r"PCI\VEN_8086&DEV_3E92&SUBSYS_00000000&REV_00",
);
const AMD: (&str, &str) = (
    "AMD Radeon RX 6600",
    r"PCI\VEN_1002&DEV_73FF&SUBSYS_00000000&REV_C7",
);
const VIRTUAL: (&str, &str) = (
    "A virtual display",
    r"PCI\VEN_1234&DEV_1111&SUBSYS_00000000",
);
const BASIC: &str = "Microsoft Basic Display Adapter";

fn pc(list: &[(&str, &str)]) -> Option<Card> {
    best(
        (list.iter())
            .map(|(n, id)| (n.to_string(), id.to_string()))
            .collect(),
    )
}

/// The page for a PC with `list` whose model did not end on the card, after the helper `said` so.
fn after(said: &[Said], list: &[(&str, &str)]) -> Found {
    found(false, said, "", pc(list).as_ref())
}

/// What the page says, and of which card, when the helper `said` so of the card that it `ran` on.
fn page(on_card: bool, said: Said, ran: &str, list: &[(&str, &str)]) -> (Found, String) {
    let what = found(on_card, &[said], ran, pc(list).as_ref());
    (what, named(what, ran, pc(list)).unwrap_or_default())
}

const FAILED: Said = Err(Other);
const HUNG: Said = Err(TimedOut);

#[test]
fn a_model_on_the_card_is_a_card_that_works() {
    for said in [&[Ok(800)][..], &[FAILED, Ok(200)], &[Ok(900), Ok(700)]] {
        assert_eq!(found(true, said, "", pc(&[NVIDIA]).as_ref()), Found::Works);
    }
    // The list only names a card: where it has none, the trial still counts.
    assert_eq!(found(true, &[Ok(200)], "", None), Found::Works);
}

#[test]
fn a_card_that_ran_nothing_needs_a_driver_if_it_is_one_we_know() {
    for one in [NVIDIA, INTEL, AMD] {
        assert_eq!(after(&[FAILED], &[one]), Found::Driver);
        assert_eq!(after(&[FAILED, FAILED, FAILED], &[one]), Found::Driver);
    }
    for none in [&[][..], &[VIRTUAL], &[(BASIC, VIRTUAL.1)]] {
        assert_eq!(after(&[FAILED], none), Found::None);
    }
}

#[test]
fn a_card_that_ran_too_long_is_too_slow_whatever_the_list_says() {
    assert_eq!(after(&[Ok(801)], &[INTEL]), Found::Slow);
    assert_eq!(after(&[FAILED, Ok(2500)], &[]), Found::Slow);
    assert_eq!(after(&[Ok(900), FAILED], &[NVIDIA]), Found::Slow);
}

/// The limit is one for all the models: past it nobody knows what a smaller one would have done.
#[test]
fn a_check_that_ran_into_its_limit_is_not_a_verdict_on_the_card() {
    assert_eq!(after(&[HUNG], &[NVIDIA]), Found::Busy);
    assert_eq!(after(&[Ok(900), HUNG], &[NVIDIA]), Found::Busy);
    assert_eq!(after(&[FAILED, HUNG], &[]), Found::Busy);
    // The helper passed, and the card failed later: the processor listens until the next one is there.
    let refused = heard(3, Some(0), vec![Ok(200)]);
    assert_eq!(after(&refused, &[NVIDIA]), Found::Busy);
    // The limit was over between two models: the second was never asked.
    let half = heard(2, None, vec![Ok(2500)]);
    assert_eq!(after(&half, &[NVIDIA]), Found::Busy);
    let whole = heard(2, None, vec![Ok(2500), Ok(900)]);
    assert_eq!(after(&whole, &[NVIDIA]), Found::Slow);
}

#[test]
fn of_two_cards_the_one_with_its_own_memory_is_named() {
    for list in [
        &[INTEL, NVIDIA][..],
        &[NVIDIA, INTEL],
        &[INTEL, NVIDIA, NVIDIA],
    ] {
        assert_eq!(pc(list).unwrap().name, NVIDIA.0);
    }
    assert_eq!(pc(&[INTEL, AMD]).unwrap().name, AMD.0);
    assert_eq!(pc(&[VIRTUAL, INTEL]).unwrap().name, INTEL.0);
    assert!(pc(&[VIRTUAL]).is_none());
}

/// A card without its driver is not there for the trial: that runs on the other one, and says so.
#[test]
fn of_two_cards_the_page_speaks_of_the_one_the_trial_ran_on() {
    let is = |found, name: &str| (found, name.to_string());
    let two = [INTEL, (BASIC, NVIDIA.1)];
    // Too slow, but only because the good one was not there: its driver is what helps.
    let slow = page(false, Ok(900), INTEL.0, &two);
    assert_eq!(slow, is(Found::Driver, "NVIDIA"));
    let slow = page(false, Ok(900), INTEL.0, &[INTEL, NVIDIA]);
    assert_eq!(slow, is(Found::Driver, NVIDIA.0));
    let works = page(true, Ok(200), INTEL.0, &two);
    assert_eq!(works, is(Found::Works, INTEL.0));
    // Nothing ran on either: the one with its own memory, as before.
    let none = page(false, FAILED, "", &[INTEL, NVIDIA]);
    assert_eq!(none, is(Found::Driver, NVIDIA.0));
    // The good one ran, and is too slow: no driver helps. An older driver leaves the maker out.
    for ran in [NVIDIA.0, "GeForce GTX 960"] {
        let slow = page(false, Ok(900), ran, &[INTEL, NVIDIA]);
        assert_eq!(slow, is(Found::Slow, ran));
    }
    for one in [NVIDIA, INTEL, AMD] {
        assert_eq!(page(false, Ok(900), one.0, &[one]), is(Found::Slow, one.0));
    }
    let old = ("Radeon RX 580 Series", AMD.1);
    let slow = page(false, Ok(900), old.0, &[INTEL, old]);
    assert_eq!(slow, is(Found::Slow, old.0));
}

/// Without its driver a card runs on Windows' own, under a name that helps nobody.
#[test]
fn a_card_without_its_driver_is_named_by_its_maker() {
    let bare = |id| card(BASIC, id).unwrap().name;
    assert_eq!(bare(NVIDIA.1), "NVIDIA");
    assert_eq!(bare(AMD.1), "AMD");
    assert_eq!(bare(INTEL.1), "Intel");
    assert_eq!(card("3D-Videocontroller", NVIDIA.1).unwrap().name, "NVIDIA");
    assert_eq!(card("", NVIDIA.1).unwrap().name, "NVIDIA");
    // An older name without the maker in it is the card's all the same.
    assert_eq!(
        card("Radeon RX 580 Series", AMD.1).unwrap().name,
        "Radeon RX 580 Series"
    );
}

#[test]
fn a_driver_comes_from_the_maker_of_the_card_and_from_nowhere_else() {
    let of = |one| pc(&[one]).unwrap().page;
    assert!(of(NVIDIA).starts_with("https://www.nvidia.com/"));
    assert!(of(AMD).starts_with("https://www.amd.com/"));
    assert!(of(INTEL).starts_with("https://www.intel.com/"));
}

/// The real list of this PC, whatever it holds: read without a fault, each card once, in a remote session
/// too. `--nocapture` shows it.
#[test]
fn the_list_of_this_pc_can_be_read() {
    let list = cards::displays();
    for (name, id) in &list {
        println!("{name} | {id}");
        assert!(!name.contains('\0') && !id.contains('\0'));
        assert!(id.starts_with("PCI"));
    }
    let mut ids: Vec<_> = list.iter().map(|(_, id)| id).collect();
    ids.dedup();
    assert_eq!(ids.len(), list.len());
    println!("the card to name: {:?}", best(list));
}
