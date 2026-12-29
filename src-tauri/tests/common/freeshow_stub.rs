//! An in-process FreeShow 1.6.7 REST stub: `std::net` only,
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
//!   from made-up words in the shapes of `types/Show.ts:18-64`,
//!   `:89-112` and `:320-327`: parents with `children`, one
//!   disabled layout entry (and those a test names), one slide over 3 lines, one
//!   formatter stamp; `get_show_layout` gives the same mark in each ref's `data`.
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
/// of, its lines). Made-up words under the titles of `get_shows.json`: no song's
/// words belong in this repository.
type Lines = (&'static str, Option<usize>, &'static [&'static str]);
const SONG_A: &[Lines] = &[
    (
        "Verse 1",
        None,
        &[
            "Iguronu ovivareko fivase jax mimeguyu eseku gefebite",
            "Ulukodu mifatot omojopog yoyuti nidedole apodu ixe",
        ],
    ),
    (
        "Verse 1",
        None,
        &[
            "Akoyi belileno ketez uza, bidir ugayavise ove jave",
            "Mavivez ziz jax ove duzisulan uza, tigaf odapobub",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "'Ixe sekiyorok iqa umekelape iji odapobub, uqij iduketul",
            "Atipereg fupinaba odapobub vejujaz gusef balayelel, epufe ziz",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "Erisi aketip evu aqi ojo xuj pigazu",
            "Tefivi fupinaba xuj uqu exaz xuj",
        ],
    ),
];
/// A formatted song: the second and fourth slides are children of the first
/// and third, so the flattened layout has four entries from two parents.
const SONG_B: &[Lines] = &[
    (
        "Verse 1",
        None,
        &[
            "Ixe ajasa ove, fobezi alobe ideday agodej ziz",
            "Ove konazome aqi ovosayo uladopa natiku edajimi iqa xuj evu fabevukuf",
        ],
    ),
    (
        "Verse 1",
        Some(0),
        &[
            "Aqi iji, xuj uza ove zurema lakoves amepej nudodo ziz dakakama",
            "Ojo fuboguj domabib aqi xuvu zurema uqu orezem",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "Evu kuned ejesog poromugu atuzoleli, ijaz zurema zadotize",
            "Eseji usume uqu iji evu xuj uqu ove veza dakakama",
        ],
    ),
    (
        "Verse 2",
        Some(2),
        &[
            "Xuj aqi nonepiv uqu iqa amanefipi ojo akolora",
            "Azaz kiyalog, orezem ojo ofunoseta mokulila dakakama ojo joqo iqa",
        ],
    ),
];
/// An unformatted song: a refrain (a chorus by its first word), a 4-line slide
/// (over the 3-line standard) and a disabled last entry.
const SONG_C: &[Lines] = &[
    (
        "Verse 1",
        None,
        &[
            "Abisa ukudo omiyo ove ronabubo azeq, ipuna zesag buteb bafevarar",
            "Qova iqa tavavi, iji jax odibadako zalojom",
        ],
    ),
    (
        "Verse 1",
        None,
        &[
            "Ilapusejo xuj imibede ojo, vavu tiyaru serobu evu jax umelo",
            "Ivij avoj ziz uza iqa esizonisa eqeq, xuj aqi ixe",
        ],
    ),
    (
        "Refrain",
        None,
        &[
            "Uqu uza volufuv upeyajo ove sejepubeg",
            "Uqu uza, uqu uza volufuv upeyajo ove sejepubeg",
        ],
    ),
    (
        "Verse 2",
        None,
        &[
            "Ivadogob ekagaputi urunad fulamu azomubodu ijej igade mebum eginu",
            "Gitazuy buteb ove xuj eragu ove ixe uza",
            "Uza ebasudidu ofoyigom zokif zava tifutulin uqu vuvo axoq marifeg",
            "Godegipo lilabunu, kosadi egipiva agujer buteb jax",
        ],
    ),
    (
        "Refrain",
        None,
        &[
            "Uqu uza volufuv upeyajo ove sejepubeg",
            "Uqu uza, uqu uza volufuv upeyajo ove sejepubeg",
        ],
    ),
];

fn show_lines(show: &str) -> &'static [Lines] {
    match show {
        SHOW_B => SONG_B,
        SHOW_C | "e5f6a7b8c9d" => SONG_C,
        _ => SONG_A,
    }
}

/// `get_show`'s reply for `show`: the fixture's shape with the slides and the
/// active layout filled from the lines table (`n` entries when the layout length
/// is overridden, all parents then; else the table, children as children), the
/// sentinel in `meta` and every `notes`, the stamp on `SHOW_B`, one more line on
/// the first slide when `extra_line` names this show, and the marks of [`State::is_off`].
fn show_body(show: &str, n: Option<usize>, extra_line: bool, off: impl Fn(usize) -> bool) -> Value {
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
            None if off(i) => refs.push(json!({ "id": id, "disabled": true })),
            None => refs.push(json!({ "id": id })),
        }
        slides.insert(id, slide);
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
    /// Requests with these actions are in, and their answers wait until the list is empty.
    pub holds: Vec<&'static str>,
    /// Getters answer this late once `moves` reached `delay_from_move`; a move that a locked output
    /// drops counts too.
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
    /// FreeShow after the set was built).
    pub extra_line: Option<String>,
    /// Slides switched off in FreeShow: (show id, 0-based index). The third show's last one is too.
    /// Not for a child slide, whose mark FreeShow keeps elsewhere.
    pub off: Vec<(&'static str, usize)>,
    /// `get_show` answers this show's data for any id (a show
    /// with every case `ref()` handles).
    pub show: Option<Value>,
    /// FreeShow closed after connect: every request is recorded and dropped
    /// unanswered.
    pub down: bool,
    /// Every request that passes the password check answers this status and
    /// no body (the probe line: a 204, a 500).
    pub status: Option<u16>,
    /// FreeShow quit: set by `Stub::close`, after which nothing listens.
    pub closed: bool,
    /// A select (`index_select_slide`) or a clear (`clear_slide`) changes the output at once
    /// and its reply waits until this is cleared: voxxa's own send in flight.
    pub held: bool,
    /// How many more `get_output` requests answer only after 1.5 s, past the 750 ms read
    /// (`usize::MAX`: every one); every other request answers as usual.
    pub silent: usize,
    /// The next `get_output` answers show these, in order, whatever is up: FreeShow has accepted a
    /// move and still shows what was there before. One that is late uses none up.
    pub reads: Vec<Option<(String, String, u32)>>,
    /// Every request of these actions is answered only after voxxa has stopped waiting for it (3 s).
    pub slow: Vec<&'static str>,
    /// The next request of each of these actions is dropped unanswered, once.
    pub misses: Vec<&'static str>,
    /// Shows added or renamed since FreeShow opened: (show id, its name now), over `get_shows.json`.
    pub names: Vec<(&'static str, &'static str)>,
    pub requests: Vec<Request>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            password: None,
            locked: false,
            holds: Vec::new(),
            delay: Duration::ZERO,
            delay_from_move: usize::MAX,
            moves: 0,
            out: Some((SHOW_A.into(), LAYOUT_A.into(), 0)),
            land_on: None,
            layout_len: None,
            extra_line: None,
            off: Vec::new(),
            show: None,
            down: false,
            status: None,
            closed: false,
            held: false,
            silent: 0,
            reads: Vec::new(),
            slow: Vec::new(),
            misses: Vec::new(),
            names: Vec::new(),
            requests: Vec::new(),
        }
    }
}

/// A layout ref per slide, as `getLayoutRef` builds them (`types/Show.ts:180-194`):
/// ids, indices and flags, never text. The fixture holds the shape.
fn layout_refs(show: &str, n: usize, off: impl Fn(usize) -> bool) -> Value {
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
            if off(i) {
                r["data"]["disabled"] = true.into();
            }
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
    fn is_off(&self, show: &str, i: usize) -> bool {
        let last = self.layout_len.is_none() && show_lines(show) == SONG_C;
        last && i + 1 == SONG_C.len() || self.off.contains(&(show, i))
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
    /// FreeShow quits (the probe line): the port stops listening, so a new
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
    while state.lock().unwrap().holds.iter().any(|a| *a == action) {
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
    let missed = (st.misses.iter()).position(|a| body["action"] == *a);
    if missed.map(|i| st.misses.remove(i)).is_some() || st.down {
        return (0, None, Duration::ZERO);
    }
    if st.password.is_some() && bearer != st.password {
        let reply = serde_json::from_str(UNAUTHORIZED).unwrap();
        return (401, Some(reply), Duration::ZERO);
    }
    if let Some(status) = st.status {
        return (status, None, Duration::ZERO);
    }
    let delay = if st.slow.iter().any(|a| body["action"] == *a) {
        Duration::from_millis(3200)
    } else if st.moves >= st.delay_from_move {
        st.delay
    } else {
        Duration::ZERO
    };
    let action = body["action"].as_str().unwrap_or("");
    let getter = action.starts_with("get_");
    match action {
        "get_output" => {
            let mut reply: Value = serde_json::from_str(GET_OUTPUT).unwrap();
            let shown = match st.silent == 0 && !st.reads.is_empty() {
                true => st.reads.remove(0),
                false => st.out.clone(),
            };
            reply["data"] = match &shown {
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
        "get_shows" => {
            let mut reply: Value = serde_json::from_str(GET_SHOWS).unwrap();
            for (id, name) in &st.names {
                reply["data"][id] = json!({ "name": name, "category": null });
            }
            (200, Some(reply), delay)
        }
        "get_show_layout" => {
            let show = body["id"].as_str().unwrap_or("");
            let n = st.layout_len.unwrap_or(show_lines(show).len());
            let refs = layout_refs(show, n, |i| st.is_off(show, i));
            (200, Some(refs), delay)
        }
        "get_show" if st.show.is_some() => {
            let data = st.show.clone();
            let reply = json!({ "action": action, "id": body["id"], "data": data });
            (200, Some(reply), delay)
        }
        "get_show" => {
            let show = body["id"].as_str().unwrap_or("");
            let extra = st.extra_line.as_deref() == Some(show);
            let body = show_body(show, st.layout_len, extra, |i| st.is_off(show, i));
            (200, Some(body), delay)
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
        "index_select_slide" | "next_slide" | "previous_slide" if st.locked => {
            st.moves += 1;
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
