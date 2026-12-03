//! V13s task 7 / ADR-034 § 8: `voxxa-eval --service-report` on the committed
//! public logs. Numbers only (no string value longer than a fingerprint), the
//! field set, the trend row, and byte for byte the committed examples in
//! `fixtures/`.

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;

/// The binary is built only with `--features cli` (see `tests/voxxa_eval.rs`).
fn eval_exe() -> &'static str {
    if !cfg!(feature = "cli") {
        panic!("run: cargo test --features cli");
    }
    env!("CARGO_BIN_EXE_voxxa-eval")
}

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures");
const RECORDING: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../fixtures/recordings/prayer-then-reprise"
);
const PD_HYMNS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/voxxad/session-pd-hymns.jsonl"
);

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(eval_exe()).args(args).output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.success(), text(&out.stdout), text(&out.stderr))
}

/// Every string value in a JSON document with its path.
fn strings(v: &Value, path: String, out: &mut Vec<(String, String)>) {
    match v {
        Value::String(s) => out.push((path, s.clone())),
        Value::Array(a) => {
            (a.iter().enumerate()).for_each(|(i, x)| strings(x, format!("{path}[{i}]"), out))
        }
        Value::Object(m) => m
            .iter()
            .for_each(|(k, x)| strings(x, format!("{path}.{k}"), out)),
        _ => {}
    }
}

fn keys(v: &Value) -> Vec<&str> {
    let mut k: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    k.sort_unstable();
    k
}

#[test]
fn a_service_report_from_a_public_log_is_numbers_only_and_matches_the_example() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let log = format!("{RECORDING}/session.jsonl");
    let truth = format!("{RECORDING}/truth.jsonl");
    let (ok, stdout, stderr) = run(&["--service-report", &log, "--truth", &truth, "--out", out]);
    assert!(ok, "{stderr}");
    let json_path = dir.path().join("service-2026-11-19-0305.json");
    assert!(
        stdout.contains("service-2026-11-19-0305.json") && stdout.contains("trend.csv"),
        "{stdout}"
    );
    let text = fs::read_to_string(&json_path).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        keys(&v),
        [
            "backend",
            "config_fnv1a",
            "date",
            "demote",
            "dispatch",
            "hops",
            "levels",
            "model_sha256",
            "scored",
            "setlist",
            "slo",
            "slot",
            "traces",
            "version"
        ]
    );
    // Nothing anyone sang: every string is a version, a date, a slot or a fingerprint.
    let mut found = Vec::new();
    strings(&v, "$".into(), &mut found);
    assert!(found.len() >= 4, "{found:?}");
    for (path, s) in &found {
        assert!(s.len() <= 16, "{path} = {s:?}");
    }
    assert_eq!(v["setlist"]["songs"], 3);
    assert_eq!(v["config_fnv1a"].as_str().unwrap().len(), 16);
    // The scored block: the eight baseline names and the nine V2 columns; the SLO rows S1 to S10.
    assert_eq!(v["scored"].as_object().unwrap().len(), 17);
    assert_eq!(v["scored"]["recall"], 1);
    assert_eq!(v["scored"]["false_advances"], 0);
    assert_eq!(v["scored"]["wrong_slide_s"], 7.5);
    assert_eq!(
        keys(&v["slo"]),
        ["S1", "S10", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9"]
    );
    assert_eq!(v["slo"]["S1"], 0);
    assert_eq!(v["slo"]["S4"]["recall"], 1);
    assert_eq!(v["slo"]["S10"]["n_hold"], 0);
    assert_eq!(v["slo"]["S10"]["n_panic"], 0);
    assert_eq!(v["demote"], Value::Array(Vec::new()));
    assert_eq!(v["traces"]["watchdog"], Value::Array(Vec::new()));
    assert!(v["hops"]["n"].as_u64().unwrap() > 10);
    // Byte for byte the committed example files (fixtures/, made from this public log).
    let example = fs::read_to_string(format!("{FIXTURES}/service-report.example.json")).unwrap();
    assert_eq!(text.replace("\r\n", "\n"), example.replace("\r\n", "\n"));
    let csv = fs::read_to_string(dir.path().join("trend.csv")).unwrap();
    let trend = fs::read_to_string(format!("{FIXTURES}/trend.example.csv")).unwrap();
    assert_eq!(csv.replace("\r\n", "\n"), trend.replace("\r\n", "\n"));
    assert!(csv.starts_with("date,slot,songs,occurrences,S1,S2,S3,S4,S5,S6,S7,S8,S9,S10,n_hold,hold_s,n_panic,n_next,n_back,songs_demoted\n2026-11-19,0305,3,3,0,0,7.5,0,,,,,,0,0,0.0,0,,,0\n"), "{csv}");
    // A second run appends one row under the one header.
    let (ok, _, stderr) = run(&["--service-report", &log, "--truth", &truth, "--out", out]);
    assert!(ok, "{stderr}");
    let csv = fs::read_to_string(dir.path().join("trend.csv")).unwrap();
    assert_eq!(csv.lines().count(), 3, "{csv}");
    assert_eq!(csv.matches("date,slot").count(), 1);
}

#[test]
fn a_service_report_without_truth_has_null_scores_and_the_start_lines_date() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let (ok, _, stderr) = run(&["--service-report", PD_HYMNS, "--out", out]);
    assert!(ok, "{stderr}");
    // The log's own name carries no date: the start line's `log` name does.
    let json_path = dir.path().join("service-2026-11-13-1420.json");
    assert!(
        json_path.exists(),
        "{:?}",
        fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect::<Vec<_>>()
    );
    let v: Value = serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
    assert_eq!(v["scored"], Value::Null);
    assert_eq!(v["slo"]["S1"], Value::Null);
    assert_eq!(v["slo"]["S4"]["recall"], Value::Null);
    assert_eq!(v["hops"]["n"], 29);
    assert_eq!(v["hops"]["p95_ms"], Value::Null);
    assert_eq!(v["demote"], Value::Array(Vec::new()));
    let csv = fs::read_to_string(dir.path().join("trend.csv")).unwrap();
    assert!(
        csv.lines()
            .nth(1)
            .unwrap()
            .starts_with("2026-11-13,1420,3,,,,,,,,,,,0,0,0.0,0,,,0"),
        "{csv}"
    );
    assert!(Path::new(out).join("trend.csv").exists());
}

/// Holds that overlap count once, for as long as any of them is on: an operator HOLD with a
/// watchdog hold and clear inside it lasts until the Resume, and two watchdog reasons last until
/// the later clear (Resume ends every hold, as `Sent::follow(2)` does). A synthetic log, numbers only.
#[test]
fn overlapping_holds_are_one_span_until_the_last_release() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("session-20261206-1000.jsonl");
    let lines = [
        r#"{"type":"status","state":"start","t":0,"info":{"version":"0.1.0","config":{},"setlist":{"songs":2,"slides":5,"fnv1a":"0123456789abcdef"}}}"#,
        r#"{"type":"trace","kind":"operator","t":10000,"kind_code":1,"source":0}"#,
        r#"{"type":"trace","kind":"watchdog","t":20000,"reason_code":3,"value":1600,"action":1}"#,
        r#"{"type":"trace","kind":"watchdog","t":30000,"reason_code":3,"value":10000,"action":0}"#,
        r#"{"type":"trace","kind":"operator","t":60000,"kind_code":2,"source":0}"#,
        r#"{"type":"trace","kind":"watchdog","t":100000,"reason_code":1,"value":2100,"action":1}"#,
        r#"{"type":"trace","kind":"watchdog","t":105000,"reason_code":3,"value":1700,"action":1}"#,
        r#"{"type":"trace","kind":"watchdog","t":110000,"reason_code":1,"value":10000,"action":0}"#,
        r#"{"type":"trace","kind":"watchdog","t":140000,"reason_code":3,"value":10000,"action":0}"#,
        r#"{"type":"status","state":"stop","t":150000,"info":{"reason":"stopped","passes":{"median":400,"p95":900,"max":1200}}}"#,
    ];
    fs::write(&log, lines.join("\n") + "\n").unwrap();
    let out = dir.path().to_str().unwrap();
    let (ok, _, stderr) = run(&["--service-report", log.to_str().unwrap(), "--out", out]);
    assert!(ok, "{stderr}");
    let text = fs::read_to_string(dir.path().join("service-2026-12-06-1000.json")).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    let s10 = &v["slo"]["S10"];
    assert_eq!(
        (s10["n_hold"].as_u64(), s10["hold_s"].as_f64()),
        (Some(2), Some(90.0)),
        "{s10}"
    );
    let csv = fs::read_to_string(dir.path().join("trend.csv")).unwrap();
    assert!(
        csv.lines().nth(1).unwrap().contains(",2,2,90.0,0,"),
        "{csv}"
    );
}

/// `--truth-from-screen` is its own run: beside `--service-report` it is refused, not silently
/// dropped (the report would have no scored block and nobody would know).
#[test]
fn the_report_refuses_truth_from_screen() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().to_str().unwrap();
    let (ok, _, stderr) = run(&[
        "--service-report",
        PD_HYMNS,
        "--truth-from-screen",
        PD_HYMNS,
        "--out",
        out,
    ]);
    assert!(
        !ok && stderr.contains("--truth-from-screen runs on its own"),
        "{stderr}"
    );
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        0,
        "nothing written"
    );
}
