//! The top-right flags (T-33, API-37): one `flag` event per change of state, built only here, so the
//! words live in one place. The GUI (`src/flags/`) shows what arrives and holds the button labels.
//! Tests: `tests/flags.rs` (TS-33-1).

use crate::commands::GuiEvent;
use serde::Serialize;

/// The longest `text` and `detail`, in characters: the one source of the limits. The constructors
/// are the only producers and stay inside them; the GUI does not copy them and shows text whole.
pub const MAX_TEXT: usize = 160;
pub const MAX_DETAIL: usize = 240;

/// A `cause` or an `action`: a fixed word, or absent from the payload (never null).
type Tag = Option<&'static str>;

/// One top-right flag.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Flag {
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Tag,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Tag,
}

/// Every flag voxxa sends has a detail; `Flag.detail` stays optional in the contract (API-37).
fn flag(kind: &'static str, cause: Tag, text: String, detail: &str, action: Tag) -> Flag {
    Flag {
        kind,
        cause,
        text,
        detail: Some(detail.to_string()),
        action,
    }
}

/// Why the presentation app was lost, as the probe can tell it apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lost {
    Closed,
    Password,
    Frozen,
    Moved,
    Unreachable,
}

/// The `presenter_lost` flag for `app` (its `display_name()`): what happened and why in `text`,
/// what voxxa did and what to do next in `detail` (FD-42).
pub fn presenter_lost(app: &str, cause: Lost) -> Flag {
    let (name, why, next) = match cause {
        Lost::Closed => (
            "closed",
            "Nothing answers where it should be, so it was probably closed.",
            format!("Open {app}, and when it answers I'll show Start Listening here."),
        ),
        Lost::Password => (
            "password",
            "It answered but refused my API password.",
            format!("Enter {app}'s API password in my Settings, then press Start Listening."),
        ),
        Lost::Frozen => (
            "frozen",
            "It's open but stopped answering, so it may be frozen or busy.",
            format!("Check {app}, and restart it if it stays stuck. When it answers, I'll show Start Listening here."),
        ),
        Lost::Moved => (
            "moved",
            "It isn't on the port I use any more, so its port probably changed.",
            format!("Check the port in {app} and in my Settings, then press Start Listening."),
        ),
        Lost::Unreachable => (
            "unreachable",
            "I can't reach the computer it runs on, so the network may be down.",
            format!("Check the network. When {app} answers, I'll show Start Listening here."),
        ),
    };
    let text = format!("Lost connection to {app}. {why}");
    let detail = format!("I've stopped moving slides. You're driving. {next}");
    flag("presenter_lost", Some(name), text, &detail, None)
}

/// The `presenter_back` flag: the app answers again; voxxa does not restart by itself.
pub fn presenter_back(app: &str) -> Flag {
    let text = format!("{app} is back.");
    let detail = "I won't start by myself. Press Start Listening when you're ready.";
    flag("presenter_back", None, text, detail, Some("listen"))
}

/// What put voxxa in Manual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ManualBy {
    Stop,
    Moved,
}

/// The `manual` flag: the operator is driving (FD-27, FD-44).
pub fn manual(by: ManualBy) -> Flag {
    let (name, what) = match by {
        ManualBy::Stop => ("stop", "You pressed STOP"),
        ManualBy::Moved => ("moved", "You moved the slide"),
    };
    let text = format!("Manual: you're driving. {what}, so I stopped following.");
    let detail = "I won't move or blank a slide. Press Start Listening and I'll take over again.";
    flag("manual", Some(name), text, detail, Some("listen"))
}

/// The `audio_input_changed` flag for the input voxxa now hears from (FD-29). The words around the
/// name take 45 of `MAX_TEXT`, so the name keeps its first 115 characters (`.115` cuts by character).
pub fn audio_input_changed(device: &str) -> Flag {
    let text = format!("Audio input source changed. I now hear from {device:.115}.");
    let next = "The last check no longer counts, so I'll check again before I start.";
    flag("audio_input_changed", None, text, next, Some("open_check"))
}

/// The verdict of a check run for an HTTP (Stream Deck) start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    Ready,
    NotReady,
    TimedOut,
    NotOpened,
}

/// The `gate_verdict` flag (FD-30, FD-31). The times are m1-gate's: a 20 s check, 5 s to begin it.
pub fn gate_verdict(v: Verdict) -> Flag {
    let (name, text, detail, action) = match v {
        Verdict::Ready => (
            "ready",
            "Started from Stream Deck. The check passed.",
            "I'm listening.",
            None,
        ),
        Verdict::NotReady => (
            "not_ready",
            "Stream Deck start refused. The check isn't ready.",
            "Nothing started. Open the check: it shows what's wrong and how to fix it.",
            Some("open_check"),
        ),
        Verdict::TimedOut => (
            "timed_out",
            "Stream Deck start: the check didn't finish within 20 seconds.",
            "Nothing started. Press Start Listening to try again.",
            Some("listen"),
        ),
        Verdict::NotOpened => (
            "not_opened",
            "Stream Deck start: my window didn't begin the check within 5 seconds.",
            "Nothing started. Open my window, then press Start Listening.",
            Some("listen"),
        ),
    };
    flag("gate_verdict", Some(name), text.into(), detail, action)
}

/// The `flag` event for one flag, for the GUI sink.
pub fn flag_event(flag: &Flag) -> GuiEvent {
    GuiEvent::Emit("flag", serde_json::to_string(flag).unwrap_or_default())
}
