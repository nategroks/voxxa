//! The set source against the in-process FreeShow stub: the re-slice of
//! the loaded order from FreeShow's flattened layouts, the sections from the groups,
//! the set file's round trip, the readiness check's three counts, and the words
//! staying out of the log. Nothing here can reach a real install.

use serde_json::Value;
use std::path::PathBuf;
use tokio::sync::Mutex;
use voxxa_lib::evidence::SectionKind;
use voxxa_lib::gate::Following;
use voxxa_lib::setsource::{
    at_songs, check, check_slot, may_refresh, parse, read_set, rebuild_for, rebuild_into,
    sections_of, to_json, today_set, write_set, BuiltSet, SetCheck, ShowSlide, Slot, MAX_LINES,
};
use voxxa_lib::{
    init_logger, make_controller, recent_log, Action, Conductor, PresentationController,
    PresenterConfig, PresenterKind, Setlist, SmartConfig, Song,
};

#[allow(dead_code)]
#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, LAYOUT_B, LAYOUT_C, SENTINEL, SHOW_A, SHOW_B, SHOW_C, STAMP};

const PASSWORD: &str = "stub-password";
const SETLIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../setlist.example.json");

/// The example setlist (its titles are the stub's show names), 4 + 4 + 5 slides.
fn songs() -> Vec<Song> {
    let setlist: Setlist =
        serde_json::from_str(&std::fs::read_to_string(SETLIST).unwrap()).unwrap();
    setlist.setlist
}

/// The example plus a title FreeShow has no show for and one two shows carry.
fn songs_with_strays() -> Vec<Song> {
    let mut songs = songs();
    let mut stray = songs[0].clone();
    stray.title = "Not In FreeShow".into();
    let mut ambiguous = songs[2].clone();
    ambiguous.title = "Song C".into();
    songs.push(stray);
    songs.push(ambiguous);
    songs
}

/// The slides app as voxxa keeps it: the check asks for it song by song.
type Presenter = Mutex<Box<dyn PresentationController>>;

async fn connected(stub: &Stub) -> Presenter {
    let mut d = make_controller(PresenterKind::FreeShow);
    let cfg = PresenterConfig {
        host: Some(stub.host()),
        port: Some(stub.port()),
        password: Some(PASSWORD.into()),
        ..Default::default()
    };
    d.connect(cfg).await.unwrap();
    Mutex::new(d)
}

/// `songs` as a load or Refresh puts them in, with none known from before.
async fn refresh(d: &dyn PresentationController, songs: Vec<Song>) -> BuiltSet {
    rebuild_for(d, &std::sync::Mutex::new(None), songs, None).await
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("voxxa-setsource-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn kinds(song: &Song) -> Vec<(SectionKind, Vec<usize>)> {
    (song.sections.iter())
        .map(|s| (s.kind, s.slides.clone()))
        .collect()
}

#[tokio::test]
async fn the_set_is_resliced_from_freeshows_slides() {
    // One voxxa slide per entry of the flattened active layout, the
    // children in their places, the sections from the groups, `app` per song; a
    // title with no show, or two, keeps its slides with `app: None`; the ids run
    // on across songs; the conductor takes the result.
    init_logger();
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("reslice");
    let set = rebuild_into(d.lock().await.as_ref(), songs_with_strays(), Some(&dir)).await;
    assert_eq!(set.songs.len(), 5);
    let b = &set.songs[1];
    assert_eq!(b.title, "Song B");
    assert_eq!(b.slides.len(), 4);
    assert_eq!(
        b.slides[1].text.lines().next(),
        Some("Aqi iji, xuj uza ove zurema lakoves amepej nudodo ziz dakakama"),
        "the child slide's text sits where FreeShow counts it"
    );
    assert_eq!(
        kinds(b),
        [
            (SectionKind::Verse, vec![0, 1]),
            (SectionKind::Verse, vec![2, 3])
        ]
    );
    let app = set.apps[1].as_ref().unwrap();
    assert_eq!(
        (app.show_id.as_str(), app.layout_id.as_str()),
        (SHOW_B, LAYOUT_B)
    );
    assert_eq!(
        (app.slide_count, app.formatted.as_deref()),
        (4, Some(STAMP))
    );
    assert_eq!(app.fingerprint.len(), 64);
    let c = &set.songs[2];
    assert_eq!(c.slides.len(), 5);
    assert_eq!(
        kinds(c),
        [
            (SectionKind::Verse, vec![0, 1]),
            (SectionKind::Chorus, vec![2]),
            (SectionKind::Verse, vec![3]),
            (SectionKind::Chorus, vec![4]),
        ],
        "a refrain is a chorus; two runs of the same group are two sections"
    );
    let c_app = set.apps[2].as_ref().unwrap();
    assert_eq!(
        (c_app.layout_id.as_str(), c_app.formatted.as_deref()),
        (LAYOUT_C, None)
    );
    // The strays keep the slides they came with.
    assert_eq!(set.songs[3].slides.len(), 4);
    assert_eq!(set.songs[4].slides.len(), 5);
    assert_eq!(set.songs[3].slides[0].text, songs()[0].slides[0].text);
    assert!(set.apps[3].is_none() && set.apps[4].is_none());
    // Slide ids run on across songs, as every importer numbers them.
    let ids: Vec<usize> = (set.songs.iter().flat_map(|s| &s.slides))
        .map(|s| s.id)
        .collect();
    assert_eq!(ids, (0..22).collect::<Vec<_>>());
    assert_eq!(set.fnv1a.len(), 16);
    assert!(set.built_at.len() >= 19, "{}", set.built_at);
    let file = set.file.as_deref().unwrap();
    assert!(file.ends_with(&format!("-{}.json", set.fnv1a)), "{file}");
    assert!(dir.join(file).is_file());
    // Every song in the order was asked of FreeShow once, by title.
    let gets = stub.actions().iter().filter(|a| *a == "get_show").count();
    assert_eq!(gets, 3, "the two strays send nothing");
    // The conductor takes the re-sliced set (its checker accepts the sections).
    voxxa_lib::listen::check_setlist(&set.songs).unwrap();
    let conductor = Conductor::new(set.songs.clone(), SmartConfig::default());
    assert_eq!(conductor.total_slides(), 22);
    // Counts and a file name in the log; no line of a song, no title, no sentinel, no id.
    let log = recent_log().join("\n");
    assert!(log.contains("[SETSOURCE] set rebuilt from FreeShow: 3 of 5 songs, 22 slides"));
    assert!(log.contains(file), "the file name may be logged");
    for line in set
        .songs
        .iter()
        .flat_map(|s| &s.slides)
        .flat_map(|s| s.text.lines())
    {
        assert!(
            !log.contains(line),
            "a slide line in the log: {}",
            line.len()
        );
    }
    for song in &set.songs {
        assert!(!log.contains(&song.title), "a title in the log");
    }
    assert!(!log.contains(SENTINEL) && !log.contains(SHOW_B) && !log.contains(STAMP));
    // Another presenter: the set as loaded, every app None, no file.
    let keys = make_controller(PresenterKind::Keystroke);
    let plain = rebuild_into(keys.as_ref(), songs(), Some(&dir)).await;
    assert_eq!(plain.songs.len(), 3);
    assert_eq!(plain.songs[1].slides.len(), 4);
    assert!(plain.apps.iter().all(Option::is_none) && plain.file.is_none());
    assert_eq!(
        plain,
        BuiltSet {
            built_at: plain.built_at.clone(),
            ..BuiltSet::plain(songs())
        }
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_set_file_round_trips() {
    // `{v, built_at, presenter, songs: [{title, app, slides:
    // [{app_index, text}], sections}]}` under `<date>-<fnv1a>.json`; read back, the
    // songs, their apps and the fingerprint are the ones written.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let set = rebuild_into(d.lock().await.as_ref(), songs_with_strays(), None).await;
    assert!(set.file.is_none(), "no folder, no file");
    let dir = temp_dir("roundtrip");
    let path = write_set(&set, &dir).unwrap();
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(name, format!("{}-{}.json", &set.built_at[..10], set.fnv1a));
    assert_eq!(&name[4..5], "-", "{name}");
    let json: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["v"], 1);
    assert_eq!(json["presenter"], "freeshow");
    assert_eq!(json["built_at"], set.built_at.as_str());
    assert_eq!(json["songs"].as_array().unwrap().len(), 5);
    assert_eq!(json["songs"][1]["app"]["show_id"], SHOW_B);
    assert_eq!(json["songs"][1]["app"]["slide_count"], 4);
    assert_eq!(json["songs"][1]["app"]["formatted"], STAMP);
    assert_eq!(json["songs"][1]["slides"][1]["app_index"], 1);
    assert_eq!(
        json["songs"][1]["slides"][1]["text"],
        set.songs[1].slides[1].text.as_str()
    );
    assert_eq!(json["songs"][2]["sections"][1]["kind"], "chorus");
    assert_eq!(
        json["songs"][2]["sections"][1]["slides"],
        serde_json::json!([2])
    );
    assert!(json["songs"][3]["app"].is_null());
    assert_eq!(json, to_json(&set));
    let back = read_set(&path).unwrap();
    assert_eq!(back.songs, set.songs);
    assert_eq!(back.apps, set.apps);
    assert_eq!(
        (back.fnv1a, back.built_at),
        (set.fnv1a.clone(), set.built_at.clone())
    );
    assert_eq!(back.file.as_deref(), Some(name.as_str()));
    // A later build of the same set writes the same name; a changed set another.
    let same = write_set(&set, &dir).unwrap();
    assert_eq!(same, path);
    let mut other = set.clone();
    other.songs[0].slides[0].text.push_str("\nAnd more.");
    other.fnv1a = BuiltSet::plain(other.songs.clone()).fnv1a;
    assert_ne!(write_set(&other, &dir).unwrap(), path);
    assert!(read_set(&dir.join("missing.json")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// The set file and its reader take a slide of any length: how many lines a slide has is
/// the check's note, never a reason to refuse or to change a set.
#[tokio::test]
async fn the_set_file_takes_slides_of_any_length() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    // The stub's third song holds a 4-line slide; every line of it reaches the set.
    let built = rebuild_into(d.lock().await.as_ref(), songs(), None).await;
    let lines =
        |s: &Song| -> Vec<usize> { (s.slides.iter()).map(|x| x.text.lines().count()).collect() };
    assert_eq!(lines(&built.songs[2]).iter().max(), Some(&4));
    // One slide each of 1, 3, 4, 9 and 30 lines, made up.
    let mut song = songs()[0].clone();
    song.sections.clear();
    song.slides.truncate(1);
    let slide = song.slides[0].clone();
    song.slides = ([1, 3, 4, 9, 30].iter().enumerate())
        .map(|(id, &n)| {
            let mut s = slide.clone();
            s.id = id;
            s.text = vec!["alpha bravo"; n].join("\n");
            s
        })
        .collect();
    let dir = temp_dir("anylength");
    for set in [built, BuiltSet::plain(vec![song])] {
        let _ = std::fs::remove_dir_all(&dir);
        let path = write_set(&set, &dir).unwrap();
        assert_eq!(read_set(&path).unwrap().songs, set.songs);
        let today = today_set(&dir, &set.built_at[..10]).expect("the launch reads it");
        assert_eq!(today.songs, set.songs);
        let conductor = Conductor::new(set.songs.clone(), SmartConfig::default());
        assert_eq!(
            conductor.total_slides(),
            set.songs.iter().map(|s| s.slides.len()).sum::<usize>()
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_set_check_counts_missing_changed_and_long() {
    // At check time every song is asked again; a missing or
    // ambiguous show, a fingerprint that differs from the set's, and a slide over 3
    // lines are counted, a missing one by its place; `None` unless FreeShow is the connected presenter.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let set = rebuild_into(d.lock().await.as_ref(), songs_with_strays(), None).await;
    let c = check(&d, &set).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: vec![3, 4],
            changed: 0,
            long: 1,
            ..SetCheck::default()
        },
        "the places of the two songs without a show, and the 4-line slide of the second song"
    );
    assert_eq!(MAX_LINES, 3);
    // FreeShow edited a show after the build: its fingerprint differs.
    stub.state.lock().unwrap().extra_line = Some(SHOW_B.into());
    let c = check(&d, &set).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: vec![3, 4],
            changed: 1,
            long: 1,
            ..SetCheck::default()
        }
    );
    // The edited show was a 2-line slide; one more line keeps it at 3, not long.
    stub.state.lock().unwrap().extra_line = Some(SHOW_C.into());
    let c = check(&d, &set).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: vec![3, 4],
            changed: 1,
            long: 1,
            ..SetCheck::default()
        }
    );
    stub.state.lock().unwrap().extra_line = None;
    // A set built with no FreeShow: every song it now finds reads as changed.
    let plain = BuiltSet::plain(songs());
    let c = check(&d, &plain).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: vec![],
            changed: 3,
            long: 1,
            ..SetCheck::default()
        }
    );
    // Not FreeShow: no check.
    let keys = Mutex::new(make_controller(PresenterKind::Keystroke));
    assert_eq!(check(&keys, &set).await, None);
    let unconnected = Mutex::new(make_controller(PresenterKind::FreeShow));
    assert_eq!(check(&unconnected, &set).await, None);
}

#[test]
fn sections_follow_the_groups_first_word() {
    // Runs of equal group, the kind by the first word, case-insensitive;
    // "Pre Chorus" is other; a slide without a group is in no section.
    let groups = [
        Some("Verse 1"),
        Some("Verse 1"),
        Some("Pre Chorus"),
        Some("CHORUS"),
        Some("Refrain"),
        Some("bridge 2"),
        Some("Tag"),
        None,
        Some("Tag"),
        Some("Ending"),
    ];
    let slides: Vec<ShowSlide> = (groups.iter().enumerate())
        .map(|(i, g)| ShowSlide {
            app_index: i as u32,
            group: g.map(String::from),
            text: format!("line {i}"),
            disabled: false,
        })
        .collect();
    let sections: Vec<(SectionKind, Vec<usize>)> = (sections_of(&slides).iter())
        .map(|s| (s.kind, s.slides.clone()))
        .collect();
    assert_eq!(
        sections,
        [
            (SectionKind::Verse, vec![0, 1]),
            (SectionKind::Other, vec![2]),
            (SectionKind::Chorus, vec![3]),
            (SectionKind::Chorus, vec![4]),
            (SectionKind::Bridge, vec![5]),
            (SectionKind::Tag, vec![6]),
            (SectionKind::Tag, vec![8]),
            (SectionKind::Other, vec![9]),
        ]
    );
    assert!(sections_of(&[]).is_empty());
}

/// One slide of a show that has every case: (id, group, the lines of its first text
/// item as `text[]` runs, children, a media item first, a second text box after).
type CaseSlide = (
    &'static str,
    Option<&'static str>,
    &'static [&'static [&'static str]],
    Value,
    bool,
);

/// What voxxa must read, slot by slot: (FreeShow slide id, group, text, disabled). The
/// order is `ref()`'s; a child inherits its parent's group; the first text item's lines are
/// joined with `\n`, an empty line kept where it stands; a slide with no text item is "".
const EVERY_CASE: [(&str, Option<&str>, &str, bool); 13] = [
    ("p1", Some("Chorus"), "p1 one\np1 two", false),
    ("c1a", Some("Chorus"), "c1a one", false),
    ("c1b", Some("Chorus"), "c1b one", true),
    ("p2", Some("Verse"), "p2 one", true),
    ("c2a", Some("Verse"), "c2a one", false),
    ("c2b", Some("Verse"), "c2b one", false),
    ("p3", None, "", false),
    ("p4", Some("Bridge"), "p4 one\n\np4 three\n", false),
    ("p1", Some("Chorus"), "p1 one\np1 two", false),
    ("c1a", Some("Chorus"), "c1a one", false),
    ("c1b", Some("Chorus"), "c1b one", false),
    ("p5", Some("Verse 2"), "p5 one", false),
    ("c5a", Some("Verse 2"), "c5a one", false),
];

/// A show with every case `ref()` handles, in made-up words (never a lyric), in the
/// shapes of `types/Show.ts`: two layouts with the active one not the first; a parent
/// with two children, the second disabled in this entry only; a null entry; a missing
/// parent; a disabled parent whose children are stored half as an array (the bug
/// `shows.ts:416-424` flattens) with a missing child between; a slide with only a media
/// item; a media item before the text item, an empty line inside and at the end, and a
/// second text box; the first parent again; a child with a group of its own.
fn every_case_show() -> Value {
    let line = |runs: &[&str]| {
        let runs: Vec<Value> = (runs.iter())
            .map(|r| serde_json::json!({ "value": r, "style": "" }))
            .collect();
        serde_json::json!({ "align": "", "text": runs })
    };
    let none = Value::Null;
    let table: [CaseSlide; 12] = [
        (
            "p1",
            Some("Chorus"),
            &[&["p1 one"], &["p1 ", "two"]],
            serde_json::json!(["c1a", "c1b"]),
            false,
        ),
        ("c1a", None, &[&["c1a one"]], none.clone(), false),
        ("c1b", None, &[&["c1b one"]], none.clone(), false),
        (
            "p2",
            Some("Verse"),
            &[&["p2 one"]],
            serde_json::json!([["c2a"], "c2x", "c2b"]),
            false,
        ),
        ("c2a", None, &[&["c2a one"]], none.clone(), false),
        ("c2b", None, &[&["c2b one"]], none.clone(), false),
        ("p3", None, &[], none.clone(), true),
        (
            "p4",
            Some("Bridge"),
            &[&["p4 one"], &[], &["p4 three"], &[""]],
            none.clone(),
            true,
        ),
        (
            "p5",
            Some("Verse 2"),
            &[&["p5 one"]],
            serde_json::json!(["c5a"]),
            false,
        ),
        ("c5a", Some("Tag"), &[&["c5a one"]], none.clone(), false),
        (
            "unused",
            Some("Verse"),
            &[&["unused one"]],
            none.clone(),
            false,
        ),
        ("p6", Some("Ending"), &[&["p6 one"]], none, false),
    ];
    let mut slides = serde_json::Map::new();
    for (id, group, lines, children, media) in table {
        let mut items: Vec<Value> = Vec::new();
        if media {
            items.push(serde_json::json!({ "type": "media", "src": "a.png" }));
        }
        if !lines.is_empty() {
            let lines: Vec<Value> = lines.iter().map(|l| line(l)).collect();
            items.push(serde_json::json!({ "style": "", "lines": lines }));
        }
        if id == "p4" {
            items.push(serde_json::json!({ "style": "", "lines": [line(&["p4 second box"])] }));
        }
        let mut slide = serde_json::json!({ "group": group, "settings": {}, "items": items });
        if !children.is_null() {
            slide["children"] = children;
        }
        slides.insert(id.into(), slide);
    }
    serde_json::json!({
        "name": "Song B",
        "settings": { "activeLayout": LAYOUT_B },
        "meta": {},
        "slides": slides,
        "layouts": {
            "a0other": { "name": "Other", "slides": [{ "id": "unused" }, { "id": "p6" }, { "id": "p5" }] },
            LAYOUT_B: { "name": "Default", "slides": [
                { "id": "p1", "children": { "c1b": { "disabled": true } } },
                null,
                { "id": "gone" },
                { "id": "p2", "disabled": true },
                { "id": "p3" },
                { "id": "p4" },
                { "id": "p1" },
                { "id": "p5" },
            ] },
        },
    })
}

/// FreeShow 1.6.7's `ref()` over the active layout (`shows.ts:393-459`, tag `v1.6.7`)
/// once its cache is clean, read line for line: a falsy entry and an entry whose slide is
/// missing add nothing (`:401-412`); a parent, then its children with an array child
/// flattened (`:416-424`), a missing child adding nothing (`:432-446`). The ids in array
/// order: the array `index_select_slide` subscripts once `triggerAction` takes 1 off the
/// wire index (`api.ts:452`, `apiHelper.ts:197-206`). The first `ref()` after a load also
/// splices a missing parent out of the array it walks, so that one call skips the entry
/// after it; the cache is clean from then on.
fn freeshow_ref(show: &Value) -> Vec<String> {
    let slide = |id: &Value| (id.as_str().map(|id| &show["slides"][id])).filter(|s| !s.is_null());
    let layout = show["settings"]["activeLayout"].as_str().unwrap();
    let mut ids = Vec::new();
    for entry in show["layouts"][layout]["slides"].as_array().unwrap() {
        if entry.is_null() || *entry == Value::Bool(false) {
            continue;
        }
        let Some(parent) = slide(&entry["id"]) else {
            continue;
        };
        ids.push(entry["id"].as_str().unwrap().to_string());
        let mut children: Vec<Value> = Vec::new();
        for c in parent["children"].as_array().into_iter().flatten() {
            match c {
                Value::Array(a) => children.extend(a.iter().cloned()),
                c => children.push(c.clone()),
            }
        }
        for c in children.iter().filter(|c| slide(c).is_some()) {
            ids.push(c.as_str().unwrap().to_string());
        }
    }
    ids
}

#[tokio::test]
async fn the_order_is_freeshows_ref_and_each_index_lands_on_its_slide() {
    // The parser's `app_index` order is `ref()`'s for every case
    // it handles, the text and the flags are the slide's, and voxxa slide k goes out as
    // k + 1 and lands on the FreeShow slide it was read from. An off-by-one here is the
    // wrong words on the screen.
    let show = every_case_show();
    let order = freeshow_ref(&show);
    let ids: Vec<&str> = EVERY_CASE.iter().map(|e| e.0).collect();
    assert_eq!(order, ids, "the port reads `ref()` as FreeShow does");
    let mut st = State::with_password(PASSWORD);
    st.show = Some(show);
    let stub = Stub::start(st);
    let d = connected(&stub).await.into_inner();
    let got = d.show_slides("Song B").await.unwrap().unwrap();
    assert_eq!(
        got.layout_id, LAYOUT_B,
        "the active layout, not the first one"
    );
    let read: Vec<(u32, Option<&str>, &str, bool)> = (got.slides.iter())
        .map(|s| (s.app_index, s.group.as_deref(), s.text.as_str(), s.disabled))
        .collect();
    let want: Vec<(u32, Option<&str>, &str, bool)> = (EVERY_CASE.iter().enumerate())
        .map(|(i, e)| (i as u32, e.1, e.2, e.3))
        .collect();
    assert_eq!(read, want);
    // The same show read twice is the same fingerprint (the readiness row 7 compares them).
    let again = d.show_slides("Song B").await.unwrap().unwrap();
    assert_eq!(again.fingerprint, got.fingerprint);
    // The wire: every slot that is on, in order, through the driver's jump; one that is off is refused.
    assert!(d.select_presentation("Song B", false).await.unwrap());
    for (k, case) in EVERY_CASE.iter().enumerate() {
        assert_eq!(d.goto_slide(k as u32).await.is_err(), case.3, "slot {k}");
    }
    let on = |k: &usize| !EVERY_CASE[*k].3;
    assert!(!(0..order.len()).all(|k| on(&k)), "one of the cases is off");
    let wire: Vec<usize> = (stub.selects().iter().skip(1))
        .map(|b| b["index"].as_u64().unwrap() as usize)
        .collect();
    let slots: Vec<usize> = (0..order.len()).filter(on).collect();
    assert_eq!(
        wire,
        slots.iter().map(|k| k + 1).collect::<Vec<_>>(),
        "1-based on the wire"
    );
    let landed: Vec<&str> = wire.iter().map(|&w| order[w - 1].as_str()).collect();
    assert_eq!(
        landed,
        slots.iter().map(|&k| ids[k]).collect::<Vec<_>>(),
        "each voxxa slide lands on the slide it was read from"
    );
    let past = d.goto_slide(order.len() as u32).await.unwrap_err();
    assert_eq!(past.to_string(), "FreeShow's show has no such slide.");
    assert!(
        !stub.actions().iter().any(|a| a == "get_show_layout"),
        "the count is the array `get_show` gave"
    );
    // The re-slice keeps every slot, the disabled ones too (FreeShow addresses them).
    let set = rebuild_into(d.as_ref(), vec![songs()[1].clone()], None).await;
    let texts: Vec<&str> = set.songs[0]
        .slides
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(texts, EVERY_CASE.iter().map(|e| e.2).collect::<Vec<_>>());
}

/// The mark of each slide of a song.
fn marks(song: &Song) -> Vec<Option<&str>> {
    song.slides.iter().map(|s| s.kind.as_deref()).collect()
}

#[tokio::test]
async fn an_off_slide_keeps_its_number_and_its_mark() {
    // Switched off in FreeShow: the slide stays in the set, in its place and with its words, and the
    // mark goes into the set file and comes back from it.
    let state = State {
        off: vec![(SHOW_C, 0)],
        ..State::with_password(PASSWORD)
    };
    let stub = Stub::start(state);
    let d = connected(&stub).await;
    let dir = temp_dir("off");
    let set = rebuild_into(d.lock().await.as_ref(), songs(), Some(&dir)).await;
    let c = &set.songs[2];
    assert_eq!(marks(c), [Some("off"), None, None, None, Some("off")]);
    let ids: Vec<usize> = c.slides.iter().map(|s| s.id).collect();
    assert_eq!(ids, [8, 9, 10, 11, 12]);
    assert!(c.slides.iter().all(|s| !s.text.is_empty()));
    assert!([0, 1].iter().all(|&i| marks(&set.songs[i]) == [None; 4]));
    let file = dir.join(set.file.as_deref().unwrap());
    assert_eq!(read_set(&file).unwrap().songs, set.songs);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_changed_mark_is_a_changed_set() {
    // Off or on again in FreeShow since the set was built: the check counts the song as changed, and
    // Refresh brings the mark in.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let built = rebuild_into(d.lock().await.as_ref(), songs(), None).await;
    assert_eq!(check(&d, &built).await.unwrap().changed, 0);
    stub.state.lock().unwrap().off = vec![(SHOW_A, 1)];
    assert_eq!(check(&d, &built).await.unwrap().changed, 1);
    let off = refresh(d.lock().await.as_ref(), built.songs.clone()).await;
    assert_eq!(marks(&off.songs[0]), [None, Some("off"), None, None]);
    assert_eq!(check(&d, &off).await.unwrap().changed, 0);
    stub.state.lock().unwrap().off.clear();
    assert_eq!(check(&d, &off).await.unwrap().changed, 1);
    let on = refresh(d.lock().await.as_ref(), off.songs.clone()).await;
    assert_eq!(on.songs, built.songs);
}

#[test]
fn a_set_without_an_off_slide_keeps_the_fingerprint_it_had() {
    // Set files of before hold these: another number would call every song changed. The number was
    // worked out by hand with another SHA-256: `0 US Verse US one RS 1 US US two RS`.
    let slide = |app_index, group: Option<&str>, text: &str| ShowSlide {
        app_index,
        group: group.map(String::from),
        text: text.into(),
        disabled: false,
    };
    let mut slides = [slide(0, Some("Verse"), "one"), slide(1, None, "two")];
    let on = parse::fingerprint(&slides);
    assert_eq!(
        on,
        "6daa2a1ba467f5d9202cd7209c808f03b5df42abdabe0652d049f5ac9aee2fd5"
    );
    slides[1].disabled = true;
    assert_ne!(parse::fingerprint(&slides), on);
}

#[tokio::test]
async fn a_song_with_every_slide_off_is_in_the_set_and_no_word_of_it_starts_it() {
    // Listed, like a song without slides, but not missing: its show is there, so it may not keep
    // voxxa from starting. A word of it starts nothing, nor does a press on it.
    let state = State {
        off: (0..4).map(|i| (SHOW_A, i)).collect(),
        ..State::with_password(PASSWORD)
    };
    let stub = Stub::start(state);
    let d = connected(&stub).await;
    let set = refresh(d.lock().await.as_ref(), songs()).await;
    assert_eq!(marks(&set.songs[0]), [Some("off"); 4]);
    let c = check(&d, &set).await.unwrap();
    assert_eq!((c.missing.as_slice(), c.changed, c.late), (&[][..], 0, 0));
    let mut conductor = Conductor::new(set.songs.clone(), SmartConfig::default());
    let now = std::time::Instant::now();
    for slide in &set.songs[0].slides {
        let went = conductor.on_transcript(&slide.text, now);
        assert!(matches!(went, Action::Noop), "it is not followed");
    }
    assert!(matches!(conductor.jump_to_song(0, now), Action::Noop));
    assert_eq!(conductor.current_song(), None);
}

#[tokio::test]
async fn a_show_added_in_freeshow_after_the_connect_is_found_by_the_check_and_by_refresh() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut titles = songs();
    titles[1].title = "Added Later".into();
    titles[2].title = "Added Too".into();
    let built = rebuild_into(d.lock().await.as_ref(), titles.clone(), None).await;
    let lists = || stub.actions().iter().filter(|a| *a == "get_shows").count();
    let missing = |c: Option<SetCheck>| c.unwrap().missing;
    let before = lists();
    assert_eq!(missing(check(&d, &built).await), [1, 2]);
    assert_eq!(
        lists(),
        before + 1,
        "one look at the list for all that is missing"
    );
    stub.state.lock().unwrap().names = vec![("f6a7b8c9d0e", "Added Later")];
    assert_eq!(missing(check(&d, &built).await), [2], "found");
    stub.state
        .lock()
        .unwrap()
        .names
        .push(("a7b8c9d0e1f", "Added Too"));
    let again = refresh(d.lock().await.as_ref(), titles).await;
    assert!(again.apps.iter().all(Option::is_some), "Refresh");
    let before = lists();
    let agreed = check(&d, &again).await.unwrap();
    assert_eq!((agreed.missing.len(), agreed.changed), (0, 0));
    assert_eq!(lists(), before, "nothing missing, no list");
}

#[tokio::test]
async fn a_show_renamed_after_the_connect_is_found_and_a_list_that_is_not_read_leaves_the_old_one()
{
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    stub.state.lock().unwrap().names = vec![(SHOW_B, "Another Name")];
    // The request for the list fails: the names from before still find their shows.
    stub.state.lock().unwrap().misses = vec!["get_shows"];
    let old = refresh(d.lock().await.as_ref(), songs()).await;
    assert!(stub.state.lock().unwrap().misses.is_empty(), "it was asked");
    assert!(old.apps.iter().all(Option::is_some));
    // The check finds each by those names; the start right after it loses none of them.
    let agreed = check(&d, &old).await.unwrap();
    assert_eq!((agreed.missing.len(), agreed.changed), (0, 0));
    let slot: Slot = std::sync::Mutex::new(Some(old));
    let armed = at_songs(d.lock().await.as_ref(), &slot, None)
        .await
        .unwrap();
    assert!(armed.apps.iter().all(Option::is_some), "as voxxa starts");
    let mut titles = songs();
    titles[1].title = "Another Name".into();
    let built = refresh(d.lock().await.as_ref(), titles).await;
    let shows: Vec<_> = (built.apps.iter().flatten())
        .map(|a| a.show_id.as_str())
        .collect();
    assert_eq!(shows, [SHOW_A, SHOW_B, SHOW_C]);
    // The old name is no show's any more.
    let old = refresh(d.lock().await.as_ref(), songs()).await;
    assert!(old.apps[1].is_none());
}

#[tokio::test]
async fn when_the_check_reads_the_list_again_every_song_is_looked_up_by_the_new_names() {
    // A song that comes before the missing one was found by a name that is gone now: voxxa could not
    // put it up any more, so the check may not count it as found.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut titles = songs();
    titles[2].title = "Added Later".into();
    let built = rebuild_into(d.lock().await.as_ref(), titles, None).await;
    stub.state.lock().unwrap().names =
        vec![(SHOW_B, "Another Name"), ("f6a7b8c9d0e", "Added Later")];
    assert_eq!(check(&d, &built).await.unwrap().missing, [1]);
}

#[tokio::test]
async fn a_song_freeshow_did_not_answer_for_is_not_missing_and_not_green() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let built = rebuild_into(d.lock().await.as_ref(), songs(), None).await;
    let miss = |n: usize| stub.state.lock().unwrap().misses = vec!["get_show"; n];
    // One answer missed: the song is asked for once more. The four-line slide is all there is to say.
    miss(1);
    let c = check(&d, &built).await.unwrap();
    assert_eq!((c.missing.len(), c.worst()), (0, Some((8, 1))));
    // Missed again: a line of its own, before the changed songs and after the missing ones.
    miss(2);
    stub.state.lock().unwrap().extra_line = Some(SHOW_B.into());
    let c = check(&d, &built).await.unwrap();
    assert_eq!((c.missing.len(), c.worst()), (0, Some((9, 1))));
    let mut titles = songs();
    titles[2].title = "Not In FreeShow".into();
    let built = rebuild_into(d.lock().await.as_ref(), titles, None).await;
    miss(2);
    let c = check(&d, &built).await.unwrap();
    assert_eq!((c.missing.as_slice(), c.worst()), (&[2][..], Some((6, 1))));
}

#[tokio::test]
async fn a_show_without_words_counts_as_one_that_is_not_there() {
    // No slide yet; a slide with a picture and an empty line; and no show behind the id any more.
    let show = |slides: Value| {
        serde_json::json!({ "settings": { "activeLayout": "l" }, "layouts": { "l": { "slides": slides } },
            "slides": { "p": { "group": "Verse", "items": [{ "type": "media", "src": "a.png" },
                { "lines": [{ "text": [{ "value": " " }] }] }] } } })
    };
    let picture = serde_json::json!([{ "id": "p" }]);
    for empty in [show(serde_json::json!([])), show(picture), Value::Null] {
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = connected(&stub).await;
        let built = rebuild_into(d.lock().await.as_ref(), songs(), None).await;
        stub.state.lock().unwrap().show = Some(empty);
        let none = |c: Option<SetCheck>| {
            let c = c.unwrap();
            (c.changed, c.worst()) == (0, Some((6, 3)))
        };
        assert!(none(check(&d, &built).await));
        // Refresh cannot mend that, so afterwards the check may not ask for it. The words stay.
        let again = refresh(d.lock().await.as_ref(), built.songs.clone()).await;
        assert!(again.apps.iter().all(Option::is_none));
        assert_eq!(again.songs, built.songs);
        assert!(none(check(&d, &again).await));
    }
}

#[tokio::test]
async fn a_closed_freeshow_leaves_the_set_and_its_file_alone() {
    // FreeShow closed after connect is the Slides-app row's red,
    // not "I can't find 3 of your songs", and a load or a refresh then writes no set file
    // over the one FreeShow built (the same songs on the same day are the same name).
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("closed");
    // A cleared output is an open FreeShow: the set is built from it (the probe fix).
    stub.state.lock().unwrap().out = None;
    let built = rebuild_into(d.lock().await.as_ref(), songs(), Some(&dir)).await;
    assert!(
        built.apps.iter().all(Option::is_some),
        "built with the output cleared"
    );
    let file = dir.join(built.file.as_deref().unwrap());
    let good = std::fs::read_to_string(&file).unwrap();
    stub.state.lock().unwrap().down = true;
    assert!(!d.lock().await.answers().await);
    let c = check(&d, &built).await.unwrap();
    assert_eq!((c.late, c.missing.len()), (3, 0), "no song counted missing");
    let again = rebuild_into(d.lock().await.as_ref(), built.songs.clone(), Some(&dir)).await;
    assert_eq!(again.file, None, "no set file from a closed FreeShow");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        good,
        "the built file stays"
    );
    assert_eq!(again.songs, built.songs, "the slides stay");
    let gets = stub.actions().iter().filter(|a| *a == "get_show").count();
    assert_eq!(gets, 3, "no get_show sent to a closed FreeShow");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn nothing_is_pulled_or_rebuilt_while_voxxa_follows() {
    // The Run card's Check opens the health page while Songs runs.
    // Then no `get_show` may hold the presenter a slide change waits on, and the
    // Refresh link may not rebuild the conductor under the singer; between services both
    // run, and a closed FreeShow refuses the refresh so the set keeps its `app`s. In Manual
    // both run too: `tests/setsource_manual.rs`.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let built = rebuild_into(d.lock().await.as_ref(), songs(), None).await;
    let slot: Slot = std::sync::Mutex::new(Some(built));
    let gets = || stub.actions().iter().filter(|a| *a == "get_show").count();
    assert_eq!(gets(), 3);
    assert_eq!(check_slot(&d, &slot, Following::On).await, None);
    assert_eq!(
        may_refresh(d.lock().await.as_ref(), Following::On).await,
        Err("Songs is running, so I kept the set as it was.".into())
    );
    assert_eq!(gets(), 3, "nothing asked of FreeShow while voxxa follows");
    let between = check_slot(&d, &slot, Following::Off).await;
    let agreed = SetCheck {
        missing: vec![],
        changed: 0,
        long: 1,
        ..SetCheck::default()
    };
    assert_eq!(between, Some(agreed), "between services the check runs");
    assert_eq!(gets(), 6);
    assert_eq!(
        may_refresh(d.lock().await.as_ref(), Following::Off).await,
        Ok(())
    );
    stub.state.lock().unwrap().down = true;
    assert_eq!(
        may_refresh(d.lock().await.as_ref(), Following::Off).await,
        Err("FreeShow isn't answering, so I kept the set as it was.".into())
    );
    let closed = check_slot(&d, &slot, Following::Off).await;
    assert_eq!(closed.and_then(|c| c.worst()), Some((9, 3)));
    assert_eq!(gets(), 6, "a closed FreeShow is not asked for shows");
    let empty: Slot = std::sync::Mutex::new(None);
    assert_eq!(
        check_slot(&d, &empty, Following::Off).await,
        None,
        "no set, no check"
    );
}

#[tokio::test]
async fn songs_armed_reslices_a_changed_slide_and_keeps_the_set_otherwise() {
    // Songs runs Refresh's rebuild before the microphone opens. A show
    // FreeShow edited since the build is re-sliced and the check then agrees; with no set, another
    // presenter or a closed FreeShow the set stays as loaded (never `plain` over a built set).
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("armed");
    let built = rebuild_into(d.lock().await.as_ref(), songs(), None).await;
    let slot: Slot = std::sync::Mutex::new(Some(built.clone()));
    stub.state.lock().unwrap().extra_line = Some(SHOW_B.into());
    assert_eq!(check(&d, &built).await.unwrap().changed, 1);
    let armed = at_songs(d.lock().await.as_ref(), &slot, Some(&dir))
        .await
        .unwrap();
    assert_ne!(armed.songs[1], built.songs[1], "the edited show re-sliced");
    assert_eq!(
        (&armed.songs[0], &armed.songs[2]),
        (&built.songs[0], &built.songs[2])
    );
    assert_ne!(armed.fnv1a, built.fnv1a);
    assert!(
        armed.file.is_some(),
        "the set file written as Refresh writes it"
    );
    assert_eq!(check(&d, &armed).await.unwrap().changed, 0);
    let keys = make_controller(PresenterKind::Keystroke);
    assert_eq!(at_songs(keys.as_ref(), &slot, None).await, None);
    let empty: Slot = std::sync::Mutex::new(None);
    assert_eq!(at_songs(d.lock().await.as_ref(), &empty, None).await, None);
    stub.state.lock().unwrap().down = true;
    assert_eq!(
        at_songs(d.lock().await.as_ref(), &slot, None).await,
        None,
        "closed: kept"
    );
    assert_eq!(
        slot.lock().unwrap().as_ref(),
        Some(&built),
        "the slot untouched"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn todays_newest_set_file_loads_and_another_days_is_ignored() {
    // At launch the newest `sets/<today>-*.json` is read back; a newer
    // file of another day is not looked at; no file, or one that is not a set, loads nothing.
    let dir = temp_dir("today");
    let at = |set: &BuiltSet, day: &str, age_s: u64| {
        let mut set = set.clone();
        set.built_at = format!("{day}T08:00:00-06:00");
        set.fnv1a = BuiltSet::plain(set.songs.clone()).fnv1a;
        let path = write_set(&set, &dir).unwrap();
        let when = std::time::SystemTime::now() - std::time::Duration::from_secs(age_s);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(when).unwrap();
        (set, path)
    };
    let older = BuiltSet::plain(songs());
    let mut newer = older.clone();
    newer.songs[0].slides[0].text.push_str("\nAnd more.");
    let mut stale = older.clone();
    stale.songs.truncate(1);
    at(&older, "2026-12-06", 120);
    let (newer, newer_path) = at(&newer, "2026-12-06", 60);
    at(&stale, "2026-12-05", 0);
    let got = today_set(&dir, "2026-12-06").unwrap();
    assert_eq!(got.songs, newer.songs, "today's newest");
    assert_eq!(
        got.file.as_deref(),
        newer_path.file_name().and_then(|f| f.to_str())
    );
    assert_eq!(got.songs.len(), 3, "not the other day's newer file");
    assert_eq!(today_set(&dir, "2026-12-07"), None, "no file today");
    std::fs::write(dir.join("2026-12-08-x.json"), "{}").unwrap();
    assert_eq!(today_set(&dir, "2026-12-08"), None, "not a set");
    assert_eq!(today_set(&dir.join("missing"), "2026-12-06"), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn songs_armed_finding_no_show_keeps_the_set_file_it_built() {
    // At Songs: FreeShow answers but none of the set's shows reads
    // (every layout empty here). The set stays as loaded, and its file is not rewritten with
    // `app: null`: the same songs on the same day are the same file name, and the launch load
    // (`today_set`) reads that file back after a restart.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("armed-none");
    let built = rebuild_into(d.lock().await.as_ref(), songs(), Some(&dir)).await;
    let path = dir.join(built.file.clone().unwrap());
    assert!(built.apps.iter().all(Option::is_some));
    let slot: Slot = std::sync::Mutex::new(Some(built.clone()));
    stub.state.lock().unwrap().layout_len = Some(0);
    assert_eq!(
        at_songs(d.lock().await.as_ref(), &slot, Some(&dir)).await,
        None
    );
    let kept = read_set(&path).unwrap();
    assert!(
        kept.apps.iter().all(Option::is_some),
        "the file keeps its apps"
    );
    assert_eq!(kept.songs, built.songs);
    assert_eq!(slot.lock().unwrap().as_ref(), Some(&built));
    let _ = std::fs::remove_dir_all(&dir);
}
