//! Local HTTP API for hardware integrations.
//!
//! Off by default; the operator opts in via Settings → Integrations and picks
//! a port (default 7575). Bound to 127.0.0.1 only — there is no use case for
//! letting voxxa be commanded from another machine over the LAN, and binding
//! to 0.0.0.0 would be a footgun. Every route needs the bearer token (voxxa
//! generates one when the operator leaves it blank) and refuses browser
//! requests: any Origin header, or a Host other than 127.0.0.1/localhost on
//! this port (DNS rebinding).
//!
//! Stream Deck plugins, Loupedeck profiles, foot pedals, MIDI controllers,
//! and arbitrary shell scripts are the use cases.

use crate::dispatch::Sent;
use crate::gate::http::{http_start, reply, Act, Api, Booth};
use crate::gate::{Following, Gate};
use crate::position::start::Press;
use crate::{flags::Flag, AppState};
use axum::http::{HeaderMap, StatusCode};
use serde_json::{json, Value};
use std::net::Ipv4Addr;
use std::sync::Arc;
use tauri::{Emitter, Listener, Manager};
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

/// The app behind the gate's routes: `/state` from the conductor and `Sent`; Next,
/// Previous and Blank through `manual_step` and `blank_output` (source 1, a hand move), where
/// the conductor keeps its slide count in step with the app's; the start through the gate.
impl Api for tauri::AppHandle {
    async fn snapshot(&self) -> Value {
        let s = self.state::<AppState>();
        let (song, slide) = match &*s.conductor.lock().await {
            Some(c) => (c.current_song(), Some(c.current_index())),
            None => (None, None),
        };
        let sent = *s.sent.lock().await;
        let (health, t) = (s.readiness.health(), crate::commands::now_ms());
        state_json(&sent, (song, song.and(slide)), health, t)
    }
    async fn act(&self, a: Act) -> (StatusCode, Option<String>) {
        let s = self.state::<AppState>();
        let moved = match a {
            Act::Step(delta) => crate::commands::manual_step(&s, self, delta, 1).await,
            Act::Blank => crate::commands::blank_output(self, 1).await,
            Act::Listen => return reply(http_start(Arc::new(self.clone())).await),
        };
        match moved {
            Ok(()) => (StatusCode::NO_CONTENT, None),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Some(e)),
        }
    }
}

/// The app's side of the Companion start: the gate on `readiness::Shared`, the window's check
/// through `gate-check` and `gate-verdict`, the flags through the one `flag` event.
impl Booth for tauri::AppHandle {
    fn gate(&self) -> &Gate {
        &self.state::<AppState>().inner().readiness.gate
    }
    async fn following(&self) -> Following {
        crate::gate::following(&self.state::<AppState>()).await
    }
    async fn press(&self) -> Press {
        let state = self.state::<AppState>();
        Press::now(&state.sent, &state.sessions).await
    }
    async fn start(&self, at: Press) -> Result<(), String> {
        crate::commands::start_listening_with_state(&self.state::<AppState>(), self, at).await
    }
    fn ask(&self, ticket: u64) {
        static ANSWERS: std::sync::Once = std::sync::Once::new();
        ANSWERS.call_once(|| {
            let app = self.clone();
            self.listen_any("gate-verdict", move |e| {
                if let Ok(a) = serde_json::from_str(e.payload()) {
                    app.state::<AppState>().readiness.gate.answer(a);
                }
            });
        });
        // Shown, never focused: a keystroke app in front keeps the keyboard.
        if let Some(w) = self.get_webview_window("main") {
            let _ = (w.show(), w.unminimize());
        }
        let _ = self.emit("gate-check", json!({ "ticket": ticket }));
    }
    fn flag(&self, flag: Flag) {
        crate::position::emit(self, &flag);
    }
}

pub struct HttpApiServer {
    /// `None` when the server isn't running.
    handle: Option<JoinHandle<()>>,
    port: u16,
}

impl HttpApiServer {
    pub fn new() -> Self {
        Self {
            handle: None,
            port: 0,
        }
    }

    pub fn is_running(&self) -> bool {
        self.handle.is_some()
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Bind and start the API; returns the bearer token in force. Errors if
    /// it's already running, the token is too short or the port is taken.
    pub async fn start(
        &mut self,
        app: tauri::AppHandle,
        port: u16,
        token: Option<String>,
    ) -> Result<String, String> {
        if self.handle.is_some() {
            return Err("HTTP API already running".into());
        }
        let token = resolve_token(token)?;
        // The four actions and `/state`: the gate's router over the app.
        let (api, key) = (app, token.clone());
        let router = crate::gate::http::router(crate::gate::http::Ctx {
            api,
            token: key,
            port,
        });

        let listener = bind_local(port).map_err(|e| format!("bind {port}: {e}"))?;
        log::info!("[HTTP-API] listening on http://127.0.0.1:{port}");

        let server = axum::serve(listener, router);
        let handle = tokio::spawn(async move {
            if let Err(e) = server.await {
                log::error!("[HTTP-API] server error: {e}");
            }
        });
        self.handle = Some(handle);
        self.port = port;
        Ok(token)
    }

    pub fn stop(&mut self) {
        if let Some(h) = self.handle.take() {
            h.abort();
            log::info!("[HTTP-API] stopped");
        }
        self.port = 0;
    }
}

/// The API's socket. 127.0.0.1 only — never bind to all interfaces. No program that voxxa starts gets it, as it would
/// on Windows from tokio's own `bind`: the listener on the graphics card lives for hours and would keep the port.
pub fn bind_local(port: u16) -> std::io::Result<TcpListener> {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    listener.set_nonblocking(true)?;
    TcpListener::from_std(listener)
}

/// `GET /api/v1/state`: numbers and codes only, no text field.
/// `following` 0 following, 1 holding, 2 stopped; `song` and `slide` the
/// conductor's song and setlist-global slide, -1 with no setlist or song;
/// `position_uncertain` 0 or 1; `health` 0 before any check, then 1 green,
/// 2 amber, 3 red from the last one; `t` milliseconds since the epoch.
pub fn state_json(sent: &Sent, at: (Option<usize>, Option<usize>), health: u8, t: u64) -> Value {
    let n = |v: Option<usize>| v.map_or(-1, |v| v as i64);
    let (following, uncertain) = (sent.following(), sent.position_uncertain());
    json!({ "following": following, "song": n(at.0), "slide": n(at.1),
        "position_uncertain": u8::from(uncertain), "health": health, "t": t })
}

/// The operator's token, or a fresh random 32-hex-digit one when blank.
pub fn resolve_token(token: Option<String>) -> Result<String, String> {
    match token
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
    {
        Some(t) if t.len() < 16 => Err("the API token must be at least 16 characters".into()),
        Some(t) => Ok(t),
        None => {
            let mut bytes = [0u8; 16];
            getrandom::fill(&mut bytes).map_err(|e| format!("no randomness for a token: {e}"))?;
            Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
        }
    }
}

/// Every route's guard. 403 for any browser-originated request (an Origin
/// header, or a Host that is not this loopback port: CSRF and DNS rebinding);
/// 401 unless `Authorization: Bearer <token>` matches (scheme in any case,
/// token compared in constant time).
pub fn authorize(headers: &HeaderMap, port: u16, token: &str) -> Result<(), StatusCode> {
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let host = header("host").unwrap_or("").to_ascii_lowercase();
    let local = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    if headers.contains_key("origin") || !local.contains(&host) {
        return Err(StatusCode::FORBIDDEN);
    }
    let given = header("authorization")
        .and_then(|v| v.trim().split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, t)| t.trim().as_bytes())
        .unwrap_or_default();
    let same = given.len() == token.len()
        && given
            .iter()
            .zip(token.as_bytes())
            .fold(0, |d, (a, b)| d | (a ^ b))
            == 0;
    if same {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

/// AppState extension: shared handle to the running server. Wrapped in Mutex
/// because the start command toggles it.
pub type SharedHttpApi = Arc<Mutex<HttpApiServer>>;
