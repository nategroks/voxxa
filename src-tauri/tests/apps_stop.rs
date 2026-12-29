//! A STOP that is pressed while voxxa changes a slide in an app with an HTTP remote: it waits for the send
//! in flight, and that send begins nothing more. FreeShow's own are in `tests/freeshow_stop.rs`. The count
//! of waiting STOPs is one per process, so these tests have a file of their own and take turns.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use voxxa_lib::flags::ManualBy;
use voxxa_lib::gate::Gate;
use voxxa_lib::position::anchor::{send_on, By};
use voxxa_lib::position::manual::follow_in;
use voxxa_lib::{Action, PresentationController, PresenterKind, Sent};

#[allow(dead_code)]
#[path = "common/http_app.rs"]
mod app;
use app::{connected, Http, Reply, OPENSONG_IDLE};

static TURN: Mutex<()> = Mutex::const_new(());
/// Long enough for a STOP to come in, and far from a driver's own limit.
const SLOW: Duration = Duration::from_millis(500);
/// ProPresenter's answer to "who is there?", and to "which slide is up?" while a song of this name is.
const PROPRESENTER: &str = r#"{"name":"stand-in","version":"7.9"}"#;
const ALPHA_UP: &str =
    r#"{"presentation_index":{"presentation_id":{"name":"Alpha Hymn"}},"slide_index":1}"#;
const BRAVO_UP: &str =
    r#"{"presentation_index":{"presentation_id":{"name":"Bravo Hymn"}},"slide_index":0}"#;

fn goto(slide: usize) -> Action {
    to_song(0, slide, "Alpha Hymn")
}

fn to_song(song: usize, slide: usize, title: &str) -> Action {
    Action::Goto {
        song_index: song,
        slide_in_song: slide,
        global_index: 4 * song + slide,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: title.into(),
    }
}

/// An app with voxxa connected to it, and what voxxa last sent.
#[derive(Clone)]
struct Room {
    app: Arc<Http>,
    d: Arc<Mutex<Box<dyn PresentationController>>>,
    sent: Arc<Mutex<Sent>>,
    /// What the app answers to everything once voxxa is connected.
    says: &'static str,
}

impl Room {
    /// The first song's first slide is up.
    async fn open(kind: PresenterKind, hello: &'static str, says: &'static str) -> Room {
        let app = Http::start(Reply::With(200, hello));
        let d = connected(kind, app.addr, None).await;
        app.now(Reply::With(200, says));
        let mut sent = Sent::default();
        (sent.global, sent.song) = (Some(0), Some(0));
        Room {
            app: Arc::new(app),
            d: Arc::new(Mutex::new(d)),
            sent: Arc::new(Mutex::new(sent)),
            says,
        }
    }
    /// voxxa's own move, sent as the app sends it.
    async fn own(&self, to: &Action) -> Result<(), String> {
        self.send(to, By::Loop).await
    }
    async fn send(&self, to: &Action, by: By) -> Result<(), String> {
        let parts = (&Mutex::new(None), &*self.sent);
        send_on(&self.d, parts, to, (false, by)).await.0
    }
    /// The same, begun: the app has got `ask` and has not answered it yet.
    async fn on_its_way(&self, to: Action, ask: &str) -> JoinHandle<Result<(), String>> {
        self.begun(to, By::Loop, ask).await
    }
    async fn begun(&self, to: Action, by: By, ask: &str) -> JoinHandle<Result<(), String>> {
        self.app.now(Reply::After(SLOW, self.says));
        let (room, before) = (self.clone(), self.count(ask));
        let change = tokio::spawn(async move { room.send(&to, by).await });
        while self.count(ask) == before {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        change
    }
    async fn stop(&self) -> u8 {
        let step = (3, 2, ManualBy::Stop);
        follow_in(&self.sent, &Gate::default(), true, step, |_| {}).await
    }
    fn count(&self, ask: &str) -> usize {
        let all = self.app.asks();
        all.iter().filter(|a| a.ends_with(ask)).count()
    }
}

fn holding(r: Result<(), String>) {
    let err = r.unwrap_err();
    assert!(err.starts_with("I'm holding."), "{err}");
}

/// ProPresenter's jump triggers the slide, and that ends a clear: its unblank is the same request. A STOP
/// that comes before the answer stops that second request, and leaves no empty screen in mind.
#[tokio::test]
async fn a_stop_after_propresenters_jump_leaves_no_empty_screen_in_mind() {
    let _turn = TURN.lock().await;
    let room = Room::open(PresenterKind::ProPresenter7Rest, PROPRESENTER, "OK").await;
    room.own(&Action::Blank).await.unwrap();
    assert_eq!(room.count("/v1/clear/layer/slide"), 1);
    assert!(room.sent.lock().await.blank);
    let jump = "/v1/presentation/active/1/trigger";
    let moves = room.on_its_way(goto(1), jump).await;
    assert_eq!(room.stop().await, 3);
    holding(moves.await.unwrap());
    assert_eq!(room.count(jump), 1);
    assert_eq!(room.count("/v1/presentation/slide_index"), 0, "no unblank");
    let sent = room.sent.lock().await;
    assert!(!sent.blank, "the slide is up");
    assert_eq!(sent.global, Some(1));
}

/// Three keys to the slide that is sung, and the STOP comes during the first: the other two are not
/// pressed, and voxxa counts the one that went.
#[tokio::test]
async fn a_stop_during_the_first_of_three_keys_lets_no_second_key_go() {
    let _turn = TURN.lock().await;
    let room = Room::open(PresenterKind::OpenSong, OPENSONG_IDLE, "OK").await;
    let next = "/presentation/slide/next";
    let moves = room.on_its_way(goto(3), next).await;
    assert_eq!(room.stop().await, 3);
    holding(moves.await.unwrap());
    assert_eq!(room.count(next), 1);
    let sent = room.sent.lock().await;
    assert_eq!((sent.global, sent.position_uncertain()), (Some(1), false));
}

/// OpenSong's black stays through a Next, so voxxa lifts it after its key. A STOP that comes during the key
/// leaves the screen as it is, and voxxa knows that it is black.
#[tokio::test]
async fn a_stop_during_a_key_on_a_black_screen_lets_no_unblank_go() {
    let _turn = TURN.lock().await;
    let room = Room::open(PresenterKind::OpenSong, OPENSONG_IDLE, "OK").await;
    room.own(&Action::Blank).await.unwrap();
    assert_eq!(room.count("/presentation/screen/black"), 1);
    let moves = room.on_its_way(goto(1), "/presentation/slide/next").await;
    assert_eq!(room.stop().await, 3);
    holding(moves.await.unwrap());
    assert_eq!(room.count("/presentation/screen/normal"), 0);
    let sent = room.sent.lock().await;
    assert_eq!((sent.global, sent.blank), (Some(1), true));
}

/// Another song is sung, and voxxa asks ProPresenter which one is up. A STOP comes before the answer: the screen
/// is not cleared for the old song, and the new one's slide does not go up.
#[tokio::test]
async fn a_stop_while_propresenter_names_its_song_lets_no_clear_and_no_jump_go() {
    let _turn = TURN.lock().await;
    for says in [ALPHA_UP, BRAVO_UP] {
        let room = Room::open(PresenterKind::ProPresenter7Rest, PROPRESENTER, says).await;
        let change = to_song(1, 0, "Bravo Hymn");
        let index = "/v1/presentation/slide_index";
        let moves = room.on_its_way(change, index).await;
        assert_eq!(room.stop().await, 3);
        holding(moves.await.unwrap());
        assert_eq!(room.count("/v1/clear/layer/slide"), 0, "{says}");
        assert_eq!(room.count("/trigger"), 0, "{says}");
        let sent = room.sent.lock().await;
        assert_eq!((sent.global, sent.blank), (Some(0), false));
    }
}

/// ProPresenter's unblank asks which slide is up and triggers it again. A STOP that comes before the answer
/// stops the trigger; the slide of the jump before it is up, so no empty screen stays in mind.
#[tokio::test]
async fn a_stop_during_the_read_of_propresenters_unblank_lets_no_second_trigger_go() {
    let _turn = TURN.lock().await;
    let room = Room::open(PresenterKind::ProPresenter7Rest, PROPRESENTER, ALPHA_UP).await;
    room.own(&Action::Blank).await.unwrap();
    let moves = room
        .on_its_way(goto(1), "/v1/presentation/slide_index")
        .await;
    assert_eq!(room.stop().await, 3);
    holding(moves.await.unwrap());
    assert_eq!(room.count("/trigger"), 1, "the jump's own");
    let sent = room.sent.lock().await;
    assert_eq!((sent.global, sent.blank), (Some(1), false));
}

/// OpenSong's black is a toggle, so voxxa asks first how the screen is. A STOP that comes before the answer
/// keeps the slide up. A person's own Blank is no send of voxxa's: it goes, as it was pressed.
#[tokio::test]
async fn a_stop_during_the_read_before_opensongs_black_stops_voxxas_and_not_a_persons() {
    let _turn = TURN.lock().await;
    for by in [By::Loop, By::Hand] {
        let person = by == By::Hand;
        let room = Room::open(PresenterKind::OpenSong, OPENSONG_IDLE, "OK").await;
        let blank = room.begun(Action::Blank, by, "/presentation/status");
        let blank = blank.await;
        assert_eq!(room.stop().await, 3);
        let went = blank.await.unwrap();
        match person {
            true => went.unwrap(),
            false => holding(went),
        }
        assert_eq!(
            room.count("/presentation/screen/black"),
            usize::from(person)
        );
        assert_eq!(room.sent.lock().await.blank, person);
    }
}
