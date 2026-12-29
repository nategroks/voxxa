//! “Make a help file”. No recognised text reaches the
//! diagnostics buffer; the bundle's files, the words window, secret
//! redaction, the zip, the e-mail draft and the runbook links. No window,
//! microphone, network or Whisper model; placeholder words only.

use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use voxxa_lib::help::{self, Storage, WORDS_FILE};
use voxxa_lib::listen;
use voxxa_lib::practice::{carry::Last, learn::live};
use voxxa_lib::session::fingerprint;
use voxxa_lib::setsource::{BuiltSet, Slot};
use voxxa_lib::transcription::{Hypothesis, Recognizer};
use voxxa_lib::{logged, recent_log, Conductor, CtlError, SmartConfig, Song, VadEngine};

/// The repository root (the tests run in `src-tauri/`).
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .into()
}

/// `localStorage` as the GUI passes it: every value a string.
fn storage(pairs: &[(&str, Value)]) -> Storage {
    let raw = |v: &Value| Value::String(v.to_string());
    pairs.iter().map(|(k, v)| (k.to_string(), raw(v))).collect()
}

/// A session log line.
fn line(t: u64, kind: &str, text: &str) -> String {
    let line = match kind {
        "hypothesis" | "window" => json!({ "v": 1, "t": t, "type": kind, "text": text }),
        _ => json!({ "v": 1, "t": t, "type": kind }),
    };
    format!("{line}\n")
}

fn write_log(dir: &Path, name: &str, lines: &[String]) {
    std::fs::write(dir.join(name), lines.concat()).unwrap();
}

/// Every entry of a zip, by name.
fn unzip(path: &Path) -> Vec<(String, String)> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let mut text = String::new();
        f.read_to_string(&mut text).unwrap();
        out.push((f.name().unwrap().to_string(), text));
    }
    out
}

/// Decode a `%XX` URL component.
fn unpct(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// Hears four placeholder words on its first hop, then nothing.
struct Hears(Option<Vec<&'static str>>);

impl Recognizer for Hears {
    fn feed(&mut self, _: &[f32]) -> Vec<Hypothesis> {
        let Some(words) = self.0.take() else {
            return Vec::new();
        };
        let words = (words.iter().enumerate())
            .map(|(i, w)| (w.to_string(), i as f32 * 0.3, 0.9))
            .collect();
        vec![Hypothesis {
            words,
            end: 1.0,
            error: None,
        }]
    }
    fn bias(&mut self, _: &str) {}
    fn hop(&self) -> Duration {
        Duration::from_secs(1)
    }
}

/// The window says what to do when the slides app refuses, not the app's own words: those are in
/// the log, and the help file has the log. The search for the app asks every ten seconds, so a
/// reason that repeats must not push everything else out.
#[test]
fn why_a_command_was_refused_is_in_the_log_and_once_while_it_repeats() {
    voxxa_lib::init_logger();
    let gone = || CtlError::Network("placeholder 401".into());
    let lines = || {
        let log = recent_log();
        log.iter().filter(|l| l.contains("placeholder 401")).count()
    };
    assert_eq!(
        [logged(gone()), logged(gone())],
        ["network error: placeholder 401"; 2],
        "the window gets the reason as before"
    );
    assert_eq!(lines(), 1);
    logged("another placeholder");
    logged(gone());
    assert_eq!(lines(), 2, "a reason that comes back is news again");
}

/// The listening loop logs how many words it heard, never the
/// words, so neither the ring buffer nor `generate_diagnostic_report`'s
/// `recent_log` (the same buffer) carries a transcript.
#[test]
fn no_recognised_text_reaches_the_diagnostics_buffer() {
    voxxa_lib::init_logger();
    let words = vec!["zulu", "yankee", "xray", "whiskey"];
    let song: Song = serde_json::from_value(serde_json::json!({
        "title": "Alpha Hymn",
        "slides": [{ "id": 0, "text": "alpha bravo charlie delta" }]
    }))
    .unwrap();
    let conductor = Mutex::new(Some(Conductor::new(vec![song], SmartConfig::default())));
    let vad = Mutex::new(VadEngine::new());
    let (tx, rx) = mpsc::channel();
    tx.send(vec![0.0f32; 16000]).unwrap();
    drop(tx);
    let base = Instant::now();
    let clock = |n: u64| base + Duration::from_millis(n / 16);
    let mut heard = Vec::new();
    let sink = |_, e| {
        if let listen::Event::Input(listen::Input::Heard(t)) = e {
            heard.push(t)
        }
    };
    let run = AtomicBool::new(true);
    listen::run(
        rx,
        &run,
        &vad,
        None,
        &conductor,
        &mut Hears(Some(words.clone())),
        clock,
        sink,
    );
    assert_eq!(heard, ["zulu yankee xray whiskey"], "the loop heard them");
    let log = voxxa_lib::recent_log().join("\n");
    assert!(log.contains("Heard 4 words"), "{log}");
    for w in words {
        assert!(!log.contains(w), "the buffer holds a heard word");
    }
}

/// The help file has the log, and the app learns from the words it hears. The folder cannot be made
/// here, for a file has its name, so nothing is saved: the log says that, and names neither a word, a
/// title nor the folder.
#[test]
fn what_the_app_learns_is_not_in_the_log() {
    voxxa_lib::init_logger();
    let song: Song = serde_json::from_value(json!({
        "title": "Quebec Hymn",
        "slides": [
            { "id": 0, "text": "sierra tango uniform victor" },
            { "id": 1, "text": "oscar papa romeo november" },
        ]
    }))
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("juliet");
    std::fs::write(&folder, "").unwrap();
    let built = BuiltSet::plain(vec![song.clone()]);
    let began = Instant::now();
    let start = json!({ "mode": "gui", "setlist": fingerprint(&built.songs) });
    let set = Slot::new(Some(built));
    let mut learn = live(start, began, move || Ok(folder.clone()), Last::default());
    for (n, slide) in song.slides.iter().enumerate() {
        let word = |text: &str| listen::Heard {
            text: text.into(),
            at: 0,
        };
        let window = listen::Input::Window(slide.text.split(' ').map(word).collect());
        let now = began + Duration::from_secs(9 * n as u64);
        learn(now, &listen::Event::Input(window), &set);
    }
    drop(learn);
    let lines = || {
        let log = recent_log().into_iter();
        Vec::from_iter(log.filter(|line| line.contains("[PRACTICE]")))
    };
    while lines().is_empty() && began.elapsed().as_secs() < 20 {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(lines().len(), 1);
    let log = recent_log().join("\n").to_lowercase();
    let words = song.slides.iter().flat_map(|slide| slide.text.split(' '));
    for word in words.chain(["quebec", "juliet"]) {
        assert!(!log.contains(word), "the log names what was learned");
    }
}

/// Presenter passwords, the HTTP API token, Planning Center credentials and
/// anything named like token/secret/password/key are redacted, nested or at
/// the top level; whole setlists are left out; the rest stays readable.
#[test]
fn the_operator_settings_export_holds_no_secret() {
    let secret = "s3cr3t-placeholder";
    let st = storage(&[
        (
            "voxxa.presenterForm",
            json!({ "kind": "open_lp_v2", "host": "127.0.0.1", "port": 4316, "username": "booth", "password": secret, "keystroke_profile": "universal" }),
        ),
        (
            "voxxa.httpApi",
            json!({ "port": 7575, "enabled": true, "token": secret, "http_api_token": secret }),
        ),
        (
            "voxxa.pco",
            json!({ "appId": secret, "pco_app_id": secret, "secret": secret, "credentials": { "user": secret } }),
        ),
        (
            "voxxa.opensong",
            json!({ "key": secret, "apiKey": secret, "API_KEY": secret, "Authorization": secret, "auth": secret }),
        ),
        (
            "voxxa.nested",
            json!([{ "deep": { "pwd": secret, "passphrase": secret, "client_secret": secret, "pat": secret } }]),
        ),
        (
            "voxxa.misc",
            json!({ "apiKeys": [secret], "privateKeyPem": secret, "key_id": secret, "bearer": secret, "keystrokeProfile": "universal", "deeper": { "application_id": secret, "clientId": secret, "PrivateKey": secret } }),
        ),
        ("voxxa.pcoSecret", json!(secret)),
        ("voxxa.apiToken", json!(secret)),
        ("voxxa.apiKeys", json!([secret])),
        ("voxxa.privateKeyPem", json!(secret)),
        ("voxxa.key_id", json!(secret)),
        ("voxxa.application_id", json!(secret)),
        ("voxxa.clientId", json!(secret)),
        (
            "voxxa.smartConfig",
            serde_json::to_value(SmartConfig::default()).unwrap(),
        ),
        (
            "voxxa.recentSetlists",
            json!([{ "summary": "Alpha Hymn", "setlist": [{ "title": "Alpha Hymn", "slides": [{ "id": 0, "text": "alpha bravo charlie" }] }] }]),
        ),
        ("voxxa.language", json!("en")),
        ("other.app", json!({ "note": "not from voxxa" })),
    ]);
    let out = help::operator_settings(&st);
    let text = out.to_string();
    assert!(!text.contains(secret), "a secret survived: {text}");
    assert!(!text.contains("alpha bravo"), "slide text in the export");
    assert!(!text.contains("not from voxxa"), "only voxxa.* keys");
    assert_eq!(out["voxxa.presenterForm"]["password"], "[redacted]");
    assert_eq!(out["voxxa.pcoSecret"], "[redacted]");
    assert_eq!(out["voxxa.recentSetlists"], "[left out: whole setlists]");
    // What support needs is still there, and nothing harmless is redacted.
    let form = &out["voxxa.presenterForm"];
    assert_eq!(form["kind"], "open_lp_v2");
    assert_eq!(form["port"], 4316);
    assert_eq!(form["username"], "booth");
    assert_eq!(form["keystroke_profile"], "universal");
    assert_eq!(out["voxxa.misc"]["keystrokeProfile"], "universal");
    assert_eq!(out["voxxa.httpApi"]["port"], 7575);
    assert_eq!(out["voxxa.language"], "en");
    let smart = serde_json::to_value(SmartConfig::default()).unwrap();
    assert_eq!(
        out["voxxa.smartConfig"], smart,
        "a SmartConfig name reads as a secret"
    );
    // The names the GUI stores today are none of them secret.
    for k in [
        "firstLaunchDone",
        "audioDevice",
        "presenterForm",
        "lastModel",
        "smartConfig",
        "language",
        "httpApi",
    ] {
        assert!(!help::is_secret(&format!("voxxa.{k}")), "{k}");
    }
    for k in [
        "host",
        "port",
        "kind",
        "username",
        "keystroke_profile",
        "keystrokeProfile",
        "keystroke",
        "enabled",
        "title",
    ] {
        assert!(!help::is_secret(k), "{k}");
    }
}

/// A value that is not JSON is kept as a string, and still redacted by name.
#[test]
fn non_json_values_are_kept_as_strings() {
    let mut st = Storage::new();
    st.insert("voxxa.audioDevice".into(), "Desk USB input".into());
    st.insert("voxxa.httpApiToken".into(), "not json either".into());
    let out = help::operator_settings(&st);
    assert_eq!(out["voxxa.audioDevice"], "Desk USB input");
    assert_eq!(out["voxxa.httpApiToken"], "[redacted]");
}

/// The words file: the newest session log by name (`-10` after `-2`), only
/// its `hypothesis` lines, only those within 120,000 ms of the log's end.
#[test]
fn the_words_file_holds_the_last_two_minutes_of_the_newest_log() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    assert_eq!(help::recent_words(d), None, "no log, no words file");
    write_log(
        d,
        "session-20261119-0900.jsonl",
        &[line(0, "hypothesis", "alpha old")],
    );
    write_log(
        d,
        "session-20261119-1000-2.jsonl",
        &[line(0, "hypothesis", "bravo second")],
    );
    write_log(
        d,
        "session-20261119-1000.jsonl",
        &[line(0, "hypothesis", "charlie first")],
    );
    write_log(d, "notes-zz.jsonl", &[line(0, "hypothesis", "delta stray")]);
    write_log(
        d,
        "session-20261119-1000-10.jsonl",
        &[
            line(0, "status", ""),
            line(1_000, "hypothesis", "echo early"),
            line(59_999, "hypothesis", "foxtrot cut"),
            line(60_000, "hypothesis", "golf kept"),
            line(61_000, "window", "hotel window"),
            line(150_000, "hypothesis", "india kept"),
            line(180_000, "tick", ""),
        ],
    );
    let words = help::recent_words(d).unwrap();
    assert!(words.contains("session-20261119-1000-10.jsonl"), "{words}");
    assert!(words.contains("60.0 s  golf kept\n"), "{words}");
    assert!(words.contains("150.0 s  india kept\n"), "{words}");
    for gone in [
        "echo", "foxtrot", "hotel", "alpha", "bravo", "charlie", "delta",
    ] {
        assert!(!words.contains(gone), "{gone} in {words}");
    }
    // A log with no words in its last two minutes still gives the file.
    write_log(
        d,
        "session-20261119-1100.jsonl",
        &[line(0, "status", ""), line(500, "tick", "")],
    );
    assert!(help::recent_words(d)
        .unwrap()
        .contains("(no words in that time)"));
    // A malformed log with `t` near u64::MAX: no overflow, the window still holds.
    write_log(
        d,
        "session-20261119-1200.jsonl",
        &[
            line(0, "hypothesis", "juliet cut"),
            line(u64::MAX - 1, "hypothesis", "kilo kept"),
            line(u64::MAX, "tick", ""),
        ],
    );
    let words = help::recent_words(d).unwrap();
    assert!(
        words.contains("kilo kept") && !words.contains("juliet"),
        "{words}"
    );
}

/// The preview is built in memory: the report, the settings and (with a log)
/// the words file; nothing is written anywhere, before or after the log
/// exists (the folder is listed before the first call).
#[test]
fn the_preview_lists_every_file_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let logs = dir.path().join("sessions");
    std::fs::create_dir(&logs).unwrap();
    let listing = |d: &Path| {
        let names = std::fs::read_dir(d).unwrap().flatten();
        let mut names: Vec<String> = names
            .map(|e| e.file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    assert_eq!(listing(dir.path()), ["sessions"]);
    let st = storage(&[("voxxa.language", json!("en"))]);
    let names = |files: &[help::BundleFile]| files.iter().map(|f| f.0.clone()).collect::<Vec<_>>();
    let files = help::bundle_files("{}".into(), &st, Some(&logs));
    assert_eq!(
        names(&files),
        ["diagnostic-report.json", "operator-settings.json"]
    );
    assert_eq!(listing(dir.path()), ["sessions"], "written with no log");
    assert!(
        listing(&logs).is_empty(),
        "written into an empty log folder"
    );
    let log = "session-20261119-1000.jsonl";
    write_log(&logs, log, &[line(10, "hypothesis", "kilo lima")]);
    let files = help::bundle_files("{\"report\": 1}".into(), &st, Some(&logs));
    assert_eq!(
        names(&files),
        [
            "diagnostic-report.json",
            "operator-settings.json",
            WORDS_FILE
        ]
    );
    assert_eq!(files[0].1, "{\"report\": 1}");
    assert!(files[2].1.contains("kilo lima"));
    assert_eq!(listing(dir.path()), ["sessions"], "written with a log");
    assert_eq!(listing(&logs), [log], "written beside the log");
    assert_eq!(names(&help::bundle_files("{}".into(), &st, None)).len(), 2);
    assert_eq!(
        listing(dir.path()),
        ["sessions"],
        "written with no log folder"
    );
}

/// Checked, the zip holds the words file; unchecked, the file is absent
/// (not empty). The zip holds exactly what was shown, and never overwrites.
#[test]
fn the_zip_holds_what_was_shown_and_the_words_only_when_checked() {
    let dir = tempfile::tempdir().unwrap();
    let files: Vec<help::BundleFile> = vec![
        ("diagnostic-report.json".into(), "{\"a\": 1}".into()),
        ("operator-settings.json".into(), "{}".into()),
        (WORDS_FILE.into(), "mike november\n".into()),
    ];
    let with = dir.path().join("with.zip");
    help::write_zip(&with, &files, true).unwrap();
    assert_eq!(unzip(&with), files);
    let without = dir.path().join("without.zip");
    help::write_zip(&without, &files, false).unwrap();
    let entries = unzip(&without);
    assert_eq!(entries, files[..2]);
    assert!(entries
        .iter()
        .all(|(n, c)| n != WORDS_FILE && !c.contains("mike")));
    // An existing file is never overwritten.
    let err = help::write_zip(&with, &files[..1], false).unwrap_err();
    assert!(err.contains("with.zip"), "{err}");
    assert_eq!(unzip(&with).len(), 3);
    // A folder that does not exist: an error and no file.
    let nowhere = dir.path().join("missing").join("x.zip");
    assert!(help::write_zip(&nowhere, &files, true).is_err());
    assert!(!nowhere.exists());
}

/// The draft has no recipient yet, a subject, and a body that
/// names the file to attach and where it is; the second target is its folder.
#[test]
fn the_email_draft_names_the_file_and_has_no_recipient() {
    assert_eq!(
        help::SUPPORT_EMAIL,
        "",
        "the support address is not decided yet"
    );
    let zip = Path::new("C:/Users/Booth PC/Desktop/voxxa-help-20261119-101500.zip");
    let [mailto, folder] = help::email_targets(zip);
    let rest = mailto.strip_prefix("mailto:?subject=").expect(&mailto);
    let (subject, body) = rest.split_once("&body=").unwrap();
    assert_eq!(unpct(subject), "voxxa: call for help");
    let body = unpct(body);
    assert!(body.contains("attach this file"), "{body}");
    assert!(body.contains(&zip.display().to_string()), "{body}");
    assert!(
        body.contains("drag voxxa-help-20261119-101500.zip into this e-mail"),
        "{body}"
    );
    let unreserved = |c: char| c.is_ascii_alphanumeric() || "-._~%".contains(c);
    assert!(
        rest.replace("&body=", "").chars().all(unreserved),
        "{mailto}"
    );
    assert_eq!(Path::new(&folder), zip.parent().unwrap());
}

/// "Links resolve": every runbook the backend opens and every runbook the
/// status light links to is a file in the repository, and every relative
/// link inside the docs of the help file and the runbooks points to a file that exists.
#[test]
fn every_runbook_link_resolves() {
    let runbooks = repo().join("docs/runbooks");
    for name in help::RUNBOOKS.split(' ') {
        assert!(
            runbooks.join(format!("{name}.md")).is_file(),
            "docs/runbooks/{name}.md"
        );
    }
    // The URL that is opened, owner, repo and branch included; nothing else.
    assert_eq!(
        help::runbook_url("no-audio-device").as_deref(),
        Some("https://github.com/nategroks/voxxa/blob/main/docs/runbooks/no-audio-device.md")
    );
    assert_eq!(help::runbook_url("../../evil"), None);
    assert_eq!(help::runbook_url("no-audio-device.md"), None);
    let logic = std::fs::read_to_string(repo().join("src/simple/logic.js")).unwrap();
    // `export const RUNBOOKS = { mic: "…", app: "…", model: "…" };`
    let table = logic.split("export const RUNBOOKS = {").nth(1).unwrap();
    let table = table.split('}').next().unwrap();
    let linked: Vec<&str> = table.split('"').skip(1).step_by(2).collect();
    assert_eq!(linked.len(), 3, "statusLight links {linked:?}");
    for name in linked {
        assert!(
            help::RUNBOOKS.split(' ').any(|r| r == name),
            "{name} is not a runbook the backend opens"
        );
    }
    let mut docs: Vec<PathBuf> = (help::RUNBOOKS.split(' '))
        .map(|n| runbooks.join(format!("{n}.md")))
        .collect();
    docs.push(repo().join("docs/quick-start.md"));
    for doc in docs {
        let text = std::fs::read_to_string(&doc).unwrap();
        for link in text
            .split("](")
            .skip(1)
            .map(|s| s.split(')').next().unwrap())
        {
            if link.starts_with("http") || link.starts_with('#') || link.starts_with("mailto:") {
                continue;
            }
            let target = doc.parent().unwrap().join(link.split('#').next().unwrap());
            assert!(
                target.exists(),
                "{}: {link} does not resolve",
                doc.display()
            );
        }
    }
}

/// docs/quick-start.md fits one printed page (Letter or A4 at normal size):
/// at most 50 lines (58 lines printed on two pages).
#[test]
fn the_quick_start_fits_one_printed_page() {
    let text = std::fs::read_to_string(repo().join("docs/quick-start.md")).unwrap();
    let lines = text.lines().count();
    assert!(lines <= 50, "docs/quick-start.md has {lines} lines");
    let longest = text.lines().map(|l| l.chars().count()).max().unwrap();
    assert!(longest <= 100, "a line of {longest} characters");
}

/// The quick-start sends no one to a download page that does not exist.
/// No tag and no GitHub release, so the releases page is
/// empty. When the first release is published, change this test with the
/// page (docs/RELEASING.md § 4).
#[test]
fn the_quick_start_names_no_download_page_while_there_is_no_release() {
    let text = std::fs::read_to_string(repo().join("docs/quick-start.md")).unwrap();
    assert!(
        !text.contains("/releases"),
        "docs/quick-start.md points to the releases page, which has no release"
    );
    assert!(text.contains("tech lead gives you the installer"));
}

/// The Planning Center pair the window saves (`voxxa.pcoForm`, `appId` and `secret`) leaves
/// the help bundle redacted; the names already in the redaction list cover both.
#[test]
fn the_saved_planning_center_pair_is_redacted() {
    let pair = json!({ "appId": "pco-app-placeholder", "secret": "pco-secret-placeholder" });
    let out = help::operator_settings(&storage(&[("voxxa.pcoForm", pair)]));
    assert_eq!(out["voxxa.pcoForm"]["appId"], "[redacted]");
    assert_eq!(out["voxxa.pcoForm"]["secret"], "[redacted]");
    assert!(!out.to_string().contains("placeholder"), "{out}");
}
