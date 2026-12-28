//! `voxxad`'s replay: re-runs a session log's conductor inputs
//! without a recogniser. The schema, the recorder and the session file live in
//! `voxxa_lib::session`, shared with the app; the names
//! `tests/voxxad_events.rs` uses are re-exported here.

// The binary uses four of these, `replay` two more and `tests/voxxad_events.rs` (which includes
// this file by path) the rest: one list, never a warning in either build.
#[allow(unused_imports)]
pub use voxxa_lib::session::{
    expired, fingerprint, machine, started, status, Act, Kind, Line, Recorder,
};

use serde_json::{json, Value};
use std::time::{Duration, Instant};
use std::{io, path::Path, sync::mpsc, thread};
use voxxa_lib::evidence::reader::Order;
use voxxa_lib::listen::{Heard, Input};
use voxxa_lib::practice::{carry::recall, learn::Learner, store};
use voxxa_lib::readiness::manifest::fnv1a_json;
use voxxa_lib::{Conductor, MachineState, SmartConfig, Song};

/// The conductor input a line stands for, the reverse of [`Recorder::lines`]. A `window`
/// line without `at` (an older log) is none. The error holds counts, no word.
pub fn input(kind: &Kind) -> Result<Option<Input>, String> {
    Ok(Some(match kind {
        Kind::Tick => Input::Tick,
        Kind::Speech => Input::Speech,
        Kind::Hypothesis { text } => Input::Heard(text.clone()),
        Kind::Window { text, at: Some(at) } => {
            let words = Vec::from_iter(text.split_whitespace().map(String::from));
            if words.len() != at.len() {
                return Err(format!("{} words, {} times", words.len(), at.len()));
            }
            let heard = |(text, &at): (String, &u64)| Heard { text, at };
            Input::Window(words.into_iter().zip(at).map(heard).collect())
        }
        Kind::Clock { at } => Input::Clock(Duration::from_millis(*at)),
        _ => return Ok(None),
    }))
}

/// What the memory in `folder` knows of each song, from its files made `before` this time (ms since
/// 1970), and what the start line says of it: the time, the number of runs and a mark of all they
/// hold. Lines that cannot be read are skipped with one complaint: they never stop a start.
pub fn memory(
    folder: Option<&Path>,
    songs: &[Song],
    before: u64,
) -> (Vec<Order>, Value, Option<String>) {
    let Some(folder) = folder else {
        return Default::default();
    };
    let (runs, skipped) = store::read(folder, Some(before));
    let bad = |first| format!("the memory: cannot read {first} ({} in all)", skipped.len());
    let mark = json!({ "before": before, "runs": runs.len(), "fnv1a": fnv1a_json(&runs) });
    (recall(&runs, songs), mark, skipped.first().map(bad))
}

type Words = mpsc::Sender<(u64, String)>;
type Saved = thread::JoinHandle<io::Result<()>>;

/// Learn on a thread of its own, so that no move waits for it or for the disk. It gets the time and
/// the words of each window, and ends when the sender goes.
pub fn learning(mut learner: Learner) -> (Words, Saved) {
    let (heard, windows) = mpsc::channel::<(u64, String)>();
    let thread = thread::spawn(move || {
        (windows.iter()).for_each(|(t, text)| learner.window(t, &text));
        learner.end()
    });
    (heard, thread)
}

/// The conductor of a live run and of its replay, so neither can leave the memory out.
pub fn conductor(songs: Vec<Song>, config: SmartConfig, known: Vec<Order>) -> Conductor {
    let mut conductor = Conductor::new(songs, config);
    conductor.remember(known);
    conductor
}

/// Re-run a session log's conductor inputs (`tick`, `speech`, `window`, `hypothesis`)
/// with the `SmartConfig` from its `start` line and the memory it ran with, without a recogniser.
/// Files made since then do not count. Returns the `hypothesis`, `action` and conductor `status`
/// lines a live run prints.
pub fn replay(log: &str, songs: Vec<Song>, folder: Option<&str>) -> Result<Vec<Line>, String> {
    let mut lines = (log.lines().enumerate())
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| {
            let read = match serde_json::from_str::<Line>(l) {
                Ok(line) if line.v == 1 => input(&line.kind).map(|input| (line, input)),
                Ok(line) => Err(format!("v {} is not 1", line.v)),
                Err(e) => Err(e.to_string()),
            };
            read.map_err(|e| format!("session line {}: {e}", n + 1))
        });
    let (start, _) = lines.next().ok_or("the session log is empty")??;
    let info = started(start.kind, &songs)?;
    let config: SmartConfig =
        serde_json::from_value(info["config"].clone()).map_err(|e| format!("config: {e}"))?;
    let before = info["framework"]["before"].as_u64().unwrap_or(0);
    let (known, mark, _) = memory(folder.map(Path::new), &songs, before);
    if info["framework"] != mark {
        return Err("--framework: not the memory this log ran with".into());
    }
    let mut conductor = conductor(songs, config, known);
    let base = Instant::now();
    let mut last = (MachineState::Listening, true);
    let mut out = Vec::new();
    for line in lines {
        let (line, input) = line?;
        let Some(input) = input else { continue };
        if matches!(line.kind, Kind::Hypothesis { .. }) {
            out.push(line.clone());
        }
        let action = conductor.apply(&input, base + Duration::from_millis(line.t));
        if let Some(act) = Act::from_action(&action) {
            out.push(Line::new(line.t, Kind::Action(act)));
        }
        // The loop reports state changes after ticks only.
        let now = (conductor.state(), conductor.is_blank());
        if input == Input::Tick && now != last {
            out.push(Line::new(line.t, machine(now.0, now.1)));
            last = now;
        }
    }
    Ok(out)
}
