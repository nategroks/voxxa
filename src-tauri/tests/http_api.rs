//! Q2-13 (audit 10): the local HTTP API refuses web pages (CSRF, DNS
//! rebinding) and always needs a bearer token.

use axum::http::{HeaderMap, HeaderValue, StatusCode};
use voxxa_lib::{authorize, resolve_token, state_json, Sent};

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
    // V13a, ADR-034 § 1: `/state` is six numbers and no text, whatever the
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
    // The codes: 0 following, 1 holding, 2 stopped; no setlist is -1.
    let at = |s: &Sent| state_json(s, (None, None), 0, t);
    let mut sent = Sent::default();
    assert_eq!(at(&sent)["following"], 0);
    assert_eq!(at(&sent)["song"], -1);
    sent.follow(1);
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

#[test]
fn the_new_routes_need_the_token_and_stay_on_loopback() {
    // Every handler opens with `check_token` (the guard above, shared by all
    // routes), so the pause, resume, panic and state routes answer 401 without
    // the token, 403 to a browser and 204 or 200 with it. The listener binds
    // 127.0.0.1 only; the server code names no other address.
    let src = include_str!("../src/http_api/mod.rs");
    for handler in ["async fn get_state(", "async fn follow(", "async fn step("] {
        let body = &src[src.find(handler).unwrap()..];
        let first = body
            .lines()
            .position(|l| l.contains("check_token"))
            .unwrap();
        assert!(first <= 4, "{handler} checks the token first");
    }
    assert!(src.contains("SocketAddr::from(([127, 0, 0, 1], port))"));
    let code = src.lines().filter(|l| !l.trim_start().starts_with("//"));
    assert!(code.clone().all(|l| !l.contains("0.0.0.0")));
    let bearer = format!("Bearer {TOKEN}");
    let host = ("host", "127.0.0.1:7575");
    assert_eq!(check(&[host]), Err(StatusCode::UNAUTHORIZED));
    assert_eq!(check(&[host, ("authorization", &bearer)]), Ok(()));
    assert_eq!(
        check(&[
            host,
            ("origin", "https://evil.example"),
            ("authorization", &bearer)
        ]),
        Err(StatusCode::FORBIDDEN)
    );
}
