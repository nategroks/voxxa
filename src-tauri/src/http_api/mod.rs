//! Local HTTP API for hardware integrations.
//!
//! Off by default; the operator opts in via Settings → Integrations and picks
//! a port (default 7575). Bound to 127.0.0.1 only — there is no use case for
//! letting Voxxa be commanded from another machine over the LAN, and binding
//! to 0.0.0.0 would be a footgun. Every route needs the bearer token (Voxxa
//! generates one when the operator leaves it blank) and refuses browser
//! requests: any Origin header, or a Host other than 127.0.0.1/localhost on
//! this port (DNS rebinding).
//!
//! Stream Deck plugins, Loupedeck profiles, foot pedals, MIDI controllers,
//! and arbitrary shell scripts are the use cases.

use crate::dispatch::Sent;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

/// Shared with route handlers. Holds a `tauri::AppHandle` so handlers can
/// invoke commands the same way the JS frontend would, plus the bearer token
/// for write-protection.
#[derive(Clone)]
struct ApiContext {
    app: tauri::AppHandle,
    token: String,
    port: u16,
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
        let ctx = ApiContext {
            app,
            token: token.clone(),
            port,
        };
        let router = Router::new()
            .route("/api/v1/state", get(get_state))
            .route("/api/v1/next", post(post_next))
            .route("/api/v1/prev", post(post_prev))
            .route("/api/v1/blank", post(post_blank))
            .route("/api/v1/pause", post(|s: Ctx, h| follow(s, h, 1)))
            .route("/api/v1/resume", post(|s: Ctx, h| follow(s, h, 2)))
            .route("/api/v1/panic", post(|s: Ctx, h| follow(s, h, 3)))
            .route("/api/v1/listen/start", post(post_listen_start))
            .route("/api/v1/listen/stop", post(post_listen_stop))
            .with_state(ctx);

        // 127.0.0.1 only — never bind to all interfaces.
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let listener = TcpListener::bind(addr)
            .await
            .map_err(|e| format!("bind {port}: {e}"))?;
        log::info!("[HTTP-API] listening on http://{addr}");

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

/// `GET /api/v1/state` (ADR-034 § 1): numbers and codes only, no text field.
/// `following` 0 following, 1 holding, 2 stopped; `song` and `slide` the
/// conductor's song and setlist-global slide, -1 with no setlist or song;
/// `position_uncertain` 0 or 1; `health` 0 before any check, then 1 green,
/// 2 amber, 3 red from the last one (ADR-034 § 4); `t` milliseconds since the epoch.
pub fn state_json(sent: &Sent, at: (Option<usize>, Option<usize>), health: u8, t: u64) -> Value {
    let n = |v: Option<usize>| v.map_or(-1, |v| v as i64);
    let (following, uncertain) = (sent.following(), sent.position_uncertain());
    json!({ "following": following, "song": n(at.0), "slide": n(at.1),
        "position_uncertain": u8::from(uncertain), "health": health, "t": t })
}

type Reply = Result<StatusCode, (StatusCode, Json<ApiError>)>;
type Ctx = State<ApiContext>;

#[derive(Serialize)]
struct ApiError {
    error: String,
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

fn check_token(ctx: &ApiContext, headers: &HeaderMap) -> Result<(), (StatusCode, Json<ApiError>)> {
    authorize(headers, ctx.port, &ctx.token).map_err(|status| {
        let error = match status {
            StatusCode::FORBIDDEN => "browser requests are not accepted",
            _ => "invalid or missing bearer token",
        };
        (
            status,
            Json(ApiError {
                error: error.into(),
            }),
        )
    })
}

async fn get_state(
    State(ctx): State<ApiContext>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<ApiError>)> {
    check_token(&ctx, &headers)?;
    use tauri::Manager;
    let app_state = ctx.app.state::<crate::AppState>();
    let (song, slide) = match &*app_state.conductor.lock().await {
        Some(c) => (c.current_song(), Some(c.current_index())),
        None => (None, None),
    };
    let sent = *app_state.sent.lock().await;
    let (health, t) = (app_state.readiness.health(), crate::commands::now_ms());
    Ok(Json(state_json(&sent, (song, song.and(slide)), health, t)))
}

/// HOLD (`/pause`), Resume (`/resume`) and STOP FOLLOWING (`/panic`): the
/// flags only, never the listening session (ADR-034 § 1).
async fn follow(State(ctx): State<ApiContext>, headers: HeaderMap, op: u8) -> Reply {
    check_token(&ctx, &headers)?;
    crate::commands::set_following(&ctx.app, op, 1).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn post_next(
    State(ctx): State<ApiContext>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    check_token(&ctx, &headers)?;
    use tauri::Manager;
    let app_state = ctx.app.state::<crate::AppState>();
    // Route through the conductor so its slide counter stays in sync with the
    // presenter — same path the Tauri next_slide_manual command takes. A
    // direct presenter.next_slide() here would desync the conductor (Stream
    // Deck advances → conductor still thinks we're on the old slide → next
    // lyric Goto sends the wrong delta).
    crate::commands::manual_step(&app_state, &ctx.app, 1)
        .await
        .map_err(api_err)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn post_prev(
    State(ctx): State<ApiContext>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    check_token(&ctx, &headers)?;
    use tauri::Manager;
    let app_state = ctx.app.state::<crate::AppState>();
    crate::commands::manual_step(&app_state, &ctx.app, -1)
        .await
        .map_err(api_err)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn post_blank(
    State(ctx): State<ApiContext>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    check_token(&ctx, &headers)?;
    crate::commands::blank_output(&ctx.app)
        .await
        .map_err(api_err)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn post_listen_start(
    State(ctx): State<ApiContext>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    check_token(&ctx, &headers)?;
    use tauri::Manager;
    let app_state = ctx.app.state::<crate::AppState>();
    crate::commands::start_listening_with_state(&app_state, &ctx.app)
        .await
        .map_err(api_err)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn post_listen_stop(
    State(ctx): State<ApiContext>,
    headers: HeaderMap,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    check_token(&ctx, &headers)?;
    use tauri::Manager;
    let app_state = ctx.app.state::<crate::AppState>();
    crate::commands::stop_session(&app_state).await;
    Ok(StatusCode::NO_CONTENT)
}

fn api_err<E: std::fmt::Display>(e: E) -> (StatusCode, Json<ApiError>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ApiError {
            error: e.to_string(),
        }),
    )
}

/// AppState extension: shared handle to the running server. Wrapped in Mutex
/// because the start command toggles it.
pub type SharedHttpApi = Arc<Mutex<HttpApiServer>>;
