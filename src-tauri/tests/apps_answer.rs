//! Every app the check knows can pass it. `answers()` of each driver against a stand-in on the
//! loopback, and what the check's Slides-app row and the start gate make of that answer. No real app,
//! no song: the stand-ins speak only the few lines the drivers ask for.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use voxxa_lib::gate::Following;
use voxxa_lib::gate::{allows, CHECK_TIMEOUT};
use voxxa_lib::position::manual::{answer, probed, step_on, timed_out};
use voxxa_lib::readiness::check::{evaluate, App, CanaryResult, Inputs};
use voxxa_lib::readiness::manifest::Diff;
use voxxa_lib::setsource::{install_on, may_refresh, BuiltSet, Slot};
use voxxa_lib::{drive, step, Action, Conductor, Sent, SmartConfig, Song};
use voxxa_lib::{make_controller, CtlError};
use voxxa_lib::{PresentationController, PresenterKind};

#[allow(dead_code)]
#[path = "common/http_app.rs"]
mod app;
use app::{connect, connected, Driver, Http, Reply, OPENSONG_IDLE, OPENSONG_SHOWS};

/// The limit OpenSong's `connect` and `answers()` share.
const STATUS_LIMIT: Duration = Duration::from_secs(2);

/// The check with all else green and the app's row from the driver's own answer, as `readiness::gui`
/// asks it (every app but FreeShow and the keys is `other` there): the row's code, and whether Start
/// Listening goes through.
async fn check(d: &dyn PresentationController) -> (u8, bool) {
    let inputs = Inputs {
        device: Some("Desk USB input".into()),
        devices: vec!["Desk USB input".into()],
        peak_db: Some(-12.0),
        floor_db: Some(-60.0),
        hum: None,
        app: App {
            kind: "other".into(),
            answering: Some(d.answers().await),
            ..Default::default()
        },
        songs: 5,
        plan_date_ok: Some(true),
        statuses: vec![0; 5],
        manifest: Some(Diff::default()),
        manifest_age_days: Some(1.0),
        hold: 0,
        sessions_writable: true,
        reports_writable: true,
        remote: false,
        reboot_pending: Some(false),
        vram_mib: Some(800),
        canary: Some(CanaryResult {
            pass_ms: Some(400),
            expected_ms: Some(420),
            actions_ok: true,
        }),
        set: None,
    };
    let report = evaluate(&inputs);
    assert_eq!(report.can_start, allows(&report.rows));
    let others = (report.rows.iter().enumerate()).filter(|(i, r)| *i != 1 && r.code != 0);
    assert_eq!(others.count(), 0, "all else is green");
    (report.rows[1].code, report.can_start)
}

const GREEN: (u8, bool) = (0, true);
/// "Isn't answering": red, and the big button is off.
const BLOCKED: (u8, bool) = (3, false);

const OPENSONG_UP: Reply = Reply::With(200, OPENSONG_IDLE);

#[tokio::test]
async fn opensong_answers_at_the_address_its_connect_asks() {
    let app = Http::start(OPENSONG_UP);
    let d = connected(PresenterKind::OpenSong, app.addr, Some("made-up-key")).await;
    assert!(d.answers().await);
    let ask = "POST /presentation/status with a key";
    assert_eq!(app.asks(), [ask, ask], "connect's ask, then the check's");
    assert!(!d.capabilities().can_query_state, "it still reads no slide");
    app.now(Reply::With(200, OPENSONG_SHOWS));
    assert!(d.answers().await, "a presentation runs");
}

/// OpenSong was closed and another program has its port: any web server says 404 or 200 there. Green
/// would allow the big button with nothing to move.
#[tokio::test]
async fn another_program_on_opensongs_port_does_not_answer_for_it() {
    let app = Http::start(OPENSONG_UP);
    let d = connected(PresenterKind::OpenSong, app.addr, None).await;
    let page = "<!DOCTYPE html><html><body>Hello</body></html>";
    for (status, body) in [
        (404, ""),
        (404, page),
        (200, page),
        (200, "{}"),
        (200, "<?xml version=\"1.0\"?><status>ok</status>"),
        (200, ""),
        (204, ""),
    ] {
        app.now(Reply::With(status, body));
        assert_eq!(check(d.as_ref()).await, BLOCKED, "{status} {body}");
    }
    app.now(OPENSONG_UP);
    assert_eq!(check(d.as_ref()).await, GREEN, "it is back");
}

/// The page shows what `connect` says, and voxxa keeps the driver it had.
#[tokio::test]
async fn opensongs_connect_fails_when_opensong_refuses_fails_or_is_gone() {
    let app = Http::start(OPENSONG_UP);
    let try_it = || connect(PresenterKind::OpenSong, app.addr, Some("made-up-key"));
    let fails = |(d, said): (Driver, Result<(), CtlError>)| {
        assert!(!d.is_connected(), "{said:?}");
        said.unwrap_err()
    };
    app.now(Reply::With(401, ""));
    assert!(matches!(fails(try_it().await), CtlError::AuthRequired));
    app.now(Reply::With(500, ""));
    assert!(matches!(fails(try_it().await), CtlError::Other(_)));
    app.now(Reply::Slow(2 * STATUS_LIMIT));
    assert!(matches!(fails(try_it().await), CtlError::Network(_)));
    app.now(Reply::With(404, ""));
    assert!(matches!(fails(try_it().await), CtlError::Other(_)));
    app.quit();
    assert!(matches!(fails(try_it().await), CtlError::Network(_)));
}

/// What the OpenSong stand-in below has: a set of three slides, its screen mode (N normal, B black, F
/// frozen, L logo) and whether a presentation runs.
struct OpenSong {
    slide: i32,
    mode: char,
    runs: bool,
}

/// An OpenSong, by the rules of its own code from 2.1.2 on and not by what the driver
/// sends: every POST needs its key (an empty one when it has none), a done action says `OK`, black is a
/// toggle, there is no slide before the first or after the last, and an address it does not know is a 404.
fn opensong(key: &'static str) -> (SocketAddr, Arc<Mutex<OpenSong>>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let app = Arc::new(Mutex::new(OpenSong {
        slide: 1,
        mode: 'N',
        runs: true,
    }));
    let now = app.clone();
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let head: Vec<String> = (lines.map_while(Result::ok))
                .take_while(|l| !l.is_empty())
                .collect();
            let sent = head
                .iter()
                .find_map(|l| l.strip_prefix("Authorization: Basic "));
            let (status, body) = now.lock().unwrap().say(&head[0], sent.unwrap_or("") == key);
            let len = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 {status} x\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n{body}"
            );
        }
    });
    (addr, app)
}

impl OpenSong {
    fn say(&mut self, ask: &str, key_fits: bool) -> (u16, String) {
        let (method, path) = ask.trim_end_matches(" HTTP/1.1").split_once(' ').unwrap();
        let (shown, no) = (self.slide, String::from("The requested action failed."));
        match path {
            _ if method == "POST" && !key_fits => return (401, "supply credentials".into()),
            "/presentation/status" => return (200, self.status()),
            _ if !self.runs => return (403, "There is no running presentation".into()),
            _ if method != "POST" => return (405, "use POST".into()),
            "/presentation/slide/next" => self.slide = (shown + 1).min(3),
            "/presentation/slide/previous" => self.slide = (shown - 1).max(1),
            "/presentation/screen/black" => self.mode = if self.mode == 'B' { 'N' } else { 'B' },
            "/presentation/screen/normal" => self.mode = 'N',
            _ => return (404, "The requested action is not available.".into()),
        }
        if path.contains("/slide/") && self.slide == shown {
            return (500, no);
        }
        (200, "OK".into())
    }
    fn status(&self) -> String {
        if !self.runs {
            return OPENSONG_IDLE.into();
        }
        let name = match self.mode {
            'B' => "black",
            'F' => "freeze",
            'L' => "logo",
            _ => "normal",
        };
        // A title with a capital B: only the mode says that the screen is black.
        OPENSONG_SHOWS
            .replace(
                "mode=\"N\">normal",
                &format!("mode=\"{}\">{name}", self.mode),
            )
            .replace("<title>t", "<title>B")
    }
}

const KEY: &str = "bWFkZS11cC1rZXk="; // made-up-key

#[tokio::test]
async fn opensong_moves_and_blanks_by_its_own_rules() {
    let (addr, app) = opensong(KEY);
    let d = connected(PresenterKind::OpenSong, addr, Some("made-up-key")).await;
    let shows = |slide, mode| {
        let app = app.lock().unwrap();
        assert_eq!((app.slide, app.mode), (slide, mode));
    };
    d.next_slide().await.unwrap();
    d.next_slide().await.unwrap();
    d.next_slide().await.unwrap_err(); // the last slide of the set
    d.prev_slide().await.unwrap();
    shows(2, 'N');
    d.blank().await.unwrap();
    shows(2, 'B');
    d.blank().await.unwrap();
    shows(2, 'B'); // a second Blank does not bring the words back
    d.unblank().await.unwrap();
    d.unblank().await.unwrap();
    shows(2, 'N');
    // The operator chose a mode in OpenSong: Blank always ends black, never with the words up.
    for mode in ['B', 'F', 'L'] {
        app.lock().unwrap().mode = mode;
        d.blank().await.unwrap();
        shows(2, 'B');
    }
    // Before the presentation starts OpenSong answers and moves nothing: each press says so.
    app.lock().unwrap().runs = false;
    assert!(d.answers().await);
    assert!(d.next_slide().await.is_err() && d.blank().await.is_err());
}

/// OpenSong 2.0 beta 2 takes `slide/next` for a slide's name and answers 200 with that slide: nothing
/// moved. Only `OK` is a move, or voxxa counts on while the screen stands still.
#[tokio::test]
async fn an_opensong_that_answers_and_does_nothing_is_an_error() {
    let app = Http::start(OPENSONG_UP);
    let d = connected(PresenterKind::OpenSong, app.addr, None).await;
    for r in [
        d.next_slide().await,
        d.prev_slide().await,
        d.unblank().await,
    ] {
        assert!(matches!(r, Err(CtlError::Other(_))), "{r:?}");
    }
    app.now(Reply::With(200, "OK"));
    d.next_slide().await.unwrap();
}

/// OpenSong looks at the key only when it is told to do something, so Connect has to ask that way: a wrong
/// key would show at the first slide of the service.
#[tokio::test]
async fn opensongs_connect_says_when_the_key_is_wrong_or_missing() {
    // An OpenSong without a key takes none, and refuses one.
    let (addr, _) = opensong("");
    connected(PresenterKind::OpenSong, addr, None).await;
    let (_, said) = connect(PresenterKind::OpenSong, addr, Some("made-up-key")).await;
    assert!(matches!(said, Err(CtlError::AuthRequired)), "{said:?}");
    let (addr, _) = opensong(KEY);
    for key in [Some("another-key"), Some(""), None] {
        let (d, said) = connect(PresenterKind::OpenSong, addr, key).await;
        assert!(
            matches!(said, Err(CtlError::AuthRequired)),
            "{key:?} {said:?}"
        );
        assert!(!d.is_connected(), "{key:?}");
    }
}

#[tokio::test]
async fn an_opensong_that_is_gone_slow_or_failing_does_not_answer() {
    let app = Http::start(OPENSONG_UP);
    let d = connected(PresenterKind::OpenSong, app.addr, None).await;
    for status in [500, 503, 401, 404] {
        app.now(Reply::With(status, OPENSONG_IDLE));
        assert!(!d.answers().await, "{status}");
    }
    for slow in [Reply::Slow, Reply::SlowBody] {
        app.now(slow(2 * STATUS_LIMIT));
        let asked = Instant::now();
        assert!(!d.answers().await, "slow");
        let took = asked.elapsed();
        assert!(
            took >= STATUS_LIMIT && took < STATUS_LIMIT * 3 / 2,
            "{took:?}"
        );
    }
    app.now(OPENSONG_UP);
    assert!(d.answers().await, "it is back");
    app.quit();
    assert!(!d.answers().await, "gone");
    let never = make_controller(PresenterKind::OpenSong);
    assert!(!never.answers().await, "not connected: no answer");
}

#[tokio::test]
async fn start_goes_through_with_opensong_up_and_is_blocked_with_it_gone() {
    let app = Http::start(OPENSONG_UP);
    let d = connected(PresenterKind::OpenSong, app.addr, None).await;
    assert_eq!(check(d.as_ref()).await, GREEN);
    app.quit();
    assert_eq!(check(d.as_ref()).await, BLOCKED);
}

/// Refresh from FreeShow leaves the set as it was while another app is connected, also one that answers:
/// a rebuild there would drop what the set knows of FreeShow's shows.
#[tokio::test]
async fn an_answering_app_that_is_not_freeshow_refreshes_no_set() {
    let opensong = (PresenterKind::OpenSong, OPENSONG_IDLE, OPENSONG_IDLE);
    for (kind, hello, up) in [opensong, PROPRESENTER_7_9, OPENLP] {
        let app = Http::start(Reply::With(200, hello));
        let d = connected(kind, app.addr, None).await;
        app.now(Reply::With(200, up));
        assert!(d.answers().await, "{kind:?}");
        let kept = Err("FreeShow isn't answering, so I kept the set as it was.".into());
        assert_eq!(
            may_refresh(d.as_ref(), Following::Off).await,
            kept,
            "{kind:?}"
        );
    }
}

/// What the app says to `connect`, and to the check while it is up.
type Stand = (PresenterKind, &'static str, &'static str);
const PROPRESENTER_7_9: Stand = (
    PresenterKind::ProPresenter7Rest,
    r#"{"name":"stand-in","version":"7.9"}"#,
    r#"{"presentation_index":{"index":1,"presentation_id":{"uuid":"u","name":"n","index":0}}}"#,
);
const OPENLP_POLL: &str = r#"{"results":{"slide":1,"item":"i","blank":false}}"#;
const OPENLP: Stand = (PresenterKind::OpenLpV2, OPENLP_POLL, OPENLP_POLL);

/// ProPresenter and OpenLP answer when their slide can be read (FreeShow's own row is
/// `tests/freeshow.rs`, `freeshow_answers_while_the_output_is_cleared`).
#[tokio::test]
async fn propresenter_7_9_and_openlp_answer_as_they_did() {
    for (kind, hello, up) in [PROPRESENTER_7_9, OPENLP] {
        let app = Http::start(Reply::With(200, hello));
        let d = connected(kind, app.addr, None).await;
        app.now(Reply::With(200, up));
        assert!(d.answers().await, "{kind:?}");
        assert_eq!(check(d.as_ref()).await, GREEN, "{kind:?}");
        for down in [
            Reply::With(404, ""),
            Reply::With(500, ""),
            Reply::With(200, "no json"),
        ] {
            app.now(down);
            assert!(!d.answers().await, "{kind:?}");
        }
        app.quit();
        assert_eq!(check(d.as_ref()).await, BLOCKED, "{kind:?}");
    }
}

// --- A key without an answer in time ---

/// Longer than a driver waits for an answer.
const LATE: Duration = Duration::from_secs(4);
/// OpenSong's and OpenLP's answer to a key that they did.
const DONE: Reply = Reply::With(200, "OK");

/// The listening loop's own move to slide `n` of the one song, and what came of it.
async fn auto(d: &dyn PresentationController, sent: &mut Sent, n: usize) -> Result<(), String> {
    let to = Action::Goto {
        song_index: 0,
        slide_in_song: n,
        global_index: n,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: "Alpha Hymn".into(),
    };
    let r = drive(d, sent, &to, false, false, None).await;
    r.map_err(|e| e.to_string())
}

/// An app that takes only Next and Back, with the first slide up.
async fn first_slide_up(kind: PresenterKind) -> (Http, Driver, Sent) {
    let app = Http::start(DONE);
    let d = connected(kind, app.addr, None).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0).await.unwrap();
    (app, d, sent)
}

/// How many times the app was told Next: also one that it answered too late has arrived.
fn nexts(app: &Http) -> usize {
    app.asks().iter().filter(|a| a.ends_with("/next")).count()
}

/// The next slide is sung, and the app does the Next and says so too late.
async fn a_late_next(kind: PresenterKind, late: Reply) -> (Http, Driver, Sent, Result<(), String>) {
    let (app, d, mut sent) = first_slide_up(kind).await;
    app.now(late);
    let r = auto(d.as_ref(), &mut sent, 1).await;
    assert!(timed_out(&r), "{kind:?}: {r:?}");
    app.now(DONE);
    (app, d, sent, r)
}

async fn a_late_next_is_not_sent_twice(kind: PresenterKind, late: Reply) {
    let (app, d, mut sent, _) = a_late_next(kind, late).await;
    assert_eq!(sent.global, Some(0), "counted to the last answered key");
    assert!(sent.position_uncertain(), "{kind:?}");
    // The app is quick again, and the same slide is still sung.
    assert!(auto(d.as_ref(), &mut sent, 1).await.is_err());
    assert_eq!(nexts(&app), 1, "{kind:?}: two slides for one");
}

#[tokio::test]
async fn a_next_that_opensong_took_but_answered_late_is_not_sent_twice() {
    a_late_next_is_not_sent_twice(PresenterKind::OpenSong, Reply::Slow(LATE)).await;
    a_late_next_is_not_sent_twice(PresenterKind::OpenSong, Reply::SlowBody(LATE)).await;
}

#[tokio::test]
async fn a_next_that_openlp_took_but_answered_late_is_not_sent_twice() {
    a_late_next_is_not_sent_twice(PresenterKind::OpenLpV2, Reply::Slow(LATE)).await;
}

#[tokio::test]
async fn a_person_confirms_and_voxxa_goes_on() {
    for kind in [PresenterKind::OpenSong, PresenterKind::OpenLpV2] {
        let (app, d, mut sent, r) = a_late_next(kind, Reply::Slow(LATE)).await;
        // The probe's short hold is lifted by the probe alone, and it has no line to these apps.
        let pres = tokio::sync::Mutex::new(d);
        assert!(!probed(&pres, &r).await, "{kind:?}: nothing would lift it");
        // "Is this line on the screen right now?" "No, it's ahead." The card asks about the next line: "Yes."
        assert!(sent.resume(0, 1) && sent.resume(1, 0));
        auto(pres.lock().await.as_ref(), &mut sent, 2)
            .await
            .unwrap();
        assert_eq!((nexts(&app), sent.global), (2, Some(2)), "{kind:?}");
    }
}

#[tokio::test]
async fn a_persons_next_does_not_tell_whether_the_late_one_arrived() {
    let (app, d, sent, _) = a_late_next(PresenterKind::OpenSong, Reply::Slow(LATE)).await;
    let song: Song = serde_json::from_value(serde_json::json!({ "title": "Alpha Hymn", "slides": [
        { "id": 0, "text": "alpha bravo" }, { "id": 1, "text": "golf hotel" },
        { "id": 2, "text": "kilo lima" }, { "id": 3, "text": "oscar papa" }
    ] }))
    .unwrap();
    let mut conductor = Conductor::new(vec![song], SmartConfig::default());
    conductor.jump_to_song(0, Instant::now());
    let parts = (
        tokio::sync::Mutex::new(Some(conductor)),
        tokio::sync::Mutex::new(sent),
    );
    let pres = tokio::sync::Mutex::new(d);
    // The late Next arrived: slide 1 is up and voxxa counts 0. The person's own Next goes out, one key.
    let (r, _) = step_on(&pres, (&parts.0, &parts.1), 1, false).await;
    assert_eq!((r, nexts(&app)), (Ok(()), 2));
    // Now slide 2 is up and voxxa counts 1. Slide 3 is sung: from its count voxxa would send two.
    let (d, mut sent) = (pres.into_inner(), parts.1.into_inner());
    assert!(auto(d.as_ref(), &mut sent, 3).await.is_err());
    assert_eq!(nexts(&app), 2, "a wrong slide from a wrong count");
    assert!(sent.resume(1, 1) && sent.resume(2, 0));
    auto(d.as_ref(), &mut sent, 3).await.unwrap();
    assert_eq!((nexts(&app), sent.global), (3, Some(3)));
}

/// Nobody can count how many late keys arrived, or whether a person moved the slide in between. So "ahead"
/// and "behind" move the count by one line and the card asks about that line, until it is the one that is up.
#[tokio::test]
async fn after_late_keys_the_card_asks_until_a_person_says_yes() {
    let (app, d, mut sent, _) = a_late_next(PresenterKind::OpenSong, Reply::Slow(LATE)).await;
    app.now(Reply::Slow(LATE));
    assert!(step(d.as_ref(), &mut sent, 1, false).await.is_err());
    app.now(DONE);
    // Both arrived: slide 2 is up, and voxxa counts 0.
    assert_eq!((nexts(&app), sent.global), (2, Some(0)));
    for counted in [1, 2] {
        assert!(sent.resume(counted - 1, 1), "No, it's ahead");
        assert_eq!(sent.global, Some(counted));
        assert!(sent.position_uncertain(), "is slide {counted} up?");
        assert!(auto(d.as_ref(), &mut sent, 3).await.is_err());
    }
    assert!(sent.resume(2, 0), "Yes");
    auto(d.as_ref(), &mut sent, 3).await.unwrap();
    assert_eq!((nexts(&app), sent.global), (3, Some(3)));
}

/// The first slide of the set and "behind": there is no line before it, but every answer still counts, so a
/// person gets back to a line of the set, and "Yes" ends the doubt wherever the count is.
#[tokio::test]
async fn an_answer_that_leaves_the_set_can_be_taken_back() {
    let (_app, _d, mut sent, _) = a_late_next(PresenterKind::OpenSong, Reply::Slow(LATE)).await;
    assert!(sent.resume(0, -1));
    assert_eq!((sent.global, sent.position_uncertain()), (Some(-1), true));
    let mut there = sent;
    assert!(there.resume(-1, 0) && !there.position_uncertain());
    assert!(sent.resume(-1, 1) && sent.resume(0, 0));
    assert_eq!((sent.global, sent.position_uncertain()), (Some(0), false));
}

/// The card asks about one line, and the answer is about that one. A Next that came in between moved the
/// count, so the answer changes nothing, and the card asks again, about the count of now.
#[tokio::test]
async fn an_answer_about_another_slide_than_the_one_counted_now_changes_nothing() {
    let (_app, d, mut sent, _) = a_late_next(PresenterKind::OpenSong, Reply::Slow(LATE)).await;
    let asked = 0;
    step(d.as_ref(), &mut sent, 1, false).await.unwrap();
    for delta in [0, 1, -1] {
        assert!(!sent.resume(asked, delta), "{delta}");
        assert_eq!((sent.global, sent.position_uncertain()), (Some(1), true));
    }
    assert!(sent.resume(1, 0));
    assert_eq!((sent.global, sent.position_uncertain()), (Some(1), false));
}

/// "Yes" is about the screen of the moment it was given. Meanwhile a person's own Next was on its way, and that one
/// ends without an answer in time: whether it arrived nobody knows, so the doubt goes on, and the card asks again.
#[tokio::test]
async fn a_yes_while_a_persons_next_is_on_its_way_does_not_end_the_doubt_after_it() {
    let (app, d, sent, _) = a_late_next(PresenterKind::OpenSong, Reply::Slow(LATE)).await;
    app.now(Reply::Slow(LATE));
    let (pres, sent) = (tokio::sync::Mutex::new(d), tokio::sync::Mutex::new(sent));
    let conductor = tokio::sync::Mutex::new(None);
    let ((next, _), yes) = tokio::join!(step_on(&pres, (&conductor, &sent), 1, false), async {
        while nexts(&app) < 2 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        answer(&sent, 0, 0)
    });
    assert!(next.is_err());
    {
        let sent = sent.lock().await;
        assert_eq!((sent.global, sent.position_uncertain()), (Some(0), true));
    }
    assert!(!yes, "it changed nothing");
    // The card asks again, and with nothing on its way the answers count.
    assert!(answer(&sent, 0, 1) && answer(&sent, 1, 0));
    assert!(!sent.lock().await.position_uncertain());
}

#[tokio::test]
async fn a_persons_next_without_an_answer_confirms_nothing() {
    let (app, d, mut sent) = first_slide_up(PresenterKind::OpenSong).await;
    app.now(Reply::Slow(LATE));
    assert!(step(d.as_ref(), &mut sent, 1, false).await.is_err());
    assert_eq!((sent.global, sent.position_uncertain()), (Some(0), true));
    // Another app was told nothing yet, so there the next press confirms as always.
    app.now(DONE);
    sent.reconnect();
    step(d.as_ref(), &mut sent, 1, false).await.unwrap();
    assert!(!sent.position_uncertain());
}

#[tokio::test]
async fn a_late_key_leaves_no_doubt_about_a_count_that_is_not_there() {
    // The question about the line on the screen needs a slide that voxxa counts: a doubt without
    // one could never end. Before the first slide a person's Next is a key like any other.
    let app = Http::start(DONE);
    let d = connected(PresenterKind::OpenSong, app.addr, None).await;
    let mut sent = Sent::default();
    app.now(Reply::Slow(LATE));
    assert!(step(d.as_ref(), &mut sent, 1, false).await.is_err());
    assert_eq!((sent.global, sent.position_uncertain()), (None, false));

    // Other songs go in: the count is gone, and the doubt with it, at a person's next move.
    let (_app, d, sent, _) = a_late_next(PresenterKind::OpenSong, Reply::Slow(LATE)).await;
    assert!(sent.position_uncertain());
    let (conductor, sent) = (tokio::sync::Mutex::new(None), tokio::sync::Mutex::new(sent));
    let song: Song = serde_json::from_value(serde_json::json!({ "title": "Bravo Hymn",
        "slides": [{ "id": 0, "text": "sierra tango" }] }))
    .unwrap();
    let set = BuiltSet::plain(vec![song]);
    let cfg = SmartConfig::default();
    install_on(
        &Slot::default(),
        (&conductor, &sent),
        set,
        Vec::new(),
        cfg,
        false,
    )
    .await;
    let mut sent = sent.into_inner();
    step(d.as_ref(), &mut sent, 1, false).await.unwrap();
    assert!(!sent.position_uncertain());
}

#[tokio::test]
async fn a_refused_connection_is_still_certain() {
    for kind in [PresenterKind::OpenSong, PresenterKind::OpenLpV2] {
        let (app, d, mut sent) = first_slide_up(kind).await;
        app.quit();
        let r = auto(d.as_ref(), &mut sent, 1).await;
        assert!(r.is_err() && !timed_out(&r), "{kind:?}: {r:?}");
        assert!(!sent.position_uncertain(), "{kind:?}: no key arrived");
    }
}

#[tokio::test]
async fn a_jump_that_propresenter_answered_late_goes_again_and_marks_nothing() {
    let (kind, hello, _) = PROPRESENTER_7_9;
    let app = Http::start(Reply::With(200, hello));
    let d = connected(kind, app.addr, None).await;
    let mut sent = Sent::default();
    (sent.global, sent.song) = (Some(0), Some(0));
    app.now(Reply::Slow(LATE));
    let r = auto(d.as_ref(), &mut sent, 1).await;
    assert!(timed_out(&r), "{r:?}");
    assert!(!sent.position_uncertain(), "a number, so no slide too many");
    app.now(Reply::With(200, ""));
    auto(d.as_ref(), &mut sent, 1).await.unwrap();
    let jump = "GET /v1/presentation/active/1/trigger";
    assert_eq!(app.asks()[1..], [jump, jump]);
}

// --- ProPresenter 6 and 7.0 to 7.8: the WebSocket remote ---

/// How the stand-in ProPresenter leaves.
#[derive(Clone, Copy, Debug)]
enum Leave {
    /// It says goodbye: a Close frame.
    Close,
    /// The program ends: Windows closes its connection, with no word on the WebSocket.
    End,
}

/// ProPresenter's answers to the password, and a word about its slides that it sends unasked.
const LET_IN: &str = r#"{"action":"authenticate","authenticated":1}"#;
const REFUSED: &str = r#"{"action":"authenticate","authenticated":0,"error":"wrong"}"#;
const UNASKED: &str = r#"{"action":"presentationSlideIndex","slideIndex":"0"}"#;

/// A ProPresenter that takes one remote, checks its protocol number, says these lines, and leaves when told.
async fn propresenter(
    protocol: &'static str,
    says: &'static [&'static str],
) -> (SocketAddr, tokio::sync::oneshot::Sender<Leave>) {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await;
    let listener = listener.unwrap();
    let addr = listener.local_addr().unwrap();
    let (leave, left) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        drop(listener);
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        let hello = ws.next().await.unwrap().unwrap().into_text().unwrap();
        let hello: serde_json::Value = serde_json::from_str(&hello).unwrap();
        assert_eq!(hello["protocol"], protocol);
        for line in says {
            ws.send(Message::Text((*line).into())).await.unwrap();
        }
        if let Ok(Leave::Close) = left.await {
            let _ = ws.close(None).await;
            // It stays up without the remote: only the Close frame can have told the driver.
            tokio::time::sleep(CHECK_TIMEOUT).await;
        }
    });
    (addr, leave)
}

/// Its unasked words are no answer to the password: the driver reads on to the answer, yes or no.
#[tokio::test]
async fn an_older_propresenter_may_speak_of_its_slides_before_it_answers_the_password() {
    for (kind, protocol) in [
        (PresenterKind::ProPresenter6Ws, "600"),
        (PresenterKind::ProPresenter7Ws, "701"),
    ] {
        let (addr, _open) = propresenter(protocol, &[UNASKED, LET_IN]).await;
        let (d, said) = connect(kind, addr, Some("stub-password")).await;
        assert!(said.is_ok(), "{kind:?}: {said:?}");
        assert!(d.answers().await, "{kind:?}");

        let (addr, _open) = propresenter(protocol, &[UNASKED, REFUSED]).await;
        let (_, said) = connect(kind, addr, Some("stub-password")).await;
        assert!(
            matches!(said, Err(CtlError::AuthRequired)),
            "{kind:?}: {said:?}"
        );
    }
}

#[tokio::test]
async fn an_older_propresenter_answers_while_its_connection_is_open() {
    for (kind, protocol) in [
        (PresenterKind::ProPresenter6Ws, "600"),
        (PresenterKind::ProPresenter7Ws, "701"),
    ] {
        assert!(
            !make_controller(kind).answers().await,
            "{kind:?}: unconnected"
        );
        for leave in [Leave::Close, Leave::End] {
            let (addr, tell) = propresenter(protocol, &[LET_IN]).await;
            let mut d = connected(kind, addr, None).await;
            assert!(!d.capabilities().can_query_state, "it still reads no slide");
            // Open and silent for a while: still an answer. The stand-in reads nothing after the
            // sign-in, so this is also a ProPresenter that hangs: a press to it is taken for done and
            // the row stays green. A known limit.
            d.next_slide().await.unwrap();
            tokio::time::sleep(Duration::from_millis(300)).await;
            assert_eq!(check(d.as_ref()).await, GREEN, "{kind:?} {leave:?}");
            tell.send(leave).unwrap();
            // Nothing is sent to it: the driver hears of the close by reading.
            let closed = Instant::now();
            while d.answers().await {
                assert!(
                    closed.elapsed() < Duration::from_secs(1),
                    "{kind:?} {leave:?}"
                );
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            assert_eq!(check(d.as_ref()).await, BLOCKED, "{kind:?} {leave:?}");
            d.disconnect().await.unwrap();
            assert!(!d.answers().await, "{kind:?}: disconnected");
        }
    }
}
