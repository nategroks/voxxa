//! What reaches the audience screen: `voxxa_lib::drive` with fake presenters
//! that record every call (Q2-19). Covers the toggle-blank inversion (Q2-03,
//! audit 2), keys typed into Voxxa's own window (Q2-04, audit 3), the
//! setlist-global Goto index (Q2-05, audit 4) and the per-key position with
//! its `position_uncertain` flag (ADR-025 § 2, S-10, V8-lite).

use async_trait::async_trait;
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use voxxa_lib::listen::{self, Event, Input};
use voxxa_lib::transcription::{Hypothesis, Recognizer};
use voxxa_lib::{
    drive, make_controller, step, Action, Capabilities, Conductor, CtlError,
    PresentationController, PresenterConfig, PresenterKind, PresenterState, Sent, SmartConfig,
    Song, VadEngine,
};

struct Fake {
    kind: PresenterKind,
    caps: Capabilities,
    /// What the app reports as its selected presentation.
    presentation: Mutex<Option<String>>,
    calls: Mutex<Vec<String>>,
    /// What the audience sees, as PowerPoint and Keynote behave: (slide,
    /// black). The toggle blacks out and back; while black, any key only
    /// ends the black.
    screen: Mutex<(i64, bool)>,
    /// Keys pressed since `fail_key`, and which one (1-based) the app
    /// refuses: a key that never reaches the screen (ADR-025 § 2).
    keys: Mutex<(usize, Option<usize>)>,
    /// What `select_presentation` answers; `None` is the trait default,
    /// `Ok(false)` without a call (ADR-032 Decision 5).
    select: Option<bool>,
    /// The id a FreeShow-like driver reports instead of a name.
    presentation_id: Option<String>,
    /// The next goto's read-back disagrees (ADR-032 Decision 7).
    unverified: Mutex<bool>,
    /// The next goto gets no answer at all: a network error, nothing moved (T-06).
    unanswered: Mutex<bool>,
}

impl Fake {
    fn new(kind: PresenterKind, caps: Capabilities) -> Self {
        Self {
            kind,
            caps,
            presentation: Mutex::new(None),
            calls: Mutex::new(Vec::new()),
            screen: Mutex::new((0, false)),
            keys: Mutex::new((0, None)),
            select: None,
            presentation_id: None,
            unverified: Mutex::new(false),
            unanswered: Mutex::new(false),
        }
    }
    /// FreeShow (ADR-032): goto, select by id, ids-only state.
    fn freeshow(select: bool) -> Self {
        Self {
            select: Some(select),
            presentation_id: Some("a1b2c3d4e5f".into()),
            ..Self::new(PresenterKind::FreeShow, Capabilities::FULL)
        }
    }
    /// The `n`-th key from now fails, once, before it reaches the screen.
    fn fail_key(&self, n: usize) {
        *self.keys.lock().unwrap() = (0, Some(n));
    }
    /// The default Keystroke driver: '.' toggles blank, no goto.
    fn toggle() -> Self {
        Self::new(PresenterKind::Keystroke, Capabilities::KEYSTROKE)
    }
    /// ProPresenter 7 REST: goto + state query.
    fn goto(selected: &str) -> Self {
        let f = Self::new(PresenterKind::ProPresenter7Rest, Capabilities::FULL);
        *f.presentation.lock().unwrap() = Some(selected.into());
        f
    }
    fn log(&self, call: String) -> Result<(), CtlError> {
        if matches!(call.as_str(), "next" | "prev") {
            let mut keys = self.keys.lock().unwrap();
            keys.0 += 1;
            if keys.1 == Some(keys.0) {
                keys.1 = None;
                return Err(CtlError::Other("key refused".into()));
            }
        }
        let mut screen = self.screen.lock().unwrap();
        match call.as_str() {
            "blank" | "unblank" => screen.1 = !screen.1,
            _ if screen.1 => screen.1 = false,
            "next" => screen.0 += 1,
            "prev" => screen.0 -= 1,
            _ => {}
        }
        self.calls.lock().unwrap().push(call);
        Ok(())
    }
    /// Calls since the last take.
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }
}

#[async_trait]
impl PresentationController for Fake {
    fn kind(&self) -> PresenterKind {
        self.kind
    }
    fn capabilities(&self) -> Capabilities {
        self.caps
    }
    fn is_connected(&self) -> bool {
        true
    }
    async fn connect(&mut self, _: PresenterConfig) -> Result<(), CtlError> {
        Ok(())
    }
    async fn disconnect(&mut self) -> Result<(), CtlError> {
        Ok(())
    }
    async fn next_slide(&self) -> Result<(), CtlError> {
        self.log("next".into())
    }
    async fn prev_slide(&self) -> Result<(), CtlError> {
        self.log("prev".into())
    }
    async fn blank(&self) -> Result<(), CtlError> {
        self.log("blank".into())
    }
    async fn unblank(&self) -> Result<(), CtlError> {
        self.log("unblank".into())
    }
    async fn goto_slide(&self, index: u32) -> Result<(), CtlError> {
        if std::mem::take(&mut *self.unanswered.lock().unwrap()) {
            return Err(CtlError::Network("no answer".into()));
        }
        self.log(format!("goto {index}"))?;
        match std::mem::take(&mut *self.unverified.lock().unwrap()) {
            true => Err(CtlError::Unverified("the app shows a different slide")),
            false => Ok(()),
        }
    }
    async fn select_presentation(&self, _: &str, _: bool) -> Result<bool, CtlError> {
        match self.select {
            Some(on) => self.log("select".into()).map(|()| on),
            None => Ok(false),
        }
    }
    async fn current_state(&self) -> Result<PresenterState, CtlError> {
        Ok(PresenterState {
            presentation_name: self.presentation.lock().unwrap().clone(),
            presentation_id: self.presentation_id.clone(),
            ..Default::default()
        })
    }
}

/// Goto as the conductor emits it for setlist.example.json
/// (Amazing Grace: 4 slides, Be Thou My Vision: 4, It Is Well: 5).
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

/// Conductor action: not focused, not an operator action.
async fn auto(p: &Fake, sent: &mut Sent, action: Action) -> Result<(), CtlError> {
    drive(p, sent, &action, false, false, None).await
}

#[tokio::test]
async fn toggle_blank_is_pressed_only_when_the_state_changes() {
    let p = Fake::toggle();
    let mut sent = Sent::default();
    // First detection after launch: Voxxa has blanked nothing, so no toggle.
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert_eq!(p.take(), Vec::<String>::new());
    // Song -> Blank -> the same slide again: exactly one blank, one unblank.
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert_eq!(p.take(), ["blank", "unblank"]);
    // A second Blank while blanked must not press the toggle again.
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    assert_eq!(p.take(), ["blank"]);
    // The operator's Blank (tray, button, HTTP) shares the flag.
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    drive(&p, &mut sent, &Action::Blank, false, true, None)
        .await
        .unwrap();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["blank", "unblank", "next"]);
    assert!(!sent.blank);
}

#[tokio::test]
async fn a_step_after_a_blank_shows_the_slide_not_black() {
    // PowerPoint and Keynote: any key ends the black screen. Stepping first
    // and toggling after would end the black and then black out the verse,
    // leaving the blank state inverted for the next Blank.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    assert_eq!(*p.screen.lock().unwrap(), (0, true));
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(*p.screen.lock().unwrap(), (1, false), "slide 1, not black");
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    assert_eq!(
        *p.screen.lock().unwrap(),
        (1, true),
        "the next Blank blanks"
    );
    // OpenSong: the other toggle driver also unblanks first.
    let kind = PresenterKind::OpenSong;
    let p = Fake::new(kind, make_controller(kind).capabilities());
    let mut sent = Sent::default();
    drive(&p, &mut sent, &goto(0, 0), false, true, None)
        .await
        .unwrap();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    auto(&p, &mut sent, goto(0, 2)).await.unwrap();
    assert_eq!(p.take(), ["blank", "unblank", "next", "next"]);
}

#[tokio::test]
async fn keystrokes_are_refused_while_voxxa_has_focus() {
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    for action in [goto(0, 1), Action::Blank] {
        for operator in [false, true] {
            let r = drive(&p, &mut sent, &action, true, operator, None).await;
            assert!(r
                .unwrap_err()
                .to_string()
                .contains("focus your presentation app"));
        }
    }
    // Unblank while not blanked presses nothing, so there is nothing to refuse.
    drive(&p, &mut sent, &Action::Unblank, true, false, None)
        .await
        .unwrap();
    assert_eq!(p.take(), Vec::<String>::new(), "no key may reach Voxxa");
    // Stepping drivers record the song too since Q9W (ADR-019 § 3).
    assert_eq!(
        (sent.global, sent.song, sent.blank),
        (Some(0), Some(0), false)
    );
    // Not focused: keys go out as normal.
    drive(&p, &mut sent, &goto(0, 1), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["next"]);
    // Network drivers do not type, so focus does not matter to them.
    let p = Fake::goto("Amazing Grace");
    drive(&p, &mut Sent::default(), &goto(0, 1), true, false, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["goto 1"]);
}

#[tokio::test]
async fn a_first_goto_while_voxxa_has_focus_still_records_the_slide() {
    // The operator presses Start in Voxxa; the first detection sends no key
    // (the position is unknown), so focus must not stop it from recording
    // where the screen is. Otherwise the deck stays one slide behind.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    drive(&p, &mut sent, &goto(0, 0), true, false, None)
        .await
        .unwrap();
    assert_eq!(p.take(), Vec::<String>::new());
    // The operator clicks PowerPoint; the next line advances one slide.
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["next"]);
}

#[tokio::test]
async fn a_shorter_presentation_name_is_not_the_song() {
    // ProPresenter still shows "Grace" while the room sings Amazing Grace.
    let p = Fake::goto("Grace");
    let mut sent = Sent::default();
    assert!(auto(&p, &mut sent, goto(0, 1)).await.is_err());
    assert_eq!(p.take(), ["blank"], "no slide of the wrong presentation");
}

#[tokio::test]
async fn a_bracketed_subtitle_need_not_be_in_the_presentation_name() {
    // Planning Center: "Amazing Grace (My Chains Are Gone)"; ProPresenter:
    // "Amazing Grace". Without this the song could never be shown.
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    let action = Action::Goto {
        song_index: 0,
        slide_in_song: 1,
        global_index: 1,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: "Amazing Grace (My Chains Are Gone)".into(),
    };
    auto(&p, &mut sent, action).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
}

#[tokio::test]
async fn goto_drivers_get_the_slide_within_the_selected_song() {
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 2)).await.unwrap();
    assert_eq!(p.take(), ["goto 2"], "slide_in_song, not the setlist index");
    // Next song detected, but the app still has Amazing Grace selected:
    // blank (the safe failure) and ask the operator.
    let err = auto(&p, &mut sent, goto(1, 0)).await.unwrap_err();
    assert!(
        err.to_string().contains("select \"Be Thou My Vision\""),
        "{err}"
    );
    assert_eq!(p.take(), ["blank"]);
    // The operator selects it; the next Goto jumps and shows the slide.
    *p.presentation.lock().unwrap() = Some("Be Thou My Vision (Irish)".into());
    auto(&p, &mut sent, goto(1, 0)).await.unwrap();
    assert_eq!(p.take(), ["goto 0", "unblank"]);
    auto(&p, &mut sent, goto(1, 1)).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
}

#[tokio::test]
async fn freeshow_select_presentation_then_goto() {
    // ADR-032 Decision 5: a song change selects the song by id, then jumps;
    // the blank of the prayer before it ends after the jump as before.
    let p = Fake::freeshow(true);
    let mut sent = Sent::default();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    assert_eq!(p.take(), ["blank"]);
    auto(&p, &mut sent, goto(2, 0)).await.unwrap();
    assert_eq!(p.take(), ["select", "goto 0", "unblank"]);
    auto(&p, &mut sent, goto(2, 3)).await.unwrap();
    assert_eq!(p.take(), ["goto 3"], "no select inside the song");
    // The song chip selects again, the same song included: the operator may
    // have changed the show in the app.
    drive(&p, &mut sent, &goto(2, 0), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["select", "goto 0"]);
    // A driver whose select answers Ok(false) keeps the blank-and-ask, and
    // its ids-only state trusts the operator's chip, as one with no state did.
    let p = Fake::freeshow(false);
    let mut sent = Sent::default();
    let err = auto(&p, &mut sent, goto(1, 0)).await.unwrap_err();
    assert!(
        err.to_string().contains("select \"Be Thou My Vision\""),
        "{err}"
    );
    assert_eq!(p.take(), ["select", "blank"]);
    drive(&p, &mut sent, &goto(1, 0), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["select", "goto 0", "unblank"]);
    auto(&p, &mut sent, goto(1, 2)).await.unwrap();
    assert_eq!(p.take(), ["goto 2"]);
}

#[tokio::test]
async fn an_unverified_goto_holds_until_the_operator_confirms() {
    // ADR-032 Decision 7 through ADR-025 § 2's one setter: a goto whose
    // read-back disagrees leaves `sent` where it was, holds every conductor
    // move, and the operator's chip clears it.
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
    *p.unverified.lock().unwrap() = true;
    let err = auto(&p, &mut sent, goto(0, 2)).await.unwrap_err();
    assert!(matches!(err, CtlError::Unverified(_)), "{err}");
    assert_eq!(p.take(), ["goto 2"], "fired once, never retried");
    assert!(sent.position_uncertain());
    assert_eq!((sent.global, sent.song), (Some(1), Some(0)));
    let err = auto(&p, &mut sent, goto(0, 3)).await.unwrap_err();
    assert!(err.to_string().contains("Next or Back"), "{err}");
    // V21: the dispatch trace's reason code for a position-uncertain refusal is 2.
    assert_eq!(voxxa_lib::session::refusal_code(&err.to_string()), 2);
    assert_eq!(p.take(), Vec::<String>::new());
    drive(&p, &mut sent, &goto(0, 3), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["goto 3"]);
    assert!(!sent.position_uncertain());
}

#[tokio::test]
async fn an_out_of_range_goto_is_refused_before_any_request() {
    // FA-102: voxxa moves only to a slide the loaded song defines. The count
    // comes from the conductor (`Conductor::bound`) through
    // `commands::dispatch` and voxxad's sink; a target at or past it is refused
    // before any driver call, with the numbers, and holds (ADR-025 § 2).
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    drive(&p, &mut sent, &goto(0, 3), false, false, Some(4))
        .await
        .unwrap();
    assert_eq!(p.take(), ["goto 3"], "the last defined slide goes");
    let err = drive(&p, &mut sent, &goto(0, 4), false, false, Some(4))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "slide 5 is past the song's 4 slides");
    assert_eq!(
        p.take(),
        Vec::<String>::new(),
        "no select, no goto, no read"
    );
    assert!(sent.position_uncertain());
    assert_eq!((sent.global, sent.song), (Some(3), Some(0)), "sent stays");
    // Held until the operator confirms; the chip for a defined slide clears.
    let err = auto(&p, &mut sent, goto(0, 2)).await.unwrap_err();
    assert!(err.to_string().contains("Next or Back"), "{err}");
    drive(&p, &mut sent, &goto(0, 2), false, true, Some(4))
        .await
        .unwrap();
    assert_eq!(p.take(), ["goto 2"]);
    assert!(!sent.position_uncertain());
    // A song outside the loaded order defines 0 slides: refused the same way,
    // before the select. `None` (a caller without a setlist) leaves the bound unchecked.
    let err = drive(&p, &mut sent, &goto(1, 0), false, false, Some(0))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "slide 1 is past the song's 0 slides");
    assert_eq!(p.take(), Vec::<String>::new());
    sent.confirm_position();
    *p.presentation.lock().unwrap() = Some("Be Thou My Vision".into());
    auto(&p, &mut sent, goto(1, 0)).await.unwrap();
    assert_eq!(p.take(), ["goto 0"]);
}

#[tokio::test]
async fn a_raw_step_after_a_blank_keeps_the_toggle_in_step() {
    // Next/Prev with no song active (button, HTTP /next, Stream Deck) press
    // one raw key. In PowerPoint any key ends the black, so the flag must
    // follow, or the first detection presses the toggle and blacks out.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    drive(&p, &mut sent, &Action::Blank, false, true, None)
        .await
        .unwrap();
    step(&p, &mut sent, 1, false).await.unwrap();
    assert_eq!(*p.screen.lock().unwrap(), (1, false), "slide 1 shows");
    assert!(!sent.blank);
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert_eq!(*p.screen.lock().unwrap(), (0, false), "verse 1 visible");
    assert!(!sent.blank);
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    assert_eq!(
        *p.screen.lock().unwrap(),
        (0, true),
        "the next Blank blanks"
    );
    assert_eq!(p.take(), ["blank", "unblank", "next", "prev", "blank"]);
    // Voxxa focused: refused, nothing pressed, nothing recorded.
    let before = sent;
    assert!(step(&p, &mut sent, 1, true).await.is_err());
    assert_eq!((p.take(), sent), (vec![], before));
    // Network drivers: one key, no toggle bookkeeping.
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    step(&p, &mut sent, -1, true).await.unwrap();
    assert_eq!(p.take(), ["prev"]);
}

#[tokio::test]
async fn a_raw_step_before_any_detection_keeps_the_position_unknown() {
    // Stream Deck Next through announcement slides before any song is
    // detected: Voxxa does not know where the deck is, so the first
    // detection must press nothing rather than step from a made-up position.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    step(&p, &mut sent, 1, false).await.unwrap();
    auto(&p, &mut sent, goto(1, 1)).await.unwrap();
    assert_eq!(p.take(), ["next"], "only the operator's own key");
    assert_eq!(sent.global, Some(5));
}

#[tokio::test]
async fn drivers_without_a_per_song_slide_index_step_across_songs() {
    // PT2-05: ProPresenter WS "0:0" is the first playlist item and OpenSong
    // numbers slides across the set, so a goto would show the wrong song.
    use PresenterKind::*;
    for kind in [ProPresenter7Ws, ProPresenter6Ws, OpenSong] {
        let p = Fake::new(kind, make_controller(kind).capabilities());
        let mut sent = Sent::default();
        auto(&p, &mut sent, goto(0, 0)).await.unwrap();
        auto(&p, &mut sent, goto(1, 0)).await.unwrap();
        auto(&p, &mut sent, goto(0, 3)).await.unwrap();
        assert_eq!(
            p.take(),
            ["next", "next", "next", "next", "prev"],
            "{kind:?}"
        );
    }
}

#[tokio::test]
async fn pro_presenter_ws_skips_the_conductors_blank_and_refuses_the_operators() {
    // ADR-019 § 4's rule is shared, so it changes the drivers that had no
    // blank before Q9W: ProPresenter 7 and 6 over WebSocket. The conductor's
    // blank at a prayer used to come back "not supported" (a red light); now
    // it is skipped. The operator's Blank is still refused, before any focus
    // check.
    use PresenterKind::*;
    for kind in [ProPresenter7Ws, ProPresenter6Ws] {
        let caps = make_controller(kind).capabilities();
        assert!(!caps.can_blank, "{kind:?}");
        let p = Fake::new(kind, caps);
        let mut sent = Sent::default();
        auto(&p, &mut sent, goto(0, 0)).await.unwrap();
        auto(&p, &mut sent, goto(0, 1)).await.unwrap();
        p.take();
        auto(&p, &mut sent, Action::Blank).await.unwrap();
        auto(&p, &mut sent, Action::Unblank).await.unwrap();
        assert_eq!(p.take(), Vec::<String>::new(), "{kind:?}: no blank call");
        assert!(!sent.blank, "{kind:?}");
        for focused in [false, true] {
            let r = drive(&p, &mut sent, &Action::Blank, focused, true, None).await;
            assert!(
                matches!(r, Err(CtlError::Unsupported("blank"))),
                "{kind:?}: {r:?}"
            );
        }
        assert_eq!(p.take(), Vec::<String>::new(), "{kind:?}");
    }
}

#[tokio::test]
async fn a_prev_below_the_first_song_keeps_the_deck_position_known() {
    // Announcement slides before the first song: the operator's Prev on
    // Amazing Grace slide 0 lands on one. Global -1 used to mean "unknown",
    // so every later slide was off by the swallowed steps.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    step(&p, &mut sent, -1, false).await.unwrap();
    for (song, slide) in [(0, 1), (0, 2), (1, 0)] {
        auto(&p, &mut sent, goto(song, slide)).await.unwrap();
    }
    assert_eq!(p.screen.lock().unwrap().0, 4, "Be Thou My Vision slide 0");
    assert_eq!(p.take(), ["prev", "next", "next", "next", "next", "next"]);
}

#[tokio::test]
async fn partial_key_sequence_updates_sent_per_key_and_flags_uncertain() {
    // ADR-025 § 2 (S-10): four Rights to the next song, the third refused.
    // Before V8-lite `sent.global` was written after the loop, so the error
    // left it at 0 while the app showed slide 2, and every later move was 2 off.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert!(!sent.position_uncertain());
    // A first key that fails sent nothing (the WorshipTools guard's amber ask,
    // Q9W): not part-way, so the position stays certain and unchanged, and
    // the conductor resumes by itself once the app is in front.
    p.fail_key(1);
    assert!(auto(&p, &mut sent, goto(0, 1)).await.is_err());
    assert_eq!((p.take(), sent.global), (vec![], Some(0)));
    assert!(!sent.position_uncertain(), "nothing went: still certain");
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert_eq!(p.take(), Vec::<String>::new(), "already on slide 0");
    p.fail_key(3);
    let err = auto(&p, &mut sent, goto(1, 0)).await.unwrap_err();
    assert!(err.to_string().contains("key refused"), "{err}");
    assert_eq!(p.take(), ["next", "next"], "stopped at the failed key");
    assert_eq!(sent.global, Some(2), "start + 2: counted per key");
    // The song is the target's, as `step_from` records a passed blank: the
    // count is in the target song's slots (tests/worshiptools.rs pins why).
    assert_eq!(sent.song, Some(1), "the song follows the key too");
    assert!(sent.position_uncertain());
    // The next automatic Goto sends nothing and says why: a refusal like the
    // focus guard's, which the caller logs.
    let err = auto(&p, &mut sent, goto(1, 1)).await.unwrap_err();
    assert!(err.to_string().contains("Next or Back"), "{err}");
    assert_eq!(p.take(), Vec::<String>::new(), "nothing is sent");
    assert_eq!(
        (sent.global, sent.song),
        (Some(2), Some(1)),
        "nothing recorded"
    );
    assert!(sent.position_uncertain());
    // The conductor's Blank moves no slide, so it still goes through.
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    assert_eq!(p.take(), ["blank"]);
    assert!(sent.position_uncertain());
}

#[tokio::test]
async fn operator_confirm_clears_position_uncertain_and_the_next_goto_is_sent() {
    // The confirm is the existing manual step: the operator looks at the app
    // and presses Next or Back (button, HTTP; with a song active that is a
    // conductor Goto which `commands::manual_step` clears for, untestable
    // here without an AppHandle; with none it is a raw key, `step`) or the
    // song chip, which `drive` sees as an operator Goto.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    p.fail_key(3);
    assert!(auto(&p, &mut sent, goto(1, 0)).await.is_err());
    p.take();
    assert!(sent.position_uncertain());
    // An operator Goto (the song chip) to slide 3 from the per-key position 2.
    drive(&p, &mut sent, &goto(0, 3), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["next"]);
    assert!(!sent.position_uncertain());
    assert_eq!((sent.global, sent.song), (Some(3), Some(0)));
    // Automatic moves flow again.
    auto(&p, &mut sent, goto(1, 0)).await.unwrap();
    assert_eq!(p.take(), ["next"]);
    assert_eq!((sent.global, sent.song), (Some(4), Some(1)));
    // With no song active the operator's raw Next is the confirm too.
    p.fail_key(2);
    assert!(auto(&p, &mut sent, goto(2, 0)).await.is_err());
    assert_eq!(p.take(), ["next"]);
    assert_eq!((sent.global, sent.song), (Some(5), Some(2)));
    assert!(sent.position_uncertain());
    // A raw step that is itself lost confirms nothing.
    p.fail_key(1);
    assert!(step(&p, &mut sent, 1, false).await.is_err());
    assert!(sent.position_uncertain(), "a lost step confirms nothing");
    assert_eq!(sent.global, Some(5));
    step(&p, &mut sent, 1, false).await.unwrap();
    assert!(!sent.position_uncertain());
    assert_eq!(sent.global, Some(6));
    auto(&p, &mut sent, goto(2, 0)).await.unwrap();
    assert_eq!(p.take(), ["next", "next", "next"]);
    assert_eq!((sent.global, sent.song), (Some(8), Some(2)));
}

#[tokio::test]
async fn an_uncertain_position_holds_every_driver_until_the_operator_moves() {
    // V8b's verify and V13s's hold set the same flag through its one setter;
    // the hold is in `drive` before any driver path, so a goto driver is held
    // like a stepping one. An operator Blank is not a confirm: it says
    // nothing about where the app is.
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
    sent.mark_position_uncertain();
    let err = auto(&p, &mut sent, goto(0, 2)).await.unwrap_err();
    assert!(err.to_string().contains("Next or Back"), "{err}");
    drive(&p, &mut sent, &Action::Blank, false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["blank"]);
    assert!(sent.position_uncertain(), "a Blank is not a confirm");
    assert_eq!((sent.global, sent.song), (Some(1), Some(0)));
    drive(&p, &mut sent, &goto(0, 2), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["goto 2", "unblank"]);
    assert!(!sent.position_uncertain());
    auto(&p, &mut sent, goto(0, 3)).await.unwrap();
    assert_eq!(p.take(), ["goto 3"]);
}

#[tokio::test]
async fn hold_cancels_pending_moves() {
    // ADR-022 § 4 (the fire-time re-check), ADR-034 § 2: a move the conductor
    // fires under HOLD is cancelled where it fires, in `drive`, a Blank
    // included; the slide voxxa last sent is kept. The operator's own actions
    // pass and do not resume; a second HOLD or `/resume` lets the next move go.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["next"]);
    assert_eq!(sent.following(), 0);
    assert_eq!(sent.follow(1), 1);
    assert_eq!(sent.following(), 1);
    let err = auto(&p, &mut sent, goto(0, 2)).await.unwrap_err();
    assert!(err.to_string().contains("holding"), "{err}");
    // V21: the dispatch trace's reason code for a held refusal is 1.
    assert_eq!(voxxa_lib::session::refusal_code(&err.to_string()), 1);
    assert!(auto(&p, &mut sent, Action::Blank).await.is_err());
    assert!(auto(&p, &mut sent, Action::Unblank).await.is_err());
    assert_eq!(p.take(), Vec::<String>::new(), "nothing is sent under HOLD");
    assert_eq!(
        (sent.global, sent.song, sent.blank),
        (Some(1), Some(0), false),
        "the slide is kept"
    );
    // The operator: Back (the raw step), Blank, the song chip.
    step(&p, &mut sent, -1, false).await.unwrap();
    drive(&p, &mut sent, &Action::Blank, false, true, None)
        .await
        .unwrap();
    drive(&p, &mut sent, &goto(0, 2), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["prev", "blank", "unblank", "next", "next"]);
    assert_eq!(sent.following(), 1, "an operator move does not resume");
    // The hold is re-checked when the move fires: this one is cancelled ...
    assert!(auto(&p, &mut sent, goto(0, 3)).await.is_err());
    // ... and after the second HOLD the next one goes, from where the screen is.
    assert_eq!(sent.follow(0), 2, "a second HOLD resumes");
    assert_eq!(sent.following(), 0);
    auto(&p, &mut sent, goto(0, 3)).await.unwrap();
    assert_eq!(p.take(), ["next"]);
    assert_eq!((sent.global, sent.song), (Some(3), Some(0)));
}

#[tokio::test]
async fn stop_following_outranks_hold_and_only_the_re_arm_clears_it() {
    // ADR-034 § 2: STOP FOLLOWING is cleared only by Off then Songs (code 4),
    // never by Resume; the two flags are independent, so a hold set before a
    // stop holds on once the stop is cleared. A goto driver is held too.
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
    sent.follow(1);
    sent.follow(3);
    assert_eq!(sent.following(), 2, "a stop outranks a hold");
    sent.follow(2);
    assert_eq!(sent.following(), 2, "Resume does not clear a stop");
    assert!(auto(&p, &mut sent, goto(0, 2)).await.is_err());
    assert!(auto(&p, &mut sent, Action::Blank).await.is_err());
    assert_eq!(p.take(), Vec::<String>::new(), "a goto driver is held too");
    // The operator still moves slides (the song chip) and does not clear it.
    drive(&p, &mut sent, &goto(0, 2), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["goto 2"]);
    assert_eq!(sent.following(), 2);
    sent.follow(4);
    assert_eq!(sent.following(), 0, "Off then Songs re-arms");
    sent.follow(1);
    sent.follow(3);
    sent.follow(4);
    assert_eq!(sent.following(), 1, "the hold set before the stop holds on");
    sent.follow(2);
    auto(&p, &mut sent, goto(0, 3)).await.unwrap();
    assert_eq!(p.take(), ["goto 3"]);
    // An unknown code changes nothing; a fresh `Sent` follows.
    assert_eq!(sent.follow(9), 9);
    assert_eq!(sent.following(), 0);
    assert_eq!(Sent::default().following(), 0);
}

/// Hears the next phrase of `says` on each chunk it is fed, then nothing.
struct Says(std::vec::IntoIter<&'static str>);

impl Recognizer for Says {
    fn feed(&mut self, _: &[f32]) -> Vec<Hypothesis> {
        let Some(text) = self.0.next() else {
            return Vec::new();
        };
        let words = (text.split(' ').enumerate())
            .map(|(i, w)| (w.to_string(), i as f32 * 0.3, 0.9))
            .collect();
        vec![Hypothesis {
            words,
            end: 1.0,
            error: None,
        }]
    }
    fn bias(&mut self, _: &str) {}
}

/// The shared listening loop over six chunks of silence, the fake recogniser
/// hearing one placeholder slide per chunk, every conductor action sent through
/// `drive` as the GUI's sink does. `at_heard(n, sent)` runs when the n-th
/// hypothesis (1-based) is reported, before the conductor gets it: where a key
/// or a route flips a flag. Returns the hypotheses heard, the calls the fake
/// driver got, the length of that list at each hypothesis, the slide voxxa
/// sent last and the conductor (the follower) where it ended.
fn listen_through(at_heard: impl Fn(usize, &mut Sent)) -> Through {
    let song: Song = serde_json::from_value(serde_json::json!({
        "title": "Alpha Hymn",
        "slides": [
            { "id": 0, "text": "alpha bravo charlie delta echo foxtrot" },
            { "id": 1, "text": "golf hotel india juliet kilo lima" },
            { "id": 2, "text": "mike november oscar papa quebec romeo" },
            { "id": 3, "text": "sierra tango uniform victor whiskey xray" },
        ]
    }))
    .unwrap();
    let says = Says(
        vec![
            "alpha bravo charlie delta echo foxtrot",
            "golf hotel india juliet kilo lima",
            "mike november oscar papa quebec romeo",
            "sierra tango uniform victor whiskey xray",
        ]
        .into_iter(),
    );
    let conductor =
        tokio::sync::Mutex::new(Some(Conductor::new(vec![song], SmartConfig::default())));
    let vad = tokio::sync::Mutex::new(VadEngine::new());
    let (tx, rx) = mpsc::channel();
    for _ in 0..6 {
        tx.send(vec![0.0f32; 16000]).unwrap();
    }
    drop(tx);
    let base = Instant::now();
    let clock = |n: u64| base + Duration::from_millis(n / 16);
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let (p, mut sent) = (Fake::goto("Alpha Hymn"), Sent::default());
    let (mut heard, mut marks) = (0, Vec::new());
    let sink = |_: Instant, event: Event| match event {
        Event::Input(Input::Heard(_)) => {
            heard += 1;
            at_heard(heard, &mut sent);
            marks.push(p.calls.lock().unwrap().len());
        }
        Event::Action(action, _) => {
            let _ = rt.block_on(drive(&p, &mut sent, &action, false, false, None));
        }
        _ => {}
    };
    let run = AtomicBool::new(true);
    listen::run(rx, &run, &vad, None, &conductor, &mut { says }, clock, sink);
    let calls = p.calls.lock().unwrap().clone();
    let follower = conductor.into_inner().unwrap();
    (heard, calls, marks, sent, follower)
}

type Through = (usize, Vec<String>, Vec<usize>, Sent, Conductor);

#[test]
fn panic_stops_dispatch_keeps_listening() {
    // /panic or F20 (code 3) on the second hypothesis: the fake driver gets no
    // Goto or Blank after it, while the loop goes on hearing, aligning and
    // reporting (the `hypothesis` lines keep flowing). The control run, with
    // no panic, shows the same words would have moved the screen.
    let (heard, calls, ..) = listen_through(|_, _| {});
    assert!(heard >= 3, "the loop heard {heard} hypotheses");
    assert!(
        calls.len() >= 2,
        "the control run moved the screen: {calls:?}"
    );
    let (panicked, after, marks, ..) = listen_through(|n, sent| {
        if n == 2 {
            sent.follow(3);
        }
    });
    assert_eq!(panicked, heard, "listening goes on after the panic");
    assert_eq!(after.len(), marks[1], "nothing was sent after the panic");
    assert!(after.len() < calls.len(), "{after:?} against {calls:?}");
    assert!(after.iter().all(|c| c.starts_with("goto")), "{after:?}");
}

#[test]
fn a_held_operator_step_moves_from_the_screen_not_the_follower() {
    // ADR-022 § 4 (operator wins), ADR-034 § 2: under HOLD the follower keeps
    // aligning, so it runs ahead of the slide on screen. The operator's Next or
    // Back then steps from the screen: `commands::manual_step` takes the raw
    // step while a flag is set. A step from the follower's slide would land
    // past the screen (a Back going forward) and could carry its song.
    let (_, _, _, mut sent, mut follower) = listen_through(|n, sent| {
        if n == 3 {
            sent.follow(1);
        }
    });
    let screen = sent.global.unwrap();
    let ahead = follower.current_index() as i64;
    assert!(
        ahead > screen,
        "the follower ran ahead: {ahead} against {screen}"
    );
    let Action::Goto { global_index, .. } = follower.manual_step(-1, Instant::now()) else {
        panic!("the follower's Back is a Goto")
    };
    assert!(global_index as i64 > screen - 1, "not the screen's Back");
    let p = Fake::goto("Alpha Hymn");
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    rt.block_on(step(&p, &mut sent, -1, false)).unwrap();
    assert_eq!(p.take(), ["prev"]);
    assert_eq!((sent.global, sent.following()), (Some(screen - 1), 1));
    // `manual_step` reads the flags before it asks the follower (`held()`, every
    // hold, T-03), and its conductor path is never sent as the operator's.
    let src = include_str!("../src/commands/mod.rs");
    let body = &src[src.find("pub async fn manual_step(").unwrap()..];
    let body = &body[..body.find("\n}").unwrap()];
    let read = body.find(".held()").unwrap();
    assert!(read < body.find("cd.manual_step(").unwrap());
    assert!(body.contains("Some(cd) if !held"));
    assert!(body.contains("dispatch(app, action, total, false)"));
}

#[tokio::test]
async fn the_resume_answer_corrects_the_count_it_asked_about_by_one_and_once() {
    // V14 review, finding 1: the Resume card asks about the slide voxxa counts
    // (`sent.global`, `get_status`'s `sent_slide`), which trails the conductor's
    // target after a key failed part-way, and its answer moves that count by
    // one slide at most, only while the position is uncertain.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert!(!sent.resume(-1), "a certain position takes no answer");
    assert_eq!(sent.global, Some(0));
    p.fail_key(3);
    assert!(auto(&p, &mut sent, goto(1, 0)).await.is_err());
    p.take();
    // Two keys went: voxxa counts slide 2, the screen shows 2, the conductor's target was 4.
    assert_eq!((sent.global, p.screen.lock().unwrap().0), (Some(2), 2));
    assert!(
        !sent.resume(5) && !sent.resume(-2),
        "never more than one slide"
    );
    assert!(sent.position_uncertain());
    assert!(sent.resume(0), "Yes: the screen shows the counted slide");
    assert_eq!(sent.global, Some(2));
    assert!(!sent.position_uncertain());
    assert!(!sent.resume(-1), "a late or second answer changes nothing");
    assert_eq!(sent.global, Some(2));
    // The next automatic move steps from the count the minder confirmed.
    auto(&p, &mut sent, goto(1, 1)).await.unwrap();
    assert_eq!(p.take(), ["next", "next", "next"]);
    assert_eq!((sent.global, p.screen.lock().unwrap().0), (Some(5), 5));
    // "No, it's behind" moves the count one back (the arithmetic: the Fake cannot
    // show a key that reached the screen and still reported a failure).
    p.fail_key(2);
    assert!(auto(&p, &mut sent, goto(2, 0)).await.is_err());
    assert_eq!(sent.global, Some(6));
    assert!(sent.resume(-1));
    assert_eq!((sent.global, sent.position_uncertain()), (Some(5), false));
}

#[tokio::test]
async fn a_raw_step_is_one_key_and_one_slide_whatever_its_delta() {
    // V14 review, finding 4: the screen's `step_manual` takes a number. A raw
    // step presses one key, so it counts one slide; a 0 presses nothing.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    p.take();
    step(&p, &mut sent, 5, false).await.unwrap();
    assert_eq!((p.take(), sent.global), (vec!["next".to_string()], Some(2)));
    step(&p, &mut sent, -3, false).await.unwrap();
    assert_eq!((p.take(), sent.global), (vec!["prev".to_string()], Some(1)));
    assert!(step(&p, &mut sent, 0, false).await.is_err());
    assert_eq!((p.take(), sent.global), (Vec::<String>::new(), Some(1)));
}

#[test]
fn a_reconnect_is_refused_while_voxxa_follows_and_changes_nothing() {
    // T-03 § 3 R2: while a session runs and voxxa follows (a watchdog hold is short and automatic,
    // so it still counts as following), Connect is refused before anything connects, and the
    // check, a read of `Sent`, moves no flag.
    let mut sent = Sent::default();
    sent.global = Some(3);
    let refusal = Err("Stop following first, then connect.".to_string());
    assert_eq!(sent.may_reconnect(true), refusal, "following");
    sent.follow(5);
    sent.set_watchdog_reason(4);
    let before = sent;
    assert_eq!(sent.may_reconnect(true), refusal, "a watchdog hold");
    assert_eq!(sent, before, "the check changes nothing");
}

#[tokio::test]
async fn a_reconnect_in_manual_or_off_keeps_stop_and_the_holds_and_forgets_only_the_sent_slide() {
    // T-03 § 3 R2, § 4: in Manual a reconnect is allowed and keeps STOP, the watchdog's hold, its
    // reason and the uncertain position; only the slide voxxa sent (`global`, `song`, `blank`) is
    // forgotten. Off (no session) allows it in every state.
    let p = Fake::goto("Amazing Grace");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    for op in [0, 3, 5] {
        let mut off = sent;
        off.follow(op);
        assert_eq!(off.may_reconnect(false), Ok(()), "Off, after code {op}");
    }
    sent.follow(5);
    sent.set_watchdog_reason(5);
    sent.mark_position_uncertain();
    sent.follow(3);
    assert_eq!(sent.may_reconnect(true), Ok(()), "Manual allows it");
    assert_eq!(
        (sent.global, sent.song, sent.blank),
        (Some(1), Some(0), true)
    );
    sent.reconnect();
    assert_eq!((sent.global, sent.song, sent.blank), (None, None, false));
    assert_eq!(sent.following(), 2, "STOP kept");
    assert_eq!(sent.hold_reason(), 2);
    sent.follow(4);
    assert_eq!(
        (sent.following(), sent.hold_reason()),
        (1, 5),
        "the watchdog's hold and its reason kept"
    );
    assert!(sent.position_uncertain(), "the uncertain position kept");
}

#[tokio::test]
async fn after_the_probes_stop_no_conductor_move_or_blank_reaches_the_lost_app() {
    // T-03 § 3 L1: a lost app puts voxxa in Manual through STOP (`follow(3)`), so `drive` sends no
    // conductor move and no blank to it; the operator's own move still goes.
    let p = Fake::freeshow(true);
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    p.take();
    sent.follow(3);
    assert!(auto(&p, &mut sent, goto(0, 2)).await.is_err());
    assert!(auto(&p, &mut sent, Action::Blank).await.is_err());
    assert_eq!(p.take(), Vec::<String>::new(), "nothing reaches it");
    drive(&p, &mut sent, &goto(0, 2), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["select", "goto 2"], "the operator's move goes");
}

#[test]
fn the_short_hold_holds_without_showing_as_a_persons_hold() {
    // T-03 § 3, the short automatic hold (FA-102): `held()` reads it, but `following()` and
    // `hold_reason()` (what `get_status` and the Run card read) do not, so it never shows as a
    // person's HOLD; it lifts when the probe says so, and a STOP holds either way.
    let mut sent = Sent::default();
    sent.hold_unsure(true);
    assert!(sent.held());
    assert_eq!((sent.following(), sent.hold_reason()), (0, 0));
    sent.hold_unsure(false);
    assert!(!sent.held(), "the hold lifts");
    sent.follow(3);
    assert!(sent.held());
    sent.hold_unsure(true);
    sent.hold_unsure(false);
    assert!(sent.held(), "STOP holds either way");
}

#[tokio::test]
async fn under_the_short_hold_a_conductor_move_is_refused_and_the_operators_goes() {
    // T-03 § 3 (FA-102): while the probe is unsure, `drive` refuses a conductor Goto and Blank
    // before any request, with the held refusal (`reason_code` 1); the operator's own move passes.
    // Once the hold lifts, the same conductor Goto goes.
    let p = Fake::freeshow(true);
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    p.take();
    sent.hold_unsure(true);
    for action in [goto(0, 2), Action::Blank] {
        let err = auto(&p, &mut sent, action).await.unwrap_err().to_string();
        assert_eq!(voxxa_lib::session::refusal_code(&err), 1, "{err}");
    }
    assert_eq!(p.take(), Vec::<String>::new(), "no request under the hold");
    drive(&p, &mut sent, &goto(0, 3), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["select", "goto 3"], "the operator's move goes");
    sent.hold_unsure(false);
    auto(&p, &mut sent, goto(0, 2)).await.unwrap();
    assert_eq!(p.take(), ["goto 2"], "the hold lifted: it goes");
}

#[tokio::test]
async fn after_a_hand_move_no_conductor_blank_or_goto_goes_and_the_operators_move_does() {
    // T-06 (FD-27, US-73): a hand move puts voxxa in Manual through the step, so the conductor's
    // Blank and Goto are refused before any request: the operator's slide stays. The operator's
    // own move still goes.
    let p = Fake::freeshow(true);
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    p.take();
    let by = voxxa_lib::flags::ManualBy::Moved;
    voxxa_lib::position::manual::enter_manual(&mut sent, 3, 2, true, by);
    assert!(auto(&p, &mut sent, Action::Blank).await.is_err());
    assert!(auto(&p, &mut sent, goto(0, 2)).await.is_err());
    assert_eq!(p.take(), Vec::<String>::new(), "nothing reaches the app");
    drive(&p, &mut sent, &goto(0, 3), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["select", "goto 3"], "the operator's move goes");
}

#[tokio::test]
async fn a_song_chip_ends_the_hold_only_once_its_goto_lands() {
    // T-06 round 5 (G-0017 item 3, FA-102): an operator Goto is the confirm only once it lands.
    // One the app never answered leaves the hold set; the same Goto answered clears it.
    let p = Fake::freeshow(true);
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    sent.mark_position_uncertain();
    *p.unanswered.lock().unwrap() = true;
    let chip = drive(&p, &mut sent, &goto(1, 0), false, true, None).await;
    assert!(chip.is_err());
    assert!(sent.position_uncertain(), "a press that never landed");
    drive(&p, &mut sent, &goto(1, 0), false, true, None)
        .await
        .unwrap();
    assert!(!sent.position_uncertain(), "it landed: cleared");
    // A stepping driver whose first key fails under an operator Goto sent nothing: still held.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    sent.mark_position_uncertain();
    p.fail_key(1);
    let step = drive(&p, &mut sent, &goto(0, 2), false, true, None).await;
    assert!(step.is_err());
    assert!(sent.position_uncertain(), "the first key failed");
}
