//! Presentation software drivers.
//!
//! Every concrete driver (keystroke fallback, ProPresenter REST, etc.) implements
//! the [`PresentationController`] trait. The rest of the app — VAD, alignment,
//! Tauri commands — only ever sees the trait, so swapping presenters at runtime
//! is a single `connect_presenter` call.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use crate::dispatch::Sent;
use crate::setsource::ShowSlides;

/// Where a stepping driver starts from, in setlist-global slides, for a Goto to
/// `slide` (global `target`) of `song`; `None` while unknown: press nothing.
///
/// When songs open on a blank (WorshipTools Presenter), voxxa's setlist leaves the blanks out, so they are counted
/// here. A song the operator put live sits on its blank: with nothing sent yet,
/// voxxa starts from there and presses Right for the first lyrics. The step into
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

/// The ask when a goto driver has the next song not up and cannot open it: what the person does
/// there, and how voxxa goes on. It goes on by itself with ProPresenter, which reports the
/// presentation that has a slide up and not one that is only selected, so the click belongs to it.
/// A song opened by hand in FreeShow is a hand move: there the start button follows on.
pub fn open_song(kind: PresenterKind, title: &str) -> String {
    let app = kind.display_name().split(" (").next().unwrap_or_default();
    if kind == PresenterKind::FreeShow {
        return format!("In {app}, open “{title}”. Then press “Let voxxa change slides”.");
    }
    format!("In {app}, open “{title}” and click its first slide. Then I'll go on.")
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
    /// FreeShow: refuse an API that answers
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
    /// report ids and no name (FreeShow).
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
    /// A move was sent and the one read-back did not confirm it:
    /// where the app is is unknown, so `dispatch::drive` sets
    /// `position_uncertain`. The sentence is the driver's amber ask.
    Unverified(&'static str),
    /// The slide was moved in the app itself, so a conductor move sends nothing.
    Moved,
    Other(String),
}

/// The refusal of a conductor move over a move made in the app (`reason_code` 4).
pub const MOVED_MSG: &str = "the slide was moved in the presentation app, so voxxa left it there";
/// The refusal when the app's output could not be read first (`reason_code` 5).
pub const UNREAD_MSG: &str = "voxxa could not read the presentation app, so it moved nothing";
/// A request that got no reply in time; a refusal keeps its own text.
pub const TIMEOUT_MSG: &str = "no reply in time";

/// A request that failed, as a driver reports it: one with no reply in time says
/// [`TIMEOUT_MSG`], told apart from a refusal as the probe tells them ([`unanswered`]). A driver
/// whose connect has a limit of its own is always `local`: that limit means nothing was sent.
pub fn failed(e: reqwest::Error, local: bool) -> CtlError {
    match unanswered(&e, local) {
        PingError::Timeout => CtlError::Network(TIMEOUT_MSG.into()),
        _ => CtlError::Network(e.to_string()),
    }
}

impl CtlError {
    /// Did the request get no reply in time ([`failed`])? The app may have done it all the same.
    pub fn no_reply(&self) -> bool {
        matches!(self, Self::Network(e) if e == TIMEOUT_MSG)
    }
}

impl fmt::Display for CtlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Moved => write!(f, "{MOVED_MSG}"),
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

/// Why a command was refused, for the log and so for the help file: the window says what to do and
/// shows the reason in Advanced mode only. The search for the saved app asks every ten seconds
/// (simple.js, seek), and 500 lines are kept: a reason that repeats is written every ten minutes.
pub fn logged(e: impl fmt::Display) -> String {
    static LAST: Mutex<Option<(String, Instant)>> = Mutex::new(None);
    let why = e.to_string();
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let same = |(was, at): &(String, Instant)| *was == why && at.elapsed().as_secs() < 600;
    if !last.as_ref().is_some_and(same) {
        log::warn!("[REFUSED] {why}");
        *last = Some((why.clone(), Instant::now()));
    }
    why
}

/// Why one ask of the presenter probe got no answer, as the probe tells causes apart.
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
    /// The ask failed while a voxxa send was in flight, so it says nothing
    /// about the app: no loss, no hand move, and no count toward the two-timeouts rule.
    Skipped,
}

/// Where the app's output is: (the show's id, the slide's index inside it, cleared).
/// On a cleared output the slide is the one the record remembers (`last`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Here(pub String, pub u32, pub bool);

/// What an answered ask saw on the app's output.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Answer {
    /// A move made in the app itself: the latch, for the ask that reports it and the next.
    pub moved: bool,
    /// The check's failed read is answered by this clean one: `Sent`'s mark count it held.
    pub reread: Option<u32>,
}

/// The presenter probe's own line to the app: it asks whether the app answers without the
/// driver's lock, so a move in flight never delays the ask.
#[async_trait]
pub trait Pinger: Send + Sync {
    /// One ask: `Ok` for an answer in time, with what it saw on the output.
    async fn ping(&self) -> Result<Answer, PingError>;
    /// Is the app on this PC (a loopback host)? Only there can the process list tell a closed app
    /// from a moved one.
    fn local(&self) -> bool;
}

/// What voxxa last put on the output, as a driver with a readable output records it: one
/// record the probe, the backstop in the jump and the check before a conductor song change, blank
/// or unblank all compare a reading with. Generic over the driver's output type, so the drivers
/// that gain a readable output later reuse it. Its three states: no baseline yet (`out`
/// `None`, `cleared` false), a slide (`out`), and cleared (`cleared`; `out` is not compared).
#[derive(Debug, Default)]
pub struct Baseline<T> {
    out: Option<T>,
    cleared: bool,
    /// The last slide any reading stored or saw: a re-arm on a cleared output anchors
    /// on it. A cleared reading and a failed read leave it; only `connect`'s reset clears it.
    last: Option<T>,
    /// The hand-move latch: how many more clean probe asks answer "moved" (two from a catch).
    moved: u8,
    /// The send generation: every voxxa send bumps it.
    gen: u64,
    /// How many voxxa sends are in flight.
    busy: usize,
    /// The check's read failed, with `Sent`'s mark count once `after_send` stored it.
    unread: Option<u32>,
    /// The last read-back did not confirm: the check refuses until an `adopt`.
    lost: bool,
    /// `out` is a move that the app accepted and no reading has shown yet ([`Baseline::expect`]).
    due: bool,
}

/// A voxxa send in flight on a record ([`Baseline::sending`]): dropping it ends the send, so one
/// that fails with `?` cannot leave the record busy.
pub struct Sending<T>(Arc<Mutex<Baseline<T>>>);

impl<T> Drop for Sending<T> {
    fn drop(&mut self) {
        self.0.lock().unwrap().busy -= 1;
    }
}

impl<T> Baseline<T> {
    /// Hold for a whole voxxa send and its read-back: probe asks that overlap it are discarded.
    pub fn sending(record: &Arc<Mutex<Baseline<T>>>) -> Sending<T> {
        let mut b = record.lock().unwrap();
        (b.gen, b.busy) = (b.gen.wrapping_add(1), b.busy + 1);
        Sending(record.clone())
    }
}

impl<T: PartialEq + Clone> Baseline<T> {
    /// Is `read` (a slide, or `None` for a cleared output) a hand move? Never with no baseline
    /// yet; a cleared output unless the record is cleared; a slide over a cleared record, or any
    /// slide but `out` (another index, layout or show).
    pub fn differs(&self, read: &Option<T>) -> bool {
        match read {
            _ if self.out.is_none() && !self.cleared => false,
            None => !self.cleared,
            Some(o) => self.cleared || self.out.as_ref() != Some(o),
        }
    }
    /// Store `read` as the baseline: a slide, or the cleared state. A slide is also `last`.
    pub fn store(&mut self, read: Option<T>) {
        self.last = read.clone().or(self.last.take());
        (self.cleared, self.out, self.due) = (read.is_none(), read, false);
    }
    /// voxxa's own confirmed move: the new baseline, with the latch, `unread` and `lost` cleared.
    pub fn adopt(&mut self, read: Option<T>) {
        self.store(read);
        (self.moved, self.unread, self.lost) = (0, None, false);
    }
    /// A move that the app accepted, and then gave no answer to the reads after it:
    /// the new baseline, but the app may still be putting it up. So the probe's first
    /// reading that differs only asks again, and voxxa's own next move over one waits.
    pub fn expect(&mut self, out: T) {
        self.adopt(Some(out));
        self.due = true;
    }
    /// Set the latch when `read` differs, for this ask and the next (not while a move is due); is it
    /// set? A slide read is `last` too (one only `blank`'s read saw).
    pub fn catch(&mut self, read: &Option<T>) -> bool {
        self.last = read.clone().or(self.last.take());
        if self.differs(read) && !self.due {
            self.moved = 2;
        }
        self.moved > 0
    }
    /// What voxxa's own move reads before it goes: a hand move is `Moved`. While a move is due, a
    /// reading that differs refuses this one as a failed read does; the probe's next ones decide.
    pub fn check_read(&mut self, read: &Option<T>) -> Result<(), CtlError> {
        if self.due && self.differs(read) {
            self.unread = Some(0);
            return Err(CtlError::Other(UNREAD_MSG.into()));
        }
        match self.catch(read) {
            true => Err(CtlError::Moved),
            false => Ok(()),
        }
    }
    /// What the check before a move decides from its read: a reading that differs, or a move
    /// already latched, is `Moved`. A read that failed cannot rule a hand move out, so it fails
    /// closed, whatever the latch says: `unread` is set for the probe's next
    /// clean read, and the refusal is [`UNREAD_MSG`] (`reason_code` 5). While `lost`
    /// every move is refused the same way, with no `unread`: no clean read lifts that hold.
    pub fn check(&mut self, read: Result<Option<T>, CtlError>) -> Result<(), CtlError> {
        match &read {
            Ok(read) => self.check_read(read)?,
            // Placeholder until `mark` stores the count; with no mark ever, no hold to lift.
            Err(_) if !self.lost => self.unread = Some(0),
            _ => {}
        }
        match read.is_ok() && !self.lost {
            true => Ok(()),
            false => Err(CtlError::Other(UNREAD_MSG.into())),
        }
    }
    /// A read-back that did not confirm (a jump's mismatch or no reply, a selection's `Ok(false)`
    /// after it sent): no baseline yet, so a hand move could not be told; `lost` makes the check
    /// refuse until voxxa's own confirmed move or a re-arm adopts.
    pub fn unconfirmed(&mut self) {
        (self.out, self.cleared, self.unread, self.lost) = (None, false, None, true);
    }
    /// A move request that got no reply in time: the app may apply it once its stall
    /// ends, so no baseline is kept for it to differ from, and the probe's next clean reading is
    /// stored without comparing. Unlike `unconfirmed`, no hold: that ask decides.
    /// The latch stays, for a move already seen.
    pub fn forget(&mut self) {
        (self.out, self.cleared) = (None, false);
    }
    /// A session starts: the probe watched nothing while none ran, so a reading from
    /// before says nothing. No baseline and no latch. `unread` stays for the next clean read to
    /// answer, and `lost` until a person's move or a re-arm adopts, as before. A start `anchored`
    /// on the app's slide (the hand-back) keeps that baseline and drops only the latch.
    pub fn restart(&mut self, anchored: bool) {
        if !anchored {
            (self.out, self.cleared) = (None, false);
        }
        self.moved = 0;
    }
    /// Store `Sent`'s mark count where the check's failed read set `unread`; a refusal
    /// while `lost` set none, so it stores nothing.
    pub fn mark(&mut self, sent: &Sent) {
        if let Some(count) = self.unread.as_mut() {
            *count = sent.marks;
        }
    }
    /// The re-arm's read: one voxxa send (probe asks that overlap it are discarded),
    /// `read` awaited with no lock held, then adopted (the latch and `unread` cleared). The slide on
    /// the output with `false`, or on a cleared output `last` with `true`; `None` when cleared with
    /// no slide stored since connect. A failed read adopts nothing.
    pub async fn anchor(
        record: &Arc<Mutex<Baseline<T>>>,
        read: impl std::future::Future<Output = Result<Option<T>, CtlError>>,
    ) -> Result<Option<(T, bool)>, CtlError> {
        let _sending = Self::sending(record);
        let read = read.await?;
        let mut b = record.lock().unwrap();
        b.adopt(read);
        Ok((b.out.clone().map(|o| (o, false))).or_else(|| b.last.clone().map(|l| (l, true))))
    }
    /// The probe's ticket: `None` while a voxxa send is in flight, else the send generation.
    pub fn ticket(&self) -> Option<u64> {
        (self.busy == 0).then_some(self.gen)
    }
    /// One probe ask's whole result, taken with `ticket`. An ask a voxxa send overlapped (a ticket
    /// that is `None`, or a generation that moved, which also covers a send still in flight: every
    /// send bumps it as it starts) is discarded: a reading
    /// answers "not moved", a failure is `Skipped`. A clean reading becomes the
    /// baseline (without `adopt`'s clearing step) and answers whether the latch is set; then the
    /// latch counts down. A clean failure goes to the probe as it came. The first reading that
    /// differs from a move that is due says nothing yet: "not moved", and the next one counts.
    pub fn seen(
        &mut self,
        ticket: Option<u64>,
        ask: Result<Option<T>, PingError>,
    ) -> Result<Answer, PingError> {
        if ticket != Some(self.gen) {
            return ask.map(|_| Answer::default()).or(Err(PingError::Skipped));
        }
        let read = ask?;
        if self.due && self.differs(&read) {
            self.due = false;
            return Ok(Answer::default());
        }
        let moved = self.catch(&read);
        self.store(read);
        self.moved = self.moved.saturating_sub(1);
        // It also answers the check's failed read, once.
        let reread = self.unread.take();
        Ok(Answer { moved, reread })
    }
}

/// An HTTP driver's probe line: its prebuilt ask (URL, header, body, timeout), sent again on each
/// ping on the probe's own client, its record, and the driver's parser, which reduces the reply to
/// the output's ids and index before anything keeps it.
pub struct HttpPinger<T> {
    pub ask: reqwest::Request,
    pub record: Arc<Mutex<Baseline<T>>>,
    pub read: fn(&Value) -> Option<T>,
}

/// On this PC a connect that takes longer than this finds no listener: a listening port accepts at
/// once, even while the app hangs, but Windows reports a closed one only after its SYN retries,
/// about 2 s, past the ask's whole timeout.
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(250);

/// The connect's own limit in the drivers that may talk to another computer: under the 3 s of their
/// whole request, so an app that is not there is told apart from one that answers late.
const FAR_CONNECT: std::time::Duration = std::time::Duration::from_secs(2);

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

/// The ask's reply body as JSON (`Null` when it has none), or why it got none.
async fn reply(res: reqwest::Result<reqwest::Response>, local: bool) -> Result<Value, PingError> {
    let res = res.map_err(|e| unanswered(&e, local))?;
    match res.status().as_u16() {
        200 | 204 => {}
        401 => return Err(PingError::Auth),
        _ => return Err(PingError::Status),
    }
    let body = res.bytes().await.map_err(|e| unanswered(&e, local))?;
    Ok(serde_json::from_slice(&body).unwrap_or_default())
}

#[async_trait]
impl<T: PartialEq + Clone + Send + 'static> Pinger for HttpPinger<T> {
    /// Takes the record's ticket, asks, and hands the whole result to the record.
    async fn ping(&self) -> Result<Answer, PingError> {
        let ask = self.ask.try_clone().ok_or(PingError::Status)?;
        let ticket = self.record.lock().unwrap().ticket();
        crate::net_stats::record_request();
        let local = self.local();
        let asked = reply(probe_client(local).execute(ask).await, local).await;
        let read = asked.map(|reply| (self.read)(&reply));
        self.record.lock().unwrap().seen(ticket, read)
    }
    fn local(&self) -> bool {
        let host = self.ask.url().host_str().unwrap_or_default();
        let host = host.trim_start_matches('[').trim_end_matches(']');
        host.parse::<std::net::IpAddr>()
            .map_or(host == "localhost", |ip| ip.is_loopback())
    }
}

/// A driver's own client for an app on this PC: its connect capped as the probe's, so a
/// closed port reads as a refusal ([`failed`]), not as a request with no reply in time.
pub fn local_client() -> reqwest::Client {
    let client = reqwest::Client::builder().connect_timeout(CONNECT_TIMEOUT);
    client.build().expect("reqwest client build")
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
    /// (WorshipTools Presenter, T2 of the presenter test card; see [`step_from`]). Set by the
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
    /// Put `title`'s presentation on the output:
    /// `Ok(true)` only when the app confirms it by id; `Ok(false)` when the
    /// driver cannot, so `dispatch` asks the operator as before. `conductor`
    /// marks the conductor's song change, which checks the output first.
    async fn select_presentation(&self, _title: &str, _conductor: bool) -> Result<bool, CtlError> {
        Ok(false)
    }
    /// The check: a conductor's song change, blank or
    /// unblank reads the output first and sends nothing over a move made in
    /// the app (`Moved`), or when the read fails (`UNREAD_MSG`). An
    /// operator's call, and a driver with no readable output, pass at once.
    async fn refuse_if_moved(&self, _conductor: bool) -> Result<(), CtlError> {
        Ok(())
    }
    /// `Sent` as `after_send` left it after the check's refusal,
    /// so the record keeps the mark count the probe's clean read may lift.
    fn unread(&self, _sent: &Sent) {}
    /// A session starts: the probe watched nothing while none ran, so the record
    /// keeps no baseline and no latch from before (`position::spawn` calls this).
    fn new_session(&self, _anchored: bool) {}
    /// Read the output and adopt it into the record, for the re-arm's anchor. `None`
    /// for a driver that cannot read its slide (keys only): the re-arm changes nothing there.
    async fn anchor_here(&self) -> Result<Option<Here>, CtlError> {
        Ok(None)
    }
    async fn current_state(&self) -> Result<PresenterState, CtlError> {
        Err(CtlError::Unsupported("current_state"))
    }
    /// The app's list of shows read again, for one that was added or renamed since the
    /// connect; a driver that finds shows by such a list overrides this.
    async fn read_shows(&self) {}
    /// The show behind `title` as the app counts its slides: `Ok(None)`
    /// when the title names no one show, or the driver has no such reader.
    async fn show_slides(&self, _title: &str) -> Result<Option<ShowSlides>, CtlError> {
        Ok(None)
    }
    /// Does the app answer at all? The health check's probe: a
    /// cleared output is an answer, so a driver that can tell the two apart
    /// overrides this (FreeShow reads `get_output`, not the slide on it).
    async fn answers(&self) -> bool {
        self.current_state().await.is_ok()
    }
    /// The presenter probe's line: `None` for an app with nothing to ask (keys only) and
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
    /// and a silent Unsupported means the slide never moves.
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

    /// Their slide index is not inside the selected presentation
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
