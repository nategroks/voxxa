//! The operator hotkeys. No key is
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
    // A key injected after a hotkey waits until the physical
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
    // Let go at the last moment: still goes.
    polls.set(0);
    assert_eq!(released_by(held_for(6)).await, Ok(()));
}

#[test]
fn escape_is_never_registered() {
    // The keys are F13, F14 and F20 and nothing else
    // (F15 is not used any more), each bare (no modifier chord),
    // none of them Escape or a key WorshipTools Presenter uses (F6 to F12), and
    // each parses as the plugin will read it.
    use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};
    assert_eq!(HOTKEYS[..], ["F13", "F14", "F20"]);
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
    // STOP and the keys change `Sent`'s STOP and
    // move slides one at a time; none ends
    // the listening session or turns voxxa Off. No route stops it either since
    // `/listen/stop` answers 404 (tests/gate_http.rs).
    // Reading whether a session runs (Next and Back do nothing during the
    // check page) is the one use of the sessions a key may make.
    let hotkeys = code(include_str!("../src/presenters/hotkeys.rs"));
    assert_eq!(hotkeys.matches("sessions").count(), 1);
    let hotkeys = hotkeys.replace("sessions.is_running()", "");
    for gone in [
        "stop_session",
        "stop_listening",
        "sessions",
        "audio",
        "run.store",
    ] {
        assert!(!hotkeys.contains(gone), "a hotkey reaches {gone}");
    }
    // The keys: STOP is code 3; the others step. No key sends HOLD.
    let press = function(&hotkeys, "press");
    assert!(!press.contains("F15"), "F15 is not a key any more");
    assert!(press.contains("Code::F20 => return set_following(&app, 3, 0)"));
    assert!(press.contains("manual_step"));
}

#[test]
fn a_refused_slide_command_of_the_window_is_in_the_log() {
    // The window says what to do, not the slides app's own words: those are in the log only, and so
    // in the help file (`logged`).
    let commands = code(include_str!("../src/commands/mod.rs"));
    for name in ["manual_step", "jump_to_song", "blank_manual"] {
        assert!(
            function(&commands, name).contains("map_err(logged)"),
            "{name}"
        );
    }
}

#[test]
fn the_screen_sends_only_stop() {
    // The Run card's `follow` command
    // takes no argument, so the screen stops following (3) and sends nothing
    // else: no HOLD, no re-arm (4) and none of the watchdog's 5 and 6.
    let commands = code(include_str!("../src/commands/mod.rs"));
    let follow = function(&commands, "follow");
    assert!(follow.contains("fn follow(app: tauri::AppHandle)"));
    assert_eq!(follow.matches("set_following(").count(), 1);
    assert!(follow.contains("set_following(&app, 3, 2)"));
}
