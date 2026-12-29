//! What the window's status says about the voice model while the engine is busy,
//! with a real model. A binary of its own: the loaded model's record is process-wide
//! (`transcription::loaded_model`), and another test's load would answer for this one. Skips without
//! the Tiny model (CI has none); run locally. No audio is decoded and no word is printed.

use futures_util::FutureExt;
use std::sync::atomic::Ordering::SeqCst;
use tokio::sync::Mutex;
use voxxa_lib::{change_model, download_and_load, readiness, rehearsal, status_on};
use voxxa_lib::{gate::Gate, setsource::ARMING, transcription};
use voxxa_lib::{Sent, Sessions, TranscriptionEngine, WhisperModel};

#[tokio::test]
async fn the_status_waits_for_a_model_that_is_loading_and_answers_during_a_pass_once_it_is_in() {
    let engine = Mutex::new(TranscriptionEngine::new());
    let mut loading = engine.lock().await;
    if !loading.is_model_downloaded(&WhisperModel::Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not in {:?}", loading.model_dir());
        return;
    }
    let (conductor, sent) = (Mutex::new(None), Mutex::new(Sent::default()));
    let (sessions, readiness) = (Sessions::default(), readiness::Shared::default());
    let status = || status_on((&conductor, &sent, &engine), &sessions, &readiness);

    // The app loads the saved model at launch. An early "no" would put "Download the voice model"
    // on the page meanwhile, so the status waits for the load.
    let mut asked = Box::pin(status());
    assert!((&mut asked).now_or_never().is_none(), "answered too early");
    loading
        .load_model(&WhisperModel::Tiny, |_, _| None)
        .unwrap();
    drop(loading);
    assert!(asked.await.model_loaded, "the load it waited for");
    // What the session log's start line says runs, and where (no card was asked).
    let ears = serde_json::to_value(transcription::in_use()).unwrap();
    assert_eq!(ears["model"], "Tiny");
    assert_eq!(ears["backend"], "cpu");

    // From then on the listening loop holds the same lock for whole passes: the status does not wait.
    let pass = engine.lock().await;
    let during = status().now_or_never();
    assert!(during.expect("the status waited for the pass").model_loaded);
    drop(pass);
}

/// For the tests that change the model. In a build with the card a change puts up a marker that this whole
/// program shares ("I'm getting ready"), and a download that sees it loads nothing.
static ONE_AT_A_TIME: Mutex<()> = Mutex::const_new(());

#[tokio::test]
async fn a_model_change_while_a_session_runs_is_refused_in_every_build() {
    let _one = ONE_AT_A_TIME.lock().await;
    // The folder is empty: an answer about the file says that a load was tried.
    let dir = tempfile::tempdir().unwrap();
    let engine = Mutex::new(TranscriptionEngine::with_model_dir(dir.path().into()));
    let (gate, sessions) = (Gate::default(), Sessions::default());
    let change = || change_model(&engine, &gate, &sessions, &WhisperModel::Tiny);
    let refused = Err("Turn Songs off first, then change the model.".to_string());
    sessions.begin(|| Ok(())).unwrap();
    assert_eq!(change().await, refused, "it follows, or is in Manual");
    sessions.stop();
    let tried = change().await.unwrap_err();
    assert!(tried.contains("not found"), "off: {tried}");
    // A start in progress wins: the change looked before it had begun, and looks again after it.
    let start = ARMING.lock().await;
    let mut waits = Box::pin(change());
    assert!((&mut waits).now_or_never().is_none());
    sessions.begin(|| Ok(())).unwrap();
    drop(start);
    assert_eq!(waits.await, refused, "a start was in progress");
}

/// Without a card a load holds the engine only at its two ends. A start between them would listen with the
/// model that leaves.
#[cfg(not(feature = "gpu-vulkan"))]
#[tokio::test]
async fn a_start_waits_for_a_model_that_is_on_its_way_in() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(WhisperModel::Tiny.filename());
    std::fs::write(file, "no model").unwrap();
    let engine = Mutex::new(TranscriptionEngine::with_model_dir(dir.path().into()));
    // On a busy PC the load of so short a file can be over at the first look at it: then another one.
    let mut loads = (0..100).map(|_| Box::pin(transcription::load(&engine, &WhisperModel::Tiny)));
    let under_way = loads.find_map(|mut load| match (&mut load).now_or_never() {
        None => Some(load),
        Some(_) => None,
    });
    let load = under_way.expect("each load was over at once");
    let mut start = Box::pin(transcription::arm(&engine));
    assert!((&mut start).now_or_never().is_none(), "it did not wait");
    assert!(load.await.is_err());
    let none = start.await.unwrap_err();
    assert!(none.starts_with("No Whisper model loaded"), "{none}");
}

/// Nothing is tried while somebody listens: a load ends a rehearsal first and waits for its end, as a check does.
#[tokio::test]
async fn a_model_change_ends_a_rehearsal_and_waits_for_it() {
    let _one = ONE_AT_A_TIME.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let engine = Mutex::new(TranscriptionEngine::with_model_dir(dir.path().into()));
    let (gate, sessions) = (Gate::default(), Sessions::default());
    let rehearsal = rehearsal::begin(1).await;
    let mut change = Box::pin(change_model(&engine, &gate, &sessions, &WhisperModel::Tiny));
    // Another test can hold up the change for a moment before it gets to the rehearsal.
    let told = async {
        while rehearsal.run.on.load(SeqCst) {
            tokio::task::yield_now().await;
        }
    };
    tokio::select! {
        done = &mut change => panic!("it did not wait for the rehearsal: {done:?}"),
        () = told => {}
    }
    assert!((&mut change).now_or_never().is_none(), "it still listens");
    drop(rehearsal);
    let tried = change.await.unwrap_err();
    assert!(tried.contains("not found"), "{tried}");
}

/// The load after a download is a load like the others. After a fault of the card nothing may be loaded in the
/// middle of a session, and a file that comes then waits for "Use" or the set-up guide.
#[tokio::test]
async fn a_download_loads_nothing_in_a_session_and_ends_a_rehearsal_first() {
    let _one = ONE_AT_A_TIME.lock().await;
    // The file is there, so nothing is fetched. It is no model: a load that is tried moves it aside.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(WhisperModel::Tiny.filename());
    std::fs::write(&file, "no model").unwrap();
    let engine = Mutex::new(TranscriptionEngine::with_model_dir(dir.path().into()));
    let (gate, sessions) = (Gate::default(), Sessions::default());
    let parts = (&engine, &gate, &sessions);
    let download = || download_and_load(parts, &WhisperModel::Tiny, "", |_, _| {});
    sessions.begin(|| Ok(())).unwrap();
    download().await.unwrap();
    assert!(file.exists(), "it was loaded in a session");
    sessions.stop();
    let rehearsal = rehearsal::begin(1).await;
    let mut waits = Box::pin(download());
    let told = async {
        while rehearsal.run.on.load(SeqCst) {
            tokio::task::yield_now().await;
        }
    };
    tokio::select! {
        done = &mut waits => panic!("it did not wait for the rehearsal: {done:?}"),
        () = told => {}
    }
    assert!((&mut waits).now_or_never().is_none(), "it still listens");
    drop(rehearsal);
    waits.await.unwrap();
    assert!(
        !file.exists(),
        "nothing was in the way, and it was not loaded"
    );
}
