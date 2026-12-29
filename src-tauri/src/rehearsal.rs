//! A rehearsal: voxxa listens as in a service and learns the songs of the set, and no slide moves. The
//! loop is the one of a service, with a decider that has no songs and so can name no slide, and nothing
//! in this file can send one. What it learns goes into the same files as what a service teaches.

use crate::listen::{self, Event, Input};
use crate::practice::{carry, learn, learn::Learner, store, store::Store};
use crate::transcription::{self, recognizer::hop_for, Recognizer, Rolling};
use crate::{aligner::Song, vad::VadEngine, AppState, Conductor, SmartConfig};
use crate::{audio::MIC_MISSING, hotkeys};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::SeqCst};
use std::sync::{mpsc::Receiver, Arc, PoisonError};
use std::{future::Future, path::PathBuf, time::Instant};
use tauri::{Emitter, Manager};
use tokio::sync::{Mutex, MutexGuard, Notify};

/// Why a rehearsal ended; 0 while it runs. A person ended it, or a check that begins.
pub const ASKED: u8 = 1;
/// No song of the set was heard for [`QUIET_MS`].
pub const QUIET: u8 = 2;
/// No sound comes any more.
pub const MIC: u8 = 3;

/// There is no folder to keep a song in, so the microphone stays shut.
const NOWHERE: &str = "nowhere";

/// Somebody forgot it, in ms.
const QUIET_MS: u64 = 20 * 60_000;
/// So long after the last slide of the set they still sing, in ms: a window comes every second, and
/// not each one is heard well.
const SINGING_MS: u64 = 10_000;
/// Nobody sings, or the sound does not reach this PC: no word for so long, in ms.
const SILENT_MS: u64 = 60_000;
/// Ticks without a sound between them, 5 s: the microphone is gone. Its channel stays open when it is
/// unplugged. They are counted, for a pass that takes longer holds back the sound and the ticks alike.
const DEAF_TICKS: u32 = 25;

/// One rehearsal.
pub struct Run {
    /// The loop goes on while this is set.
    pub on: AtomicBool,
    why: AtomicU8,
    /// Wakes a start that stands in a wait.
    ended: Notify,
    /// The number of its card. Each event has it: an older rehearsal may still be saving when the next
    /// one is on the screen.
    n: u64,
}

impl Run {
    pub fn new(n: u64) -> Arc<Run> {
        let (on, why, ended) = (AtomicBool::new(true), AtomicU8::new(0), Notify::new());
        Arc::new(Run { on, why, ended, n })
    }

    /// It is over. The first reason counts.
    pub fn end(&self, why: u8) {
        let _ = self.why.compare_exchange(0, why, SeqCst, SeqCst);
        self.on.store(false, SeqCst);
        self.ended.notify_one();
    }

    pub fn why(&self) -> u8 {
        self.why.load(SeqCst)
    }

    /// What comes of this wait, unless the rehearsal is ended first: then it is left at once, for a
    /// check waits for the place. What it began on another thread, as reading the folder, goes on alone.
    pub async fn wait<T>(&self, wait: impl Future<Output = T>) -> Result<T, &'static str> {
        let got = tokio::select! { got = wait => Some(got), () = self.ended.notified() => None };
        got.filter(|_| self.on.load(SeqCst)).ok_or("ended")
    }
}

/// The place of the one that runs, for there is one microphone. Who waits for it comes in turn.
static PLACE: Mutex<()> = Mutex::const_new(());
/// The rehearsal that was asked for last. Those before it are over, or end now.
static LAST: std::sync::Mutex<Option<Arc<Run>>> = std::sync::Mutex::new(None);

/// STOP, "Done", other songs: the rehearsal is over, also one that still waits for its place. This
/// waits for nothing.
pub fn stop() {
    let last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    last.iter().for_each(|run| run.end(ASKED));
}

/// A check begins: [`stop`], and back when the rehearsal has given back all that it held. It does not
/// wait for one that is asked for later.
pub async fn over() {
    stop();
    drop(PLACE.lock().await);
}

/// The rehearsal that has the place, and its hotkeys once it took them. On every way out they are given
/// back in this order: the mark, for under it nothing is unbound; the keys; and the place last, or the
/// keys that a waiting check binds would go.
pub struct Held {
    pub run: Arc<Run>,
    pub keys: Option<(hotkeys::Keep, Box<dyn FnOnce() + Send>)>,
    _place: MutexGuard<'static, ()>,
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Some((mark, unbind)) = self.keys.take() {
            drop(mark);
            unbind();
        }
    }
}

/// The next rehearsal: it ends the one before and waits for its place. A stop that comes meanwhile is
/// for this one, whose card is on the screen already.
pub async fn begin(n: u64) -> Held {
    let run = Run::new(n);
    let last = || LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let before = last().replace(run.clone());
    before.iter().for_each(|run| run.end(ASKED));
    let _place = PLACE.lock().await;
    let keys = None;
    Held { run, keys, _place }
}

/// What a rehearsal teaches: the songs of the set, what was learned of them on other days, the start
/// line that says who heard it, and the folder of the files.
pub struct Lesson {
    pub songs: Vec<Song>,
    pub known: carry::Last,
    pub start: Value,
    pub folder: PathBuf,
}

/// Listens until the rehearsal is over, and learns. The card gets numbers and yes or no, never a word:
/// `rehearsal-level` with the loudness, and after each window and each tick `rehearsal` with how well
/// each song is known by now. Back when nothing listens any more; the last song may still be on its way
/// into a file, and the thread that comes back ends when it is there.
pub fn listen(
    rx: Receiver<Vec<f32>>,
    run: &Arc<Run>,
    vad: &Mutex<VadEngine>,
    ears: &mut impl Recognizer,
    mut clock: impl FnMut(u64) -> Instant,
    lesson: Lesson,
    tell: impl Fn(&'static str, Value) + Clone + Send + 'static,
) -> learn::Saved {
    let (set, before, mut ours) = (lesson.songs.clone(), lesson.known.lock(), None);
    let before = before.unwrap_or_else(PoisonError::into_inner).clone();
    // All of it on the learner's thread: it takes the lines in their order, and the loop waits for
    // nothing.
    let (card, show, mut codes, mut word) = (run.clone(), tell.clone(), Vec::new(), 0);
    let each = move |learner: &Learner, t: u64, text: &str| {
        let heard = learner.heard;
        if codes.is_empty() || (heard == t && !text.is_empty()) {
            let ours = ours.get_or_insert_with(|| carry::only(&before, &set));
            codes = carry::knows(&[&ours[..], &learner.all()].concat(), &set);
        }
        word = [word, t][usize::from(!text.is_empty())];
        if t >= heard + QUIET_MS {
            card.end(QUIET);
        }
        let (singing, silent) = (heard > 0 && t < heard + SINGING_MS, t >= word + SILENT_MS);
        let now = json!({ "n": card.n, "end": 0, "songs": codes, "singing": singing,
            "silent": silent, "saved": learner.saved() });
        show("rehearsal", now);
    };
    let (songs, start, store) = (lesson.songs, lesson.start, Store::new(lesson.folder));
    let learner = move || Ok(Learner::new(&songs, &start, &learn::today(), store));
    let (words, saved) = learn::learning(learner, lesson.known, each);
    let (began, mut deaf) = (clock(0), 0);
    let sink = |now: Instant, event| {
        let text = match event {
            Event::Mic(level) => {
                deaf = 0;
                return tell("rehearsal-level", json!(level));
            }
            Event::Input(Input::Tick) => String::new(),
            Event::Input(Input::Window(words)) => {
                Vec::from_iter(words.into_iter().map(|word| word.text)).join(" ")
            }
            _ => return,
        };
        // A window comes only after a sound.
        deaf += u32::from(text.is_empty());
        if deaf >= DEAF_TICKS {
            run.end(MIC);
        }
        let t = now.saturating_duration_since(began).as_millis() as u64;
        let _ = words.send((t, text));
    };
    let decider = Mutex::new(Some(Conductor::new(Vec::new(), SmartConfig::default())));
    let ears = || listen::run(rx, &run.on, vad, None, &decider, ears, clock, sink);
    // A crash of the recogniser comes back here too, and the caller closes the microphone. When it was
    // ended before, that reason stands.
    listen::caught(&run.on, ears);
    run.end(MIC);
    saved
}

/// "Start rehearsal"; nothing else opens the microphone for one. `n` is the number of its card. A
/// refusal is a word for the card: `running`; `check`, for the check says what is missing; `sound`; or
/// the sentence about the microphone that was chosen.
#[tauri::command]
pub async fn start_rehearsal(
    state: tauri::State<'_, AppState>,
    app: tauri::AppHandle,
    n: u64,
) -> Result<(), String> {
    let sessions = &state.sessions;
    let free = || (!sessions.is_running()).then_some(()).ok_or("running");
    free()?;
    // Its place first, then the change: a check that begins after the change finds it and ends it.
    let mut held = begin(n).await;
    let (run, window) = (held.run.clone(), app.clone());
    let tell = move |name: &'static str, event: Value| {
        // Nobody could end it any more.
        if window.get_webview_window("main").is_none() {
            stop();
        }
        let _ = window.emit(name, event);
    };
    let last = move |why, saved| json!({ "n": n, "end": why, "saved": saved });
    let show = tell.clone();
    let started = async {
        // It waits for a start that is on its way, and makes every check before it void.
        let changing = run.wait(state.readiness.gate.changing()).await?;
        free()?;
        let set = (sessions.set.lock().unwrap().as_ref()).map(|set| set.songs.clone());
        let songs = set.filter(|songs| !songs.is_empty()).ok_or("check")?;
        let (kept, keys) = (hotkeys::keep(&app), app.clone());
        held.keys = Some((kept, Box::new(move || hotkeys::unbind(&keys))));
        let idle = run.wait(sessions.idle.clone().lock_owned()).await?;
        let armed = run.wait(transcription::arm(&state.transcription)).await?;
        armed.map_err(|_| "check")?;
        let folder = store::this_pc().map_err(|_| NOWHERE)?;
        // No copy goes in: whoever holds one is taken for a learner that still writes, and waited for.
        let reads = carry::known(&songs, store::this_pc, &sessions.learned, true);
        run.wait(reads).await?;
        let mut audio = run.wait(state.audio.lock()).await?;
        let sound = audio.start().map_err(|e| {
            log::warn!("[PRACTICE] no sound: {e:#}");
            [MIC_MISSING, "sound"][usize::from(e.to_string() != MIC_MISSING)]
        })?;
        let (ears, on) = (transcription::in_use(), run.clone());
        (state.transcription.lock().await).while_running(move || on.on.load(SeqCst));
        let mut rolling = Rolling::new(state.transcription.clone());
        rolling.hop_ms = hop_for(ears.as_ref().and_then(|e| e.pass_ms));
        let lesson = Lesson {
            songs,
            known: sessions.learned.clone(),
            start: json!({ "mode": "rehearsal", "version": env!("CARGO_PKG_VERSION"),
                "model": ears.as_ref().map(|e| e.model.filename()) }),
            folder,
        };
        let (mic, vad, run) = (state.audio.clone(), state.vad.clone(), run.clone());
        drop((audio, changing));
        tokio::task::spawn_blocking(move || {
            let clock = |_| Instant::now();
            let saved = listen(sound, &run, &vad, &mut rolling, clock, lesson, show.clone());
            // Whoever waits for these does not wait for the disk.
            mic.blocking_lock().stop();
            vad.blocking_lock().reset();
            drop(idle);
            drop(held);
            let saved = matches!(saved.join(), Ok(Ok(())));
            show("rehearsal", last(run.why(), saved));
        });
        Ok::<_, &str>(())
    };
    match started.await {
        // Ended while it still starts is no refusal: nothing was heard, and its last event comes now.
        Err(why) if why == NOWHERE || run.why() > 0 => {
            tell("rehearsal", last(ASKED, why != NOWHERE))
        }
        started => started?,
    }
    Ok(())
}

/// "Done", and whatever closes the card.
#[tauri::command]
pub async fn end_rehearsal() {
    stop();
}
