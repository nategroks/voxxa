//! OpenSong driver (REST API on port 8082 by default).
//!
//! Spec: <https://opensong.org/development/api/>
//!
//! OpenSong's Automation API speaks XML responses to GET/POST endpoints. We
//! ignore the WebSocket subscription channel — we only need to write commands,
//! not stream state.
//!
//! Authentication: the key alone in the Basic header, when the user has set one in OpenSong →
//! Settings → General → System → Automation API. OpenSong looks at it only on a POST.
//!
//! The addresses and the key's form follow OpenSong's own code (`RESTResourcePresent`, `RESTSocket`,
//! 2.1.2 to 3.0.1); no real OpenSong has been tried.

use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{header::AUTHORIZATION, Client, RequestBuilder, Response};
use std::time::Duration;

use super::{Capabilities, CtlError, PresentationController, PresenterConfig, PresenterKind};

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 8082;
/// How long OpenSong has to answer `ask_status`, its XML included.
const STATUS_TIMEOUT: Duration = Duration::from_secs(2);

pub struct OpenSongDriver {
    base_url: Option<String>,
    api_key: Option<String>,
    client: Client,
}

impl OpenSongDriver {
    pub fn new() -> Self {
        Self {
            base_url: None,
            api_key: None,
            client: Client::builder()
                .timeout(Duration::from_secs(3))
                .connect_timeout(super::FAR_CONNECT)
                // OpenSong looks up "Authorization"; whether another case finds it is not known.
                .http1_title_case_headers()
                .build()
                .expect("reqwest client build"),
        }
    }

    fn base(&self) -> Result<&str, CtlError> {
        self.base_url.as_deref().ok_or(CtlError::NotConnected)
    }

    fn auth(&self, req: RequestBuilder) -> RequestBuilder {
        // Not `basic_auth`: OpenSong compares all of the decoded text with its key, and `user:key`
        // never matches.
        match &self.api_key {
            Some(k) if !k.is_empty() => {
                req.header(AUTHORIZATION, format!("Basic {}", STANDARD.encode(k)))
            }
            _ => req,
        }
    }

    /// Is OpenSong there, and is our key right? `connect` and the health check ask the same:
    /// `/presentation/status`, which changes nothing and is answered with XML. A POST, because OpenSong
    /// lets every GET through, also with a wrong key. The check also reads the reply (`answers`).
    async fn ask_status(&self, base: &str) -> Result<Response, CtlError> {
        let req = self.client.post(format!("{base}/presentation/status"));
        crate::net_stats::record_request();
        let res = self
            .auth(req.timeout(STATUS_TIMEOUT))
            .send()
            .await
            .map_err(|e| CtlError::Network(format!("could not reach OpenSong at {base}: {e}")))?;
        let status = res.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(CtlError::AuthRequired);
        }
        if !status.is_success() {
            return Err(CtlError::Other(format!(
                "OpenSong at {base} returned {status}"
            )));
        }
        Ok(res)
    }

    async fn post(&self, path: &str) -> Result<(), CtlError> {
        let url = format!("{}{}", self.base()?, path);
        crate::net_stats::record_request();
        let res = self
            .auth(self.client.post(&url))
            .send()
            .await
            .map_err(|e| super::failed(e, true))?;
        let status = res.status();
        // A done action says `OK`. 2.0 beta 2 answers `slide/next` with a slide's XML and moves nothing;
        // that text holds the song's words, so no error repeats it.
        let said = res.text().await.map_err(|e| super::failed(e, true))?;
        if status.is_success() && said.trim() == "OK" {
            return Ok(());
        }
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(CtlError::AuthRequired);
        }
        Err(CtlError::Other(format!("{path} → {status}")))
    }
}

#[async_trait]
impl PresentationController for OpenSongDriver {
    fn kind(&self) -> PresenterKind {
        PresenterKind::OpenSong
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities {
            can_blank: true,
            // Slide numbers span the whole set, not the selected song.
            can_goto_slide: false,
            can_query_state: false,
        }
    }

    fn is_connected(&self) -> bool {
        self.base_url.is_some()
    }

    async fn connect(&mut self, cfg: PresenterConfig) -> Result<(), CtlError> {
        let host = cfg.host.unwrap_or_else(|| DEFAULT_HOST.to_string());
        let port = cfg.port.unwrap_or(DEFAULT_PORT);
        let base = format!("http://{host}:{port}");
        self.api_key = cfg.password.clone();

        self.ask_status(&base).await?;
        log::info!("[OPENSONG] connected to {base}");
        self.base_url = Some(base);
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), CtlError> {
        self.base_url = None;
        self.api_key = None;
        Ok(())
    }

    /// This driver reads no slide, so the trait's own answer (`current_state`) is always no. Any web
    /// server on the port may say 200: only OpenSong's own XML (`<response …>`) is an answer.
    async fn answers(&self) -> bool {
        let Ok(base) = self.base() else { return false };
        match self.ask_status(base).await {
            Ok(res) => (res.text().await).is_ok_and(|body| body.contains("<response")),
            Err(_) => false,
        }
    }

    async fn next_slide(&self) -> Result<(), CtlError> {
        self.post("/presentation/slide/next").await?;
        log::info!("[OPENSONG] next");
        Ok(())
    }

    async fn prev_slide(&self) -> Result<(), CtlError> {
        self.post("/presentation/slide/previous").await?;
        log::info!("[OPENSONG] prev");
        Ok(())
    }

    async fn blank(&self) -> Result<(), CtlError> {
        // OpenSong's black is a toggle: sent to a black screen it brings the words back.
        let now = self.ask_status(self.base()?).await?.text().await;
        let now = now.map_err(|e| CtlError::Network(e.to_string()))?;
        if now.contains("mode=\"B\"") {
            return Ok(());
        }
        crate::position::manual::unless_stopped()?; // a STOP during that read
        self.post("/presentation/screen/black").await?;
        log::info!("[OPENSONG] blank");
        Ok(())
    }

    async fn unblank(&self) -> Result<(), CtlError> {
        self.post("/presentation/screen/normal").await?;
        log::info!("[OPENSONG] unblank");
        Ok(())
    }

    async fn goto_slide(&self, index: u32) -> Result<(), CtlError> {
        // Unused (can_goto_slide is false): 1-based and set-wide on OpenSong's API.
        let one_based = index.saturating_add(1);
        let path = format!("/presentation/slide/{one_based}");
        self.post(&path).await?;
        log::info!("[OPENSONG] goto_slide {index} (1-based={one_based})");
        Ok(())
    }
}
