//! The FreeShow driver v2 against the in-process stub (ADR-032 § D): the
//! nine named driver tests, the show-list parser test (Decision 11), the
//! V3e review's ticket 2 (an operator's song change) and the kit binding kept
//! in step with the driver. No FreeShow, no model, nothing but loopback;
//! nothing here can reach a real install.

use serde_json::{json, Value};
use std::time::Duration;
use voxxa_lib::position::PingError;
use voxxa_lib::{
    drive, init_logger, make_controller, recent_log, Action, PresentationController,
    PresenterConfig, PresenterKind, Sent,
};

#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, LAYOUT_A, LAYOUT_B, SENTINEL, SHOW_A, SHOW_B, SHOW_C, SHOW_D};

const PASSWORD: &str = "stub-password-v8b";
/// Decision 7's amber ask and Decision 9's red sentence, word for word.
const DIFFERENT_SLIDE: &str = "FreeShow shows a different slide.";
const NO_PASSWORD: &str = "FreeShow's API has no password. Set one in Settings → Connections.";
/// The prompt's never-call list (Decision 10; `get_show` left it for the parser
/// in V17a, ADR-038).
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
/// Everything the driver may send (Decisions 4, 5, 6 and 10; FA-102's layout
/// count; ADR-038's `get_show`; `restore_output` is not among them: the review
/// of 2026-12-02).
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
/// names): Amazing Grace 4 slides, Be Thou My Vision 4, It Is Well 5.
fn goto(song: usize, slide: usize) -> Action {
    let (offset, title) = [
        (0, "Amazing Grace"),
        (4, "Be Thou My Vision"),
        (8, "It Is Well with My Soul"),
    ][song];
    Action::Goto {
        song_index: song,
        slide_in_song: slide,
        global_index: offset + slide,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: title.into(),
    }
}

/// The slide count the setlist defines per song (FA-102's bound).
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
    assert!(!p.select_presentation("No Such Song").await.unwrap());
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
    assert_eq!(state.presentation_name, None, "ids only (Decision 6)");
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
        assert!(err.contains("Next or Back"), "{err}");
        assert_eq!(
            stub.selects().len(),
            sent_before,
            "the next automatic Goto sends nothing"
        );
    }
}

#[tokio::test]
async fn freeshow_goto_flags_uncertain_on_timeout_without_retry() {
    let mut st = State::with_password(PASSWORD);
    // The song select is move 1 and answers at once; the jump is move 2 and
    // its read-back is held past the 750 ms verify timeout.
    st.delay = Duration::from_millis(1500);
    st.delay_from_move = 2;
    let stub = Stub::start(st);
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    let err = auto(d.as_ref(), &mut sent, 0, 3).await.unwrap_err();
    assert_eq!(err, DIFFERENT_SLIDE);
    assert!(sent.position_uncertain());
    assert_eq!(stub.selects().len(), 2, "one select, one jump, no retry");
    let err = auto(d.as_ref(), &mut sent, 0, 2).await.unwrap_err();
    assert!(err.contains("Next or Back"), "{err}");
    assert_eq!(stub.selects().len(), 2, "held: nothing sent");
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
    // Every jump names the show and the layout read back from the output
    // (Decision 3); the two song selects name the show and its first slide and
    // let FreeShow pick that show's active layout (Decision 5 on 1.6.7).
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
    // Decision 11: `get_shows` goes through the id-and-name parser; the raw
    // body (the sentinel stands for any text it carries) reaches no log line,
    // and the driver writes no file. The ids stay out of the log too.
    init_logger();
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    assert!(d.select_presentation("Be Thou My Vision").await.unwrap());
    // ADR-038: `get_show` goes through the same door. The show's words (the
    // hymn lines the stub serves), its notes and its meta (the sentinel) stay
    // out of the log; only a count is written.
    let shows = d.show_slides("Be Thou My Vision").await.unwrap().unwrap();
    assert_eq!(shows.slides.len(), 4);
    let log = recent_log().join("\n");
    assert!(
        log.contains("[FREESHOW] connected to"),
        "the sink is captured"
    );
    assert!(log.contains("[FREESHOW] show_slides 4 slides"));
    assert!(!log.contains(SENTINEL));
    assert!(!log.contains(SHOW_A) && !log.contains(SHOW_B));
    assert!(!log.contains("Be Thou"), "the title is never logged");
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
    // ADR-038: the flattened active layout as `ref()` builds it (`shows.ts:393-459`):
    // a parent, then its children, each one index; a child inherits the parent's
    // group; the stamp and the fingerprint come back; the count is the layout
    // length `goto_slide` bounds by, so no `get_show_layout` follows it.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let b = d.show_slides("Be Thou My Vision").await.unwrap().unwrap();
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
        Some("Thou my best Thought, by day or by night,"),
        "the child's own text, in its place after the parent"
    );
    assert_eq!(b.formatted.as_deref(), Some(stub::STAMP));
    assert_eq!(b.fingerprint.len(), 64);
    assert!(b.fingerprint.chars().all(|c| c.is_ascii_hexdigit()));
    // The count bounds the jump (FA-102): slide 5 of a 4-entry show is refused
    // with no `get_show_layout`, the array is the one `get_show` gave.
    assert!(d.select_presentation("Be Thou My Vision").await.unwrap());
    let err = d.goto_slide(4).await.unwrap_err();
    assert_eq!(err.to_string(), "FreeShow's show has no such slide.");
    let count = |a: &str| stub.actions().iter().filter(|x| *x == a).count();
    assert_eq!((count("get_show_layout"), count("get_show")), (0, 1));
    // An unformatted show: the refrain's group, a 4-line slide, a disabled last
    // entry that keeps its index, no stamp.
    let c = d
        .show_slides("It Is Well with My Soul")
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
        .show_slides("It Is Well with My Soul")
        .await
        .unwrap()
        .unwrap();
    assert_ne!(c2.fingerprint, c.fingerprint);
    assert_eq!(c2.slides[0].text.lines().count(), 3);
    assert_eq!(c2.slides.len(), 5);
    // No show, or two shows, for a title: `None` and no request (FA-102).
    let before = stub.requests().len();
    assert_eq!(d.show_slides("No Such Song").await.unwrap(), None);
    assert_eq!(d.show_slides("It Is Well").await.unwrap(), None);
    assert_eq!(stub.requests().len(), before);
}

#[tokio::test]
async fn freeshow_answers_while_the_output_is_cleared() {
    // The V13s defect (ADR-038 § 6): an open FreeShow whose output is cleared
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
    // The binding and the driver stay in step (Decisions 10 and 11; ADR-038:
    // `get_show` is parsed-only and allowed, no longer never-call).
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
    // V3e review, ticket 2: after the operator put another show on the
    // output, a jump names the show on the output, so it would pull the
    // output back; the driver asks instead, and the chip re-selects.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let mut sent = Sent::default();
    auto(d.as_ref(), &mut sent, 0, 2).await.unwrap();
    assert_eq!(stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 2)));
    stub.state.lock().unwrap().out = Some((SHOW_B.into(), LAYOUT_B.into(), 0));
    let before = stub.selects().len();
    let err = auto(d.as_ref(), &mut sent, 0, 3).await.unwrap_err();
    assert!(err.starts_with("FreeShow shows another song"), "{err}");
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
    // FA-102, the show side: the target is checked against the slide count of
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
    assert!(err.contains("Next or Back"), "{err}");
    assert_eq!(stub.selects().len(), 1, "held: nothing sent");
}

#[tokio::test]
async fn freeshow_goto_outside_the_song_is_refused_before_any_request() {
    // FA-102, the song side: a slide past the loaded song's count, or a song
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
        song_title: "Amazing Grace".into(),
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
    // FA-102: the select names only a show whose name matches the setlist's
    // title; anything else is Ok(false) with no request, never a best effort.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    let before = stub.requests().len();
    assert!(!d.select_presentation("Not In The Order").await.unwrap());
    assert!(!d.select_presentation("").await.unwrap());
    assert_eq!(stub.requests().len(), before, "nothing sent");
    assert!(d.select_presentation("Be Thou My Vision").await.unwrap());
    assert_eq!(stub.selects().len(), 1);
    assert_eq!(stub.selects()[0]["showId"], SHOW_B);
    // Two shows carry the title's words (a near-namesake): the show named as
    // the title wins; with no exact name nothing is sent, never a guess.
    assert!(d.select_presentation("Amazing Grace").await.unwrap());
    assert_eq!(stub.selects().last().unwrap()["showId"], SHOW_A);
    assert!(d
        .select_presentation("Amazing Grace (My Chains Are Gone)")
        .await
        .unwrap());
    assert_eq!(stub.selects().last().unwrap()["showId"], SHOW_D);
    let before = stub.requests().len();
    assert!(!d.select_presentation("It Is Well").await.unwrap());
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
    // An unblank whose read-back disagrees holds like a jump's (Decision 7).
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

/// T-03's probe line: one ask through the driver's `pinger()`, outside the presenter lock.
async fn ping(d: &dyn PresentationController) -> Result<(), PingError> {
    let line = d.pinger();
    assert!(line.is_some(), "a connected FreeShow has a probe line");
    line.unwrap().ping().await
}

#[tokio::test]
async fn freeshow_probe_line_reads_an_answer_as_answering() {
    // T-03 § 3: the probe asks `get_output` with the password in the header only; any answer in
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
    // FD-42: a 401 is `password`, never "back".
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    // The password changed in FreeShow after voxxa connected.
    let changed = "stub-other-v8b".to_string();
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
    // FD-42: a status other than 200, 204 or 401 is no answer, and none of the other causes.
    let stub = Stub::start(State::with_password(PASSWORD));
    let d = connected(&stub).await;
    stub.state.lock().unwrap().status = Some(500);
    assert_eq!(ping(d.as_ref()).await, Err(PingError::Status));
}
