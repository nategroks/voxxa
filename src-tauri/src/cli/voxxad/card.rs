//! `voxxad`'s rounds on the graphics card. One look at a PC that is busy for a moment, as
//! it is minutes after Windows has started, must not put the whole run on the processor. Uses only
//! `voxxa_lib`, so `tests/graphics_card.rs` includes this file and plays the helpers.

use std::io::Write;
use std::path::Path;
use std::time::Duration;
use voxxa_lib::transcription::gpu::{try_card, Said};
use voxxa_lib::WhisperModel;

const ROUNDS: u8 = 3;
/// Between two rounds.
const PAUSE: Duration = Duration::from_secs(15);

/// Which of `models` goes on the card, and the rounds it took: 0 in a build without the card.
pub fn choose(dir: &Path, models: &[WhisperModel]) -> (Option<usize>, u8) {
    let wait = |tries| {
        announce(tries);
        // Nothing listens for Ctrl+C yet, so it ends voxxad here at once.
        std::thread::sleep(PAUSE);
    };
    rounds(|said| try_card(dir, models, said), wait)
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
        // ended well too, and every helper after it: they say how the card is now. Else voxxa's own
        // load could end voxxa (no room left) or hang it.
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
