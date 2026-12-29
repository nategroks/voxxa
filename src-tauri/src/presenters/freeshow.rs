//! FreeShow driver v2: the REST transport, port 5506 by default
//! (the same Express app answers on 5505, `src/electron/utils/api.ts:39-48`).
//!
//! Facts read in FreeShow 1.6.7 (tag `v1.6.7`, commit 436d4b6; paths under
//! `src/`, `actions/` = `frontend/components/actions/`):
//! - every action's fields sit at the top level of the JSON body
//!   (`electron/utils/api.ts:141`, `:151`); a `data` key is never read;
//! - `index` is 1-based on the wire (`actions/api.ts:451-452` subtracts one)
//!   and 0-based in `get_output` (`actions/apiGet.ts:34-37`, stored by
//!   `actions/apiHelper.ts:248`);
//! - a jump names `showId` and `layoutId` (`apiHelper.ts:197-209`) or lands
//!   in the editor's show; every non-getter answers 204 whether or not it
//!   moved anything (`electron/utils/api.ts:152-156`) and a locked output
//!   drops it without a word (`apiHelper.ts:243`), so each move is verified
//!   by `get_output` re-reads until two agree;
//! - the API password is optional and the servers listen on every interface
//!   (`electron/utils/api.ts:17-38`, `:54-57`, `:121`): without one every
//!   request is accepted; with one, a request without the bearer gets a 401
//!   (`:135-136`). The password goes only in `Authorization: Bearer`, and an
//!   API that answers without one is refused;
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

use super::{Baseline, Here, HttpPinger, Pinger};
use super::{
    Capabilities, CtlError, PresentationController, PresenterConfig, PresenterKind, PresenterState,
};
use crate::dispatch::{norm_name, title_key, Sent};
use crate::position::anchor::{CANT_READ, NO_SLIDE_KNOWN};
use crate::setsource::{parse, ShowSlides};

const DEFAULT_PORT: u16 = 5506;
const SEND_TIMEOUT: Duration = Duration::from_secs(3);
/// One re-read after a move takes this long at most.
const VERIFY_TIMEOUT: Duration = Duration::from_millis(750);
/// The pause after a re-read that showed something else: FreeShow may still be
/// putting the move up.
const VERIFY_PAUSE: Duration = Duration::from_millis(100);
/// The red sentence when FreeShow has no password.
pub const NO_PASSWORD: &str = "FreeShow's API has no password. Set one in Settings → Connections.";
/// The amber ask after two read-backs that disagree.
pub const DIFFERENT_SLIDE: &str = "FreeShow shows a different slide.";
/// The ask when the output holds another show than the song voxxa selected:
/// no jump pulls the output back.
pub const OTHER_SONG: &str = "FreeShow shows another song: click that song in voxxa to follow it.";
/// The refusal when the show on the output has fewer slides than the
/// target, or has the target switched off; the numbers are in the log line.
pub const SHORT_SHOW: &str = "FreeShow's show has no such slide.";
/// The output has no slide, and the driver knows none to put there.
const NO_SLIDE: &str = "FreeShow has no slide on its output";
/// The only actions this driver sends.
/// `get_show`: its reply goes through the parser in
/// `setsource::parse` and is dropped.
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
/// Never called (the kit binding's `refused` list): getters that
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
    /// `get_shows` at connect and by `read_shows`, kept as (name as `norm_name`, show id) only.
    shows: Mutex<Vec<(String, String)>>,
    /// The show id `select_presentation` last put on the output.
    selected: Mutex<Option<String>>,
    /// The slide voxxa last put on the output, or saw there before
    /// `blank` cleared it: `unblank` puts it back, and a jump while the
    /// output is cleared lands in its show.
    shown: Mutex<Option<Output>>,
    /// (show id, its active layout, which slides of that are on), from `get_show`
    /// or `get_show_layout`.
    layout: Mutex<Option<(String, String, Vec<bool>)>>,
    /// What voxxa last put on the output, shared with the probe's line.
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
            shows: Mutex::default(),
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
    /// a `data` key; only an action in [`SENT`], and never one in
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
    /// baseline: FreeShow answers 204 once it accepts a request, so a stalled one is
    /// applied when the stall ends. A refused request moved nothing and changes nothing. Every one
    /// comes after a read of the output or of a show's layout, so a STOP pressed in that time is
    /// asked for here.
    async fn send_move(&self, action: &str, fields: Value) -> Result<Value, CtlError> {
        crate::position::manual::unless_stopped()?;
        let sent = self.send_action(action, fields).await;
        if sent.as_ref().is_err_and(CtlError::no_reply) {
            self.record.lock().unwrap().forget();
        }
        sent
    }

    /// `get_output` through [`output`]: ids and the index only.
    async fn read_output(&self) -> Result<Option<Output>, CtlError> {
        Ok(output(&self.send_action("get_output", json!({})).await?))
    }

    /// The show's active layout and its slides, `true` for one that is
    /// on. `get_show_layout` answers layout refs (ids, indices and flags, no
    /// text: `actions/apiGet.ts:21-24`, `types/Show.ts:180-194`, `:372-388`);
    /// only the marks are kept, per show, since a followed song's layout does
    /// not change during a service.
    async fn slides_on(&self, show: &str) -> Result<(String, Vec<bool>), CtlError> {
        let known = self.layout.lock().unwrap().clone();
        if let Some((_, layout, on)) = known.filter(|(s, ..)| s == show) {
            return Ok((layout, on));
        }
        let reply = self
            .send_action("get_show_layout", json!({ "id": show }))
            .await?;
        let refs = reply["data"].as_array();
        let refs = refs.ok_or_else(|| CtlError::Other("FreeShow gave no layout".into()))?;
        let on: Vec<bool> = (refs.iter().map(|r| r["data"]["disabled"] != true)).collect();
        let layout = reply["data"][0]["layoutId"].as_str().unwrap_or_default();
        let layout = layout.to_string();
        *self.layout.lock().unwrap() = Some((show.to_string(), layout.clone(), on.clone()));
        Ok((layout, on))
    }

    /// After a move the output is read until one reading is `right` (0), two show something else (1) or two get no
    /// answer (2), so at most three times; with the last reading. A late
    /// answer is no wrong slide, and the move is never sent again.
    async fn settled(&self, right: impl Fn(&Output) -> bool) -> (u8, Option<Output>) {
        let (mut wrong, mut missing) = (0, 0);
        loop {
            match self.read_output().await {
                Ok(Some(out)) if right(&out) => return (0, Some(out)),
                Ok(out) if wrong == 1 => return (1, out),
                Ok(_) => {
                    wrong += 1;
                    tokio::time::sleep(VERIFY_PAUSE).await;
                }
                Err(_) if missing == 1 => return (2, None),
                Err(_) => missing += 1,
            }
        }
    }

    /// What [`Self::settled`] found, for voxxa's record and the next jump: `up`
    /// is on the output (0), the move did not land (1), or nobody can say (2).
    /// Then FreeShow has accepted the move, and `up` counts until a reading
    /// says otherwise. Does it count as up?
    fn record_move(&self, result: u8, up: Output) -> bool {
        let mut record = self.record.lock().unwrap();
        match result {
            0 => record.adopt(Some(up.clone())),
            1 => {
                record.unconfirmed();
                return false;
            }
            _ => record.expect(up.clone()),
        }
        *self.shown.lock().unwrap() = Some(up);
        true
    }

    /// The reads after a jump; two that show something else are `Unverified`,
    /// and nothing is sent again. One log line per move, numbers
    /// only, from the last reading: `result` as [`Self::settled`] gives it;
    /// `show_ix` and `layout_ix` 0 as sent, 1 other, -1 no reply or no slide;
    /// `index` as read back.
    async fn verify(&self, target: &Output, t_sent: u64) -> Result<(), CtlError> {
        let (result, read) = self.settled(|out| out == target).await;
        let t_ack = crate::commands::now_ms();
        let (show_ix, layout_ix, index) = read.map_or((-1, -1, -1), |(show, layout, index)| {
            (
                i64::from(show != target.0),
                i64::from(layout != target.1),
                i64::from(index),
            )
        });
        let line = json!({ "kind": "verify", "t_sent": t_sent, "t_ack": t_ack, "result": result,
            "show_ix": show_ix, "layout_ix": layout_ix, "index": index });
        log::info!("[FREESHOW] trace {line}");
        match self.record_move(result, target.clone()) {
            true => Ok(()),
            false => Err(CtlError::Unverified(DIFFERENT_SLIDE)),
        }
    }

    /// `index_select_slide` naming the show and layout,
    /// `index + 1` on the wire, then the read-back.
    async fn jump(&self, target: &Output) -> Result<(), CtlError> {
        let _sending = Baseline::sending(&self.record);
        let t_sent = crate::commands::now_ms();
        let fields = json!({ "showId": target.0, "layoutId": target.1, "index": target.2 + 1 });
        self.send_move("index_select_slide", fields).await?;
        self.verify(target, t_sent).await
    }

    /// The show a setlist title names: the show named as
    /// the title wins, then the one named as the title without its bracket;
    /// else the title must name one show, or `None`, never a guess.
    fn find_show(&self, title: &str) -> Option<String> {
        let (full, want) = (norm_name(title), title_key(title));
        let shows = self.shows.lock().unwrap();
        let hits: Vec<&(String, String)> = (shows.iter())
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
/// stored. `None` while the slide layer is cleared (`output/clear.ts:122`). The driver's
/// reads and the probe's line both go through it.
fn output(reply: &Value) -> Option<Output> {
    let slide = &reply["data"]["slide"];
    let (id, layout) = (slide["id"].as_str()?, slide["layout"].as_str()?);
    Some((id.into(), layout.into(), slide["index"].as_u64()? as u32))
}

/// `get_shows`' reply as (name as compared, show id), nothing else kept: the
/// reply is the show index (`actions/apiGet.ts:12-14`, `types/Show.ts:69-81`),
/// read through this one parser.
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
        // On another machine the password crosses the network in
        // clear; the amber warning is a log line (connect has no amber channel).
        let ip = host.parse::<IpAddr>().ok();
        let loopback = ip.map_or(host == "localhost", |ip| ip.is_loopback());
        self.local = loopback;
        // On this PC a closed port is a refusal, not a request with no reply in time. A
        // name keeps the default client: "localhost" may try IPv6 first, which a cap would cut.
        if ip.is_some_and(|ip| ip.is_loopback()) {
            self.client = super::local_client();
        }
        if !loopback {
            log::warn!(
                "[FREESHOW] {host} is not this PC: the password crosses the network unencrypted"
            );
        }
        // One request without the bearer. Only a 401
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
        let shows = show_list(&reply);
        log::info!("[FREESHOW] connected to {base}: {} shows", shows.len());
        *self.shows.lock().unwrap() = shows;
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
        self.shows.lock().unwrap().clear();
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
        // What it hides is kept for `unblank`. A hand move its read sees is latched for the probe:
        // the operator's Blank still clears, and voxxa goes to Manual at the next ask.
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

    /// One `jump` in the show and layout on the output
    /// now, or the ones `blank` hid. The output is read before the jump:
    /// after the operator changed the show, the jump asks
    /// instead of pulling it back.
    /// A target past the show's last slide, or one that is switched
    /// off, is refused before any request, with the numbers, and `dispatch`
    /// holds (`Unverified`). Nothing
    /// here moves on its own: no timer, no auto-advance, only `dispatch`'s call.
    /// The backstop: a read that differs from voxxa's record, or a
    /// move already latched, is a hand move: `Moved`, and no jump. The whole
    /// body is one voxxa send, its read included. While voxxa's last move may
    /// still be coming up, one that differs refuses this jump and no more.
    async fn goto_slide(&self, index: u32) -> Result<(), CtlError> {
        let _sending = Baseline::sending(&self.record);
        let read = self.read_output().await?;
        self.record.lock().unwrap().check_read(&read)?;
        // A cleared output (the record's own clear): the show `blank` hid, as before.
        let on = read.or_else(|| self.shown.lock().unwrap().clone());
        let (show, layout, _) = on.ok_or_else(|| CtlError::Other(NO_SLIDE.into()))?;
        let other = (self.selected.lock().unwrap().as_ref()).is_some_and(|s| *s != show);
        if other {
            return Err(CtlError::Other(OTHER_SONG.into()));
        }
        let (_, on) = self.slides_on(&show).await?;
        if on.get(index as usize) != Some(&true) {
            log::warn!(
                "[FREESHOW] goto {index} refused: off, or past the show's {} slides",
                on.len()
            );
            return Err(CtlError::Unverified(SHORT_SHOW));
        }
        log::info!("[FREESHOW] goto_slide {index}");
        self.jump(&(show, layout, index)).await
    }

    /// On 1.6.7 `name_select_show` never touches the output, so
    /// the song is put there by id with `index_select_slide {showId, index}`
    /// (its first slide that is on, on the show's active layout,
    /// `apiHelper.ts:197-209`, `:245-248`), and confirmed by `get_output`. A
    /// show with none that is on gets no request. The id is the one
    /// `get_shows` last gave for the title; the title is the setlist's
    /// own string and is never logged. Two readings of another show are `Ok(false)`:
    /// `dispatch` then blanks and asks. With no answer the song counts as up, and
    /// the jump that follows reads again before it goes.
    async fn select_presentation(&self, title: &str, conductor: bool) -> Result<bool, CtlError> {
        self.refuse_if_moved(conductor).await?;
        // A title that names no one show is asked for, never guessed.
        let Some(id) = self.find_show(title) else {
            *self.selected.lock().unwrap() = None;
            return Ok(false);
        };
        let _sending = Baseline::sending(&self.record);
        let (layout, on) = self.slides_on(&id).await?;
        let first = on.iter().position(|on| *on);
        let first = first.ok_or(CtlError::Unverified(SHORT_SHOW))?;
        let fields = json!({ "showId": id, "index": first + 1 });
        self.send_move("index_select_slide", fields).await?;
        let (result, read) = self.settled(|out| out.0 == id).await;
        // The confirmed selection is voxxa's own move; one that did not confirm leaves no
        // baseline, so `blank`'s read after it latches nothing.
        let up = (read.filter(|_| result == 0)).unwrap_or((id.clone(), layout, first as u32));
        let on = self.record_move(result, up);
        *self.selected.lock().unwrap() = on.then_some(id);
        log::info!("[FREESHOW] select_presentation {on}");
        Ok(on)
    }

    /// The check: before a conductor's song change,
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

    /// The mark count the probe's clean read may lift.
    fn unread(&self, sent: &Sent) {
        self.record.lock().unwrap().mark(sent);
    }

    /// A move made in FreeShow while no session ran is not voxxa's to report; a
    /// hand-back anchored on the output keeps that baseline.
    fn new_session(&self, anchored: bool) {
        self.record.lock().unwrap().restart(anchored);
    }

    /// `get_output` adopted into the record as the re-arm's anchor. `shown` and
    /// `selected` take the anchored slide, so a jump, an unblank and the other-song test after it
    /// work from the operator's slide, not voxxa's last.
    async fn anchor_here(&self) -> Result<Option<Here>, CtlError> {
        let anchored = Baseline::anchor(&self.record, self.read_output()).await;
        let anchored = anchored.map_err(|_| CtlError::Other(CANT_READ.into()))?;
        let (out, cleared) = anchored.ok_or_else(|| CtlError::Other(NO_SLIDE_KNOWN.into()))?;
        *self.shown.lock().unwrap() = Some(out.clone());
        *self.selected.lock().unwrap() = Some(out.0.clone());
        Ok(Some(Here(out.0, out.2, cleared)))
    }

    /// Ids and the 0-based index only. A slide on the output is an answer, so not blank.
    async fn current_state(&self) -> Result<PresenterState, CtlError> {
        let (id, _, index) =
            (self.read_output().await?).ok_or_else(|| CtlError::Other(NO_SLIDE.into()))?;
        Ok(PresenterState {
            slide_index: Some(index),
            presentation_id: Some(id),
            is_blank: Some(false),
            ..Default::default()
        })
    }

    /// The shows by the names they have now. No answer, or one without a list, keeps the
    /// list from before.
    async fn read_shows(&self) {
        match self.send_action("get_shows", json!({})).await {
            Ok(reply) if reply["data"].is_object() => {
                *self.shows.lock().unwrap() = show_list(&reply);
            }
            _ => log::warn!("[FREESHOW] the list of shows was not read again"),
        }
    }

    /// The show behind `title` through `get_show` and the parser;
    /// the reply is dropped here. Its slide count is the show's
    /// layout length (the same array `get_show_layout` answers). Counts only in
    /// the log. An `Err` is a FreeShow that did not send the show; an answer with no
    /// slides to read is `None`, as with no show of that name.
    async fn show_slides(&self, title: &str) -> Result<Option<ShowSlides>, CtlError> {
        let Some(id) = self.find_show(title) else {
            return Ok(None);
        };
        let reply = self.send_action("get_show", json!({ "id": id })).await?;
        let shows = match parse::show_slides(&id, &reply) {
            Ok(shows) => shows,
            Err(e) => {
                log::warn!("[FREESHOW] show_slides: the show has {e}");
                return Ok(None);
            }
        };
        let on = shows.slides.iter().map(|slide| !slide.disabled).collect();
        *self.layout.lock().unwrap() = Some((id, shows.layout_id.clone(), on));
        log::info!("[FREESHOW] show_slides {} slides", shows.slides.len());
        Ok(Some(shows))
    }

    /// The health check's probe: `get_output` answered, cleared or not.
    async fn answers(&self) -> bool {
        self.read_output().await.is_ok()
    }

    /// The probe line: `get_output` with the read-back timeout (750 ms), the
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
