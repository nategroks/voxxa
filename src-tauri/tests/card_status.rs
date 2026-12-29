//! What the window hears after a fault of the graphics card, with a made-up helper: `get_status`, and the page
//! about the card. In a file of its own: what is loaded is one record for the process, and here nothing else
//! writes it.

use futures_util::FutureExt;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use voxxa_lib::transcription::cards::{self, Found};
use voxxa_lib::transcription::helper::{serve, Ask, Card};
use voxxa_lib::transcription::{arm, fallback, gpu, in_use};
use voxxa_lib::{readiness, status_on, Sent, Sessions, TranscriptionEngine, WhisperModel};

/// What the made-up helper waits for before it is ready; empty for the first one, which ends in its fourth pass.
const WAITS_FOR: &str = "VOXXA_TEST_STATUS_HELPER";

/// One test at a time, for that record.
static ALONE: Mutex<()> = Mutex::const_new(());
/// The card of the first helper, and that of the new one.
const CARDS: [&str; 2] = ["Made-up card 1", "Made-up card 2"];

/// Not a test of its own: this program, started again as the listener on the card for the test below.
#[test]
fn made_up_helper() {
    let Ok(file) = std::env::var(WAITS_FOR) else {
        return;
    };
    while !file.is_empty() && !Path::new(&file).exists() {
        std::thread::sleep(Duration::from_millis(20));
    }
    let (mut asked, name) = (0, CARDS[usize::from(!file.is_empty())]);
    serve(|| {
        let hear = move |_: &Ask, _: &[f32]| {
            asked += 1;
            match file.is_empty() && asked == 4 {
                true => std::process::exit(3),
                false => Ok(Vec::new()),
            }
        };
        Ok((name.to_string(), hear))
    })
}

/// With Base on the card, whose next pass is the one in which it fails. The new helper waits for the file `go`, and for the
/// processor there is no model.
fn about_to_fail(dir: &Path) -> TranscriptionEngine {
    let file = std::fs::File::create(dir.join(WhisperModel::Base.filename())).unwrap();
    file.set_len(100 << 20).unwrap();
    let second = dir.join("go").display().to_string();
    let started = std::sync::atomic::AtomicUsize::new(0);
    let card = Card::new(Box::new(move |_| {
        let first = started.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "made_up_helper", "--nocapture"]);
        c.env(WAITS_FOR, if first { "" } else { &second });
        c
    }));
    let mut engine = TranscriptionEngine::with_model_dir(dir.into());
    engine.set_card(card);
    let base = &WhisperModel::Base;
    engine.load_model(base, cards::try_card).unwrap();
    engine
}

/// The window reads that the graphics card stopped, for as long as the processor listens instead. The loop holds
/// the engine for whole passes meanwhile, and the status does not wait for it.
#[tokio::test]
async fn the_status_says_that_the_card_failed_until_it_listens_again() {
    let _alone = ALONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let engine = Mutex::new(about_to_fail(dir.path()));
    let (conductor, sent) = (Mutex::new(None), Mutex::new(Sent::default()));
    let (sessions, readiness) = (Sessions::default(), readiness::Shared::default());
    let mut pass = engine.lock().await;
    // `pass` is held while something listens, as by the live loop.
    let status = || {
        let now = status_on((&conductor, &sent, &engine), &sessions, &readiness).now_or_never();
        now.expect("the status waited for the pass")
    };
    assert!(!status().card_failed);
    assert_eq!(pass.words(&[0.0; 80_000], None).unwrap(), []);
    // Nobody waits for the new helper: the next pass goes to the processor, whose model is none here.
    assert!(pass.words(&[0.0; 80_000], None).is_err());
    // So nothing listens until then, nothing says that the card does, and Songs does not begin.
    drop(pass);
    assert!(status().card_failed);
    assert!(!status().model_loaded);
    assert!(in_use().is_none());
    assert!(arm(&engine).await.is_err());
    let mut pass = engine.lock().await;
    std::fs::write(dir.path().join("go"), "").unwrap();
    let began = Instant::now();
    while pass.words(&[0.0; 80_000], None).is_err() {
        assert!(began.elapsed() < Duration::from_secs(20), "no new helper");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!status().card_failed);
    assert_eq!(in_use().unwrap().model, WhisperModel::Base);

    // What programs read has one field more, and none is gone.
    let json = serde_json::to_value(status()).unwrap();
    let names: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    assert_eq!(names, FIELDS);

    // A load begins without a fault, so one that fails leaves none behind: "Songs" would not know of it.
    drop(pass);
    let mut engine = about_to_fail(dir.path());
    assert_eq!(engine.words(&[0.0; 80_000], None).unwrap(), []);
    assert!(status().card_failed);
    let failed = engine.load_model(&WhisperModel::Base, |_, _| None);
    assert!(failed.is_err() && !status().card_failed);

    // The new helper gets ready while voxxa is off. The check has it listen, for "Songs" will: else it says that this PC
    // cannot use its card. With a session running that is for the session's loop, which has to hear of it.
    let engine = Mutex::new(about_to_fail(dir.path()));
    assert_eq!(engine.lock().await.words(&[0.0; 80_000], None).unwrap(), []);
    std::thread::sleep(Duration::from_millis(1500));
    fallback::before_songs(&engine, true);
    assert!(in_use().is_none() && status().card_failed);
    let began = Instant::now();
    while in_use().is_none() {
        assert!(began.elapsed() < Duration::from_secs(20), "no new helper");
        std::thread::sleep(Duration::from_millis(20));
        fallback::before_songs(&engine, false);
    }
    assert_eq!(in_use().unwrap().backend, gpu::Backend::Vulkan);
    assert!(!status().card_failed);
    let check = include_str!("../src/readiness/gui.rs");
    let place = |what| check.find(what).unwrap();
    let asked = place("fallback::before_songs(&state.transcription, running);");
    assert!(asked < place("::loaded_model()") && asked < place("in_use()."));
}

/// The page about the card says what listens, on which card. In a PC with two the new helper can be on the other
/// one: whisper.cpp takes the first card that has a driver.
#[tokio::test]
async fn the_page_takes_in_the_new_helper_and_names_its_card() {
    let _alone = ALONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let engine = Mutex::new(about_to_fail(dir.path()));
    let page = |listens| {
        let status = cards::status(&engine, listens);
        (status.found, status.name)
    };
    assert_eq!(page(false), (Found::Works, Some(CARDS[0].into())));
    assert_eq!(engine.lock().await.words(&[0.0; 80_000], None).unwrap(), []);
    // There is no model for the processor here, so nothing listens until the new helper does.
    assert_eq!(page(false).0, Found::NoFile);
    std::fs::write(dir.path().join("go"), "").unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    // The new helper is ready. While somebody listens that is for the loop, which has to hear of it.
    assert_eq!(page(true).0, Found::NoFile);
    let began = Instant::now();
    while page(false).0 != Found::Works {
        assert!(began.elapsed() < Duration::from_secs(20), "no new helper");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(page(false).1, Some(CARDS[1].into()));
}

const FIELDS: [&str; 14] = [
    "card_failed",
    "current_slide",
    "following",
    "getting_ready_ms",
    "heard_voice",
    "hold_reason",
    "is_blank",
    "is_running",
    "machine_state",
    "model_loaded",
    "position_uncertain",
    "sent_slide",
    "song_title",
    "total_slides",
];
