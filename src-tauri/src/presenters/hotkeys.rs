//! Operator hotkeys: global keys bound only
//! while Songs is on, for a pedal or a Stream Deck that sends F-keys. F13 Next,
//! F14 Back, F20 STOP. F15 is not used any more. None stops
//! listening or turns voxxa Off. Never Escape; never WorshipTools'
//! F6 to F12, nor Ctrl+Alt+arrows. Next and Back inject a key, so they first
//! wait for the physical modifiers to be up (at most 300 ms) or are refused:
//! a key sent while Shift is down reaches the slides app as Shift+Right.

use crate::commands::{manual_step, set_following};
use crate::AppState;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, ShortcutState::Pressed};

pub const HOTKEYS: [&str; 3] = ["F13", "F14", "F20"];

const TAKEN: &str = "a hotkey is used by another program: use the buttons";

/// Bind `HOTKEYS` as Songs starts. A key another program holds shows one
/// sentence and Run goes on. Bound already (F20 registered), it changes nothing, so a start inside
/// a running session leaves no instant unbound.
pub fn bind(app: &tauri::AppHandle) {
    // Linux has other names for these keys (F20 turns the microphone off there): none is bound, and no
    // sentence blames another program.
    if cfg!(target_os = "linux") || app.global_shortcut().is_registered("F20") {
        return;
    }
    let _ = app.global_shortcut().unregister_all();
    let bound = app.global_shortcut().on_shortcuts(HOTKEYS, |app, key, e| {
        if e.state == Pressed {
            tauri::async_runtime::spawn(press(app.clone(), key.key));
        }
    });
    let _ = bound.map_err(|_| app.emit("presenter-error", TAKEN));
}

/// Release the keys as Songs ends, unless a start is in progress ([`release`]).
pub fn unbind(app: &tauri::AppHandle) {
    release(|| {
        let _ = app.global_shortcut().unregister_all();
    });
}

/// A start keeps the keys bound from right after `admit` to its return.
pub fn keep(app: &tauri::AppHandle) -> Keep {
    hold(|| bind(app))
}

/// A start in progress: from its noted count to its return the keys stay
/// bound, so an F20 press anywhere in it reaches STOP. One mark for the process.
static KEPT: Mutex<bool> = Mutex::new(false);

/// The mark, while a start holds it; it clears when this drops, on every path of the start.
pub struct Keep(());

impl Drop for Keep {
    fn drop(&mut self) {
        *KEPT.lock().unwrap_or_else(PoisonError::into_inner) = false;
    }
}

/// Sets the mark, then runs `bind`. It waits only for a release already unregistering under the
/// mark's lock, so no release lands after this bind.
pub fn hold(bind: impl FnOnce()) -> Keep {
    *KEPT.lock().unwrap_or_else(PoisonError::into_inner) = true;
    bind();
    Keep(())
}

/// Runs `unregister_all` under the mark's lock, only while no start holds the mark. It never
/// waits: with the lock busy it does nothing (a command without `async` runs on the main thread,
/// where the plugin also runs every unregister).
pub fn release(unregister_all: impl FnOnce()) {
    if let Ok(kept) = KEPT.try_lock() {
        if !*kept {
            unregister_all();
        }
    }
}

async fn press(app: tauri::AppHandle, key: Code) {
    let step = match key {
        Code::F20 => return set_following(&app, 3, 0).await,
        // The check page binds the keys for its key test; nothing moves during the check.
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
