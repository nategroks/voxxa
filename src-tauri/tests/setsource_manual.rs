//! Songs that go in while a person moves the slides (Manual) are checked before voxxa goes on. On the
//! set source's parts as `check_ready`, a load, Refresh and the hand-back use them, against the
//! in-process FreeShow stub, with a real `Conductor`, `Sent`, `Gate` and `Sessions`. Made-up words only.

use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use voxxa_lib::gate::{Following, Gate};
use voxxa_lib::position::anchor::{reanchor_on, OUTSIDE_SET};
use voxxa_lib::readiness::check::{evaluate, App, Inputs};
use voxxa_lib::setsource::{
    at_songs, change_app, check_slot, install_on, may_refresh, rebuild_for, BuiltSet, SetCheck,
    Slot,
};
use voxxa_lib::{
    make_controller, Conductor, PresentationController, PresenterConfig, PresenterKind, Sent,
    Sessions, Slide, SmartConfig, Song,
};

#[allow(dead_code)]
#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, LAYOUT_B, LAYOUT_C, SHOW_A, SHOW_B};

const PASSWORD: &str = "stub-password";
/// Three of the stub's shows; `made_up` is a title that it does not have.
const IN_FREESHOW: [&str; 3] = ["Song A", "Song B", "Song C with a Chorus"];

fn songs(titles: &[&str]) -> Vec<Song> {
    let song = |t: &&str| Song {
        title: t.to_string(),
        slides: vec![Slide::new(0, "alpha bravo".into())],
        sections: Vec::new(),
    };
    titles.iter().map(song).collect()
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

/// The app's parts, with FreeShow connected.
struct Pc {
    stub: Stub,
    d: Mutex<Box<dyn PresentationController>>,
    slot: Slot,
    conductor: Mutex<Option<Conductor>>,
    sent: Mutex<Sent>,
    gate: Gate,
    sessions: Sessions,
}

impl Pc {
    async fn open() -> Pc {
        let stub = Stub::start(State::with_password(PASSWORD));
        Pc {
            d: Mutex::new(connected(&stub).await),
            stub,
            slot: Slot::new(None),
            conductor: Mutex::new(None),
            sent: Mutex::new(Sent::default()),
            gate: Gate::default(),
            sessions: Sessions::default(),
        }
    }
    /// The songs loaded and checked, voxxa started, and then STOP: a person moves the slides.
    async fn manual() -> Pc {
        let pc = Pc::open().await;
        pc.load(songs(&IN_FREESHOW)).await;
        assert!(pc.check(Following::Off).await.1, "ready to start");
        let armed = at_songs(pc.d.lock().await.as_ref(), &pc.slot, None)
            .await
            .unwrap();
        pc.install(armed, false).await;
        pc.sessions.begin(|| Ok(())).unwrap();
        pc.sent.lock().await.follow(3);
        pc
    }
    async fn install(&self, built: BuiltSet, running: bool) {
        let parts = (&self.conductor, &self.sent);
        let cfg = SmartConfig::default();
        install_on(&self.slot, parts, built, Vec::new(), cfg, running).await;
    }
    /// `connect_presenter`: another PC's FreeShow takes the place of this one's.
    async fn connect(&self, other: &Stub) {
        let new = connected(other).await;
        drop(change_app(&self.d, &self.slot, new).await);
    }
    /// `load_app`.
    async fn load(&self, songs: Vec<Song>) {
        let built = rebuild_for(self.d.lock().await.as_ref(), &self.slot, songs, None).await;
        self.install(built, self.sessions.is_running()).await;
    }
    /// `refresh_set_from_freeshow`.
    async fn refresh(&self) -> Result<(), String> {
        may_refresh(self.d.lock().await.as_ref(), Following::Manual).await?;
        let songs = self.slot.lock().unwrap().as_ref().unwrap().songs.clone();
        self.load(songs).await;
        Ok(())
    }
    /// `check_ready`'s set check, and whether it lets voxxa start with every other row green.
    async fn check(&self, now: Following) -> (Option<SetCheck>, bool) {
        let set = check_slot(&self.d, &self.slot, now).await;
        let report = evaluate(&Inputs {
            device: Some("Desk USB input".into()),
            peak_db: Some(-12.0),
            app: App {
                kind: "freeshow".into(),
                answering: Some(true),
                ..Default::default()
            },
            songs: self.slot.lock().unwrap().as_ref().unwrap().songs.len(),
            set: set.clone(),
            ..Default::default()
        });
        (set, report.can_start)
    }
    /// The hand-back's anchor on the slide that is up; the conductor's slide then.
    async fn hand_back(&self) -> Result<usize, String> {
        let apps = self.slot.lock().unwrap().as_ref().unwrap().apps.clone();
        let parts = (&self.conductor, &self.sent);
        let gate = (&self.gate, &self.sessions);
        let noted = (Instant::now(), self.sent.lock().await.stops());
        reanchor_on(self.d.lock().await.as_ref(), &apps, parts, gate, noted).await?;
        Ok(self
            .conductor
            .lock()
            .await
            .as_ref()
            .unwrap()
            .current_index())
    }
    fn asked_for_words(&self) -> usize {
        let actions = self.stub.actions();
        actions.iter().filter(|a| *a == "get_show").count()
    }
}

fn found(missing: &[usize], changed: usize) -> Option<SetCheck> {
    let missing = missing.to_vec();
    // The stub's third show has one slide of four lines.
    let long = 1;
    Some(SetCheck {
        missing,
        changed,
        long,
        ..SetCheck::default()
    })
}

#[tokio::test]
async fn a_song_freeshow_lacks_that_went_in_in_manual_keeps_voxxa_from_going_on() {
    let pc = Pc::manual().await;
    pc.load(songs(&[
        "Song A",
        "Not In FreeShow",
        "Song C with a Chorus",
    ]))
    .await;
    // As often as somebody presses, until it is put right.
    for _ in 0..2 {
        let got = pc.check(Following::Manual).await;
        assert_eq!(got, (found(&[1], 0), false));
    }
    // Left out, the others go in again and voxxa goes on.
    pc.load(songs(&["Song A", "Song C with a Chorus"])).await;
    assert_eq!(pc.check(Following::Manual).await, (found(&[], 0), true));
}

#[tokio::test]
async fn an_answer_missed_during_a_load_in_manual_is_said_and_refresh_mends_it() {
    // The load's first question (does FreeShow answer?), or one song's words.
    for (missed, changed) in [("get_output", 3), ("get_show", 1)] {
        let pc = Pc::manual().await;
        pc.stub.state.lock().unwrap().misses = vec![missed];
        pc.load(songs(&IN_FREESHOW)).await;
        assert!(pc.stub.state.lock().unwrap().misses.is_empty());
        // A slide of the set is up.
        pc.stub.state.lock().unwrap().out = Some((SHOW_B.into(), LAYOUT_B.into(), 1));
        let got = pc.check(Following::Manual).await;
        assert_eq!(got, (found(&[], changed), false), "{missed}");
        if missed == "get_output" {
            assert_eq!(pc.hand_back().await, Err(OUTSIDE_SET.into()));
        }
        assert_eq!(pc.refresh().await, Ok(()), "{missed}");
        let got = pc.check(Following::Manual).await;
        assert_eq!(got, (found(&[], 0), true), "{missed}");
        // Song 2, its second slide: the first song has four.
        assert_eq!(pc.hand_back().await, Ok(5), "{missed}");
    }
}

#[tokio::test]
async fn a_show_put_into_freeshow_again_with_the_same_words_is_another_show_until_refresh() {
    // The hand-back knows a slide by its show's id, and this one has a new id.
    const AGAIN: &str = "f6a7b8c9d0e";
    let pc = Pc::manual().await;
    pc.load(songs(&IN_FREESHOW)).await;
    {
        let mut state = pc.stub.state.lock().unwrap();
        state.names = vec![(SHOW_A, "The Old One"), (AGAIN, "Song A")];
        state.misses = vec!["get_show"]; // the old show is gone: no answer for it
        state.out = Some((AGAIN.into(), LAYOUT_C.into(), 1));
    }
    let got = pc.check(Following::Manual).await;
    assert_eq!(got, (found(&[], 1), false));
    assert_eq!(pc.hand_back().await, Err(OUTSIDE_SET.into()));
    assert_eq!(pc.refresh().await, Ok(()));
    assert_eq!(pc.check(Following::Manual).await, (found(&[], 0), true));
    assert_eq!(pc.hand_back().await, Ok(1));
}

#[tokio::test]
async fn an_ordinary_stop_and_hand_back_asks_freeshow_for_no_songs_words() {
    let pc = Pc::manual().await;
    pc.stub.state.lock().unwrap().out = Some((SHOW_B.into(), LAYOUT_B.into(), 1));
    let before = pc.asked_for_words();
    for _ in 0..2 {
        assert_eq!(pc.check(Following::Manual).await, (None, true));
        assert_eq!(pc.hand_back().await, Ok(5));
    }
    assert_eq!(pc.asked_for_words(), before);
    // Other songs that are all in FreeShow: compared once, and not at the hand-backs after that.
    pc.load(songs(&IN_FREESHOW[1..])).await;
    assert_eq!(pc.check(Following::Manual).await, (found(&[], 0), true));
    let before = pc.asked_for_words();
    assert_eq!(pc.check(Following::Manual).await, (None, true));
    assert_eq!(pc.asked_for_words(), before);
}

#[tokio::test]
async fn a_freeshow_that_is_slow_with_every_song_is_said_and_holds_nobody_up() {
    // It answers, but no song comes within voxxa's 3 seconds, and the list of shows doesn't either. A
    // check that waits for every song passes its own limit, and then nobody hears what is wrong.
    let pc = Pc::manual().await;
    pc.load(songs(&IN_FREESHOW)).await;
    pc.stub.state.lock().unwrap().slow = vec!["get_show", "get_shows"];
    let before = pc.asked_for_words();
    let next = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let pressed = Instant::now();
        drop(pc.d.lock().await); // as Next, Back one and the window's look at the app do
        pressed.elapsed()
    };
    let (got, waited) = tokio::join!(pc.check(Following::Manual), next);
    let late = SetCheck {
        late: 3,
        ..SetCheck::default()
    };
    assert_eq!(got, (Some(late), false));
    let asked = pc.asked_for_words() - before;
    assert_eq!(
        asked, 2,
        "the first song, and again by the new list of shows"
    );
    assert!(waited < Duration::from_secs(5), "one song: {waited:?}");
}

#[tokio::test]
async fn another_freeshow_is_asked_for_the_songs_before_voxxa_goes_on() {
    // The set agreed with the FreeShow that voxxa started on. The one on the other PC lacks a song.
    let pc = Pc::manual().await;
    assert_eq!(pc.check(Following::Manual).await, (None, true));
    let other = Stub::start(State::with_password(PASSWORD));
    other.state.lock().unwrap().names = vec![(SHOW_B, "The Old One")];
    pc.connect(&other).await;
    for _ in 0..2 {
        let got = pc.check(Following::Manual).await;
        assert_eq!(got, (found(&[1], 0), false));
    }
    // Back on the first one: compared once, and then not at every hand-back.
    pc.connect(&pc.stub).await;
    assert_eq!(pc.check(Following::Manual).await, (found(&[], 0), true));
    assert_eq!(pc.check(Following::Manual).await, (None, true));
}

#[tokio::test]
async fn a_check_that_began_before_the_connect_says_nothing_about_the_new_freeshow() {
    let pc = Pc::manual().await;
    pc.load(songs(&IN_FREESHOW)).await;
    let other = Stub::start(State::with_password(PASSWORD));
    let new = connected(&other).await;
    // The first song's answer waits until the new app stands in line for its place. No time counts here,
    // so a slow machine does not make a song late.
    pc.stub.state.lock().unwrap().holds = vec!["get_show"];
    let before = pc.asked_for_words();
    let connect = async {
        while pc.asked_for_words() == before {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let answer = async {
            tokio::time::sleep(Duration::from_millis(20)).await;
            pc.stub.state.lock().unwrap().holds.clear();
        };
        let (active, ()) = tokio::join!(change_app(&pc.d, &pc.slot, new), answer);
        drop(active);
    };
    let ((got, _), ()) = tokio::join!(pc.check(Following::Manual), connect);
    assert_eq!(
        got,
        found(&[], 0),
        "every song was there when it was asked for"
    );
    let asked = |a: &Stub| a.actions().iter().filter(|a| *a == "get_show").count();
    let of_each = (pc.asked_for_words() - before, asked(&other));
    assert_eq!(of_each, (1, 2), "some songs of each");
    other.state.lock().unwrap().names = vec![(SHOW_B, "The Old One")];
    let again = pc.check(Following::Manual).await.0;
    assert!(again.is_some(), "the new one is asked for all of them");
}

#[tokio::test]
async fn while_voxxa_follows_the_songs_are_left_out_and_refresh_is_refused() {
    let pc = Pc::manual().await;
    pc.load(songs(&["Not In FreeShow"])).await;
    let before = pc.asked_for_words();
    assert_eq!(pc.check(Following::On).await.0, None);
    let refused = Err("Songs is running, so I kept the set as it was.".into());
    assert_eq!(
        may_refresh(pc.d.lock().await.as_ref(), Following::On).await,
        refused
    );
    assert_eq!(pc.asked_for_words(), before);
}
