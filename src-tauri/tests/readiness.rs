//! V13s / ADR-034: the readiness row (the off-thread watchdog, the hold and
//! stop post-state, the service manifest, `--check-ready`). The tests the
//! block names, each with the arrangement it needs. Until the founder answers
//! ADR-034 § 11 (the row) they are scaffolds that compile against nothing in
//! the row and are ignored; the step fills each body the moment the answer
//! reaches the lane. Fake drivers, a fake clock and a fake recogniser only:
//! never the installed voxxa, the real Presenter or the real FreeShow; the
//! RDP value is injected; the canary is the committed public TTS fixture.

use voxxa_lib::Sent;

const WAITS_ON_THE_ROW: &str = "waits on the founder's answer to ADR-034 § 11 (the readiness row)";

/// The watchdog's hold (codes 5 and 6) sits beside the operator's (ADR-034
/// § 3, the wiring row): it reads as holding, its clear never releases a
/// HOLD a person pressed, Resume releases both, and a stop outranks it.
#[test]
fn the_watchdogs_hold_is_beside_the_operators() {
    let mut sent = Sent::default();
    assert_eq!(sent.follow(5), 5);
    assert_eq!(sent.following(), 1, "a watchdog hold reads as holding");
    assert_eq!(sent.follow(6), 6);
    assert_eq!(sent.following(), 0);
    // A person's HOLD survives the watchdog's clear.
    sent.follow(1);
    sent.follow(5);
    sent.follow(6);
    assert_eq!(sent.following(), 1, "the operator's HOLD is still on");
    assert_eq!(sent.follow(0), 2, "the toggle reads the operator's flag");
    assert_eq!(sent.following(), 0);
    // Resume releases the watchdog's hold too; a persisting condition re-holds on the next tick.
    sent.follow(5);
    sent.follow(2);
    assert_eq!(sent.following(), 0);
    // A stop outranks every hold and only the re-arm clears it.
    sent.follow(5);
    sent.follow(3);
    assert_eq!(sent.following(), 2);
    sent.follow(6);
    assert_eq!(sent.following(), 2);
    sent.follow(4);
    assert_eq!(sent.following(), 0);
}

/// Voice heard, no decoded window for 8 s: `decoder_stall` holds; windows
/// again do not clear it, Resume does.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn watchdog_holds_when_no_window_8s_while_voice() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// Pass times whose p95 over the last 30 s passes 1,500 ms: `slow` holds;
/// 10 s of fast passes clears it by itself.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn watchdog_holds_when_pass_time_p95_over_1500ms() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// RMS 10 dB over the floor for 30 s with no words: `sound_no_words` holds;
/// only Resume clears it.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn watchdog_holds_on_sound_without_words_30s() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// No audio chunk for 2 s: `audio_gap` holds; 10 s of chunks clears it.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn watchdog_holds_on_audio_gap_2s() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// The real loop with a recogniser whose `feed` sleeps: the watchdog thread
/// still ticks and holds while the loop thread is blocked in the decoder.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn watchdog_runs_while_decoder_blocks() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// After STOP FOLLOWING, Off then Songs re-arms only once a check has run
/// again and was not red (the shared state's rule, pure).
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn rearm_requires_green_check() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// The manifest diff: build, model, backend or FreeShow version differs ->
/// red; a song differs or is not `promoted` -> that song amber.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn manifest_mismatch_is_red_for_build_or_model_amber_for_song() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// `SM_REMOTESESSION` injected as true: the hidden row is red and the hold
/// reason `remote_session` is set; never by opening a remote session.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn remote_session_is_red() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// A device named "Default" (or none) is a red Sound row; a name that is in
/// the device list is not.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn default_device_is_red() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}

/// The check binds no presenter and starts no loop: a fake driver that
/// records every call sees none during `--check-ready`.
#[test]
#[ignore = "waits on the founder's answer to ADR-034 § 11 (the readiness row)"]
fn check_ready_dispatches_nothing() {
    unimplemented!("{WAITS_ON_THE_ROW}")
}
