//! FreeShow driver v2 (ADR-032): the REST transport, port 5506 by default
//! (the same Express app answers on 5505, `src/electron/utils/api.ts:39-48`).
//!
//! Facts read in FreeShow 1.6.7 (tag `v1.6.7`, commit 436d4b6; paths under
//! `src/`, `actions/` = `frontend/components/actions/`), verified on the
//! booth PC on 2026-12-01:
//! - every action's fields sit at the top level of the JSON body
//!   (`electron/utils/api.ts:141`, `:151`); a `data` key is never read;
//! - `index` is 1-based on the wire (`actions/api.ts:451-452` subtracts one)
//!   and 0-based in `get_output` (`actions/apiGet.ts:34-37`, stored by
//!   `actions/apiHelper.ts:248`);
//! - a jump names `showId` and `layoutId` (`apiHelper.ts:197-209`) or lands
//!   in the editor's show; every non-getter answers 204 whether or not it
//!   moved anything (`electron/utils/api.ts:152-156`) and a locked output
//!   drops it without a word (`apiHelper.ts:243`), so each move is verified
//!   by one `get_output` re-read (Decision 7);
//! - the API password is optional and the servers listen on every interface
//!   (`electron/utils/api.ts:17-38`, `:54-57`, `:121`): without one every
//!   request is accepted; with one, a request without the bearer gets a 401
//!   (`:135-136`). The password goes only in `Authorization: Bearer`, and an
//!   API that answers without one is refused (Decision 9, FA-55 (a));
//! - `name_select_show` only opens a show in the editor (`apiHelper.ts:45-57`),
//!   so a song is put on the output by id (`select_presentation`);
//! - `clear_slide` empties the output's slide layer (`output/clear.ts:122`)
//!   and `restore_output` restores a Clear All only (`clear.ts:24`, `:59-60`),
//!   so `unblank` puts the slide `blank` hid back by the one jump, verified.

use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{Baseline, HttpPinger, Pinger, TIMEOUT_MSG};
use super::{
    Capabilities, CtlError, PresentationController, PresenterConfig, PresenterKind, PresenterState,
};
use crate::dispatch::{norm_name, title_key, Sent};
use crate::setsource::{parse, ShowSlides};

const DEFAULT_PORT: u16 = 5506;
const SEND_TIMEOUT: Duration = Duration::from_secs(3);
/// Decision 7: one re-read within 3 × the verify median V3e measured, at most
/// 750 ms. No median is measured yet, so the cap.
const VERIFY_TIMEOUT: Duration = Duration::from_millis(750);
/// Decision 9's red sentence.
pub const NO_PASSWORD: &str = "FreeShow's API has no password. Set one in Settings → Connections.";
/// Decision 7's amber ask, after a read-back that disagrees or never comes.
pub const DIFFERENT_SLIDE: &str = "FreeShow shows a different slide.";
/// The ask when the output holds another show than the song voxxa selected
/// (V3e review, ticket 2): no jump pulls the output back.
pub const OTHER_SONG: &str = "FreeShow shows another song: click that song in voxxa to follow it.";
/// FA-102: the refusal when the show on the output has fewer slides than the
/// target; the numbers are in the log line.
pub const SHORT_SHOW: &str = "FreeShow's show has no such slide.";
/// The output has no slide, and the driver knows none to put there.
const NO_SLIDE: &str = "FreeShow has no slide on its output";
/// The only actions this driver sends (Decisions 4, 5 and 10; ADR-025 § 7).
/// `get_show` joined in V17a (ADR-038): its reply goes through the parser in
/// `setsource::parse` and is dropped (Decision 11).
const SENT: [&str; 8] = [
    "get_output",
    "get_shows",
    "get_show_layout",
    "get_show",
    "index_select_slide",
    "next_slide",
    "previous_slide",
    "clear_slide",
];
/// Never called (Decision 10; the kit binding's `refused` list): getters that
/// return slide words or a group label, and the free-text write actions.
pub const NEVER_CALL: [&str; 8] = [
    "get_output_slide_text",
    "get_output_group_name",
    "get_plain_text",
    "get_slide",
    "start_slide_recording",
    "send_rest_command",
    "emit_action",
    "set_plain_text",
];

/// (show id, layout id, 0-based slide index) on the output.
type Output = (String, String, u32);

pub struct FreeShowDriver {
    base_url: Option<String>,
    client: Client,
    /// The API password, sent only as `Authorization: Bearer`; never logged.
    token: Option<String>,
    /// `get_shows` at connect, kept as (name as `norm_name`, show id) only.
    shows: Vec<(String, String)>,
    /// The show id `select_presentation` last put on the output.
    selected: Mutex<Option<String>>,
    /// The slide voxxa last confirmed on the output, or saw there before
    /// `blank` cleared it: `unblank` puts it back, and a jump while the
    /// output is cleared lands in its show.
    shown: Mutex<Option<Output>>,
    /// (show id, slides in its active layout), from `get_show_layout` (FA-102).
    layout: Mutex<Option<(String, usize)>>,
    /// What voxxa last put on the output (T-06), shared with the probe's line.
    record: Arc<Mutex<Baseline<Output>>>,
    /// FreeShow runs on this PC (a loopback host): a request's failure is read as the probe's are.
    local: bool,
}

impl FreeShowDriver {
    pub fn new() -> Self {
        Self {
            base_url: None,
            client: Client::builder()
                .timeout(SEND_TIMEOUT)
                .build()
                .expect("reqwest client build"),
            token: None,
            shows: Vec::new(),
            selected: Mutex::new(None),
            shown: Mutex::new(None),
            layout: Mutex::new(None),
            record: Arc::default(),
            local: true,
        }
    }

    fn base(&self) -> Result<&str, CtlError> {
        self.base_url.as_deref().ok_or(CtlError::NotConnected)
    }

    /// POST `body` as FreeShow reads it: `Null` for a 204, the JSON of a 200,
    /// `AuthRequired` for a 401. The bearer goes in the header and nowhere else.
    async fn post(
        &self,
        url: &str,
        body: &Value,
        token: Option<&str>,
        timeout: Duration,
    ) -> Result<Value, CtlError> {
        crate::net_stats::record_request();
        let mut req = self.client.post(url).timeout(timeout).json(body);
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }
        let res = req.send().await.map_err(|e| super::failed(e, self.local))?;
        match res.status().as_u16() {
            401 => Err(CtlError::AuthRequired),
            204 => Ok(Value::Null),
            200 => res
                .json()
                .await
                .map_err(|e| CtlError::Other(format!("bad FreeShow reply: {e}"))),
            s => Err(CtlError::Other(format!("FreeShow answered {s}"))),
        }
    }

    /// `{"action": …, ...fields}` with the fields at the top level and never
    /// a `data` key (Decision 1); only an action in [`SENT`], and never one in
    /// [`NEVER_CALL`], leaves here.
    async fn send_action(&self, action: &str, mut fields: Value) -> Result<Value, CtlError> {
        if NEVER_CALL.contains(&action) || !SENT.contains(&action) {
            return Err(CtlError::Unsupported("action"));
        }
        fields["action"] = action.into();
        let timeout = if action == "get_output" {
            VERIFY_TIMEOUT
        } else {
            SEND_TIMEOUT
        };
        self.post(self.base()?, &fields, self.token.as_deref(), timeout)
            .await
    }

    /// A move request (`index_select_slide`, `clear_slide`). One with no reply in time leaves no
    /// baseline (T-06 review): FreeShow answers 204 once it accepts a request, so a stalled one is
    /// applied when the stall ends. A refused request moved nothing and changes nothing.
    async fn send_move(&self, action: &str, fields: Value) -> Result<Value, CtlError> {
        let sent = self.send_action(action, fields).await;
        if matches!(&sent, Err(CtlError::Network(e)) if e == TIMEOUT_MSG) {
            self.record.lock().unwrap().forget();
        }
        sent
    }

    /// `get_output` through [`output`]: ids and the index only (Decision 6).
    async fn read_output(&self) -> Result<Option<Output>, CtlError> {
        Ok(output(&self.send_action("get_output", json!({})).await?))
    }

    /// FA-102: how many slides the show's active layout has. `get_show_layout`
    /// answers layout refs (ids, indices and flags, no text:
    /// `actions/apiGet.ts:21-24`, `types/Show.ts:180-194`, `:372-388`); only
    /// their count is kept, per show, since a followed song's layout does not
    /// change during a service (FA-56).
    async fn layout_len(&self, show: &str) -> Result<usize, CtlError> {
        let known = self.layout.lock().unwrap().clone();
        if let Some((_, n)) = known.filter(|(s, _)| s == show) {
            return Ok(n);
        }
        let reply = self
            .send_action("get_show_layout", json!({ "id": show }))
            .await?;
        let n = (reply["data"].as_array().map(Vec::len))
            .ok_or_else(|| CtlError::Other("FreeShow gave no layout".into()))?;
        *self.layout.lock().unwrap() = Some((show.to_string(), n));
        Ok(n)
    }

    /// Decision 7: one re-read, compared with the target; a mismatch or no
    /// reply is `Unverified`, never retried (ADR-025 § 6). One log line,
    /// numbers only: `result` 0 verified, 1 mismatch, 2 no reply; `show_ix`
    /// and `layout_ix` 0 as sent, 1 other, -1 no reply or no slide; `index`
    /// as read back.
    async fn verify(&self, target: &Output, t_sent: u64) -> Result<(), CtlError> {
        let read = self.read_output().await;
        let t_ack = crate::commands::now_ms();
        let (result, show_ix, layout_ix, index) = match &read {
            Ok(Some(out)) if out == target => (0, 0, 0, i64::from(out.2)),
            Ok(Some((show, layout, index))) => (
                1,
                i64::from(*show != target.0),
                i64::from(*layout != target.1),
                i64::from(*index),
            ),
            Ok(None) => (1, -1, -1, -1),
            Err(_) => (2, -1, -1, -1),
        };
        let line = json!({ "kind": "verify", "t_sent": t_sent, "t_ack": t_ack, "result": result,
            "show_ix": show_ix, "layout_ix": layout_ix, "index": index });
        log::info!("[FREESHOW] trace {line}");
        match result {
            0 => {
                *self.shown.lock().unwrap() = Some(target.clone());
                self.record.lock().unwrap().adopt(Some(target.clone()));
                Ok(())
            }
            _ => {
                self.record.lock().unwrap().unconfirmed();
                Err(CtlError::Unverified(DIFFERENT_SLIDE))
            }
        }
    }

    /// Decisions 2, 3 and 7: `index_select_slide` naming the show and layout,
    /// `index + 1` on the wire, then one read-back.
    async fn jump(&self, target: &Output) -> Result<(), CtlError> {
        let _sending = Baseline::sending(&self.record);
        let t_sent = crate::commands::now_ms();
        let fields = json!({ "showId": target.0, "layoutId": target.1, "index": target.2 + 1 });
        self.send_move("index_select_slide", fields).await?;
        self.verify(target, t_sent).await
    }

    /// The show a setlist title names (Decision 5, FA-102): the show named as
    /// the title wins, then the one named as the title without its bracket;
    /// else the title must name one show, or `None`, never a guess.
    fn find_show(&self, title: &str) -> Option<String> {
        let (full, want) = (norm_name(title), title_key(title));
        let hits: Vec<&(String, String)> = (self.shows.iter())
            .filter(|(name, _)| !want.is_empty() && name.contains(&want))
            .collect();
        let found = (hits.iter().find(|(name, _)| *name == full))
            .or_else(|| hits.iter().find(|(name, _)| *name == want))
            .or_else(|| hits.first().filter(|_| hits.len() == 1));
        found.map(|(_, id)| id.clone())
    }
}

/// `get_output`'s reply as (show id, layout id, index) and nothing else: the rest of the reply (a
/// scripture slide's text items, a media path) is dropped here, before anything is logged or
/// stored (Decision 6). `None` while the slide layer is cleared (`output/clear.ts:122`). The driver's
/// reads and the probe's line (T-06) both go through it.
fn output(reply: &Value) -> Option<Output> {
    let slide = &reply["data"]["slide"];
    let (id, layout) = (slide["id"].as_str()?, slide["layout"].as_str()?);
    Some((id.into(), layout.into(), slide["index"].as_u64()? as u32))
}

/// `get_shows`' reply as (name as compared, show id), nothing else kept: the
/// reply is the show index (`actions/apiGet.ts:12-14`, `types/Show.ts:69-81`),
/// read through this one parser (Decision 11).
fn show_list(reply: &Value) -> Vec<(String, String)> {
    let shows = reply["data"].as_object();
    (shows.into_iter().flatten())
        .filter_map(|(id, show)| Some((norm_name(show["name"].as_str()?), id.clone())))
        .collect()
}

#[async_trait]
impl PresentationController for FreeShowDriver {
    fn kind(&self) -> PresenterKind {
        PresenterKind::FreeShow
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::FULL
    }

    fn is_connected(&self) -> bool {
        self.base_url.is_some()
    }

    async fn connect(&mut self, cfg: PresenterConfig) -> Result<(), CtlError> {
        let host = cfg
            .host
            .filter(|h| !h.trim().is_empty())
            .unwrap_or_else(|| Ipv4Addr::LOCALHOST.to_string());
        let base = format!("http://{host}:{}/", cfg.port.unwrap_or(DEFAULT_PORT));
        // ADR-025 § 6: on another machine the password crosses the network in
        // clear; the amber warning is a log line (connect has no amber channel).
        let ip = host.parse::<IpAddr>().ok();
        let loopback = ip.map_or(host == "localhost", |ip| ip.is_loopback());
        self.local = loopback;
        // T-06: on this PC a closed port is a refusal, not a request with no reply in time. A
        // name keeps the default client: "localhost" may try IPv6 first, which a cap would cut.
        if ip.is_some_and(|ip| ip.is_loopback()) {
            self.client = super::local_client();
        }
        if !loopback {
            log::warn!(
                "[FREESHOW] {host} is not this PC: the password crosses the network unencrypted"
            );
        }
        // Decision 9 (FA-55 (a)): one request without the bearer. Only a 401
        // proves the API has a password; any answer is refused unless the
        // setting allows an open API.
        let probe = json!({ "action": "get_output" });
        let open = self.post(&base, &probe, None, SEND_TIMEOUT).await;
        match (open, cfg.require_password.unwrap_or(true)) {
            (Err(CtlError::AuthRequired), _) | (Ok(_), false) => {}
            (Err(e), _) => return Err(e),
            (Ok(_), true) => return Err(CtlError::Other(NO_PASSWORD.into())),
        }
        let token = cfg.password.filter(|p| !p.trim().is_empty());
        let shows = json!({ "action": "get_shows" });
        let reply = self
            .post(&base, &shows, token.as_deref(), SEND_TIMEOUT)
            .await?;
        self.shows = show_list(&reply);
        log::info!("[FREESHOW] connected to {base}: {} shows", self.shows.len());
        self.token = token;
        self.base_url = Some(base);
        *self.selected.lock().unwrap() = None;
        *self.layout.lock().unwrap() = None;
        *self.shown.lock().unwrap() = None;
        *self.record.lock().unwrap() = Baseline::default();
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), CtlError> {
        self.base_url = None;
        self.token = None;
        self.shows.clear();
        *self.selected.lock().unwrap() = None;
        Ok(())
    }

    async fn next_slide(&self) -> Result<(), CtlError> {
        self.send_action("next_slide", json!({})).await?;
        log::info!("[FREESHOW] next");
        Ok(())
    }

    async fn prev_slide(&self) -> Result<(), CtlError> {
        self.send_action("previous_slide", json!({})).await?;
        log::info!("[FREESHOW] prev");
        Ok(())
    }

    async fn blank(&self) -> Result<(), CtlError> {
        // `clear_slide` only blanks the slide layer; `clear_all` would also wipe
        // background/audio. Slide-layer-only matches the operator's expectation.
        // What it hides is kept for `unblank`. A hand move its read sees is latched for the probe
        // (T-06): the operator's Blank still clears, and voxxa goes to Manual at the next ask.
        let _sending = Baseline::sending(&self.record);
        if let Ok(read) = self.read_output().await {
            self.record.lock().unwrap().catch(&read);
            let mut shown = self.shown.lock().unwrap();
            *shown = read.or(shown.take());
        }
        self.send_move("clear_slide", json!({})).await?;
        self.record.lock().unwrap().store(None);
        log::info!("[FREESHOW] blank");
        Ok(())
    }

    /// The slide `blank` hid goes back by the one jump, verified: FreeShow's
    /// `restore_output` restores a Clear All only (`clear.ts:24`, `:59-60`)
    /// and would put a stale output back. A slide already on the output
    /// (the operator's) stays.
    async fn unblank(&self) -> Result<(), CtlError> {
        if self.read_output().await?.is_some() {
            return Ok(());
        }
        let hidden = self.shown.lock().unwrap().clone();
        self.jump(&hidden.ok_or_else(|| CtlError::Other(NO_SLIDE.into()))?)
            .await?;
        log::info!("[FREESHOW] unblank");
        Ok(())
    }

    /// Decisions 2, 3 and 7 (`jump`) in the show and layout on the output
    /// now, or the ones `blank` hid. The output is read before the jump (V3e
    /// review, ticket 2): after the operator changed the show, the jump asks
    /// instead of pulling it back.
    /// FA-102: a target past the show's last slide is refused before any
    /// request, with the numbers, and `dispatch` holds (`Unverified`). Nothing
    /// here moves on its own: no timer, no auto-advance, only `dispatch`'s call.
    /// T-06 (a), the backstop: a read that differs from voxxa's record, or a
    /// move already latched, is a hand move: `Moved`, and no jump. The whole
    /// body is one voxxa send, its read included.
    async fn goto_slide(&self, index: u32) -> Result<(), CtlError> {
        let _sending = Baseline::sending(&self.record);
        let read = self.read_output().await?;
        if self.record.lock().unwrap().catch(&read) {
            return Err(CtlError::Moved);
        }
        // A cleared output (the record's own clear): the show `blank` hid, as before.
        let on = read.or_else(|| self.shown.lock().unwrap().clone());
        let (show, layout, _) = on.ok_or_else(|| CtlError::Other(NO_SLIDE.into()))?;
        let other = (self.selected.lock().unwrap().as_ref()).is_some_and(|s| *s != show);
        if other {
            return Err(CtlError::Other(OTHER_SONG.into()));
        }
        let slides = self.layout_len(&show).await?;
        if index as usize >= slides {
            log::warn!(
                "[FREESHOW] goto {index} refused: the show has {slides} slides (0 to {})",
                slides.saturating_sub(1)
            );
            return Err(CtlError::Unverified(SHORT_SHOW));
        }
        log::info!("[FREESHOW] goto_slide {index}");
        self.jump(&(show, layout, index)).await
    }

    /// Decision 5 on 1.6.7: `name_select_show` never touches the output, so
    /// the song is put there by id with `index_select_slide {showId, index: 1}`
    /// (its first slide, on the show's active layout, `apiHelper.ts:197-209`,
    /// `:245-248`), and confirmed by `get_output`. The id is the one
    /// `get_shows` gave for the title at connect; the title is the setlist's
    /// own string and is never logged. A read-back that fails is `Ok(false)`:
    /// `dispatch` then blanks and asks.
    async fn select_presentation(&self, title: &str, conductor: bool) -> Result<bool, CtlError> {
        self.refuse_if_moved(conductor).await?;
        // FA-102: a title that names no one show is asked for, never guessed.
        let Some(id) = self.find_show(title) else {
            *self.selected.lock().unwrap() = None;
            return Ok(false);
        };
        let _sending = Baseline::sending(&self.record);
        let fields = json!({ "showId": id, "index": 1 });
        self.send_move("index_select_slide", fields).await?;
        let out = self.read_output().await.ok().flatten();
        let on = out.as_ref().is_some_and(|o| o.0 == id);
        *self.selected.lock().unwrap() = on.then(|| id.clone());
        // T-06: the confirmed selection is voxxa's own move; one that did not confirm leaves no
        // baseline (round 4), so `blank`'s read after it latches nothing.
        let mut record = self.record.lock().unwrap();
        record.unconfirmed();
        if on {
            *self.shown.lock().unwrap() = out.clone();
            record.adopt(out);
        }
        log::info!("[FREESHOW] select_presentation {on}");
        Ok(on)
    }

    /// T-06 Amendment 2, the check (c): before a conductor's song change,
    /// blank or unblank, one read of the output, compared with voxxa's record
    /// as one voxxa send (a probe ask that overlaps it is discarded). An
    /// operator's call reads nothing: the operator's action wins.
    async fn refuse_if_moved(&self, conductor: bool) -> Result<(), CtlError> {
        if !conductor {
            return Ok(());
        }
        let sending = Baseline::sending(&self.record);
        let read = self.read_output().await;
        // Ended before the record's lock below: the guard takes that lock as it drops.
        drop(sending);
        self.record.lock().unwrap().check(read)
    }

    /// T-06 round 4: the mark count the probe's clean read may lift.
    fn unread(&self, sent: &Sent) {
        self.record.lock().unwrap().mark(sent);
    }

    /// T-06 review: a move made in FreeShow while no session ran is not voxxa's to report.
    fn new_session(&self) {
        self.record.lock().unwrap().restart();
    }

    /// Decision 6: ids and the 0-based index only.
    async fn current_state(&self) -> Result<PresenterState, CtlError> {
        let (id, _, index) =
            (self.read_output().await?).ok_or_else(|| CtlError::Other(NO_SLIDE.into()))?;
        Ok(PresenterState {
            slide_index: Some(index),
            presentation_id: Some(id),
            ..Default::default()
        })
    }

    /// ADR-038: the show behind `title` through `get_show` and the parser
    /// (Decision 11); the reply is dropped here. Its slide count is the show's
    /// layout length (the same array `get_show_layout` answers). Counts only in
    /// the log.
    async fn show_slides(&self, title: &str) -> Result<Option<ShowSlides>, CtlError> {
        let Some(id) = self.find_show(title) else {
            return Ok(None);
        };
        let reply = self.send_action("get_show", json!({ "id": id })).await?;
        let shows = parse::show_slides(&id, &reply)
            .map_err(|e| CtlError::Other(format!("FreeShow's show has {e}")))?;
        *self.layout.lock().unwrap() = Some((id, shows.slides.len()));
        log::info!("[FREESHOW] show_slides {} slides", shows.slides.len());
        Ok(Some(shows))
    }

    /// The health check's probe: `get_output` answered, cleared or not.
    async fn answers(&self) -> bool {
        self.read_output().await.is_ok()
    }

    /// T-03's probe line: `get_output` with the read-back timeout (Decision 7's 750 ms), the
    /// password in the header only, asked outside the presenter lock.
    fn pinger(&self) -> Option<Arc<dyn Pinger>> {
        let mut ask = self.client.post(self.base_url.as_deref()?);
        if let Some(t) = &self.token {
            ask = ask.bearer_auth(t);
        }
        let body = json!({ "action": "get_output" });
        let ask = ask.timeout(VERIFY_TIMEOUT).json(&body).build().ok()?;
        let (record, read) = (self.record.clone(), output);
        Some(Arc::new(HttpPinger { ask, record, read }))
    }
}
