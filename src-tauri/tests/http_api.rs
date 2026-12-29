//! The local HTTP API refuses web pages (CSRF, DNS
//! rebinding) and always needs a bearer token.

use axum::http::{HeaderMap, HeaderValue, StatusCode};
use voxxa_lib::{authorize, bind_local, resolve_token, state_json, Sent};

const PORT: u16 = 7575;
const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
    let mut h = HeaderMap::new();
    for (name, value) in pairs {
        h.insert(*name, HeaderValue::from_str(value).unwrap());
    }
    h
}

fn check(pairs: &[(&'static str, &str)]) -> Result<(), StatusCode> {
    authorize(&headers(pairs), PORT, TOKEN)
}

#[test]
fn a_blank_token_is_generated_and_a_short_one_refused() {
    let generated = resolve_token(None).unwrap();
    assert_eq!(generated.len(), 32);
    assert!(generated.chars().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(generated, resolve_token(Some("  ".into())).unwrap());
    assert!(resolve_token(Some("short".into())).is_err());
    assert_eq!(resolve_token(Some(TOKEN.into())).unwrap(), TOKEN);
}

#[test]
fn the_token_is_required() {
    let host = ("host", "127.0.0.1:7575");
    let bearer = format!("Bearer {TOKEN}");
    assert_eq!(check(&[host]), Err(StatusCode::UNAUTHORIZED));
    assert_eq!(
        check(&[host, ("authorization", "Bearer wrong-token-wrong-token-wr")]),
        Err(StatusCode::UNAUTHORIZED)
    );
    assert_eq!(check(&[host, ("authorization", &bearer)]), Ok(()));
    let lower = format!("bearer {TOKEN}");
    assert_eq!(
        check(&[("host", "localhost:7575"), ("authorization", &lower)]),
        Ok(())
    );
}

#[test]
fn browser_requests_are_forbidden_even_with_the_token() {
    let auth = format!("Bearer {TOKEN}");
    let auth = ("authorization", auth.as_str());
    // DNS rebinding: the page's own host name reaches 127.0.0.1.
    assert_eq!(
        check(&[("host", "evil.example:7575"), auth]),
        Err(StatusCode::FORBIDDEN)
    );
    assert_eq!(
        check(&[("host", "127.0.0.1:9999"), auth]),
        Err(StatusCode::FORBIDDEN)
    );
    assert_eq!(check(&[auth]), Err(StatusCode::FORBIDDEN));
    // CSRF: a cross-site form or fetch always carries Origin.
    let host = ("host", "127.0.0.1:7575");
    assert_eq!(
        check(&[host, ("origin", "https://evil.example"), auth]),
        Err(StatusCode::FORBIDDEN)
    );
    assert_eq!(
        check(&[host, ("origin", "null"), auth]),
        Err(StatusCode::FORBIDDEN)
    );
}

#[test]
fn state_route_is_numbers_only() {
    // `/state` is six numbers and no text, whatever the
    // flags, the song or the setlist: a Companion button colours from it.
    let mut sent = Sent::default();
    let keys = [
        "following",
        "health",
        "position_uncertain",
        "slide",
        "song",
        "t",
    ];
    let t = 1_764_000_000_000;
    for (song, slide) in [(None, None), (Some(2), Some(9)), (Some(0), None)] {
        for op in [0, 3, 4, 1, 2] {
            sent.follow(op);
            let v = state_json(&sent, (song, slide), 2, t);
            let object = v.as_object().unwrap();
            let mut names: Vec<_> = object.keys().map(String::as_str).collect();
            names.sort();
            assert_eq!(names, keys);
            for (name, value) in object {
                assert!(value.is_number(), "{name} is {value}");
            }
        }
    }
    // The codes: 0 following, 1 holding (the watchdog's), 2 stopped; no setlist is -1.
    let at = |s: &Sent| state_json(s, (None, None), 0, t);
    let mut sent = Sent::default();
    assert_eq!(at(&sent)["following"], 0);
    assert_eq!(at(&sent)["song"], -1);
    sent.follow(5);
    assert_eq!(at(&sent)["following"], 1);
    sent.follow(3);
    assert_eq!(at(&sent)["following"], 2);
    sent.mark_position_uncertain();
    assert_eq!(
        state_json(&sent, (Some(1), Some(5)), 3, t)["position_uncertain"],
        1
    );
    assert_eq!(state_json(&sent, (Some(1), Some(5)), 3, t)["slide"], 5);
    assert_eq!(at(&sent)["health"], 0, "before any check");
    assert_eq!(
        state_json(&sent, (None, None), 3, t)["health"],
        3,
        "the last check's code"
    );
}

/// The listener on the graphics card is a child of voxxa that lives for hours, and Windows gives a child each
/// handle that can be inherited. The API stops and starts again meanwhile, and whoever asked it sees the end.
#[tokio::test]
async fn a_program_that_voxxa_started_keeps_no_socket_of_the_api() {
    use tokio::io::AsyncReadExt;
    let api = bind_local(0).unwrap();
    let port = api.local_addr().unwrap().port();
    let asker = tokio::net::TcpStream::connect(("127.0.0.1", port));
    let (asker, answerer) = tokio::join!(asker, api.accept());
    let (mut asker, (answerer, _)) = (asker.unwrap(), answerer.unwrap());
    // The program itself, not a shell around it: ending a shell leaves its child.
    let (name, args) = if cfg!(windows) {
        ("ping", &["-n", "30", "127.0.0.1"][..])
    } else {
        ("sleep", &["30"][..])
    };
    let mut child = std::process::Command::new(name);
    // With pipes, as the listener has them: they are what makes Windows hand the handles on.
    let child = child.args(args).stdout(std::process::Stdio::piped());
    let mut child = child.spawn().unwrap();
    drop((api, answerer));
    let mut byte = [0];
    let end = asker.read(&mut byte);
    let end = tokio::time::timeout(std::time::Duration::from_secs(5), end).await;
    let again = bind_local(port).map(drop);
    let _ = child.kill();
    let _ = child.wait();
    assert!(again.is_ok(), "{again:?}");
    assert!(end.is_ok(), "the child holds the connection");
}
