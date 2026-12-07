//! The set source (ADR-038) against the in-process FreeShow stub: the re-slice of
//! the loaded order from FreeShow's flattened layouts, the sections from the groups,
//! the set file's round trip, the readiness check's three counts, and the words
//! staying out of the log. Nothing here can reach a real install.

use serde_json::Value;
use std::path::PathBuf;
use voxxa_lib::evidence::SectionKind;
use voxxa_lib::setsource::{
    at_songs, check, check_slot, may_refresh, read_set, rebuild_into, sections_of, to_json,
    today_set, write_set, BuiltSet, SetCheck, ShowSlide, Slot, MAX_LINES,
};
use voxxa_lib::{
    init_logger, make_controller, recent_log, Conductor, PresentationController, PresenterConfig,
    PresenterKind, Setlist, SmartConfig, Song,
};

#[allow(dead_code)]
#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, LAYOUT_B, LAYOUT_C, SENTINEL, SHOW_B, SHOW_C, STAMP};

const PASSWORD: &str = "stub-password-v17a";
const SETLIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../setlist.example.json");

/// The example setlist (public-domain titles: the stub's show names), 4 + 4 + 5 slides.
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
    ambiguous.title = "It Is Well".into();
    songs.push(stray);
    songs.push(ambiguous);
    songs
}

async fn connected(stub: &Stub) -> Box<dyn PresentationController> {
    let mut d = make_controller(PresenterKind::FreeShow);
    let cfg = PresenterConfig {
        host: Some(stub.host()),
        port: Some(stub.port()),
        password: Some(PASSWORD.into()),
        ..Default::default()
    };
    d.connect(cfg).await.unwrap();
    d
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
    // ADR-038 § 1: one voxxa slide per entry of the flattened active layout, the
    // children in their places, the sections from the groups, `app` per song; a
    // title with no show, or two, keeps its slides with `app: None`; the ids run
    // on across songs; the conductor takes the result.
    init_logger();
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("reslice");
    let set = rebuild_into(d.as_ref(), songs_with_strays(), Some(&dir)).await;
    assert_eq!(set.songs.len(), 5);
    let b = &set.songs[1];
    assert_eq!(b.title, "Be Thou My Vision");
    assert_eq!(b.slides.len(), 4);
    assert_eq!(
        b.slides[1].text.lines().next(),
        Some("Thou my best Thought, by day or by night,"),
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
    assert_eq!(gets, 3, "the two strays send nothing (FA-102)");
    // The conductor takes the re-sliced set (its checker accepts the sections).
    voxxa_lib::listen::check_setlist(&set.songs).unwrap();
    let conductor = Conductor::new(set.songs.clone(), SmartConfig::default());
    assert_eq!(conductor.total_slides(), 22);
    // Counts and a file name in the log; no hymn line, no title, no sentinel, no id.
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
    // ADR-038 § 4 (FA-122): `{v, built_at, presenter, songs: [{title, app, slides:
    // [{app_index, text}], sections}]}` under `<date>-<fnv1a>.json`; read back, the
    // songs, their apps and the fingerprint are the ones written.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let set = rebuild_into(d.as_ref(), songs_with_strays(), None).await;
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

#[tokio::test]
async fn the_set_check_counts_missing_changed_and_long() {
    // ADR-034 § 4 as amended: at check time every song is asked again; a missing or
    // ambiguous show, a fingerprint that differs from the set's, and a slide over 3
    // lines are counted; `None` unless FreeShow is the connected presenter.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let set = rebuild_into(d.as_ref(), songs_with_strays(), None).await;
    let c = check(d.as_ref(), &set).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: 2,
            changed: 0,
            long: 1
        },
        "the 4-line slide of the hymn"
    );
    assert_eq!(MAX_LINES, 3);
    // FreeShow edited a show after the build: its fingerprint differs.
    stub.state.lock().unwrap().extra_line = Some(SHOW_B.into());
    let c = check(d.as_ref(), &set).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: 2,
            changed: 1,
            long: 1
        }
    );
    // The edited show was a 2-line slide; one more line keeps it at 3, not long.
    stub.state.lock().unwrap().extra_line = Some(SHOW_C.into());
    let c = check(d.as_ref(), &set).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: 2,
            changed: 1,
            long: 1
        }
    );
    stub.state.lock().unwrap().extra_line = None;
    // A set built with no FreeShow: every song it now finds reads as changed.
    let plain = BuiltSet::plain(songs());
    let c = check(d.as_ref(), &plain).await.unwrap();
    assert_eq!(
        c,
        SetCheck {
            missing: 0,
            changed: 3,
            long: 1
        }
    );
    // Not FreeShow: no check.
    let keys = make_controller(PresenterKind::Keystroke);
    assert_eq!(check(keys.as_ref(), &set).await, None);
    let unconnected = make_controller(PresenterKind::FreeShow);
    assert_eq!(check(unconnected.as_ref(), &set).await, None);
}

#[test]
fn sections_follow_the_groups_first_word() {
    // ADR-038 § 1: runs of equal group, the kind by the first word, case-insensitive;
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

/// One slide of the review's every-case show: (id, group, the lines of its first text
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
        "name": "Be Thou My Vision",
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
/// after it; the cache is clean from then on (the review record's ticket).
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
    // The V17a review, lens 1: the parser's `app_index` order is `ref()`'s for every case
    // it handles, the text and the flags are the slide's, and voxxa slide k goes out as
    // k + 1 and lands on the FreeShow slide it was read from. An off-by-one here is the
    // wrong words on the screen.
    let show = every_case_show();
    let order = freeshow_ref(&show);
    let ids: Vec<&str> = EVERY_CASE.iter().map(|e| e.0).collect();
    assert_eq!(order, ids, "the port reads `ref()` as the review does");
    let mut st = State::with_password(PASSWORD);
    st.show = Some(show);
    let stub = Stub::start(st);
    let d = connected(&stub).await;
    let got = d.show_slides("Be Thou My Vision").await.unwrap().unwrap();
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
    let again = d.show_slides("Be Thou My Vision").await.unwrap().unwrap();
    assert_eq!(again.fingerprint, got.fingerprint);
    // The wire: every slot, in order, through the driver's jump.
    assert!(d
        .select_presentation("Be Thou My Vision", false)
        .await
        .unwrap());
    for k in 0..order.len() as u32 {
        d.goto_slide(k).await.unwrap();
    }
    let wire: Vec<usize> = (stub.selects().iter().skip(1))
        .map(|b| b["index"].as_u64().unwrap() as usize)
        .collect();
    assert_eq!(
        wire,
        (1..=order.len()).collect::<Vec<_>>(),
        "1-based on the wire"
    );
    let landed: Vec<&str> = wire.iter().map(|&w| order[w - 1].as_str()).collect();
    assert_eq!(
        landed, ids,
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

#[tokio::test]
async fn a_closed_freeshow_leaves_the_set_and_its_file_alone() {
    // The V17a review, lens 3: FreeShow closed after connect is the Slides-app row's red,
    // not "I can't find 3 of your songs", and a load or a refresh then writes no set file
    // over the one FreeShow built (the same songs on the same day are the same name).
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("closed");
    // A cleared output is an open FreeShow: the set is built from it (the probe fix).
    stub.state.lock().unwrap().out = None;
    let built = rebuild_into(d.as_ref(), songs(), Some(&dir)).await;
    assert!(
        built.apps.iter().all(Option::is_some),
        "built with the output cleared"
    );
    let file = dir.join(built.file.as_deref().unwrap());
    let good = std::fs::read_to_string(&file).unwrap();
    stub.state.lock().unwrap().down = true;
    assert!(!d.answers().await);
    assert_eq!(
        check(d.as_ref(), &built).await,
        None,
        "no song counted missing"
    );
    let again = rebuild_into(d.as_ref(), built.songs.clone(), Some(&dir)).await;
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
async fn nothing_is_pulled_or_rebuilt_while_a_session_runs() {
    // The V17a review, lens 3: the Run card's Check opens the health page while Songs runs
    // (V14). Then no `get_show` may hold the presenter a slide change waits on, and the
    // Refresh link may not rebuild the conductor under the singer; between services both
    // run, and a closed FreeShow refuses the refresh so the set keeps its `app`s.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let built = rebuild_into(d.as_ref(), songs(), None).await;
    let slot: Slot = std::sync::Mutex::new(Some(built));
    let gets = || stub.actions().iter().filter(|a| *a == "get_show").count();
    assert_eq!(gets(), 3);
    assert_eq!(check_slot(d.as_ref(), &slot, true).await, None);
    assert_eq!(
        may_refresh(d.as_ref(), true).await,
        Err("Songs is running, so I kept the set as it was.".into())
    );
    assert_eq!(gets(), 3, "nothing asked of FreeShow while a session runs");
    let between = check_slot(d.as_ref(), &slot, false).await;
    let agreed = SetCheck {
        missing: 0,
        changed: 0,
        long: 1,
    };
    assert_eq!(between, Some(agreed), "between services the check runs");
    assert_eq!(gets(), 6);
    assert_eq!(may_refresh(d.as_ref(), false).await, Ok(()));
    stub.state.lock().unwrap().down = true;
    assert_eq!(
        may_refresh(d.as_ref(), false).await,
        Err("FreeShow isn't answering, so I kept the set as it was.".into())
    );
    assert_eq!(check_slot(d.as_ref(), &slot, false).await, None);
    assert_eq!(gets(), 6, "a closed FreeShow is not asked for shows");
    let empty: Slot = std::sync::Mutex::new(None);
    assert_eq!(
        check_slot(d.as_ref(), &empty, false).await,
        None,
        "no set, no check"
    );
}

#[tokio::test]
async fn songs_armed_reslices_a_changed_slide_and_keeps_the_set_otherwise() {
    // V22 (ADR-038 amendment 1): Songs runs Refresh's rebuild before the microphone opens. A show
    // FreeShow edited since the build is re-sliced and the check then agrees; with no set, another
    // presenter or a closed FreeShow the set stays as loaded (never `plain` over a built set: D8).
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("armed");
    let built = rebuild_into(d.as_ref(), songs(), None).await;
    let slot: Slot = std::sync::Mutex::new(Some(built.clone()));
    stub.state.lock().unwrap().extra_line = Some(SHOW_B.into());
    assert_eq!(check(d.as_ref(), &built).await.unwrap().changed, 1);
    let armed = at_songs(d.as_ref(), &slot, Some(&dir)).await.unwrap();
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
    assert_eq!(check(d.as_ref(), &armed).await.unwrap().changed, 0);
    let keys = make_controller(PresenterKind::Keystroke);
    assert_eq!(at_songs(keys.as_ref(), &slot, None).await, None);
    let empty: Slot = std::sync::Mutex::new(None);
    assert_eq!(at_songs(d.as_ref(), &empty, None).await, None);
    stub.state.lock().unwrap().down = true;
    assert_eq!(
        at_songs(d.as_ref(), &slot, None).await,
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
    // V22 (ADR-038 amendment 1): at launch the newest `sets/<today>-*.json` is read back; a newer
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
    // The V22 review (ADR-038 D8 at Songs): FreeShow answers but none of the set's shows reads
    // (every layout empty here). The set stays as loaded, and its file is not rewritten with
    // `app: null`: the same songs on the same day are the same file name, and the launch load
    // (`today_set`) reads that file back after a restart.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("armed-none");
    let built = rebuild_into(d.as_ref(), songs(), Some(&dir)).await;
    let path = dir.join(built.file.clone().unwrap());
    assert!(built.apps.iter().all(Option::is_some));
    let slot: Slot = std::sync::Mutex::new(Some(built.clone()));
    stub.state.lock().unwrap().layout_len = Some(0);
    assert_eq!(at_songs(d.as_ref(), &slot, Some(&dir)).await, None);
    let kept = read_set(&path).unwrap();
    assert!(
        kept.apps.iter().all(Option::is_some),
        "the file keeps its apps"
    );
    assert_eq!(kept.songs, built.songs);
    assert_eq!(slot.lock().unwrap().as_ref(), Some(&built));
    let _ = std::fs::remove_dir_all(&dir);
}
