//! voxxa listens on the graphics card, and falls back by itself. Neither a card nor a
//! model is needed here: the ladder takes a fake card, and the helper's failures are real processes.

#[allow(dead_code)]
#[path = "../src/cli/voxxad/card.rs"]
mod card;

use anyhow::Context;
use card::rounds;
use std::io::ErrorKind::{Other, TimedOut};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use voxxa_lib::transcription::gpu::{self, check, fastest, open, pick, Backend, Said};
use voxxa_lib::transcription::{TranscriptionEngine, WhisperModel};
use WhisperModel::{Base, Medium, Small, Tiny};

const LADDER: [WhisperModel; 3] = [Small, Base, Tiny];
const LIMIT: Duration = Duration::from_secs(60);

/// The ladder over small, base and tiny on a card that `runs` some of them: what was loaded, and
/// the models the card was asked for.
fn on_a_card_for(runs: &[WhisperModel]) -> ((usize, Backend), Vec<WhisperModel>) {
    let mut asked = Vec::new();
    let picked = pick(&LADDER, LIMIT, &mut Vec::new(), |m, _| {
        asked.push(m.clone());
        runs.contains(m).then_some(587).ok_or(Other)
    });
    (open(&LADDER, picked, |_, _| Ok(())).unwrap(), asked)
}

#[test]
fn the_chosen_model_runs_on_a_card_that_can_run_it() {
    let (got, asked) = on_a_card_for(&[Small, Base, Tiny]);
    assert_eq!(got, (0, Backend::Vulkan));
    assert_eq!(asked, [Small], "one helper run, no more");
}

#[test]
fn a_model_the_card_refuses_gives_way_to_the_next_smaller_one() {
    let (got, asked) = on_a_card_for(&[Base, Tiny]);
    assert_eq!(got, (1, Backend::Vulkan));
    assert_eq!(asked, [Small, Base]);
}

#[test]
fn a_card_that_runs_none_leaves_the_smallest_on_the_processor() {
    let (got, asked) = on_a_card_for(&[]);
    assert_eq!(got, (2, Backend::Cpu));
    assert_eq!(asked, LADDER);
}

/// Another program can take the card's memory between the helper's run and voxxa's own load.
#[test]
fn a_card_that_refuses_the_weights_after_the_helper_passed_leaves_the_processor() {
    let got = open(&LADDER, Some(0), |_, at| match at {
        Backend::Vulkan => anyhow::bail!("out of memory"),
        Backend::Cpu => Ok(()),
    });
    assert_eq!(got.unwrap(), (2, Backend::Cpu));
}

/// `start` moves aside a file the processor cannot load, whatever the reason: a PC short of memory
/// must not lose every model.
#[test]
fn at_most_two_files_are_tried_on_the_processor() {
    let mut tried = Vec::new();
    let got = open(&LADDER, None, |m, _| {
        tried.push(m.clone());
        anyhow::bail!("no memory")
    });
    assert!(got.is_err());
    assert_eq!(tried, [Tiny, Base]);
}

/// The smallest file may be broken (`start` moves it aside); a bigger one still beats no ears.
#[test]
fn a_broken_smallest_file_leaves_the_next_one_on_the_processor() {
    let got = open(&LADDER, None, |m, _| match m {
        Tiny => anyhow::bail!("a broken file"),
        _ => Ok(()),
    });
    assert_eq!(got.unwrap(), (1, Backend::Cpu));
    assert!(open(&LADDER, None, |_, _| anyhow::bail!("all broken")).is_err());
}

#[test]
fn a_card_that_hangs_uses_up_the_one_limit_and_is_not_asked_again() {
    let mut asked = 0;
    let limit = Duration::from_millis(40);
    let picked = pick(&LADDER, limit, &mut Vec::new(), |_, left| {
        asked += 1;
        std::thread::sleep(left);
        HUNG
    });
    assert_eq!((picked, asked), (None, 1));
}

/// One round over as many of small, base and tiny as `said` has answers for: the model for the card.
/// `heard` gets what `pick` keeps for the next round.
fn round(said: &[Said], heard: &mut Vec<Said>) -> Option<usize> {
    let mut left = said.iter().copied();
    pick(&LADDER[..said.len()], LIMIT, heard, |_, _| {
        left.next().unwrap()
    })
}

/// The one place that compares a model's pass with the limit.
#[test]
fn a_pass_of_800_ms_keeps_up_and_one_of_801_does_not() {
    let mut heard = Vec::new();
    assert_eq!(round(&[Ok(801), Ok(800), Ok(1)], &mut heard), Some(1));
    assert_eq!(heard, [Ok(801), Ok(800)], "what voxxad's rounds go by");
    let none = [FAILED, Ok(801), HUNG];
    heard.clear();
    assert_eq!(round(&none, &mut heard), None);
    assert_eq!(heard, none);
}

#[test]
fn the_ladder_is_the_chosen_model_then_the_smaller_downloaded_ones() {
    let dir = tempfile::tempdir().unwrap();
    for (model, size) in [(Tiny, 10), (Small, 30), (Medium, 40)] {
        std::fs::write(dir.path().join(model.filename()), vec![0; size]).unwrap();
    }
    assert_eq!(gpu::ladder(dir.path(), &Medium), [Medium, Small, Tiny]);
    assert_eq!(gpu::ladder(dir.path(), &Small), [Small, Tiny]);
    assert_eq!(gpu::ladder(dir.path(), &Tiny), [Tiny]);
}

/// A real process in the helper's place.
fn shell(script: &str) -> Command {
    let (sh, flag) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    let mut c = Command::new(sh);
    c.args([flag, script]);
    c
}

#[test]
fn a_helper_says_how_fast_its_pass_was_or_that_it_failed() {
    let limit = Duration::from_secs(20);
    let said = |script| check(&mut shell(script), limit);
    assert_eq!(said("echo 640"), Ok(640));
    assert_eq!(said("echo a driver line && echo 640"), Ok(640));
    // Too slow is a number, and no failure: a busy PC gets another try.
    assert_eq!(said("echo 801"), Ok(801));
    assert_eq!(said("echo 640 && exit 3"), Err(Other), "it failed");
    assert_eq!(said("exit 0"), Err(Other), "it said nothing");
    let none = check(&mut Command::new("no-such-program-here"), limit);
    assert!(none.is_err_and(|why| why != TimedOut), "{none:?}");
}

#[test]
fn a_helper_that_hangs_is_ended_at_the_limit() {
    // The program itself, not a shell around it: ending a shell leaves its child.
    let (name, args) = if cfg!(windows) {
        ("ping", &["-n", "30", "127.0.0.1"][..])
    } else {
        ("sleep", &["30"][..])
    };
    let began = Instant::now();
    let limit = Duration::from_millis(300);
    // Not the answer of one that failed: nobody asks a hung driver again.
    assert_eq!(check(Command::new(name).args(args), limit), Err(TimedOut));
    let took = began.elapsed();
    assert!(took < Duration::from_secs(5), "{took:?}");
}

/// What a helper says after passes of so many ms, and how many of them it ran.
fn says(ms: &[u128]) -> (u128, usize) {
    says_after(Duration::ZERO, ms)
}

/// The same in a helper that has already run for so long.
fn says_after(ran: Duration, ms: &[u128]) -> (u128, usize) {
    let mut left = ms.iter();
    let pass = || left.next().copied().context("one pass too many");
    let said = fastest(Instant::now() - ran, pass);
    (said.unwrap(), ms.len() - left.len())
}

/// Other programs can only make a pass slower, so one slow pass says little of the card.
#[test]
fn a_helper_says_its_fastest_pass_of_three_and_stops_at_one_that_keeps_up() {
    assert_eq!(says(&[900, 850, 400]), (400, 3));
    assert_eq!(says(&[300, 200]), (300, 1));
    assert_eq!(
        says(&[900, 800, 200]),
        (800, 2),
        "the limit itself is enough"
    );
    assert_eq!(says(&[950, 900, 990, 200]), (900, 3), "three at most");
    assert!(fastest(Instant::now(), || anyhow::bail!("the card failed")).is_err());
}

/// The second half of the 60 s is for the smaller models.
#[test]
fn a_helper_that_took_long_to_load_runs_one_pass_only() {
    assert_eq!(says_after(LIMIT / 2, &[2500, 400]), (2500, 1));
    // A slow first start, after an install, still gets its three.
    let first = Duration::from_millis(23_600);
    assert_eq!(says_after(first, &[900, 850, 400]), (400, 3));
}

const FAILED: Said = Err(Other);
const HUNG: Said = Err(TimedOut);

/// voxxad's rounds over small, base and tiny, with what the helpers say in each: the model for the
/// card, the number of rounds, and how often voxxad waited.
fn voxxad_hears(said: &[&[Said]]) -> (Option<usize>, u8, usize) {
    let (mut left, mut waits) = (said.iter(), 0);
    let (got, tries) = rounds(
        |heard| round(left.next().expect("a round too many"), heard),
        |_| waits += 1,
    );
    (got, tries, waits)
}

const SLOW: &[Said] = &[Ok(2500), Ok(1200), Ok(900)];

#[test]
fn a_pc_that_was_busy_for_a_moment_gets_the_card_in_the_next_round() {
    assert_eq!(voxxad_hears(&[&[Ok(587)]]), (Some(0), 1, 0));
    assert_eq!(voxxad_hears(&[SLOW, &[Ok(587)]]), (Some(0), 2, 1));
    assert_eq!(voxxad_hears(&[SLOW, SLOW, &[Ok(587)]]), (Some(0), 3, 2));
}

#[test]
fn a_pc_that_stays_busy_goes_on_with_what_it_has_after_three_rounds() {
    assert_eq!(voxxad_hears(&[SLOW, SLOW, SLOW]), (None, 3, 2));
    // Base runs, Small was only too slow: two more tries for Small.
    let base = &[Ok(1200), Ok(400)][..];
    assert_eq!(voxxad_hears(&[base, base, base]), (Some(1), 3, 2));
}

/// The reason will not go away in 15 s: no driver, or a model that does not fit.
#[test]
fn a_card_that_failed_is_not_asked_again() {
    let none = &[FAILED, FAILED, FAILED][..];
    assert_eq!(voxxad_hears(&[none]), (None, 1, 0));
    assert_eq!(voxxad_hears(&[&[FAILED, Ok(400)]]), (Some(1), 1, 0));
}

/// The chosen model does not fit, and the PC is too busy for the others: they get their tries.
#[test]
fn a_smaller_model_that_was_only_too_slow_is_asked_again_too() {
    let busy = &[FAILED, Ok(900), Ok(850)][..];
    assert_eq!(voxxad_hears(&[busy, &[FAILED, Ok(400)]]), (Some(1), 2, 1));
}

/// The driver hangs, not the PC, and voxxa's own load on it would hang voxxad with no time limit.
#[test]
fn a_card_that_hung_is_not_asked_again() {
    assert_eq!(voxxad_hears(&[&[HUNG]]), (None, 1, 0));
    assert_eq!(voxxad_hears(&[&[FAILED, HUNG]]), (None, 1, 0));
    let base = &[Ok(1200), Ok(400)][..];
    assert_eq!(voxxad_hears(&[base, &[HUNG]]), (None, 2, 1));
}

/// The card answered in that round, so it was the PC that took too long over it.
#[test]
fn a_round_that_ran_out_of_time_after_a_number_is_a_busy_pc() {
    let cut = &[Ok(2300), HUNG][..];
    assert_eq!(voxxad_hears(&[cut, &[Ok(587)]]), (Some(0), 2, 1));
    let base = &[Ok(1200), Ok(400)][..];
    assert_eq!(voxxad_hears(&[base, cut, base]), (Some(1), 3, 2));
    // Base kept up in the first round, and its helper ended well in the last one.
    let slow = &[Ok(1200), Ok(850)][..];
    assert_eq!(voxxad_hears(&[base, cut, slow]), (Some(1), 3, 2));
    // What is left (the cost): Base's helper did not end well in the last
    // round, and voxxa's own load on a card that hangs has no time limit.
    assert_eq!(voxxad_hears(&[base, base, cut]), (None, 3, 2));
}

/// Only slower in the last round is no reason to lose the model.
#[test]
fn a_model_that_kept_up_once_is_kept_when_a_later_round_finds_it_slow() {
    let base = &[Ok(1200), Ok(400)][..];
    assert_eq!(voxxad_hears(&[base, SLOW, SLOW]), (Some(1), 3, 2));
    let tiny = &[Ok(2500), Ok(1200), Ok(100)][..];
    assert_eq!(voxxad_hears(&[base, tiny, tiny]), (Some(1), 3, 2));
    // But not when its helper failed since: another program has filled the card, and voxxa's own
    // load would end voxxa.
    let full = &[Ok(2500), FAILED, Ok(100)][..];
    assert_eq!(voxxad_hears(&[base, full, full]), (Some(2), 3, 2));
}

/// Tiny is asked after Base, so it says more of the card as it is now: with no room for Tiny there is
/// none for Base, and a helper that was cut may still hold its memory.
#[test]
fn a_model_is_not_loaded_on_a_card_that_went_bad_after_its_helper() {
    let base = &[Ok(1200), Ok(400)][..];
    for bad in [FAILED, HUNG] {
        let last = &[Ok(1200), Ok(850), bad][..];
        assert_eq!(voxxad_hears(&[base, base, last]), (None, 3, 2), "{bad:?}");
        // With a round left the card is asked again, also when Small is no reason to.
        let second = &[FAILED, Ok(850), bad][..];
        assert_eq!(
            voxxad_hears(&[base, second, base]),
            (Some(1), 3, 2),
            "{bad:?}"
        );
    }
}

#[test]
fn a_build_without_the_card_counts_no_try() {
    assert_eq!(rounds(|_| None, |_| panic!("it waited")), (None, 0));
}

/// `voxxad ... 2>&1 | head -1` leaves nobody to read stderr: the wait must not end voxxad, which has
/// not opened the microphone yet. This test starts itself, with that end of the pipe closed.
#[test]
fn a_wait_nobody_reads_about_does_not_end_voxxad() {
    const CHILD: &str = "VOXXA_TEST_ANNOUNCE";
    if std::env::var_os(CHILD).is_some() {
        std::thread::sleep(Duration::from_millis(300)); // until the pipe is closed
        card::announce(1);
        std::process::exit(7); // a child that found no test to run would end with 0
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_wait_nobody_reads_about_does_not_end_voxxad"])
        .arg("--nocapture")
        .env(CHILD, "1")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stderr.take());
    assert_eq!(child.wait().unwrap().code(), Some(7));
}

/// The session log says how many rounds the card took. Skips without the Tiny model (CI has
/// none); one second of silence, so no word is heard.
#[test]
fn the_start_line_says_how_often_the_card_was_tried() {
    if !cfg!(feature = "cli") {
        panic!("run: cargo test --features cli");
    }
    let engine = TranscriptionEngine::new();
    if !engine.is_model_downloaded(&Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not in {:?}", engine.model_dir());
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let wav = dir.path().join("silence.wav");
    let mut bytes = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
    bytes.extend([16_000u32, 32_000].map(u32::to_le_bytes).concat());
    bytes.extend(b"\x02\0\x10\0data");
    bytes.extend(32_000u32.to_le_bytes());
    bytes.extend([0; 32_000]);
    std::fs::write(&wav, bytes).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_voxxad"))
        .args(["--setlist", "tests/fixtures/made-up-set.json", "--shadow"])
        .args(["--model", "tiny", "--stdin-audio"])
        .arg(&wav)
        .arg("--log-dir")
        .arg(dir.path())
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    let start: serde_json::Value = serde_json::from_str(said.lines().next().unwrap()).unwrap();
    assert_eq!(start["state"], "start");
    let tries = start["info"]["card_tries"].as_u64();
    if cfg!(feature = "gpu-vulkan") {
        assert!(tries.is_some_and(|n| (1..=3).contains(&n)), "{tries:?}");
    } else {
        assert_eq!(tries, Some(0));
    }
}

/// The status line, and with it the whole page, goes on while the card is tried and the
/// engine is taken. The page reads how long it has been, for the line.
#[tokio::test]
async fn the_status_answers_while_the_card_is_tried() {
    let (conductor, sent) = Default::default();
    let dir = tempfile::tempdir().unwrap();
    let engine = tokio::sync::Mutex::new(TranscriptionEngine::with_model_dir(dir.path().into()));
    let (sessions, readiness) = Default::default();
    let parts = (&conductor, &sent, &engine);
    let status = || voxxa_lib::status_on(parts, &sessions, &readiness);
    assert_eq!(status().await.getting_ready_ms, None);
    let trying = gpu::Getting::ready();
    let _taken = engine.lock().await;
    let now = tokio::time::timeout(Duration::from_secs(1), status()).await;
    let now = now.expect("it waited for the engine");
    assert!(now.getting_ready_ms.is_some() && !now.model_loaded);
    // Two loads can be waiting: the end of one is not the end of both.
    drop(gpu::Getting::ready());
    assert!(gpu::getting_ready().is_some());
    drop(trying);
    assert_eq!(gpu::getting_ready(), None);
}
