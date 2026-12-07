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
//! - a reply delay after N moves, for the verify timeout;
//! - `get_show` answers the whole show (`actions/apiGet.ts:16-19`), built here
//!   from public-domain hymn lines in the shapes of `types/Show.ts:18-64`,
//!   `:89-112` and `:320-327`: parents with `children` (ADR-038, V17a), one
//!   disabled layout entry, one slide over 3 lines, one formatter stamp.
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
pub const GET_SHOW: &str = include_str!("../fixtures/freeshow/get_show.json");
pub const UNAUTHORIZED: &str = include_str!("../fixtures/freeshow/unauthorized.json");
/// The formatter's stamp hash planted on the one formatted show (`SHOW_B`).
pub const STAMP: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";

/// One layout slide of a stub show: (group label, the parent slot it is a child
/// of, its lines). Public-domain hymns only (Newton 1779; Hull's 1912 translation;
/// Spafford 1873), the titles of `get_shows.json`; never a licensed lyric.
type Lines = (&'static str, Option<usize>, &'static [&'static str]);
const AMAZING_GRACE: &[Lines] = &[
    (
        "Verse 1",
        None,
        &[
            "Amazing grace! How sweet the sound",
            "That saved a wretch like me!",
        ],
    ),
    (
        "Verse 1",
        None,
        &[
            "I once was lost, but now am found;",
            "Was blind, but now I see.",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "'Twas grace that taught my heart to fear,",
            "And grace my fears relieved;",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "How precious did that grace appear",
            "The hour I first believed.",
        ],
    ),
];
/// A formatted song (W7): the second and fourth slides are children of the first
/// and third, so the flattened layout has four entries from two parents.
const BE_THOU_MY_VISION: &[Lines] = &[
    (
        "Verse 1",
        None,
        &[
            "Be Thou my Vision, O Lord of my heart;",
            "Naught be all else to me, save that Thou art.",
        ],
    ),
    (
        "Verse 1",
        Some(0),
        &[
            "Thou my best Thought, by day or by night,",
            "Waking or sleeping, Thy presence my light.",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "Be Thou my Wisdom, and Thou my true Word;",
            "I ever with Thee and Thou with me, Lord;",
        ],
    ),
    (
        "Verse 2",
        Some(2),
        &[
            "Thou my great Father, I Thy true son;",
            "Thou in me dwelling, and I with Thee one.",
        ],
    ),
];
/// An unformatted song: a refrain (a chorus by its first word), a 4-line slide
/// (over the 3-line standard, FA-119) and a disabled last entry.
const IT_IS_WELL: &[Lines] = &[
    (
        "Verse 1",
        None,
        &[
            "When peace, like a river, attendeth my way,",
            "When sorrows like sea billows roll;",
        ],
    ),
    (
        "Verse 1",
        None,
        &[
            "Whatever my lot, Thou hast taught me to say,",
            "It is well, it is well with my soul.",
        ],
    ),
    (
        "Refrain",
        None,
        &[
            "It is well with my soul,",
            "It is well, it is well with my soul.",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "Though Satan should buffet, though trials should come,",
            "Let this blest assurance control,",
            "That Christ hath regarded my helpless estate,",
            "And hath shed His own blood for my soul.",
        ],
    ),
    (
        "Refrain",
        None,
        &[
            "It is well with my soul,",
            "It is well, it is well with my soul.",
        ],
    ),
];

fn show_lines(show: &str) -> &'static [Lines] {
    match show {
        SHOW_B => BE_THOU_MY_VISION,
        SHOW_C | "e5f6a7b8c9d" => IT_IS_WELL,
        _ => AMAZING_GRACE,
    }
}

/// `get_show`'s reply for `show`: the fixture's shape with the slides and the
/// active layout filled from the lines table (`n` entries when the layout length
/// is overridden, all parents then; else the table, children as children), the
/// sentinel in `meta` and every `notes`, the stamp on `SHOW_B`, and one more
/// line on the first slide when `extra_line` names this show.
fn show_body(show: &str, n: Option<usize>, extra_line: bool) -> Value {
    let mut body: Value = serde_json::from_str(GET_SHOW).unwrap();
    let layout = active_layout(show);
    let table = show_lines(show);
    let entries: Vec<Lines> = match n {
        Some(n) => (0..n)
            .map(|i| (table[i % table.len()].0, None, table[i % table.len()].2))
            .collect(),
        None => table.to_vec(),
    };
    let mut slides = serde_json::Map::new();
    let mut refs: Vec<Value> = Vec::new();
    for (i, (group, parent, lines)) in entries.iter().enumerate() {
        let id = format!("s{i}x{show}");
        let mut lines: Vec<&str> = lines.to_vec();
        if extra_line && i == 0 {
            lines.push(lines[0]);
        }
        let lines: Vec<Value> = (lines.iter())
            .map(|l| json!({ "align": "", "text": [{ "value": l, "style": "" }] }))
            .collect();
        let item = json!({ "style": "", "lines": lines });
        let mut slide = json!({ "group": group, "color": null, "settings": {}, "notes": SENTINEL, "items": [item] });
        match parent {
            Some(p) => {
                slide["group"] = Value::Null;
                let parent = slides.get_mut(&format!("s{p}x{show}")).unwrap();
                let kids = parent["children"].as_array_mut();
                match kids {
                    Some(k) => k.push(id.clone().into()),
                    None => parent["children"] = json!([id]),
                }
            }
            None => refs.push(json!({ "id": id })),
        }
        slides.insert(id, slide);
    }
    if n.is_none() && show_lines(show) == IT_IS_WELL {
        refs.last_mut().unwrap()["disabled"] = true.into();
    }
    if show == SHOW_B {
        body["data"]["meta"]["voxxaFormat"] = json!({ "v": 1, "hash": STAMP });
    }
    body["id"] = show.into();
    body["data"]["settings"]["activeLayout"] = layout.clone().into();
    body["data"]["slides"] = Value::Object(slides);
    body["data"]["layouts"] =
        json!({ layout: { "name": "Default", "notes": SENTINEL, "slides": refs } });
    body
}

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
    /// Slides in every show's active layout (`get_show_layout` and `get_show`);
    /// `None` is the setlist's counts (4, 4, 5).
    pub layout_len: Option<usize>,
    /// This show's first slide carries one more line from now on (an edit in
    /// FreeShow after the set was built, ADR-038 row 7).
    pub extra_line: Option<String>,
    /// `get_show` answers this show's data for any id (the V17a review's show
    /// with every case `ref()` handles).
    pub show: Option<Value>,
    /// FreeShow closed after connect: every request is recorded and dropped
    /// unanswered.
    pub down: bool,
    /// Every request that passes the password check answers this status and
    /// no body (T-03's probe line: a 204, a 500).
    pub status: Option<u16>,
    /// FreeShow quit: set by `Stub::close`, after which nothing listens.
    pub closed: bool,
    /// T-06: a select (`index_select_slide`) or a clear (`clear_slide`) changes the output at once
    /// and its reply waits until this is cleared: voxxa's own send in flight.
    pub held: bool,
    /// T-06: how many more `get_output` requests answer only after 1.5 s, past the 750 ms read
    /// (`usize::MAX`: every one); every other request answers as usual.
    pub silent: usize,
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
            extra_line: None,
            show: None,
            down: false,
            status: None,
            closed: false,
            held: false,
            silent: 0,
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
                if shared.lock().unwrap().closed {
                    break; // the listener drops: the port is closed
                }
                let shared = shared.clone();
                thread::spawn(move || serve(stream, &shared));
            }
        });
        Stub { addr, state }
    }
    /// FreeShow quits (T-03's probe line): the port stops listening, so a new
    /// connection is refused. One connection wakes the accept loop to close it.
    pub fn close(&self) {
        self.state.lock().unwrap().closed = true;
        let _ = TcpStream::connect(self.addr);
        let wait = Duration::from_millis(100);
        while TcpStream::connect_timeout(&self.addr, wait).is_ok() {
            thread::sleep(Duration::from_millis(10));
        }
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
    let action = request.action();
    let send = action == "index_select_slide" || action == "clear_slide";
    let (status, reply, delay) = respond(state, request);
    if status == 0 {
        return;
    }
    while send && state.lock().unwrap().held {
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(delay);
    let text = reply.map(|v| v.to_string()).unwrap_or_default();
    let status = match status {
        200 => "200 OK",
        204 => "204 No Content",
        500 => "500 Internal Server Error",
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
    if st.down {
        return (0, None, Duration::ZERO);
    }
    if st.password.is_some() && bearer != st.password {
        let reply = serde_json::from_str(UNAUTHORIZED).unwrap();
        return (401, Some(reply), Duration::ZERO);
    }
    if let Some(status) = st.status {
        return (status, None, Duration::ZERO);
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
            let late = Duration::from_millis(1500);
            let delay = if st.silent > 0 { late } else { delay };
            if st.silent != usize::MAX {
                st.silent = st.silent.saturating_sub(1);
            }
            (200, Some(reply), delay)
        }
        "get_shows" => (200, Some(serde_json::from_str(GET_SHOWS).unwrap()), delay),
        "get_show_layout" => {
            let show = body["id"].as_str().unwrap_or("");
            let n = st.layout_len.unwrap_or(show_lines(show).len());
            (200, Some(layout_refs(show, n)), delay)
        }
        "get_show" if st.show.is_some() => {
            let data = st.show.clone();
            let reply = json!({ "action": action, "id": body["id"], "data": data });
            (200, Some(reply), delay)
        }
        "get_show" => {
            let show = body["id"].as_str().unwrap_or("");
            let extra = st.extra_line.as_deref() == Some(show);
            (200, Some(show_body(show, st.layout_len, extra)), delay)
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
