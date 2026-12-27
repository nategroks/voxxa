//! `voxxa-eval`: scores `voxxad` against an operator's truth.
//! It runs the `voxxad` binary beside it, so it scores exactly what
//! `voxxad` prints and reimplements nothing of the conductor.

mod audio;
mod report;
mod score;

use score::Metrics;
use serde_json::Value;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use voxxa_lib::practice::{carry::GONE, learn::Learner, store};
use voxxa_lib::{session, setsource, Setlist, Song};

const USAGE: &str = "\
usage: voxxa-eval [--full [--record]] [--baseline <json>] [--actions <jsonl>] [<fixture dir>...]
       voxxa-eval learn <session log> --setlist <set> [--framework <folder>]
Scores voxxad's actions against each fixture's truth.jsonl (default: every
folder in fixtures/recordings): the eight baseline metrics, then nine more columns.
  (default)   replay <fixture>/session.jsonl: no model, no audio
  --full      voxxad --stdin-audio <fixture>/audio.wav --shadow --model tiny;
              audio.wav is rebuilt from audio.json first when there is one
  --record    with --full: save the session log as <fixture>/session.jsonl
  --actions   score this file's action lines (voxxad's stdout format); one fixture dir
  --baseline  thresholds (default fixtures/baseline.json); exit 1 when a
              metric is worse, 2 on an error
  --truth-from-screen <log>  truth from its screen trace lines (voxxa writes none yet; setlist.json beside it); timing is n/a
  --service-report <log> [--truth <file>] [--out <dir>]  service-<date>-<slot>.json and a trend.csv row, numbers only
  learn       keep which slides were sung in voxxad's log of a service, for the Sundays after it: in
              the church folder of this PC, or in <folder>";

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures");
/// The flags that take a value.
const VALUED: &str =
    "--baseline --actions --truth-from-screen --service-report --truth --out --setlist --framework";

fn main() {
    match run(std::env::args().skip(1)) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("voxxa-eval: {e}");
            std::process::exit(2);
        }
    }
}

fn run(mut args: impl Iterator<Item = String>) -> Result<bool, String> {
    let (mut full, mut record, mut dirs, mut opt) = (false, false, Vec::new(), HashMap::new());
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--full" => full = true,
            "--record" => record = true,
            flag if VALUED.split(' ').any(|f| f == flag) => {
                let value = args.next().ok_or(format!("{flag} needs a value"))?;
                opt.insert(flag.to_string(), value);
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(true);
            }
            flag if flag.starts_with('-') => return Err(format!("unknown flag {flag}\n{USAGE}")),
            _ => dirs.push(PathBuf::from(arg)),
        }
    }
    if record && !full {
        return Err("--record needs --full".into());
    }
    if opt.contains_key("--service-report") {
        return report::run(&opt);
    }
    if dirs.first().is_some_and(|first| *first == *"learn") {
        return learn(&dirs[1..], &opt);
    }
    if let Some(log) = opt.get("--truth-from-screen").map(Path::new) {
        let (text, songs) = (read(log)?, songs(&log.with_file_name("setlist.json"))?);
        let truth = score::parse_screen(&text, &songs)?;
        let m = score::score(&truth, &score::parse_actions(&text)?);
        let rows = [("screen".into(), m)];
        println!("truth: operator-timed\n{}", score::table(&rows, false));
        return Ok(true);
    }
    // --actions scores one fixture dir: none or several is a usage error.
    if opt.contains_key("--actions") && dirs.len() != 1 {
        return Err("--actions scores one fixture dir: name it".into());
    }
    if dirs.is_empty() {
        let all = fs::read_dir(format!("{FIXTURES}/recordings")).map_err(|e| e.to_string())?;
        dirs.extend(all.flatten().map(|e| e.path()).filter(|p| p.is_dir()));
        dirs.sort();
    }
    let default = format!("{FIXTURES}/baseline.json");
    let baseline = opt.get("--baseline").unwrap_or(&default);
    let limits: Value = serde_json::from_str(&read(Path::new(baseline))?)
        .map_err(|e| format!("{baseline}: {e}"))?;

    let mut rows = Vec::new();
    for dir in &dirs {
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let setlist = dir.join("setlist.json");
        let songs = songs(&setlist)?;
        let truth = score::parse_truth(&read(&dir.join("truth.jsonl"))?, &songs)
            .map_err(|e| format!("{name}: {e}"))?;
        let stdout = if let Some(file) = opt.get("--actions") {
            read(Path::new(file))?
        } else if full {
            run_full(dir, &setlist, record)?
        } else {
            let session = dir.join("session.jsonl");
            let mut args: Vec<&OsStr> = vec!["--replay".as_ref(), session.as_ref()];
            args.extend(["--setlist".as_ref(), setlist.as_os_str()]);
            voxxad(&args, None, false)?
        };
        // Only a recognizer run prints a start line; replay never does.
        if !opt.contains_key("--actions") && stdout.contains(r#""state":"start""#) != full {
            return Err(format!("{name}: voxxad did not run in the mode asked for"));
        }
        // --full, or a saved --full run given as --actions: the error's line
        // number only; its message may quote what was heard.
        let quiet = full || opt.contains_key("--actions");
        let errors = stdout.lines().zip(1..);
        for (line, n) in errors.filter(|(l, _)| l.contains(r#""type":"error""#)) {
            let said = if quiet { "an error" } else { line };
            eprintln!("voxxa-eval: {name}: voxxad reported {said} on its line {n}");
        }
        // Errors name the actions file and the line number only.
        let source = opt.get("--actions").map_or(&*name, String::as_str);
        let actions = score::parse_actions(&stdout).map_err(|e| format!("{source}: {e}"))?;
        rows.push((name.into_owned(), score::score(&truth, &actions)));
    }
    let mut total = Metrics::default();
    rows.iter().for_each(|(_, m)| total.add(m));
    rows.push(("total".into(), total));

    let mode = ["replay", "full (Whisper Tiny)"][usize::from(full)];
    println!("mode: {mode}\n{}", score::table(&rows, true));
    let fails: Vec<String> = (rows.iter())
        .flat_map(|(name, m)| score::check(name, m, &limits))
        .collect();
    for fail in &fails {
        println!("FAIL {fail}");
    }
    if fails.is_empty() {
        println!("OK: no metric is worse than {baseline}");
    }
    Ok(fails.is_empty())
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The songs of a setlist file, or of the app's own set file.
/// Where, not what: serde quotes a wrong value, which may be lyrics.
fn setlist(path: &Path) -> Result<Vec<Song>, String> {
    let set = serde_json::from_str::<Setlist>(&read(path)?).map_err(|e| {
        let (why, line, column) = (e.classify(), e.line(), e.column());
        let at = format!("{why:?} error at line {line}, column {column}");
        format!("{}: not a setlist ({at})", path.display())
    });
    let app = setsource::read_set(path).map(|set| set.songs);
    app.or_else(|_| Ok(set?.setlist))
}

/// `(title, slide count)` per song of a setlist file.
fn songs(path: &Path) -> Result<Vec<(String, usize)>, String> {
    let count = |s: Song| (s.title, s.slides.len());
    Ok(setlist(path)?.into_iter().map(count).collect())
}

/// `learn`: what was sung in the session of this log, as `voxxad` learns it live. Prints
/// numbers only.
fn learn(logs: &[PathBuf], opt: &HashMap<String, String>) -> Result<bool, String> {
    let ([log], Some(set)) = (logs, opt.get("--setlist")) else {
        return Err("learn needs one session log and --setlist".into());
    };
    let bad = |e: String| format!("{}: {e}", log.display());
    // A line that was cut may end inside a letter.
    let text = fs::read(log).map_err(|e| bad(e.to_string()))?;
    let (text, songs) = (String::from_utf8_lossy(&text), setlist(Path::new(set))?);
    let day = Some(report::stamp(log, &text).0).filter(|day| day != "unknown");
    let day = day.ok_or_else(|| bad("no date in the log's name".into()))?;
    let (start, windows, cut) = session::windows(&text, &songs).map_err(bad)?;
    let folder = opt.get("--framework").map(|folder| Ok(folder.into()));
    let store = store::Store::new(folder.unwrap_or_else(store::this_pc)?);
    let hint = || bad("recorded with --bias: voxxa may have heard its own hint".into());
    let mut learner = Learner::new(&songs, &start, &day, store).ok_or_else(hint)?;
    (windows.iter()).for_each(|(t, text)| learner.window(*t, text));
    (learner.end()).map_err(|e| bad(format!("not saved: {e}")))?;
    let went_on = |x: &&[store::Sung]| x[1].first < x[0].last + GONE;
    let steps = (learner.runs.iter()).map(|run| run.sung.windows(2).filter(went_on).count());
    let steps = Vec::from_iter(steps.filter(|&n| n > 0));
    let (all, sung, songs) = (steps.iter().sum::<usize>(), steps.len(), songs.len());
    // Its day is the one on which it was played: played again on another day it counts as two.
    let from = ["a recording played on ", ""][usize::from(start["mode"] == "device")];
    println!("{from}{day}: {all} steps in {sung} of {songs} songs, {cut} lines of the log skipped");
    Ok(true)
}

/// Runs the `voxxad` built beside this binary (in `cwd` if given) and
/// returns its stdout. With `full`, Whisper's log of the words
/// it hears (stderr) goes to null, and a failure names the exit code only:
/// stdout carries those words too.
fn voxxad(args: &[&OsStr], cwd: Option<&Path>, full: bool) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.with_file_name(format!("voxxad{}", std::env::consts::EXE_SUFFIX));
    let mut cmd = Command::new(&exe);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let stderr = full.then(Stdio::null).unwrap_or_else(Stdio::inherit);
    let out = (cmd.args(args).stderr(stderr).output())
        .map_err(|e| format!("{}: {e} (cargo build --features cli --bins)", exe.display()))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    match (out.status.success(), full) {
        (true, _) => Ok(stdout),
        (false, true) => Err(format!("voxxad failed with {}", out.status)),
        (false, false) => Err(format!("voxxad failed: {}", stdout.trim())),
    }
}

/// `voxxad` on the fixture's audio with Whisper Tiny, in shadow mode at
/// file speed. It runs in a temporary folder with `--log-dir .`, so the
/// session log's `log` path is relative and names no user folder. With
/// `record`, that log is copied to `session.jsonl`.
fn run_full(dir: &Path, setlist: &Path, record: bool) -> Result<String, String> {
    let abs = |p: &Path| std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()));
    let (dir, setlist) = (abs(dir)?, abs(setlist)?);
    let wav = dir.join("audio.wav");
    let recipe = dir.join("audio.json");
    if recipe.exists() {
        let bytes = audio::build(&dir, &read(&recipe)?)?;
        fs::write(&wav, bytes).map_err(|e| format!("{}: {e}", wav.display()))?;
    }
    let logs = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut args: Vec<&OsStr> = vec!["--stdin-audio".as_ref(), wav.as_ref()];
    args.extend(["--setlist".as_ref(), setlist.as_os_str()]);
    args.extend(["--shadow", "--model", "tiny", "--log-dir", "."].map(OsStr::new));
    let stdout = voxxad(&args, Some(logs.path()), true)?;
    if record {
        let files = fs::read_dir(logs.path()).map_err(|e| e.to_string())?;
        let mut files = files.flatten().map(|e| e.path());
        let log = files.find(|p| p.extension().is_some_and(|x| x == "jsonl"));
        let log = log.ok_or("voxxad wrote no session log")?;
        let out = dir.join("session.jsonl");
        fs::copy(&log, &out).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    Ok(stdout)
}
