//! The files of the song memory (`practice::store`): what a line holds, what a damaged
//! line, a failed write or a copied folder costs, and which folder it is. No lyrics here: the words
//! are drawn by a fixed rule. Every test writes in a temporary folder of its own; nothing reads or
//! writes this PC's own memory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::time::Instant;
use std::{fs, io, io::Write, iter, thread};
use time::{Date, OffsetDateTime, UtcOffset};
use voxxa_lib::practice::store::{folder, listed, read, Kind, Run, Store, Sung, VERSION};
use voxxa_lib::session::{expired, Session};
use voxxa_lib::setsource::{write_set, BuiltSet};

#[path = "common/made_up.rs"]
mod made_up;
use made_up::made_up;

/// A song of three slides, sung once: the second slide twice.
fn run(id: &str) -> Run {
    let words = made_up(12);
    let sung = |slide, first, words: &[usize]| Sung {
        slide,
        first,
        last: first + 4_000,
        words: words.iter().copied().collect(),
    };
    Run {
        v: VERSION,
        id: id.into(),
        day: "2027-01-03".into(),
        kind: Kind::Service,
        title: "Made up".into(),
        by: "0.1.0, ggml-small.bin".into(),
        slides: words.chunks(4).map(|w| w.join("\n")).collect(),
        sung: vec![
            sung(0, 1_000, &[0, 1, 3]),
            sung(1, 6_000, &[0, 1, 2, 3]),
            sung(2, 11_000, &[1, 2, 3]),
            sung(1, 16_000, &[0, 2, 3]),
        ],
    }
}

fn line(run: &Run) -> String {
    serde_json::to_string(run).unwrap() + "\n"
}

/// The same run, written again after the song went on.
fn longer(run: &Run) -> Run {
    let (mut run, first) = (run.clone(), 21_000);
    run.sung.push(Sung {
        first,
        last: first + 4_000,
        ..run.sung[0].clone()
    });
    run
}

fn temp() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn store(folder: &Path) -> Store {
    Store::new(folder.to_path_buf())
}

fn all(folder: &Path) -> (Vec<Run>, Vec<String>) {
    read(folder, None)
}

/// Every file of a folder with its bytes.
fn bytes(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let files = fs::read_dir(folder).unwrap().map(|e| e.unwrap().path());
    files.map(|p| (p.clone(), fs::read(p).unwrap())).collect()
}

fn now_ms() -> u64 {
    (OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as u64
}

/// The time in a file's name.
fn made(path: &Path) -> u64 {
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    name.rsplit('-').next().unwrap().parse().unwrap()
}

#[test]
fn a_run_comes_back_as_it_was_written() {
    let dir = temp();
    // Nobody made the folder yet, and a new church has no memory.
    let folder = dir.path().join("church").join("practice");
    assert_eq!(all(&folder), (vec![], vec![]));
    let mut store = store(&folder);
    assert!(!folder.exists(), "nothing was sung: nothing is made");
    let mut other = run("a-2");
    (other.kind, other.title) = (Kind::Rehearsal, "Zwölf \"x\"".into());
    store.append(run("a-1")).unwrap();
    store.append(other.clone()).unwrap();
    assert_eq!(all(&folder), (vec![run("a-1"), other], vec![]));
}

#[test]
fn a_line_keeps_its_names() {
    // A file of today is read in ten years: these names and values never change.
    let run = Run {
        slides: vec!["fulbo\ndremi".into()],
        sung: vec![Sung {
            slide: 0,
            first: 12_000,
            last: 16_500,
            words: [0, 1].into(),
        }],
        ..run("session-20270103-1000-1")
    };
    let text = concat!(
        r#"{"v":1,"id":"session-20270103-1000-1","day":"2027-01-03","kind":"service","#,
        r#""title":"Made up","by":"0.1.0, ggml-small.bin","slides":["fulbo\ndremi"],"#,
        r#""sung":[{"slide":0,"first":12000,"last":16500,"words":[0,1]}]}"#,
        "\n"
    );
    let dir = temp();
    store(dir.path()).append(run.clone()).unwrap();
    let files = bytes(dir.path());
    assert_eq!(files.values().next().unwrap(), text.as_bytes());
    // A field that a later voxxa adds without a new version is no reason to skip the line.
    let more = text.replacen("{\"v\":1", "{\"v\":1,\"more\":[1]", 1);
    fs::write(files.keys().next().unwrap(), more).unwrap();
    assert_eq!(all(dir.path()), (vec![run], vec![]));
}

#[test]
fn a_session_writes_one_file_named_by_the_time_it_was_made() {
    let dir = temp();
    let mut one = store(dir.path());
    let from = now_ms();
    for id in ["a-1", "a-2", "a-3"] {
        one.append(run(id)).unwrap();
    }
    let to = now_ms();
    let files = bytes(dir.path());
    assert_eq!(files.len(), 1);
    let path = files.keys().next().unwrap();
    let name = path.file_name().unwrap().to_string_lossy();
    assert!(name.starts_with("sung-20") && name.ends_with(".jsonl"));
    assert!((from..=to).contains(&made(path)), "{name}");

    // Sessions side by side, as the app and voxxad: each has its own file, also those made in the
    // same millisecond.
    let ready = Barrier::new(32);
    let session = |n: usize| {
        let (mut store, run) = (store(dir.path()), run(&format!("b-{n}")));
        ready.wait();
        store.append(run).unwrap();
    };
    thread::scope(|all| {
        for n in 0..32 {
            all.spawn(move || session(n));
        }
    });
    assert_eq!(bytes(dir.path()).len(), 33);
    assert_eq!(all(dir.path()).0.len(), 35);
}

#[test]
fn a_line_that_cannot_be_read_costs_only_itself() {
    let dir = temp();
    let (one, two) = (line(&run("a-1")), line(&run("a-2")));
    let no_such_slide = line(&run("a-3")).replace("\"slide\":2", "\"slide\":3");
    let text = [
        one.as_bytes(),
        b"{\"v\":1,\"id\":\n",
        b"{\"v\":1,\"id\":\"\xff\"}\n",
        no_such_slide.as_bytes(),
        two.as_bytes(),
        // The PC lost its power here.
        &one.as_bytes()[..one.len() / 2],
    ]
    .concat();
    let name = "sung-2027-01-03-1000.jsonl";
    fs::write(dir.path().join(name), &text).unwrap();
    // A folder with a file's name cannot be read either, and stops nothing.
    fs::create_dir(dir.path().join("sung-2027-01-03-1001.jsonl")).unwrap();
    let (runs, skipped) = all(dir.path());
    assert_eq!(runs, [run("a-1"), run("a-2")]);
    // Said by file and line, never by a word.
    let line = |made, n| format!("sung-2027-01-03-{made}.jsonl, line {n}");
    let want = [(1000, 2), (1000, 3), (1000, 4), (1000, 6), (1001, 1)];
    assert_eq!(skipped, want.map(|(made, n)| line(made, n)));
    assert_eq!(fs::read(dir.path().join(name)).unwrap(), text);
}

/// The disk drops out while the folder is listed. What came before that counts, and the reading knows
/// that it was not all: else half a folder looks like a smaller memory.
#[test]
fn a_listing_that_breaks_off_is_not_the_whole_folder() {
    let files = |files: Vec<io::Result<u32>>| listed(Ok(files.into_iter()));
    let error = || io::Error::from(io::ErrorKind::TimedOut);
    assert_eq!(files(vec![Ok(1), Ok(2)]), (vec![1, 2], true));
    assert_eq!(files(vec![Ok(1), Err(error())]), (vec![1], false));
    // Before the first song there is no folder, and that is an empty memory.
    let none = |kind: io::ErrorKind| listed(Err::<iter::Empty<io::Result<u32>>, _>(kind.into()));
    assert_eq!(none(io::ErrorKind::NotFound), (vec![], true));
    assert_eq!(none(io::ErrorKind::PermissionDenied), (vec![], false));
}

#[test]
fn after_a_failed_write_the_next_line_goes_to_a_new_file() {
    let dir = temp();
    let mut store = store(dir.path());
    store.append(run("a-1")).unwrap();
    // The disk is full in the middle of the second line.
    let old = bytes(dir.path()).into_keys().next().unwrap();
    let mut file = fs::OpenOptions::new().append(true).open(&old).unwrap();
    let half = line(&run("a-2"));
    file.write_all(&half.as_bytes()[..half.len() / 2]).unwrap();
    drop(file);
    let writable = fs::metadata(&old).unwrap().permissions();
    let mut full = writable.clone();
    full.set_readonly(true);
    fs::set_permissions(&old, full).unwrap();
    assert!(store.append(run("a-2")).is_err());
    fs::set_permissions(&old, writable).unwrap();
    let before = bytes(dir.path());

    // The next song: both runs are written, and the half line hurts neither.
    store.append(run("a-3")).unwrap();
    let after = bytes(dir.path());
    assert_eq!((before.len(), after.len()), (1, 2));
    assert_eq!(after[&old], before[&old]);
    let new = after.keys().find(|path| **path != old).unwrap();
    assert!(
        made(new) > made(&old),
        "a later line stands in a later file"
    );
    let (runs, skipped) = all(dir.path());
    assert_eq!(runs, [run("a-1"), run("a-2"), run("a-3")]);
    assert_eq!(skipped.len(), 1, "{skipped:?}");
}

#[test]
fn a_run_that_cannot_be_written_waits_for_the_next_try() {
    let dir = temp();
    let folder = dir.path().join("practice");
    // Something else has the folder's name.
    fs::write(&folder, "x").unwrap();
    let mut store = store(&folder);
    assert!(store.append(run("a-1")).is_err());
    let said = store.append(run("a-2")).unwrap_err().to_string();
    assert!(!run("a-1").slides.iter().any(|slide| said.contains(slide)));
    assert!(store.save().is_err());
    // It is not an empty memory: that would say every song is new.
    assert_eq!(all(&folder), (vec![], vec![folder.display().to_string()]));
    fs::remove_file(&folder).unwrap();
    // The end of the session.
    store.save().unwrap();
    assert_eq!(all(&folder).0, [run("a-1"), run("a-2")]);
    // Written once: another try has nothing to do.
    let before = bytes(&folder);
    store.save().unwrap();
    assert_eq!(bytes(&folder), before);
}

#[test]
fn a_run_counts_once_and_its_longest_line_wins() {
    let dir = temp();
    let write = |name: &str, runs: &[&Run]| {
        let text: String = runs.iter().map(|run| line(run)).collect();
        fs::write(dir.path().join(name), text).unwrap();
    };
    let (short, long) = (run("a-1"), longer(&run("a-1")));
    let (b, c) = (run("b-1"), run("c-1"));
    // Two PCs in one folder.
    write("sung-2027-01-03-1000.jsonl", &[&short, &b, &long]);
    write("sung-2027-01-03-999.jsonl", &[&c]);
    let want = vec![long.clone(), b.clone(), c.clone()];
    assert_eq!(all(dir.path()), (want.clone(), vec![]));
    // The same files again beside them, and a copy made before the song went on: a copy is the
    // beginning of its file, so the longer one has the last word, whatever the names are.
    write("sung-2027-01-03-1000 (2).jsonl", &[&short, &b]);
    write("sung-2027-01-03-1000_old.jsonl", &[&short]);
    write("sung-2027-01-03-999 (2).jsonl", &[&c]);
    assert_eq!(all(dir.path()), (want, vec![]));
    // After a failed write the longer line stands in a later file.
    write("sung-2027-01-03-1000.jsonl", &[&short]);
    write("sung-2027-01-03-1001.jsonl", &[&long]);
    assert_eq!(all(dir.path()).0[0], long);
}

/// A live session and its log give a song one `id`. If the log lacks the end of the song, its line is
/// the younger one and the shorter one: the run that was heard longer counts.
#[test]
fn a_younger_line_that_was_heard_less_long_hides_nothing() {
    let dir = temp();
    let write = |made: u64, run: &Run| {
        let name = format!("sung-2027-01-03-{made}.jsonl");
        fs::write(dir.path().join(name), line(run)).unwrap();
    };
    let long = run("a-1");
    let mut short = long.clone();
    short.sung.truncate(2);
    for (first, second) in [(&long, &short), (&short, &long)] {
        write(1_000, first);
        write(1_001, second);
        assert_eq!(all(dir.path()), (vec![long.clone()], vec![]));
    }
    // Heard equally long, as when a later voxxa learns the same log again: the younger one.
    let mut better = long.clone();
    better.sung.remove(1);
    write(1_000, &long);
    write(1_001, &better);
    assert_eq!(all(dir.path()).0, [better]);
}

#[test]
fn a_line_of_a_later_voxxa_is_skipped_and_kept() {
    let dir = temp();
    let later = Run { v: 2, ..run("a-1") };
    let path = dir.path().join("sung-2027-01-03-1000.jsonl");
    let text = line(&later) + "{\"v\":2,\"other\":1}\n" + &line(&run("a-2"));
    fs::write(&path, &text).unwrap();
    let (runs, skipped) = all(dir.path());
    assert_eq!(runs, [run("a-2")]);
    assert_eq!(skipped.len(), 2);
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
}

#[test]
fn a_replay_reads_only_the_files_made_before_its_log() {
    let dir = temp();
    for (made, id) in [(999, "a-1"), (1_000, "a-2"), (1_001, "a-3")] {
        let name = format!("sung-2027-01-03-{made}.jsonl");
        fs::write(dir.path().join(name), line(&run(id))).unwrap();
    }
    // The kit's and a name without a time are none of the memory's.
    let name = "0011223344556677.json";
    fs::write(dir.path().join(name), "{}").unwrap();
    fs::write(dir.path().join("sung-notes.jsonl"), line(&run("a-4"))).unwrap();
    let ids = |before| {
        let (runs, skipped) = read(dir.path(), before);
        assert_eq!(skipped, Vec::<String>::new());
        Vec::from_iter(runs.into_iter().map(|run| run.id))
    };
    assert_eq!(ids(Some(1_000)), ["a-1"]);
    assert_eq!(ids(Some(1_001)), ["a-1", "a-2"]);
    assert_eq!(ids(None), ["a-1", "a-2", "a-3"]);
}

#[test]
fn the_folder_is_the_church_folder_of_this_pc() {
    let dir = temp();
    let (local, roaming) = (dir.path().join("local"), dir.path().join("roaming"));
    let default = local.join("voxxa-church").join("practice");
    assert_eq!(folder(&local, &roaming), Ok(default.clone()));

    let church = dir.path().join("Kirche Süd");
    fs::create_dir_all(&church).unwrap();
    fs::create_dir_all(roaming.join("voxxa")).unwrap();
    let say = |text: String| fs::write(roaming.join("voxxa").join("church.json"), text).unwrap();
    let named = |root: &Path| serde_json::json!({ "church_root": root }).to_string();
    say(named(&church));
    assert_eq!(folder(&local, &roaming), Ok(church.join("practice")));
    // As Windows' own editor and PowerShell may save it.
    say(format!("\u{feff}{}\r\n", named(&church)));
    assert_eq!(folder(&local, &roaming), Ok(church.join("practice")));

    // It names no folder of this PC. The default folder would be a second memory, in which every
    // song is new, so this is an error; it quotes nothing.
    let gone = dir.path().join("gone");
    for text in [
        named(&gone),
        // It is there, but another program that asks may stand somewhere else.
        named(Path::new("src")),
        "{}".into(),
        "{ \"church_root\": ".into(),
        String::new(),
    ] {
        say(text);
        let said = folder(&local, &roaming).unwrap_err();
        assert!(said.starts_with("church.json: "), "{said}");
        assert!(!said.contains("gone") && !said.contains("src"), "{said}");
    }
    assert!(!gone.exists() && !local.exists(), "asking makes nothing");
}

#[test]
fn one_place_decides_the_folder() {
    // The app, voxxad and voxxa-eval ask `practice::store`: no other file knows a church folder.
    fn files(dir: &Path, all: &mut Vec<PathBuf>) {
        for path in fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
            match path.is_dir() {
                true => files(&path, all),
                false => all.push(path),
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = Vec::new();
    files(&src, &mut all);
    let knows = |path: &PathBuf| {
        let text = String::from_utf8_lossy(&fs::read(path).unwrap()).into_owned();
        text.contains("voxxa-church") || text.contains("church.json")
    };
    all.retain(knows);
    assert_eq!(all, [src.join("practice").join("store.rs")]);
}

#[test]
fn no_file_that_was_there_changes() {
    let dir = temp();
    let half = line(&run("a-9"));
    for (name, text) in [
        ("sung-2020-01-05-1000.jsonl", line(&run("a-1"))),
        ("sung-2020-01-05-1000 (2).jsonl", line(&longer(&run("a-1")))),
        // Torn, damaged, empty, of a later voxxa.
        ("sung-2020-01-12-2000.jsonl", half[..half.len() / 2].into()),
        ("sung-2020-01-19-3000.jsonl", "x\r\n\r\n\0\0".into()),
        ("sung-2020-01-26-4000.jsonl", String::new()),
        ("sung-2020-02-02-5000.jsonl", "{\"v\":2}\n".into()),
        ("0011223344556677.json", "{}".into()),
        ("notes.txt", "x".into()),
    ] {
        fs::write(dir.path().join(name), text).unwrap();
    }
    let before = bytes(dir.path());
    all(dir.path());
    for session in ["b", "c"] {
        let mut store = store(dir.path());
        for n in 1..4 {
            let run = run(&format!("{session}-{n}"));
            store.append(run.clone()).unwrap();
            store.append(longer(&run)).unwrap();
        }
        store.save().unwrap();
        all(dir.path());
    }
    let after = bytes(dir.path());
    assert_eq!(after.len(), before.len() + 2);
    for (path, text) in before {
        assert_eq!(after.get(&path), Some(&text), "{}", path.display());
    }
}

#[test]
fn the_14_day_sweep_leaves_the_memory_and_the_sets() {
    let dir = temp();
    let folder = dir.path();
    store(folder).append(run("a-1")).unwrap();
    let mut set = BuiltSet::plain(Vec::new());
    set.built_at = "2020-01-05T10:00:00Z".into();
    write_set(&set, folder).unwrap();
    fs::write(folder.join("sung-2020-01-05-1000.jsonl"), "{}\n").unwrap();
    let before = bytes(folder);
    assert_eq!(before.len(), 3);
    let far = Date::from_calendar_date(2099, time::Month::January, 1).unwrap();
    for path in before.keys() {
        let name = path.file_name().unwrap().to_string_lossy();
        assert!(!expired(&name, far), "{name}");
    }
    // The sweep itself, in the same folder: it takes the old log and nothing else.
    let log = folder.join("session-20200105-1000.jsonl");
    fs::write(&log, "x").unwrap();
    let session = Session::open(Some(folder), UtcOffset::UTC, Instant::now(), true).unwrap();
    assert!(!log.exists());
    let mut after = bytes(folder);
    after.remove(&session.path);
    assert_eq!(after, before);
}
