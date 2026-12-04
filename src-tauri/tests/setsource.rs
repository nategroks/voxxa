//! The set source (ADR-038) against the in-process FreeShow stub: the re-slice of
//! the loaded order from FreeShow's flattened layouts, the sections from the groups,
//! the set file's round trip, the readiness check's three counts, and the words
//! staying out of the log. Nothing here can reach a real install.

use serde_json::Value;
use std::path::PathBuf;
use voxxa_lib::evidence::SectionKind;
use voxxa_lib::setsource::{
    check, read_set, rebuild_into, sections_of, to_json, write_set, BuiltSet, SetCheck, ShowSlide,
    MAX_LINES,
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
