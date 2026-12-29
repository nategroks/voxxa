//! The graphics card (feature `gpu-vulkan`). Only a helper process
//! has a model on the card, never voxxa itself: a missing driver, a full card, a crash, a hang or a
//! driver that resets during a service ends the helper, not voxxa. What listens is the first model
//! the card keeps up with, in the helper that tried it, else the smallest one on the processor.

use super::helper::{serve, Ask, Card, Helper};
use super::{DecoderSettings, TranscriptionEngine, WhisperModel};
use anyhow::{Context, Result};
use serde::Serialize;
use std::cmp::Reverse;
use std::ffi::{c_char, c_void};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Where the model runs; the session log's start line carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Cpu,
    Vulkan,
}

/// For the whole ladder: the first start after an install takes much longer than the others.
pub const LIMIT: Duration = Duration::from_secs(60);
/// For a pass of silence, at one pass a second; two take 300 ms or less (`recognizer::hop_for`). Singing
/// takes longer than silence, so 0.2 s of the second stay free for it.
pub(super) const SLOWEST_MS: u128 = 800;
const LISTEN: &str = "--gpu-listen";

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

/// The card for the models in `dir`, in a build that has it: its helpers are this program again.
pub fn card(dir: &Path) -> Option<Arc<Card>> {
    let (voxxa, dir) = (std::env::current_exe().ok()?, PathBuf::from(dir));
    let program = move |m: &WhisperModel| {
        let mut helper = Command::new(&voxxa);
        helper.arg(LISTEN).arg(&dir).arg(m.filename());
        helper
    };
    cfg!(feature = "gpu-vulkan").then(|| Arc::new(Card::new(Box::new(program))))
}

/// `pick` with real helpers. The one whose model keeps up is not ended: it listens. `on` gets the name
/// of the card that a pass ran on.
pub fn try_card(
    card: &Card,
    models: &[WhisperModel],
    said: &mut Vec<Said>,
    on: &mut String,
) -> Option<(usize, Helper)> {
    let (turn, mut last) = (card.turn(), None);
    let picked = pick(models, LIMIT, said, |m, left| {
        let began = Instant::now();
        let tried = card.start(turn, m, left).and_then(|mut helper| {
            // On Linux a PC without a driver has a card made of software: the processor, only slower.
            if helper.card.starts_with("llvmpipe") {
                return Err(ErrorKind::NotFound);
            }
            let ms = fastest(began, || {
                let left = left.saturating_sub(began.elapsed());
                helper.pass_of_silence(DecoderSettings::app(m), left)
            })?;
            on.clone_from(&helper.card);
            last = Some(helper);
            Ok(ms)
        });
        log::info!("graphics card check: {m:?}, {tried:?} ms");
        tried
    });
    picked.zip(last)
}

/// The fastest of up to three passes, the last one the first that keeps up: other programs can only
/// make a pass slower, so the fastest is the nearest to what the card can do. A helper that
/// `began` half the `LIMIT` ago starts no second pass: that time is for the smaller models.
pub fn fastest<E>(began: Instant, mut pass: impl FnMut() -> Result<u128, E>) -> Result<u128, E> {
    let mut ms = pass()?;
    for _ in 1..3 {
        if ms > SLOWEST_MS && began.elapsed() < LIMIT / 2 {
            ms = ms.min(pass()?);
        }
    }
    Ok(ms)
}

/// The helper's side, first thing in `main`: with `--gpu-listen <models folder> <file>` this process
/// loads the model on the card and listens until its input closes. Else nothing.
pub fn answer() {
    let args: Vec<_> = std::env::args_os().collect();
    if !cfg!(feature = "gpu-vulkan") || args.len() != 4 || args[1] != LISTEN {
        return;
    }
    no_error_box();
    let model = (WhisperModel::ALL.iter()).find(|m| args[3] == m.filename());
    serve(|| {
        let mut engine = TranscriptionEngine::with_model_dir((&args[2]).into());
        let model = model.context("no such model")?;
        engine.start(model, Backend::Vulkan)?;
        // The app's decoder keeps its state: all the memory a pass needs on the card is taken here,
        // not at the first sung word. It is also the slow first pass of a cold card.
        let ask = Ask {
            decoder: DecoderSettings::app(model),
            ..Ask::default()
        };
        engine.hear(&ask, &[0.0; 80_000])?;
        // From here on each byte on the error output is a fault, and whisper.cpp writes a line for
        // each window under a second. SAFETY: the callback does nothing.
        unsafe { whisper_rs::set_log_callback(Some(quiet), std::ptr::null_mut()) };
        let hear = move |ask: &Ask, samples: &[f32]| engine.hear(ask, samples);
        Ok((card_name(), hear))
    })
}

/// The name of the card that whisper.cpp takes, from its driver. Asked with the model loaded, so there
/// is a card 0: the one a load takes.
#[cfg(feature = "gpu-vulkan")]
fn card_name() -> String {
    extern "C" {
        fn ggml_backend_vk_get_device_description(card: i32, to: *mut c_char, len: usize);
    }
    let mut name = [0; 256];
    // SAFETY: room whose size it is told; it ends the text with a zero.
    let name = unsafe {
        ggml_backend_vk_get_device_description(0, name.as_mut_ptr(), name.len());
        std::ffi::CStr::from_ptr(name.as_ptr())
    };
    name.to_string_lossy().into()
}

#[cfg(not(feature = "gpu-vulkan"))]
fn card_name() -> String {
    String::new()
}

unsafe extern "C" fn quiet<Level>(_: Level, _: *const c_char, _: *mut c_void) {}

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
