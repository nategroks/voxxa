//! The page's side of the check: one Tauri command gathers the inputs from the app's
//! own state and the page's saved choices, evaluates, remembers the answer for `/state` and the
//! re-arm, and binds the hotkeys so a real F20 reaches the STOP key test (the HOLD
//! test's row). Nothing dispatches: no loop
//! starts, the presenter is only asked where it is, and a stale hold is cleared first. `Probe`
//! is what the page and `voxxad --check-ready` gather the same way.

use super::check::{self, App, Inputs};
use super::manifest::Manifest;
use super::remote;
use crate::presenters::keystroke::{is_presenter_exe, process_paths};
use crate::setsource;
use crate::transcription::{fallback, in_use};
use crate::{gate, hotkeys, AppState, AudioEngine, PresenterKind, SmartConfig, Song};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn check_ready(
    state: State<'_, AppState>,
    app: AppHandle,
    device: Option<String>,
    profile: Option<String>,
    saved: Option<String>,
    songs: Option<Vec<Song>>,
) -> Result<Value, String> {
    // A stale watchdog hold from before the page is cleared, only with no session running: one
    // started from the HTTP API or Advanced while the page is open keeps its hold.
    let running = state.sessions.is_running();
    if !running {
        state.sent.lock().await.follow(2);
    }
    // The gate's record of this check: Not ready unless it ends in `done`. The whole
    // gathering runs under its 20 s limit, from the presenter's kind on. A rehearsal
    // ends first: it has the microphone.
    let gate = &state.readiness.gate;
    let record = gate.checking_after(crate::rehearsal::over()).await?;
    // From here on, not from the answer: voxxa can start by itself on it, and a pedal that says STOP
    // meanwhile ends that. A rehearsal has just given the keys back.
    hotkeys::bind(&app);
    let hb = &state.readiness.heartbeat;
    let gathering = async {
        let driver = state.presenter.lock().await.kind();
        // A cleared output is an answer; the set against FreeShow is asked only between
        // services, and only of a FreeShow that answers.
        let answering = match driver {
            PresenterKind::Keystroke => None,
            _ => Some(state.presenter.lock().await.answers().await),
        };
        // Side by side, for the check of the songs may take most of the 20 s.
        let songs = songs.unwrap_or_default();
        let known = setsource::known_app(&state, &songs);
        let (set, known) = tokio::join!(setsource::check_app(&state), known);
        let statuses = check::statuses(songs.len(), known);
        fallback::before_songs(&state.transcription, running);
        // The loaded model's file, kept as it loaded: not under the engine's lock, which a live
        // pass holds for its whole decode, so a Manual check waits on no pass.
        let model = crate::transcription::loaded_model();
        let kind = match driver {
            PresenterKind::FreeShow => "freeshow",
            PresenterKind::Keystroke if profile.as_deref() == Some("worship_tools_presenter") => {
                "keystroke"
            }
            PresenterKind::Keystroke => "keys",
            _ => "other",
        };
        // In Manual the session's live level stands in for the sample, unless the mic
        // changed.
        let live = state.readiness.gate.live(running, || hb.beat());
        let inputs = tauri::async_runtime::spawn_blocking(move || {
            gate::inputs(live, Instant::now(), |seconds| {
                let old = data_dir("manifests").as_deref().and_then(latest_manifest);
                let probe = Probe {
                    // No saved choice: the session listens to the default input, so the check does too.
                    device: device.or_else(|| Some("Default".into())),
                    seconds,
                    songs: &songs,
                    app: App::probe(kind, answering, false),
                    // The model loaded now, hashed once per file; the
                    // page has no FreeShow version to read, so the rehearsal's is carried, as
                    // `--check-ready` does without the flag.
                    model_sha256: model.and_then(|p| gate::model_hash(&p)).unwrap_or_default(),
                    freeshow_version: old.as_ref().and_then(|m| m.freeshow_version.clone()),
                    old,
                    sessions: data_dir("sessions"),
                    reports: data_dir("reports"),
                    hold: 5,
                    remote: None,
                    vram_mib: None,
                    plan_date_ok: None,
                };
                probe.inputs().0
            })
        });
        // The set against FreeShow is the page's alone; `--check-ready` has none.
        let inputs = inputs.await.map(|i| Inputs { set, statuses, ..i });
        inputs.map(|inputs| (driver, inputs))
    };
    let (driver, inputs) = record.timed(gathering).await?;
    let report = check::evaluate(&inputs);
    state.readiness.checked(report.health);
    // Only a build with the card says what the ears run on; false: no model at all.
    let ears = cfg!(feature = "gpu-vulkan").then(|| in_use().map_or(json!(false), |e| json!(e)));
    // The page's Start follows the gate's own answer: with an app `saved` that was not reached, both say no.
    let can_start = report.can_start && ears != Some(json!(false));
    let can_start = record.done(can_start, driver, saved.as_deref());
    // The last session's pass p95 (kept in the heartbeat until the next session's relay): the page's note.
    let mut json = report.json();
    json["can_start"] = json!(can_start);
    json["ears"] = json!(ears);
    json["pass_p95"] = serde_json::json!(hb.p95_ms(Instant::now(), Duration::from_secs(604_800)));

    Ok(json)
}

/// The page closed without a start: the keys bound for the STOP key test are released, unless a
/// session runs (it bound them and needs them).
#[tauri::command]
pub fn release_hotkeys(state: State<'_, AppState>, app: AppHandle) {
    if !state.sessions.is_running() {
        hotkeys::unbind(&app);
    }
}

impl App {
    /// The slides-app probe's result: `kind` as the rows read it, whether its API answered, the
    /// LAN self-probe, and whether `Presenter.exe` runs (read here, once).
    pub fn probe(kind: &str, answering: Option<bool>, lan_answers: bool) -> App {
        App {
            kind: kind.into(),
            answering,
            lan_answers,
            presenter_running: process_paths().iter().any(|p| is_presenter_exe(p)),
            elevated: None,
        }
    }
}

/// What both front doors gather the same way: the device list and the level sample, the manifest
/// diff, the folders, the system checks. What voxxa knows of the songs each of them asks the memory. The
/// canary is the CLI's alone.
pub struct Probe<'a> {
    pub device: Option<String>,
    pub seconds: Duration,
    pub songs: &'a [Song],
    pub app: App,
    pub old: Option<Manifest>,
    pub model_sha256: String,
    pub freeshow_version: Option<String>,
    pub sessions: Option<PathBuf>,
    pub reports: Option<PathBuf>,
    pub hold: u8,
    pub remote: Option<bool>,
    pub vram_mib: Option<u32>,
    pub plan_date_ok: Option<bool>,
}

impl Probe<'_> {
    /// The inputs, and the manifest of what runs now (to diff, or to write).
    pub fn inputs(self) -> (Inputs, Manifest) {
        let devices = AudioEngine::list_devices().unwrap_or_default();
        let sample = |d: &str| sample_level(Some(d), self.seconds);
        let level = (self.device.as_deref())
            .filter(|_| !self.seconds.is_zero())
            .and_then(sample);
        let now = epoch_secs();
        let version = env!("CARGO_PKG_VERSION");
        let config = SmartConfig::default();
        let old = self.old.as_ref();
        let current = Manifest::now(
            version,
            self.model_sha256,
            &config,
            self.songs,
            self.freeshow_version,
            old,
            now,
        );
        let diff = old.map(|m| m.diff(&current));
        let age = old.map(|m| now.saturating_sub(m.written_at) as f64 / 86_400.0);
        let inputs = Inputs {
            device: self.device,
            devices,
            peak_db: level.map(|l| l.0),
            floor_db: level.map(|l| l.1),
            hum: None,
            app: self.app,
            songs: self.songs.len(),
            plan_date_ok: self.plan_date_ok,
            statuses: vec![1; self.songs.len()], // until the memory was asked
            manifest: diff,
            manifest_age_days: age,
            hold: self.hold,
            sessions_writable: self.sessions.as_deref().is_some_and(writable),
            reports_writable: self.reports.as_deref().is_some_and(writable),
            remote: self.remote.unwrap_or_else(remote::is_remote_session),
            reboot_pending: remote::reboot_pending(),
            vram_mib: self.vram_mib,
            canary: None,
            set: None,
        };
        (inputs, current)
    }
}

/// The app's data folders: sessions, reports, manifests.
pub fn data_dir(sub: &str) -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("voxxa").join(sub))
}

/// A folder is writable when a probe file can be created and removed in it.
pub fn writable(dir: &Path) -> bool {
    let probe = dir.join(".readiness-probe");
    std::fs::create_dir_all(dir).is_ok()
        && std::fs::write(&probe, b"").is_ok()
        && std::fs::remove_file(&probe).is_ok()
}

/// The newest manifest in the app's own folder, when there is one.
pub fn latest_manifest(dir: &Path) -> Option<Manifest> {
    let mut files: Vec<PathBuf> = (std::fs::read_dir(dir).ok()?.flatten())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files.last().and_then(|p| Manifest::read(p).ok())
}

/// Peak and floor in dBFS over `secs` of the named device (opened for the sample only, then
/// dropped); the floor is the quietest 100 ms chunk's RMS.
pub fn sample_level(device: Option<&str>, secs: Duration) -> Option<(f32, f32)> {
    let mut audio = AudioEngine::new();
    audio.select_device(
        device
            .map(str::to_string)
            .filter(|d| !d.eq_ignore_ascii_case("default")),
    );
    let rx = audio.start().ok()?;
    let (mut peak, mut floor, began) = (0.0f32, f32::MAX, std::time::Instant::now());
    while began.elapsed() < secs {
        let Ok(chunk) = rx.recv_timeout(Duration::from_millis(500)) else {
            break;
        };
        let energy: f32 = chunk.iter().map(|s| s * s).sum();
        peak = peak.max(chunk.iter().fold(0.0f32, |m, s| m.max(s.abs())));
        floor = floor.min((energy / chunk.len().max(1) as f32).sqrt());
    }
    let db = |x: f32| 20.0 * x.max(1e-6).log10();
    Some((db(peak), db(floor)))
}

/// Seconds since the epoch, for the manifest's age.
pub fn epoch_secs() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| d.as_secs())
}
