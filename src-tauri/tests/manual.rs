//! A hand move puts voxxa in Manual (`voxxa_lib::position::manual`), through the pure step
//! over a real `Sent`. No app, no presenter. The tests read the flags' `kind`,
//! `cause`, `action` and the length limits only, never the words.
//!
//! `Sent::follow` writes the process-wide `MANUAL` mirror; no test here reads it (that is
//! `tests/manual_flag.rs`, a binary of its own).

use voxxa_lib::flags::{Flag, ManualBy, MAX_DETAIL, MAX_TEXT};
use voxxa_lib::position::manual::{enter_manual, refused, rolls_back, timed_out};
use voxxa_lib::position::{Baseline, HELD_MSG, MOVED_MSG, TIMEOUT_MSG, UNCERTAIN_MSG, UNREAD_MSG};
use voxxa_lib::{Action, CtlError, Sent};

/// The `manual` flag with `cause`, offering the big button, inside the limits.
fn assert_manual(flag: Option<Flag>, cause: &str) {
    let flag = flag.expect("a manual flag");
    assert_eq!(
        (flag.kind, flag.cause, flag.action),
        ("manual", Some(cause), Some("listen"))
    );
    assert!(flag.text.chars().count() <= MAX_TEXT);
    let detail = flag.detail.unwrap_or_default();
    assert!(detail.chars().count() <= MAX_DETAIL);
}

#[test]
fn a_hand_move_while_following_enters_manual_with_the_moved_flag_once() {
    // Next, Back one or a song jump from the screen (source 2) while a session runs and
    // voxxa follows: STOP, and the `manual` flag with cause `moved`.
    let mut sent = Sent::default();
    let (code, flag) = enter_manual(&mut sent, 3, 2, true, ManualBy::Moved);
    assert_eq!((code, sent.following()), (3, 2), "STOP on");
    assert_manual(flag, "moved");
    // Already in Manual: the next hand move adds no line and no flag.
    let again = enter_manual(&mut sent, 3, 2, true, ManualBy::Moved);
    assert_eq!(again, (0, None));
    assert_eq!(sent.following(), 2);
}

#[test]
fn a_stop_press_while_following_raises_the_flag_with_cause_stop_once() {
    // A STOP press (the screen, source 2) raises the same flag with cause `stop`. A second
    // press is still the operator's STOP line, with no second flag.
    let mut sent = Sent::default();
    let (code, flag) = enter_manual(&mut sent, 3, 2, true, ManualBy::Stop);
    assert_eq!((code, sent.following()), (3, 2));
    assert_manual(flag, "stop");
    let again = enter_manual(&mut sent, 3, 0, true, ManualBy::Stop);
    assert_eq!(again, (3, None), "the STOP line, no second flag");
}

#[test]
fn other_songs_while_following_enter_manual_once_and_while_off_change_nothing() {
    // A set that goes in while voxxa follows stops it first, so no line heard next moves a
    // slide by itself. In Manual already, and with no session, nothing more is said or written.
    let mut sent = Sent::default();
    let (code, flag) = enter_manual(&mut sent, 3, 2, true, ManualBy::Songs);
    assert_eq!((code, sent.following()), (3, 2), "STOP on");
    assert_manual(flag, "songs");
    let again = enter_manual(&mut sent, 3, 2, true, ManualBy::Songs);
    assert_eq!((again, sent.following()), ((0, None), 2));
    let mut off = Sent::default();
    let load = enter_manual(&mut off, 3, 2, false, ManualBy::Songs);
    assert_eq!((load, off.following()), ((0, None), 0), "a load while Off");
}

#[test]
fn a_move_made_in_the_app_enters_manual_and_the_probes_loss_raises_no_flag() {
    // Source 4, the presentation app: STOP and `moved`, as for a hand move through voxxa. Source 3,
    // the probe's STOP on a lost app, in the same state: STOP, and no `manual` flag (its flag is
    // `presenter_lost`).
    let mut sent = Sent::default();
    let (code, flag) = enter_manual(&mut sent, 3, 4, true, ManualBy::Moved);
    assert_eq!((code, sent.following()), (3, 2));
    assert_manual(flag, "moved");
    let mut sent = Sent::default();
    let (code, flag) = enter_manual(&mut sent, 3, 3, true, ManualBy::Stop);
    assert_eq!((code, sent.following(), flag), (3, 2, None));
}

#[test]
fn a_rearm_raises_no_flag() {
    // Op 4 (Off then Songs, the big button) clears STOP and raises nothing.
    let mut sent = Sent::default();
    sent.follow(3);
    let (code, flag) = enter_manual(&mut sent, 4, 2, true, ManualBy::Stop);
    assert_eq!((code, sent.following(), flag), (4, 0, None));
}

#[test]
fn while_off_a_hand_move_changes_nothing_and_a_stop_press_still_stops_with_no_flag() {
    // With no session, a hand move is the move only, so
    // Next and Back keep going through the conductor. A STOP press (F20, the key test) still sets
    // STOP, as today. Neither raises a flag.
    let mut sent = Sent::default();
    let moved = enter_manual(&mut sent, 3, 0, false, ManualBy::Moved);
    assert_eq!((moved, sent.following()), ((0, None), 0));
    let (code, flag) = enter_manual(&mut sent, 3, 0, false, ManualBy::Stop);
    assert_eq!((code, sent.following(), flag), (3, 2, None));
}

#[test]
fn under_the_watchdogs_hold_a_hand_move_still_enters_manual() {
    // The watchdog's hold (`following()` 1) is not Manual: a hand move stops and says so.
    let mut sent = Sent::default();
    sent.follow(5);
    let (code, flag) = enter_manual(&mut sent, 3, 1, true, ManualBy::Moved);
    assert_eq!((code, sent.following()), (3, 2));
    assert_manual(flag, "moved");
}

#[test]
fn a_refusal_for_a_failed_read_holds_and_one_over_a_hand_move_asks_for_manual() {
    // `reason_code` 5 (the check could not read the app) sets `position_uncertain`, and
    // that stops every automatic Goto; 4 (moved in the app) returns true, the caller's
    // cue for Manual, and leaves the position as it was; 1 to 3 do neither.
    let mut sent = Sent::default();
    assert!(!refused(&mut sent, 5));
    assert!(sent.position_uncertain(), "5 holds");
    let mut sent = Sent::default();
    assert!(refused(&mut sent, 4));
    assert!(!sent.position_uncertain(), "4 leaves the position");
    for code in 1..=3 {
        let mut sent = Sent::default();
        assert!(!refused(&mut sent, code), "{code}");
        assert!(!sent.position_uncertain(), "{code}");
    }
}

/// A conductor Goto, as the loop sends one.
fn goto() -> Action {
    Action::Goto {
        song_index: 0,
        slide_in_song: 1,
        global_index: 1,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: "Alpha Hymn".into(),
    }
}

#[test]
fn only_a_blank_refused_for_a_failed_read_is_taken_back() {
    // A conductor Blank refused with code 5 never went, so the conductor
    // takes it back and blanks again by its own rule. One refused over a hand move (4) is not
    // retried over the operator's slide; codes 1 to 3 and any other move are left as they are.
    assert!(rolls_back(5, &Action::Blank));
    for code in 1..=4 {
        assert!(!rolls_back(code, &Action::Blank), "{code}");
    }
    assert!(!rolls_back(5, &Action::Unblank));
    assert!(!rolls_back(5, &goto()));
}

#[test]
fn only_a_send_with_no_reply_in_time_counts_as_a_timeout() {
    // A listening-loop send whose request got no reply in time counts as
    // one timeout, read in the error as the listening loop sees it (`presenter: network error: …`).
    // A refused send, a hold, the check's failed read, a hand move and a sent move do not.
    let wrapped = |msg: &str| Err(format!("presenter: network error: {msg}"));
    assert!(timed_out(&wrapped(TIMEOUT_MSG)));
    let refused_send = "error sending request for url (http://127.0.0.1:5506/)";
    assert!(!timed_out(&wrapped(refused_send)));
    for msg in [HELD_MSG, UNREAD_MSG, MOVED_MSG, UNCERTAIN_MSG] {
        assert!(!timed_out(&Err(format!("presenter: {msg}"))), "{msg}");
    }
    assert!(!timed_out(&Ok(())));
}

/// The check's read fails over `record`, `after_send` refuses with 5 and stores `Sent`'s mark
/// count in the record; `between` runs on `Sent`; then the probe's next clean read and the app
/// sink's `reread`. Is the position still uncertain?
fn held_after_the_next_clean_read(between: impl FnOnce(&mut Sent)) -> bool {
    let mut record = Baseline::<u32>::default();
    record.adopt(Some(1));
    let mut sent = Sent::default();
    let failed = Err(CtlError::Other("no reply".into()));
    assert!(record.check(failed).is_err());
    refused(&mut sent, 5);
    record.mark(&sent);
    between(&mut sent);
    let answer = record.seen(record.ticket(), Ok(Some(1))).unwrap();
    sent.reread(answer.reread.expect("the clean read answers it"));
    sent.position_uncertain()
}

#[test]
fn a_clean_read_lifts_the_checks_hold_only_while_no_mark_came_since() {
    // The probe's clean read lifts the hold the check set. A raw
    // step's confirm at a song boundary clears that hold but leaves `unread`; a past-the-song
    // target then marks the position again: that later hold is not the check's, so the clean read
    // confirms nothing and the hold waits for a person.
    assert!(!held_after_the_next_clean_read(|_| {}), "the check's own");
    let later_mark = |sent: &mut Sent| {
        sent.confirm_position();
        sent.mark_position_uncertain();
    };
    assert!(held_after_the_next_clean_read(later_mark), "a later one");
}

/// What the check says over `record` for a reading of slide `out`: `Ok`, or the refusal's text.
fn checked(record: &mut Baseline<u32>, out: u32) -> Result<(), String> {
    record.check(Ok(Some(out))).map_err(|e| e.to_string())
}

#[test]
fn a_move_with_no_reply_in_time_leaves_no_baseline_and_sets_no_hold() {
    // After voxxa's own move request got no reply in time, `forget` keeps
    // no baseline, so a reading of the slide FreeShow put up late is neither a hand move nor a
    // refusal; it sets no `lost`, since the probe's next clean ask decides. A latch
    // already set still reports, for the ask that sees it and the next.
    let mut record = Baseline::<u32>::default();
    record.adopt(Some(1));
    record.forget();
    assert_eq!(checked(&mut record, 2), Ok(()));
    let answer = record.seen(record.ticket(), Ok(Some(2))).unwrap();
    assert!(!answer.moved);
    record.adopt(Some(1));
    assert!(record.catch(&Some(3)), "latched");
    record.forget();
    let asks: Vec<bool> = (0..3)
        .map(|_| record.seen(record.ticket(), Ok(Some(4))).unwrap().moved)
        .collect();
    assert_eq!(asks, [true, true, false]);
}

#[test]
fn a_new_session_drops_the_baseline_and_the_latch_and_keeps_the_holds() {
    // `restart` at a session's start drops the baseline and the latch, so
    // the first clean reading is stored without comparing. The check's failed read (`unread`) is
    // still answered by that reading, and a read-back that did not confirm (`lost`) still makes
    // the check refuse until a person's move or a re-arm adopts.
    let mut record = Baseline::<u32>::default();
    record.adopt(Some(1));
    assert!(record.catch(&Some(2)), "latched");
    let failed = Err(CtlError::Other("no reply".into()));
    assert!(record.check(failed).is_err());
    record.restart(false);
    let answer = record.seen(record.ticket(), Ok(Some(3))).unwrap();
    assert_eq!((answer.moved, answer.reread), (false, Some(0)));
    record.unconfirmed();
    record.restart(false);
    assert_eq!(checked(&mut record, 3), Err(UNREAD_MSG.to_string()));
}
