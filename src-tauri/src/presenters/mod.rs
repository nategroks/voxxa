//! Presentation software drivers.
//!
//! Every concrete driver (keystroke fallback, ProPresenter REST, etc.) implements
//! the [`PresentationController`] trait. The rest of the app — VAD, alignment,
//! Tauri commands — only ever sees the trait, so swapping presenters at runtime
//! is a single `connect_presenter` call.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::Arc;

use crate::dispatch::Sent;
use crate::setsource::ShowSlides;

/// Where a stepping driver starts from, in setlist-global slides, for a Goto to
/// `slide` (global `target`) of `song`; `None` while unknown: press nothing.
///
/// When songs open on a blank (WorshipTools Presenter, #183, ADR-019 amendment
/// of 2026-11-24), Voxxa's setlist leaves the blanks out, so they are counted
/// here. A song the operator put live sits on its blank: with nothing sent yet,
/// Voxxa starts from there and presses Right for the first lyrics. The step into
/// the next song passes its blank: one more Right. Any other song change (back,
/// or past a song) can't be made with keys: nothing is pressed, the song's
/// blank is recorded and the operator is asked to put the song live.
pub fn step_from(
    p: &dyn PresentationController,
    sent: &mut Sent,
    (song, slide, target, title): (usize, u32, i64, &str),
) -> Result<Option<i64>, CtlError> {
    if !p.songs_open_on_blank() {
        return Ok(sent.global);
    }
    let blank = target - i64::from(slide) - 1;
    match (sent.global, sent.song) {
        (Some(g), Some(s)) if s == song => Ok(Some(g)),
        (Some(g), Some(s)) if s + 1 == song => Ok(Some(g - 1)),
        (Some(_), Some(_)) => {
            (sent.global, sent.song) = (Some(blank), Some(song));
            Err(CtlError::Other(format!(
                "Put \"{title}\" live in Presenter."
            )))
        }
        _ => Ok(Some(blank)),
    }
}

pub mod freeshow;
pub mod hotkeys;
pub mod keystroke;
pub mod openlp_v2;
pub mod opensong;
pub mod propresenter7_rest;
pub mod propresenter7_ws;

pub use freeshow::FreeShowDriver;
pub use keystroke::{KeystrokeDriver, KeystrokeProfile};
pub use openlp_v2::OpenLpV2Driver;
pub use opensong::OpenSongDriver;
pub use propresenter7_rest::ProPresenter7RestDriver;
pub use propresenter7_ws::ProPresenter7WsDriver;

/// Identifier for a driver implementation. Stable across releases — settings persist this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresenterKind {
    /// Universal arrow-key sender, optionally tuned per app.
    Keystroke,
    /// ProPresenter 7.9+ official HTTP REST API.
    ProPresenter7Rest,
    /// ProPresenter 7.0–7.8 WebSocket fallback (reverse-engineered protocol).
    ProPresenter7Ws,
    /// ProPresenter 6 WebSocket — same wire format as 7.x with protocol 600
    /// and integer slideIndex.
    ProPresenter6Ws,
    /// FreeShow JSON action protocol over HTTP (port 5506) or socket.io (port 5505).
    FreeShow,
    /// OpenLP v2 web API (REST on 4316, optional Basic Auth).
    OpenLpV2,
    /// OpenSong Automation API (REST on 8082, optional API key).
    OpenSong,
}

impl PresenterKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Keystroke => "Keystroke (any app)",
            Self::ProPresenter7Rest => "ProPresenter 7.9+ (REST API)",
            Self::ProPresenter7Ws => "ProPresenter 7.0–7.8 (WebSocket)",
            Self::ProPresenter6Ws => "ProPresenter 6 (WebSocket)",
            Self::FreeShow => "FreeShow",
            Self::OpenLpV2 => "OpenLP (Web Remote v2)",
            Self::OpenSong => "OpenSong (Automation API)",
        }
    }

    pub fn all() -> &'static [PresenterKind] {
        &[
            Self::Keystroke,
            Self::ProPresenter7Rest,
            Self::ProPresenter7Ws,
            Self::ProPresenter6Ws,
            Self::FreeShow,
            Self::OpenLpV2,
            Self::OpenSong,
        ]
    }
}

/// Configuration envelope passed to `connect`. Each driver picks the field(s) it needs.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PresenterConfig {
    /// Keystroke driver: which per-app key profile to use.
    pub keystroke_profile: Option<KeystrokeProfile>,
    /// HTTP drivers: hostname or IP. Defaults to `127.0.0.1`.
    pub host: Option<String>,
    /// HTTP drivers: TCP port. ProPresenter default `1025`.
    pub port: Option<u16>,
    /// Drivers that need a username (OpenLP Basic Auth).
    pub username: Option<String>,
    /// Drivers that need a password/token.
    pub password: Option<String>,
    /// FreeShow (ADR-032 Decision 9, FA-55 (a)): refuse an API that answers
    /// without a password. `None` is `true`; only an explicit `false` allows it.
    pub require_password: Option<bool>,
}

/// Static capabilities a driver advertises so the UI can hide buttons it cannot fulfill.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Capabilities {
    pub can_blank: bool,
    pub can_goto_slide: bool,
    pub can_query_state: bool,
}

impl Capabilities {
    pub const KEYSTROKE: Capabilities = Capabilities {
        can_blank: true,
        can_goto_slide: false,
        can_query_state: false,
    };

    pub const FULL: Capabilities = Capabilities {
        can_blank: true,
        can_goto_slide: true,
        can_query_state: true,
    };
}

/// Snapshot of what the receiving app is doing right now. Drivers without query support
/// return `None` for fields they can't observe.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PresenterState {
    pub slide_index: Option<u32>,
    pub presentation_name: Option<String>,
    /// The app's own id of the selected presentation, from drivers that
    /// report ids and no name (FreeShow, ADR-032 Decision 6).
    pub presentation_id: Option<String>,
    pub is_blank: Option<bool>,
}

#[derive(Debug)]
pub enum CtlError {
    NotConnected,
    Unsupported(&'static str),
    Network(String),
    /// The receiving machine has the app open but Network/Remote is disabled.
    RemoteDisabled,
    AuthRequired,
    /// A move was sent and the one read-back did not confirm it (ADR-032
    /// Decision 7): where the app is is unknown, so `dispatch::drive` sets
    /// `position_uncertain`. The sentence is the driver's amber ask.
    Unverified(&'static str),
    Other(String),
}

impl fmt::Display for CtlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConnected => write!(f, "presenter not connected"),
            Self::Unsupported(op) => write!(f, "operation not supported by this driver: {op}"),
            Self::Network(e) => write!(f, "network error: {e}"),
            Self::RemoteDisabled => write!(
                f,
                "remote/network control is disabled in the presentation app"
            ),
            Self::AuthRequired => write!(f, "authentication required"),
            Self::Unverified(ask) => write!(f, "{ask}"),
            Self::Other(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for CtlError {}

/// Why one ask of the presenter probe (T-03) got no answer, as the probe tells causes apart (FD-42).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PingError {
    /// Nothing listens there: the connection was refused.
    Refused,
    /// No reply within the ask's timeout (or the connection dropped unanswered).
    Timeout,
    /// A 401: the app refused the API password.
    Auth,
    /// A status other than 200, 204 or 401.
    Status,
}

/// The presenter probe's own line to the app (T-03): it asks whether the app answers without the
/// driver's lock, so a move in flight never delays the ask.
#[async_trait]
pub trait Pinger: Send + Sync {
    /// One ask: `Ok` for an answer in time.
    async fn ping(&self) -> Result<(), PingError>;
    /// Is the app on this PC (a loopback host)? Only there can the process list tell a closed app
    /// from a moved one.
    fn local(&self) -> bool;
}

/// An HTTP driver's probe line: its prebuilt ask (URL, header, body, timeout), sent again on each
/// ping on the probe's own client. Only the status is read; the reply body never is.
pub struct HttpPinger {
    pub ask: reqwest::Request,
}

/// On this PC a connect that takes longer than this finds no listener: a listening port accepts at
/// once, even while the app hangs, but Windows reports a closed one only after its SYN retries,
/// about 2 s, past the ask's whole timeout (2,010 ms measured on the booth PC, 2026-12-07).
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(250);

/// The probe's own clients. On this PC: a new connection for every ask, so each ask tests the
/// port, with the connect capped at [`CONNECT_TIMEOUT`]. On another computer a handshake can take
/// longer, so the ask's own 750 ms covers the connect, and a kept connection spares each ask one.
fn probe_client(local: bool) -> &'static reqwest::Client {
    static HERE: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    static THERE: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    if !local {
        return THERE.get_or_init(reqwest::Client::new);
    }
    HERE.get_or_init(|| {
        let client = reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT);
        let client = client.pool_max_idle_per_host(0);
        client.build().expect("reqwest client build")
    })
}

#[async_trait]
impl Pinger for HttpPinger {
    async fn ping(&self) -> Result<(), PingError> {
        let ask = self.ask.try_clone().ok_or(PingError::Status)?;
        crate::net_stats::record_request();
        let local = self.local();
        let answer = probe_client(local).execute(ask).await;
        let status = answer.map_err(|e| unanswered(&e, local))?.status();
        match status.as_u16() {
            200 | 204 => Ok(()),
            401 => Err(PingError::Auth),
            _ => Err(PingError::Status),
        }
    }
    fn local(&self) -> bool {
        let host = self.ask.url().host_str().unwrap_or_default();
        let host = host.trim_start_matches('[').trim_end_matches(']');
        host.parse::<std::net::IpAddr>()
            .map_or(host == "localhost", |ip| ip.is_loopback())
    }
}

/// An ask that got no status: refused (nothing listens there; on this PC also a connect that timed
/// out, see [`CONNECT_TIMEOUT`]), else no reply in time (on another computer, a connect too).
fn unanswered(e: &reqwest::Error, local: bool) -> PingError {
    if e.is_connect() && (local || !e.is_timeout()) {
        PingError::Refused
    } else {
        PingError::Timeout
    }
}

#[async_trait]
pub trait PresentationController: Send + Sync {
    fn kind(&self) -> PresenterKind;
    fn capabilities(&self) -> Capabilities;
    fn is_connected(&self) -> bool;
    /// Every song in the app opens on a blank slide, and the next key on a
    /// song's last slide goes to the next service item: the next song's blank
    /// (WorshipTools Presenter, T2, #183; see [`step_from`]). Set by the
    /// keystroke profile.
    fn songs_open_on_blank(&self) -> bool {
        false
    }

    async fn connect(&mut self, cfg: PresenterConfig) -> Result<(), CtlError>;
    async fn disconnect(&mut self) -> Result<(), CtlError>;

    async fn next_slide(&self) -> Result<(), CtlError>;
    async fn prev_slide(&self) -> Result<(), CtlError>;

    async fn blank(&self) -> Result<(), CtlError> {
        Err(CtlError::Unsupported("blank"))
    }
    async fn unblank(&self) -> Result<(), CtlError> {
        Err(CtlError::Unsupported("unblank"))
    }
    async fn goto_slide(&self, _index: u32) -> Result<(), CtlError> {
        Err(CtlError::Unsupported("goto_slide"))
    }
    /// Put `title`'s presentation on the output (ADR-032 Decision 5):
    /// `Ok(true)` only when the app confirms it by id; `Ok(false)` when the
    /// driver cannot, so `dispatch` asks the operator as before.
    async fn select_presentation(&self, _title: &str) -> Result<bool, CtlError> {
        Ok(false)
    }
    async fn current_state(&self) -> Result<PresenterState, CtlError> {
        Err(CtlError::Unsupported("current_state"))
    }
    /// The show behind `title` as the app counts its slides (ADR-038): `Ok(None)`
    /// when the title names no one show, or the driver has no such reader.
    async fn show_slides(&self, _title: &str) -> Result<Option<ShowSlides>, CtlError> {
        Ok(None)
    }
    /// Does the app answer at all? The health check's probe (ADR-034 § 4): a
    /// cleared output is an answer, so a driver that can tell the two apart
    /// overrides this (FreeShow reads `get_output`, not the slide on it).
    async fn answers(&self) -> bool {
        self.current_state().await.is_ok()
    }
    /// The presenter probe's line (T-03): `None` for an app with nothing to ask (keys only) and
    /// for an unconnected driver.
    fn pinger(&self) -> Option<Arc<dyn Pinger>> {
        None
    }
}

/// Build a fresh, disconnected driver of the requested kind.
pub fn make_controller(kind: PresenterKind) -> Box<dyn PresentationController> {
    match kind {
        PresenterKind::Keystroke => Box::new(KeystrokeDriver::new()),
        PresenterKind::ProPresenter7Rest => Box::new(ProPresenter7RestDriver::new()),
        PresenterKind::ProPresenter7Ws => Box::new(ProPresenter7WsDriver::new()),
        PresenterKind::ProPresenter6Ws => Box::new(ProPresenter7WsDriver::new_pro6()),
        PresenterKind::FreeShow => Box::new(FreeShowDriver::new()),
        PresenterKind::OpenLpV2 => Box::new(OpenLpV2Driver::new()),
        PresenterKind::OpenSong => Box::new(OpenSongDriver::new()),
    }
}

#[cfg(test)]
mod contract_tests {
    use super::*;

    /// Drivers that advertise a capability must not return
    /// `CtlError::Unsupported` from the corresponding method. A mismatch is a
    /// real bug — the dispatcher uses capabilities to choose execution paths
    /// and a silent Unsupported means the slide never moves. Caught the OpenLP
    /// can_goto_slide=true / goto_slide-unimplemented mismatch the punchlist
    /// review surfaced.
    #[tokio::test]
    async fn capabilities_match_implementations() {
        for &kind in PresenterKind::all() {
            let driver = make_controller(kind);
            let caps = driver.capabilities();

            // Probe each method. Drivers fail with NotConnected (they haven't
            // had `connect` called) — that's expected and OK. The bug we're
            // catching is an *unconditional* Unsupported.
            if caps.can_goto_slide {
                let r = driver.goto_slide(0).await;
                assert!(
                    !matches!(r, Err(CtlError::Unsupported(_))),
                    "{kind:?} advertises can_goto_slide but goto_slide is Unsupported"
                );
            }
            if caps.can_blank {
                let r = driver.blank().await;
                assert!(
                    !matches!(r, Err(CtlError::Unsupported(_))),
                    "{kind:?} advertises can_blank but blank is Unsupported"
                );
            }
            if caps.can_query_state {
                let r = driver.current_state().await;
                assert!(
                    !matches!(r, Err(CtlError::Unsupported(_))),
                    "{kind:?} advertises can_query_state but current_state is Unsupported"
                );
            }
        }
    }

    /// PT2-05: their slide index is not inside the selected presentation
    /// (ProPresenter WS: a playlist item; OpenSong: the whole set), so they step.
    #[test]
    fn drivers_whose_index_spans_more_than_one_song_do_not_goto() {
        use PresenterKind::*;
        for kind in [ProPresenter7Ws, ProPresenter6Ws, OpenSong] {
            assert!(
                !make_controller(kind).capabilities().can_goto_slide,
                "{kind:?}"
            );
        }
    }
}
