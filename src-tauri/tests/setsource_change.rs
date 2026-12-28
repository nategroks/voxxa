//! Changing the songs on the set source's parts, against the in-process FreeShow stub: the set put in
//! last is the one a restart brings back, with FreeShow or without. Made-up words only.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use voxxa_lib::setsource::{
    at_songs, edit_on, install_on, keep, read_set, rebuild_for, rebuild_into, to_json, today_set,
    BuiltSet, Slot,
};
use voxxa_lib::{
    make_controller, Action, Conductor, PresentationController, PresenterConfig, PresenterKind,
    Sent, Slide, SmartConfig, Song,
};

#[allow(dead_code)]
#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, SHOW_A};

const PASSWORD: &str = "stub-password";

/// The stub's three shows as songs of one slide each: FreeShow's own slides replace them.
fn in_freeshow() -> Vec<Song> {
    ["Song A", "Song B", "Song C with a Chorus"]
        .iter()
        .map(|t| made_up(t, &["alpha bravo"]))
        .collect()
}

fn made_up(title: &str, texts: &[&str]) -> Song {
    Song {
        title: title.into(),
        slides: (texts.iter().enumerate())
            .map(|(i, t)| Slide::new(i, t.to_string()))
            .collect(),
        sections: Vec::new(),
    }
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
    let dir = std::env::temp_dir().join(format!("voxxa-change-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Every file in `dir` an hour older than it was: what comes next is the newest.
fn an_hour_later(dir: &Path) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let file = std::fs::File::options().write(true).open(e.path()).unwrap();
        let at = file.metadata().unwrap().modified().unwrap();
        file.set_modified(at - Duration::from_secs(3600)).unwrap();
    }
}

fn files(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |d| d.count())
}

#[tokio::test]
async fn a_restart_brings_the_set_put_in_last_with_freeshow_open_or_closed() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("restart");
    // This morning's set, with FreeShow open.
    let mut first = rebuild_into(d.as_ref(), in_freeshow(), Some(&dir)).await;
    keep(&mut first, Some(&dir));
    let day = first.built_at[..10].to_string();
    assert!(first.apps.iter().any(Option::is_some));
    assert_eq!(files(&dir), 1);
    let on_disk = std::fs::read_to_string(dir.join(first.file.as_deref().unwrap())).unwrap();
    an_hour_later(&dir);

    // FreeShow is closed when the songs change: the new set is the one that comes back.
    stub.state.lock().unwrap().down = true;
    let songs = vec![made_up("Delta Hymn", &["mike november", "oscar papa"])];
    let mut second = rebuild_into(d.as_ref(), songs.clone(), Some(&dir)).await;
    assert!(second.apps.iter().all(Option::is_none));
    keep(&mut second, Some(&dir));
    let back = today_set(&dir, &day).expect("a set comes back");
    assert_eq!(back.songs, songs, "never this morning's");
    assert_eq!(back.file, second.file);
    assert!(back.apps.iter().all(Option::is_none));
    an_hour_later(&dir);

    // This morning's set again, FreeShow still closed: it comes back, and its file still knows
    // what FreeShow held.
    let mut again = rebuild_into(d.as_ref(), first.songs.clone(), Some(&dir)).await;
    keep(&mut again, Some(&dir));
    assert_eq!(again.file, first.file, "the same songs, the same file");
    let back = today_set(&dir, &day).unwrap();
    assert_eq!((back.songs, back.apps), (first.songs, first.apps));
    let now = std::fs::read_to_string(dir.join(again.file.as_deref().unwrap())).unwrap();
    assert_eq!(now, on_disk, "not a letter of the file changed");
    assert_eq!(files(&dir), 2, "nothing deleted, nothing left over");
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_load_that_finds_no_show_leaves_the_fuller_file() {
    // FreeShow answers, but not one show of the set reads (every layout empty here).
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("fuller");
    let built = rebuild_into(d.as_ref(), in_freeshow(), Some(&dir)).await;
    let path = dir.join(built.file.as_deref().unwrap());
    stub.state.lock().unwrap().layout_len = Some(0);
    let again = rebuild_into(d.as_ref(), built.songs.clone(), Some(&dir)).await;
    assert!(again.apps.iter().all(Option::is_none));
    assert_eq!(again.file, built.file);
    assert_eq!(read_set(&path).unwrap().apps, built.apps);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_set_without_freeshow_says_so_and_keeps_its_credit_slides() {
    let mut song = made_up("Echo Hymn", &["quebec romeo", "sierra tango"]);
    song.slides[1].kind = Some("credit".into());
    let mut set = BuiltSet::plain(vec![song]);
    let dir = temp_dir("credit");
    assert!(to_json(&set)["presenter"].is_null());
    keep(&mut set, Some(&dir));
    let back = read_set(&dir.join(set.file.as_deref().unwrap())).unwrap();
    assert_eq!(back.songs, set.songs, "the credit slide is still one");
    assert_eq!(back.fnv1a, set.fnv1a);
    // No folder to write to: the set goes in all the same.
    let mut none = BuiltSet::plain(back.songs);
    keep(&mut none, None);
    assert_eq!(none.file, None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The parts a set goes into, with a set of two songs in them and voxxa in Manual: `at` is the slide
/// it counts on screen, while its conductor has gone on to the last one (it aligns ahead in Manual).
struct Booth {
    slot: Slot,
    conductor: Mutex<Option<Conductor>>,
    sent: Mutex<Sent>,
}

fn two_songs() -> Vec<Song> {
    vec![
        made_up("Alpha Hymn", &["alpha bravo", "charlie delta"]),
        made_up("Bravo Hymn", &["echo foxtrot", "golf hotel", "alpha bravo"]),
    ]
}

impl Booth {
    async fn manual(at: Option<i64>) -> Booth {
        let booth = Booth {
            slot: Slot::new(None),
            conductor: Mutex::new(None),
            sent: Mutex::new(Sent::default()),
        };
        booth.change(two_songs(), false).await;
        let now = Instant::now();
        if let Some(c) = booth.conductor.lock().await.as_mut() {
            c.anchor(1, 2, now, false);
        }
        let mut sent = booth.sent.lock().await;
        sent.follow(3);
        (sent.global, sent.song, sent.blank) = (at, at.map(|g| usize::from(g > 1)), true);
        drop(sent);
        booth
    }
    async fn change(&self, songs: Vec<Song>, running: bool) {
        let parts = (&self.conductor, &self.sent);
        let (built, cfg) = (BuiltSet::plain(songs.clone()), SmartConfig::default());
        let back = install_on(&self.slot, parts, built, cfg, running).await;
        assert_eq!(back, songs, "the songs for the window");
        assert_eq!(self.slot.lock().unwrap().as_ref().unwrap().songs, songs);
    }
    /// The conductor's slide (none before a song), then `Sent`'s slide and song.
    async fn at(&self) -> (Option<usize>, Option<i64>, Option<usize>) {
        let c = self.conductor.lock().await;
        let c = c.as_ref().unwrap();
        let sent = self.sent.lock().await;
        assert_eq!(
            (sent.following(), sent.blank),
            (2, true),
            "still Manual, still blank"
        );
        (
            c.current_song().map(|_| c.current_index()),
            sent.global,
            sent.song,
        )
    }
}

#[tokio::test]
async fn other_songs_during_a_session_keep_the_place_of_the_slide_that_is_up() {
    // A hymn added after the songs: the same slide.
    let booth = Booth::manual(Some(3)).await;
    let mut more = two_songs();
    more.push(made_up("Charlie Hymn", &["india juliett"]));
    booth.change(more, true).await;
    assert_eq!(booth.at().await, (Some(3), Some(3), Some(1)));
    // A song put before it: the same slide has another number.
    let booth = Booth::manual(Some(3)).await;
    let mut before = two_songs();
    before.insert(0, made_up("Zero Hymn", &["kilo", "lima"]));
    booth.change(before, true).await;
    assert_eq!(booth.at().await, (Some(5), Some(5), Some(2)));
}

#[tokio::test]
async fn a_slide_that_is_not_in_the_new_songs_leaves_no_place() {
    // The same words at another place of the song, or under another title, are another slide; so is
    // the same place with other words.
    let other_words = made_up(
        "Bravo Hymn",
        &["echo foxtrot", "golf hotel india", "golf hotel"],
    );
    let other_title = made_up("Bravo Hymn (Live)", &["echo foxtrot", "golf hotel"]);
    for new in [
        vec![other_words, other_title],
        vec![made_up("Delta Hymn", &["mike"])],
    ] {
        let booth = Booth::manual(Some(3)).await;
        booth.change(new, true).await;
        assert_eq!(booth.at().await, (None, None, None));
    }
    // No slide known, one before the first (a Back by hand), or no session: as a load always was.
    for (at, running) in [(None, true), (Some(-1), true), (Some(3), false)] {
        let booth = Booth::manual(at).await;
        booth.change(two_songs(), running).await;
        assert_eq!(booth.at().await, (None, None, None), "{at:?} {running}");
    }
}

#[tokio::test]
async fn a_song_that_is_in_the_set_twice_keeps_its_own_turn() {
    let twice = || {
        let [a, b] = <[Song; 2]>::try_from(two_songs()).unwrap();
        vec![b.clone(), a, b]
    };
    let booth = Booth::manual(None).await;
    booth.change(twice(), false).await;
    booth.sent.lock().await.global = Some(6);
    let mut more = twice();
    more.push(made_up("Charlie Hymn", &["india juliett"]));
    booth.change(more, true).await;
    assert_eq!(
        booth.at().await,
        (Some(6), Some(6), Some(2)),
        "the second one"
    );
}

const RIGHT: &str = "kilo lima mike november oscar papa quebec romeo sierra tango";

/// The set built from FreeShow with its file in `dir`, in the slot and the conductor, on its first
/// slide; then slide 1 put right by hand.
async fn put_right(
    d: &dyn PresentationController,
    dir: &Path,
) -> (BuiltSet, Slot, Mutex<Option<Conductor>>) {
    let built = rebuild_into(d, in_freeshow(), Some(dir)).await;
    an_hour_later(dir);
    let (slot, conductor) = (Slot::new(None), Mutex::new(None));
    let sent = Mutex::new(Sent::default());
    let (parts, cfg) = ((&conductor, &sent), SmartConfig::default());
    install_on(&slot, parts, built.clone(), cfg, false).await;
    let up = conductor.lock().await.as_mut().map(|c: &mut Conductor| {
        c.anchor(0, 0, Instant::now(), false);
    });
    assert!(up.is_some());
    let edit = edit_on((&slot, &conductor), 1, RIGHT.into(), Some(dir)).await;
    assert_eq!(edit, Ok(()));
    (built, slot, conductor)
}

#[tokio::test]
async fn a_slide_put_right_is_there_after_a_restart_and_the_old_words_are_kept_too() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("edit");
    let (built, slot, conductor) = put_right(d.as_ref(), &dir).await;
    // voxxa listens for the new words, from the slide it was on.
    let mut c = conductor.lock().await;
    let c = c.as_mut().unwrap();
    assert_eq!(c.current_index(), 0);
    let words: Vec<&str> = RIGHT.split(' ').collect();
    let heard = (words.chunks(5).zip(1..))
        .map(|(w, i)| c.on_transcript(&w.join(" "), Instant::now() + Duration::from_secs(2 * i)));
    let went =
        heard.filter(|a| matches!(a, Action::Goto { global_index, .. } if *global_index == 1));
    assert_eq!(went.count(), 1, "on to the slide with the new words");
    // The restart: the newest file of today has them, and it is the set in the app.
    let back = today_set(&dir, &built.built_at[..10]).unwrap();
    assert_eq!(back.songs[0].slides[1].text, RIGHT);
    assert_eq!(slot.lock().unwrap().as_ref(), Some(&back));
    assert_eq!(files(&dir), 2, "the file with the old words stays");
    let old = read_set(&dir.join(built.file.as_ref().unwrap())).unwrap();
    assert_eq!(old.songs, built.songs);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn an_edit_of_a_slide_that_is_not_there_is_refused_and_writes_nothing() {
    let dir = temp_dir("no-slide");
    let (slot, conductor) = (Slot::new(None), Mutex::new(None));
    let parts = (&slot, &conductor);
    assert!(edit_on(parts, 0, RIGHT.into(), Some(&dir)).await.is_err());
    let sent = Mutex::new(Sent::default());
    let (built, cfg) = (BuiltSet::plain(two_songs()), SmartConfig::default());
    install_on(&slot, (&conductor, &sent), built.clone(), cfg, false).await;
    assert!(edit_on(parts, 5, RIGHT.into(), Some(&dir)).await.is_err());
    assert_eq!(files(&dir), 0);
    assert_eq!(slot.lock().unwrap().as_ref(), Some(&built));
}

#[tokio::test]
async fn words_put_right_stay_through_songs_refresh_and_a_load_until_freeshow_changes_the_show() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let dir = temp_dir("stay");
    let (built, slot, _) = put_right(d.as_ref(), &dir).await;
    let armed = at_songs(d.as_ref(), &slot, Some(&dir)).await.unwrap();
    assert_eq!(armed.songs[0].slides[1].text, RIGHT, "Songs");
    assert_eq!(armed.apps, built.apps);
    // What the window holds goes in again (Refresh), and with a hymn after it.
    let mut songs = built.songs.clone();
    songs[0].slides[1].text = RIGHT.into();
    let again = rebuild_for(d.as_ref(), &slot, songs.clone(), Some(&dir)).await;
    assert_eq!(again.songs, songs, "a Refresh");
    let mut more = songs.clone();
    more.push(made_up("Alpha Hymn", &["uniform victor"]));
    let more = rebuild_for(d.as_ref(), &slot, more, Some(&dir)).await;
    assert_eq!(more.songs[0].slides[1].text, RIGHT, "a hymn added");
    // After a restart on another day the window's recent set goes in: its file knows the words.
    let empty = Slot::new(None);
    let recent = rebuild_for(d.as_ref(), &empty, songs.clone(), Some(&dir)).await;
    assert_eq!(recent.songs, songs, "a load after a restart");
    // FreeShow's show changed since: its words are the newer ones. The file with the old ones stays.
    stub.state.lock().unwrap().extra_line = Some(SHOW_A.into());
    let newer = rebuild_for(d.as_ref(), &slot, songs.clone(), Some(&dir)).await;
    assert_eq!(newer.songs[0].slides[1], built.songs[0].slides[1]);
    assert_ne!(newer.apps[0], built.apps[0]);
    let kept = read_set(&dir.join(recent.file.unwrap())).unwrap();
    assert_eq!(kept.songs, songs);
    let _ = std::fs::remove_dir_all(&dir);
}
