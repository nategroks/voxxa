//! `voxxad`'s replay (ADR-013): re-runs a session log's conductor inputs
//! without a recogniser. The schema, the recorder and the session file live in
//! `voxxa_lib::session`, shared with the app since V14 (FA-114); the names
//! `tests/voxxad_events.rs` uses are re-exported here.

// The binary uses four of these, `replay` two more and `tests/voxxad_events.rs` (which includes
// this file by path) the rest: one list, never a warning in either build.
#[allow(unused_imports)]
pub use voxxa_lib::session::{expired, fingerprint, machine, status, Act, Kind, Line, Recorder};

use std::time::{Duration, Instant};
use voxxa_lib::listen::Input;
use voxxa_lib::{Conductor, MachineState, SmartConfig, Song};

/// Re-run a session log's conductor inputs (`tick`, `speech`, `hypothesis`)
/// with the `SmartConfig` from its `start` line, without a recogniser. Returns
/// the `hypothesis`, `action` and conductor `status` lines a live run prints.
pub fn replay(log: &str, songs: Vec<Song>) -> Result<Vec<Line>, String> {
    let mut lines = (log.lines().enumerate())
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| match serde_json::from_str::<Line>(l) {
            Ok(line) if line.v == 1 => Ok(line),
            Ok(line) => Err(format!("session line {}: v {} is not 1", n + 1, line.v)),
            Err(e) => Err(format!("session line {}: {e}", n + 1)),
        });
    let start = lines.next().ok_or("the session log is empty")??;
    let info = match start.kind {
        Kind::Status {
            state,
            info: Some(info),
            ..
        } if state == "start" => info,
        _ => return Err("the session log does not begin with a start status".into()),
    };
    if info.get("setlist") != Some(&fingerprint(&songs)) {
        return Err("this session was recorded with a different setlist".into());
    }
    let config: SmartConfig =
        serde_json::from_value(info["config"].clone()).map_err(|e| format!("config: {e}"))?;
    let mut conductor = Conductor::new(songs, config);
    let base = Instant::now();
    let mut last = (MachineState::Listening, true);
    let mut out = Vec::new();
    for line in lines {
        let line = line?;
        let input = match &line.kind {
            Kind::Tick => Input::Tick,
            Kind::Speech => Input::Speech,
            Kind::Hypothesis { text } => {
                out.push(line.clone());
                Input::Heard(text.clone())
            }
            _ => continue,
        };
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
