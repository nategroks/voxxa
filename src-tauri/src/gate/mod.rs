//! The start gate: one start rule for every way in. A session starts,
//! or re-arms from Manual, only on a Ready under 60 s old with no load, Refresh, reconnect, mic
//! change or STOP since, and only while voxxa is not following.

pub mod http;

use crate::flags::{self, Flag};
use crate::readiness::check::{Inputs, Row};
use crate::readiness::{heartbeat::Beat, manifest::sha256_file};
use crate::{AppState, PresenterKind, Sent, Sessions};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime};

/// A Ready stays good this long.
pub const FRESH: Duration = Duration::from_secs(60);
/// The check gives up after this long (the 10 s sample plus 10 s).
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
/// A Companion start waits this long for the window's verdict, then answers 202.
pub const REPLY_CAP: Duration = Duration::from_secs(20);
/// The window must begin the check this long after `gate-check`, or the start answers 503.
pub const CHECK_OPEN: Duration = Duration::from_secs(5);
/// The start guard with no set loaded: a refusal over HTTP (409), like the gate's own.
pub const NO_SETLIST: &str = "No setlist loaded. Load a setlist first.";
/// `check_ready`'s error when it ran past `CHECK_TIMEOUT`: the page shows its time-out sentence.
pub const TIMED_OUT: &str = "check_timed_out";
/// The live session's level counts only from a chunk this fresh.
const LIVE: Duration = Duration::from_secs(2);
/// The refusal when no fresh Ready allows a start.
pub const NO_READY_MSG: &str =
    "I need to check everything first. Press “Let voxxa change slides” and I'll do that.";
/// A start while voxxa follows.
pub const FOLLOWING_MSG: &str = "I'm already following.";

/// The gate's record (on `readiness::Shared`): the change count, the last check's verdict and,
/// while the running session's capture is an old mic, the message about the new one as Manual says
/// it.
#[derive(Default)]
pub struct Gate {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    epoch: u64,
    last: Option<Verdict>,
    new_mic: Option<Flag>,
    /// Checks begun, and checks running now: the 503 rule.
    began: u64,
    running: u32,
    /// The Companion start's pending ticket, the last number given, and the window's answer.
    ticket: Option<http::Ticket>,
    tickets: u64,
    answer: Option<http::Answer>,
}

/// A check in progress: it noted the epoch it began under. Dropped without `done` (a check that
/// failed or timed out), it records Not ready.
pub struct Check<'a> {
    gate: &'a Gate,
    epoch: u64,
    ready: bool,
}

/// A load, Refresh or reconnect in progress: it holds `ARMING`. Dropped, it bumps the epoch
/// again, still inside `ARMING` (its fields drop after), so a check that overlapped the change in
/// any part never counts.
pub struct Changing<'a> {
    gate: &'a Gate,
    _arming: tokio::sync::MutexGuard<'static, ()>,
}

impl Drop for Changing<'_> {
    fn drop(&mut self) {
        self.gate.lock().epoch += 1;
    }
}

impl Check<'_> {
    /// The verdict, read as the check lands, and handed back: `can_start`, and the active driver
    /// (`kind`) is the app that the window has `saved`. When that app was not reached the driver is
    /// the arrow keys', which go to whatever window is in front. No app saved, or one that is meant
    /// to get key presses (`keystroke`), asks nothing of the driver.
    pub fn done(mut self, can_start: bool, kind: PresenterKind, saved: Option<&str>) -> bool {
        let reached = |s: &str| s == "keystroke" || serde_json::json!(kind) == s;
        self.ready = can_start && saved.is_none_or(reached);
        self.ready
    }
    /// The check's gathering, cut at `CHECK_TIMEOUT`: `TIMED_OUT` then, and the guard drops
    /// without `done`.
    pub async fn timed<T, E: std::fmt::Display>(
        &self,
        gathering: impl std::future::Future<Output = Result<T, E>>,
    ) -> Result<T, String> {
        match tokio::time::timeout(CHECK_TIMEOUT, gathering).await {
            Ok(r) => r.map_err(|e| e.to_string()),
            Err(_) => Err(TIMED_OUT.into()),
        }
    }
}

/// Where voxxa stands, from whether a session runs and `Sent`'s STOP.
pub async fn following(state: &AppState) -> Following {
    following_on(&state.sent, &state.sessions).await
}

/// `following` on the parts.
pub async fn following_on(sent: &tokio::sync::Mutex<Sent>, sessions: &Sessions) -> Following {
    let stopped = sent.lock().await.following() == 2;
    match (sessions.is_running(), stopped) {
        (false, _) => Following::Off,
        (true, false) => Following::On,
        (true, true) => Following::Manual,
    }
}

/// `select_audio_device`: the device stored under `ARMING`, taken before the audio
/// lock as a start takes them, then `Gate::mic` on whether it differs; its flag goes to the window.
/// The window sends the saved device each time it opens: the same one changes nothing.
pub async fn mic(state: &AppState, app: &tauri::AppHandle, device: Option<String>) {
    let device = device.filter(|s| !s.is_empty());
    let _one = crate::setsource::ARMING.lock().await;
    let old = state.audio.lock().await.select_device(device.clone());
    let (at, gate) = (following(state).await, &state.readiness.gate);
    if let Some(flag) = gate.mic(old != device, at, device.as_deref()) {
        crate::position::emit(app, &flag);
    }
}

/// The check's input step: with no `live` beat, `gather` takes the 10 s sample (the
/// block's); with one, it takes none, and the Sound row reads the live session's level from a
/// chunk under 2 s old: the input chain's RMS line when it is on, else the `Mic` event's RMS, with
/// no floor. Its RMS reads lower than the sample's peak; Sound red does not block.
pub fn inputs(live: Option<Beat>, now: Instant, gather: impl FnOnce(Duration) -> Inputs) -> Inputs {
    let i = gather(Duration::from_secs(10) * u32::from(live.is_none()));
    let Some(b) = live else { return i };
    let fresh = b
        .chunk
        .is_some_and(|c| now.saturating_duration_since(c) < LIVE);
    let mic = b.mic_rms.map(|r| 20.0 * r.max(1e-6).log10());
    let (peak_db, floor_db) = (b.rms_db.or(mic), b.floor_db);
    Inputs {
        peak_db: peak_db.filter(|_| fresh),
        floor_db: floor_db.filter(|_| fresh),
        ..i
    }
}

/// The loaded model's hash, kept per path with the file's size and modified time: a check
/// reads the metadata, and hashes the file again only when either changed. `None` when the file
/// cannot be read. `voxxad --check-ready` keeps `sha256_file`: one check per process.
pub fn model_hash(path: &Path) -> Option<String> {
    static KEPT: Mutex<BTreeMap<PathBuf, (u64, SystemTime, String)>> = Mutex::new(BTreeMap::new());
    let meta = std::fs::metadata(path).ok()?;
    let key = (meta.len(), meta.modified().ok()?);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    match kept.get(path) {
        Some((len, at, hash)) if (*len, *at) == key => Some(hash.clone()),
        _ => {
            let hash = sha256_file(path).ok()?;
            kept.insert(path.into(), (key.0, key.1, hash.clone()));
            Some(hash)
        }
    }
}

impl Drop for Check<'_> {
    fn drop(&mut self) {
        let (ready, epoch) = (self.ready, self.epoch);
        let mut g = self.gate.lock();
        g.running -= 1;
        g.last = Some(Verdict {
            ready,
            at: Instant::now(),
            epoch,
        });
    }
}

impl Gate {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// A check begins: it notes the epoch and clears the last verdict.
    pub fn checking(&self) -> Check<'_> {
        let mut g = self.lock();
        (g.last, g.began, g.running) = (None, g.began + 1, g.running + 1);
        Check {
            gate: self,
            epoch: g.epoch,
            ready: false,
        }
    }
    /// A check that must wait for a rehearsal to end (`first`), within its limit. It has begun at once,
    /// so a Companion start sees it in time; the one that counts begins after the wait, for the
    /// rehearsal's own start is a change.
    pub async fn checking_after(
        &self,
        first: impl std::future::Future<Output = ()>,
    ) -> Result<Check<'_>, String> {
        let begun = self.checking();
        let wait = async {
            first.await;
            Ok::<_, String>(())
        };
        begun.timed(wait).await?;
        Ok(self.checking())
    }
    /// `Sent::follow`'s code as applied: STOP (3) while a session runs voids a Ready, so a
    /// start from Manual needs a check since; a STOP with no session (the check page's key test)
    /// leaves it. The re-arm (4) ends a mic change: the next session opens the selected mic.
    pub fn operator(&self, op: u8, running: bool) {
        let mut g = self.lock();
        g.epoch += u64::from(op == 3 && running);
        g.new_mic = g.new_mic.take().filter(|_| op != 4);
    }
    /// A load, Refresh or reconnect: takes `ARMING`, bumps the epoch, and returns the guard the
    /// caller holds to its end.
    pub async fn changing(&self) -> Changing<'_> {
        let arming = crate::setsource::ARMING.lock().await;
        self.lock().epoch += 1;
        Changing {
            gate: self,
            _arming: arming,
        }
    }
    /// Inside `ARMING`, in `position::start`: `decide(Way::Window, ..)` as a Result.
    pub fn admit(&self, now: Instant, following: Following) -> Result<(), String> {
        let g = self.lock();
        match decide(Way::Window, g.last, g.epoch, now, following, false) {
            Step::Start => Ok(()),
            Step::Following => Err(FOLLOWING_MSG.into()),
            _ => Err(NO_READY_MSG.into()),
        }
    }
    /// The mic-flag rule for a store of `device` that `differs` from the last one:
    /// it voids a Ready, marks a running session's capture as the old mic, and raises
    /// `audio_input_changed` when a Ready counted or a session runs. The same device changes nothing.
    /// While voxxa changes slides the flag says that the old mic is still in use; in Manual the big
    /// button is the way to the new one, so there it says what it says while voxxa is off.
    pub fn mic(&self, differs: bool, at: Following, device: Option<&str>) -> Option<Flag> {
        let mut g = self.lock();
        let flag = |old| flags::audio_input_changed(device.unwrap_or("the default input"), old);
        let running = at != Following::Off;
        let counted = g.last.is_some_and(|v| v.ready && v.epoch == g.epoch);
        g.epoch += u64::from(differs);
        let new = (differs && running).then(|| flag(false));
        g.new_mic = new.or(g.new_mic.take());
        (differs && (counted || running)).then(|| flag(at == Following::On))
    }
    /// The running session's capture is an old mic: the check samples the selected one, and
    /// the big button begins a new session instead of re-arming in place. What it holds is
    /// the message for Manual, where STOP, which the one from before asks for, is pressed already.
    pub fn new_mic(&self) -> Option<Flag> {
        self.lock().new_mic.clone()
    }
    /// The live session's beat for the check, while a session `running` holds the selected mic;
    /// none after a mic change, so the check samples the new one.
    pub fn live(&self, running: bool, beat: impl FnOnce() -> Beat) -> Option<Beat> {
        (running && self.new_mic().is_none()).then(beat)
    }
}

/// A check's answer: Ready or not, when, and the change count it began under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub ready: bool,
    pub at: Instant,
    pub epoch: u64,
}

/// The way a start came in: the window (`start_listening`) or the Companion (`/listen/start`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Window,
    Http,
}

/// Where voxxa stands: no session; a session that follows; a session in Manual (after STOP or a
/// hand move, `Sent::following() == 2`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Following {
    Off,
    On,
    Manual,
}

/// What a start request gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Start,
    Refuse,
    RunCheck,
    CheckRunning,
    Following,
}

/// The blocking list: the one place it lives (the window, HTTP and `can_start` read
/// it). Slides app 3 or 4; Songs 3, 6, 7 or 9. Amber (long slides, Songs 8, too) and every other red
/// stay under Ready.
pub fn allows(rows: &[Row; 6]) -> bool {
    !matches!(rows[1].code, 3 | 4) && !matches!(rows[2].code, 3 | 6 | 7 | 9)
}

/// The rule, pure: every cell of the test's table is one call. Following refuses every way;
/// a pending ticket answers HTTP "check running"; then a Ready under 60 s old, from a check that
/// began with no change since, starts (or re-arms from Manual); else the window is refused and HTTP
/// runs the check.
pub fn decide(
    way: Way,
    last: Option<Verdict>,
    epoch: u64,
    now: Instant,
    following: Following,
    ticket_pending: bool,
) -> Step {
    let age = |v: Verdict| now.saturating_duration_since(v.at);
    let fresh = last.is_some_and(|v| v.ready && v.epoch == epoch && age(v) < FRESH);
    match (following, way) {
        (Following::On, _) => Step::Following,
        (_, Way::Http) if ticket_pending => Step::CheckRunning,
        _ if fresh => Step::Start,
        (_, Way::Window) => Step::Refuse,
        _ => Step::RunCheck,
    }
}
