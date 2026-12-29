//! The canary: `voxxad` runs itself in shadow mode on one recording through the
//! live build and the follower, inside a time budget, and the check compares its action list and
//! its pass time with the manifest's. Indices and milliseconds only; the recording is whatever
//! path the tech lead names.

use serde_json::Value;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Canary {
    /// The `goto` actions as (song, slide), in order.
    pub actions: Vec<(usize, usize)>,
    /// The stop line's pass-time p95 in ms, when the build logs passes.
    pub pass_p95_ms: Option<u32>,
    /// Where the model ran, from the start line.
    pub backend: Option<String>,
    pub wall_ms: u64,
}

/// Run `exe` (voxxad itself) on `wav` with `setlist`, shadow, at file speed, with `model` when
/// given, for at most `budget`; past it the run is killed and the canary fails.
pub fn run(
    exe: &Path,
    wav: &Path,
    setlist: &Path,
    model: Option<&str>,
    budget: Duration,
) -> Result<Canary, String> {
    let logs = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(exe);
    cmd.arg("--stdin-audio")
        .arg(wav)
        .arg("--setlist")
        .arg(setlist);
    cmd.arg("--shadow").arg("--log-dir").arg(logs.path());
    if let Some(m) = model {
        cmd.arg("--model").arg(m);
    }
    let began = Instant::now();
    let mut child = (cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .stdin(Stdio::null())
        .spawn())
    .map_err(|e| format!("{}: {e}", exe.display()))?;
    let reader = std::thread::spawn({
        let stdout = child.stdout.take().ok_or("no stdout")?;
        move || std::io::read_to_string(stdout).unwrap_or_default()
    });
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if began.elapsed() > budget {
            let _ = child.kill();
            return Err(format!(
                "the canary ran past its budget of {} s",
                budget.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let stdout = reader.join().unwrap_or_default();
    if !status.success() {
        return Err(format!("the canary's voxxad failed with {status}"));
    }
    Ok(parse(&stdout, began.elapsed().as_millis() as u64))
}

/// The action list and the stop line's p95 from `voxxad`'s stdout.
pub fn parse(stdout: &str, wall_ms: u64) -> Canary {
    let mut out = Canary {
        wall_ms,
        ..Default::default()
    };
    for line in stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        if line["type"] == "action" && line["action"] == "goto" {
            if let (Some(song), Some(slide)) = (line["song"].as_u64(), line["slide"].as_u64()) {
                out.actions.push((song as usize, slide as usize));
            }
        }
        out.backend = (out.backend).or(line["info"]["backend"].as_str().map(String::from)); // the start line's
        if line["type"] == "status" && line["state"] == "stop" {
            out.pass_p95_ms = line["info"]["passes"]["p95"].as_u64().map(|p| p as u32);
        }
    }
    out
}
