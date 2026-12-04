//! Operator hotkeys (ADR-024 § 6, ADR-034 § 1, FA-58): global keys bound only
//! while Songs is on, for a pedal or a Stream Deck that sends F-keys. F13 Next,
//! F14 Back, F15 HOLD (toggle), F20 STOP FOLLOWING. None stops listening or
//! turns voxxa Off. Never Escape (ADR-025 § 7, C14); never WorshipTools'
//! F6 to F12, nor Ctrl+Alt+arrows. Next and Back inject a key, so they first
//! wait for the physical modifiers to be up (at most 300 ms) or are refused:
//! a key sent while Shift is down reaches the slides app as Shift+Right.

use crate::commands::{manual_step, set_following};
use crate::AppState;
use std::time::Duration;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, ShortcutState::Pressed};

pub const HOTKEYS: [&str; 4] = ["F13", "F14", "F15", "F20"];

const TAKEN: &str = "a hotkey is used by another program: use the buttons";

/// Bind `HOTKEYS` as Songs starts. A key another program holds shows one
/// sentence and Run goes on.
pub fn bind(app: &tauri::AppHandle) {
    let _ = app.global_shortcut().unregister_all();
    let bound = app.global_shortcut().on_shortcuts(HOTKEYS, |app, key, e| {
        if e.state == Pressed {
            tauri::async_runtime::spawn(press(app.clone(), key.key));
        }
    });
    let _ = bound.map_err(|_| app.emit("presenter-error", TAKEN));
}

/// Release the keys as Songs ends.
pub fn unbind(app: &tauri::AppHandle) {
    let _ = app.global_shortcut().unregister_all();
}

async fn press(app: tauri::AppHandle, key: Code) {
    let step = match key {
        Code::F15 => return set_following(&app, 0, 0).await,
        Code::F20 => return set_following(&app, 3, 0).await,
        // The check page binds the keys for its HOLD test; nothing moves during the check (FA-102).
        _ if !app.state::<AppState>().sessions.is_running() => return,
        Code::F13 => 1,
        _ => -1,
    };
    let moved = match released().await {
        Ok(()) => manual_step(&app.state::<AppState>(), &app, step, 0).await,
        refused => refused,
    };
    let _ = moved.map_err(|e| app.emit("presenter-error", e));
}

/// Is Shift, Ctrl, Alt or either Win key physically down?
#[cfg(windows)]
fn modifier_down() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(vk: i32) -> i16;
    }
    // SAFETY: reads the keyboard state only; nothing is sent to any window.
    [0x10, 0x11, 0x12, 0x5B, 0x5C]
        .iter()
        .any(|&vk| unsafe { GetAsyncKeyState(vk) } < 0)
}

/// Off Windows no hotkey injects a key into a slides app (the keystroke
/// driver's focus guard stands alone there).
#[cfg(not(windows))]
fn modifier_down() -> bool {
    false
}

/// Wait up to 300 ms for `down` to be false, polled every 50 ms; the refusal
/// is the sentence the operator sees.
pub async fn released_by(mut down: impl FnMut() -> bool) -> Result<(), String> {
    for _ in 0..6 {
        if !down() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let refused = || "let go of Shift, Ctrl, Alt and Win, then press the key again".to_string();
    (!down()).then_some(()).ok_or_else(refused)
}

async fn released() -> Result<(), String> {
    released_by(modifier_down).await
}
