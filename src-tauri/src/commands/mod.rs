use crate::aligner::{Action, MachineState, Setlist, SmartConfig, Song};
use crate::discovery::{self, DiscoveredService};
use crate::dispatch;
use crate::hymnary::{HymnaryClient, HymnaryResult};
use crate::importers::{self, ImportFormat};
use crate::listen::{self, DetectionRow, Event, Input};
use crate::net_stats::{self, NetworkStats};
use crate::planning_center::{PcoClient, PcoImport, PcoPlan, PcoServiceType};
use crate::position::anchor::By;
use crate::presenters::{
    hotkeys, logged, make_controller, Capabilities, KeystrokeProfile, PresentationController,
    PresenterConfig, PresenterKind, PresenterState,
};
use crate::session::{self, Session};
use crate::setsource;
use crate::transcription::recognizer::{hop_for, PassTimes};
use crate::transcription::{gpu, in_use, DecoderSettings, InUse, Rolling, WhisperModel};
use crate::{AppState, Conductor, Sent, TranscriptionEngine};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager, State};
use tokio::sync::Mutex;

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
    /// 0 following, 1 holding, 2 stopped (`Sent::following`): the Run card and the stage strip.
    pub following: u8,
    /// A move did not land where it was sent: the Run card's Resume card.
    pub position_uncertain: bool,
    /// The slide voxxa counts as on screen (`Sent::global`): the Resume card asks about this
    /// one, the one its answer corrects; after a key failed part-way it trails `current_slide`.
    pub sent_slide: Option<i64>,
    /// Why the follower is holding (`Sent::hold_reason`): 0 none, 2 STOP, 3 audio_gap,
    /// 4 decoder_stall, 5 slow, 6 sound_no_words (1 is not used any more). The Run
    /// card and the stage name it.
    pub hold_reason: u8,
    /// Any VAD voice heard this session (the heartbeat's `last_speech`): false means
    /// "Hearing nothing yet" instead of "Hearing talking, not a song".
    pub heard_voice: bool,
    /// How long the graphics card has been tried by now: Start is off until it is over.
    pub getting_ready_ms: Option<u64>,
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
    /// A slide change went out to the app; false for a place that is only noted (`send_on`).
    pub moved: bool,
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
        Event::Input(_) | Event::Error(_) | Event::Trace(_) => GuiEvent::Nothing,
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
/// launch's today's set (`setsource::today_app`): no FreeShow asked, nothing sent. While voxxa
/// follows, a list that will load is STOP first: no line heard moves a slide by itself.
#[tauri::command]
pub async fn load_setlist(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    setlist_json: Option<String>,
) -> Result<Vec<Song>, String> {
    let Some(json) = setlist_json else {
        return Ok(setsource::today_app(&state).await);
    };
    let setlist: Setlist = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    // A load voids a Ready and waits for a start in progress.
    let _one = state.readiness.gate.changing().await;
    crate::aligner::check_setlist(&setlist.setlist)?;
    crate::position::manual::follow(&app, 3, 2, crate::flags::ManualBy::Songs).await;
    Ok(setsource::load_app(&state, setlist.setlist).await)
}

/// The health page's "Refresh from FreeShow": the loaded order re-sliced
/// from FreeShow's slides now, the set file written again, the conductor rebuilt. Refused
/// while voxxa follows and while FreeShow does not answer.
#[tauri::command]
pub async fn refresh_set_from_freeshow(state: State<'_, AppState>) -> Result<Vec<Song>, String> {
    let _one = state.readiness.gate.changing().await;
    setsource::may_refresh_app(&state).await?;
    let songs = (state.sessions.set.lock().unwrap().as_ref()).map(|s| s.songs.clone());
    Ok(setsource::load_app(&state, songs.ok_or("No setlist loaded")?).await)
}

/// The operator's inline slide edit (`setsource::edit_on`). It waits for a load or a start in
/// progress, so neither puts the old words back over it.
#[tauri::command]
pub async fn update_slide_text(
    state: State<'_, AppState>,
    global_index: usize,
    text: String,
) -> Result<(), String> {
    let _one = setsource::ARMING.lock().await;
    let (parts, dir) = (
        (&state.sessions.set, &*state.conductor),
        setsource::sets_dir(),
    );
    setsource::edit_on(parts, global_index, text, dir.as_deref()).await
}

#[tauri::command]
pub async fn get_smart_config(state: State<'_, AppState>) -> Result<SmartConfig, String> {
    Ok(state.smart_config.lock().await.clone())
}

/// Update smart-blanking thresholds. Hot-swaps into the active conductor so
/// the change takes effect immediately without losing position.
#[tauri::command]
pub async fn set_smart_config(state: State<'_, AppState>, cfg: SmartConfig) -> Result<(), String> {
    let cfg = cfg.for_app();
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
        return Err(crate::gate::NO_SETLIST.into());
    }
    // The start gate: a fresh Ready with no change since, and not following; decided before
    // the microphone opens, as the re-arm after STOP FOLLOWING was.
    let mode = crate::gate::following(state).await;
    state.readiness.gate.admit(Instant::now(), mode)?;
    // A STOP counts against this start from the note, taken before the keys are bound so that a
    // press as they bind is not swallowed by op 4; from here to the return they stay bound.
    let noted = state.sent.lock().await.stops();
    let _keys = hotkeys::keep(app);
    // Manual re-arms in place on the session's own mic, whose decoder is armed: it waits on no
    // engine lock, which the live loop holds for a whole pass. First it
    // re-anchors on the app's slide.
    if mode == crate::gate::Following::Manual && state.readiness.gate.new_mic().is_none() {
        crate::position::reanchor(state, Instant::now(), noted).await?;
        return crate::position::rearm(app, noted).await;
    }
    // The app's decoder, as voxxad's flags set it; on the hand-back,
    // before the old session ends, so a refusal here leaves it running.
    crate::transcription::arm(&state.transcription).await?;
    // After a mic change a new session begins on the selected mic, anchored on the app's slide
    // while the old session still runs; the anchor ends the old run.
    if mode == crate::gate::Following::Manual {
        crate::position::reanchor(state, Instant::now(), noted).await?;
        stop_session(state).await;
    }
    // A new session begins only after the last loop's exit tail has run.
    let idle = state.sessions.idle.clone().lock_owned().await;
    // Songs armed: the set re-sliced from FreeShow as Refresh does, unless inside a song.
    if let Some(songs) = setsource::at_songs_app(state).await {
        let _ = app.emit("set-refreshed", songs);
    }
    // The counted op 4 before the mic opens: a STOP since `admit` refuses the start here.
    crate::position::rearm(app, noted).await?;
    let (rx, run) = {
        let mut audio = state.audio.lock().await;
        state
            .sessions
            .begin(|| audio.start().map_err(|e| e.to_string()))?
    };
    // Off then Songs inside a song keeps the slide: the conductor's clocks start now. Not on
    // the hand-back, whose anchor waits for a voice.
    if let (crate::gate::Following::Off, Some(c)) = (mode, state.conductor.lock().await.as_mut()) {
        c.resume(Instant::now());
    }
    // The app's own Sunday log: voxxad's lines with no hypothesis or window line;
    // the set's fingerprint and file, and the decoder, as voxxad's start line has them.
    let (setlist, set_file) = setsource::start_info(&state.sessions.set);
    let ears = in_use();
    let mut rolling = Rolling::new(state.transcription.clone());
    rolling.hop_ms = hop_for(ears.as_ref().and_then(|e| e.pass_ms));
    let info = json!({ "mode": "gui", "shadow": false, "config": state.smart_config.lock().await.clone(),
        "presenter": state.presenter.lock().await.kind(), "setlist": setlist, "set_file": set_file,
        "decoder": ears.as_ref().map(|e| DecoderSettings::app(&e.model)), "hop_ms": rolling.hop_ms,
        "model": ears.as_ref().map(|e| e.model.filename()), "backend": ears.as_ref().map(|e| e.backend) });
    *state.sessions.log.lock().unwrap() = Session::app(info);
    // The watchdog thread reads the heartbeat the sink and recogniser wrappers below feed.
    let readiness = state.readiness.clone();
    let _watchdog = readiness.watch(state.sent.clone(), run.clone());
    // The presenter probe: a lost app puts voxxa in Manual with a flag, for this session only.
    // A hand-back keeps the baseline it anchored.
    crate::position::spawn(app, run.clone(), mode == crate::gate::Following::Manual);

    let vad = state.vad.clone();
    let (conductor, sessions) = (state.conductor.clone(), state.sessions.clone());
    let app = app.clone();
    // Capture the runtime handle so spawn_blocking can call back into async-land
    // without building a fresh runtime each iteration.
    let rt_handle = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || {
        let _idle = idle;
        let mut emit = |name: &'static str, payload: String| {
            let _ = app.emit_str(name, payload);
        };
        // Passes `gui_sink`'s operator flag through unchanged (always false). Each move's
        // fate is logged right after its `action` line: sent (1) or refused (0) with
        // a reason code (dispatch::refusal_code), so a refused move is visible in the log;
        // a `Noop` (the loop's tick) has no action line and no fate line.
        let mut send = |action: Action, total, operator| {
            let r = rt_handle.block_on(dispatch(&app, action.clone(), total, operator));
            session::trace_dispatch(&sessions.log, &action, &r);
            rt_handle.block_on(crate::position::manual::after_send(&app, &action, &r, &run));
            r
        };
        // The log's lines are held through the event's dispatch and written after
        // it: no disk write waits in front of a key, and `t` never goes back.
        let sink = readiness.observe(|now, event| {
            session::hold_into(&sessions.log, now, &event);
            gui_sink(event, &mut emit, &mut send);
            session::flush_into(&sessions.log);
        });
        // `disconnected` distinguishes a clean stop (operator hit stop) from
        // the audio device dropping out underneath us. The frontend listens
        // for `listening-stopped` so it can re-arm the start button either way.
        // The recogniser is kept for the stop line's `passes` (its `pass_ms`, as voxxad's).
        let mut hop = readiness.timed(rolling);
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
        // The stop line carries `passes` as voxxad's does, over every pass of the session;
        // the health page reads its p95 from the heartbeat instead.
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

/// True when a voxxa window has the keyboard focus, so synthetic keys would
/// land in voxxa itself.
fn voxxa_focused(app: &tauri::AppHandle) -> bool {
    use crate::presenters::keystroke;
    let webview = app
        .webview_windows()
        .values()
        .any(|w| w.is_focused().unwrap_or(false));
    keystroke::own_window_focused(keystroke::foreground_pid(), webview)
}

/// Send one action to the presenter (see `dispatch::drive`) and tell the GUI.
/// Every path that changes the audience screen comes through here or, for
/// Next and Back one, through the same `send_on` (`position::manual::step_on`):
/// the listening loop, the buttons, the tray and the HTTP API. `operator` marks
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
    // The presenter lock, the conductor's look at the loop's move under it (a move from before a
    // re-anchor is refused), then `Sent` (`position::anchor::send_on`).
    let by = [By::Loop, By::Hand][usize::from(operator)];
    let (parts, how) = ((&*s.conductor, &*s.sent), (voxxa_focused(app), by));
    let (r, tell) = crate::position::anchor::send_on(&s.presenter, parts, &action, how).await;
    if let Some(moved) = tell {
        advanced(app, action, total_slides, moved);
    }
    r
}

/// Tell the GUI of a Goto that went, or of a refusal that still moved `sent` (dispatch::tell_gui).
fn advanced(app: &tauri::AppHandle, action: Action, total_slides: Option<usize>, moved: bool) {
    if let Action::Goto {
        global_index,
        slide_text,
        next_slide_text,
        song_title,
        ..
    } = action
    {
        let _ = app.emit(
            "slide-advanced",
            SlideAdvanced {
                slide_index: global_index,
                total_slides: total_slides.unwrap_or(global_index + 1),
                slide_text,
                next_slide_text,
                song_title,
                moved,
            },
        );
    }
}

/// Blank the audience output now: the operator's Blank button and the tray (`source` 2, the
/// screen's code) and the HTTP API (1). `send_on` tells the conductor, so its next lyric match
/// unblanks. A Blank by hand is a hand move: once it went out, voxxa enters
/// Manual if it was following; a blank that fails changes nothing.
pub async fn blank_output(app: &tauri::AppHandle, source: u8) -> Result<(), String> {
    dispatch(app, Action::Blank, None, true).await?;
    crate::position::manual::hand_move(app, source).await;
    Ok(())
}

/// Milliseconds since the epoch: the `t` of `/state` and of the `operator` trace.
pub fn now_ms() -> u64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as u64
}

/// One numbers-only `trace` line of `kind: operator`, into
/// the session log and out as the `trace` event. `kind_code` 2–4
/// are `Sent::follow`'s codes (1 is not used any more); then 7 Next, 8 Back one, 9 the Resume card's
/// Yes, 10 its "behind", 11 its "ahead". `source` 0 a key, 1 the HTTP API, 2 the screen,
/// 3 the presenter probe (STOP on a lost app), 4 the presentation app (a
/// move made in it).
pub(crate) fn operator_trace(app: &tauri::AppHandle, kind_code: u8, source: u8) {
    session::operator_into(&app.state::<AppState>().sessions.log, kind_code, source);
    let line =
        json!({ "kind": "operator", "t": now_ms(), "kind_code": kind_code, "source": source });
    let _ = app.emit("trace", line);
}

/// STOP (code 3) from a key (`source` 0), the HTTP API (1), the screen (2) or the presenter
/// probe (3), or another `Sent::follow` code. Each change is one `operator` trace line.
/// Listening is never touched. A STOP press while a session runs raises the `manual` flag,
/// cause `stop` (`position::manual::follow`).
pub async fn set_following(app: &tauri::AppHandle, op: u8, source: u8) {
    crate::position::manual::follow(app, op, source, crate::flags::ManualBy::Stop).await;
}

/// The screen's STOP (code 3): the Run card's STOP button. It takes no argument, so the screen
/// sends nothing else: no re-arm and none of the watchdog's codes.
#[tauri::command]
pub async fn follow(app: tauri::AppHandle) {
    set_following(&app, 3, 2).await;
}

/// The Resume card's answer (`Sent::resume`): the screen shows the slide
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
    /// The app's own session log, open while a session runs.
    pub log: session::Slot,
    /// The set as built: the songs the conductor runs, their FreeShow ids
    /// and fingerprints, the set file's name.
    pub set: setsource::Slot,
    /// Held by a session's listening loop until its exit tail has run.
    pub idle: Arc<tokio::sync::Mutex<()>>,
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
    let parts = (&*state.conductor, &*state.sent, &*state.transcription);
    Ok(status_on(parts, &state.sessions, &state.readiness).await)
}

/// `get_status` on the parts, so the tests run it with the locks held.
pub async fn status_on(
    (conductor, sent, engine): (
        &Mutex<Option<Conductor>>,
        &Mutex<Sent>,
        &Mutex<TranscriptionEngine>,
    ),
    sessions: &Sessions,
    readiness: &crate::readiness::Shared,
) -> StatusInfo {
    // The record of the model in memory answers without the engine's lock, which the live loop
    // holds for a whole pass. With none, one may be loading: wait for it, unless the
    // graphics card is being tried, which the page says.
    let getting_ready = gpu::getting_ready();
    let model_loaded = crate::transcription::loaded_model().is_some()
        || (getting_ready.is_none() && engine.lock().await.current_model().is_some());
    // `sent` first, and let go: a send in flight holds it until the slides app answers. The
    // conductor's fields are read after that wait, so they are never as old as a send.
    let sent = *sent.lock().await;
    let now = conductor.lock().await;
    let (current_slide, total_slides, machine_state, is_blank, song_title) = match &*now {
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
    drop(now);
    StatusInfo {
        is_running: sessions.is_running(),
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
        heard_voice: readiness.heartbeat.beat().voice.is_some(),
        getting_ready_ms: getting_ready.map(|d| d.as_millis() as u64),
    }
}

#[tauri::command]
pub async fn list_audio_devices() -> Result<Vec<String>, String> {
    crate::AudioEngine::list_devices().map_err(|e| e.to_string())
}

/// Pick the input device to capture from. `None` (or empty string) means use
/// the OS default. Takes effect on the next `start_listening` call — we don't
/// hot-swap mid-capture because that would drop the audio buffer and confuse
/// the conductor. A different device voids a Ready, through the gate.
#[tauri::command]
pub async fn select_audio_device(
    state: State<'_, AppState>,
    app: tauri::AppHandle,
    device: Option<String>,
) -> Result<(), String> {
    crate::gate::mic(&state, &app, device).await;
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
pub async fn load_model(
    state: State<'_, AppState>,
    model_name: String,
) -> Result<Option<InUse>, String> {
    let model = parse_model(&model_name)?;
    if !cfg!(feature = "gpu-vulkan") {
        let loaded = crate::transcription::load(&state.transcription, &model).await;
        return loaded.map_err(logged).map(|()| in_use());
    }
    // The model leaves the card before the next one is tried, and the loop would hear nothing. So a
    // new start is refused from the marker on (`arm`), one in progress ends first and wins, and a
    // check made before the load's end does not count (`Gate::changing`).
    let songs_off = || match state.sessions.is_running() {
        true => Err("Turn Songs off first, then change the model.".to_string()),
        false => Ok(()),
    };
    songs_off()?;
    let _getting = gpu::Getting::ready();
    drop(state.readiness.gate.changing().await);
    songs_off()?;
    let loaded = crate::transcription::load(&state.transcription, &model).await;
    drop(state.readiness.gate.changing().await);
    loaded.map_err(logged).map(|()| in_use())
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
    .map_err(|e| e.to_string())?;
    // A check made before this model was there does not count for it.
    if cfg!(feature = "gpu-vulkan") {
        drop(state.readiness.gate.changing().await);
    }
    Ok(())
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
    // number; a 0 reaches `dispatch::step`, which refuses it.
    let delta = delta.signum();
    refuse_keys_from_voxxa(state, app).await?;
    let parts = (&*state.conductor, &*state.sent);
    let step = crate::position::manual::step_on(&state.presenter, parts, delta, voxxa_focused(app));
    let (moved, tell) = step.await;
    if let Some((action, total, moved)) = tell {
        advanced(app, action, Some(total), moved);
    }
    // A hand move puts voxxa in Manual, whether or not the step went.
    crate::position::manual::hand_move(app, source).await;
    // The operator's own move as one trace line (7 Next, 8 Back one): the Run
    // card's reason line and the stage strip read it. A refused step writes none.
    if moved.is_ok() {
        operator_trace(app, 7 + u8::from(delta < 0), source);
    }
    moved.map_err(logged)
}

/// With the keystroke driver, refuse an operator step while voxxa has the
/// focus before the conductor moves, so the conductor never runs ahead of
/// a screen that did not move.
async fn refuse_keys_from_voxxa(state: &AppState, app: &tauri::AppHandle) -> Result<(), String> {
    let p = state.presenter.lock().await;
    dispatch::refuse_if_focused(p.as_ref(), voxxa_focused(app)).map_err(logged)
}

#[tauri::command]
pub async fn blank_manual(app: tauri::AppHandle) -> Result<(), String> {
    blank_output(&app, 2).await.map_err(logged)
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
    // A hand move puts voxxa in Manual, whether or not the jump went.
    crate::position::manual::hand_move(&app, 2).await;
    r.map_err(logged)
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
    /// FreeShow only: unset means `true`.
    #[serde(default)]
    pub require_password: Option<bool>,
}

#[tauri::command]
pub async fn connect_presenter(
    state: State<'_, AppState>,
    args: ConnectPresenterArgs,
) -> Result<PresenterInfo, String> {
    // The shared reconnect order: `ARMING` first (through the gate, which voids a Ready),
    // so no start or re-arm begins during the connect; the refusal while following before anything
    // connects; the reset after the swap.
    let _one = state.readiness.gate.changing().await;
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
    new_driver.connect(cfg).await.map_err(logged)?;
    let active = setsource::change_app(&state.presenter, &state.sessions.set, new_driver).await;
    // Nothing has been sent to the new presenter yet; STOP and the holds are kept.
    state.sent.lock().await.reconnect();
    Ok(presenter_info(active.as_ref()))
}

fn presenter_info(p: &dyn PresentationController) -> PresenterInfo {
    PresenterInfo {
        kind: p.kind(),
        display_name: p.kind().display_name(),
        connected: p.is_connected(),
        capabilities: p.capabilities(),
    }
}

#[tauri::command]
pub async fn disconnect_presenter(state: State<'_, AppState>) -> Result<(), String> {
    let mut p = state.presenter.lock().await;
    p.disconnect().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_presenter_info(state: State<'_, AppState>) -> Result<PresenterInfo, String> {
    Ok(presenter_info(state.presenter.lock().await.as_ref()))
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
/// <token>`; a blank `token` makes voxxa generate one. Returns the token in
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
/// leaders on a confidence monitor — second screen showing what voxxa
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
/// voxxa never uploads — the user owns where this text goes.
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
) -> Result<PcoImport, String> {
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
