//! The session log: one JSON line
//! per event, `{"v":1,"t":<ms>,"type":…}`, the same schema from both front doors.
//! `voxxad` writes every line and replays them; the app writes its own Sunday log with
//! no `hypothesis` or `window` line, so no heard word reaches disk from it, and adds the
//! operator's HOLD, STOP FOLLOWING, moves and confirms as `trace` lines of kind
//! `operator`, and the console's lines as `console`, into the
//! open log or, while none is open, into the day's `console-YYYYMMDD.jsonl`. Files older
//! than [`KEEP_DAYS`] are deleted when a session opens or a daily line is written.

use crate::dispatch::{HELD_MSG, UNCERTAIN_MSG};
use crate::listen::{Event, Input};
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
use time::{Date, OffsetDateTime, Time, UtcOffset};

/// Session logs older than this many days are deleted at start.
pub const KEEP_DAYS: i64 = 14;

/// The verbs a `console` line may carry: the matched verb or `unknown`. An
/// allow-list for the log only; what a verb does stays in the GUI's one table.
pub const CONSOLE_VERBS: [&str; 8] = [
    "help",
    "status",
    "audio",
    "reconnect",
    "reset",
    "off",
    "clear",
    "unknown",
];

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
    /// Session log only: every word of one decoded hop's window, one line per
    /// decoded hop; also the conductor input `Window`. `at` holds each
    /// word's start in ms of the audio stream, in order; an older log
    /// has none, and replay skips its windows.
    Window {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Vec<u64>>,
    },
    /// Session log only: which moment of the audio stream, in ms, the next window came at; also the
    /// conductor input `Clock`. Only of a run whose reader knows the pace.
    Clock {
        at: u64,
    },
    /// Session log only: numbers only, one `kind` per emitter.
    /// Replay skips it.
    Trace(Trace),
    /// Session log only: one console command: the matched verb or
    /// `unknown`, its validated argument, `outcome` 0 ran, 1 refused, 2 failed. Never
    /// the typed text. Replay skips it.
    Console {
        verb: String,
        args: String,
        outcome: u8,
    },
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
        use Kind::{Clock, Console, Speech, Tick, Trace, Window};
        !matches!(
            self.kind,
            Tick | Speech | Window { .. } | Clock { .. } | Trace(_) | Console { .. }
        )
    }

    /// The words of a window; none on any other line.
    pub fn window(&self) -> &str {
        match &self.kind {
            Kind::Window { text, .. } => text,
            _ => "",
        }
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

/// One console command's line.
pub fn console(verb: &str, args: &str, outcome: u8) -> Kind {
    Kind::Console {
        verb: verb.to_string(),
        args: args.to_string(),
        outcome,
    }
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

/// The `trace` kinds, one variant each, its numbers in the emitting module's struct.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trace {
    Level(crate::input::Level),
    Watchdog(crate::readiness::watchdog::Change),
    /// The operator's HOLD, STOP FOLLOWING, move or confirm (the app's session log).
    Operator(Operator),
    /// The fate of one conductor move after dispatch (numbers only): `result` 1 sent,
    /// 0 refused; `reason_code` 0 sent, 1 held, 2 position uncertain, 3 other, 4 moved in the
    /// app, 5 the check could not read the app.
    Dispatch {
        result: u8,
        reason_code: u8,
    },
    /// One move of the reader: the rule, the right words, the score.
    Reader(crate::aligner::evidence::reader::Why),
    /// The graphics card failed, or is back.
    Listener(crate::transcription::fallback::Change),
}

/// The operator's HOLD, STOP FOLLOWING, re-arm, move or confirm as a `trace`
/// line of kind `operator`: `kind_code` as
/// `commands::operator_trace` sends it (1 HOLD on, 2 HOLD off, 3 STOP
/// FOLLOWING, 4 re-arm, 7 Next, 8 Back one, 9 the Resume card's Yes, 10 its
/// "behind", 11 its "ahead"), `source` 0 a key, 1 the HTTP API, 2 the screen, 3 the
/// presenter probe, 4 the presentation app (a move made in it).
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
            Event::Input(Input::Window(words)) => {
                let text: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
                Kind::Window {
                    text: text.join(" "),
                    at: Some(words.iter().map(|w| w.at).collect()),
                }
            }
            Event::Input(Input::Clock(stream)) => Kind::Clock {
                at: stream.as_millis() as u64,
            },
            Event::Input(Input::Heard(text)) => Kind::Hypothesis { text: text.clone() },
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

/// The `info` of a log's first line, which must be the `start` of a session with this setlist.
pub fn started(first: Kind, songs: &[Song]) -> Result<Value, String> {
    let info = match first {
        Kind::Status {
            state,
            info: Some(info),
            ..
        } if state == "start" => info,
        _ => return Err("the session log does not begin with a start status".into()),
    };
    if info.get("setlist") != Some(&fingerprint(songs)) {
        return Err("this session was recorded with a different setlist".into());
    }
    Ok(info)
}

/// Who wrote the words of a session, by the `info` of its `start` line: whether it was a rehearsal,
/// and voxxa's version with the voice model. `None` when the recogniser was given the words of the
/// slides as a hint (`--bias`): it may write them though nobody sang them.
pub fn heard_by(info: &Value) -> Option<(bool, String)> {
    let word = |key: &str| info[key].as_str().unwrap_or("unknown");
    let by = format!("{}, {}", word("version"), word("model"));
    (info["bias"] != true).then(|| (word("mode") == "rehearsal", by))
}

/// What each window of a session heard, with its `t`.
type Windows = Vec<(u64, String)>;

/// The `info` of a session log's `start` line, what each window heard, with its `t`, and how many
/// lines could not be read: a power cut, a hard stop or a full disk leaves such a line, and it costs
/// only itself. The `start` line must be whole, for it names the set. An error names a line by its
/// number only: serde quotes a wrong value, which may be a heard word.
pub fn windows(log: &str, songs: &[Song]) -> Result<(Value, Windows, usize), String> {
    let lines = (log.lines().enumerate()).filter(|(_, line)| !line.trim().is_empty());
    let mut lines = lines.map(|(n, line)| {
        serde_json::from_str::<Line>(line).map_err(|_| format!("line {} is not a session's", n + 1))
    });
    let info = started(lines.next().ok_or("the session log is empty")??.kind, songs)?;
    let (mut windows, mut skipped) = (Vec::new(), 0);
    for line in lines {
        match line.map(|line| (line.t, line.kind)) {
            Ok((t, Kind::Window { text, .. })) => windows.push((t, text)),
            Ok(_) => {}
            Err(_) => skipped += 1,
        }
    }
    if windows.is_empty() {
        return Err("no windows in this log: only voxxad writes them, the app never does".into());
    }
    Ok((info, windows, skipped))
}

/// A `session-YYYYMMDD-HHMM[-N].jsonl` or `console-YYYYMMDD.jsonl` name dated more
/// than [`KEEP_DAYS`] before `today`. Any other name is never expired.
pub fn expired(name: &str, today: Date) -> bool {
    let date = (name.strip_prefix("session-"))
        .or_else(|| name.strip_prefix("console-"))
        .filter(|_| name.ends_with(".jsonl"))
        .and_then(|rest| rest.get(..8))
        .and_then(|d| Date::parse(d, format_description!("[year][month][day]")).ok());
    date.is_some_and(|d| (today - d).whole_days() > KEEP_DAYS)
}

/// Delete the [`expired`] files of `dir`; other files stay.
fn sweep(dir: &Path, today: Date) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if expired(&entry.file_name().to_string_lossy(), today) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// One session log: the file, the recorder and the clock it counts from.
pub struct Session {
    pub path: PathBuf,
    /// None in a session that goes on without a log.
    file: Option<File>,
    recorder: Recorder,
    /// The app's rule: no `hypothesis` or `window` line, so no heard
    /// word reaches disk from it. `voxxad` writes both.
    numbers_only: bool,
    /// The app's lines of one event, held through its dispatch and written
    /// after it, or before an operator line that lands meanwhile: `t` never
    /// goes back in the file.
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
        sweep(&dir, now.date());
        let stamp = format_description!("[year][month][day]-[hour][minute]");
        let stem = format!("session-{}", now.format(stamp).map_err(|e| e.to_string())?);
        for n in 1..1000 {
            let suffix = format!("-{n}").repeat(usize::from(n > 1));
            let path = dir.join(format!("{stem}{suffix}.jsonl"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    return Ok(Session {
                        path,
                        file: Some(file),
                        numbers_only,
                        ..Session::without_file(base)
                    });
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("{}: {e}", path.display())),
            }
        }
        Err(format!("{}: too many sessions this minute", dir.display()))
    }

    /// For a session whose log cannot be opened: it goes on, and its lines are written nowhere.
    pub fn without_file(base: Instant) -> Session {
        Session {
            path: PathBuf::new(),
            file: None,
            recorder: Recorder::new(base),
            numbers_only: false,
            held: Vec::new(),
        }
    }

    /// Write one line.
    pub fn write(&mut self, line: &Line) {
        if let Some(file) = &mut self.file {
            let _ = writeln!(file, "{}", line.to_json());
        }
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

    /// A `status` line at the session's clock now, after any held line.
    fn status(&mut self, state: &str, info: Option<Value>) {
        self.flush();
        let t = self.recorder.elapsed(Instant::now());
        self.write(&Line::new(t, status(state, info)));
    }

    /// A `console` line at the session's clock now, after any held line.
    fn console(&mut self, verb: &str, args: &str, outcome: u8) {
        self.flush();
        let t = self.recorder.elapsed(Instant::now());
        self.write(&Line::new(t, console(verb, args, outcome)));
    }

    /// One conductor move's fate after dispatch (numbers only), after any
    /// held line so it sits right after the `action` line: `result` 1 sent, 0
    /// refused; `reason_code` 0 sent, 1 held, 2 position uncertain, 3 other, 4 moved in the app,
    /// 5 the check could not read the app. An
    /// action with no `action` line (`Noop`, the loop's 200 ms tick) has no fate
    /// line either.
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

/// The log of the session that begins, in its slot.
pub fn put(slot: &Slot, log: Option<Session>) {
    *lock(slot) = log;
}

impl Session {
    /// The app's log: the default folder, local time, now, the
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
/// disk write waits in front of a key.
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

/// One `status` line into the open log, if any (`presenter_lost` with its
/// `reason_code`, `presenter_back`), numbers only.
pub fn status_into(slot: &Slot, state: &str, info: Option<Value>) {
    if let Some(s) = lock(slot).as_mut() {
        s.status(state, info);
    }
}

/// One console command into the open log or, with none open, appended to the day's
/// `console-YYYYMMDD.jsonl` in `dir` (default [`Session::default_dir`]) with `t` since
/// local midnight, after the [`KEEP_DAYS`] sweep. The GUI's
/// words are checked again here: a verb off [`CONSOLE_VERBS`], an `args` that is
/// not up to three digits, or an outcome past 2 is refused and nothing is written.
pub fn console_into(
    slot: &Slot,
    dir: Option<&Path>,
    offset: UtcOffset,
    verb: &str,
    args: &str,
    outcome: u8,
) -> Result<(), String> {
    let digits = args.len() <= 3 && args.bytes().all(|b| b.is_ascii_digit());
    if !CONSOLE_VERBS.contains(&verb) || !digits || outcome > 2 {
        return Err("console line refused: a verb off the list, an argument that is not a number, or an outcome past 2".into());
    }
    if let Some(s) = lock(slot).as_mut() {
        s.console(verb, args, outcome);
        return Ok(());
    }
    let dir = match dir {
        Some(d) => d.to_path_buf(),
        None => Session::default_dir()?,
    };
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let now = OffsetDateTime::now_utc().to_offset(offset);
    sweep(&dir, now.date());
    let day = (now.format(format_description!("[year][month][day]"))).map_err(|e| e.to_string())?;
    let path = dir.join(format!("console-{day}.jsonl"));
    let mut file = (OpenOptions::new().append(true).create(true).open(&path))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let t = u64::try_from((now.time() - Time::MIDNIGHT).whole_milliseconds()).unwrap_or(0);
    writeln!(
        file,
        "{}",
        Line::new(t, console(verb, args, outcome)).to_json()
    )
    .map_err(|e| e.to_string())
}

/// The GUI's one line per console command, into the open log or the
/// day's console file. Async only so the write runs off the window's thread; the slot's
/// mutex is never held across an await.
#[tauri::command]
pub async fn log_console(
    state: tauri::State<'_, crate::AppState>,
    verb: String,
    args: String,
    outcome: u8,
) -> Result<(), String> {
    console_into(
        &state.sessions.log,
        None,
        Session::local_offset(),
        &verb,
        &args,
        outcome,
    )
}

/// The `dispatch` trace's `reason_code` for a refused move: 1 held, 2 position
/// uncertain, 3 other, 4 moved in the app, 5 the check could not read the app; matched by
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

/// One move's fate into the open log, if any: after the held `action` line.
pub fn dispatch_into(slot: &Slot, action: &Action, result: u8, reason_code: u8) {
    if let Some(s) = lock(slot).as_mut() {
        s.dispatch(action, result, reason_code);
    }
}

/// The app's move-fate helper: classify the dispatch result and log the trace.
pub fn trace_dispatch(slot: &Slot, action: &Action, r: &Result<(), String>) {
    let code = r.as_ref().err().map_or(0, |e| refusal_code(e));
    dispatch_into(slot, action, u8::from(r.is_ok()), code);
}

/// The `stop` line with its reason and the session's pass times as `voxxad` writes
/// them (`passes`, every pass of the session), and the log closes.
pub fn close(slot: &Slot, reason: &str, passes: PassTimes) {
    if let Some(mut s) = lock(slot).take() {
        s.stop(json!({ "passes": passes }), reason);
    }
}
