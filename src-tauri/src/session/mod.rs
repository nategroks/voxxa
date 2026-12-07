//! The session log (ADR-013; ADR-003 amendment 1; FA-114, V14 task 1g): one JSON line
//! per event, `{"v":1,"t":<ms>,"type":…}`, the same schema from both front doors.
//! `voxxad` writes every line and replays them; the app writes its own Sunday log with
//! no `hypothesis` or `window` line, so no heard word reaches disk from it, and adds the
//! operator's HOLD, STOP FOLLOWING, moves and confirms as `trace` lines of kind
//! `operator`. Logs older than [`KEEP_DAYS`] are deleted when a session opens. Its own
//! row (ADR-028 amendment 4).

use crate::dispatch::{HELD_MSG, UNCERTAIN_MSG};
use crate::listen::{Event, Input, Trace};
use crate::presenters::{MOVED_MSG, UNREAD_MSG};
use crate::transcription::recognizer::PassTimes;
use crate::{Action, MachineState, Song};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;
use time::macros::format_description;
use time::{Date, OffsetDateTime, UtcOffset};

/// Session logs older than this many days are deleted at start.
pub const KEEP_DAYS: i64 = 14;

/// One line of stdout or of the session log: `{"v":1,"t":<ms>,"type":…}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub v: u8,
    /// Milliseconds since the session started, by the session's clock
    /// (audio time at file speed).
    pub t: u64,
    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    /// `start`, a conductor state (`listening`, `singing`, …) or `stop`.
    Status {
        state: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        blank: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        info: Option<Value>,
    },
    /// A recogniser transcript; also the conductor input `Heard`.
    Hypothesis {
        text: String,
    },
    /// What the conductor asked the presenter to do.
    Action(Act),
    Error {
        message: String,
    },
    /// Session log only: the conductor tick.
    Tick,
    /// Session log only: VAD heard speech (the last one before the next
    /// tick or hypothesis; see `Conductor::on_speech`).
    Speech,
    /// Session log only: the whole text of one decoded hop's window, one
    /// line per decoded hop (ADR-014). Not a conductor input, so replay
    /// skips it; the stitched `hypothesis` after it is the input.
    Window {
        text: String,
    },
    /// Session log only: numbers only, one `kind` per emitter (ADR-003
    /// amendment 1). Replay skips it like `window`.
    Trace(Trace),
}

/// The conductor's [`Action`] on the wire. No slide text: the setlist has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Act {
    Goto {
        song: usize,
        slide: usize,
        global: usize,
        title: String,
    },
    Blank,
    Unblank,
}

impl Act {
    /// `None` for `Noop`, which is never printed.
    pub fn from_action(action: &Action) -> Option<Act> {
        Some(match action {
            Action::Noop => return None,
            Action::Blank => Act::Blank,
            Action::Unblank => Act::Unblank,
            Action::Goto {
                song_index,
                slide_in_song,
                global_index,
                song_title,
                ..
            } => Act::Goto {
                song: *song_index,
                slide: *slide_in_song,
                global: *global_index,
                title: song_title.clone(),
            },
        })
    }
}

impl Line {
    pub fn new(t: u64, kind: Kind) -> Line {
        Line { v: 1, t, kind }
    }

    /// `status`, `hypothesis`, `action` and `error` go to stdout too.
    pub fn on_stdout(&self) -> bool {
        use Kind::{Speech, Tick, Trace, Window};
        !matches!(self.kind, Tick | Speech | Window { .. } | Trace(_))
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a Line always serialises")
    }
}

fn kind(state: String, blank: Option<bool>, info: Option<Value>) -> Kind {
    Kind::Status { state, blank, info }
}

pub fn status(state: &str, info: Option<Value>) -> Kind {
    kind(state.to_string(), None, info)
}

/// A conductor state line, as the loop reports it after a tick.
pub fn machine(state: MachineState, blank: bool) -> Kind {
    let state = json!(state).as_str().unwrap_or_default().to_string();
    kind(state, Some(blank), None)
}

/// Identifies a setlist in the `start` line so replay can refuse another one
/// (FNV-1a over its JSON).
pub fn fingerprint(songs: &[Song]) -> Value {
    let bytes = serde_json::to_vec(songs).unwrap_or_default();
    let hash = (bytes.iter()).fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    let slides: usize = songs.iter().map(|s| s.slides.len()).sum();
    json!({ "songs": songs.len(), "slides": slides, "fnv1a": format!("{hash:016x}") })
}

/// The operator's HOLD, STOP FOLLOWING, re-arm, move or confirm as a `trace`
/// line of kind `operator` (ADR-003 amendment 1): `kind_code` as
/// `commands::operator_trace` sends it (1 HOLD on, 2 HOLD off, 3 STOP
/// FOLLOWING, 4 re-arm, 7 Next, 8 Back one, 9 the Resume card's Yes, 10 its
/// "behind", 11 its "ahead"), `source` 0 a key, 1 the HTTP API, 2 the screen, 3 the
/// presenter probe (T-03), 4 the presentation app (T-06: a move made in it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Operator {
    pub kind_code: u8,
    pub source: u8,
}

/// Turns the listening loop's events into lines.
pub struct Recorder {
    base: Instant,
    pending_speech: Option<u64>,
    /// The latest `t` seen, for the `stop` line.
    pub last_t: u64,
}

impl Recorder {
    pub fn new(base: Instant) -> Recorder {
        Recorder {
            base,
            pending_speech: None,
            last_t: 0,
        }
    }

    /// Milliseconds since the base, and the latest `t` seen.
    pub fn elapsed(&mut self, now: Instant) -> u64 {
        let t = now.saturating_duration_since(self.base).as_millis() as u64;
        self.last_t = self.last_t.max(t);
        t
    }

    pub fn lines(&mut self, now: Instant, event: &Event) -> Vec<Line> {
        let t = self.elapsed(now);
        let kind = match event {
            Event::Input(Input::Speech) => {
                self.pending_speech = Some(t);
                return Vec::new();
            }
            Event::Input(Input::Tick) => Kind::Tick,
            Event::Input(Input::Heard(text)) => Kind::Hypothesis { text: text.clone() },
            Event::Window(text) => Kind::Window { text: text.clone() },
            Event::Trace(trace) => Kind::Trace(trace.clone()),
            Event::Action(action, _) => match Act::from_action(action) {
                Some(act) => Kind::Action(act),
                None => return Vec::new(),
            },
            Event::State(state, blank) => machine(*state, *blank),
            Event::Error(message) => Kind::Error {
                message: message.clone(),
            },
            Event::Mic(_) | Event::Detection(_) => return Vec::new(),
        };
        // Only the last speech before a tick or a transcript matters; it is
        // written before any later line (a window, an error) so t never
        // goes back.
        let speech = self
            .pending_speech
            .take()
            .map(|ts| Line::new(ts, Kind::Speech));
        speech.into_iter().chain([Line::new(t, kind)]).collect()
    }
}

/// A `session-YYYYMMDD-HHMM[-N].jsonl` name dated more than [`KEEP_DAYS`]
/// before `today`. Any other name is never expired.
pub fn expired(name: &str, today: Date) -> bool {
    let date = (name.strip_prefix("session-"))
        .filter(|_| name.ends_with(".jsonl"))
        .and_then(|rest| rest.get(..8))
        .and_then(|d| Date::parse(d, format_description!("[year][month][day]")).ok());
    date.is_some_and(|d| (today - d).whole_days() > KEEP_DAYS)
}

/// One open session log: the file, the recorder and the clock it counts from.
pub struct Session {
    pub path: PathBuf,
    file: File,
    recorder: Recorder,
    /// The app's rule (FA-114): no `hypothesis` or `window` line, so no heard
    /// word reaches disk from it. `voxxad` writes both.
    numbers_only: bool,
    /// The app's lines of one event, held through its dispatch and written
    /// after it, or before an operator line that lands meanwhile: `t` never
    /// goes back in the file (V14 review).
    held: Vec<Line>,
}

impl Session {
    /// The default folder, the one the health check's Log row probes.
    pub fn default_dir() -> Result<PathBuf, String> {
        let data = dirs::data_dir().ok_or("no data directory")?;
        Ok(data.join("voxxa").join("sessions"))
    }

    /// The local offset where the process can read it (on Unix `time` only
    /// reads it while the process has one thread); UTC otherwise.
    pub fn local_offset() -> UtcOffset {
        UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC)
    }

    /// A new `session-YYYYMMDD-HHMM[-N].jsonl` in `dir` (default
    /// [`Session::default_dir`]), named in local time at `offset`, after
    /// deleting logs older than [`KEEP_DAYS`].
    pub fn open(
        dir: Option<&Path>,
        offset: UtcOffset,
        base: Instant,
        numbers_only: bool,
    ) -> Result<Session, String> {
        let dir = match dir {
            Some(d) => d.to_path_buf(),
            None => Session::default_dir()?,
        };
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let now = OffsetDateTime::now_utc().to_offset(offset);
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            if expired(&entry.file_name().to_string_lossy(), now.date()) {
                let _ = fs::remove_file(entry.path());
            }
        }
        let stamp = format_description!("[year][month][day]-[hour][minute]");
        let stem = format!("session-{}", now.format(stamp).map_err(|e| e.to_string())?);
        for n in 1..1000 {
            let suffix = format!("-{n}").repeat(usize::from(n > 1));
            let path = dir.join(format!("{stem}{suffix}.jsonl"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    let recorder = Recorder::new(base);
                    return Ok(Session {
                        path,
                        file,
                        recorder,
                        numbers_only,
                        held: Vec::new(),
                    });
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Err(format!("{}: too many sessions this minute", dir.display()))
    }

    /// Write one line.
    pub fn write(&mut self, line: &Line) {
        let _ = writeln!(self.file, "{}", line.to_json());
    }

    /// The lines one loop event makes, unwritten. The app's rule drops the two
    /// text lines.
    pub fn lines(&mut self, now: Instant, event: &Event) -> Vec<Line> {
        let text = |l: &Line| matches!(l.kind, Kind::Hypothesis { .. } | Kind::Window { .. });
        (self.recorder.lines(now, event).into_iter())
            .filter(|l| !self.numbers_only || !text(l))
            .collect()
    }

    /// Record one loop event: its lines are written and returned (for
    /// `voxxad`'s stdout).
    pub fn record(&mut self, now: Instant, event: &Event) -> Vec<Line> {
        let lines = self.lines(now, event);
        lines.iter().for_each(|l| self.write(l));
        lines
    }

    /// Write the held lines, oldest first.
    fn flush(&mut self) {
        for line in std::mem::take(&mut self.held) {
            self.write(&line);
        }
    }

    /// The operator's line, at the session's clock now, after any held line.
    pub fn operator(&mut self, kind_code: u8, source: u8) {
        self.flush();
        let t = self.recorder.elapsed(Instant::now());
        let trace = Trace::Operator(Operator { kind_code, source });
        self.write(&Line::new(t, Kind::Trace(trace)));
    }

    /// A `status` line at the session's clock now, after any held line (T-03's probe).
    fn status(&mut self, state: &str, info: Option<Value>) {
        self.flush();
        let t = self.recorder.elapsed(Instant::now());
        self.write(&Line::new(t, status(state, info)));
    }

    /// One conductor move's fate after dispatch (V21; numbers only), after any
    /// held line so it sits right after the `action` line: `result` 1 sent, 0
    /// refused; `reason_code` 0 sent, 1 held, 2 position uncertain, 3 other, 4 moved in the app,
    /// 5 the check could not read the app (T-06). An
    /// action with no `action` line (`Noop`, the loop's 200 ms tick) has no fate
    /// line either (the V21 review).
    pub fn dispatch(&mut self, action: &Action, result: u8, reason_code: u8) {
        if Act::from_action(action).is_none() {
            return;
        }
        self.flush();
        let t = self.recorder.elapsed(Instant::now());
        let trace = Trace::Dispatch {
            result,
            reason_code,
        };
        self.write(&Line::new(t, Kind::Trace(trace)));
    }

    /// The `start` line, written and returned: `info` as the front door builds
    /// it, with the log's path and the version added (`voxxa-eval` reads both).
    pub fn start(&mut self, mut info: Value) -> Line {
        info["log"] = json!(self.path.display().to_string());
        info["version"] = json!(env!("CARGO_PKG_VERSION"));
        let line = Line::new(0, status("start", Some(info)));
        self.write(&line);
        line
    }

    /// The `stop` line, written and returned: `reason` (`stopped`, `end_of_audio`,
    /// `device_lost`) and whatever else the front door knows, at the latest `t`.
    pub fn stop(&mut self, mut info: Value, reason: &str) -> Line {
        self.flush();
        info["reason"] = json!(reason);
        let line = Line::new(self.last_t(), status("stop", Some(info)));
        self.write(&line);
        line
    }

    /// The latest `t` seen, for the `stop` line.
    pub fn last_t(&self) -> u64 {
        self.recorder.last_t
    }
}

/// The app's slot for its open log, shared by the loop's sink, the operator's
/// commands and the stop: a std mutex, never held across an await.
pub type Slot = std::sync::Mutex<Option<Session>>;

fn lock(slot: &Slot) -> std::sync::MutexGuard<'_, Option<Session>> {
    slot.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Session {
    /// The app's log (FA-114): the default folder, local time, now, the
    /// numbers-only rule, the `start` line written. `None`, logged, when it
    /// cannot open: the session runs on, and the health check's Log row is red.
    pub fn app(info: Value) -> Option<Session> {
        match Session::open(None, Session::local_offset(), Instant::now(), true) {
            Ok(mut s) => {
                s.start(info);
                Some(s)
            }
            Err(e) => {
                log::warn!("[SESSION] no log this session: {e}");
                None
            }
        }
    }
}

/// Hold one loop event's lines in the open log, if any: the app builds them
/// before the event's dispatch and writes them after it (`flush_into`), so no
/// disk write waits in front of a key (FA-104).
pub fn hold_into(slot: &Slot, now: Instant, event: &Event) {
    if let Some(s) = lock(slot).as_mut() {
        let lines = s.lines(now, event);
        s.held.extend(lines);
    }
}

/// Write the held lines into the open log, if any.
pub fn flush_into(slot: &Slot) {
    if let Some(s) = lock(slot).as_mut() {
        s.flush();
    }
}

/// The operator's line into the open log, if any.
pub fn operator_into(slot: &Slot, kind_code: u8, source: u8) {
    if let Some(s) = lock(slot).as_mut() {
        s.operator(kind_code, source);
    }
}

/// One `status` line into the open log, if any (T-03's probe: `presenter_lost` with its
/// `reason_code`, `presenter_back`), numbers only.
pub fn status_into(slot: &Slot, state: &str, info: Option<Value>) {
    if let Some(s) = lock(slot).as_mut() {
        s.status(state, info);
    }
}

/// The `dispatch` trace's `reason_code` for a refused move (V21): 1 held, 2 position
/// uncertain, 3 other, 4 moved in the app, 5 the check could not read the app (T-06); matched by
/// substring so a wrapped `presenter: {e}` still classifies.
pub fn refusal_code(err: &str) -> u8 {
    [
        (HELD_MSG, 1u8),
        (UNCERTAIN_MSG, 2),
        (MOVED_MSG, 4),
        (UNREAD_MSG, 5),
    ]
    .into_iter()
    .find(|(m, _)| err.contains(m))
    .map_or(3, |(_, c)| c)
}

/// One move's fate into the open log, if any (V21): after the held `action` line.
pub fn dispatch_into(slot: &Slot, action: &Action, result: u8, reason_code: u8) {
    if let Some(s) = lock(slot).as_mut() {
        s.dispatch(action, result, reason_code);
    }
}

/// The app's move-fate helper (V21): classify the dispatch result and log the trace.
pub fn trace_dispatch(slot: &Slot, action: &Action, r: &Result<(), String>) {
    let code = r.as_ref().err().map_or(0, |e| refusal_code(e));
    dispatch_into(slot, action, u8::from(r.is_ok()), code);
}

/// The `stop` line with its reason and the session's pass times as `voxxad` writes
/// them (V21 and its review: `passes`, every pass of the session), and the log closes.
pub fn close(slot: &Slot, reason: &str, passes: PassTimes) {
    if let Some(mut s) = lock(slot).take() {
        s.stop(json!({ "passes": passes }), reason);
    }
}
