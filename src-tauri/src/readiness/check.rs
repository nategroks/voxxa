//! The health check: six rows and the hidden tech-lead rows, each a code, a number
//! and a colour. The page turns the codes into sentences (`src/health/logic.js`);
//! `voxxad --check-ready` prints the numbers. `evaluate` is pure: the GUI and the CLI gather the
//! inputs their own way and nothing here dispatches.

use super::manifest::Diff;
use crate::evidence::reader::Order;
use crate::setsource::SetCheck;
use serde_json::{json, Value};

pub const NAMES: [&str; 6] = [
    "sound",
    "slides_app",
    "songs",
    "practice",
    "hold_test",
    "log",
];
pub const HIDDEN: [&str; 5] = [
    "remote_session",
    "pending_reboot",
    "vram_mib",
    "canary_ms",
    "manifest",
];

/// Singing peaks below this are "quiet" (the kit's band is about -20 to -6 dBFS, soundcheck row 3).
pub const QUIET_DB: f32 = -26.0;
/// The floor must sit at least this far under the peaks (the kit's hum row).
pub const FLOOR_UNDER_DB: f32 = 30.0;
/// VRAM in use above this is red.
pub const VRAM_RED_MIB: u32 = 1800;

/// What the slides-app probe found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct App {
    /// `freeshow`, `keystroke` (Presenter), `keys` (another app that only gets key presses), another
    /// driver's kind, or `none`.
    pub kind: String,
    /// The API answered (`None` for a keys-only app).
    pub answering: Option<bool>,
    /// The LAN self-probe got an answer (FreeShow answers only on loopback when this is false).
    pub lan_answers: bool,
    /// `Presenter.exe` is running.
    pub presenter_running: bool,
    /// The keys-only target runs elevated. Nothing measures it yet, so the app gives `None`.
    pub elevated: Option<bool>,
}

/// The canary's result: its pass p95 against the manifest's, and its actions
/// against the manifest's list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanaryResult {
    pub pass_ms: Option<u32>,
    pub expected_ms: Option<u32>,
    pub actions_ok: bool,
}

/// Everything the rows are decided from.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub device: Option<String>,
    pub devices: Vec<String>,
    pub peak_db: Option<f32>,
    pub floor_db: Option<f32>,
    pub hum: Option<bool>,
    pub app: App,
    pub songs: usize,
    pub plan_date_ok: Option<bool>,
    /// For each song how well voxxa knows it, from what it heard before (`carry::knows`): 0 it is known,
    /// 1 nothing of it was heard, 2 a part of it.
    pub statuses: Vec<u8>,
    pub manifest: Option<Diff>,
    pub manifest_age_days: Option<f64>,
    /// The STOP key test as the page tracks it: 0 seen, 1
    /// asked again, 3 did not arrive, 5 not yet.
    pub hold: u8,
    pub sessions_writable: bool,
    pub reports_writable: bool,
    pub remote: bool,
    pub reboot_pending: Option<bool>,
    pub vram_mib: Option<u32>,
    pub canary: Option<CanaryResult>,
    /// The set against FreeShow now: `None` unless FreeShow is the connected presenter.
    pub set: Option<SetCheck>,
}

/// One row: the code the page reads, the number `--check-ready` prints, a second number where
/// the sentence carries two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Row {
    pub code: u8,
    pub value: Option<f64>,
    pub extra: Option<f64>,
}

impl Row {
    fn new(code: u8, value: Option<f64>) -> Row {
        Row {
            code,
            value,
            extra: None,
        }
    }
    /// The colour as the page draws it: 0 green; 3, 4 and the Songs row's 6, 7 and 9 red; 5 grey
    /// (the STOP key test's "not yet"), else amber. Practice is never red.
    pub fn colour(&self, row: usize) -> &'static str {
        match (row, self.code) {
            (3, _) if self.code != 0 => "amber",
            (_, 0) => "green",
            (_, 3 | 4 | 6 | 7) | (2, 9) => "red",
            (4, 5) => "grey",
            _ => "amber",
        }
    }
}

/// [`Inputs::statuses`] of so many songs, from what the memory says of each. One without an answer is
/// new: a memory that is late or lost never says that voxxa knows a song.
pub fn statuses(songs: usize, known: Vec<(Order, u8)>) -> Vec<u8> {
    let known = known.iter().map(|song| song.1);
    known.chain(std::iter::repeat(1)).take(songs).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub rows: [Row; 6],
    pub hidden: [Row; 5],
    /// 1 green, 2 amber, 3 red (`/state`'s `health`); a grey row is a note.
    pub health: u8,
    /// The blocking list (`gate::allows`): a red Slides-app or Songs row blocks a start.
    pub can_start: bool,
    /// The songs that voxxa does not know well yet, by their place in the list; never a title.
    pub new: Vec<usize>,
    /// Those of them of which it heard a part.
    pub part: Vec<usize>,
    /// The same for the songs FreeShow does not have: the page can leave one out of the set.
    pub missing: Vec<usize>,
}

fn rank(colour: &str) -> u8 {
    match colour {
        "green" => 1,
        "red" => 3,
        _ => 2,
    }
}

pub fn evaluate(i: &Inputs) -> Report {
    let f = |x: f32| Some(f64::from(x));
    // Sound: the device by name, or "Default" (Windows chooses it, so a note); then the 10 s level and floor.
    let default = (i.device.as_deref()).is_some_and(|d| d.eq_ignore_ascii_case("default"));
    let given = default || i.device.as_ref().is_some_and(|d| i.devices.contains(d));
    let hum = i.hum == Some(true)
        || matches!((i.peak_db, i.floor_db), (Some(p), Some(fl)) if fl > p - FLOOR_UNDER_DB);
    let sound = match (given, i.peak_db) {
        (false, _) | (_, None) => Row::new(3, i.peak_db.and_then(f)),
        (_, Some(p)) if default => Row::new(5, f(p)),
        (_, Some(p)) if p < QUIET_DB => Row::new(1, f(p)),
        (_, Some(p)) if hum => Row::new(2, f(p)),
        (_, Some(p)) => Row::new(0, f(p)),
    };
    // Slides app: FreeShow answers on loopback only; Presenter is amber (keys only) and red
    // elevated; no program is known for another keys-only app, so it cannot be looked for.
    let a = &i.app;
    let app = match (a.kind.as_str(), a.answering, a.elevated) {
        ("freeshow", Some(false), _) | ("freeshow", None, _) => 3,
        ("freeshow", _, _) if a.lan_answers => 2,
        ("keys", ..) => 5,
        ("keystroke", _, Some(true)) => 4,
        ("keystroke", _, _) if a.presenter_running => 1,
        ("keystroke", _, _) => 3,
        (_, Some(false), _) | ("none", _, _) => 3,
        _ => 0,
    };
    let app = Row::new(
        app,
        Some(f64::from(u8::from(
            a.answering == Some(true) || a.presenter_running,
        ))),
    );
    // Songs: loaded; against FreeShow now (codes 6 to 9 with their count); today's. For an
    // app that does not answer the row above speaks alone.
    let set = (i.set.as_ref().filter(|_| a.answering != Some(false))).and_then(SetCheck::worst);
    let songs = match (i.songs, set, i.plan_date_ok) {
        (0, ..) => Row::new(3, Some(0.0)),
        (_, Some((code, n)), _) => Row::new(code, Some(n as f64)),
        (n, _, Some(false)) => Row::new(2, Some(n as f64)),
        (n, ..) => Row::new(0, Some(n as f64)),
    };
    // Practice: how many songs are new, of how many; none, the manifest's age; never red.
    let places = |of: fn(u8) -> bool| {
        let songs = i.statuses.iter().enumerate().filter(|(_, &s)| of(s));
        Vec::from_iter(songs.map(|(n, _)| n))
    };
    let (new, part) = (places(|s| s != 0), places(|s| s == 2));
    let practice = match (i.songs, new.len()) {
        (0, _) => Row::new(2, None),
        (_, 0) => Row::new(0, i.manifest_age_days),
        (n, k) => Row {
            code: 1,
            value: Some(k as f64),
            extra: Some(n as f64),
        },
    };
    let hold = Row::new(i.hold, Some(f64::from(u8::from(i.hold == 0))));
    let bit = |b: bool| Some(f64::from(u8::from(b)));
    let unwritable = !(i.sessions_writable && i.reports_writable);
    let log = Row::new(3 * u8::from(unwritable), bit(i.sessions_writable));
    let rows = [sound, app, songs, practice, hold, log];
    // The tech lead's rows: remote session red, a pending reboot a note, VRAM red past the line,
    // the canary red when its actions differ or its pass time is 1.5 x the manifest's.
    let remote = Row::new(3 * u8::from(i.remote), bit(i.remote));
    let reboot = Row::new(
        u8::from(i.reboot_pending == Some(true)),
        i.reboot_pending.map(|b| f64::from(u8::from(b))),
    );
    let vram_red = i.vram_mib.is_some_and(|v| v > VRAM_RED_MIB);
    let vram = Row::new(3 * u8::from(vram_red), i.vram_mib.map(f64::from));
    let canary = match i.canary {
        None => Row::new(0, None),
        Some(c) => {
            let slow = matches!((c.pass_ms, c.expected_ms), (Some(p), Some(e)) if f64::from(p) > 1.5 * f64::from(e));
            Row::new(
                if !c.actions_ok || slow { 3 } else { 0 },
                c.pass_ms.map(f64::from),
            )
        }
    };
    // The manifest: red when the build, backend or FreeShow version is not the
    // rehearsal's, a note when only the model is not; the number says which (1 build, 2 model,
    // 4 backend, 8 FreeShow).
    let m = i.manifest.as_ref();
    let which = m.map(|d| [d.build, d.model, d.backend, d.freeshow].map(u8::from));
    let mask = which.map(|w| f64::from(w[0] + 2 * w[1] + 4 * w[2] + 8 * w[3]));
    let differs = m.map_or(0, |d| if d.red { 3 } else { u8::from(d.model) });
    let manifest = Row::new(differs, mask);
    let hidden = [remote, reboot, vram, canary, manifest];
    let worst = (rows.iter().enumerate().map(|(n, r)| rank(r.colour(n))))
        .chain(hidden.iter().map(|r| rank(r.colour(0))))
        .max()
        .unwrap_or(1);
    Report {
        rows,
        hidden,
        health: worst,
        can_start: crate::gate::allows(&rows),
        new,
        part,
        missing: i.set.as_ref().map_or(vec![], |s| s.missing.clone()),
    }
}

impl Report {
    /// What the page reads: `rows` as `[code, value, extra]`, `hidden` as `[name, code, value]`.
    pub fn json(&self) -> Value {
        let num = |v: Option<f64>| v.map_or(Value::Null, |x| json!(x));
        let rows: Vec<Value> = (self.rows.iter())
            .map(|r| json!([r.code, num(r.value), num(r.extra)]))
            .collect();
        let hidden: Vec<Value> = (HIDDEN.iter().zip(&self.hidden))
            .map(|(n, r)| json!([n, r.code, num(r.value)]))
            .collect();
        json!({
            "rows": rows, "hidden": hidden, "health": self.health, "can_start": self.can_start,
            "new": self.new, "part": self.part, "missing": self.missing,
        })
    }

    /// One line per item for `--check-ready`: name, code, number, colour; then the top line.
    pub fn lines(&self) -> Vec<String> {
        let num = |v: Option<f64>| v.map_or("-".to_string(), |x| format!("{x}"));
        let mut out: Vec<String> = (NAMES.iter().zip(&self.rows).enumerate())
            .map(|(n, (name, r))| format!("{name} {} {} {}", r.code, num(r.value), r.colour(n)))
            .collect();
        out.extend(
            (HIDDEN.iter().zip(&self.hidden))
                .map(|(name, r)| format!("{name} {} {} {}", r.code, num(r.value), r.colour(0))),
        );
        let colour = ["", "green", "amber", "red"][usize::from(self.health.min(3))];
        out.push(format!(
            "top {} {} {}",
            self.health,
            u8::from(self.can_start),
            colour
        ));
        out
    }
}
