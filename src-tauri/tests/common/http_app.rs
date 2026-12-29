//! An app with an HTTP remote, for the drivers that ask one (OpenSong, OpenLP, ProPresenter 7.9), and the
//! helpers that connect a driver to it. No real app, no song.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use voxxa_lib::{make_controller, CtlError};
use voxxa_lib::{PresentationController, PresenterConfig, PresenterKind};

/// OpenSong's own status XML, as its API page gives it (opensong.org/development/api): no presentation
/// runs, as before a service, and one that does.
pub const OPENSONG_IDLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<response resource="presentation" action="status"><presentation running="0"/></response>"#;
pub const OPENSONG_SHOWS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<response resource="presentation" action="status"><presentation running="1"><screen mode="N">normal</screen><slide itemnumber="1"><name>n</name><title>t</title></slide></presentation></response>"#;

/// What the HTTP stand-in does with the next request.
#[derive(Clone, Copy)]
pub enum Reply {
    With(u16, &'static str),
    /// The app does it, and says so only after this long.
    After(Duration, &'static str),
    /// An OpenSong that says nothing for this long.
    Slow(Duration),
    /// An OpenSong that sends its headers at once and its XML only after this long.
    SlowBody(Duration),
}

/// An app with an HTTP remote: one reply for every path, and the asks it got (method, path, and whether a key came with it).
pub struct Http {
    pub addr: SocketAddr,
    reply: Arc<Mutex<Option<Reply>>>,
    asks: Arc<Mutex<Vec<String>>>,
}

impl Http {
    pub fn start(reply: Reply) -> Http {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = listener.local_addr().unwrap();
        let reply = Arc::new(Mutex::new(Some(reply)));
        let asks = Arc::new(Mutex::new(Vec::new()));
        let (now, seen) = (reply.clone(), asks.clone());
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let Some(reply) = *now.lock().unwrap() else {
                    break; // the listener drops: the port is closed
                };
                let seen = seen.clone();
                thread::spawn(move || serve(stream, reply, &seen));
            }
        });
        Http { addr, reply, asks }
    }
    pub fn now(&self, reply: Reply) {
        *self.reply.lock().unwrap() = Some(reply);
    }
    /// The app quits: a new connection is refused.
    pub fn quit(&self) {
        *self.reply.lock().unwrap() = None;
        let _ = TcpStream::connect(self.addr);
        while TcpStream::connect_timeout(&self.addr, Duration::from_millis(100)).is_ok() {
            thread::sleep(Duration::from_millis(10));
        }
    }
    pub fn asks(&self) -> Vec<String> {
        self.asks.lock().unwrap().clone()
    }
}

fn serve(mut stream: TcpStream, reply: Reply, asks: &Mutex<Vec<String>>) {
    let mut ask = String::new();
    let mut key = "";
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    while reader.read_line(&mut line).unwrap_or(0) > 0 && line != "\r\n" {
        if ask.is_empty() {
            ask = line.rsplit_once(' ').map_or("", |(a, _)| a).to_string();
        }
        if line.to_lowercase().starts_with("authorization: basic ") {
            key = " with a key";
        }
        line.clear();
    }
    if ask.is_empty() {
        return; // `quit`'s own look at the port
    }
    asks.lock().unwrap().push(format!("{ask}{key}"));
    let (status, body, before, between) = match reply {
        Reply::With(status, body) => (status, body, Duration::ZERO, Duration::ZERO),
        Reply::After(wait, body) => (200, body, wait, Duration::ZERO),
        Reply::Slow(wait) => (200, OPENSONG_IDLE, wait, Duration::ZERO),
        Reply::SlowBody(wait) => (200, OPENSONG_IDLE, Duration::ZERO, wait),
    };
    let len = body.len();
    let head = format!("HTTP/1.1 {status} x\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n");
    thread::sleep(before);
    let _ = stream.write_all(head.as_bytes());
    thread::sleep(between);
    let _ = stream.write_all(body.as_bytes());
}

pub type Driver = Box<dyn PresentationController>;

pub async fn connected(kind: PresenterKind, addr: SocketAddr, password: Option<&str>) -> Driver {
    let (d, said) = connect(kind, addr, password).await;
    said.unwrap();
    d
}

/// A new driver, and what its `connect` said.
pub async fn connect(
    kind: PresenterKind,
    addr: SocketAddr,
    password: Option<&str>,
) -> (Driver, Result<(), CtlError>) {
    let mut d = make_controller(kind);
    let cfg = PresenterConfig {
        host: Some(addr.ip().to_string()),
        port: Some(addr.port()),
        password: password.map(String::from),
        ..Default::default()
    };
    let said = d.connect(cfg).await;
    (d, said)
}
