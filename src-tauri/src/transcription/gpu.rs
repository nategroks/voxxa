//! The graphics card (feature `gpu-vulkan`). A helper process tries a
//! model on the card before voxxa does, so a missing driver, a full card, a crash or a hang ends the
//! helper, not voxxa. What is loaded then is the first model the card runs, else the smallest one on
//! the processor. Two ends of voxxa are left: another program fills the card between the helper's
//! pass and voxxa's own load, or the driver resets during a service.

use super::{TranscriptionEngine, WhisperModel};
use anyhow::{Context, Result};
use serde::Serialize;
use std::cmp::Reverse;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{exit, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Where the model runs; the session log's start line carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Cpu,
    Vulkan,
}

/// For the whole ladder: the first start after an install takes much longer than the others.
const LIMIT: Duration = Duration::from_secs(60);
/// For a pass of silence, at one pass a second; two take 300 ms or less (`recognizer::hop_for`). Singing
/// takes longer than silence, so 0.2 s of the second stay free for it.
const SLOWEST_MS: u128 = 800;
const CHECK: &str = "--gpu-check";

/// What a helper says of a model: the ms of its fastest pass, or why there is none. `TimedOut` is a
/// card that hangs or a PC too busy to end in time, any other kind a card that failed (no driver, no
/// room, a crash).
pub type Said = Result<u128, ErrorKind>;

/// `chosen`, then the smaller downloaded models, the largest first.
pub fn ladder(dir: &Path, chosen: &WhisperModel) -> Vec<WhisperModel> {
    let size = |m: &WhisperModel| std::fs::metadata(dir.join(m.filename())).map_or(0, |f| f.len());
    let mut models = Vec::from(WhisperModel::ALL);
    models.retain(|m| (1..size(chosen)).contains(&size(m)));
    models.sort_by_key(|m| Reverse(size(m)));
    models.insert(0, chosen.clone());
    models
}

/// The first of `models` that keeps up on the `card`, each asked with the time that is left. A card
/// that hangs uses it all up: the driver hangs, not the model, so a smaller one would hang too.
/// `said` gets the answers, in the order of `models`.
pub fn pick(
    models: &[WhisperModel],
    limit: Duration,
    said: &mut Vec<Said>,
    mut card: impl FnMut(&WhisperModel, Duration) -> Said,
) -> Option<usize> {
    let began = Instant::now();
    models.iter().position(|m| {
        let ms = (limit.checked_sub(began.elapsed())).map(|left| card(m, left));
        said.extend(ms);
        ms.is_some_and(|ms| ms.is_ok_and(|ms| ms <= SLOWEST_MS))
    })
}

/// Loads the picked model on the card; with none, or if the card refuses it after all, the smallest
/// one on the processor, or the next one if that file is bad.
pub fn open(
    models: &[WhisperModel],
    picked: Option<usize>,
    mut load: impl FnMut(&WhisperModel, Backend) -> Result<()>,
) -> Result<(usize, Backend)> {
    if let Some(i) = picked {
        match load(&models[i], Backend::Vulkan) {
            Ok(()) => return Ok((i, Backend::Vulkan)),
            Err(e) => log::warn!("the graphics card refused {:?}: {e:#}", models[i]),
        }
    }
    // Two at most: a file that fails is moved aside, and a PC short of memory fails them all.
    let mut loads = (models.iter().enumerate().rev().take(2))
        .map(|(i, m)| load(m, Backend::Cpu).map(|()| (i, Backend::Cpu)));
    let smallest = loads.next().context("no model to load")?;
    smallest.or_else(|e| loads.next().unwrap_or(Err(e)))
}

/// `pick` with real helpers, in a build that has the card; none otherwise.
pub fn try_card(dir: &Path, models: &[WhisperModel], said: &mut Vec<Said>) -> Option<usize> {
    if !cfg!(feature = "gpu-vulkan") {
        return None;
    }
    let voxxa = std::env::current_exe().ok()?;
    pick(models, LIMIT, said, |m, left| {
        let mut helper = Command::new(&voxxa);
        helper.arg(CHECK).arg(dir).arg(m.filename());
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut helper, 0x0800_0000); // CREATE_NO_WINDOW
        check(&mut helper, left)
    })
}

/// One helper run, ended at `limit`. Its input stays open as long as voxxa lives (see
/// `answer_check`).
pub fn check(helper: &mut Command, limit: Duration) -> Said {
    let end = Instant::now() + limit;
    helper.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = (helper.stderr(Stdio::null()).spawn()).map_err(|e| e.kind())?;
    while !matches!(child.try_wait(), Ok(Some(_))) {
        if Instant::now() >= end {
            log::warn!("graphics card check: ended at its limit");
            // Not waited for: a process stuck in a driver call ends when the call does.
            let _ = child.kill();
            return Err(ErrorKind::TimedOut);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let out = child.wait_with_output().map_err(|e| e.kind())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let ms = text.lines().last().and_then(|l| l.trim().parse().ok()); // a driver may print before it
    log::info!("graphics card check: {}, {ms:?} ms", out.status);
    ms.filter(|_| out.status.success()).ok_or(ErrorKind::Other)
}

/// The fastest of up to three passes, the last one the first that keeps up: other programs can only
/// make a pass slower, so the fastest is the nearest to what the card can do. A helper that
/// `began` half the `LIMIT` ago starts no second pass: that time is for the smaller models.
pub fn fastest(began: Instant, mut pass: impl FnMut() -> Result<u128>) -> Result<u128> {
    let mut ms = pass()?;
    for _ in 1..3 {
        if ms > SLOWEST_MS && began.elapsed() < LIMIT / 2 {
            ms = ms.min(pass()?);
        }
    }
    Ok(ms)
}

/// The helper's side, first thing in `main`: with `--gpu-check <models folder> <file>` this process
/// loads the model on the card, says how many ms its `fastest` pass of silence takes, and ends. Else
/// nothing.
pub fn answer_check() {
    let args: Vec<_> = std::env::args_os().collect();
    if !cfg!(feature = "gpu-vulkan") || args.len() != 4 || args[1] != CHECK {
        return;
    }
    no_error_box();
    // Its input closes when voxxa ends, however voxxa ends; the helper must not outlive it.
    std::thread::spawn(|| {
        let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
        std::process::abort() // no clean-up: a hung driver could hold it up
    });
    let mut engine = TranscriptionEngine::with_model_dir((&args[2]).into());
    let model = (WhisperModel::ALL.iter()).find(|m| args[3] == m.filename());
    match model.map(|m| engine.time_on_card(m)) {
        Some(Ok(ms)) => println!("{ms}"),
        _ => exit(3),
    }
    // At once, the model still loaded: a driver that fails while it is put away spoils no answer.
    exit(0)
}

/// A helper that crashes shows no Windows error box: it could cover the lyrics.
fn no_error_box() {
    #[cfg(windows)]
    {
        extern "system" {
            fn SetErrorMode(mode: u32) -> u32;
        }
        // SAFETY: a flag of this process: SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX.
        unsafe { SetErrorMode(0x0001 | 0x0002) };
    }
}

/// What a start is refused with meanwhile, and what the page shows after 10 s.
pub const GETTING_READY: &str =
    "I'm getting ready for this PC. This takes about 30 seconds, only once.";

/// One entry per load that is waiting or under way.
static SINCE: Mutex<Vec<Instant>> = Mutex::new(Vec::new());

/// How long the card has been tried and loaded by now; None when it is not.
pub fn getting_ready() -> Option<Duration> {
    let since = SINCE.lock().unwrap_or_else(PoisonError::into_inner);
    since.first().map(Instant::elapsed)
}

/// Alive while the card is tried and loaded.
pub struct Getting(());

impl Getting {
    pub fn ready() -> Getting {
        let mut since = SINCE.lock().unwrap_or_else(PoisonError::into_inner);
        since.push(Instant::now());
        Getting(())
    }
}

impl Drop for Getting {
    fn drop(&mut self) {
        let mut since = SINCE.lock().unwrap_or_else(PoisonError::into_inner);
        since.pop();
    }
}
