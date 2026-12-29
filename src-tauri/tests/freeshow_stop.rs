//! A STOP that is pressed while voxxa changes a slide in FreeShow: it waits for the send in flight, and
//! that send begins nothing more. What the send already did stays true in what voxxa remembers. The count
//! of waiting STOPs is one per process, so these tests have a file of their own and take turns.

use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use voxxa_lib::flags::ManualBy;
use voxxa_lib::gate::Gate;
use voxxa_lib::position::anchor::{send_on, By};
use voxxa_lib::position::manual::{follow_in, step_on};
use voxxa_lib::{
    make_controller, Action, Conductor, PresentationController, PresenterConfig, PresenterKind,
    Sent, Setlist, SmartConfig,
};

#[allow(dead_code)]
#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, LAYOUT_A, LAYOUT_B, SHOW_A, SHOW_B};

const PASSWORD: &str = "stub-password";
static TURN: Mutex<()> = Mutex::const_new(());

fn goto(song: usize, slide: usize, title: &str) -> Action {
    Action::Goto {
        song_index: song,
        slide_in_song: slide,
        global_index: 4 * song + slide,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: title.into(),
    }
}

/// FreeShow's stand-in with voxxa connected to it, and what voxxa last sent.
#[derive(Clone)]
struct Room {
    stub: Arc<Stub>,
    d: Arc<Mutex<Box<dyn PresentationController>>>,
    /// Empty, but for a person's Next or Back one: a test names every other move itself.
    conductor: Arc<Mutex<Option<Conductor>>>,
    sent: Arc<Mutex<Sent>>,
}

impl Room {
    /// The first song's second slide is up.
    async fn open() -> Room {
        let stub = Stub::start(State::with_password(PASSWORD));
        let mut d = make_controller(PresenterKind::FreeShow);
        let config = PresenterConfig {
            host: Some(stub.host()),
            port: Some(stub.port()),
            password: Some(PASSWORD.into()),
            ..Default::default()
        };
        d.connect(config).await.unwrap();
        let room = Room {
            stub: Arc::new(stub),
            d: Arc::new(Mutex::new(d)),
            conductor: Arc::default(),
            sent: Arc::default(),
        };
        room.own(&goto(0, 1, "Song A")).await.unwrap();
        room
    }
    /// voxxa's own move, sent as the app sends it.
    async fn own(&self, to: &Action) -> Result<(), String> {
        self.send(to, By::Loop).await
    }
    async fn send(&self, to: &Action, by: By) -> Result<(), String> {
        let parts = (&*self.conductor, &*self.sent);
        send_on(&self.d, parts, to, (false, by)).await.0
    }
    /// A person's Next (1) or Back one (-1), from the slide that is up.
    async fn step(&self, delta: i32) -> Result<(), String> {
        let parts = (&*self.conductor, &*self.sent);
        step_on(&self.d, parts, delta, false).await.0
    }
    /// The conductor counts a song of four slides, and stands on the second as the screen does.
    async fn follows(&self) {
        let set = include_str!("fixtures/made-up-set.json");
        let set: Setlist = serde_json::from_str(set).unwrap();
        let mut c = Conductor::new(set.setlist, SmartConfig::default());
        c.jump_to_song(0, Instant::now());
        c.manual_step(1, Instant::now());
        *self.conductor.lock().await = Some(c);
    }
    /// voxxa read another song's words since: before a jump it asks for this one's slides again.
    async fn read_another_song(&self) {
        let d = self.d.lock().await;
        d.show_slides("Song C with a Chorus").await.unwrap();
    }
    /// The same, begun and not waited for.
    fn begin(&self, to: Action) -> JoinHandle<Result<(), String>> {
        let room = self.clone();
        tokio::spawn(async move { room.own(&to).await })
    }
    /// voxxa's own move whose select is at the output, and FreeShow has not answered it.
    async fn on_its_way(&self, to: Action) -> JoinHandle<Result<(), String>> {
        let old = self.stub.out();
        self.stub.state.lock().unwrap().held = true;
        let change = self.begin(to);
        while self.stub.out() == old {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        change
    }
    /// A move that is waiting for FreeShow's answer to its `nth` ask of this kind, slow and in time for the driver.
    async fn asking(
        &self,
        to: Action,
        by: By,
        ask: (&str, usize),
    ) -> JoinHandle<Result<(), String>> {
        let room = self.clone();
        self.slow(async move { room.send(&to, by).await }, ask)
            .await
    }
    async fn slow(
        &self,
        send: impl Future<Output = Result<(), String>> + Send + 'static,
        (ask, nth): (&str, usize),
    ) -> JoinHandle<Result<(), String>> {
        {
            let mut st = self.stub.state.lock().unwrap();
            (st.delay, st.delay_from_move) = (Duration::from_millis(300), 0);
        }
        let before = self.count(ask);
        let change = tokio::spawn(send);
        while self.count(ask) < before + nth {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        change
    }
    async fn stop(&self) -> u8 {
        let step = (3, 2, ManualBy::Stop);
        follow_in(&self.sent, &Gate::default(), true, step, |_| {}).await
    }
    fn count(&self, action: &str) -> usize {
        let all = self.stub.actions();
        all.iter().filter(|a| *a == action).count()
    }
}

fn holding(r: Result<(), String>) {
    let err = r.unwrap_err();
    assert!(err.starts_with("I'm holding."), "{err}");
}

#[tokio::test]
async fn a_stop_during_the_reads_of_a_song_change_lets_no_jump_go() {
    let _turn = TURN.lock().await;
    // The first song is up; the second one's selection meets reads that come late, wrong twice, or
    // late twice. The STOP comes in that time.
    for (silent, wrong) in [(1, 0), (0, 2), (usize::MAX, 0)] {
        let room = Room::open().await;
        // A STOP that nobody waits for any more stops nothing: its window was closed.
        let held = room.sent.lock().await;
        let given_up = tokio::time::timeout(Duration::from_millis(20), room.stop()).await;
        assert!(given_up.is_err());
        drop(held);
        let old = room.stub.out();
        let change = room.on_its_way(goto(1, 2, "Song B")).await;
        {
            let mut st = room.stub.state.lock().unwrap();
            (st.silent, st.reads, st.held) = (silent, vec![old; wrong], false);
        }
        assert_eq!(room.stop().await, 3);
        holding(change.await.unwrap());
        let up = Some((SHOW_B.to_string(), LAYOUT_B.to_string(), 0));
        assert_eq!(room.stub.out(), up, "the selection, no jump and no clear");
        assert_eq!(room.count("clear_slide"), 0);
        let sent = room.sent.lock().await;
        assert_eq!(sent.following(), 2);
        // The new song's first slide is up, and voxxa counts from there; from the old place only
        // where FreeShow said twice that the old slide is still up.
        let at = if wrong == 2 { (0, 1) } else { (1, 4) };
        let case = format!("{silent} late, {wrong} wrong");
        assert_eq!((sent.song, sent.global), (Some(at.0), Some(at.1)), "{case}");
    }
}

/// voxxa's move is next at the lock, and the STOP is behind it: nothing of that move goes, not even a read.
#[tokio::test]
async fn a_stop_that_waits_before_a_move_begins_lets_nothing_of_it_go() {
    let _turn = TURN.lock().await;
    let room = Room::open().await;
    let (up, before) = (room.stub.out(), room.stub.requests().len());
    let held = room.sent.lock().await;
    let change = room.begin(goto(1, 2, "Song B"));
    tokio::time::sleep(Duration::from_millis(50)).await;
    let (stopped, ()) = tokio::join!(room.stop(), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        drop(held);
    });
    assert_eq!(stopped, 3);
    holding(change.await.unwrap());
    assert_eq!(room.stub.requests().len(), before);
    assert_eq!(room.stub.out(), up);
}

/// voxxa reads the output before its own Blank. A STOP that comes in that time keeps the slide up.
#[tokio::test]
async fn a_stop_during_the_read_before_voxxas_own_blank_lets_no_clear_go() {
    let _turn = TURN.lock().await;
    let room = Room::open().await;
    let (up, reads) = (room.stub.out(), room.count("get_output"));
    {
        // Slow, and in time for the driver.
        let mut st = room.stub.state.lock().unwrap();
        (st.delay, st.delay_from_move) = (Duration::from_millis(300), 0);
    }
    let blank = room.begin(Action::Blank);
    while room.count("get_output") == reads {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(room.stop().await, 3);
    holding(blank.await.unwrap());
    assert_eq!(room.count("clear_slide"), 0);
    assert_eq!(room.stub.out(), up);
    assert!(!room.sent.lock().await.blank);
}

/// voxxa emptied the screen, and its next move brings a slide up. A STOP that comes while that move is read
/// back stops the rest, but the slide is up: voxxa may not go on thinking that the screen is empty.
#[tokio::test]
async fn a_stop_after_the_move_that_ends_a_blank_leaves_no_empty_screen_in_mind() {
    let _turn = TURN.lock().await;
    let inside = (goto(0, 2, "Song A"), (SHOW_A, LAYOUT_A, 2));
    let change = (goto(1, 2, "Song B"), (SHOW_B, LAYOUT_B, 0));
    for (to, (show, layout, slide)) in [inside, change] {
        let room = Room::open().await;
        room.own(&Action::Blank).await.unwrap();
        assert_eq!(room.stub.out(), None);
        assert!(room.sent.lock().await.blank);
        let moves = room.on_its_way(to).await;
        {
            let mut st = room.stub.state.lock().unwrap();
            (st.silent, st.held) = (1, false);
        }
        assert_eq!(room.stop().await, 3);
        holding(moves.await.unwrap());
        let up = Some((show.to_string(), layout.to_string(), slide));
        assert_eq!(room.stub.out(), up);
        assert!(!room.sent.lock().await.blank, "{show}: the slide is up");
        // What the driver keeps for later fits: an Unblank finds the slide there and sends nothing, and after
        // a person's Blank it is this slide that comes back.
        let selects = room.count("index_select_slide");
        room.send(&Action::Unblank, By::Hand).await.unwrap();
        assert_eq!(room.count("index_select_slide"), selects);
        room.send(&Action::Blank, By::Hand).await.unwrap();
        assert_eq!(room.stub.out(), None);
        room.send(&Action::Unblank, By::Hand).await.unwrap();
        assert_eq!(room.stub.out(), up);
    }
}

/// Before each request of its own voxxa asks FreeShow what is up, and which slides of a show are on. A STOP that
/// comes before such an answer lets nothing go: no other song, no jump, no clear, and no slide back on a cleared
/// screen.
#[tokio::test]
async fn a_stop_during_any_read_before_a_request_lets_that_request_not_go() {
    let _turn = TURN.lock().await;
    let song = || goto(1, 2, "Song B");
    let slide = || goto(0, 2, "Song A");
    let (read, layout) = ("get_output", "get_show_layout");
    for (blank, to, ask) in [
        (false, song(), (read, 1)),
        (false, song(), (layout, 1)),
        (false, slide(), (read, 1)),
        (false, slide(), (layout, 1)),
        // The first read is the check for a hand move, the second one the driver's own.
        (false, Action::Blank, (read, 2)),
        (true, Action::Unblank, (read, 2)),
    ] {
        let room = Room::open().await;
        room.read_another_song().await;
        if blank {
            room.own(&Action::Blank).await.unwrap();
        }
        let requests = || (room.count("index_select_slide"), room.count("clear_slide"));
        let (up, before) = (room.stub.out(), requests());
        let what = format!("{to:?} {ask:?}");
        let moves = room.asking(to, By::Loop, ask).await;
        assert_eq!(room.stop().await, 3);
        holding(moves.await.unwrap());
        assert_eq!((room.stub.out(), requests()), (up, before), "{what}");
        assert_eq!(room.sent.lock().await.blank, blank, "{what}");
    }
}

/// The selection of the next song did not land, so voxxa asks once more what is up, and reads again before it
/// clears the screen. A STOP that comes in one of these two reads keeps the slide up.
#[tokio::test]
async fn a_stop_while_voxxa_asks_which_song_is_up_lets_no_clear_go() {
    let _turn = TURN.lock().await;
    // Before them come the check and the two reads that say that the selection did not land.
    for nth in [4, 5] {
        let room = Room::open().await;
        let old = room.stub.out();
        room.stub.state.lock().unwrap().reads = vec![old.clone(), old.clone(), old];
        let to = goto(1, 2, "Song B");
        let moves = room.asking(to, By::Loop, ("get_output", nth)).await;
        assert_eq!(room.stop().await, 3);
        assert!(moves.await.unwrap().is_err());
        assert_eq!(room.count("clear_slide"), 0, "{nth}");
        assert!(!room.sent.lock().await.blank);
    }
}

/// voxxa emptied the screen, and the next song's selection brings a slide up. A STOP that comes while voxxa reads
/// before its jump stops the jump, and leaves no empty screen in mind.
#[tokio::test]
async fn a_stop_during_the_read_before_the_jump_of_a_song_change_leaves_no_empty_screen_in_mind() {
    let _turn = TURN.lock().await;
    let room = Room::open().await;
    room.own(&Action::Blank).await.unwrap();
    // The check, the read that says that the song is up, and the jump's.
    let ask = ("get_output", 3);
    let moves = room.asking(goto(1, 2, "Song B"), By::Loop, ask);
    let moves = moves.await;
    assert_eq!(room.stop().await, 3);
    holding(moves.await.unwrap());
    let up = Some((SHOW_B.to_string(), LAYOUT_B.to_string(), 0));
    assert_eq!(room.stub.out(), up, "the selection, and no jump");
    assert!(!room.sent.lock().await.blank, "the slide is up");
}

/// voxxa emptied the screen, and FreeShow says after the next song's selection that it still is. A STOP that comes
/// in that time leaves the empty screen in mind: no slide came up.
#[tokio::test]
async fn a_stop_after_a_selection_that_did_not_land_leaves_the_empty_screen_in_mind() {
    let _turn = TURN.lock().await;
    let room = Room::open().await;
    room.own(&Action::Blank).await.unwrap();
    // The check, then the two reads that say that the selection did not land.
    room.stub.state.lock().unwrap().reads = vec![None; 4];
    let ask = ("get_output", 2);
    let moves = room.asking(goto(1, 2, "Song B"), By::Loop, ask);
    let moves = moves.await;
    assert_eq!(room.stop().await, 3);
    holding(moves.await.unwrap());
    assert!(room.sent.lock().await.blank, "the screen is empty still");
}

/// A STOP right after a person's own press does not take that press back: a song chip, a Blank, a Next and a Back
/// one go to their end.
#[tokio::test]
async fn a_stop_during_the_reads_of_a_persons_own_move_lets_it_go_on() {
    let _turn = TURN.lock().await;
    let up = |show: &str, layout: &str| Some((show.to_string(), layout.to_string(), 2));
    for (to, out) in [
        (goto(1, 2, "Song B"), up(SHOW_B, LAYOUT_B)),
        (Action::Blank, None),
    ] {
        let room = Room::open().await;
        let moves = room.asking(to, By::Hand, ("get_output", 1)).await;
        assert_eq!(room.stop().await, 3);
        moves.await.unwrap().unwrap();
        assert_eq!(room.stub.out(), out);
        assert_eq!(room.sent.lock().await.following(), 2);
    }
    for (delta, slide) in [(1, 2), (-1, 0)] {
        for ask in [("get_output", 1), ("get_show_layout", 1)] {
            let room = Room::open().await;
            room.follows().await;
            room.read_another_song().await;
            let person = room.clone();
            let step = async move { person.step(delta).await };
            let moves = room.slow(step, ask).await;
            assert_eq!(room.stop().await, 3);
            assert_eq!(moves.await.unwrap(), Ok(()), "{delta} {ask:?}");
            let out = Some((SHOW_A.to_string(), LAYOUT_A.to_string(), slide));
            assert_eq!(room.stub.out(), out, "{delta} {ask:?}");
            let sent = room.sent.lock().await;
            assert_eq!((sent.global, sent.following()), (Some(slide.into()), 2));
        }
    }
}
