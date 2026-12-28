pub mod gpu;
pub mod recognizer;

use anyhow::{Context, Result};
use gpu::Backend;
pub use recognizer::{Decode, Hypothesis, Recognizer, Rolling, Stitcher, Word};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

/// Available Whisper model variants.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub enum WhisperModel {
    /// Tiny model (~75MB) - fastest, least accurate
    Tiny,
    /// Base model (~142MB) - good balance for quick tasks
    #[default]
    Base,
    /// Small model (~466MB) - solid accuracy
    Small,
    /// Medium model (~1.5GB) - high accuracy
    Medium,
    /// Large-v3-turbo (~1.6GB) - best for multilingual
    LargeV3Turbo,
}

impl WhisperModel {
    pub const ALL: [WhisperModel; 5] = [
        Self::Tiny,
        Self::Base,
        Self::Small,
        Self::Medium,
        Self::LargeV3Turbo,
    ];

    pub fn filename(&self) -> &str {
        match self {
            Self::Tiny => "ggml-tiny.bin",
            Self::Base => "ggml-base.bin",
            Self::Small => "ggml-small.bin",
            Self::Medium => "ggml-medium.bin",
            Self::LargeV3Turbo => "ggml-large-v3-turbo.bin",
        }
    }

    /// The number is one state of the model store: `models.sha256` holds the files as they are there.
    pub fn download_url(&self) -> String {
        let state = "5359861c739e955e79d9a303bcbc70fb988958b1";
        let file = self.filename();
        format!("https://huggingface.co/ggerganov/whisper.cpp/resolve/{state}/{file}")
    }

    /// What the file must be, or the download is thrown away.
    pub fn sha256(&self) -> &'static str {
        let mut lines = include_str!("models.sha256").lines();
        (lines.find_map(|l| l.strip_suffix(self.filename()))).map_or("", str::trim)
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Tiny => "Tiny (75MB)",
            Self::Base => "Base (142MB)",
            Self::Small => "Small (466MB)",
            Self::Medium => "Medium (1.5GB)",
            Self::LargeV3Turbo => "Large V3 Turbo (1.6GB)",
        }
    }
}

/// Decoder settings. The default (`false`, `None`) leaves
/// whisper.cpp's own value.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct DecoderSettings {
    /// Keep one `WhisperState` for every window instead of making one per window.
    pub reuse_state: bool,
    pub temperature_inc: Option<f32>,
    pub max_tokens: Option<u16>,
    pub n_threads: Option<u16>,
    /// Encoder context; the run picks it for the model it loads.
    pub audio_ctx: Option<u16>,
}

impl DecoderSettings {
    /// The app's decoder for `model`: `voxxad --temperature-inc 0
    /// --max-tokens 48 --reuse-state`, and for Base and Small `--audio-ctx 512`: 10.24 s of the
    /// encoder's 30, for a window of 5 s. Tiny gets worse with it, and nobody has tried it with the larger ones.
    pub fn app(model: &WhisperModel) -> DecoderSettings {
        DecoderSettings {
            reuse_state: true,
            temperature_inc: Some(0.0),
            max_tokens: Some(48),
            n_threads: None,
            audio_ctx: matches!(model, WhisperModel::Base | WhisperModel::Small).then_some(512),
        }
    }
}

/// The model that runs, and where.
#[derive(Debug, Clone, Serialize)]
pub struct InUse {
    pub model: WhisperModel,
    pub backend: Backend,
    /// Its timed pass of silence; none on the processor. [`recognizer::hop_for`] reads it.
    pub pass_ms: Option<u128>,
    #[serde(skip)]
    file: PathBuf,
}

/// Kept as the model loads: the check reads it here, never under the engine's lock, which the live
/// loop holds for a whole pass.
static LOADED: std::sync::Mutex<Option<InUse>> = std::sync::Mutex::new(None);

/// The model loaded last in this process, if any.
pub fn in_use() -> Option<InUse> {
    (LOADED.lock())
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Its file (the check's model hash).
pub fn loaded_model() -> Option<PathBuf> {
    in_use().map(|m| m.file)
}

/// A Songs start's recogniser: a model must be loaded. None may be on its way in: the one
/// loaded now would leave under the running session. That is asked first, for the load holds the
/// engine.
pub async fn arm(engine: &tokio::sync::Mutex<TranscriptionEngine>) -> Result<(), String> {
    if gpu::getting_ready().is_some() {
        return Err(gpu::GETTING_READY.into());
    }
    match engine.lock().await.current_model() {
        Some(_) => Ok(()),
        None => Err("No Whisper model loaded. Download one from the Models tab first.".into()),
    }
}

/// Loads `model` for the app. The card is tried without the engine's lock, so the status line, the
/// moves and Blank go on meanwhile; one load at a time, or two would share the card.
pub async fn load(
    engine: &tokio::sync::Mutex<TranscriptionEngine>,
    model: &WhisperModel,
) -> Result<()> {
    static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _one = ONE.lock().await;
    let mut free = engine.lock().await;
    let before = free.current_model.clone().filter(|_| free.on_card);
    let (dir, models) = (free.model_dir.clone(), free.make_room(model)?);
    drop(free);
    if models.is_empty() {
        return Ok(());
    }
    let _getting = cfg!(feature = "gpu-vulkan").then(gpu::Getting::ready);
    let opened = try_and_open(engine, dir.clone(), models).await;
    // Every file was bad: the model that left the card for them goes back, tried like any other.
    if let (Err(_), Some(m)) = (&opened, before) {
        let _ = try_and_open(engine, dir, vec![m]).await;
    }
    opened
}

async fn try_and_open(
    engine: &tokio::sync::Mutex<TranscriptionEngine>,
    dir: PathBuf,
    models: Vec<WhisperModel>,
) -> Result<()> {
    let ladder = models.clone();
    let card = move || gpu::try_card(&dir, &ladder, &mut Vec::new());
    let tried = tokio::task::spawn_blocking(card).await;
    let mut engine = engine.lock().await;
    engine.open(&models, tried.unwrap_or_default())
}

/// Manages Whisper model loading and transcription.
pub struct TranscriptionEngine {
    model_dir: PathBuf,
    current_model: Option<WhisperModel>,
    ctx: Option<whisper_rs::WhisperContext>,
    language: Option<String>,
    decoder: Option<DecoderSettings>,
    state: Option<whisper_rs::WhisperState>,
    on_card: bool,
}

impl Default for TranscriptionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TranscriptionEngine {
    pub fn new() -> Self {
        let model_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("voxxa")
            .join("models");
        Self::with_model_dir(model_dir)
    }

    /// An engine keeping its models in `model_dir` (tests use a temp dir).
    pub fn with_model_dir(model_dir: PathBuf) -> Self {
        Self {
            model_dir,
            current_model: None,
            ctx: None,
            language: None,
            decoder: None,
            state: None,
            on_card: false,
        }
    }

    pub fn set_decoder(&mut self, decoder: DecoderSettings) {
        self.decoder = Some(decoder);
    }

    /// What a pass runs with: the settings set (`voxxad`'s flags), else the app's for the model in
    /// memory, so one changed during Songs brings its own.
    pub fn decoder(&self) -> DecoderSettings {
        let app = self.current_model().map(DecoderSettings::app);
        self.decoder.clone().or(app).unwrap_or_default()
    }

    /// Get the directory where models are stored.
    pub fn model_dir(&self) -> &PathBuf {
        &self.model_dir
    }

    /// Check if a model file exists locally.
    pub fn is_model_downloaded(&self, model: &WhisperModel) -> bool {
        self.model_dir.join(model.filename()).exists()
    }

    /// Get the status of all available models. `loaded` indicates which model
    /// (if any) is currently in memory and ready for transcription.
    pub fn model_status(&self) -> Vec<(WhisperModel, bool, bool)> {
        let active = self.current_model.as_ref();
        (WhisperModel::ALL.into_iter())
            .map(|m| {
                let downloaded = self.is_model_downloaded(&m);
                let loaded = active == Some(&m);
                (m, downloaded, loaded)
            })
            .collect()
    }

    /// Currently loaded model, if any.
    pub fn current_model(&self) -> Option<&WhisperModel> {
        self.current_model.as_ref()
    }

    /// Current target language (None = auto-detect).
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    /// Load a Whisper model for transcription: on the graphics card if `card` finds that it runs the
    /// model or a smaller one (`gpu::try_card`, which `voxxad` asks more than once).
    pub fn load_model(
        &mut self,
        model: &WhisperModel,
        card: impl FnOnce(&Path, &[WhisperModel]) -> Option<usize>,
    ) -> Result<()> {
        let models = self.make_room(model)?;
        if models.is_empty() {
            return Ok(());
        }
        self.open(&models, card(&self.model_dir, &models))
    }

    /// The models to try for `model`; none when it already runs on the card. Another model leaves the
    /// card first: two would have to fit.
    fn make_room(&mut self, model: &WhisperModel) -> Result<Vec<WhisperModel>> {
        if !self.is_model_downloaded(model) {
            anyhow::bail!(
                "Model {} not found. Please download it first.",
                model.display_name()
            );
        }
        if self.on_card {
            if self.current_model.as_ref() == Some(model) {
                return Ok(Vec::new());
            }
            self.empty();
        }
        Ok(if cfg!(feature = "gpu-vulkan") {
            gpu::ladder(&self.model_dir, model)
        } else {
            vec![model.clone()]
        })
    }

    fn empty(&mut self) {
        (self.state, self.ctx, self.current_model) = (None, None, None);
        self.on_card = false;
        *LOADED.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Loads the picked model and, on the card, times it: the one number `hop_for` reads. `start` has
    /// run one pass, so a cold card's set-up is in neither of these two; other programs only slow a
    /// pass down, so the faster one counts.
    fn open(&mut self, models: &[WhisperModel], picked: Option<usize>) -> Result<()> {
        let (i, backend) = gpu::open(models, picked, |m, at| self.start(m, at))?;
        let passes = if self.on_card { 0..2 } else { 0..0 };
        let pass_ms = passes.filter_map(|_| self.pass_of_silence().ok()).min();
        let model = models[i].clone();
        let name = model.display_name();
        log::info!("Loaded {name} on {backend:?}, {pass_ms:?} ms a pass");
        *LOADED.lock().unwrap_or_else(PoisonError::into_inner) = Some(InUse {
            file: self.model_dir.join(model.filename()),
            model,
            backend,
            pass_ms,
        });
        Ok(())
    }

    /// How long a pass takes on the card, in ms: the helper's answer (`gpu::answer_check`). `start`
    /// has run one before, so a cold card's set-up is not in it.
    fn time_on_card(&mut self, model: &WhisperModel) -> Result<u128> {
        let began = std::time::Instant::now();
        self.start(model, Backend::Vulkan)?;
        gpu::fastest(began, || self.pass_of_silence())
    }

    /// Five seconds of silence through the decoder the loop will use, in ms. The app's keeps its
    /// state: all the memory a pass needs on the card is taken here, not at the first sung word.
    fn pass_of_silence(&mut self) -> Result<u128> {
        let began = std::time::Instant::now();
        self.words(&vec![0.0; 80_000], None)?;
        Ok(began.elapsed().as_millis())
    }

    fn start(&mut self, model: &WhisperModel, backend: Backend) -> Result<()> {
        let model_path = self.model_dir.join(model.filename());
        let mut params = whisper_rs::WhisperContextParameters::default();
        params.use_gpu(backend == Backend::Vulkan);
        let file = model_path.to_string_lossy();
        let ctx = match whisper_rs::WhisperContext::new_with_params(&file, params) {
            Ok(ctx) => ctx,
            // The card's fault, not the file's.
            Err(e) if backend == Backend::Vulkan => return Err(e.into()),
            Err(e) => {
                // A broken file (an older build saved partial downloads) would
                // otherwise show as Downloaded forever with no way to fetch it
                // again. Move it aside, not delete: it may be a good file that
                // failed for another reason.
                let aside = with_suffix(&model_path, ".unreadable");
                let _ = std::fs::rename(&model_path, &aside);
                anyhow::bail!(
                    "Failed to load Whisper model {} ({e}); moved it to {} so it can be downloaded again",
                    model.display_name(),
                    aside.display()
                );
            }
        };

        self.ctx = Some(ctx);
        self.state = None;
        self.current_model = Some(model.clone());
        self.on_card = backend == Backend::Vulkan;
        if self.on_card {
            self.pass_of_silence().inspect_err(|_| self.empty())?;
        }
        Ok(())
    }

    /// Set the target language for transcription (None = auto-detect).
    pub fn set_language(&mut self, lang: Option<String>) {
        self.language = lang;
    }

    /// Decode one window of 16 kHz mono audio into words, each with its
    /// start in seconds from the window's start (token timestamps) and the
    /// mean probability of its tokens. `prompt` becomes Whisper's
    /// `initial_prompt`.
    pub fn words(&mut self, samples: &[f32], prompt: Option<&str>) -> Result<Vec<Word>> {
        let ctx = self
            .ctx
            .as_ref()
            .context("No model loaded. Call load_model first.")?;
        let mut state = match self.state.take() {
            Some(state) => state,
            None => ctx.create_state().context("Failed to create state")?,
        };

        let mut params =
            whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        params.set_suppress_non_speech_tokens(true);
        if let Some(ref lang) = self.language {
            params.set_language(Some(lang));
        }
        // One segment per window, nothing carried over between windows
        // (they overlap), and a time for every token.
        params.set_single_segment(true);
        params.set_no_context(true);
        params.set_token_timestamps(true);
        let d = self.decoder();
        if let Some(t) = d.temperature_inc {
            params.set_temperature_inc(t);
        }
        if let Some(n) = d.max_tokens {
            params.set_max_tokens(n.into());
        }
        if let Some(n) = d.n_threads {
            params.set_n_threads(n.into());
        }
        if let Some(n) = d.audio_ctx {
            params.set_audio_ctx(n.into());
        }
        // A NUL would panic in whisper-rs; slide text never needs one.
        let prompt = prompt.map(|p| p.replace('\0', ""));
        if let Some(prompt) = &prompt {
            // shortcut: whisper-rs 0.13 leaks this CString on every call while biasing is on; recheck when whisper-rs is bumped.
            params.set_initial_prompt(prompt);
        }

        state
            .full(params, samples)
            .context("Whisper transcription failed")?;

        // Tokens at or above end-of-text are timestamps and other specials.
        let eot = ctx.token_eot();
        let mut words = Vec::new();
        for seg in 0..state.full_n_segments().context("Failed to get segments")? {
            let mut tokens = Vec::new();
            for tok in 0..state.full_n_tokens(seg).context("Failed to get tokens")? {
                let data = state.full_get_token_data(seg, tok)?;
                if data.id < eot {
                    let piece = state.full_get_token_text_lossy(seg, tok)?;
                    tokens.push((piece, data.t0 as f32 / 100.0, data.p));
                }
            }
            // The segment's text decodes all its bytes at once, so a letter
            // split across two tokens is not lost.
            let text = state.full_get_segment_text_lossy(seg)?;
            words.extend(recognizer::words_from_tokens(&text, &tokens));
        }
        self.state = d.reuse_state.then_some(state);
        Ok(words)
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Download `model` from `url` without holding the engine lock, so the
/// listening loop keeps transcribing (and slides keep moving) during a long
/// download. Then load it if no model is loaded yet.
pub async fn download_and_load<F>(
    engine: &tokio::sync::Mutex<TranscriptionEngine>,
    model: &WhisperModel,
    url: &str,
    progress: F,
) -> Result<()>
where
    F: Fn(u64, u64) + Send + 'static,
{
    let dir = engine.lock().await.model_dir.clone();
    std::fs::create_dir_all(&dir).context("Failed to create model directory")?;
    let dest = dir.join(model.filename());
    log::info!("Downloading {} to {:?}", model.display_name(), dest);
    download_file(url, &dest, model.sha256(), progress).await?;
    log::info!("Download complete: {}", model.display_name());
    let none = engine.lock().await.current_model().is_none();
    if none && gpu::getting_ready().is_none() {
        if let Err(e) = load(engine, model).await {
            log::warn!("auto-load after download failed: {e}");
        }
    }
    Ok(())
}

/// Download `url` to `dest` through `<dest>.part`. An HTTP error status, a
/// dropped connection, a body shorter than Content-Length or one with another
/// `sha256` leaves neither file behind, so it is never listed as Downloaded.
pub async fn download_file<F>(url: &str, dest: &Path, sha256: &str, progress: F) -> Result<()>
where
    F: Fn(u64, u64) + Send + 'static,
{
    // One download at a time: a second click on Download would truncate the
    // same .part file under the first download and corrupt the model.
    static DOWNLOADS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _one_at_a_time = DOWNLOADS.lock().await;
    let part = with_suffix(dest, ".part");
    match fetch_to(url, &part, sha256, progress).await {
        Ok(()) => std::fs::rename(&part, dest).context("Failed to finish the model file"),
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            Err(e)
        }
    }
}

async fn fetch_to<F: Fn(u64, u64)>(url: &str, part: &Path, sum: &str, progress: F) -> Result<()> {
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;

    crate::net_stats::record_request();
    let response = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .context("Failed to start download")?
        .error_for_status()
        .context("The model server refused the download")?;
    let total = response.content_length();
    let mut file = tokio::fs::File::create(part)
        .await
        .context("Failed to create model file")?;
    let (mut downloaded, mut hash) = (0, Sha256::new());
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("Error downloading chunk")?;
        file.write_all(&chunk)
            .await
            .context("Failed to write chunk")?;
        hash.update(&chunk);
        downloaded += chunk.len() as u64;
        progress(downloaded, total.unwrap_or(0));
    }
    file.flush().await.context("Failed to write chunk")?;
    let whole = format!("{:x}", hash.finalize()) == sum;
    anyhow::ensure!(whole, "This is not the whole voice model.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Here and not in `tests/`: only this file can put a model in an engine without its file.
    #[tokio::test]
    async fn no_start_while_another_model_is_on_its_way() {
        let mut engine = TranscriptionEngine::new();
        engine.current_model = Some(WhisperModel::Tiny);
        let engine = tokio::sync::Mutex::new(engine);
        assert_eq!(arm(&engine).await, Ok(()));
        let _trying = gpu::Getting::ready();
        let _load = engine.lock().await; // a load in a hung driver: the start must not wait for it
        let start = tokio::time::timeout(std::time::Duration::from_secs(2), arm(&engine));
        assert_eq!(start.await, Ok(Err(gpu::GETTING_READY.into())));
    }
}
