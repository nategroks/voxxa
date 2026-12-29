//! No arrow key in place of a slides app that voxxa could not reach. A person saved an app, it does
//! not answer, and the driver for the arrow keys is still the active one: its keys would go to
//! whatever window is in front. Every way in is tried on the real gate, HTTP start and listening
//! loop, with a stand-in for that driver and a recogniser that hears made-up words; the real
//! drivers only knock at a port on this PC where nothing listens.

use async_trait::async_trait;
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use voxxa_lib::gate::http::{http_start, reply, Answer, Booth};
use voxxa_lib::gate::{Following, Gate, NO_READY_MSG};
use voxxa_lib::listen::{self, Event};
use voxxa_lib::position::start::Press;
use voxxa_lib::transcription::{Hypothesis, Recognizer};
use voxxa_lib::{
    drive, make_controller, Capabilities, Conductor, CtlError, PresentationController,
    PresenterConfig, PresenterKind, Sent, Sessions, Setlist, SmartConfig, VadEngine,
};

/// A driver that keeps what it was asked to do and does nothing.
struct Stand {
    kind: PresenterKind,
    keys: Arc<Mutex<Vec<&'static str>>>,
}

impl Stand {
    fn asked(&self, what: &'static str) -> Result<(), CtlError> {
        self.keys.lock().unwrap().push(what);
        Ok(())
    }
}

#[async_trait]
impl PresentationController for Stand {
    fn kind(&self) -> PresenterKind {
        self.kind
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities::KEYSTROKE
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
        self.asked("next")
    }
    async fn prev_slide(&self) -> Result<(), CtlError> {
        self.asked("prev")
    }
    async fn blank(&self) -> Result<(), CtlError> {
        self.asked("blank")
    }
    async fn unblank(&self) -> Result<(), CtlError> {
        self.asked("unblank")
    }
}

/// Hears the words of one slide on each chunk.
struct Singers(std::vec::IntoIter<String>);

impl Recognizer for Singers {
    fn feed(&mut self, _: &[f32]) -> Vec<Hypothesis> {
        let Some(text) = self.0.next() else {
            return Vec::new();
        };
        let words = (text.split_whitespace().enumerate())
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

/// The booth's PC: the gate, the app that is saved, the driver that is active, and what it was
/// asked to do.
struct Pc {
    gate: Gate,
    mode: Following,
    saved: Option<&'static str>,
    active: PresenterKind,
    keys: Arc<Mutex<Vec<&'static str>>>,
    /// `gate-check`'s ticket, for the window to answer.
    ask: tokio::sync::mpsc::UnboundedSender<u64>,
}

impl Pc {
    /// The check on a PC where every row is green, as `check_ready` ends it.
    fn check(&self) -> bool {
        self.gate.checking().done(true, self.active, self.saved)
    }
    /// `start_listening_with_state`: `admit`, then the loop, with a song sung to its end.
    async fn begin(&self) -> Result<(), String> {
        self.gate.admit(Instant::now(), self.mode)?;
        let (kind, keys) = (self.active, self.keys.clone());
        let sung = tokio::task::spawn_blocking(move || sing(&Stand { kind, keys }));
        sung.await.unwrap();
        Ok(())
    }
}

impl Booth for Pc {
    fn gate(&self) -> &Gate {
        &self.gate
    }
    async fn following(&self) -> Following {
        self.mode
    }
    async fn press(&self) -> Press {
        Press::now(&tokio::sync::Mutex::default(), &Sessions::default()).await
    }
    async fn start(&self, _: Press) -> Result<(), String> {
        self.begin().await
    }
    fn ask(&self, ticket: u64) {
        self.ask.send(ticket).unwrap();
    }
    fn flag(&self, _: voxxa_lib::flags::Flag) {}
}

/// The listening loop over a made-up set, every action of the conductor sent on as the app does.
fn sing(p: &Stand) {
    let set: Setlist = serde_json::from_str(include_str!("fixtures/made-up-set.json")).unwrap();
    let words: Vec<String> = set.setlist[0]
        .slides
        .iter()
        .map(|s| s.text.clone())
        .collect();
    let conductor =
        tokio::sync::Mutex::new(Some(Conductor::new(set.setlist, SmartConfig::default())));
    let vad = tokio::sync::Mutex::new(VadEngine::new());
    let (tx, rx) = mpsc::channel();
    for _ in 0..words.len() + 2 {
        tx.send(vec![0.0f32; 16000]).unwrap();
    }
    drop(tx);
    let base = Instant::now();
    let clock = |n: u64| base + Duration::from_millis(n / 16);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap();
    let mut sent = Sent::default();
    let sink = |_: Instant, event: Event| {
        if let Event::Action(action, _) = event {
            let _ = rt.block_on(drive(p, &mut sent, &action, false, false, None));
        }
    };
    let (run, mut says) = (AtomicBool::new(true), Singers(words.into_iter()));
    listen::run(rx, &run, &vad, None, &conductor, &mut says, clock, sink);
}

/// The ways a session begins, or goes on from Manual.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// The big button, the check page's button, the tray, the set-up guide's test: all of them end
    /// in `start_listening` after a check.
    Window,
    /// The same from Manual, where the check runs without the page.
    Manual,
    /// The local HTTP API on a check that somebody just ran, from Off and from Manual.
    Http,
    HttpManual,
    /// The HTTP API with no check yet: the window runs one and answers.
    HttpChecks,
}
const WAYS: [Way; 5] = [
    Way::Window,
    Way::Manual,
    Way::Http,
    Way::HttpManual,
    Way::HttpChecks,
];

/// One start by `way` and what it got: whether voxxa started, and the keys that went out.
async fn start(
    way: Way,
    saved: Option<&'static str>,
    active: PresenterKind,
) -> (bool, Vec<&'static str>) {
    let (ask, mut asked) = tokio::sync::mpsc::unbounded_channel();
    let mode = match way {
        Way::Manual | Way::HttpManual => Following::Manual,
        _ => Following::Off,
    };
    let pc = Arc::new(Pc {
        gate: Gate::default(),
        mode,
        saved,
        active,
        keys: Arc::default(),
        ask,
    });
    let window = pc.clone();
    tokio::spawn(async move {
        while let Some(ticket) = asked.recv().await {
            let ready = window.check();
            window.gate.answer(Answer {
                ticket,
                ready,
                sentence: "the row's sentence".into(),
                closed: false,
                timed_out: false,
            });
        }
    });
    if way != Way::HttpChecks {
        pc.check();
    }
    let started = match way {
        Way::Window | Way::Manual => {
            let got = pc.begin().await;
            assert!(got.is_ok() || got == Err(NO_READY_MSG.into()), "{got:?}");
            got.is_ok()
        }
        _ => reply(http_start(pc.clone()).await).0.is_success(),
    };
    let keys = pc.keys.lock().unwrap().clone();
    (started, keys)
}

/// A port on this PC where nothing listens.
fn closed_port() -> u16 {
    let held = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    held.local_addr().unwrap().port()
}

#[tokio::test]
async fn no_arrow_key_goes_out_in_place_of_a_saved_app_that_does_not_answer() {
    let apps = [
        ("free_show", PresenterKind::FreeShow),
        ("pro_presenter7_rest", PresenterKind::ProPresenter7Rest),
        ("pro_presenter7_ws", PresenterKind::ProPresenter7Ws),
        ("pro_presenter6_ws", PresenterKind::ProPresenter6Ws),
        ("open_lp_v2", PresenterKind::OpenLpV2),
        ("open_song", PresenterKind::OpenSong),
    ];
    let each = apps.map(|(saved, kind)| async move {
        let mut wrong = Vec::new();
        // The launch tries the saved app; a connect that fails leaves the driver that was there.
        let cfg = PresenterConfig {
            host: Some("127.0.0.1".into()),
            port: Some(closed_port()),
            password: Some("made up".into()),
            ..Default::default()
        };
        assert!(make_controller(kind).connect(cfg).await.is_err(), "{saved}");
        for way in WAYS {
            let (started, keys) = start(way, Some(saved), PresenterKind::Keystroke).await;
            if started || !keys.is_empty() {
                wrong.push(format!("{saved}, {way:?}: {} keys", keys.len()));
            }
            // Reached, the same start goes through, and the song moves the slides.
            let (started, moved) = start(way, Some(saved), kind).await;
            assert!(started && !moved.is_empty(), "{saved}, {way:?}: {moved:?}");
        }
        wrong
    });
    let wrong = futures_util::future::join_all(each).await.concat();
    assert!(wrong.is_empty(), "it started: {wrong:#?}");
}

#[tokio::test]
async fn an_app_that_is_meant_to_get_key_presses_starts_as_it_did() {
    for saved in [None, Some("keystroke")] {
        for way in WAYS {
            let (started, keys) = start(way, saved, PresenterKind::Keystroke).await;
            assert!(started, "{saved:?}, {way:?}");
            assert!(keys.contains(&"next"), "{saved:?}, {way:?}: {keys:?}");
        }
    }
}

#[test]
fn the_check_tells_the_gate_which_app_the_window_has_saved() {
    // What stands above is the gate's; this is the one line between it and the window. With nothing
    // handed on there, the gate asks nothing of the driver, and the arrow keys go out again.
    let gui = include_str!("../src/readiness/gui.rs");
    let check = gui.split("pub async fn check_ready(").nth(1).unwrap();
    let check: String = (check.lines().map(str::trim))
        .take_while(|line| !line.starts_with("pub "))
        .filter(|line| !line.starts_with("//"))
        .collect();
    assert!(check.contains("saved: Option<String>,"));
    assert!(check.contains("let can_start = record.done(can_start, driver, saved.as_deref());"));
    assert!(check.contains("json[\"can_start\"] = json!(can_start);"));
    assert_eq!(check.matches("saved").count(), 2, "and nothing in between");
    // The window sends it by that name; a command that knows no such name would get nothing.
    let window = include_str!("../../src/health/health.js");
    assert!(window.contains("saved: form.kind || null"));
}
