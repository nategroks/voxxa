use crate::aligner::{Action, MachineState, Setlist, SmartConfig, Song};
use crate::discovery::{self, DiscoveredService};
use crate::dispatch;
use crate::hymnary::{HymnaryClient, HymnaryResult};
use crate::importers::{self, ImportFormat};
use crate::listen::{self, DetectionRow, Event, Input};
use crate::net_stats::{self, NetworkStats};
use crate::planning_center::{PcoClient, PcoPlan, PcoServiceType};
use crate::presenters::{
    hotkeys, make_controller, Capabilities, KeystrokeProfile, PresenterConfig, PresenterKind,
    PresenterState,
};
use crate::session::{self, Session};
use crate::setsource;
use crate::transcription::{recognizer::PassTimes, Rolling, WhisperModel};
use crate::AppState;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager, State};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StatusInfo {
    pub is_running: bool,
    pub model_loaded: bool,
    /// `None` when no song has been detected yet — distinguishes "not started"
    /// from "started at slide 0". Frontend uses this to decide whether to show
    /// the slide counter at all.
    pub current_slide: Option<usize>,
    pub total_slides: usize,
    pub song_title: Option<String>,
    pub machine_state: Option<MachineState>,
    pub is_blank: Option<bool>,
    /// 0 following, 1 holding, 2 stopped (`Sent::following`): the Run card and the stage strip (V14).
    pub following: u8,
    /// A move did not land where it was sent (ADR-025 § 2): the Run card's Resume card (V14).
    pub position_uncertain: bool,
    /// The slide voxxa counts as on screen (`Sent::global`): the Resume card asks about this
    /// one, the one its answer corrects; after a key failed part-way it trails `current_slide`.
    pub sent_slide: Option<i64>,
    /// Why the follower is holding (V21, `Sent::hold_reason`): 0 none, 1 operator HOLD, 2 STOP,
    /// 3 audio_gap, 4 decoder_stall, 5 slow, 6 sound_no_words. The Run card and the stage name it.
    pub hold_reason: u8,
    /// Any VAD voice heard this session (the heartbeat's `last_speech`, V21): false means
    /// "Hearing nothing yet" instead of "Hearing talking, not a song".
    pub heard_voice: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SlideAdvanced {
    pub slide_index: usize,
    pub total_slides: usize,
    pub slide_text: String,
    /// Text of the slide that comes after `slide_index`. `None` at the end
    /// of the current song. The Stage Display uses this for its Next panel
    /// so it doesn't need to ping the backend.
    pub next_slide_text: Option<String>,
    pub song_title: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StateChanged {
    pub state: MachineState,
    pub is_blank: bool,
}

#[derive(Debug, Serialize, Clone)]
pub struct DetectionEvent {
    pub rows: Vec<DetectionRow>,
}

/// What the GUI does with one event of the listening loop.
#[derive(Debug)]
pub enum GuiEvent {
    /// Emit a Tauri event: its name and its JSON payload.
    Emit(&'static str, String),
    /// Send a loop action through [`dispatch`]; `operator` is false.
    Dispatch(Action, Option<usize>, bool),
    Nothing,
}

fn emit_json(name: &'static str, payload: impl Serialize) -> GuiEvent {
    GuiEvent::Emit(name, serde_json::to_string(&payload).unwrap_or_default())
}

/// The GUI's sink for the shared loop, kept pure so it is tested.
pub fn gui_event(event: Event) -> GuiEvent {
    match event {
        Event::Input(Input::Heard(text)) => emit_json("transcription", json!({ "text": text })),
        Event::Action(action, total) => GuiEvent::Dispatch(action, total, false),
        Event::State(state, is_blank) => {
            emit_json("machine-state", StateChanged { state, is_blank })
        }
        Event::Mic(level) => emit_json("mic-level", level),
        Event::Detection(rows) => emit_json("song-detection", DetectionEvent { rows }),
        Event::Trace(crate::listen::Trace::Watchdog(c)) => emit_json("trace", c.event(now_ms())),
        Event::Input(_) | Event::Error(_) | Event::Window(_) | Event::Trace(_) => GuiEvent::Nothing,
    }
}

/// What the GUI shows when a loop action could not be sent.
pub fn presenter_error(e: String) -> GuiEvent {
    emit_json("presenter-error", e)
}

/// The GUI's sink for one loop event: `emit` sends a Tauri event (name,
/// JSON payload) and `send` a loop action to [`dispatch`] (action, slide
/// count, operator). A failed send is shown as `presenter-error`. The
/// closures are injected so tests can record what the GUI would do.
pub fn gui_sink(
    event: Event,
    emit: &mut impl FnMut(&'static str, String),
    send: &mut impl FnMut(Action, Option<usize>, bool) -> Result<(), String>,
) {
    let shown = match gui_event(event) {
        GuiEvent::Dispatch(action, total, operator) => match send(action, total, operator) {
            Ok(()) => GuiEvent::Nothing,
            Err(e) => {
                log::warn!("[DISPATCH] {e}");
                presenter_error(e)
            }
        },
        other => other,
    };
    if let GuiEvent::Emit(name, payload) = shown {
        emit(name, payload);
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ModelInfo {
    pub name: String,
    pub display_name: String,
    pub downloaded: bool,
    pub loaded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
    pub percent: f32,
}

#[derive(Debug, Serialize)]
pub struct PresenterDescriptor {
    pub kind: PresenterKind,
    pub display_name: &'static str,
}

#[derive(Debug, Serialize)]
pub struct PresenterInfo {
    pub kind: PresenterKind,
    pub display_name: &'static str,
    pub connected: bool,
    pub capabilities: Capabilities,
}

/// Load a setlist JSON file and prepare the smart-blanking conductor. With no JSON, the
/// launch's today's set (V22, `setsource::today_app`): no FreeShow asked, nothing sent.
#[tauri::command]
pub async fn load_setlist(
    state: State<'_, AppState>,
    setlist_json: Option<String>,
) -> Result<Vec<Song>, String> {
    let Some(json) = setlist_json else {
        return Ok(setsource::today_app(&state).await);
    };
    let setlist: Setlist = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    install(&state, setlist.setlist).await
}

/// The health page's "Refresh from FreeShow" (ADR-038): the loaded order re-sliced
/// from FreeShow's slides now, the set file written again, the conductor rebuilt. Refused
/// while a session runs and while FreeShow does not answer (the V17a review).
#[tauri::command]
pub async fn refresh_set_from_freeshow(state: State<'_, AppState>) -> Result<Vec<Song>, String> {
    let _one = setsource::ARMING.lock().await;
    setsource::may_refresh_app(&state).await?;
    let songs = (state.sessions.set.lock().unwrap().as_ref()).map(|s| s.songs.clone());
    install(&state, songs.ok_or("No setlist loaded")?).await
}

/// `songs` becomes the set: re-sliced from FreeShow when it is the connected presenter
/// (ADR-038, `setsource::rebuild`, which also writes the set file), then installed.
async fn install(state: &AppState, songs: Vec<Song>) -> Result<Vec<Song>, String> {
    crate::aligner::check_setlist(&songs)?;
    let built = setsource::rebuild(state.presenter.lock().await.as_ref(), songs).await;
    Ok(setsource::install_app(state, built).await)
}

/// The operator's inline slide edit: replace one slide's text in the running
/// conductor without reloading it, so position and blank state are kept.
#[tauri::command]
pub async fn update_slide_text(
    state: State<'_, AppState>,
    global_index: usize,
    text: String,
) -> Result<(), String> {
    let mut conductor = state.conductor.lock().await;
    let c = conductor.as_mut().ok_or("No setlist loaded")?;
    if !c.update_slide_text(global_index, text) {
        return Err(format!("No slide {global_index} in the setlist"));
    }
    Ok(())
}

#[tauri::command]
pub async fn get_smart_config(state: State<'_, AppState>) -> Result<SmartConfig, String> {
    Ok(state.smart_config.lock().await.clone())
}

/// Update smart-blanking thresholds. Hot-swaps into the active conductor so
/// the change takes effect immediately without losing position.
#[tauri::command]
pub async fn set_smart_config(state: State<'_, AppState>, cfg: SmartConfig) -> Result<(), String> {
    *state.smart_config.lock().await = cfg.clone();
    if let Some(c) = state.conductor.lock().await.as_mut() {
        c.set_config(cfg);
    }
    Ok(())
}

/// Start listening: drives VAD → Whisper → Conductor → presenter.
#[tauri::command]
pub async fn start_listening(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    start_listening_with_state(&state, &app).await
}

/// Same as `start_listening` but callable from any code path that has a
/// borrow of AppState — the HTTP API routes use this so they don't have to
/// re-implement the audio loop.
pub async fn start_listening_with_state(
    state: &AppState,
    app: &tauri::AppHandle,
) -> Result<(), String> {
    let _one = setsource::ARMING.lock().await;
    if state.conductor.lock().await.is_none() {
        return Err("No setlist loaded. Load a setlist first.".to_string());
    }
    // The app's decoder (ADR-021 amendment 2, V22), as voxxad's flags set it.
    crate::transcription::arm(&mut *state.transcription.lock().await)?;
    // A refused re-arm after STOP FOLLOWING (ADR-034 § 2) is decided before the microphone opens.
    state.readiness.rearm(state.sent.lock().await.following())?;
    // Songs armed (V22): the set re-sliced from FreeShow as Refresh does, unless inside a song.
    if let Some(songs) = setsource::at_songs_app(state).await {
        let _ = app.emit("set-refreshed", songs);
    }
    let (rx, run) = {
        let mut audio = state.audio.lock().await;
        state
            .sessions
            .begin(|| audio.start().map_err(|e| e.to_string()))?
    };
    // Off then Songs inside a song keeps the slide: the conductor's clocks start now (V22).
    if let Some(c) = state.conductor.lock().await.as_mut() {
        c.resume(Instant::now());
    }
    // The app's own Sunday log (ADR-013, FA-114): voxxad's lines with no hypothesis or window line;
    // the set's fingerprint and file, and the decoder (V22), as voxxad's start line has them (ADR-038).
    let (setlist, set_file) = setsource::start_info(&state.sessions.set);
    let info = json!({ "mode": "gui", "shadow": false, "config": state.smart_config.lock().await.clone(),
        "presenter": state.presenter.lock().await.kind(), "setlist": setlist, "set_file": set_file,
        "decoder": crate::transcription::DecoderSettings::app() });
    *state.sessions.log.lock().unwrap() = Session::app(info);
    // Off then Songs re-arms a STOP FOLLOWING, once a check has passed again, and binds the keys.
    set_following(app, 4, 2).await;
    hotkeys::bind(app);
    // The watchdog thread (ADR-034 § 3) reads the heartbeat the sink and recogniser wrappers below feed.
    let readiness = state.readiness.clone();
    let _watchdog = readiness.watch(state.sent.clone(), run.clone());
    // The presenter probe (T-03): a lost app puts voxxa in Manual with a flag, for this session only.
    crate::position::spawn(app, run.clone());

    let vad = state.vad.clone();
    let transcription = state.transcription.clone();
    let conductor = state.conductor.clone();
    let sessions = state.sessions.clone();
    let app = app.clone();
    // Capture the runtime handle so spawn_blocking can call back into async-land
    // without building a fresh runtime each iteration.
    let rt_handle = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || {
        let mut emit = |name: &'static str, payload: String| {
            let _ = app.emit_str(name, payload);
        };
        // Passes `gui_sink`'s operator flag through unchanged (always false). Each move's
        // fate is logged right after its `action` line (V21): sent (1) or refused (0) with
        // a reason code (dispatch::refusal_code), so a refused move is visible in the log;
        // a `Noop` (the loop's tick) has no action line and no fate line (the V21 review).
        let mut send = |action: Action, total, operator| {
            let r = rt_handle.block_on(dispatch(&app, action.clone(), total, operator));
            session::trace_dispatch(&sessions.log, &action, &r);
            rt_handle.block_on(crate::position::manual::after_send(&app, &action, &r));
            r
        };
        // The log's lines are held through the event's dispatch and written after
        // it: no disk write waits in front of a key (FA-104), and `t` never goes back.
        let sink = readiness.observe(|now, event| {
            session::hold_into(&sessions.log, now, &event);
            gui_sink(event, &mut emit, &mut send);
            session::flush_into(&sessions.log);
        });
        // `disconnected` distinguishes a clean stop (operator hit stop) from
        // the audio device dropping out underneath us. The frontend listens
        // for `listening-stopped` so it can re-arm the start button either way.
        // The recogniser is kept for the stop line's `passes` (its `pass_ms`, as voxxad's).
        let mut hop = readiness.timed(Rolling::new(transcription));
        let disconnected = listen::run(
            readiness.relay(rx),
            &run,
            &vad,
            None,
            &conductor,
            &mut hop,
            |_| Instant::now(),
            sink,
        );
        // Reset the running state on loop exit (also after a device dropout),
        // unless a newer session has started meanwhile.
        if !sessions.end(&run) {
            // A newer session started meanwhile; this one's end is not news.
            return;
        }
        // The stop line carries `passes` as voxxad's does, over every pass of the session
        // (V21 and its review); the health page reads its p95 from the heartbeat instead.
        session::close(
            &sessions.log,
            ["stopped", "device_lost"][usize::from(disconnected)],
            PassTimes::of(&mut hop.inner.pass_ms),
        );
        hotkeys::unbind(&app);
        let _ = app.emit(
            "listening-stopped",
            serde_json::json!({ "disconnected": disconnected }),
        );
    });

    Ok(())
}

/// True when a Voxxa window has the keyboard focus, so synthetic keys would
/// land in Voxxa itself.
fn voxxa_focused(app: &tauri::AppHandle) -> bool {
    use crate::presenters::keystroke;
    let webview = app
        .webview_windows()
        .values()
        .any(|w| w.is_focused().unwrap_or(false));
    keystroke::own_window_focused(keystroke::foreground_pid(), webview)
}

/// Send one action to the presenter (see `dispatch::drive`) and tell the GUI.
/// Every path that changes the audience screen comes through here: the
/// listening loop, the buttons, the tray and the HTTP API. `operator` marks
/// the last three.
pub async fn dispatch(
    app: &tauri::AppHandle,
    action: Action,
    total_slides: Option<usize>,
    operator: bool,
) -> Result<(), String> {
    if matches!(action, Action::Noop) {
        return Ok(());
    }
    let s = app.state::<AppState>();
    let (pres, sent, cond) = (s.presenter.clone(), s.sent.clone(), s.conductor.clone());
    // FA-102: the song's slide count as the loaded setlist defines it, read and
    // released before the move (the listening loop locks the conductor too).
    let n = cond.lock().await.as_ref().and_then(|c| c.bound(&action));
    let focused = voxxa_focused(app);
    let p = pres.lock().await;
    let mut sent = sent.lock().await;
    // A refusal that still moved `sent` tells the GUI too (dispatch::tell_gui).
    let before = *sent;
    let r = dispatch::drive(p.as_ref(), &mut sent, &action, focused, operator, n).await;
    if let Some(Action::Goto {
        global_index,
        slide_text,
        next_slide_text,
        song_title,
        ..
    }) = dispatch::tell_gui(r.is_ok(), before, *sent).then_some(action)
    {
        let _ = app.emit(
            "slide-advanced",
            SlideAdvanced {
                slide_index: global_index,
                total_slides: total_slides.unwrap_or(global_index + 1),
                slide_text,
                next_slide_text,
                song_title,
            },
        );
    }
    r.map_err(|e| e.to_string())
}

/// Blank the audience output now: the operator's Blank button, the tray and
/// the HTTP API. The conductor is told, so its next lyric match unblanks.
pub async fn blank_output(app: &tauri::AppHandle) -> Result<(), String> {
    dispatch(app, Action::Blank, None, true).await?;
    let conductor = app.state::<AppState>().conductor.clone();
    if let Some(c) = conductor.lock().await.as_mut() {
        c.notify_external_blank();
    }
    Ok(())
}

/// Milliseconds since the epoch: the `t` of `/state` and of the `operator` trace.
pub fn now_ms() -> u64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as u64
}

/// One numbers-only `trace` line of `kind: operator` (ADR-003 amendment 1): the
/// GUI keeps no session log, so it goes out as the `trace` event. `kind_code` 1–4
/// are `Sent::follow`'s codes; V14 adds 7 Next, 8 Back one, 9 the Resume card's
/// Yes, 10 its "behind", 11 its "ahead". `source` 0 a key, 1 the HTTP API, 2 the screen,
/// 3 the presenter probe (T-03: STOP on a lost app), 4 the presentation app (T-06: a
/// move made in it).
pub(crate) fn operator_trace(app: &tauri::AppHandle, kind_code: u8, source: u8) {
    session::operator_into(&app.state::<AppState>().sessions.log, kind_code, source);
    let line =
        json!({ "kind": "operator", "t": now_ms(), "kind_code": kind_code, "source": source });
    let _ = app.emit("trace", line);
}

/// HOLD, Resume, STOP FOLLOWING or the re-arm (`Sent::follow`'s codes; 0 toggles
/// HOLD) from a key (`source` 0), the HTTP API (1), the screen (2) or the presenter
/// probe (3, STOP only). Each change is one `operator` trace line. Listening is never
/// touched. A STOP press while a session runs raises the `manual` flag, cause `stop`
/// (T-06, `position::manual::follow`).
pub async fn set_following(app: &tauri::AppHandle, op: u8, source: u8) {
    crate::position::manual::follow(app, op, source, crate::flags::ManualBy::Stop).await;
}

/// The screen's HOLD (a toggle, code 0) and STOP FOLLOWING (`stop`, code 3): the
/// Run card's buttons and its Space key (V14). A bool, so the screen sends
/// nothing else: no re-arm (Off then Songs) and none of the watchdog's codes.
#[tauri::command]
pub async fn follow(app: tauri::AppHandle, stop: bool) {
    set_following(&app, 3 * u8::from(stop), 2).await;
}

/// The Resume card's answer (V14; `Sent::resume`): the screen shows the slide
/// voxxa counts (`delta` 0), the one before it (-1) or the one after (1). The
/// count moves by the answer and the flag clears; no key is sent, and the next
/// conductor move steps from the corrected count. A late answer (the flag
/// already cleared) or any other delta changes nothing and writes no trace.
#[tauri::command]
pub async fn confirm_position(app: tauri::AppHandle, delta: i64) {
    if app.state::<AppState>().sent.lock().await.resume(delta) {
        operator_trace(&app, 9 + u8::from(delta < 0) + 2 * u8::from(delta > 0), 2);
    }
}

/// The single listening session. Each session has its own run flag: stop
/// clears the current one, and a loop runs while its own flag is set, so a
/// slow old loop cannot end a new session.
#[derive(Default)]
pub struct Sessions {
    running: AtomicBool,
    current: std::sync::Mutex<Arc<AtomicBool>>,
    /// The app's own session log (FA-114), open while a session runs.
    pub log: session::Slot,
    /// The set as built (ADR-038): the songs the conductor runs, their FreeShow ids
    /// and fingerprints, the set file's name.
    pub set: setsource::Slot,
}

impl Sessions {
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// Claim the session atomically and run `start`. On error the claim is
    /// released, so a failed start never leaves "Already running" behind.
    pub fn begin<T>(
        &self,
        start: impl FnOnce() -> Result<T, String>,
    ) -> Result<(T, Arc<AtomicBool>), String> {
        if self.running.swap(true, Ordering::SeqCst) {
            return Err("Already running".into());
        }
        match start() {
            Ok(v) => {
                let run = Arc::new(AtomicBool::new(true));
                *self.current.lock().unwrap() = run.clone();
                Ok((v, run))
            }
            Err(e) => {
                self.running.store(false, Ordering::SeqCst);
                Err(e)
            }
        }
    }

    /// A session's loop ended: clear `running` only if it is still current.
    /// False when a newer session has started, so the GUI is not told.
    pub fn end(&self, run: &Arc<AtomicBool>) -> bool {
        run.store(false, Ordering::SeqCst);
        let current = Arc::ptr_eq(&self.current.lock().unwrap(), run);
        if current {
            self.running.store(false, Ordering::SeqCst);
        }
        current
    }

    /// Stop the current session (its loop exits on its next check).
    pub fn stop(&self) {
        let run = self.current.lock().unwrap().clone();
        let _ = self.end(&run);
    }
}

/// Stop listening: the GUI button and the HTTP API.
pub async fn stop_session(state: &AppState) {
    // Take the audio lock first, so a Start in progress finishes before it
    // is stopped instead of having its new stream dropped underneath it.
    let mut audio = state.audio.lock().await;
    state.sessions.stop();
    audio.stop();
    drop(audio);
    state.vad.lock().await.reset();
}

#[tauri::command]
pub async fn stop_listening(state: State<'_, AppState>) -> Result<(), String> {
    stop_session(&state).await;
    Ok(())
}

/// Get current status.
#[tauri::command]
pub async fn get_status(state: State<'_, AppState>) -> Result<StatusInfo, String> {
    let conductor = state.conductor.lock().await;
    let (current_slide, total_slides, machine_state, is_blank, song_title) = match &*conductor {
        Some(c) => (
            // None when no song is yet detected — `current_index()` returns 0
            // in that case which would be misleading on a status badge.
            c.current_song().map(|_| c.current_index()),
            c.total_slides(),
            Some(c.state()),
            Some(c.is_blank()),
            c.current_song_title().map(|s| s.to_string()),
        ),
        None => (None, 0, None, None, None),
    };
    let model_loaded = state.transcription.lock().await.current_model().is_some();
    let sent = *state.sent.lock().await;
    Ok(StatusInfo {
        is_running: state.sessions.is_running(),
        model_loaded,
        current_slide,
        total_slides,
        song_title,
        machine_state,
        is_blank,
        following: sent.following(),
        position_uncertain: sent.position_uncertain(),
        sent_slide: sent.global,
        hold_reason: sent.hold_reason(),
        heard_voice: state.readiness.heartbeat.beat().voice.is_some(),
    })
}

#[tauri::command]
pub async fn list_audio_devices() -> Result<Vec<String>, String> {
    crate::AudioEngine::list_devices().map_err(|e| e.to_string())
}

/// Pick the input device to capture from. `None` (or empty string) means use
/// the OS default. Takes effect on the next `start_listening` call — we don't
/// hot-swap mid-capture because that would drop the audio buffer and confuse
/// the conductor.
#[tauri::command]
pub async fn select_audio_device(
    state: State<'_, AppState>,
    device: Option<String>,
) -> Result<(), String> {
    let normalised = device.filter(|s| !s.is_empty());
    let mut audio = state.audio.lock().await;
    audio.select_device(normalised);
    Ok(())
}

#[tauri::command]
pub async fn get_model_status(state: State<'_, AppState>) -> Result<Vec<ModelInfo>, String> {
    let transcription = state.transcription.lock().await;
    Ok(transcription
        .model_status()
        .into_iter()
        .map(|(m, downloaded, loaded)| ModelInfo {
            name: format!("{:?}", m),
            display_name: m.display_name().to_string(),
            downloaded,
            loaded,
        })
        .collect())
}

/// Load a downloaded Whisper model into memory so transcription can run.
/// Must be called before start_listening — otherwise the audio loop errors
/// on every Whisper call.
#[tauri::command]
pub async fn load_model(state: State<'_, AppState>, model_name: String) -> Result<(), String> {
    let model = parse_model(&model_name)?;
    let mut transcription = state.transcription.lock().await;
    transcription.load_model(&model).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_language(
    state: State<'_, AppState>,
    language: Option<String>,
) -> Result<(), String> {
    let mut transcription = state.transcription.lock().await;
    // Treat empty string the same as "auto-detect" so the UI's `<option value="">`
    // doesn't accidentally set the language to an empty Whisper language code.
    let normalised = language.filter(|s| !s.is_empty());
    transcription.set_language(normalised);
    Ok(())
}

#[tauri::command]
pub async fn get_language(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let transcription = state.transcription.lock().await;
    Ok(transcription.language().map(String::from))
}

fn parse_model(name: &str) -> Result<WhisperModel, String> {
    Ok(match name {
        "Tiny" => WhisperModel::Tiny,
        "Base" => WhisperModel::Base,
        "Small" => WhisperModel::Small,
        "Medium" => WhisperModel::Medium,
        "LargeV3Turbo" => WhisperModel::LargeV3Turbo,
        "DistilLargeV3" => WhisperModel::DistilLargeV3,
        other => return Err(format!("Unknown model: {other}")),
    })
}

#[tauri::command]
pub async fn download_model(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    model_name: String,
) -> Result<(), String> {
    let model = parse_model(&model_name)?;
    let app_handle = app.clone();
    let progress = move |downloaded, total| {
        let percent = if total > 0 {
            (downloaded as f32 / total as f32) * 100.0
        } else {
            0.0
        };
        let _ = app_handle.emit(
            "download-progress",
            DownloadProgress {
                downloaded,
                total,
                percent,
            },
        );
    };
    // Downloads without holding the transcription lock, then auto-loads the
    // model if none is loaded, so the operator need not press "Use".
    crate::transcription::download_and_load(
        &state.transcription,
        &model,
        &model.download_url(),
        progress,
    )
    .await
    .map_err(|e| e.to_string())
}

/// Manually step one slide (`delta` 1 or -1): the Advanced panel's buttons and
/// the Run card's Next and Back one. Routes through the conductor when a song is
/// active so its internal slide counter stays in sync (otherwise the next
/// lyric-triggered Goto would compute the wrong delta). When no song has been
/// detected yet, falls back to a raw presenter keystroke.
#[tauri::command]
pub async fn step_manual(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    delta: i32,
) -> Result<(), String> {
    manual_step(&state, &app, delta, 2).await
}

/// `source` as `operator_trace` takes it: 0 a key, 1 the HTTP API, 2 the screen.
pub async fn manual_step(
    state: &AppState,
    app: &tauri::AppHandle,
    delta: i32,
    source: u8,
) -> Result<(), String> {
    // One slide either way, whatever the caller sent: the screen's command takes a
    // number (V14 review); a 0 reaches `dispatch::step`, which refuses it.
    let delta = delta.signum();
    refuse_keys_from_voxxa(state, app).await?;
    // Under HOLD, STOP or an automatic hold (T-03: the probe's short one too) the
    // follower keeps aligning ahead of the screen, so the operator's key is the raw
    // step below, from the slide on screen: no slide or song the follower picked goes
    // out (ADR-022 § 4, ADR-034 § 2).
    let held = state.sent.lock().await.held();
    let (action, total) = {
        let mut c = state.conductor.lock().await;
        match c.as_mut() {
            Some(cd) if !held => (
                cd.manual_step(delta, Instant::now()),
                Some(cd.total_slides()),
            ),
            _ => (Action::Noop, None),
        }
    };
    let moved = if matches!(action, Action::Noop) {
        // No active song, or held: one raw key, recorded in `sent` (dispatch::step).
        let p = state.presenter.lock().await;
        let mut sent = state.sent.lock().await;
        dispatch::step(p.as_ref(), &mut sent, delta, voxxa_focused(app))
            .await
            .map_err(|e| e.to_string())
    } else {
        // Next/Prev do not confirm that the app shows a new song; only the song
        // chip does (see dispatch::drive). They do confirm the slide (ADR-025 § 2):
        // the operator's own move, cleared before `drive` would hold its Goto; a
        // key that fails part-way sets the flag again. The raw step above clears
        // itself once its key went.
        state.sent.lock().await.confirm_position();
        dispatch(app, action, total, false).await
    };
    // A hand move puts voxxa in Manual (T-06, FD-27), whether or not the step went.
    crate::position::manual::hand_move(app, source).await;
    // The operator's own move as one trace line (7 Next, 8 Back one): the Run
    // card's reason line and the stage strip read it. A refused step writes none.
    if moved.is_ok() {
        operator_trace(app, 7 + u8::from(delta < 0), source);
    }
    moved
}

/// With the keystroke driver, refuse an operator step while Voxxa has the
/// focus before the conductor moves, so the conductor never runs ahead of
/// a screen that did not move.
async fn refuse_keys_from_voxxa(state: &AppState, app: &tauri::AppHandle) -> Result<(), String> {
    let p = state.presenter.lock().await;
    dispatch::refuse_if_focused(p.as_ref(), voxxa_focused(app)).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn blank_manual(app: tauri::AppHandle) -> Result<(), String> {
    blank_output(&app).await
}

/// Operator override: jump straight to a specific song's first slide. Used
/// when the service order diverges from the loaded setlist.
#[tauri::command]
pub async fn jump_to_song(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    song_index: usize,
) -> Result<(), String> {
    refuse_keys_from_voxxa(&state, &app).await?;
    let (action, total) = {
        let mut c = state.conductor.lock().await;
        match c.as_mut() {
            Some(cd) => (
                cd.jump_to_song(song_index, Instant::now()),
                Some(cd.total_slides()),
            ),
            None => return Err("No setlist loaded".into()),
        }
    };
    let r = dispatch(&app, action, total, true).await;
    // A hand move puts voxxa in Manual (T-06, FD-27), whether or not the jump went.
    crate::position::manual::hand_move(&app, 2).await;
    r
}

#[tauri::command]
pub fn list_presenters() -> Vec<PresenterDescriptor> {
    PresenterKind::all()
        .iter()
        .map(|&k| PresenterDescriptor {
            kind: k,
            display_name: k.display_name(),
        })
        .collect()
}

#[derive(Debug, Deserialize)]
pub struct ConnectPresenterArgs {
    pub kind: PresenterKind,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub keystroke_profile: Option<KeystrokeProfile>,
    /// FreeShow only (ADR-032 Decision 9): unset means `true`.
    #[serde(default)]
    pub require_password: Option<bool>,
}

#[tauri::command]
pub async fn connect_presenter(
    state: State<'_, AppState>,
    args: ConnectPresenterArgs,
) -> Result<PresenterInfo, String> {
    // T-03's shared reconnect order: `ARMING` first, so no start or re-arm begins during the
    // connect; the refusal while following before anything connects; the reset after the swap.
    let _one = setsource::ARMING.lock().await;
    let running = state.sessions.is_running();
    state.sent.lock().await.may_reconnect(running)?;
    let mut new_driver = make_controller(args.kind);
    let cfg = PresenterConfig {
        host: args.host,
        port: args.port,
        username: args.username,
        password: args.password,
        keystroke_profile: args.keystroke_profile,
        require_password: args.require_password,
    };
    new_driver.connect(cfg).await.map_err(|e| e.to_string())?;
    let mut active = state.presenter.lock().await;
    let _ = active.disconnect().await;
    *active = new_driver;
    // Nothing has been sent to the new presenter yet; STOP and the holds are kept (T-03).
    state.sent.lock().await.reconnect();
    Ok(PresenterInfo {
        kind: active.kind(),
        display_name: active.kind().display_name(),
        connected: active.is_connected(),
        capabilities: active.capabilities(),
    })
}

#[tauri::command]
pub async fn disconnect_presenter(state: State<'_, AppState>) -> Result<(), String> {
    let mut p = state.presenter.lock().await;
    p.disconnect().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_presenter_info(state: State<'_, AppState>) -> Result<PresenterInfo, String> {
    let p = state.presenter.lock().await;
    Ok(PresenterInfo {
        kind: p.kind(),
        display_name: p.kind().display_name(),
        connected: p.is_connected(),
        capabilities: p.capabilities(),
    })
}

/// Snapshot of outbound HTTP request count for the privacy UI.
#[tauri::command]
pub fn get_network_stats() -> NetworkStats {
    net_stats::snapshot()
}

#[derive(Debug, Serialize)]
pub struct HttpApiStatus {
    pub running: bool,
    pub port: u16,
}

#[tauri::command]
pub async fn get_http_api_status(state: State<'_, AppState>) -> Result<HttpApiStatus, String> {
    let api = state.http_api.lock().await;
    Ok(HttpApiStatus {
        running: api.is_running(),
        port: api.port(),
    })
}

/// Turn the local HTTP API on. Every request needs `Authorization: Bearer
/// <token>`; a blank `token` makes Voxxa generate one. Returns the token in
/// force so the GUI can show it.
#[tauri::command]
pub async fn start_http_api(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    port: u16,
    token: Option<String>,
) -> Result<String, String> {
    let mut api = state.http_api.lock().await;
    api.start(app, port, token).await
}

#[tauri::command]
pub async fn stop_http_api(state: State<'_, AppState>) -> Result<(), String> {
    let mut api = state.http_api.lock().await;
    api.stop();
    Ok(())
}

/// Toggle the always-on-top Stage Display companion window. Used by worship
/// leaders on a confidence monitor — second screen showing what Voxxa
/// thinks is happening.
#[tauri::command]
pub fn toggle_stage_display(app: tauri::AppHandle) -> Result<bool, String> {
    let win = app
        .get_webview_window("stage")
        .ok_or("Stage Display window not configured")?;
    let visible = win.is_visible().map_err(|e| e.to_string())?;
    show_stage(&win, !visible).map_err(|e| e.to_string())?;
    Ok(!visible)
}

/// Show or hide the Stage Display without taking the keyboard from the
/// presentation app, where the keystroke driver's keys must land. On Windows
/// tao's show() is ShowWindow(SW_SHOW), which activates even a "focusable":
/// false window; hide goes the same way so tao's own flag is never used.
pub fn show_stage(win: &tauri::WebviewWindow, show: bool) -> tauri::Result<()> {
    #[cfg(windows)]
    if let Ok(hwnd) = win.hwnd() {
        #[link(name = "user32")]
        extern "system" {
            fn ShowWindow(hwnd: *mut std::ffi::c_void, cmd: i32) -> i32;
        }
        // SW_SHOWNOACTIVATE = 4, SW_HIDE = 0.
        // SAFETY: a live HWND of this window; ShowWindow only reads it.
        unsafe { ShowWindow(hwnd.0, if show { 4 } else { 0 }) };
        return Ok(());
    }
    if show {
        win.show()
    } else {
        win.hide()
    }
}

/// Build a copy-pasteable diagnostic report (system info + recent log lines).
/// Voxxa never uploads — the user owns where this text goes.
#[tauri::command]
pub async fn generate_diagnostic_report(
    state: State<'_, AppState>,
) -> Result<crate::diagnostics::DiagnosticReport, String> {
    Ok(crate::diagnostics::generate_report(&state).await)
}

/// Test Planning Center credentials. Returns the authenticated user's name.
#[tauri::command]
pub async fn pco_verify(app_id: String, secret: String) -> Result<String, String> {
    let client = PcoClient::new(&app_id, &secret).map_err(|e| e.to_string())?;
    client.verify().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pco_list_service_types(
    app_id: String,
    secret: String,
) -> Result<Vec<PcoServiceType>, String> {
    let client = PcoClient::new(&app_id, &secret).map_err(|e| e.to_string())?;
    client.list_service_types().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pco_list_plans(
    app_id: String,
    secret: String,
    service_type_id: String,
) -> Result<Vec<PcoPlan>, String> {
    let client = PcoClient::new(&app_id, &secret).map_err(|e| e.to_string())?;
    client
        .list_plans(&service_type_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pco_import_plan(
    app_id: String,
    secret: String,
    service_type_id: String,
    plan_id: String,
) -> Result<Vec<Song>, String> {
    let client = PcoClient::new(&app_id, &secret).map_err(|e| e.to_string())?;
    client
        .import_plan(&service_type_id, &plan_id)
        .await
        .map_err(|e| e.to_string())
}

/// Probe localhost ports + browse mDNS for ProPresenter / FreeShow / OpenLP.
/// `timeout_ms` bounds total wall-time; recommended 2000–3000.
#[tauri::command]
pub async fn discover_presenters(
    timeout_ms: Option<u64>,
) -> Result<Vec<DiscoveredService>, String> {
    let timeout = Duration::from_millis(timeout_ms.unwrap_or(2500));
    Ok(discovery::discover_all(timeout).await)
}

/// Run an importer off the UI thread. Sync Tauri commands run on the main
/// thread, so a large file froze the window and a parser panic aborted the
/// app; here a panic becomes an ordinary error.
async fn off_ui_thread<T: Send + 'static>(
    parse: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(parse)
        .await
        .map_err(|_| "the importer failed on this file".to_string())?
        .map_err(|e| e.to_string())
}

/// Parse a text-source song (.txt, OpenLyrics, OpenSong, ChordPro). Returned
/// `Song` is appended to the in-flight setlist by the frontend.
#[tauri::command]
pub async fn parse_song_text(
    content: String,
    format: ImportFormat,
    fallback_title: Option<String>,
) -> Result<Song, String> {
    let fallback = fallback_title.unwrap_or_else(|| "Untitled".to_string());
    off_ui_thread(move || importers::parse_text(format, &content, &fallback)).await
}

/// Parse a binary-source song (.pptx, .pdf, .pro7). `bytes_b64` is base64-encoded raw file bytes.
#[tauri::command]
pub async fn parse_song_bytes(
    bytes_b64: String,
    format: ImportFormat,
    fallback_title: Option<String>,
) -> Result<Song, String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(bytes_b64.as_bytes())
        .map_err(|e| format!("invalid base64: {e}"))?;
    let fallback = fallback_title.unwrap_or_else(|| "Untitled".to_string());
    off_ui_thread(move || importers::parse_bytes(format, &bytes, &fallback)).await
}

/// Search Hymnary.org for public-domain hymns. No auth required.
#[tauri::command]
pub async fn hymnary_search(query: String) -> Result<Vec<HymnaryResult>, String> {
    let client = HymnaryClient::new().map_err(|e| e.to_string())?;
    client.search(&query).await.map_err(|e| e.to_string())
}

/// Fetch a Hymnary hymn's full lyric text. Errors when the hymn is still in
/// copyright (Hymnary only returns text for public-domain hymns).
#[tauri::command]
pub async fn hymnary_fetch(slug: String) -> Result<Song, String> {
    let client = HymnaryClient::new().map_err(|e| e.to_string())?;
    client.fetch_song(&slug).await.map_err(|e| e.to_string())
}

/// Import an EasyWorship 6 SQLite library file. Returns every song in the
/// database — unlike the other importers, one .db file is a whole multi-song
/// library, not a single song.
#[tauri::command]
pub async fn import_easyworship_db(bytes_b64: String) -> Result<Vec<Song>, String> {
    use base64::Engine;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(bytes_b64.as_bytes())
        .map_err(|e| format!("invalid base64: {e}"))?;
    off_ui_thread(move || importers::easyworship::parse_database(&bytes)).await
}

#[tauri::command]
pub async fn get_presenter_state(
    state: State<'_, AppState>,
) -> Result<Option<PresenterState>, String> {
    let p = state.presenter.lock().await;
    match p.current_state().await {
        Ok(s) => Ok(Some(s)),
        Err(crate::CtlError::Unsupported(_)) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
