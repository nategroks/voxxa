//! `--service-report` (ADR-034 § 8; plan V2 task 6, deferred to V13s by FA-79): one numbers-only
//! `service-<date>-<slot>.json` and one `trend.csv` row per service, from a session log, so the
//! Sunday review and the gates read a file instead of a pasted table. Nothing in it is a word
//! anyone sang: a version, a date, fingerprints, counts, milliseconds and the trace lines' numbers.

use crate::score::{self, At, Cue, Metrics, NAMES, V2};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const HEADER: &str = "date,slot,songs,occurrences,S1,S2,S3,S4,S5,S6,S7,S8,S9,S10,n_hold,hold_s,n_panic,n_next,n_back,songs_demoted";

/// The flag: `--service-report <session.jsonl> [--truth <file>] [--out <dir>]`. The two paths
/// written go to stdout.
pub fn run(opt: &HashMap<String, String>) -> Result<bool, String> {
    if opt.contains_key("--truth-from-screen") {
        return Err(
            "--truth-from-screen runs on its own; --service-report scores with --truth".into(),
        );
    }
    let log = Path::new(&opt["--service-report"]);
    let text = crate::read(log)?;
    let scored = match opt.get("--truth") {
        Some(t) => Some(scored(&text, Path::new(t))?),
        None => None,
    };
    let out = match opt.get("--out") {
        Some(dir) => PathBuf::from(dir),
        None => log.parent().map(Path::to_path_buf).unwrap_or_default(),
    };
    let (json, csv) = write(&text, stamp(log, &text), scored.as_ref(), &out)?;
    println!("{}\n{}", json.display(), csv.display());
    Ok(true)
}

/// The whole service scored, and each song on its own (with its span in ms) for the demotion list.
pub struct Scored {
    pub all: Metrics,
    pub songs: Vec<(Metrics, u64, u64)>,
}

/// The truth file's rows (its `setlist.json` beside it) against the log's own action lines.
fn scored(text: &str, truth: &Path) -> Result<Scored, String> {
    let songs = crate::songs(&truth.with_file_name("setlist.json"))?;
    let rows = score::parse_truth(&crate::read(truth)?, &songs)?;
    let actions = score::parse_actions(text)?;
    let song_of = |a: &At| match a.cue {
        Cue::Slide(s, _) => Some(s),
        _ => None,
    };
    // A song's span: its first row to the first later row of another song; its truth rows are
    // every row in the span (the blanks after it too), its actions those from the early allowance on.
    let per_song = (0..songs.len()).map(|s| {
        let first = (rows.iter().find(|a| song_of(a) == Some(s))).map_or(u64::MAX, |a| a.t);
        let later = |a: &&At| a.t > first && song_of(a).is_some_and(|x| x != s);
        let to = (rows.iter().filter(later).map(|a| a.t).min()).unwrap_or(u64::MAX);
        let from = first.saturating_sub(score::EARLY_MS);
        let within = |v: &[At], lo: u64| -> Vec<At> {
            (v.iter().filter(|a| (lo..to).contains(&a.t)))
                .copied()
                .collect()
        };
        (
            score::score(&within(&rows, first), &within(&actions, from)),
            from,
            to,
        )
    });
    Ok(Scored {
        all: score::score(&rows, &actions),
        songs: per_song.collect(),
    })
}

/// The date and slot from the log's name `session-YYYYMMDD-HHMM[-N].jsonl`, else from its start
/// line's `log`, else "unknown" and "0000".
fn stamp(log: &Path, text: &str) -> (String, String) {
    let from = |n: &str| {
        let rest = n.strip_prefix("session-")?;
        let (d, t) = (rest.get(..8)?, rest.get(9..13)?);
        let digits = d.bytes().chain(t.bytes()).all(|b| b.is_ascii_digit());
        digits.then(|| {
            (
                format!("{}-{}-{}", &d[..4], &d[4..6], &d[6..]),
                t.to_string(),
            )
        })
    };
    let name = log.file_name().map(|n| n.to_string_lossy().into_owned());
    name.as_deref()
        .and_then(from)
        .or_else(|| {
            let start: Value = serde_json::from_str(text.lines().next()?).ok()?;
            let path = start["info"]["log"].as_str()?;
            from(path.rsplit(['/', '\\']).next()?)
        })
        .unwrap_or_else(|| ("unknown".into(), "0000".into()))
}

/// Every line of the log as JSON, in order; a bad line is named by its number only.
fn lines(text: &str) -> Result<Vec<Value>, String> {
    let parse = |(n, l): (usize, &str)| {
        serde_json::from_str(l).map_err(|e| format!("session line {}: {e}", n + 1))
    };
    (text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty()))
    .map(parse)
    .collect()
}

/// A whole number as such, else two decimals, or null: JSON has no infinity (a missed blank scores one).
fn num(v: Option<f64>) -> Value {
    let round = |x: f64| (x * 100.0).round() / 100.0;
    match v.filter(|x| x.is_finite()).map(round) {
        Some(x) if x.fract() == 0.0 => json!(x as i64),
        Some(x) => json!(x),
        None => Value::Null,
    }
}

/// Hold spans in ms, overlapping holds counted once: a span runs while the operator's HOLD (code 1)
/// or any watchdog reason (action 1) is on. A watchdog clear (action 0) ends its own reason; a
/// Resume (code 2) ends them all, as `Sent::follow(2)` does; one still open at the end runs to `end`.
fn hold_spans(watchdog: &[Vec<Value>], operator: &[Vec<Value>], end: u64) -> Vec<(u64, u64)> {
    // (t, who, on): who 0 is the operator, 1 to 5 the watchdog's reasons.
    let w = (watchdog.iter()).filter_map(|w| {
        Some((
            w[0].as_u64()?,
            w[1].as_u64()?.clamp(1, 5) as usize,
            w[3] == 1,
        ))
    });
    let o = (operator.iter().filter(|o| o[1] == 1 || o[1] == 2))
        .filter_map(|o| Some((o[0].as_u64()?, 0, o[1] == 1)));
    let mut events: Vec<(u64, usize, bool)> = w.chain(o).collect();
    events.sort_unstable();
    let (mut holding, mut open, mut spans) = ([false; 6], None, Vec::new());
    for (t, who, on) in events {
        match (who, on) {
            (0, false) => holding = [false; 6],
            _ => holding[who] = on,
        }
        match (open, holding.contains(&true)) {
            (None, true) => open = Some(t),
            (Some(from), false) => {
                spans.push((from, t));
                open = None;
            }
            _ => {}
        }
    }
    spans.extend(open.map(|from| (from, end.max(from))));
    spans
}

/// FNV-1a over bytes, as the setlist fingerprint (`voxxad`'s `events::fingerprint`).
fn fnv1a(bytes: &[u8]) -> u64 {
    (bytes.iter()).fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The report and the trend row, written under `out`; returns the two paths.
fn write(
    text: &str,
    (date, slot): (String, String),
    scored: Option<&Scored>,
    out: &Path,
) -> Result<(PathBuf, PathBuf), String> {
    let lines = lines(text)?;
    let info = |state: &str| {
        let line = lines
            .iter()
            .find(|l| l["type"] == "status" && l["state"] == state);
        line.map_or(Value::Null, |l| l["info"].clone())
    };
    let (start, stop) = (info("start"), info("stop"));
    let traces = |kind: &str| -> Vec<&Value> {
        (lines
            .iter()
            .filter(|l| l["type"] == "trace" && l["kind"] == kind))
        .collect()
    };
    let nums =
        |v: &Value, keys: &[&str]| -> Vec<Value> { keys.iter().map(|k| v[k].clone()).collect() };
    let fields = |kind, keys: &[&str]| -> Vec<Vec<Value>> {
        traces(kind).iter().map(|v| nums(v, keys)).collect()
    };
    let watchdog = fields("watchdog", &["t", "reason_code", "value", "action"]);
    let operator = fields("operator", &["t", "kind_code", "source"]);
    let levels = traces("level");
    let passes = &stop["passes"];
    let windows = lines.iter().filter(|l| l["type"] == "window").count();
    let end = lines.last().and_then(|l| l["t"].as_u64()).unwrap_or(0);
    let holds = hold_spans(&watchdog, &operator, end);
    let hold_s = holds.iter().map(|(a, b)| b - a).sum::<u64>() as f64 / 1000.0;
    let n_panic = operator.iter().filter(|o| o[1] == 3).count();
    let metric = |m: &Metrics| -> Value {
        let mut map = Map::new();
        for (k, v) in NAMES.iter().zip(m.values()) {
            map.insert(k.to_string(), num(v));
        }
        for (k, v) in V2.split(' ').zip(m.v2()) {
            map.insert(k.to_string(), num(v));
        }
        Value::Object(map)
    };
    let all = scored.map(|s| metric(&s.all));
    let cell = |key: &str| all.as_ref().map_or(Value::Null, |m| m[key].clone());
    // Demotion triggers (ADR-034 § 8): a spurious press or an early move past 1 s in the song, a
    // watchdog hold inside it, two or more overrides inside it. Two `lost` wait on V11's follow line.
    let demotes = |(i, (m, from, to)): (usize, &(Metrics, u64, u64))| {
        let inside = |t: &Value| t.as_u64().is_some_and(|t| (*from..*to).contains(&t));
        let early = m.v2()[3].unwrap_or(0.0) > 0.0;
        let held = watchdog.iter().any(|w| w[3] == 1 && inside(&w[0]));
        let overrides = (operator.iter())
            .filter(|o| (o[1] == 1 || o[1] == 3) && inside(&o[0]))
            .count();
        (m.false_advances > 0 || early || held || overrides >= 2).then_some(i)
    };
    let demote: Vec<usize> = scored.map_or(Vec::new(), |s| {
        s.songs.iter().enumerate().filter_map(demotes).collect()
    });
    let config = serde_json::to_vec(&start["config"]).unwrap_or_default();
    let report = json!({
        "version": start["version"], "date": date, "slot": slot,
        "model_sha256": Value::Null, "backend": Value::Null,
        "config_fnv1a": format!("{:016x}", fnv1a(&config)), "setlist": start["setlist"],
        "hops": { "n": windows, "median_ms": passes["median"], "p95_ms": passes["p95"], "max_ms": passes["max"] },
        "levels": (!levels.is_empty()).then(|| json!({ "n": levels.len(), "degraded": levels.iter().filter(|l| l["degraded"] == true).count() })),
        "traces": { "watchdog": watchdog, "operator": operator },
        "dispatch": Value::Null,
        "scored": all,
        "slo": {
            "S1": cell("false_advances"), "S2": { "early_300": cell("early_300"), "early_1000": cell("early_1000") },
            "S3": cell("wrong_slide_s"), "S4": { "recall": cell("recall"), "on_time_1500": cell("on_time_1500") },
            "S5": Value::Null, "S6": { "median_ms": passes["median"], "p95_ms": passes["p95"] },
            "S7": Value::Null, "S8": Value::Null, "S9": Value::Null,
            "S10": { "n_hold": holds.len(), "hold_s": hold_s, "n_panic": n_panic },
        },
        "demote": demote,
    });
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let json_path = out.join(format!("service-{date}-{slot}.json"));
    let pretty = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    fs::write(&json_path, pretty + "\n").map_err(|e| format!("{}: {e}", json_path.display()))?;
    let csv_path = out.join("trend.csv");
    let show = |v: Value| match v {
        Value::Null => String::new(),
        v => v.to_string(),
    };
    let occurrences = scored.map_or(String::new(), |s| s.all.slides.to_string());
    let row = [
        date,
        slot,
        show(start["setlist"]["songs"].clone()),
        occurrences,
        show(cell("false_advances")),
        show(cell("early_1000")),
        show(cell("wrong_slide_s")),
        show(cell("on_time_1500")),
        String::new(),
        show(passes["p95"].clone()),
        String::new(),
        String::new(),
        String::new(),
        (holds.len() + n_panic).to_string(),
        holds.len().to_string(),
        format!("{hold_s:.1}"),
        n_panic.to_string(),
        String::new(),
        String::new(),
        demote.len().to_string(),
    ];
    let header = if csv_path.exists() { "" } else { HEADER };
    let line = format!("{header}\n{}\n", row.join(","))
        .trim_start()
        .to_string();
    let open = OpenOptions::new().append(true).create(true).open(&csv_path);
    (open.and_then(|mut f| f.write_all(line.as_bytes())))
        .map_err(|e| format!("{}: {e}", csv_path.display()))?;
    Ok((json_path, csv_path))
}
