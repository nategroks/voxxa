//! What reaches the audience screen: `voxxa_lib::drive` with fake presenters
//! that record every call. Covers the toggle-blank inversion,
//! keys typed into voxxa's own window, the
//! setlist-global Goto index and the per-key position with
//! its `position_uncertain` flag.

use async_trait::async_trait;
use futures_util::FutureExt;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use voxxa_lib::evidence::reader::{Order, ReaderConfig};
use voxxa_lib::flags::ManualBy;
use voxxa_lib::listen::{self, Event, Heard, Input};
use voxxa_lib::position::anchor::{send_on, By};
use voxxa_lib::position::manual::{enter_manual, refused, step_on, take_back};
use voxxa_lib::position::{rearm_on, HELD_MSG, STOP_FIRST};
use voxxa_lib::session::{refusal_code, Recorder};
use voxxa_lib::transcription::{Hypothesis, Recognizer};
use voxxa_lib::{
    drive, make_controller, status_on, step, Action, Capabilities, Conductor, CtlError,
    PresentationController, PresenterConfig, PresenterKind, PresenterState, Sent, Sessions,
    Setlist, SmartConfig, Song, TranscriptionEngine, VadEngine,
};

struct Fake {
    kind: PresenterKind,
    caps: Capabilities,
    /// What the app reports as its selected presentation.
    presentation: Mutex<Option<String>>,
    calls: Arc<Mutex<Vec<String>>>,
    /// What the audience sees, as PowerPoint and Keynote behave: (slide,
    /// black). The toggle blacks out and back; while black, any key only
    /// ends the black.
    screen: Mutex<(i64, bool)>,
    /// Keys pressed since `fail_key`, and which one (1-based) the app
    /// refuses: a key that never reaches the screen.
    keys: Mutex<(usize, Option<usize>)>,
    /// What `select_presentation` answers; `None` is the trait default,
    /// `Ok(false)` without a call.
    select: Option<bool>,
    /// The id a FreeShow-like driver reports instead of a name.
    presentation_id: Option<String>,
    /// The next goto's read-back disagrees.
    unverified: Arc<Mutex<bool>>,
    /// The next goto gets no answer at all: a network error, nothing moved.
    unanswered: Arc<Mutex<bool>>,
    /// The app is gone: no question and no blank gets an answer.
    lost: bool,
    /// Nothing is on the output: FreeShow reports that as an error, though it answers.
    cleared: bool,
}

impl Fake {
    fn new(kind: PresenterKind, caps: Capabilities) -> Self {
        Self {
            kind,
            caps,
            presentation: Mutex::new(None),
            calls: Arc::default(),
            screen: Mutex::new((0, false)),
            keys: Mutex::new((0, None)),
            select: None,
            presentation_id: None,
            unverified: Arc::default(),
            unanswered: Arc::default(),
            lost: false,
            cleared: false,
        }
    }
    /// FreeShow: goto, select by id, ids-only state.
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
    /// What a question gets from the app: nothing once it is gone.
    fn asked(&self) -> Result<(), CtlError> {
        match self.lost {
            true => Err(CtlError::Network("no answer".into())),
            false => Ok(()),
        }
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
    /// The app takes a moment to answer, so what waits for the presenter lock is waiting by then.
    async fn blank(&self) -> Result<(), CtlError> {
        tokio::task::yield_now().await;
        self.log("blank".into())?;
        self.asked()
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
    async fn answers(&self) -> bool {
        !self.lost
    }
    async fn current_state(&self) -> Result<PresenterState, CtlError> {
        self.asked()?;
        if self.cleared {
            return Err(CtlError::Other("nothing on the output".into()));
        }
        Ok(PresenterState {
            presentation_name: self.presentation.lock().unwrap().clone(),
            presentation_id: self.presentation_id.clone(),
            ..Default::default()
        })
    }
}

/// Goto as the conductor emits it for setlist.example.json
/// (Song A: 4 slides, Song B: 4, Song C: 5).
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

/// Conductor action: not focused, not an operator action.
async fn auto(p: &Fake, sent: &mut Sent, action: Action) -> Result<(), CtlError> {
    drive(p, sent, &action, false, false, None).await
}

#[tokio::test]
async fn toggle_blank_is_pressed_only_when_the_state_changes() {
    let p = Fake::toggle();
    let mut sent = Sent::default();
    // First detection after launch: voxxa has blanked nothing, so no toggle.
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
    // OpenSong steps under its black, so the room sees neither the old verse nor the slides between.
    let kind = PresenterKind::OpenSong;
    let p = Fake::new(kind, make_controller(kind).capabilities());
    let mut sent = Sent::default();
    drive(&p, &mut sent, &goto(0, 0), false, true, None)
        .await
        .unwrap();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    auto(&p, &mut sent, goto(0, 2)).await.unwrap();
    assert_eq!(p.take(), ["blank", "next", "next", "unblank"]);
    // The operator lifted the black in OpenSong: voxxa's Blank asks the driver again.
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    assert_eq!(p.take(), ["blank", "blank"]);
}

#[tokio::test]
async fn keystrokes_are_refused_while_voxxa_has_focus() {
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    for action in [goto(0, 1), Action::Blank] {
        for operator in [false, true] {
            let r = drive(&p, &mut sent, &action, true, operator, None).await;
            assert_eq!(
                r.unwrap_err().to_string(),
                "Click your slides app first. I can only change its slides while its window is in front."
            );
        }
    }
    // Unblank while not blanked presses nothing, so there is nothing to refuse.
    drive(&p, &mut sent, &Action::Unblank, true, false, None)
        .await
        .unwrap();
    assert_eq!(p.take(), Vec::<String>::new(), "no key may reach voxxa");
    // Stepping drivers record the song too.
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
    let p = Fake::goto("Song A");
    drive(&p, &mut Sent::default(), &goto(0, 1), true, false, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["goto 1"]);
}

#[tokio::test]
async fn a_first_goto_while_voxxa_has_focus_still_records_the_slide() {
    // The operator presses Start in voxxa; the first detection sends no key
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
    // ProPresenter still shows "Song" while the room sings Song A.
    let p = Fake::goto("Song");
    let mut sent = Sent::default();
    assert!(auto(&p, &mut sent, goto(0, 1)).await.is_err());
    assert_eq!(p.take(), ["blank"], "no slide of the wrong presentation");
}

#[tokio::test]
async fn a_bracketed_subtitle_need_not_be_in_the_presentation_name() {
    // Planning Center: "Song A (Another Chorus)"; ProPresenter:
    // "Song A". Without this the song could never be shown.
    let p = Fake::goto("Song A");
    let mut sent = Sent::default();
    let action = Action::Goto {
        song_index: 0,
        slide_in_song: 1,
        global_index: 1,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: "Song A (Another Chorus)".into(),
    };
    auto(&p, &mut sent, action).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
}

#[tokio::test]
async fn goto_drivers_get_the_slide_within_the_selected_song() {
    let p = Fake::goto("Song A");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 2)).await.unwrap();
    assert_eq!(p.take(), ["goto 2"], "slide_in_song, not the setlist index");
    // Next song detected, but the app still has Song A selected:
    // blank (the safe failure) and ask the operator.
    let err = auto(&p, &mut sent, goto(1, 0)).await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "In ProPresenter 7.9+, open “Song B” and click its first slide. Then I'll go on."
    );
    assert_eq!(p.take(), ["blank"]);
    // The operator selects it; the next Goto jumps and shows the slide.
    *p.presentation.lock().unwrap() = Some("Song B (Old Tune)".into());
    auto(&p, &mut sent, goto(1, 0)).await.unwrap();
    assert_eq!(p.take(), ["goto 0", "unblank"]);
    auto(&p, &mut sent, goto(1, 1)).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
}

#[tokio::test]
async fn freeshow_select_presentation_then_goto() {
    // A song change selects the song by id, then jumps;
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
    assert_eq!(
        err.to_string(),
        "In FreeShow, open “Song B”. Then press “Let voxxa change slides”."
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
async fn an_app_that_does_not_answer_is_no_other_song() {
    // The app is gone when the next song starts: its own error comes back, so the light says that voxxa
    // can't change the slide. "Open this song" would send a person to an app that isn't there. The blank
    // is tried all the same, and a person's click on a song hears the same.
    for (app, calls) in [
        (Fake::goto("Song A"), &["blank"][..]),
        (Fake::freeshow(false), &["select", "blank"]),
    ] {
        let p = Fake { lost: true, ..app };
        for operator in [false, true] {
            let mut sent = Sent::default();
            let said = drive(&p, &mut sent, &goto(1, 0), false, operator, None).await;
            assert!(matches!(said, Err(CtlError::Network(_))), "{said:?}");
            assert_eq!(p.take(), calls);
            assert!(!sent.blank, "the blank never went");
        }
    }
    // A FreeShow with nothing on its output says so with an error too, but it answers: the song is asked for.
    let p = Fake {
        cleared: true,
        ..Fake::freeshow(false)
    };
    let said = auto(&p, &mut Sent::default(), goto(1, 0)).await;
    assert_eq!(
        said.unwrap_err().to_string(),
        "In FreeShow, open “Song B”. Then press “Let voxxa change slides”."
    );
}

#[tokio::test]
async fn a_propresenter_that_was_closed_is_no_other_song() {
    // The real driver: ProPresenter answers its connect, then it is closed.
    let app = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = app.local_addr().unwrap().port();
    let once = std::thread::spawn(move || {
        let (mut ask, _) = app.accept().unwrap();
        let mut head = BufReader::new(ask.try_clone().unwrap()).lines();
        while head.next().is_some_and(|line| !line.unwrap().is_empty()) {}
        let reply = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}";
        ask.write_all(reply.as_bytes()).unwrap();
    });
    let mut p = make_controller(PresenterKind::ProPresenter7Rest);
    let cfg = PresenterConfig {
        host: Some("127.0.0.1".into()),
        port: Some(port),
        ..Default::default()
    };
    p.connect(cfg).await.unwrap();
    once.join().unwrap(); // the port is closed from here on
    let said = drive(
        p.as_ref(),
        &mut Sent::default(),
        &goto(1, 0),
        false,
        false,
        None,
    )
    .await;
    assert!(matches!(said, Err(CtlError::Network(_))), "{said:?}");
}

#[tokio::test]
async fn an_unverified_goto_holds_until_the_operator_confirms() {
    // Through the one setter: a goto whose
    // read-back disagrees leaves `sent` where it was, holds every conductor
    // move, and the operator's chip clears it.
    let p = Fake::goto("Song A");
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
    assert!(err.to_string().contains("by hand"), "{err}");
    // The dispatch trace's reason code for a position-uncertain refusal is 2.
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
    // voxxa moves only to a slide the loaded song defines. The count
    // comes from the conductor (`Conductor::bound`) through
    // `commands::dispatch` and voxxad's sink; a target at or past it is refused
    // before any driver call, with the numbers, and holds.
    let p = Fake::goto("Song A");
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
    assert!(err.to_string().contains("by hand"), "{err}");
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
    *p.presentation.lock().unwrap() = Some("Song B".into());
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
    // voxxa focused: refused, nothing pressed, nothing recorded.
    let before = sent;
    assert!(step(&p, &mut sent, 1, true).await.is_err());
    assert_eq!((p.take(), sent), (vec![], before));
    // Network drivers: one key, no toggle bookkeeping.
    let p = Fake::goto("Song A");
    let mut sent = Sent::default();
    step(&p, &mut sent, -1, true).await.unwrap();
    assert_eq!(p.take(), ["prev"]);
    // OpenSong's black stays through a Next, so a Next by hand lifts it, after the slide.
    let kind = PresenterKind::OpenSong;
    let p = Fake::new(kind, make_controller(kind).capabilities());
    let mut sent = Sent::default();
    auto(&p, &mut sent, Action::Blank).await.unwrap();
    step(&p, &mut sent, 1, false).await.unwrap();
    step(&p, &mut sent, 1, false).await.unwrap();
    assert_eq!(p.take(), ["blank", "next", "unblank", "next"]);
    assert!(!sent.blank);
}

#[tokio::test]
async fn a_raw_step_before_any_detection_keeps_the_position_unknown() {
    // Stream Deck Next through announcement slides before any song is
    // detected: voxxa does not know where the deck is, so the first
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
    // ProPresenter WS "0:0" is the first playlist item and OpenSong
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
    // The rule is shared with the drivers that have no
    // blank: ProPresenter 7 and 6 over WebSocket. The conductor's
    // blank at a prayer is no "not supported" (a red light):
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
    // Song A slide 0 lands on one. Global -1 used to mean "unknown",
    // so every later slide was off by the swallowed steps.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    step(&p, &mut sent, -1, false).await.unwrap();
    for (song, slide) in [(0, 1), (0, 2), (1, 0)] {
        auto(&p, &mut sent, goto(song, slide)).await.unwrap();
    }
    assert_eq!(p.screen.lock().unwrap().0, 4, "Song B slide 0");
    assert_eq!(p.take(), ["prev", "next", "next", "next", "next", "next"]);
}

#[tokio::test]
async fn partial_key_sequence_updates_sent_per_key_and_flags_uncertain() {
    // Four Rights to the next song, the third refused.
    // `sent.global` is written key by key: written after the loop, the error
    // would leave it at 0 while the app shows slide 2, and every later move would be 2 off.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert!(!sent.position_uncertain());
    // A first key that fails sent nothing (the WorshipTools guard's amber
    // ask): not part-way, so the position stays certain and unchanged, and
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
    assert!(err.to_string().contains("by hand"), "{err}");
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
    // conductor Goto which `position::manual::step_on` clears for, tested in
    // tests/reanchor.rs; with none it is a raw key, `step`) or the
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
    // The check of a jump sets the same flag through its one setter;
    // the hold is in `drive` before any driver path, so a goto driver is held
    // like a stepping one. An operator Blank is not a confirm: it says
    // nothing about where the app is.
    let p = Fake::goto("Song A");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
    sent.mark_position_uncertain();
    let err = auto(&p, &mut sent, goto(0, 2)).await.unwrap_err();
    assert!(err.to_string().contains("by hand"), "{err}");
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
    // The re-check when a move fires: a move the conductor
    // fires under a hold (the watchdog's, the only one there
    // is) is cancelled where it fires, in `drive`, a Blank
    // included; the slide voxxa last sent is kept. The operator's own actions
    // pass and do not clear it; the watchdog's clear lets the next move go.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["next"]);
    assert_eq!(sent.following(), 0);
    assert_eq!(sent.follow(5), 5);
    assert_eq!(sent.following(), 1);
    let err = auto(&p, &mut sent, goto(0, 2)).await.unwrap_err();
    assert!(err.to_string().contains("holding"), "{err}");
    // The dispatch trace's reason code for a held refusal is 1.
    assert_eq!(voxxa_lib::session::refusal_code(&err.to_string()), 1);
    assert!(auto(&p, &mut sent, Action::Blank).await.is_err());
    assert!(auto(&p, &mut sent, Action::Unblank).await.is_err());
    assert_eq!(p.take(), Vec::<String>::new(), "nothing sent under a hold");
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
    assert_eq!(sent.following(), 1, "an operator move keeps the hold");
    // The hold is re-checked when the move fires: this one is cancelled ...
    assert!(auto(&p, &mut sent, goto(0, 3)).await.is_err());
    // ... and after the watchdog's clear the next one goes, from where the screen is.
    assert_eq!(sent.follow(6), 6, "the watchdog clears its hold");
    assert_eq!(sent.following(), 0);
    auto(&p, &mut sent, goto(0, 3)).await.unwrap();
    assert_eq!(p.take(), ["next"]);
    assert_eq!((sent.global, sent.song), (Some(3), Some(0)));
}

#[tokio::test]
async fn stop_following_outranks_hold_and_only_the_re_arm_clears_it() {
    // STOP is cleared only by the re-arm (code 4), never by the
    // watchdog's clear; the re-arm clears a watchdog hold set
    // before the stop too. A goto driver is held too.
    let p = Fake::goto("Song A");
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    assert_eq!(p.take(), ["goto 1"]);
    sent.follow(5);
    sent.follow(3);
    assert_eq!(sent.following(), 2, "a stop outranks a hold");
    sent.follow(6);
    assert_eq!(sent.following(), 2, "the watchdog's clear keeps STOP");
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
    assert_eq!(sent.following(), 0, "the re-arm clears the stop");
    sent.follow(5);
    sent.follow(3);
    sent.follow(4);
    assert_eq!(sent.following(), 0, "and the hold set before it");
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
    fn hop(&self) -> Duration {
        Duration::from_secs(1)
    }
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

/// Runs `hook` while the second hop is decoded, where the loop holds no lock.
struct Hooked<F> {
    says: Says,
    hops: usize,
    hook: F,
}

impl<F: FnMut()> Recognizer for Hooked<F> {
    fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis> {
        self.hops += 1;
        if self.hops == 2 {
            (self.hook)();
        }
        self.says.feed(pcm16k)
    }
    fn bias(&mut self, _: &str) {}
    fn hop(&self) -> Duration {
        Duration::from_secs(1)
    }
}

/// What `listen_ended` saw: the driver's calls when the hook ran and at the end, the types of the
/// lines the session log got after the hook, the slide the hook left the conductor on and where it
/// ended, and what `listen::run` returned.
struct Ended {
    calls_at_hook: usize,
    calls: Vec<String>,
    logged_after: Vec<String>,
    left: usize,
    ended: usize,
    lost: bool,
}

/// `listen_through`'s loop, with a hook that reaches the run flag and the
/// conductor. While the second hop is decoded, before the loop logs or applies anything of that
/// hop, the hook takes the conductor lock, puts the conductor two slides on (a stand-in for the
/// anchor), clears the run flag when `end` (Off, or the hand-back's anchor) and releases the lock.
/// Every line `voxxad`'s log gets after it is kept. (Not in the sink: the `window`
/// line is an input, reported under the conductor lock like the others.)
fn listen_ended(end: bool) -> Ended {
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
        ]
        .into_iter(),
    );
    let conductor =
        tokio::sync::Mutex::new(Some(Conductor::new(vec![song], SmartConfig::default())));
    let vad = tokio::sync::Mutex::new(VadEngine::new());
    let (tx, rx) = mpsc::channel();
    for _ in 0..4 {
        tx.send(vec![0.0f32; 16000]).unwrap();
    }
    drop(tx);
    let base = Instant::now();
    let clock = |n: u64| base + Duration::from_millis(n / 16);
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let (p, mut sent, run) = (
        Fake::goto("Alpha Hymn"),
        Sent::default(),
        AtomicBool::new(true),
    );
    let hooked = std::cell::Cell::new(false);
    let (mut recorder, mut logged_after) = (Recorder::new(base), Vec::new());
    let (mut calls_at_hook, mut left) = (0, 0);
    let hook = || {
        let mut cl = conductor.blocking_lock();
        let c = cl.as_mut().unwrap();
        for _ in 0..2 {
            c.manual_step(1, Instant::now());
        }
        left = c.current_index();
        if end {
            run.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        hooked.set(true);
        calls_at_hook = p.calls.lock().unwrap().len();
    };
    let mut hop = Hooked {
        says,
        hops: 0,
        hook,
    };
    let sink = |now: Instant, event: Event| {
        for line in recorder.lines(now, &event) {
            if hooked.get() {
                let line: serde_json::Value = serde_json::from_str(&line.to_json()).unwrap();
                logged_after.push(line["type"].as_str().unwrap().to_string());
            }
        }
        if let Event::Action(action, _) = event {
            let _ = rt.block_on(drive(&p, &mut sent, &action, false, false, None));
        }
    };
    let lost = listen::run(rx, &run, &vad, None, &conductor, &mut hop, clock, sink);
    let calls = p.calls.lock().unwrap().clone();
    let ended = conductor.into_inner().unwrap().current_index();
    Ended {
        calls_at_hook,
        calls,
        logged_after,
        left,
        ended,
        lost,
    }
}

#[test]
fn a_loop_whose_run_ended_applies_and_logs_nothing_more() {
    // Once its run flag is cleared, read under the conductor
    // lock, the loop applies nothing (no move, the conductor where the anchor left it) and logs no
    // input it did not apply, the hop's window included, so a replay of its log applies
    // nothing it did not. The control run, with the flag left set, logs the second hop, its window
    // first, and moves the screen on it.
    let e = listen_ended(true);
    assert_eq!(
        e.calls.len(),
        e.calls_at_hook,
        "no driver call after the run ended"
    );
    assert_eq!(e.ended, e.left, "the conductor where the anchor left it");
    assert!(
        e.logged_after.is_empty(),
        "logged after the run ended: {:?}",
        e.logged_after
    );
    assert!(!e.lost, "a stop, not a device loss");
    let control = listen_ended(false);
    assert_eq!(
        control.logged_after[..2],
        ["window", "hypothesis"],
        "the control logs the second hop"
    );
    assert!(
        control.calls.len() > control.calls_at_hook,
        "the control moves the screen: {:?}",
        control.calls
    );
}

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
    // The operator wins: under a hold (the watchdog's)
    // the follower keeps aligning, so it
    // runs ahead of the slide on screen. The operator's Next or Back then steps
    // from the screen: `position::manual::step_on` takes the raw step while a flag is
    // set. A step from the follower's slide would land past the screen (a Back
    // going forward) and could carry its song.
    let (_, _, _, mut sent, mut follower) = listen_through(|n, sent| {
        if n == 3 {
            sent.follow(5);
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
    // The app's Next and Back one (`step_on`, the parts `commands::manual_step` passes)
    // read the holds before they ask the follower (`held()`, every hold): one raw
    // key from the screen, no Goto, and the follower does not step. That its conductor
    // path is never the operator's to `drive` is tests/reanchor.rs's "one jump".
    let at = follower.current_index();
    let pres: tokio::sync::Mutex<Box<dyn PresentationController>> =
        tokio::sync::Mutex::new(Box::new(Fake::goto("Alpha Hymn")));
    let parts = (
        tokio::sync::Mutex::new(Some(follower)),
        tokio::sync::Mutex::new(sent),
    );
    let (r, told) = rt.block_on(step_on(&pres, (&parts.0, &parts.1), -1, false));
    assert_eq!((r, told.is_none()), (Ok(()), true), "one raw key, no Goto");
    assert_eq!(parts.1.blocking_lock().global, Some(screen - 2));
    let follower_at = parts.0.blocking_lock().as_ref().map(|c| c.current_index());
    assert_eq!(follower_at, Some(at), "the follower did not step");
}

#[tokio::test]
async fn the_resume_answer_corrects_the_count_it_asked_about_by_one_and_once() {
    // The Resume card asks about the slide voxxa counts
    // (`sent.global`, `get_status`'s `sent_slide`), which trails the conductor's
    // target after a key failed part-way, and its answer moves that count by
    // one slide at most, only while the position is uncertain.
    let p = Fake::toggle();
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 0)).await.unwrap();
    assert!(!sent.resume(0, -1), "a certain position takes no answer");
    assert_eq!(sent.global, Some(0));
    p.fail_key(3);
    assert!(auto(&p, &mut sent, goto(1, 0)).await.is_err());
    p.take();
    // Two keys went: voxxa counts slide 2, the screen shows 2, the conductor's target was 4.
    assert_eq!((sent.global, p.screen.lock().unwrap().0), (Some(2), 2));
    assert!(
        !sent.resume(2, 5) && !sent.resume(2, -2),
        "never more than one slide"
    );
    assert!(sent.position_uncertain());
    assert!(sent.resume(2, 0), "Yes: the screen shows the counted slide");
    assert_eq!(sent.global, Some(2));
    assert!(!sent.position_uncertain());
    assert!(
        !sent.resume(2, -1),
        "a late or second answer changes nothing"
    );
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
    assert!(sent.resume(6, -1));
    assert_eq!((sent.global, sent.position_uncertain()), (Some(5), false));
}

#[tokio::test]
async fn a_raw_step_is_one_key_and_one_slide_whatever_its_delta() {
    // The screen's `step_manual` takes a number. A raw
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
    // While a session runs and voxxa follows (a watchdog hold is short and automatic,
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
    // In Manual a reconnect is allowed and keeps STOP, the watchdog's hold, its
    // reason and the uncertain position; only the slide voxxa sent (`global`, `song`, `blank`) is
    // forgotten. Off (no session) allows it in every state.
    let p = Fake::goto("Song A");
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
    // Only the sent slide goes: STOP, the watchdog's hold and its reason, and the uncertain
    // position stay as they were (a re-arm clears the watchdog's hold, so the
    // whole `Sent` is compared instead).
    let mut kept = sent;
    (kept.global, kept.song, kept.blank) = (None, None, false);
    sent.reconnect();
    assert_eq!(sent, kept);
    assert_eq!((sent.following(), sent.hold_reason()), (2, 2), "STOP kept");
    assert!(sent.position_uncertain(), "the uncertain position kept");
}

#[tokio::test]
async fn after_the_probes_stop_no_conductor_move_or_blank_reaches_the_lost_app() {
    // A lost app puts voxxa in Manual through STOP (`follow(3)`), so `drive` sends no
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
    // The short automatic hold: `held()` reads it, but `following()` and
    // `hold_reason()` (what `get_status` and the Run card read) do not, so it never shows as a
    // person's HOLD; it lifts when the probe says so, and a STOP holds either way.
    let mut sent = Sent::default();
    let ticket = sent.unsure_ticket();
    sent.hold_unsure(ticket, true);
    assert!(sent.held());
    assert_eq!((sent.following(), sent.hold_reason()), (0, 0));
    sent.hold_unsure(ticket, false);
    assert!(!sent.held(), "the hold lifts");
    sent.follow(3);
    assert!(sent.held());
    sent.hold_unsure(ticket, true);
    sent.hold_unsure(ticket, false);
    assert!(sent.held(), "STOP holds either way");
}

#[tokio::test]
async fn under_the_short_hold_a_conductor_move_is_refused_and_the_operators_goes() {
    // While the probe is unsure, `drive` refuses a conductor Goto and Blank
    // before any request, with the held refusal (`reason_code` 1); the operator's own move passes.
    // Once the hold lifts, the same conductor Goto goes.
    let p = Fake::freeshow(true);
    let mut sent = Sent::default();
    auto(&p, &mut sent, goto(0, 1)).await.unwrap();
    p.take();
    let ticket = sent.unsure_ticket();
    sent.hold_unsure(ticket, true);
    for action in [goto(0, 2), Action::Blank] {
        let err = auto(&p, &mut sent, action).await.unwrap_err().to_string();
        assert_eq!(voxxa_lib::session::refusal_code(&err), 1, "{err}");
    }
    assert_eq!(p.take(), Vec::<String>::new(), "no request under the hold");
    drive(&p, &mut sent, &goto(0, 3), false, true, None)
        .await
        .unwrap();
    assert_eq!(p.take(), ["select", "goto 3"], "the operator's move goes");
    sent.hold_unsure(ticket, false);
    auto(&p, &mut sent, goto(0, 2)).await.unwrap();
    assert_eq!(p.take(), ["goto 2"], "the hold lifted: it goes");
}

#[tokio::test]
async fn after_a_hand_move_no_conductor_blank_or_goto_goes_and_the_operators_move_does() {
    // A hand move puts voxxa in Manual through the step, so the conductor's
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
    // An operator Goto is the confirm only once it lands.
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

/// The conductor on the first slide of a two-slide song, what voxxa sent last (that slide), and an
/// engine with no model: the parts `commands::get_status` passes, each behind the app's own lock.
fn parts() -> (
    tokio::sync::Mutex<Option<Conductor>>,
    tokio::sync::Mutex<Sent>,
    tokio::sync::Mutex<TranscriptionEngine>,
) {
    let song: Song = serde_json::from_value(serde_json::json!({
        "title": "Alpha Hymn",
        "slides": [{ "id": 0, "text": "alpha bravo" }, { "id": 1, "text": "golf hotel" }]
    }))
    .unwrap();
    let mut conductor = Conductor::new(vec![song], SmartConfig::default());
    conductor.jump_to_song(0, Instant::now());
    let mut sent = Sent::default();
    (sent.global, sent.song) = (Some(0), Some(0));
    let engine = TranscriptionEngine::with_model_dir(std::env::temp_dir());
    (
        tokio::sync::Mutex::new(Some(conductor)),
        tokio::sync::Mutex::new(sent),
        tokio::sync::Mutex::new(engine),
    )
}

#[tokio::test(start_paused = true)]
async fn a_press_during_a_decoder_pass_goes_out_before_the_pass_ends() {
    // The window asks for the status every second, and the listening loop holds
    // the engine's lock for a whole pass. A Next, a Back one or the pedal pressed after the window
    // asked must not wait for that pass. The clock is paused: 10 s is "never" here, not a speed.
    let (conductor, sent, engine) = parts();
    let pres: tokio::sync::Mutex<Box<dyn PresentationController>> =
        tokio::sync::Mutex::new(Box::new(Fake::toggle()));
    let (sessions, readiness) = (Sessions::default(), Default::default());
    let pass = engine.lock().await;
    let mut poll = Box::pin(status_on(
        (&conductor, &sent, &engine),
        &sessions,
        &readiness,
    ));
    // With no model in memory the status waits: one may be loading.
    assert!((&mut poll).now_or_never().is_none(), "the poll waits");
    let press = step_on(&pres, (&conductor, &sent), 1, false);
    let press = tokio::time::timeout(Duration::from_secs(10), press).await;
    let (moved, told) = press.expect("the press waited for the pass");
    assert_eq!((moved, told.is_some()), (Ok(()), true));
    assert_eq!(sent.lock().await.global, Some(1), "the press went out");
    drop(pass);
    let status = poll.await;
    assert_eq!(
        (status.current_slide, status.sent_slide),
        (Some(1), Some(1))
    );
    assert!(!status.model_loaded);
}

#[tokio::test]
async fn the_status_does_not_hold_the_conductor_while_a_send_is_on_its_way() {
    // A send holds `Sent`'s lock until the slides app answers. The window's status waits
    // for it, and the listening loop must still get the conductor meanwhile.
    let (conductor, sent, engine) = parts();
    let (sessions, readiness) = (Sessions::default(), Default::default());
    let sending = sent.lock().await;
    let mut poll = Box::pin(status_on(
        (&conductor, &sent, &engine),
        &sessions,
        &readiness,
    ));
    assert!((&mut poll).now_or_never().is_none(), "the poll waits");
    assert!(conductor.try_lock().is_ok(), "the poll kept the conductor");
    drop(sending);
    assert_eq!(poll.await.sent_slide, Some(0));
}

/// The app's parts, each behind its own lock, with a song up that voxxa follows, and what
/// reached the slides app. The words are made up.
struct Booth {
    pres: tokio::sync::Mutex<Box<dyn PresentationController>>,
    conductor: tokio::sync::Mutex<Option<Conductor>>,
    sent: tokio::sync::Mutex<Sent>,
    calls: Arc<Mutex<Vec<String>>>,
    unanswered: Arc<Mutex<bool>>,
    unverified: Arc<Mutex<bool>>,
}

impl Booth {
    async fn singing(p: Fake) -> Self {
        let set = include_str!("fixtures/made-up-set.json");
        let set: Setlist = serde_json::from_str(set).unwrap();
        let mut conductor = Conductor::new(set.setlist, SmartConfig::default());
        let up = conductor.jump_to_song(0, Instant::now());
        let b = Self {
            calls: p.calls.clone(),
            unanswered: p.unanswered.clone(),
            unverified: p.unverified.clone(),
            pres: tokio::sync::Mutex::new(Box::new(p)),
            conductor: tokio::sync::Mutex::new(Some(conductor)),
            sent: Default::default(),
        };
        assert_eq!(b.send(&up, By::Loop).await, Ok(()));
        b.take();
        b
    }
    /// As `commands::dispatch` sends it.
    async fn send(&self, action: &Action, by: By) -> Result<(), String> {
        let parts = (&self.conductor, &self.sent);
        send_on(&self.pres, parts, action, (false, by)).await.0
    }
    /// The follower's move to the next slide.
    async fn next(&self) -> Action {
        let mut c = self.conductor.lock().await;
        c.as_mut().unwrap().manual_step(1, Instant::now())
    }
    /// The reader's move to the next slide, by its first words in one window.
    async fn reader_moves(&self) -> Action {
        let mut c = self.conductor.lock().await;
        let c = c.as_mut().unwrap();
        let (from, now) = (c.current_index(), Instant::now());
        c.set_config(SmartConfig {
            reader: Some(ReaderConfig {
                dwell: 0.0,
                ..ReaderConfig::default()
            }),
            ..SmartConfig::default()
        });
        let set: Setlist = serde_json::from_str(include_str!("fixtures/made-up-set.json")).unwrap();
        let words = set.setlist[0].slides[from + 1].text.split_whitespace();
        let word = |(i, text): (usize, &str)| Heard {
            text: text.into(),
            at: 300 * i as u64,
        };
        let window = words.take(6).enumerate().map(word).collect();
        let action = c.apply(&Input::Window(window), now);
        assert!(c.reader_move().is_some());
        assert_eq!(c.current_index(), from + 1);
        action
    }
    /// The loop's window that ends at `ms`: the first six words of a slide, said once.
    async fn hears(&self, (song, slide): (usize, usize), t0: Instant, ms: u64) -> Action {
        let set: Setlist = serde_json::from_str(include_str!("fixtures/made-up-set.json")).unwrap();
        let words = set.setlist[song].slides[slide].text.split_whitespace();
        let word = |(i, text): (usize, &str)| Heard {
            text: text.into(),
            at: 8_000 + 300 * i as u64,
        };
        let window = Input::Window(words.take(6).enumerate().map(word).collect());
        let mut c = self.conductor.lock().await;
        c.as_mut()
            .unwrap()
            .apply(&window, t0 + Duration::from_millis(ms))
    }
    /// The loop's move sent, and what the loop does with a refusal (`manual::after_send`).
    async fn sink(&self, action: &Action) -> Result<(), String> {
        let sent = self.send(action, By::Loop).await;
        if let Err(e) = &sent {
            let sent = {
                let mut sent = self.sent.lock().await;
                refused(&mut sent, refusal_code(e));
                *sent
            };
            take_back(&self.conductor, sent, action, refusal_code(e)).await;
        }
        sent
    }
    /// The slide the conductor counts itself on, in the set.
    async fn on(&self) -> usize {
        self.conductor
            .lock()
            .await
            .as_ref()
            .unwrap()
            .current_index()
    }
    /// A line of the first slide, as the loop hears it, and its move sent.
    async fn sing(&self) -> Result<(), String> {
        let line = "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe";
        let mut c = self.conductor.lock().await;
        let action = c.as_mut().unwrap().on_transcript(line, Instant::now());
        drop(c);
        self.send(&action, By::Loop).await
    }
    /// The operator's Blank, Manual after it as `hand_move` sets it, and the room sings on.
    async fn blanked_by_hand_in_a_song(p: Fake) -> Self {
        let b = Self::singing(p).await;
        assert_eq!(b.send(&Action::Blank, By::Hand).await, Ok(()));
        enter_manual(&mut *b.sent.lock().await, 3, 2, true, ManualBy::Moved);
        assert_eq!(b.sing().await, Err(HELD_MSG.into()));
        assert_eq!(b.take(), ["blank"], "Manual holds");
        b
    }
    /// The counted op 4 of a start, `noted` as it noted the STOPs.
    async fn rearm(&self, noted: u32) -> Result<u8, String> {
        let p = self.pres.lock().await;
        rearm_on(p.as_ref(), (&self.conductor, &self.sent), noted).await
    }
    async fn counts_blank(&self) -> bool {
        self.conductor.lock().await.as_ref().unwrap().is_blank()
    }
    /// What reached the slides app since the last take.
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.calls.lock().unwrap())
    }
}

#[tokio::test]
async fn a_move_that_waited_for_the_operators_blank_does_not_bring_the_lyrics_back() {
    // The loop has worked out its move, and the operator's Blank has the presenter lock.
    for p in [Fake::freeshow(true), Fake::toggle()] {
        let b = Booth::singing(p).await;
        let next = b.next().await;
        let blank = b.send(&Action::Blank, By::Hand);
        let (blank, moved) = tokio::join!(blank, b.send(&next, By::Loop));
        assert_eq!((blank, b.take()), (Ok(()), vec!["blank".to_string()]));
        assert_eq!(moved, Err(HELD_MSG.into()));
        assert!(b.sent.lock().await.blank && b.counts_blank().await);
    }
}

/// What no move may pass holds for the reader's moves too, where it holds for every
/// move: nothing of them reaches the slides app under STOP, a hold or Manual, with an uncertain
/// position, after a hand move that came first, or outside the set.
#[tokio::test]
async fn no_move_of_the_reader_passes_the_operator() {
    let held = |mark: fn(&mut Sent)| async move {
        let b = Booth::singing(Fake::freeshow(true)).await;
        let next = b.reader_moves().await;
        mark(&mut *b.sent.lock().await);
        assert!(b.send(&next, By::Loop).await.is_err());
        b.take()
    };
    let nothing = Vec::<String>::new();
    let stop = |s: &mut Sent| assert_eq!(s.follow(3), 3);
    assert_eq!(held(stop).await, nothing, "STOP");
    let hold = |s: &mut Sent| assert_eq!(s.follow(5), 5);
    assert_eq!(held(hold).await, nothing, "a hold");
    let manual = |s: &mut Sent| {
        enter_manual(s, 3, 2, true, ManualBy::Moved);
    };
    assert_eq!(held(manual).await, nothing, "Manual");
    assert_eq!(held(Sent::mark_position_uncertain).await, nothing);
    // Free, it goes.
    let b = Booth::singing(Fake::freeshow(true)).await;
    let next = b.reader_moves().await;
    assert_eq!(b.send(&next, By::Loop).await, Ok(()));
    assert_eq!(b.take(), ["goto 1"]);
    // Worked out before the operator's Back, sent after it.
    let next = b.reader_moves().await;
    let mut c = b.conductor.lock().await;
    let back = c.as_mut().unwrap().manual_step(-2, Instant::now());
    drop(c);
    assert_eq!(b.send(&next, By::Loop).await, Err(HELD_MSG.into()));
    assert_eq!(b.send(&back, By::Hand).await, Ok(()));
    assert_eq!(b.take(), ["select", "goto 0"]);
    // A move the set does not hold, as after a smaller set was loaded meanwhile.
    let Action::Goto { global_index, .. } = back else {
        panic!("a goto");
    };
    let outside = Action::Goto {
        song_index: 7,
        slide_in_song: 0,
        global_index,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: String::new(),
    };
    assert!(b.send(&outside, By::Loop).await.is_err());
    assert_eq!(b.take(), nothing);
}

/// Nor does a move by the pace of the song, due when the operator stepped in. It comes with
/// time and not with a word, so nothing heard since then could have stopped it.
#[tokio::test]
async fn no_move_by_the_pace_passes_the_operator() {
    // The first slide is up and sung to its end; its pace says when the next one is due.
    let due = || async {
        let (b, t0) = (Booth::singing(Fake::freeshow(true)).await, Instant::now());
        let set: Setlist = serde_json::from_str(include_str!("fixtures/made-up-set.json")).unwrap();
        let slides = set.setlist[0].slides.iter();
        let words = |text: &str| Vec::from_iter(text.split_whitespace().map(String::from));
        let mut order = Order::new(&Vec::from_iter(slides.map(|slide| words(&slide.text))));
        let sung = [([0, 4_000], Some(0)), ([6_000, 9_000], Some(1))];
        // Two days that agree: the set names no parts, and out of a part it asks where they went.
        for day in ["a day", "another"] {
            order.sung(day, &sung, |times| *times);
        }
        let first = words(&set.setlist[0].slides[0].text);
        let from = first.len().saturating_sub(5);
        let word = |(i, text): (usize, &String)| Heard {
            text: text.clone(),
            at: 8_000 + 300 * i as u64,
        };
        let window = Vec::from_iter(first[from..].iter().enumerate().map(word));
        let mut c = b.conductor.lock().await;
        let c1 = c.as_mut().unwrap();
        c1.set_config(SmartConfig {
            reader: Some(ReaderConfig {
                ahead: true,
                pace: true,
                dwell: 0.0,
                tail_ms: 60_000,
                ..ReaderConfig::default()
            }),
            ..SmartConfig::default()
        });
        c1.remember(vec![order]);
        for input in [Input::Clock(Duration::from_secs(10)), Input::Window(window)] {
            assert!(matches!(c1.apply(&input, t0), Action::Noop));
        }
        drop(c);
        (b, t0)
    };
    // The last word at 9.2 s and 2 s to the next slide, less 0.3: 0.9 s from now.
    let tick = |b: Booth, at: Instant| async move {
        let mut c = b.conductor.lock().await;
        let action = c.as_mut().unwrap().apply(&Input::Tick, at);
        drop(c);
        let sent = match action {
            Action::Noop => None,
            _ => Some(b.send(&action, By::Loop).await),
        };
        (sent, b.take())
    };
    let nothing = Vec::<String>::new();
    let (b, t0) = due().await;
    let early = tick(b, t0 + Duration::from_millis(899)).await;
    assert_eq!(early, (None, nothing.clone()));
    let (b, t0) = due().await;
    let free = tick(b, t0 + Duration::from_millis(900)).await;
    assert_eq!(free, (Some(Ok(())), vec!["goto 1".to_string()]));
    type Mark = fn(&mut Sent);
    let holds: [(&str, Mark); 4] = [
        ("STOP", |s| assert_eq!(s.follow(3), 3)),
        ("a hold", |s| assert_eq!(s.follow(5), 5)),
        ("Manual", |s| {
            enter_manual(s, 3, 2, true, ManualBy::Moved);
        }),
        ("an uncertain position", Sent::mark_position_uncertain),
    ];
    for (what, mark) in holds {
        let (b, t0) = due().await;
        mark(&mut *b.sent.lock().await);
        let (sent, calls) = tick(b, t0 + Duration::from_secs(2)).await;
        assert!(sent.is_some_and(|sent| sent.is_err()), "{what}");
        assert_eq!(calls, nothing, "{what}");
    }
    // The operator's own Blank and Next: none is even worked out.
    let (b, t0) = due().await;
    assert_eq!(b.send(&Action::Blank, By::Hand).await, Ok(()));
    b.take();
    let blank = tick(b, t0 + Duration::from_secs(2)).await;
    assert_eq!(blank, (None, nothing.clone()), "Blank");
    let (b, t0) = due().await;
    b.next().await;
    let next = tick(b, t0 + Duration::from_secs(2)).await;
    assert_eq!(next, (None, nothing), "Next");
}

/// `reader` in the conductor's settings, else today's rule alone.
async fn booth(reader: bool) -> Booth {
    let b = Booth::singing(Fake::freeshow(true)).await;
    let mut c = b.conductor.lock().await;
    c.as_mut().unwrap().set_config(SmartConfig {
        reader: reader.then(ReaderConfig::default),
        ..SmartConfig::default()
    });
    drop(c);
    b
}

/// A refused move puts the conductor back. The room sings on, so the next window
/// that can send the move does: with no wait for the dwell, which a move that never went did not start.
#[tokio::test]
async fn a_move_of_the_reader_that_was_refused_goes_with_the_next_window() {
    type Mark = fn(&Booth, &mut Sent);
    let no_answer: Mark = |b, _| *b.unanswered.lock().unwrap() = true;
    let cases: [(&str, Mark, Mark); 3] = [
        ("the app gave no answer", no_answer, |_, _| {}),
        (
            "an uncertain position",
            |_, s| s.mark_position_uncertain(),
            |_, s| s.confirm_position(),
        ),
        (
            "an automatic hold",
            |_, s| assert_eq!(s.follow(5), 5),
            |_, s| assert_eq!(s.follow(6), 6),
        ),
    ];
    for (why, mark, free) in cases {
        // The next slide, also out of the dark; the start of another song.
        for (place, dark) in [((0, 1), false), ((0, 1), true), ((1, 0), false)] {
            let (b, t0) = (booth(true).await, Instant::now());
            if dark {
                assert_eq!(b.send(&Action::Blank, By::Hand).await, Ok(()));
                let mut c = b.conductor.lock().await;
                c.as_mut().unwrap().apply(&Input::Tick, t0);
            }
            b.take();
            mark(&b, &mut *b.sent.lock().await);
            let action = b.hears(place, t0, 10_000).await;
            assert!(matches!(action, Action::Goto { .. }), "{why}: {place:?}");
            assert!(b.sink(&action).await.is_err(), "{why}");
            assert_eq!((b.on().await, b.counts_blank().await), (0, dark), "{why}");
            let calls = b.take();
            assert!(!calls.iter().any(|call| call.starts_with("goto")), "{why}");
            // A hop with words of no song, for the reader and for today's rule: neither takes the way
            // back for a move of the operator, who would have left the slide being sung.
            let word = |text: &str| Heard {
                text: text.into(),
                at: 10_100,
            };
            let talk = "zzz yyy www vvv";
            let window = talk.split(' ').map(word).collect();
            for input in [Input::Window(window), Input::Heard(talk.into())] {
                let mut c = b.conductor.lock().await;
                let at = t0 + Duration::from_millis(10_200);
                let nothing = c.as_mut().unwrap().apply(&input, at);
                assert!(matches!(nothing, Action::Noop), "{why}: {place:?}");
            }
            free(&b, &mut *b.sent.lock().await);
            let again = b.hears(place, t0, 10_500).await;
            assert_eq!(b.sink(&again).await, Ok(()), "{why}: {place:?}");
            let went = format!("goto {}", place.1);
            assert!(b.take().contains(&went), "{why}: {place:?}");
            assert!(!b.counts_blank().await);
        }
    }
}

/// What stays as it was: under STOP the conductor runs ahead of the screen, a hand move
/// that came first counts, a slide moved in the app is read at a start, and without the reader
/// a refused move is not sent again.
#[tokio::test]
async fn a_refused_move_is_not_taken_back_over_the_operator() {
    let (b, t0) = (booth(true).await, Instant::now());
    b.sent.lock().await.follow(3);
    let action = b.hears((0, 1), t0, 10_000).await;
    assert_eq!(b.sink(&action).await, Err(HELD_MSG.into()));
    assert_eq!(b.on().await, 1, "STOP");
    let (b, t0) = (booth(true).await, Instant::now());
    let action = b.hears((0, 1), t0, 10_000).await;
    b.next().await;
    assert_eq!(b.sink(&action).await, Err(HELD_MSG.into()));
    assert_eq!(b.on().await, 2, "the operator's Next");
    let (b, t0) = (booth(true).await, Instant::now());
    let action = b.hears((0, 1), t0, 10_000).await;
    let sent = *b.sent.lock().await;
    take_back(&b.conductor, sent, &action, 4).await;
    assert_eq!(b.on().await, 1, "moved in the app");
    let b = booth(false).await;
    let action = b.next().await;
    *b.unanswered.lock().unwrap() = true;
    assert!(b.sink(&action).await.is_err());
    assert_eq!(b.on().await, 1, "no reader");
    // A Blank as before, with the reader or without: only one the app could not be read for (5).
    for (reader, code) in [(true, 5), (false, 5), (true, 3), (false, 3)] {
        let b = booth(reader).await;
        let mut c = b.conductor.lock().await;
        c.as_mut().unwrap().notify_external_blank();
        drop(c);
        let sent = *b.sent.lock().await;
        take_back(&b.conductor, sent, &Action::Blank, code).await;
        assert_eq!(b.counts_blank().await, code != 5);
    }
}

/// The loop holds the conductor only for a moment: a send on its way, which may take seconds, has
/// `Sent`, and the status and the operator's next key need the conductor meanwhile.
#[tokio::test]
async fn a_refused_move_is_taken_back_without_waiting_for_a_send() {
    for reader in [true, false] {
        let b = booth(reader).await;
        let action = b.next().await;
        let sent = *b.sent.lock().await;
        let _sending = b.sent.lock().await;
        let back = take_back(&b.conductor, sent, &action, 3);
        assert!(back.now_or_never().is_some(), "it waited for the send");
        assert_eq!(b.on().await, usize::from(!reader));
        // Nothing to take back: no wait for the conductor either.
        let _busy = b.conductor.lock().await;
        for (action, code) in [(&Action::Blank, 3), (&action, 4)] {
            let back = take_back(&b.conductor, sent, action, code);
            assert!(back.now_or_never().is_some(), "{code}");
        }
    }
}

/// What the window is told of a move (`slide-advanced`): not at all, or whether a slide change went
/// out to the app. An app that is moved step by step gets no key for the first song: nobody knows
/// which slide is up, so voxxa only notes the place.
#[tokio::test]
async fn a_song_that_is_only_noted_is_not_told_as_a_slide_that_moved() {
    let steps = Capabilities {
        can_goto_slide: false,
        ..Capabilities::FULL
    };
    for (p, first) in [
        (Fake::toggle(), false),
        (Fake::new(PresenterKind::OpenLpV2, steps), false),
        (Fake::freeshow(true), true),
    ] {
        let (kind, calls) = (p.kind(), p.calls.clone());
        let pres = tokio::sync::Mutex::new(Box::new(p) as Box<dyn PresentationController>);
        let conductor = tokio::sync::Mutex::new(None::<Conductor>);
        let sent = tokio::sync::Mutex::new(Sent::default());
        // The first song, the next slide, the same one (it is up already), and one after STOP.
        let rows = [
            (0, Some(first)),
            (1, Some(true)),
            (1, Some(false)),
            (2, None),
        ];
        for (slide, want) in rows {
            if want.is_none() {
                sent.lock().await.follow(3);
            }
            let (parts, how) = ((&conductor, &sent), (false, By::Loop));
            let told = send_on(&pres, parts, &goto(0, slide), how).await.1;
            let went = !std::mem::take(&mut *calls.lock().unwrap()).is_empty();
            let row = (told, went);
            assert_eq!(row, (want, want == Some(true)), "{kind:?}, slide {slide}");
        }
    }
}

/// With the reader on. The app took the move and only the look after it failed: the slide may be up
/// or not. The operator's Next and Back are one key from the slide on screen, right either way.
#[tokio::test]
async fn next_and_back_after_an_unchecked_move_go_from_the_slide_on_screen() {
    for (reader, delta, keys) in [
        (true, 1, vec!["next"]),
        (true, -1, vec!["prev"]),
        // Without it, as before.
        (false, 1, vec!["goto 2"]),
        (false, -1, vec![]),
    ] {
        let b = booth(reader).await;
        let action = b.next().await;
        *b.unverified.lock().unwrap() = true;
        assert!(b.sink(&action).await.is_err());
        assert_eq!(b.take(), ["goto 1"], "it went");
        assert!(b.sent.lock().await.position_uncertain());
        let parts = (&b.conductor, &b.sent);
        let (moved, told) = step_on(&b.pres, parts, delta, false).await;
        assert_eq!(moved, Ok(()));
        assert_eq!(b.take(), keys, "reader {reader}, {delta}");
        // On the set's first slide the conductor has no step back to tell of.
        let told = told.map(|(_, _, moved)| moved);
        assert_eq!(told, (!reader || delta > 0).then_some(!keys.is_empty()));
        assert!(!b.sent.lock().await.position_uncertain());
    }
    // A position that is certain: the slide itself is sent, as before.
    let b = booth(true).await;
    let parts = (&b.conductor, &b.sent);
    assert_eq!(step_on(&b.pres, parts, 1, false).await.0, Ok(()));
    assert_eq!(b.take(), ["goto 1"]);
    // In the dark too, where a key alone may show nothing.
    let b = booth(true).await;
    assert_eq!(b.send(&Action::Blank, By::Hand).await, Ok(()));
    b.sent.lock().await.mark_position_uncertain();
    b.take();
    let parts = (&b.conductor, &b.sent);
    assert_eq!(step_on(&b.pres, parts, 1, false).await.0, Ok(()));
    assert_eq!(b.take(), ["goto 1", "unblank"]);
}

#[tokio::test]
async fn a_blank_by_hand_that_never_went_out_stops_no_move() {
    let p = Fake {
        caps: Capabilities {
            can_blank: false,
            ..Capabilities::FULL
        },
        ..Fake::freeshow(true)
    };
    let b = Booth::singing(p).await;
    let next = b.next().await;
    let blank = b.send(&Action::Blank, By::Hand);
    let (blank, moved) = tokio::join!(blank, b.send(&next, By::Loop));
    assert!(blank.is_err() && !b.counts_blank().await);
    assert_eq!((moved, b.take()), (Ok(()), vec!["goto 1".to_string()]));
}

#[tokio::test]
async fn after_a_blank_by_hand_a_start_brings_the_same_slide_back_when_it_is_sung() {
    // The line heard in Manual made the conductor count itself up over a blank output.
    // Off then Songs, and the big button in Manual with an app whose slide cannot be read.
    for (p, off) in [(Fake::freeshow(true), true), (Fake::toggle(), false)] {
        let b = Booth::blanked_by_hand_in_a_song(p).await;
        let noted = b.sent.lock().await.stops();
        assert_eq!(b.rearm(noted).await, Ok(4));
        if off {
            let mut c = b.conductor.lock().await;
            c.as_mut().unwrap().resume(Instant::now());
        }
        assert_eq!(b.sing().await, Ok(()));
        assert_eq!(b.take(), ["unblank"], "the slide sung is up");
        assert!(!b.sent.lock().await.blank && !b.counts_blank().await);
    }
}

#[tokio::test]
async fn a_start_after_next_brought_the_words_back_lets_talk_take_them_off() {
    // Blank by hand, a line sung in Manual, then the operator's Next.
    // ProPresenter's Next puts a slide up, so the output is not blank at the start any more.
    // An app that is not known to do so, and says nothing of it, still counts as blank.
    let set = include_str!("fixtures/made-up-set.json");
    let title = serde_json::from_str::<Setlist>(set).unwrap().setlist[0]
        .title
        .clone();
    for (p, up) in [(Fake::goto(&title), true), (Fake::freeshow(true), false)] {
        let b = Booth::blanked_by_hand_in_a_song(p).await;
        let parts = (&b.conductor, &b.sent);
        assert_eq!(step_on(&b.pres, parts, 1, false).await.0, Ok(()));
        assert_eq!(b.take(), ["next"]);
        let noted = b.sent.lock().await.stops();
        assert_eq!(b.rearm(noted).await, Ok(4));
        assert_eq!(b.counts_blank().await, !up);
        let t0 = Instant::now();
        for secs in (0..12).step_by(2) {
            let talk = "good morning church please turn in your bibles";
            let mut c = b.conductor.lock().await;
            let heard = c
                .as_mut()
                .unwrap()
                .on_transcript(talk, t0 + Duration::from_secs(secs));
            drop(c);
            assert_eq!(b.send(&heard, By::Loop).await, Ok(()));
        }
        assert_eq!(b.take(), ["blank"][usize::from(!up)..]);
    }
}

#[tokio::test]
async fn a_start_tells_the_conductor_of_no_blank_when_the_slide_is_up_or_stop_came_first() {
    let b = Booth::singing(Fake::freeshow(true)).await;
    assert_eq!(b.rearm(0).await, Ok(4));
    assert!(!b.counts_blank().await, "the slide is up");
    let b = Booth::blanked_by_hand_in_a_song(Fake::freeshow(true)).await;
    let noted = b.sent.lock().await.stops();
    b.sent.lock().await.follow(3);
    assert_eq!(b.rearm(noted).await, Err(STOP_FIRST.into()));
    assert!(!b.counts_blank().await, "a start that did not happen");
}
