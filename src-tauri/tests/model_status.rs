//! What the window's status says about the voice model while the engine is busy,
//! with a real model. A binary of its own: the loaded model's record is process-wide
//! (`transcription::loaded_model`), and another test's load would answer for this one. Skips without
//! the Tiny model (CI has none); run locally. No audio is decoded and no word is printed.

use futures_util::FutureExt;
use tokio::sync::Mutex;
use voxxa_lib::{readiness, status_on, Sent, Sessions, TranscriptionEngine, WhisperModel};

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
    let ears = serde_json::to_value(voxxa_lib::transcription::in_use()).unwrap();
    assert_eq!(ears["model"], "Tiny");
    assert_eq!(ears["backend"], "cpu");

    // From then on the listening loop holds the same lock for whole passes: the status does not wait.
    let pass = engine.lock().await;
    let during = status().now_or_never();
    assert!(during.expect("the status waited for the pass").model_loaded);
    drop(pass);
}
