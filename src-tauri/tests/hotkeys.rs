//! V13a: the operator hotkeys (ADR-024 § 6, ADR-034 § 1, FA-58). No key is
//! registered and no key is pressed: the list, the modifier wait and the
//! source of the key and route handlers are checked as data.

use std::cell::Cell;
use std::str::FromStr;
use voxxa_lib::hotkeys::{released_by, HOTKEYS};

/// The code lines of a source file: no comment lines.
fn code(src: &str) -> String {
    (src.lines())
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of `async fn name(` up to the next top-level item.
fn function<'a>(src: &'a str, name: &str) -> &'a str {
    let start = src.find(&format!("fn {name}(")).unwrap();
    let rest = &src[start..];
    &rest[..rest.find("\n}").unwrap()]
}

/// A keyboard whose modifier is down for the first `n` looks.
fn held(polls: &Cell<usize>, n: usize) -> impl FnMut() -> bool + '_ {
    move || {
        polls.set(polls.get() + 1);
        polls.get() <= n
    }
}

#[tokio::test]
async fn hotkey_waits_for_modifier_release() {
    // ADR-024 § 6: a key injected after a hotkey waits until the physical
    // modifiers are up (at most 300 ms) or is refused. A fake keyboard stands
    // in for GetAsyncKeyState.
    let polls = Cell::new(0);
    let held_for = |n: usize| held(&polls, n);
    // Nothing held: no wait.
    assert_eq!(released_by(held_for(0)).await, Ok(()));
    assert_eq!(polls.get(), 1);
    // Held for two polls (100 ms), then let go: the key goes.
    polls.set(0);
    let started = std::time::Instant::now();
    assert_eq!(released_by(held_for(2)).await, Ok(()));
    assert_eq!(polls.get(), 3);
    assert!(started.elapsed() >= std::time::Duration::from_millis(100));
    // Held past 300 ms: refused, with a sentence, after about 300 ms.
    polls.set(0);
    let started = std::time::Instant::now();
    let refused = released_by(held_for(usize::MAX)).await.unwrap_err();
    assert!(refused.contains("let go of Shift"), "{refused}");
    assert!(started.elapsed() >= std::time::Duration::from_millis(300));
    assert!(started.elapsed() < std::time::Duration::from_millis(1000));
    // Let go on the last look: still goes.
    polls.set(0);
    assert_eq!(released_by(held_for(6)).await, Ok(()));
}

#[test]
fn escape_is_never_registered() {
    // ADR-025 § 7, C14, FA-58: the keys are F13, F14, F15 and F20 and nothing
    // else, each bare (no modifier chord), none of them Escape or a key
    // WorshipTools Presenter uses (F6 to F12), and each parses as the plugin
    // will read it.
    use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};
    assert_eq!(HOTKEYS, ["F13", "F14", "F15", "F20"]);
    let forbidden = [
        Code::Escape,
        Code::F6,
        Code::F7,
        Code::F8,
        Code::F9,
        Code::F10,
        Code::F11,
        Code::F12,
        Code::ArrowLeft,
        Code::ArrowRight,
        Code::ArrowUp,
        Code::ArrowDown,
    ];
    for name in HOTKEYS {
        let key = Shortcut::from_str(name).unwrap();
        assert_eq!(key.mods, Modifiers::empty(), "{name} is a bare key");
        assert!(!forbidden.contains(&key.key), "{name} is not allowed");
    }
    // The source holds no other registration: one `on_shortcuts` over the list.
    let src = code(include_str!("../src/presenters/hotkeys.rs"));
    assert_eq!(src.matches("on_shortcut").count(), 1);
    assert_eq!(src.matches("register(").count(), 0);
    assert!(!src.to_lowercase().contains("escape"), "no Escape anywhere");
    let all = code(include_str!("../src/commands/mod.rs"));
    assert!(!all.contains("global_shortcut().on_shortcut"));
}

#[test]
fn no_route_or_hotkey_stops_listening() {
    // ADR-024 § 6, ADR-034 § 1: HOLD, Resume, STOP FOLLOWING and the keys
    // change the two flags in `Sent` and move slides one at a time; none ends
    // the listening session or turns voxxa Off. The one route that stops it is
    // `/listen/stop`, which the three new routes do not reach.
    // Reading whether a session runs (Next and Back do nothing during the
    // check page, FA-102) is the one use of the sessions a key may make.
    let hotkeys = code(include_str!("../src/presenters/hotkeys.rs"));
    assert_eq!(hotkeys.matches("sessions").count(), 1);
    let hotkeys = hotkeys.replace("sessions.is_running()", "");
    let routes = code(include_str!("../src/http_api/mod.rs"));
    for gone in [
        "stop_session",
        "stop_listening",
        "sessions",
        "audio",
        "run.store",
    ] {
        assert!(!hotkeys.contains(gone), "a hotkey reaches {gone}");
        assert!(!function(&routes, "follow").contains(gone), "{gone}");
        assert!(!function(&routes, "get_state").contains(gone), "{gone}");
    }
    assert_eq!(
        routes.matches("stop_session").count(),
        1,
        "only /listen/stop"
    );
    assert!(function(&routes, "post_listen_stop").contains("stop_session"));
    for (path, op) in [("pause", 1), ("resume", 2), ("panic", 3)] {
        let at = routes.find(&format!("\"/api/v1/{path}\"")).unwrap();
        assert!(routes[at..]
            .lines()
            .next()
            .unwrap()
            .contains(&format!("follow(s, h, {op})")));
    }
    // The keys: HOLD toggles (code 0) and STOP is code 3; the others step.
    let press = function(&hotkeys, "press");
    assert!(press.contains("Code::F15 => return set_following(&app, 0, 0)"));
    assert!(press.contains("Code::F20 => return set_following(&app, 3, 0)"));
    assert!(press.contains("manual_step"));
}

#[test]
fn the_screen_sends_only_hold_and_stop() {
    // V14 review, finding 3: the Run card's `follow` command takes a bool, so the
    // screen toggles HOLD (code 0) or stops following (3) and sends nothing else:
    // no re-arm (4 is Off then Songs) and none of the watchdog's 5 and 6.
    let commands = code(include_str!("../src/commands/mod.rs"));
    let follow = function(&commands, "follow");
    assert!(follow.contains("fn follow(app: tauri::AppHandle, stop: bool)"));
    assert_eq!(follow.matches("set_following(").count(), 1);
    assert!(follow.contains("set_following(&app, 3 * u8::from(stop), 2)"));
}
