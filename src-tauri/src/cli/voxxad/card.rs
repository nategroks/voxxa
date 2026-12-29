//! `voxxad`'s rounds on the graphics card. One look at a PC that is busy for a moment, as
//! it is minutes after Windows has started, must not put the whole run on the processor. Uses only
//! `voxxa_lib`, so `tests/graphics_card.rs` includes this file and plays the helpers.

use std::io::Write;
use std::time::Duration;
use voxxa_lib::transcription::gpu::{try_card, Said, LIMIT};
use voxxa_lib::transcription::helper::{Card, Helper};
use voxxa_lib::WhisperModel;

const ROUNDS: u8 = 3;
/// Between two rounds.
const PAUSE: Duration = Duration::from_secs(15);

/// Which of `models` goes on the card, with the helper that listens there, and the rounds it took.
pub fn choose(card: &Card, models: &[WhisperModel]) -> (Option<(usize, Helper)>, u8) {
    let wait = |tries| {
        announce(tries);
        // Nothing listens for Ctrl+C yet, so it ends voxxad here at once.
        std::thread::sleep(PAUSE);
    };
    let again = |i: usize| card.start(card.turn(), &models[i], LIMIT).ok();
    let on = &mut String::new();
    with_helper(|said| try_card(card, models, said, on), wait, again)
}

/// `rounds` with the helper of the model found. When a later round has ended it, the model gets a new
/// one from `again`.
pub fn with_helper<H>(
    mut round: impl FnMut(&mut Vec<Said>) -> Option<(usize, H)>,
    wait: impl FnMut(u8),
    again: impl FnOnce(usize) -> Option<H>,
) -> (Option<(usize, H)>, u8) {
    let mut last = None;
    let one = |said: &mut Vec<Said>| {
        last = round(said);
        last.as_ref().map(|(i, _)| *i)
    };
    let (found, tries) = rounds(one, wait);
    let found = found.and_then(|i| match last {
        Some((at, helper)) if at == i => Some((i, helper)),
        _ => again(i).map(|helper| (i, helper)),
    });
    (found, tries)
}

/// Not `eprintln!`: it panics when nobody reads stderr any more, and voxxad would end here.
pub fn announce(tries: u8) {
    let (next, secs) = (tries + 1, PAUSE.as_secs());
    let _ = writeln!(std::io::stderr(), "voxxad: the graphics card was too slow, this PC may be busy; try {next} of {ROUNDS} in {secs} s");
}

/// Runs `round` again after `wait` while a bigger model than the one found was only too slow. Not
/// when it failed (no driver, no room): that does not pass in 15 s. Not when the card hung before any
/// model got a number. A round that ran out of its time after a number is a busy PC: the card answered.
pub fn rounds(
    mut round: impl FnMut(&mut Vec<Said>) -> Option<usize>,
    mut wait: impl FnMut(u8),
) -> (Option<usize>, u8) {
    let (mut kept_up, mut tries) = (Vec::new(), 0);
    loop {
        let mut said = Vec::new();
        kept_up.extend(round(&mut said));
        // A model that kept up in an earlier round can still do it. In this one its helper must have
        // answered too, and every helper after it: they say how the card is now, and a new helper on
        // a card with no room left, or one that hangs, only costs time.
        let well = |&i: &usize| i < said.len() && said[i..].iter().all(Said::is_ok);
        let found = kept_up.iter().copied().filter(well).min();
        tries += u8::from(!said.is_empty());
        // A bigger model with a number is one that ran, and not fast enough.
        let slow = said
            .iter()
            .take(found.unwrap_or(said.len()))
            .any(Said::is_ok);
        if !slow || tries == ROUNDS {
            return (found, tries);
        }
        wait(tries);
    }
}
