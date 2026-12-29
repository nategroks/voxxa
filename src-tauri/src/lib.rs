mod aligner;
mod audio;
mod commands;
mod diagnostics;
pub mod discovery;
mod dispatch;
pub mod flags;
pub mod gate;
pub mod help;
mod http_api;
mod hymnary;
mod importers;
pub mod input;
pub mod listen;
mod net_stats;
mod planning_center;
pub mod position;
pub mod practice;
mod presenters;
pub mod readiness;
pub mod rehearsal;
pub mod session;
pub mod setsource;
pub mod transcription;
mod tray;
pub mod updater;
mod vad;

use std::sync::Arc;
use tokio::sync::Mutex;

pub use aligner::{evidence, Action, Conductor, MachineState, Setlist, Slide, SmartConfig, Song};
pub use audio::{choose_config, downmix, inputs, AudioEngine, Resampler};
pub use commands::{change_model, gui_event, gui_sink, presenter_error, status_on};
pub use commands::{GuiEvent, Sessions};
pub use diagnostics::{init_logger, recent_log};
pub use dispatch::{drive, step, tell_gui, Sent};
pub use http_api::{authorize, bind_local, resolve_token, state_json};
pub use presenters::{
    hotkeys, logged, make_controller, Capabilities, CtlError, KeystrokeProfile,
    PresentationController, PresenterConfig, PresenterKind, PresenterState,
};
pub use transcription::{download_and_load, download_file, TranscriptionEngine, WhisperModel};
pub use vad::{Leveller, VadEngine};

// Test-friendly importer re-exports. The integration tests in tests/
// exercise these against the example files in examples/; production code
// should keep going through commands::parse_song_text / parse_song_bytes.
pub use importers::{
    chordpro::parse as chordpro_parse, openlyrics::parse as openlyrics_parse,
    opensong::parse as opensong_parse, pdf::parse as pdf_parse, pptx::parse as pptx_parse,
    pro7::parse as pro7_parse, txt::parse as txt_parse,
};

/// Shared application state.
pub struct AppState {
    pub audio: Arc<Mutex<AudioEngine>>,
    pub transcription: Arc<Mutex<TranscriptionEngine>>,
    pub vad: Arc<Mutex<VadEngine>>,
    pub conductor: Arc<Mutex<Option<Conductor>>>,
    pub presenter: Arc<Mutex<Box<dyn PresentationController>>>,
    /// User-tunable smart-blanking thresholds. Applied to every new conductor
    /// constructed by load_setlist; can also be hot-swapped into the current
    /// conductor via set_smart_config.
    pub smart_config: Arc<Mutex<SmartConfig>>,
    /// What voxxa last sent to the presenter (slide, song, blank). Lock it
    /// after `presenter`. See `dispatch::drive`.
    pub sent: Arc<Mutex<Sent>>,
    pub sessions: Arc<commands::Sessions>,
    /// Optional local HTTP API for hardware integrations. None until the user
    /// turns it on in Settings.
    pub http_api: http_api::SharedHttpApi,
    /// Sunday readiness: the heartbeat, the last check, the re-arm rule.
    pub readiness: Arc<readiness::Shared>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // The ring-buffer logger replaces env_logger so generate_diagnostic_report
    // has actual log lines to embed.
    diagnostics::init_logger();

    // Default driver: keystroke / universal — works the moment the user focuses any
    // presentation app, no configuration required.
    let mut keystroke = make_controller(PresenterKind::Keystroke);
    {
        // Pre-connect with default profile so manual prev/next work before the user
        // touches Settings.
        let cfg = PresenterConfig {
            keystroke_profile: Some(KeystrokeProfile::Universal),
            ..Default::default()
        };
        // Connect is async; we're in sync `run()`. The keystroke connect doesn't
        // actually do I/O, so nothing waits here.
        let _ = tauri::async_runtime::block_on(keystroke.connect(cfg));
    }
    let presenter = Arc::new(Mutex::new(keystroke));

    let state = AppState {
        audio: Arc::new(Mutex::new(AudioEngine::new())),
        transcription: Arc::new(Mutex::new(TranscriptionEngine::new())),
        vad: Arc::new(Mutex::new(VadEngine::new())),
        conductor: Arc::new(Mutex::new(None)),
        presenter: presenter.clone(),
        smart_config: Arc::new(Mutex::new(SmartConfig::default().for_app())),
        sent: Arc::new(Mutex::new(Sent::default())),
        sessions: Arc::default(),
        http_api: Arc::new(Mutex::new(http_api::HttpApiServer::new())),
        readiness: Arc::default(),
    };

    tauri::Builder::default()
        // Must be the first plugin. A second launch shows the running window.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            use tauri::Manager;
            if let Some(w) = app.get_webview_window("main") {
                let _ = (w.show(), w.unminimize(), w.set_focus());
            }
        }))
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(updater::plugin())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::load_setlist,
            commands::refresh_set_from_freeshow,
            commands::update_slide_text,
            commands::start_listening,
            commands::stop_listening,
            commands::get_status,
            commands::list_audio_devices,
            commands::select_audio_device,
            commands::get_model_status,
            commands::download_model,
            commands::step_manual,
            commands::follow,
            commands::confirm_position,
            commands::blank_manual,
            commands::jump_to_song,
            commands::list_presenters,
            commands::connect_presenter,
            commands::disconnect_presenter,
            commands::get_presenter_info,
            commands::get_presenter_state,
            commands::parse_song_text,
            commands::parse_song_bytes,
            commands::import_easyworship_db,
            commands::hymnary_search,
            commands::hymnary_fetch,
            commands::discover_presenters,
            commands::pco_verify,
            commands::pco_list_service_types,
            commands::pco_list_plans,
            commands::pco_import_plan,
            commands::get_network_stats,
            commands::generate_diagnostic_report,
            commands::get_smart_config,
            commands::set_smart_config,
            commands::load_model,
            commands::set_language,
            commands::get_language,
            commands::toggle_stage_display,
            commands::get_http_api_status,
            commands::start_http_api,
            commands::stop_http_api,
            help::help_bundle_preview,
            help::write_help_bundle,
            help::open_help_email,
            help::open_runbook,
            readiness::gui::check_ready,
            readiness::gui::release_hotkeys,
            rehearsal::start_rehearsal,
            rehearsal::end_rehearsal,
            session::log_console,
            transcription::cards::card_status,
            transcription::cards::open_driver_page,
            updater::check_for_update,
            updater::install_update,
        ])
        // The X ends voxxa, as Quit in the tray does. Else the hidden stage window keeps it running, and
        // it goes on moving slides with no window, and with a STOP in the tray that reaches nobody.
        .on_window_event(|window, event| {
            use tauri::{Manager, WindowEvent::CloseRequested};
            if window.label() == "main" && matches!(event, CloseRequested { .. }) {
                window.app_handle().exit(0);
            }
        })
        .setup(|app| {
            tray::create_tray(app)?;
            log::info!("voxxa started successfully");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running voxxa");
}
