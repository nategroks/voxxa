//! The FreeShow driver against the in-process stub: the
//! driver, the show-list parser, an operator's song change, and the kit binding
//! kept in step with the driver. No FreeShow, no model, nothing but loopback:
//! nothing here can reach a real install.

use serde_json::{json, Value};
use std::time::Duration;
use voxxa_lib::position::manual::{probed, refused};
use voxxa_lib::position::{Answer, PingError, TIMEOUT_MSG};
use voxxa_lib::session::refusal_code;
use voxxa_lib::Action::{Blank, Unblank};
use voxxa_lib::{
    drive, init_logger, make_controller, recent_log, Action, PresentationController,
    PresenterConfig, PresenterKind, Sent,
};

#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, LAYOUT_A, LAYOUT_B, LAYOUT_C, SENTINEL, SHOW_A, SHOW_B, SHOW_C, SHOW_D};

const PASSWORD: &str = "stub-password";
/// The amber ask and the red sentence, word for word.
const DIFFERENT_SLIDE: &str = "FreeShow shows a different slide.";
const NO_PASSWORD: &str = "FreeShow's API has no password. Set one in Settings → Connections.";
/// What the driver must never call.
const NEVER_CALL: [&str; 8] = [
    "get_output_slide_text",
    "get_output_group_name",
    "get_plain_text",
    "get_slide",
    "start_slide_recording",
    "send_rest_command",
    "emit_action",
    "set_plain_text",
];
/// Everything the driver may send. `restore_output` is not among them.
const ALLOWED: [&str; 8] = [
    "get_output",
    "get_shows",
    "get_show_layout",
    "get_show",
    "index_select_slide",
    "next_slide",
    "previous_slide",
    "clear_slide",
];

fn config(stub: &Stub, password: Option<&str>, require_password: Option<bool>) -> PresenterConfig {
    PresenterConfig {
        host: Some(stub.host()),
        port: Some(stub.port()),
        password: password.map(String::from),
        require_password,
        ..Default::default()
    }
}

async fn connected(stub: &Stub) -> Box<dyn PresentationController> {
    let mut d = make_controller(PresenterKind::FreeShow);
    d.connect(config(stub, Some(PASSWORD), None)).await.unwrap();
    assert!(d.is_connected());
    d
}

/// Goto as the conductor emits it for setlist.example.json (the stub's show
/// names): Song A 4 slides, Song B 4, Song C 5.
fn goto(song: usize, slide: usize) -> Action {
    let (offset, title) = [(0, "Song A"), (4, "Song B"), (8, "Song C with a Chorus")][song];
    Action::Goto {
        song_index: song,
        slide_in_song: slide,
        global_index: offset + slide,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: title.into(),
    }
}

/// The slide count the setlist defines per song.
const DEFINED: [usize; 3] = [4, 4, 5];

/// A conductor move: not focused, not an operator action, bounded by the
/// song's defined slide count as `commands::dispatch` passes it.
async fn auto(
    p: &dyn PresentationController,
    sent: &mut Sent,
    song: usize,
    slide: usize,
) -> Result<(), String> {
    drive(
        p,
        sent,
        &goto(song, slide),
        false,
        false,
        Some(DEFINED[song]),
    )
    .await
    .map_err(|e| e.to_string())
}

/// A scripted session over every driver method.
async fn session(p: &dyn PresentationController) {
    let mut sent = Sent::default();
    auto(p, &mut sent, 1, 0).await.unwrap();
    auto(p, &mut sent, 1, 1).await.unwrap();
    p.next_slide().await.unwrap();
    p.prev_slide().await.unwrap();
    p.blank().await.unwrap();
    p.unblank().await.unwrap();
    p.current_state().await.unwrap();
    assert!(!p.select_presentation("No Such Song", false).await.unwrap());
    drive(p, &mut sent, &goto(0, 2), false, true, None)
        .await
        .unwrap();
}

#[tokio::test]
async fn freeshow_goto_sends_top_level_fields_and_one_based_index() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    d.goto_slide(3).await.unwrap();
    d.goto_slide(0).await.unwrap();
    let selects = stub.selects();
    assert_eq!(selects.len(), 2);
    assert_eq!(
        selects[0],
        json!({ "action": "index_select_slide", "showId": SHOW_A, "layoutId": LAYOUT_A, "index": 4 })
    );
    assert!(selects[0].get("data").is_none(), "no data key, ever");
    assert_eq!(selects[1]["index"], 1, "voxxa's slide 0 is 1 on the wire");
    assert!(stub.requests().iter().all(|r| r.body.get("data").is_none()));
}

#[tokio::test]
async fn freeshow_readback_index_is_zero_based() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    d.goto_slide(3).await.unwrap();
    assert_eq!(stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 3)));
    let state = d.current_state().await.unwrap();
    assert_eq!(state.slide_index, Some(3));
    assert_eq!(state.presentation_id.as_deref(), Some(SHOW_A));
    assert_eq!(state.presentation_name, None, "ids only");
}

#[tokio::test]
async fn freeshow_goto_verifies_and_flags_uncertain_on_mismatch() {
    for locked in [false, true] {
        let mut st = State::with_password(PASSWORD);
        if locked {
            st.locked = true;
        } else {
            st.land_on = Some(1);
        }
        let stub = Stub::start(st);
        let d = connected(&stub).await;
        let mut sent = Sent::default();
        let err = auto(d.as_ref(), &mut sent, 0, 3).await.unwrap_err();
        assert_eq!(err, DIFFERENT_SLIDE, "locked {locked}");
        assert!(sent.position_uncertain(), "locked {locked}");
        assert_eq!((sent.global, sent.song), (None, None), "nothing recorded");
        let sent_before = stub.selects().len();
        let err = auto(d.as_ref(), &mut sent, 0, 2).await.unwrap_err();
        assert!(err.contains("by hand"), "{err}");
        assert_eq!(
            stub.selects().len(),
            sent_before,
            "the next automatic Goto sends nothing"
        );
    }
}

#[tokio::test]
async fn freeshow_goto_without_an_answer_claims_no_wrong_slide_and_is_not_sent_again() {
    let mut st = State::with_password(PASSWORD);
    // The song select is move 1 and answers at once; the jump is move 2 and
    // every read from it on is held past the 750 ms verify timeout.
    st.delay = Duration::from_millis(1500);
    st.delay_from_move = 2;
    let stub = Stub::start(st);
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 3).await.unwrap();
    assert!(!sent.position_uncertain());
    assert_eq!(stub.selects().len(), 2, "one select, one jump, no retry");
    let err = auto(d.as_ref(), &mut sent, 0, 2).await.unwrap_err();
    assert!(err.contains(TIMEOUT_MSG), "{err}");
    assert_eq!(stub.selects().len(), 2, "no answer: nothing sent");
}

#[tokio::test]
async fn freeshow_goto_always_names_show_and_layout() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 1, 0).await.unwrap();
    auto(d.as_ref(), &mut sent, 1, 2).await.unwrap();
    d.goto_slide(1).await.unwrap();
    drive(d.as_ref(), &mut sent, &goto(0, 0), false, true, None)
        .await
        .unwrap();
    let selects = stub.selects();
    assert_eq!(selects.len(), 6);
    let (jumps, song_selects): (Vec<&Value>, Vec<&Value>) =
        selects.iter().partition(|b| b.get("layoutId").is_some());
    // Every jump names the show and the layout read back from the output;
    // the two song selects name the show and its first slide and
    // let FreeShow 1.6.7 pick that show's active layout.
    assert_eq!(jumps.len(), 4);
    for b in &jumps {
        let (show, layout) = (
            b["showId"].as_str().unwrap(),
            b["layoutId"].as_str().unwrap(),
        );
        assert!(!show.is_empty() && !layout.is_empty(), "{b}");
        assert_eq!(layout, if show == SHOW_A { LAYOUT_A } else { LAYOUT_B });
    }
    assert_eq!(song_selects.len(), 2);
    assert_eq!(
        song_selects[0],
        &json!({ "action": "index_select_slide", "showId": SHOW_B, "index": 1 })
    );
    assert_eq!(song_selects[1]["showId"], SHOW_A);
}

#[tokio::test]
async fn freeshow_never_calls_text_getters() {
    init_logger();
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    session(d.as_ref()).await;
    let actions = stub.actions();
    assert!(actions.len() > 10, "{actions:?}");
    for a in &actions {
        assert!(!NEVER_CALL.contains(&a.as_str()), "{a} was sent");
        assert!(
            ALLOWED.contains(&a.as_str()),
            "{a} is not on the driver's list"
        );
    }
    // The stub plants a sentinel word where slide words would be; the log
    // sink never sees it.
    assert!(stub::GET_OUTPUT.contains(SENTINEL) && stub::GET_SHOWS.contains(SENTINEL));
    assert!(!recent_log().join("\n").contains(SENTINEL));
}

#[tokio::test]
async fn freeshow_show_list_body_never_written() {
    // `get_shows` goes through the id-and-name parser; the raw
    // body (the sentinel stands for any text it carries) reaches no log line,
    // and the driver writes no file. The ids stay out of the log too.
    init_logger();
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    assert!(d.select_presentation("Song B", false).await.unwrap());
    // `get_show` goes through the same door. The show's words (the
    // lines the stub serves), its notes and its meta (the sentinel) stay
    // out of the log; only a count is written.
    let shows = d.show_slides("Song B").await.unwrap().unwrap();
    assert_eq!(shows.slides.len(), 4);
    let log = recent_log().join("\n");
    assert!(
        log.contains("[FREESHOW] connected to"),
        "the sink is captured"
    );
    assert!(log.contains("[FREESHOW] show_slides 4 slides"));
    assert!(!log.contains(SENTINEL));
    assert!(!log.contains(SHOW_A) && !log.contains(SHOW_B));
    assert!(!log.contains("Song B"), "the title is never logged");
    for line in shows.slides.iter().flat_map(|s| s.text.lines()) {
        assert!(
            !line.is_empty() && !log.contains(line),
            "a slide line in the log"
        );
    }
    assert!(
        !log.contains(stub::STAMP),
        "the stamp is a value, not a log line"
    );
}

#[tokio::test]
async fn freeshow_show_slides_flattens_children_after_their_parent() {
    // The flattened active layout as `ref()` builds it (`shows.ts:393-459`):
    // a parent, then its children, each one index; a child inherits the parent's
    // group; the stamp and the fingerprint come back; the count is the layout
    // length `goto_slide` bounds by, so no `get_show_layout` follows it.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let b = d.show_slides("Song B").await.unwrap().unwrap();
    assert_eq!(
        (b.show_id.as_str(), b.layout_id.as_str()),
        (SHOW_B, LAYOUT_B)
    );
    let indices: Vec<u32> = b.slides.iter().map(|s| s.app_index).collect();
    assert_eq!(indices, [0, 1, 2, 3]);
    let groups: Vec<Option<&str>> = b.slides.iter().map(|s| s.group.as_deref()).collect();
    assert_eq!(
        groups,
        [
            Some("Verse 1"),
            Some("Verse 1"),
            Some("Verse 2"),
            Some("Verse 2")
        ],
        "a child inherits its parent's group"
    );
    assert!(b
        .slides
        .iter()
        .all(|s| s.text.lines().count() == 2 && !s.disabled));
    assert_eq!(
        b.slides[1].text.lines().next(),
        Some("Aqi iji, xuj uza ove zurema lakoves amepej nudodo ziz dakakama"),
        "the child's own text, in its place after the parent"
    );
    assert_eq!(b.formatted.as_deref(), Some(stub::STAMP));
    assert_eq!(b.fingerprint.len(), 64);
    assert!(b.fingerprint.chars().all(|c| c.is_ascii_hexdigit()));
    // The count bounds the jump: slide 5 of a 4-entry show is refused
    // with no `get_show_layout`, the array is the one `get_show` gave.
    assert!(d.select_presentation("Song B", false).await.unwrap());
    let err = d.goto_slide(4).await.unwrap_err();
    assert_eq!(err.to_string(), "FreeShow's show has no such slide.");
    let count = |a: &str| stub.actions().iter().filter(|x| *x == a).count();
    assert_eq!((count("get_show_layout"), count("get_show")), (0, 1));
    // An unformatted show: the refrain's group, a 4-line slide, a disabled last
    // entry that keeps its index, no stamp.
    let c = d
        .show_slides("Song C with a Chorus")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(c.slides.len(), 5);
    assert_eq!(c.slides[2].group.as_deref(), Some("Refrain"));
    assert_eq!(c.slides[3].text.lines().count(), 4);
    assert!(c.slides[4].disabled && !c.slides[3].disabled);
    assert_eq!((c.slides[4].app_index, c.formatted), (4, None));
    assert_ne!(c.fingerprint, b.fingerprint);
    // An edit in FreeShow changes the fingerprint and nothing else voxxa keeps.
    stub.state.lock().unwrap().extra_line = Some(SHOW_C.into());
    let c2 = d
        .show_slides("Song C with a Chorus")
        .await
        .unwrap()
        .unwrap();
    assert_ne!(c2.fingerprint, c.fingerprint);
    assert_eq!(c2.slides[0].text.lines().count(), 3);
    assert_eq!(c2.slides.len(), 5);
    // No show, or two shows, for a title: `None` and no request.
    let before = stub.requests().len();
    assert_eq!(d.show_slides("No Such Song").await.unwrap(), None);
    assert_eq!(d.show_slides("Song C").await.unwrap(), None);
    assert_eq!(stub.requests().len(), before);
}

#[tokio::test]
async fn freeshow_answers_while_the_output_is_cleared() {
    // An open FreeShow whose output is cleared
    // answers `get_output` with no slide. The probe reads "answering"; the
    // follower still has no slide to stand on (`current_state` keeps NO_SLIDE).
    let mut st = State::with_password(PASSWORD);
    st.out = None;
    let stub = Stub::start(st);
    let d = connected(&stub).await;
    assert!(d.answers().await);
    assert!(d.current_state().await.is_err());
    let unconnected = make_controller(PresenterKind::FreeShow);
    assert!(!unconnected.answers().await, "not connected: no answer");
}

#[tokio::test]
async fn freeshow_token_only_in_authorization_header_and_never_logged() {
    init_logger();
    let token = "tok-9f3-never-logged";
    let stub = Stub::start(State::with_password(token));
    let mut d = make_controller(PresenterKind::FreeShow);
    d.connect(config(&stub, Some(token), None)).await.unwrap();
    session(d.as_ref()).await;
    let requests = stub.requests();
    assert!(requests.len() > 10);
    assert_eq!(
        requests[0].header("authorization"),
        None,
        "the open-API probe"
    );
    for r in &requests[1..] {
        assert_eq!(
            r.header("authorization"),
            Some(format!("Bearer {token}").as_str())
        );
    }
    for r in &requests {
        assert!(!r.path.contains(token) && !r.body.to_string().contains(token));
        for line in r.raw.lines().filter(|l| l.contains(token)) {
            assert!(line.to_lowercase().starts_with("authorization:"), "{line}");
        }
    }
    let log = recent_log().join("\n");
    assert!(log.contains("[FREESHOW]"), "the sink is captured");
    assert!(!log.contains(token));
    // A wrong password: the refusal names neither password.
    let mut d = make_controller(PresenterKind::FreeShow);
    let err = d
        .connect(config(&stub, Some("other-pw"), None))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "authentication required");
    assert!(!d.is_connected());
    assert!(!recent_log().join("\n").contains("other-pw"));
}

#[tokio::test]
async fn freeshow_open_api_is_refused_by_default() {
    let stub = Stub::start(State::default());
    let mut d = make_controller(PresenterKind::FreeShow);
    let err = d
        .connect(config(&stub, Some(PASSWORD), None))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), NO_PASSWORD);
    assert!(!d.is_connected());
    let probe = stub.requests();
    assert_eq!(probe.len(), 1, "one probe, nothing after the refusal");
    assert_eq!(probe[0].action(), "get_output");
    assert_eq!(probe[0].header("authorization"), None);
    // The same with `require_password` false: connects and moves.
    let mut d = make_controller(PresenterKind::FreeShow);
    d.connect(config(&stub, None, Some(false))).await.unwrap();
    assert!(d.is_connected());
    d.goto_slide(2).await.unwrap();
    assert_eq!(stub.out().map(|o| o.2), Some(2));
    // An API with a password and no password given: refused as AuthRequired.
    let stub = Stub::start(State::with_password(PASSWORD));
    let mut d = make_controller(PresenterKind::FreeShow);
    let err = d.connect(config(&stub, None, None)).await.unwrap_err();
    assert_eq!(err.to_string(), "authentication required");
}

#[tokio::test]
async fn freeshow_refused_actions_never_sent() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    session(d.as_ref()).await;
    let binding = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../kit/templates/bindings/freeshow.json"
    );
    let binding: Value = serde_json::from_str(&std::fs::read_to_string(binding).unwrap()).unwrap();
    let list = |key: &str| -> Vec<String> {
        (binding[key].as_array().unwrap().iter())
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    };
    let refused = list("refused");
    for a in stub.actions() {
        assert!(!refused.contains(&a), "{a} is refused by the binding");
    }
    // The binding and the driver stay in step
    // (`get_show` is parsed only, and allowed).
    for name in NEVER_CALL {
        assert!(
            refused.contains(&name.to_string()),
            "{name} missing from refused"
        );
    }
    for name in ["get_shows", "get_show"] {
        assert!(list("parsed_only").contains(&name.to_string()), "{name}");
        assert!(
            list("getters_allowed").contains(&name.to_string()),
            "{name}"
        );
        assert!(!refused.contains(&name.to_string()), "{name}");
    }
    for name in list("never_read") {
        assert!(NEVER_CALL.contains(&name.as_str()), "{name}");
    }
    let driver = concat!(env!("CARGO_MANIFEST_DIR"), "/src/presenters/freeshow.rs");
    let driver = std::fs::read_to_string(driver).unwrap();
    let never = &driver[driver.find("pub const NEVER_CALL").unwrap()..];
    let never = &never[..never.find("];").unwrap()];
    for name in NEVER_CALL {
        assert!(
            never.contains(&format!("\"{name}\"")),
            "{name} not in the driver's list"
        );
    }
    assert_eq!(binding["transport"]["http"]["require_password"], true);
    assert_eq!(binding["readback"]["verify_after_move"], true);
    assert_eq!(binding["readback"]["verify_timeout_ms"], 750);
    assert_eq!(
        binding["readback"]["keep_fields"],
        json!(["slide.id", "slide.layout", "slide.index"])
    );
}

#[tokio::test]
async fn freeshow_operator_song_change_is_asked_not_pulled_back() {
    // After the operator put another show on the
    // output, a jump names the show on the output, so it would pull the
    // output back; the driver refuses instead, and the chip re-selects.
    // With voxxa's record that refusal is a hand move (`Moved`), not
    // the `OTHER_SONG` ask repeated on every later move.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 2).await.unwrap();
    assert_eq!(stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 2)));
    stub.state.lock().unwrap().out = Some((SHOW_B.into(), LAYOUT_B.into(), 0));
    let before = stub.selects().len();
    let err = auto(d.as_ref(), &mut sent, 0, 3).await.unwrap_err();
    assert_eq!(refusal_code(&err), 4, "{err}");
    assert_eq!(stub.selects().len(), before, "no jump sent");
    assert!(!sent.position_uncertain(), "nothing was fired");
    assert_eq!(
        stub.out().map(|o| o.0),
        Some(SHOW_B.into()),
        "the operator's show stays"
    );
    drive(d.as_ref(), &mut sent, &goto(1, 1), false, true, None)
        .await
        .unwrap();
    assert_eq!(stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 1)));
}

#[tokio::test]
async fn the_stub_ignores_a_nested_body_as_freeshow_does() {
    // The contract the stub keeps (`electron/utils/api.ts:141`): a body with
    // its fields under `data` moves nothing and still answers 204.
    let stub = Stub::start(State::default());
    let url = format!("http://{}:{}/", stub.host(), stub.port());
    let client = reqwest::Client::new();
    let nested =
        json!({ "action": "index_select_slide", "data": { "showId": SHOW_A, "index": 3 } });
    let res = client.post(&url).json(&nested).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 204);
    assert_eq!(stub.out().map(|o| o.2), Some(0));
    let flat = json!({ "action": "index_select_slide", "showId": SHOW_A, "index": 3 });
    let res = client.post(&url).json(&flat).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 204);
    assert_eq!(
        stub.out().map(|o| o.2),
        Some(2),
        "index minus one, as FreeShow stores it"
    );
    let res = client
        .post(&url)
        .json(&json!({ "action": "no_such_action" }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), 204, "unknown actions answer 204 too");
}

#[tokio::test]
async fn freeshow_goto_beyond_the_shows_slides_is_refused_before_sending() {
    // The show side: the target is checked against the slide count of
    // the show's active layout (get_show_layout, ids and flags only) before
    // any index_select_slide goes out; the refusal holds like a bad read-back.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let err = d.goto_slide(4).await.unwrap_err();
    assert_eq!(err.to_string(), "FreeShow's show has no such slide.");
    assert!(stub.selects().is_empty(), "nothing sent");
    assert_eq!(
        stub.actions()
            .iter()
            .filter(|a| *a == "get_show_layout")
            .count(),
        1
    );
    d.goto_slide(3).await.unwrap();
    assert_eq!(stub.selects().len(), 1, "the last slide is in range");
    assert_eq!(
        stub.actions()
            .iter()
            .filter(|a| *a == "get_show_layout")
            .count(),
        1,
        "counted once per show"
    );
    // The read-back is shorter than voxxa's map: the song has 4 slides in the
    // setlist, the show only 3. Slide 4 passes the song bound and is refused by
    // the show bound; dispatch holds.
    let mut st = State::with_password(PASSWORD);
    st.layout_len = Some(3);
    let stub = Stub::start(st);
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    let err = auto(d.as_ref(), &mut sent, 0, 3).await.unwrap_err();
    assert_eq!(err, "FreeShow's show has no such slide.");
    assert!(sent.position_uncertain());
    assert_eq!(stub.selects().len(), 1, "the song select only; no jump");
    assert_eq!(
        stub.out().map(|o| o.2),
        Some(0),
        "the output stays on the selected first slide"
    );
    let err = auto(d.as_ref(), &mut sent, 0, 2).await.unwrap_err();
    assert!(err.contains("by hand"), "{err}");
    assert_eq!(stub.selects().len(), 1, "held: nothing sent");
}

/// FreeShow with these slides of its first show switched off.
fn with_off(slides: &[usize]) -> Stub {
    Stub::start(State {
        off: slides.iter().map(|&i| (SHOW_A, i)).collect(),
        ..State::with_password(PASSWORD)
    })
}

#[tokio::test]
async fn a_song_opens_on_its_first_slide_that_is_on() {
    // One request puts the song up, on the first slide that is on: no slide before it is ever there.
    let stub = with_off(&[0, 1]);
    let d = connected(&stub).await;
    assert!(d.select_presentation("Song A", true).await.unwrap());
    assert_eq!(
        stub.selects(),
        [json!({ "action": "index_select_slide", "showId": SHOW_A, "index": 3 })]
    );
    // With none that is on, as when a person switched the last one off since the set was built, there
    // is nothing to put up: no request, and the screen is not cleared for it.
    let stub = with_off(&[0, 1, 2, 3]);
    let d = connected(&stub).await;
    put(&stub, Some((SHOW_B, LAYOUT_B, 2)));
    let mut sent = Sent::default();
    let err = auto(d.as_ref(), &mut sent, 0, 0).await.unwrap_err();
    assert_eq!(err, "FreeShow's show has no such slide.");
    assert_eq!(count(&stub, "clear_slide"), 0);
    assert!(stub.selects().is_empty());
}

#[tokio::test]
async fn no_request_ever_names_an_off_slide() {
    // The driver's own bound, whoever asks and whichever of FreeShow's answers told it of the mark.
    for read_first in [true, false] {
        let stub = with_off(&[1]);
        let d = connected(&stub).await;
        if read_first {
            d.show_slides("Song A").await.unwrap();
        }
        for (by_hand, slide) in (0..8).map(|i| (i > 3, i % 4)) {
            let mut sent = Sent::default();
            let to = goto(0, slide);
            let went = drive(d.as_ref(), &mut sent, &to, false, by_hand, Some(4)).await;
            assert_eq!(went.is_err(), slide == 1, "slide {slide}, {by_hand}");
        }
        let named: Vec<Value> = stub.selects().iter().map(|b| b["index"].clone()).collect();
        assert!(named.contains(&json!(3)) && !named.contains(&json!(2)));
        assert_eq!(count(&stub, "get_show_layout"), usize::from(!read_first));
    }
}

#[tokio::test]
async fn unblank_brings_back_the_off_slide_that_a_person_had_up() {
    let stub = with_off(&[1]);
    let d = connected(&stub).await;
    put(&stub, Some((SHOW_A, LAYOUT_A, 1)));
    d.blank().await.unwrap();
    assert_eq!(stub.out(), None);
    d.unblank().await.unwrap();
    assert_eq!(stub.out().map(|out| out.2), Some(1));
}

#[tokio::test]
async fn freeshow_goto_outside_the_song_is_refused_before_any_request() {
    // The song side: a slide past the loaded song's count, or a song
    // outside the loaded setlist (count 0), is refused by dispatch before the
    // driver is asked anything: no select, no jump, no read.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    let before = stub.requests().len();
    let err = auto(d.as_ref(), &mut sent, 0, 4).await.unwrap_err();
    assert_eq!(err, "slide 5 is past the song's 4 slides");
    assert!(sent.position_uncertain());
    assert_eq!(stub.requests().len(), before, "no request of any kind");
    let outside = Action::Goto {
        song_index: 7,
        slide_in_song: 0,
        global_index: 13,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: "Song A".into(),
    };
    let err = drive(d.as_ref(), &mut sent, &outside, false, true, Some(0))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "slide 1 is past the song's 0 slides");
    assert_eq!(
        stub.requests().len(),
        before,
        "a song outside the order is never selected"
    );
    // The operator's chip for a defined slide clears the hold and moves.
    drive(d.as_ref(), &mut sent, &goto(0, 1), false, true, Some(4))
        .await
        .unwrap();
    assert!(!sent.position_uncertain());
    assert_eq!(stub.out().map(|o| o.2), Some(1));
}

#[tokio::test]
async fn freeshow_select_refuses_a_title_without_a_show() {
    // The select names only a show whose name matches the setlist's
    // title; anything else is Ok(false) with no request, never a best effort.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let before = stub.requests().len();
    assert!(!d
        .select_presentation("Not In The Order", false)
        .await
        .unwrap());
    assert!(!d.select_presentation("", false).await.unwrap());
    assert_eq!(stub.requests().len(), before, "nothing sent");
    assert!(d.select_presentation("Song B", false).await.unwrap());
    assert_eq!(stub.selects().len(), 1);
    assert_eq!(stub.selects()[0]["showId"], SHOW_B);
    // Two shows carry the title's words (a near-namesake): the show named as
    // the title wins; with no exact name nothing is sent, never a guess.
    assert!(d.select_presentation("Song A", false).await.unwrap());
    assert_eq!(stub.selects().last().unwrap()["showId"], SHOW_A);
    assert!(d
        .select_presentation("Song A (Another Chorus)", false)
        .await
        .unwrap());
    assert_eq!(stub.selects().last().unwrap()["showId"], SHOW_D);
    let before = stub.requests().len();
    assert!(!d.select_presentation("Song C", false).await.unwrap());
    assert_eq!(
        stub.requests().len(),
        before,
        "an ambiguous title sends nothing"
    );
}

#[tokio::test]
async fn freeshow_unblank_puts_back_the_slide_blank_hid() {
    // `clear_slide` empties the output's slide (`output/clear.ts:122`) and
    // `restore_output` restores a Clear All only (`clear.ts:24`, `:59-60`):
    // the driver keeps what it hides, a jump while cleared lands in that show,
    // and the unblank is the one jump back to the hidden slide, verified.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 1, 1).await.unwrap();
    drive(d.as_ref(), &mut sent, &Action::Blank, false, false, None)
        .await
        .unwrap();
    assert_eq!(stub.out(), None, "the slide layer is cleared");
    // The conductor's next slide of the same song lands in the song's show.
    auto(d.as_ref(), &mut sent, 1, 2).await.unwrap();
    assert_eq!(stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 2)));
    assert!(!sent.blank);
    assert_eq!(
        stub.selects().last().unwrap(),
        &json!({ "action": "index_select_slide", "showId": SHOW_B, "layoutId": LAYOUT_B, "index": 3 })
    );
    // The operator's Blank then Unblank: the hidden slide comes back by the
    // same body; `restore_output` is never sent.
    drive(d.as_ref(), &mut sent, &Action::Blank, false, true, None)
        .await
        .unwrap();
    assert_eq!(stub.out(), None);
    drive(d.as_ref(), &mut sent, &Action::Unblank, false, true, None)
        .await
        .unwrap();
    assert_eq!(stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 2)));
    assert!(!stub.actions().iter().any(|a| a == "restore_output"));
    // A slide the operator put up while cleared stays: the unblank sends nothing.
    drive(d.as_ref(), &mut sent, &Action::Blank, false, true, None)
        .await
        .unwrap();
    stub.state.lock().unwrap().out = Some((SHOW_A.into(), LAYOUT_A.into(), 3));
    let before = stub.selects().len();
    drive(d.as_ref(), &mut sent, &Action::Unblank, false, true, None)
        .await
        .unwrap();
    assert_eq!(stub.selects().len(), before);
    assert_eq!(stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 3)));
    // An unblank whose read-back disagrees holds like a jump's.
    drive(d.as_ref(), &mut sent, &Action::Blank, false, true, None)
        .await
        .unwrap();
    stub.state.lock().unwrap().locked = true;
    let err = drive(d.as_ref(), &mut sent, &Action::Unblank, false, true, None)
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), DIFFERENT_SLIDE);
    assert!(sent.position_uncertain());
}

/// The probe's line: one ask through the driver's `pinger()`, outside the presenter lock: does
/// the app answer? (What the answer saw on the output is `ask`, below.)
async fn ping(d: &dyn PresentationController) -> Result<(), PingError> {
    ask(d).await.map(|_| ())
}

/// One probe ask with what it saw.
async fn ask(d: &dyn PresentationController) -> Result<Answer, PingError> {
    let line = d.pinger();
    assert!(line.is_some(), "a connected FreeShow has a probe line");
    line.unwrap().ping().await
}

#[tokio::test]
async fn freeshow_probe_line_reads_an_answer_as_answering() {
    // The probe asks `get_output` with the password in the header only; any answer in
    // time (FreeShow's 200, or a 204) is "answering", and the stub here is on this PC.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    assert_eq!(ping(d.as_ref()).await, Ok(()));
    let ask = stub.requests().pop().unwrap();
    assert_eq!(ask.action(), "get_output");
    let bearer = format!("Bearer {PASSWORD}");
    assert_eq!(ask.header("authorization"), Some(bearer.as_str()));
    assert!(d.pinger().unwrap().local(), "a loopback host is this PC");
    stub.state.lock().unwrap().status = Some(204);
    assert_eq!(ping(d.as_ref()).await, Ok(()));
}

#[tokio::test]
async fn freeshow_probe_line_reads_a_401_as_the_password_refused() {
    // A 401 is `password`, never "back".
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    // The password changed in FreeShow after voxxa connected.
    let changed = "stub-other".to_string();
    stub.state.lock().unwrap().password.replace(changed);
    assert_eq!(ping(d.as_ref()).await, Err(PingError::Auth));
}

#[tokio::test]
async fn freeshow_probe_line_reads_a_closed_port_as_refused() {
    // A closed FreeShow: nothing listens on its port any more, so the ask is refused at once,
    // well inside the 750 ms, and is not read as a hang.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    stub.close();
    let asked = std::time::Instant::now();
    assert_eq!(ping(d.as_ref()).await, Err(PingError::Refused));
    let took = asked.elapsed();
    assert!(took < Duration::from_millis(750), "{took:?}");
}

#[tokio::test]
async fn freeshow_probe_line_reads_a_reply_slower_than_750_ms_as_a_timeout() {
    // A hung FreeShow still accepts the connection; its reply never comes in time: a timeout,
    // not a refusal, and the ask gives up at its 750 ms.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    stub.state.lock().unwrap().delay = Duration::from_millis(1500);
    stub.state.lock().unwrap().delay_from_move = 0;
    let asked = std::time::Instant::now();
    assert_eq!(ping(d.as_ref()).await, Err(PingError::Timeout));
    let took = asked.elapsed();
    assert!(took < Duration::from_millis(1200), "{took:?}");
}

#[tokio::test]
async fn freeshow_probe_line_reads_a_500_as_another_status() {
    // A status other than 200, 204 or 401 is no answer, and none of the other causes.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    stub.state.lock().unwrap().status = Some(500);
    assert_eq!(ping(d.as_ref()).await, Err(PingError::Status));
}

/// `n` probe asks in a row, each as "moved" or not; any other answer fails the test.
async fn moved(d: &dyn PresentationController, n: usize) -> Vec<bool> {
    let mut seen = Vec::new();
    for _ in 0..n {
        seen.push(ask(d).await.unwrap().moved);
    }
    seen
}

/// The stub's output: `index` of `show`'s active layout, or cleared (`None`).
fn put(stub: &Stub, out: Option<(&str, &str, u32)>) {
    let out = out.map(|(show, layout, index)| (show.into(), layout.into(), index));
    stub.state.lock().unwrap().out = out;
}

#[tokio::test]
async fn a_slide_moved_in_freeshow_is_reported_by_two_asks_then_no_more() {
    // voxxa's verified jump is the baseline; another slide on the output is a hand move,
    // reported by the ask that sees it and the next (the latch), then no more.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    d.goto_slide(2).await.unwrap();
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(moved(d.as_ref(), 3).await, [true, true, false]);
}

#[tokio::test]
async fn another_show_put_up_in_freeshow_is_a_hand_move() {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    d.goto_slide(2).await.unwrap();
    put(&stub, Some((SHOW_B, LAYOUT_B, 2)));
    assert_eq!(moved(d.as_ref(), 1).await, [true], "another show id");
}

#[tokio::test]
async fn a_song_opened_in_freeshow_after_the_ask_is_a_hand_move() {
    // Why that ask ends in the button and not in "Then I'll go on": opened by hand, the song puts
    // voxxa in Manual, and the button follows on from the slide that is up.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    let nameless = Action::Goto {
        song_index: 2,
        slide_in_song: 0,
        global_index: 8,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: "Not In FreeShow".into(),
    };
    let r = drive(d.as_ref(), &mut sent, &nameless, false, false, Some(5)).await;
    assert_eq!(
        r.unwrap_err().to_string(),
        "In FreeShow, open “Not In FreeShow”. Then press “Let voxxa change slides”."
    );
    assert_eq!(count(&stub, "clear_slide"), 1);
    assert_eq!(moved(d.as_ref(), 1).await, [false], "voxxa's own blank");
    put(&stub, Some((SHOW_B, LAYOUT_B, 0)));
    assert_eq!(
        moved(d.as_ref(), 1).await,
        [true],
        "the song opened by hand"
    );
}

#[tokio::test]
async fn a_clear_made_in_freeshow_is_a_hand_move_and_voxxas_own_blank_is_not() {
    // The output cleared with no voxxa blank is a hand move. The record takes
    // the clear as its cleared state, so once the latch runs out a slide put up over it is one too.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    d.goto_slide(2).await.unwrap();
    put(&stub, None);
    assert_eq!(moved(d.as_ref(), 3).await, [true, true, false]);
    put(&stub, Some((SHOW_A, LAYOUT_A, 1)));
    assert_eq!(moved(d.as_ref(), 1).await, [true], "a slide over the clear");
    // A fresh run: voxxa's own blank is no hand move.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    d.goto_slide(2).await.unwrap();
    d.blank().await.unwrap();
    assert_eq!(moved(d.as_ref(), 2).await, [false, false], "own blank");
}

/// A connected driver the test and a spawned send can share.
async fn shared(stub: &Stub) -> std::sync::Arc<dyn PresentationController> {
    std::sync::Arc::from(connected(stub).await)
}

/// Wait until the stub's output is `out` (a held send has moved it), at most 5 s.
async fn until_out(stub: &Stub, out: (&str, &str, u32)) {
    let want = Some((out.0.to_string(), out.1.to_string(), out.2));
    until(stub, |now| *now == want).await;
}

/// Wait until `done` holds for the stub's output, at most 5 s, so a send that never went fails
/// the test instead of hanging it.
async fn until(stub: &Stub, done: impl Fn(&Option<(String, String, u32)>) -> bool) {
    for _ in 0..1000 {
        if done(&stub.out()) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the stub's output stayed {:?}", stub.out());
}

#[tokio::test]
async fn voxxas_own_jump_during_a_probe_ask_is_no_hand_move() {
    // The stub moves its output at once but holds its reply to voxxa's jump. An ask in
    // that window sees the new slide during a voxxa send: discarded, "not moved". After the reply
    // and the read-back, the next ask is "not moved" too: the jump was adopted.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = shared(&stub).await;
    d.goto_slide(1).await.unwrap();
    stub.state.lock().unwrap().held = true;
    let jumping = d.clone();
    let jump = tokio::spawn(async move { jumping.goto_slide(2).await });
    until_out(&stub, (SHOW_A, LAYOUT_A, 2)).await;
    assert_eq!(moved(d.as_ref(), 1).await, [false], "during the send");
    stub.state.lock().unwrap().held = false;
    jump.await.unwrap().unwrap();
    assert_eq!(moved(d.as_ref(), 1).await, [false], "once confirmed");
}

#[tokio::test]
async fn voxxas_own_selection_or_blank_during_a_probe_ask_is_no_hand_move() {
    // The same for voxxa's song selection (another show on the output) and its blank (the
    // output cleared): each holds the record for its whole send, so an ask that overlaps it is
    // discarded, and what it confirmed is the baseline after.
    for selecting in [true, false] {
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = shared(&stub).await;
        d.goto_slide(1).await.unwrap();
        stub.state.lock().unwrap().held = true;
        let (sending, title) = (d.clone(), "Song B");
        let send = tokio::spawn(async move {
            match selecting {
                true => sending.select_presentation(title, false).await,
                false => sending.blank().await.map(|()| true),
            }
        });
        // The stub changed its output and holds its reply: the send is in flight.
        until(&stub, |now| now.as_ref().is_none_or(|o| o.0 != SHOW_A)).await;
        assert_eq!(moved(d.as_ref(), 1).await, [false], "selecting {selecting}");
        stub.state.lock().unwrap().held = false;
        assert!(send.await.unwrap().unwrap(), "selecting {selecting}");
        assert_eq!(moved(d.as_ref(), 1).await, [false], "after: {selecting}");
    }
}

#[tokio::test]
async fn an_ask_during_the_checks_or_the_jumps_own_read_is_skipped() {
    // The check and the jump each hold the record for their read before any request,
    // so an ask that fails while one is in flight says nothing (`Skipped`), as during a send.
    for checking in [true, false] {
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = shared(&stub).await;
        let mut sent = Sent::default();
        auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
        silent(&stub, true);
        let reading = d.clone();
        let read = tokio::spawn(async move {
            match checking {
                true => reading.refuse_if_moved(true).await.is_err(),
                false => reading.goto_slide(2).await.is_err(),
            }
        });
        tokio::time::sleep(Duration::from_millis(100)).await;
        let asked = ask(d.as_ref()).await;
        assert_eq!(asked, Err(PingError::Skipped), "checking {checking}");
        assert!(read.await.unwrap(), "the read failed: nothing sent");
    }
}

#[tokio::test]
async fn an_ask_that_fails_during_voxxas_own_send_is_skipped_and_one_without_is_the_failure() {
    // FreeShow gives no `get_output` reply in time while voxxa's jump is in
    // flight: that ask says nothing (`Skipped`), no loss and no count. The same silence with no
    // send in flight is the probe's timeout.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = shared(&stub).await;
    d.goto_slide(1).await.unwrap();
    stub.state.lock().unwrap().held = true;
    let jumping = d.clone();
    let jump = tokio::spawn(async move { jumping.goto_slide(2).await });
    until_out(&stub, (SHOW_A, LAYOUT_A, 2)).await;
    silent(&stub, true);
    assert_eq!(ask(d.as_ref()).await, Err(PingError::Skipped));
    stub.state.lock().unwrap().held = false;
    let _ = jump.await.unwrap();
    assert_eq!(ask(d.as_ref()).await, Err(PingError::Timeout));
}

#[tokio::test]
async fn the_jump_refuses_a_conductor_goto_over_a_move_made_in_freeshow() {
    // The backstop in `goto_slide`: the output it reads before the jump differs from
    // voxxa's baseline (another slide, another show, or cleared), so it sends no jump and says
    // `Moved` (`reason_code` 4), never the `OTHER_SONG` loop.
    for out in [
        Some((SHOW_A, LAYOUT_A, 3)),
        Some((SHOW_B, LAYOUT_B, 0)),
        None,
    ] {
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = connected(&stub).await;
        let mut sent = Sent::default();
        auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
        put(&stub, out);
        let before = stub.selects().len();
        let err = auto(d.as_ref(), &mut sent, 0, 2).await.unwrap_err();
        assert_eq!(refusal_code(&err), 4, "{out:?}: {err}");
        assert_eq!(stub.selects().len(), before, "{out:?}: no jump");
    }
}

#[tokio::test]
async fn the_operators_own_goto_after_a_move_in_freeshow_goes_and_is_recorded() {
    // The backstop refuses the conductor, never the operator's own voxxa button: its
    // confirmed selection adopts the slide it put up, so the jump finds no mismatch.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    drive(d.as_ref(), &mut sent, &goto(0, 2), false, true, None)
        .await
        .unwrap();
    assert_eq!(stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 2)));
    assert_eq!((sent.global, sent.song), (Some(2), Some(0)), "recorded");
    let last = stub.selects().pop().unwrap();
    assert_eq!(last["showId"], SHOW_A);
    assert_eq!(last["index"], 3, "slide 2, 1-based on the wire");
}

/// What the stub received after the first `from` requests, by action.
fn actions_since(stub: &Stub, from: usize) -> Vec<String> {
    stub.actions().split_off(from)
}

#[tokio::test]
async fn a_conductor_song_change_right_after_a_move_in_freeshow_sends_nothing() {
    // The check, open point 5: a move made in FreeShow, then a conductor
    // song change before any probe ask. The check reads the output first and refuses: no select,
    // `reason_code` 4, the code `after_send` turns into Manual.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    let before = stub.selects().len();
    let err = auto(d.as_ref(), &mut sent, 1, 0).await.unwrap_err();
    assert_eq!(refusal_code(&err), 4, "{err}");
    assert_eq!(stub.selects().len(), before, "no select");
    // With no hand move the same song change goes: one read, then which slide of the song is the
    // first one on, then the select and its read-back.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    let from = stub.requests().len();
    auto(d.as_ref(), &mut sent, 1, 0).await.unwrap();
    let now = actions_since(&stub, from);
    let want = ["get_output", "get_show_layout", "index_select_slide"];
    assert_eq!(now[..3], want, "{now:?}");
    assert_eq!(stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 0)));
}

/// A blank or unblank as the conductor (`operator` false) or the operator sends it: `Ok`, or the
/// refusal's `reason_code`.
async fn blank(
    d: &dyn PresentationController,
    sent: &mut Sent,
    action: Action,
    operator: bool,
) -> Result<(), u8> {
    let r = drive(d, sent, &action, false, operator, None).await;
    r.map_err(|e| refusal_code(&e.to_string()))
}

/// How many requests of `action` the stub has received.
fn count(stub: &Stub, action: &str) -> usize {
    stub.actions().iter().filter(|a| *a == action).count()
}

#[tokio::test]
async fn a_conductor_blank_or_unblank_over_a_move_in_freeshow_sends_nothing() {
    // The check: a conductor Blank after a move made in FreeShow clears
    // nothing, and a conductor Unblank after a clear made there puts nothing back: `Moved`, 4.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(blank(d.as_ref(), &mut sent, Blank, false).await, Err(4));
    assert_eq!(count(&stub, "clear_slide"), 0, "the operator's slide stays");
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    put(&stub, None);
    let before = stub.selects().len();
    assert_eq!(blank(d.as_ref(), &mut sent, Unblank, false).await, Err(4));
    assert_eq!(stub.selects().len(), before, "the operator's clear stays");
}

#[tokio::test]
async fn the_operators_blank_after_a_move_in_freeshow_clears_and_latches_the_move() {
    // The operator's own Blank skips the check and still clears (the operator's action
    // wins); its read latches the move, so the next ask reports it and a conductor song change is
    // refused on the latch alone.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(blank(d.as_ref(), &mut sent, Blank, true).await, Ok(()));
    assert_eq!((count(&stub, "clear_slide"), stub.out()), (1, None));
    assert_eq!(moved(d.as_ref(), 1).await, [true], "the latch");
    let before = stub.selects().len();
    let err = auto(d.as_ref(), &mut sent, 1, 0).await.unwrap_err();
    assert_eq!(refusal_code(&err), 4, "{err}");
    assert_eq!(stub.selects().len(), before);
}

/// FreeShow stops answering `get_output` in time (every other request still answers), or starts
/// again.
fn silent(stub: &Stub, on: bool) {
    stub.state.lock().unwrap().silent = if on { usize::MAX } else { 0 };
}

#[tokio::test]
async fn a_failed_read_before_a_conductor_song_change_sends_nothing_and_holds() {
    // (hold when unsure) The check's read gets no reply in time, so the song
    // change is refused with `reason_code` 5 and nothing goes, with no latch and with one set.
    // `refused(.., 5)` then holds: once FreeShow answers again, the next conductor Goto is refused
    // before any request.
    for latched in [false, true] {
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = connected(&stub).await;
        let mut sent = Sent::default();
        auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
        if latched {
            put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
            assert_eq!(moved(d.as_ref(), 1).await, [true]);
        }
        silent(&stub, true);
        let before = stub.selects().len();
        let err = auto(d.as_ref(), &mut sent, 1, 0).await.unwrap_err();
        assert_eq!(refusal_code(&err), 5, "latched {latched}: {err}");
        assert_eq!(stub.selects().len(), before, "latched {latched}: no select");
        assert!(!refused(&mut sent, 5));
        assert!(sent.position_uncertain());
        silent(&stub, false);
        let from = stub.requests().len();
        let err = auto(d.as_ref(), &mut sent, 1, 0).await.unwrap_err();
        assert_eq!(refusal_code(&err), 2, "{err}");
        assert!(actions_since(&stub, from).is_empty(), "no request");
    }
}

#[tokio::test]
async fn a_failed_read_before_a_conductor_blank_sends_nothing_and_the_operators_blank_clears() {
    // With `get_output` silent, a conductor Blank clears nothing (5, and `refused`
    // holds), and a conductor Unblank over a cleared output puts nothing back. The operator's own
    // Blank skips the check and still clears: its own read is best effort.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    silent(&stub, true);
    assert_eq!(blank(d.as_ref(), &mut sent, Blank, false).await, Err(5));
    assert_eq!(count(&stub, "clear_slide"), 0);
    refused(&mut sent, 5);
    assert!(sent.position_uncertain());
    assert_eq!(blank(d.as_ref(), &mut sent, Blank, true).await, Ok(()));
    assert_eq!((count(&stub, "clear_slide"), stub.out()), (1, None));
    let before = stub.selects().len();
    assert_eq!(blank(d.as_ref(), &mut sent, Unblank, false).await, Err(5));
    assert_eq!((stub.selects().len(), stub.out()), (before, None));
}

#[tokio::test]
async fn the_next_clean_read_after_a_failed_check_answers_reread_once() {
    // The check's failed read is answered by the probe's next clean read
    // (`reread`), once. An operator Goto (1) or a verified jump of voxxa's own (2) that lands in
    // between adopts, so no `reread` follows: a hold set after it is not the check's.
    for between in [0, 1, 2] {
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = connected(&stub).await;
        let mut sent = Sent::default();
        auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
        silent(&stub, true);
        let err = auto(d.as_ref(), &mut sent, 1, 0).await.unwrap_err();
        assert_eq!(refusal_code(&err), 5, "{err}");
        silent(&stub, false);
        match between {
            1 => drive(d.as_ref(), &mut sent, &goto(1, 1), false, true, None)
                .await
                .unwrap(),
            2 => d.goto_slide(2).await.unwrap(),
            _ => {}
        }
        let first = ask(d.as_ref()).await.unwrap();
        assert!(!first.moved, "between {between}");
        let reread = first.reread.is_some();
        assert_eq!(reread, between == 0, "between {between}");
        assert_eq!(ask(d.as_ref()).await.unwrap().reread, None, "once");
    }
}

#[tokio::test]
async fn after_an_unconfirmed_read_back_no_conductor_blank_lands_until_a_person_moves() {
    // voxxa's jump whose read-backs showed another slide twice leaves no
    // baseline, so a hand move after it could not be told; the record is `lost`, and the check
    // refuses every conductor blank and unblank (5) until a person's move adopts. No clean read
    // lifts that hold.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = shared(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    stub.state.lock().unwrap().held = true;
    let jumping = d.clone();
    let jump = tokio::spawn(async move { jumping.goto_slide(2).await });
    until_out(&stub, (SHOW_A, LAYOUT_A, 2)).await;
    {
        let mut st = stub.state.lock().unwrap();
        (st.reads, st.held) = (vec![before(1), before(1)], false);
    }
    let unverified = jump.await.unwrap().unwrap_err().to_string();
    assert_eq!(unverified, DIFFERENT_SLIDE);
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(blank(d.as_ref(), &mut sent, Blank, false).await, Err(5));
    assert_eq!(count(&stub, "clear_slide"), 0, "the operator's slide stays");
    let before = stub.selects().len();
    assert_eq!(blank(d.as_ref(), &mut sent, Unblank, false).await, Err(5));
    assert_eq!(stub.selects().len(), before);
    let reread = ask(d.as_ref()).await.unwrap().reread;
    assert_eq!(reread, None, "no clean read lifts it");
    drive(d.as_ref(), &mut sent, &goto(0, 0), false, true, None)
        .await
        .unwrap();
    assert_eq!(blank(d.as_ref(), &mut sent, Blank, false).await, Ok(()));
    assert_eq!(count(&stub, "clear_slide"), 1, "a person's move ended it");
}

#[tokio::test]
async fn voxxas_own_selection_whose_read_back_failed_is_no_hand_move() {
    // A conductor song change whose selection shows the old song twice, while the
    // output already has the new one. `drive` blanks and asks as today; with no baseline left,
    // nothing latches, so the next ask is "not moved" (no false Manual right after voxxa's own song
    // change), and a later conductor Unblank is refused (5): lost.
    let old = |st: &mut State| st.reads = vec![before(1), before(1)];
    let (stub, d, r, mut sent) = move_with((1, 0), old).await;
    let asked = r.unwrap_err().starts_with("In FreeShow, open");
    assert!(asked, "blanked and asked");
    assert_eq!(count(&stub, "clear_slide"), 1);
    assert_eq!(moved(d.as_ref(), 1).await, [false], "voxxa's own selection");
    let before = stub.selects().len();
    assert_eq!(blank(d.as_ref(), &mut sent, Unblank, false).await, Err(5));
    assert_eq!(stub.selects().len(), before);
}

/// The first show with its slide `index` up.
fn before(index: u32) -> Option<(String, String, u32)> {
    Some((SHOW_A.into(), LAYOUT_A.into(), index))
}

/// voxxa follows on the first song's second slide and goes to `to` (song, slide). FreeShow is as
/// `then` makes it from the moment it has the move up, so the first read after the move meets that.
async fn move_with(
    to: (usize, usize),
    then: impl FnOnce(&mut State),
) -> (
    Stub,
    std::sync::Arc<dyn PresentationController>,
    Result<(), String>,
    Sent,
) {
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = shared(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    stub.state.lock().unwrap().held = true;
    let moving = d.clone();
    let send = tokio::spawn(async move {
        let r = auto(moving.as_ref(), &mut sent, to.0, to.1).await;
        (r, sent)
    });
    until(&stub, |out| *out != before(1)).await;
    {
        let mut st = stub.state.lock().unwrap();
        then(&mut st);
        st.held = false;
    }
    let (r, sent) = send.await.unwrap();
    (stub, d, r, sent)
}

#[tokio::test]
async fn one_late_read_after_a_jump_is_no_wrong_slide() {
    let (stub, d, r, mut sent) = move_with((0, 2), |st| st.silent = 1).await;
    r.unwrap();
    assert_eq!((sent.global, sent.position_uncertain()), (Some(2), false));
    assert_eq!(stub.selects().len(), 3, "the song, its slide, this move");
    assert_eq!(moved(d.as_ref(), 1).await, [false]);
    auto(d.as_ref(), &mut sent, 0, 3).await.unwrap();
}

#[tokio::test]
async fn one_late_read_after_a_song_change_clears_nothing() {
    let (stub, d, r, sent) = move_with((1, 2), |st| st.silent = 1).await;
    r.unwrap();
    assert_eq!((sent.song, sent.global), (Some(1), Some(6)));
    assert_eq!(count(&stub, "clear_slide"), 0);
    assert_eq!(stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 2)));
    assert_eq!(moved(d.as_ref(), 1).await, [false]);
}

#[tokio::test]
async fn one_wrong_read_then_the_right_one_is_confirmed() {
    // A move and a song change; the wrong one alone, and with a late one before it.
    for (to, late) in [((0, 2), 0), ((1, 0), 0), ((0, 2), 1), ((1, 0), 1)] {
        let old = |st: &mut State| (st.reads, st.silent) = (vec![before(1)], late);
        let (stub, _, r, sent) = move_with(to, old).await;
        r.unwrap();
        assert!(!sent.position_uncertain(), "{to:?} late {late}");
        assert_eq!(count(&stub, "clear_slide"), 0, "{to:?} late {late}");
    }
}

#[tokio::test]
async fn two_wrong_reads_hold_and_send_nothing_again() {
    // A late one between them changes nothing.
    for late in [0, 1] {
        let old = |st: &mut State| (st.reads, st.silent) = (vec![before(1); 2], late);
        let (stub, d, r, mut sent) = move_with((0, 2), old).await;
        assert_eq!(r.unwrap_err(), DIFFERENT_SLIDE);
        assert!(sent.position_uncertain());
        let err = auto(d.as_ref(), &mut sent, 0, 3).await.unwrap_err();
        assert!(err.contains("by hand"), "{err}");
        assert_eq!(stub.selects().len(), 3, "the song, its slide, this move");
    }
}

#[tokio::test]
async fn two_missing_reads_send_nothing_more_until_freeshow_answers() {
    let dead = |st: &mut State| st.silent = usize::MAX;
    // A slide: the move stands as sent, and the next one reads first.
    let (stub, d, r, mut sent) = move_with((0, 2), dead).await;
    r.unwrap();
    assert_eq!((sent.global, sent.position_uncertain()), (Some(2), false));
    let err = auto(d.as_ref(), &mut sent, 0, 3).await.unwrap_err();
    assert!(err.contains(TIMEOUT_MSG), "{err}");
    assert_eq!(stub.selects().len(), 3);
    silent(&stub, false);
    assert_eq!(moved(d.as_ref(), 1).await, [false]);
    auto(d.as_ref(), &mut sent, 0, 3).await.unwrap();
    // A song: nothing is cleared, the jump behind the selection waits, and the song is not counted
    // as up. It goes up again only when words ask for it again.
    let (stub, d, r, mut sent) = move_with((1, 2), dead).await;
    let err = r.unwrap_err();
    assert!(err.contains(TIMEOUT_MSG), "{err}");
    assert_eq!((stub.selects().len(), count(&stub, "clear_slide")), (3, 0));
    assert_eq!((sent.song, sent.global), (Some(0), Some(1)));
    silent(&stub, false);
    assert_eq!(moved(d.as_ref(), 1).await, [false], "voxxa's own selection");
    auto(d.as_ref(), &mut sent, 1, 2).await.unwrap();
    assert_eq!(stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 2)));
}

#[tokio::test]
async fn a_hand_move_after_two_missing_reads_is_manual() {
    // The first reading that differs only asks again; the second is the hand move. After a
    // selection too: voxxa does not put its own slide up again over the person's.
    let dead = |st: &mut State| st.silent = usize::MAX;
    for (to, by_hand) in [
        ((0, 2), (SHOW_A, LAYOUT_A, 3)),
        ((1, 0), (SHOW_B, LAYOUT_B, 3)),
        ((1, 0), (SHOW_A, LAYOUT_A, 1)),
    ] {
        let (stub, d, _, mut sent) = move_with(to, dead).await;
        silent(&stub, false);
        put(&stub, Some(by_hand));
        let seen = moved(d.as_ref(), 4).await;
        assert_eq!(seen, [false, true, true, false], "{to:?} {by_hand:?}");
        put(&stub, Some((SHOW_C, LAYOUT_C, 1)));
        let selects = stub.selects().len();
        let err = auto(d.as_ref(), &mut sent, to.0, 1).await.unwrap_err();
        assert_eq!(refusal_code(&err), 4, "{err}");
        assert_eq!(stub.selects().len(), selects);
    }
}

#[tokio::test]
async fn an_accepted_slide_that_comes_up_late_is_no_hand_move() {
    let dead = |st: &mut State| st.silent = usize::MAX;
    let old = |stub: &Stub| {
        let mut st = stub.state.lock().unwrap();
        (st.silent, st.reads) = (0, vec![before(1)]);
    };
    // The probe asks first.
    let (stub, d, _, mut sent) = move_with((0, 2), dead).await;
    old(&stub);
    assert_eq!(moved(d.as_ref(), 3).await, [false; 3]);
    auto(d.as_ref(), &mut sent, 0, 3).await.unwrap();
    // voxxa's own next move reads first, a slide, a song or a blank: it does not go, no hand move
    // is latched, and the next clean reading lifts the hold.
    for next in [Some((0, 3)), Some((1, 0)), None] {
        let (stub, d, _, mut sent) = move_with((0, 2), dead).await;
        old(&stub);
        let code = match next {
            Some((song, slide)) => {
                let r = auto(d.as_ref(), &mut sent, song, slide).await;
                refusal_code(&r.unwrap_err())
            }
            None => (blank(d.as_ref(), &mut sent, Blank, false).await).unwrap_err(),
        };
        assert_eq!(code, 5, "{next:?}");
        assert_eq!((stub.selects().len(), count(&stub, "clear_slide")), (3, 0));
        let answer = ask(d.as_ref()).await.unwrap();
        assert!(!answer.moved && answer.reread.is_some(), "{next:?}");
    }
    // A person's blank clears whatever it reads, and latches nothing.
    let (stub, d, _, mut sent) = move_with((0, 2), dead).await;
    old(&stub);
    assert_eq!(blank(d.as_ref(), &mut sent, Blank, true).await, Ok(()));
    assert_eq!(moved(d.as_ref(), 2).await, [false; 2]);
}

#[tokio::test]
async fn a_conductor_send_before_manual_meets_the_latch_and_the_operators_pick_clears_it() {
    // The ask that reports a move leaves the latch set, so a conductor send that
    // takes the `Sent` lock before `hand_move` is refused (a Goto in the same song and a song
    // change). The operator's own pick through voxxa goes, and its `adopt` clears the latch.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(moved(d.as_ref(), 1).await, [true], "reported");
    let before = stub.selects().len();
    for (song, slide) in [(0, 2), (1, 0)] {
        let err = auto(d.as_ref(), &mut sent, song, slide).await.unwrap_err();
        assert_eq!(refusal_code(&err), 4, "{song}/{slide}: {err}");
    }
    assert_eq!(stub.selects().len(), before, "over the operator's slide");
    drive(d.as_ref(), &mut sent, &goto(1, 1), false, true, None)
        .await
        .unwrap();
    assert_eq!(stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 1)));
    assert_eq!((sent.global, sent.song), (Some(5), Some(1)), "recorded");
    assert_eq!(moved(d.as_ref(), 1).await, [false], "the latch is cleared");
}

#[tokio::test]
async fn a_song_chip_freeshow_never_answered_leaves_the_checks_hold_set() {
    // The check's read fails before a conductor song change and
    // `refused` holds. The chip pressed while FreeShow answers nothing lands nothing, so the hold
    // stays; when FreeShow answers again, the probe's next clean ask says `reread` (the failed
    // press marked nothing). The same chip with FreeShow answering lands and clears the hold.
    for answering in [false, true] {
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = connected(&stub).await;
        let mut sent = Sent::default();
        auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
        silent(&stub, true);
        let err = auto(d.as_ref(), &mut sent, 1, 0).await.unwrap_err();
        assert_eq!(refusal_code(&err), 5, "{err}");
        refused(&mut sent, 5);
        silent(&stub, false);
        stub.state.lock().unwrap().down = !answering;
        let chip = drive(d.as_ref(), &mut sent, &goto(2, 0), false, true, None).await;
        assert_eq!(chip.is_ok(), answering, "answering {answering}");
        let held = sent.position_uncertain();
        assert_eq!(held, !answering, "answering {answering}");
        stub.state.lock().unwrap().down = false;
        let reread = ask(d.as_ref()).await.unwrap().reread.is_some();
        assert_eq!(reread, !answering, "answering {answering}");
    }
}

#[tokio::test]
async fn the_record_keeps_the_mark_count_after_send_gives_it() {
    // After the check's refusal, `after_send` hands the driver `Sent` as `refused`
    // left it; the probe's clean read then carries that mark count to the app sink's `reread`.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
    sent.mark_position_uncertain();
    sent.confirm_position();
    silent(&stub, true);
    auto(d.as_ref(), &mut sent, 1, 0).await.unwrap_err();
    refused(&mut sent, 5);
    d.unread(&sent);
    silent(&stub, false);
    let reread = ask(d.as_ref()).await.unwrap().reread;
    assert_eq!(reread, Some(2), "two marks so far");
}

#[tokio::test]
async fn a_new_connect_starts_with_no_baseline() {
    // `connect` resets the record: what voxxa put on the output before says nothing now.
    let stub = Stub::start(State::with_password(PASSWORD));
    let mut d = connected(&stub).await;
    d.goto_slide(2).await.unwrap();
    put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
    let again = config(&stub, Some(PASSWORD), None);
    d.connect(again).await.unwrap();
    assert_eq!(moved(d.as_ref(), 1).await, [false], "no baseline");
}

#[tokio::test]
async fn a_move_made_in_freeshow_while_no_session_ran_is_no_hand_move_at_the_next_start() {
    // The probe watches only while a session runs, so the show the
    // operator put up in FreeShow while voxxa was Off never reached the record, nor did a latch the
    // last session left. A session's start (`new_session`, from `position::spawn`) forgets both:
    // its first clean ask stores the output without comparing, and a conductor song change before
    // that ask is not refused. From then on a move made in FreeShow counts again.
    for (latched, ask_first) in [(false, true), (true, true), (false, false), (true, false)] {
        let case = format!("latched {latched}, ask first {ask_first}");
        let stub = Stub::start(State::with_password(PASSWORD));
        let d = connected(&stub).await;
        let mut sent = Sent::default();
        auto(d.as_ref(), &mut sent, 0, 1).await.unwrap();
        if latched {
            put(&stub, Some((SHOW_A, LAYOUT_A, 2)));
            assert_eq!(moved(d.as_ref(), 1).await, [true], "{case}: reported");
        }
        // Off: the operator drives another show in FreeShow, and no probe asks. A start from Off
        // anchors nothing (only the hand-back passes `anchored`).
        put(&stub, Some((SHOW_C, LAYOUT_C, 0)));
        d.new_session(false);
        if ask_first {
            assert_eq!(moved(d.as_ref(), 2).await, [false, false], "{case}");
        } else {
            auto(d.as_ref(), &mut sent, 1, 0).await.unwrap();
            let selected = Some((SHOW_B.into(), LAYOUT_B.into(), 0));
            assert_eq!(stub.out(), selected, "{case}");
        }
        put(&stub, Some((SHOW_A, LAYOUT_A, 0)));
        assert_eq!(moved(d.as_ref(), 1).await, [true], "{case}: counts again");
    }
}

#[tokio::test]
async fn a_request_with_no_reply_in_time_says_so_and_a_refused_one_does_not() {
    // A request FreeShow gives no reply to in time carries
    // `TIMEOUT_MSG`, which marks one timeout; a refused one (FreeShow closed) keeps its own
    // network error, which marks nothing.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    silent(&stub, true);
    let err = d.goto_slide(1).await.unwrap_err().to_string();
    assert!(err.contains(TIMEOUT_MSG), "{err}");
    let line = tokio::sync::Mutex::new(d);
    assert!(probed(&line, &Err(err)).await, "the probe decides");
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    stub.close();
    let err = d.goto_slide(1).await.unwrap_err().to_string();
    let refusal = err.starts_with("network error") && !err.contains(TIMEOUT_MSG);
    assert!(refusal, "{err}");
}

/// One of voxxa's own moves while FreeShow's main process stalls past the 3 s send timeout: the
/// stub changes its output at once and holds its reply (`held`), as a stalled FreeShow applies the
/// request once the stall ends. The error the move ended with.
async fn stalled(stub: &Stub, d: &dyn PresentationController, case: &str) -> String {
    stub.state.lock().unwrap().held = true;
    let sent = match case {
        "jump" => d.goto_slide(2).await,
        "select" => (d.select_presentation("Song B", true).await).map(|_| ()),
        _ => d.blank().await,
    };
    stub.state.lock().unwrap().held = false;
    sent.unwrap_err().to_string()
}

#[tokio::test]
async fn voxxas_own_move_with_no_reply_in_time_that_lands_late_is_no_hand_move() {
    // voxxa's jump, conductor song selection or blank gets no reply in
    // time (`TIMEOUT_MSG`: one mark and the short hold), and FreeShow applies it anyway. The record
    // keeps no baseline for it to differ from, so the probe's next clean asks answer "not moved" and
    // the answer lifts the hold. A move the operator made in FreeShow before voxxa's
    // own Blank stalled is still reported: the latch stays. The four cases run side by side.
    let cases = ["jump", "select", "blank", "latched"].map(|case| {
        tokio::spawn(async move {
            let stub = Stub::start(State::with_password(PASSWORD));
            let d = connected(&stub).await;
            d.goto_slide(1).await.unwrap();
            if case == "latched" {
                put(&stub, Some((SHOW_A, LAYOUT_A, 3)));
            }
            let err = stalled(&stub, d.as_ref(), case).await;
            assert!(err.contains(TIMEOUT_MSG), "{case}: {err}");
            let before = Some((SHOW_A.into(), LAYOUT_A.into(), 1));
            assert_ne!(stub.out(), before, "{case}: the move landed");
            let want = [case == "latched", case == "latched", false];
            assert_eq!(moved(d.as_ref(), 3).await, want, "{case}");
        })
    });
    let mut failed = Vec::new();
    for case in cases {
        failed.extend(case.await.err());
    }
    assert!(failed.is_empty(), "{failed:?}");
}
