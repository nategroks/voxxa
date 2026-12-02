//! An in-process FreeShow 1.6.7 REST stub (ADR-032 § D): `std::net` only,
//! one thread per connection, `Connection: close`. The contract it keeps was
//! read in FreeShow's source (tag `v1.6.7`, commit 436d4b6; paths under
//! `src/`, `actions/` = `frontend/components/actions/`):
//! - the fields of an action sit at the top level of the body
//!   (`electron/utils/api.ts:141`); a `data` key is never read;
//! - `index` is decremented on receipt (`actions/api.ts:451-452`) and stored
//!   0-based (`actions/apiHelper.ts:248`);
//! - non-getters and unknown actions answer 204 (`electron/utils/api.ts:152-156`);
//! - a getter's reply is `{...request, data}` (`actions/api.ts:461`);
//! - a missing or wrong bearer gets a 401 JSON when a password is set
//!   (`electron/utils/api.ts:135-136`); with no password everything passes (`:38`);
//! - a locked output makes a select a silent no-op (`apiHelper.ts:243`);
//! - `clear_slide` empties the slide layer, locked or not (`output/clear.ts:122`);
//!   `restore_output` restores a Clear All only (`clear.ts:24`, `:59-60`), so
//!   after a `clear_slide` it is a no-op 204;
//! - a reply delay after N moves, for the verify timeout.
//!
//! Reply bodies: `tests/fixtures/freeshow/*.json`.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Planted in fields the driver must drop; must never reach a log or a file.
pub const SENTINEL: &str = "xq7sentinelword";
pub const SHOW_A: &str = "a1b2c3d4e5f";
pub const SHOW_B: &str = "b2c3d4e5f6a";
pub const SHOW_C: &str = "c3d4e5f6a7b";
pub const SHOW_D: &str = "d4e5f6a7b8c";
pub const LAYOUT_A: &str = "l1a2y3o4u5t";
pub const LAYOUT_B: &str = "l2b3y4o5u6t";
pub const LAYOUT_C: &str = "l3c4y5o6u7t";
pub const GET_OUTPUT: &str = include_str!("../fixtures/freeshow/get_output.json");
pub const GET_SHOWS: &str = include_str!("../fixtures/freeshow/get_shows.json");
pub const GET_SHOW_LAYOUT: &str = include_str!("../fixtures/freeshow/get_show_layout.json");
pub const UNAUTHORIZED: &str = include_str!("../fixtures/freeshow/unauthorized.json");

/// One request as received: the target, the headers (names lower-cased),
/// the parsed body and the whole request text.
#[derive(Clone, Debug)]
pub struct Request {
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Value,
    pub raw: String,
}

impl Request {
    pub fn action(&self) -> String {
        self.body["action"].as_str().unwrap_or("").to_string()
    }
    pub fn header(&self, name: &str) -> Option<&str> {
        (self.headers.iter().find(|(k, _)| k == name)).map(|(_, v)| v.as_str())
    }
}

pub struct State {
    pub password: Option<String>,
    pub locked: bool,
    /// Getters answer this late once `moves` reached `delay_from_move`.
    pub delay: Duration,
    pub delay_from_move: usize,
    pub moves: usize,
    /// The output: (show id, layout id, 0-based index); `None` for no output.
    pub out: Option<(String, String, u32)>,
    /// A select lands on this index instead of the one sent.
    pub land_on: Option<u32>,
    /// Slides in every show's active layout (`get_show_layout`); `None` is the
    /// setlist's counts (4, 4, 5).
    pub layout_len: Option<usize>,
    pub requests: Vec<Request>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            password: None,
            locked: false,
            delay: Duration::ZERO,
            delay_from_move: usize::MAX,
            moves: 0,
            out: Some((SHOW_A.into(), LAYOUT_A.into(), 0)),
            land_on: None,
            layout_len: None,
            requests: Vec::new(),
        }
    }
}

/// A layout ref per slide, as `getLayoutRef` builds them (`types/Show.ts:180-194`):
/// ids, indices and flags, never text. The fixture holds the shape.
fn layout_refs(show: &str, n: usize) -> Value {
    let fixture: Value = serde_json::from_str(GET_SHOW_LAYOUT).unwrap();
    let template = fixture["data"][0].clone();
    let refs: Vec<Value> = (0..n)
        .map(|i| {
            let mut r = template.clone();
            r["layoutId"] = active_layout(show).into();
            r["index"] = i.into();
            r["layoutIndex"] = i.into();
            r["id"] = format!("s{i}x{show}").into();
            r["data"]["id"] = r["id"].clone();
            r
        })
        .collect();
    json!({ "action": "get_show_layout", "id": show, "data": refs })
}

impl State {
    pub fn with_password(password: &str) -> Self {
        Self {
            password: Some(password.into()),
            ..Default::default()
        }
    }
}

/// Each show's active layout (`settings.activeLayout`), as a select without
/// `layoutId` resolves it (`apiHelper.ts:200-201`, `:247-248`).
fn active_layout(show: &str) -> String {
    match show {
        SHOW_A => LAYOUT_A,
        SHOW_B => LAYOUT_B,
        _ => LAYOUT_C,
    }
    .into()
}

pub struct Stub {
    pub addr: SocketAddr,
    pub state: Arc<Mutex<State>>,
}

impl Stub {
    pub fn start(state: State) -> Stub {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let state = Arc::new(Mutex::new(state));
        let shared = state.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let shared = shared.clone();
                thread::spawn(move || serve(stream, &shared));
            }
        });
        Stub { addr, state }
    }
    pub fn host(&self) -> String {
        self.addr.ip().to_string()
    }
    pub fn port(&self) -> u16 {
        self.addr.port()
    }
    pub fn requests(&self) -> Vec<Request> {
        self.state.lock().unwrap().requests.clone()
    }
    pub fn actions(&self) -> Vec<String> {
        self.requests().iter().map(Request::action).collect()
    }
    /// The `index_select_slide` bodies received, in order.
    pub fn selects(&self) -> Vec<Value> {
        (self.requests().into_iter())
            .filter(|r| r.action() == "index_select_slide")
            .map(|r| r.body)
            .collect()
    }
    pub fn out(&self) -> Option<(String, String, u32)> {
        self.state.lock().unwrap().out.clone()
    }
}

fn serve(mut stream: TcpStream, state: &Mutex<State>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut head = String::new();
    let mut line = String::new();
    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        head.push_str(&line);
        if line == "\r\n" {
            break;
        }
        line.clear();
    }
    let mut lines = head.lines();
    let path = (lines.next().unwrap_or("").split(' ').nth(1))
        .unwrap_or("")
        .to_string();
    let headers: Vec<(String, String)> = (lines.filter_map(|l| l.split_once(':')))
        .map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_string()))
        .collect();
    let len = (headers.iter().find(|(k, _)| k == "content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0);
    let mut body = vec![0u8; len];
    let _ = reader.read_exact(&mut body);
    let text = String::from_utf8_lossy(&body).into_owned();
    let json: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let request = Request {
        path,
        headers,
        body: json,
        raw: format!("{head}{text}"),
    };
    let (status, reply, delay) = respond(state, request);
    thread::sleep(delay);
    let text = reply.map(|v| v.to_string()).unwrap_or_default();
    let status = match status {
        200 => "200 OK",
        204 => "204 No Content",
        _ => "401 Unauthorized",
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    );
    let _ = stream.flush();
}

/// FreeShow's answer: (status, body, how long to hold it).
fn respond(state: &Mutex<State>, request: Request) -> (u16, Option<Value>, Duration) {
    let mut st = state.lock().unwrap();
    let bearer = (request.header("authorization"))
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|t| t.trim().to_string());
    let body = request.body.clone();
    st.requests.push(request);
    if st.password.is_some() && bearer != st.password {
        let reply = serde_json::from_str(UNAUTHORIZED).unwrap();
        return (401, Some(reply), Duration::ZERO);
    }
    let delay = if st.moves >= st.delay_from_move {
        st.delay
    } else {
        Duration::ZERO
    };
    let action = body["action"].as_str().unwrap_or("");
    let getter = action.starts_with("get_");
    match action {
        "get_output" => {
            let mut reply: Value = serde_json::from_str(GET_OUTPUT).unwrap();
            reply["data"] = match &st.out {
                Some((id, layout, index)) => {
                    let mut data = reply["data"].clone();
                    data["slide"] =
                        json!({ "id": id, "layout": layout, "index": index, "line": 0 });
                    data
                }
                None => Value::Null,
            };
            (200, Some(reply), delay)
        }
        "get_shows" => (200, Some(serde_json::from_str(GET_SHOWS).unwrap()), delay),
        "get_show_layout" => {
            let show = body["id"].as_str().unwrap_or("");
            let n = st.layout_len.unwrap_or(if show == SHOW_C { 5 } else { 4 });
            (200, Some(layout_refs(show, n)), delay)
        }
        // The fields are read at the top level, the index decremented: a body
        // without a top-level `index` (one nested under `data`) moves nothing.
        "index_select_slide" if !st.locked => {
            let sent = body["index"].as_u64().map(|i| i as u32);
            if let (Some(show), Some(i)) = (body["showId"].as_str(), sent.filter(|&i| i >= 1)) {
                let layout = (body["layoutId"].as_str().map(String::from))
                    .unwrap_or_else(|| active_layout(show));
                let index = st.land_on.unwrap_or(i - 1);
                st.out = Some((show.to_string(), layout, index));
                st.moves += 1;
            }
            (204, None, Duration::ZERO)
        }
        "clear_slide" => {
            st.out = None;
            (204, None, Duration::ZERO)
        }
        "next_slide" | "previous_slide" if !st.locked => {
            if let Some(out) = st.out.as_mut() {
                out.2 = if action == "next_slide" {
                    out.2 + 1
                } else {
                    out.2.saturating_sub(1)
                };
                st.moves += 1;
            }
            (204, None, Duration::ZERO)
        }
        // A text getter would answer words: the sentinel stands for them.
        _ if getter => (
            200,
            Some(json!({ "action": action, "data": SENTINEL })),
            delay,
        ),
        _ => (204, None, Duration::ZERO),
    }
}
