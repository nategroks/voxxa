//! The top-right flags: one `flag` event per change of state, built only here, so the
//! words live in one place. The GUI (`src/flags/`) shows what arrives and holds the button labels.
//! Tests: `tests/flags.rs`.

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

/// Every flag voxxa sends has a detail; `Flag.detail` stays optional in the contract.
fn flag(kind: &'static str, cause: Tag, text: String, detail: &str, action: Tag) -> Flag {
    Flag {
        kind,
        cause,
        text,
        detail: Some(detail.to_string()),
        action,
    }
}

/// Why the presentation app was lost, as the probe can tell it apart. Here and below a flag's
/// `cause` is the variant's place in its function's list of names (`tests/flags.rs` holds each).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lost {
    Closed,
    Password,
    Frozen,
    Moved,
    Unreachable,
}

/// The `presenter_lost` flag for `app` (its `display_name()`): what happened and that voxxa stopped
/// in `text`, what to do next in `detail`.
pub fn presenter_lost(app: &str, cause: Lost) -> Flag {
    let name = ["closed", "password", "frozen", "moved", "unreachable"][cause as usize];
    let (text, next) = match cause {
        Lost::Closed => (
            format!("{app} seems to have closed, so I've stopped."),
            "Open it again, or ask for help. I'll tell you here when it's back.",
        ),
        Lost::Password => (
            format!("{app} won't take my password, so I've stopped."),
            "Type the password again in my Settings. Then press “Let voxxa change slides”.",
        ),
        Lost::Frozen => (
            format!("{app} isn't responding, so I've stopped."),
            "Wait a minute. Still stuck? Ask for help to close it and open it again.",
        ),
        Lost::Moved => (
            format!("I can't find {app} any more, so I've stopped."),
            "Its port number may have changed. Tell the person who looks after this PC.",
        ),
        Lost::Unreachable => (
            format!("I can't reach the computer with {app}, so I've stopped."),
            "Check the network. I'll tell you here when it's back.",
        ),
    };
    flag("presenter_lost", Some(name), text, next, None)
}

/// The `presenter_back` flag: the app answers again; voxxa does not restart by itself.
pub fn presenter_back(app: &str) -> Flag {
    let next = "Put the right slide up. Then press “Let voxxa change slides”.";
    let text = format!("{app} is back.");
    flag("presenter_back", None, text, next, Some("listen"))
}

/// What put voxxa in Manual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ManualBy {
    Stop,
    Moved,
    Songs,
}

/// The `manual` flag: the operator is in charge.
pub fn manual(by: ManualBy) -> Flag {
    let name = ["stop", "moved", "songs"][by as usize];
    let (text, next) = match by {
        ManualBy::Stop => (
            "I've stopped. You're in charge now.",
            "When you want me back, press “Let voxxa change slides”.",
        ),
        ManualBy::Moved => (
            "You're in charge now.",
            "When the slide is right, press “Let voxxa change slides” and I'll go on.",
        ),
        ManualBy::Songs => (
            "You changed the songs, so I've stopped.",
            "You're in charge now. When you want me back, press “Let voxxa change slides”.",
        ),
    };
    flag("manual", Some(name), text.into(), next, Some("listen"))
}

/// The `audio_input_changed` flag for the input chosen now; `still_old`: voxxa changes the
/// slides and goes on with the one it began with. The name is cut by character (`.129`, `.113`),
/// so that with the words around it the headline is never longer than `MAX_TEXT`.
pub fn audio_input_changed(device: &str, still_old: bool) -> Flag {
    let mut text = format!("The microphone was changed to {device:.129}.");
    let mut next = "Press “Open the check”, and I'll see if I can hear with it.";
    if still_old {
        text = format!("You chose {device:.113}, but I still use the old microphone.");
        next = "To switch, press “STOP”, then “Let voxxa change slides”.";
    }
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

/// The `gate_verdict` flag. The check has 20 s, and 5 s to begin.
pub fn gate_verdict(v: Verdict) -> Flag {
    let name = ["ready", "not_ready", "timed_out", "not_opened"][v as usize];
    let action = [None, Some("open_check"), Some("listen"), Some("listen")][v as usize];
    let (text, next) = match v {
        Verdict::Ready => (
            "Your Stream Deck turned me on.",
            "I'll change the slides when they sing.",
        ),
        Verdict::NotReady => (
            "Your Stream Deck tried to turn me on, but I'm not ready.",
            "Press “Open the check” to see what to fix.",
        ),
        Verdict::TimedOut => (
            "Your Stream Deck tried to turn me on, but the check took too long.",
            "Press “Let voxxa change slides” to try again.",
        ),
        Verdict::NotOpened => (
            "Your Stream Deck tried to turn me on, but I couldn't start the check.",
            "Open my window. Then press “Let voxxa change slides”.",
        ),
    };
    flag("gate_verdict", Some(name), text.into(), next, action)
}

/// The `flag` event for one flag, for the GUI sink.
pub fn flag_event(flag: &Flag) -> GuiEvent {
    GuiEvent::Emit("flag", serde_json::to_string(flag).unwrap_or_default())
}
