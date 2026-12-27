//! The top-right flags as the backend sends them. Each constructor's kind,
//! cause and action, omitted fields absent (never null), and every text and detail inside
//! the limits for the longest app name and a 40-character device; and the words, one by one.

use serde_json::{json, Value};
use voxxa_lib::flags::{
    audio_input_changed, flag_event, gate_verdict, manual, presenter_back, presenter_lost, Flag,
    Lost, ManualBy, Verdict, MAX_DETAIL, MAX_TEXT,
};
use voxxa_lib::GuiEvent;

const APPS: [&str; 5] = [
    "FreeShow",
    "Presenter",
    "ProPresenter",
    "OpenLP",
    "OpenSong",
];

fn wire(flag: &Flag) -> Value {
    serde_json::to_value(flag).unwrap()
}

/// The fields the tests read (kind, cause, action), and that the words fit the limits.
fn assert_contract(flag: &Flag, kind: &str, cause: Option<&str>, action: Option<&str>) {
    let v = wire(flag);
    assert_eq!(v["kind"], json!(kind));
    assert_eq!(
        v.get("cause").and_then(Value::as_str),
        cause,
        "cause of {kind}"
    );
    assert_eq!(
        v.get("action").and_then(Value::as_str),
        action,
        "action of {kind}"
    );
    for key in ["cause", "detail", "action"] {
        assert_ne!(
            v.get(key),
            Some(&Value::Null),
            "{key} is omitted, never null"
        );
    }
    let text = flag.text.chars().count();
    assert!(
        (1..=MAX_TEXT).contains(&text),
        "{kind}/{cause:?} text is {text} characters"
    );
    if let Some(detail) = &flag.detail {
        let n = detail.chars().count();
        assert!(
            (1..=MAX_DETAIL).contains(&n),
            "{kind}/{cause:?} detail is {n} characters"
        );
    }
}

#[test]
fn presenter_lost_carries_each_cause_names_the_app_and_offers_no_action() {
    let causes = [
        (Lost::Closed, "closed"),
        (Lost::Password, "password"),
        (Lost::Frozen, "frozen"),
        (Lost::Moved, "moved"),
        (Lost::Unreachable, "unreachable"),
    ];
    for app in APPS {
        for (cause, name) in causes {
            let flag = presenter_lost(app, cause);
            assert_contract(&flag, "presenter_lost", Some(name), None);
            assert!(flag.text.contains(app), "{name}: the text names {app}");
            assert!(flag.detail.is_some(), "{name}: says what to do next");
        }
    }
}

#[test]
fn presenter_back_names_the_app_has_no_cause_and_offers_the_big_button() {
    for app in APPS {
        let flag = presenter_back(app);
        assert_contract(&flag, "presenter_back", None, Some("listen"));
        assert!(flag.text.contains(app));
    }
}

#[test]
fn manual_carries_stop_moved_or_songs_and_offers_the_big_button() {
    let songs = (ManualBy::Songs, "songs");
    for (by, name) in [(ManualBy::Stop, "stop"), (ManualBy::Moved, "moved"), songs] {
        assert_contract(&manual(by), "manual", Some(name), Some("listen"));
    }
    assert!(manual(ManualBy::Songs)
        .text
        .contains("You changed the songs"));
    assert_ne!(
        manual(ManualBy::Stop).text,
        manual(ManualBy::Moved).text,
        "says which happened"
    );
}

#[test]
fn audio_input_changed_names_a_forty_character_device_and_offers_the_check() {
    let device = "Microphone (USB Audio Interface 2ch) 001";
    assert_eq!(device.chars().count(), 40);
    for still_old in [false, true] {
        let flag = audio_input_changed(device, still_old);
        assert_contract(&flag, "audio_input_changed", None, Some("open_check"));
        assert!(flag.text.contains(device));
    }
}

#[test]
fn audio_input_changed_shortens_a_two_hundred_character_device_to_fit_the_headline() {
    let device: String = "Mikrofon (USB-Audio é) "
        .chars()
        .cycle()
        .take(200)
        .collect();
    assert_eq!(device.chars().count(), 200);
    let start: String = device.chars().take(100).collect();
    for still_old in [false, true] {
        let flag = audio_input_changed(&device, still_old);
        assert_contract(&flag, "audio_input_changed", None, Some("open_check"));
        assert!(flag.text.contains(&start), "the name's start still shows");
        assert_eq!(
            flag.text.chars().count(),
            MAX_TEXT,
            "the cut name fills the headline, no more"
        );
    }
}

#[test]
fn gate_verdict_carries_its_outcome_and_the_action_that_fixes_it() {
    let rows = [
        (Verdict::Ready, "ready", None),
        (Verdict::NotReady, "not_ready", Some("open_check")),
        (Verdict::TimedOut, "timed_out", Some("listen")),
        (Verdict::NotOpened, "not_opened", Some("listen")),
    ];
    for (verdict, name, action) in rows {
        assert_contract(&gate_verdict(verdict), "gate_verdict", Some(name), action);
    }
}

/// Every message a volunteer can get, as agreed: what happened, then the one thing to do.
#[test]
fn each_message_says_what_happened_and_what_to_do_word_for_word() {
    let app = "FreeShow";
    let said = [
        (
            presenter_lost(app, Lost::Closed),
            "FreeShow seems to have closed, so I've stopped.",
            "Open it again, or ask for help. I'll tell you here when it's back.",
        ),
        (
            presenter_lost(app, Lost::Password),
            "FreeShow won't take my password, so I've stopped.",
            "Type the password again in my Settings. Then press “Let voxxa change slides”.",
        ),
        (
            presenter_lost(app, Lost::Frozen),
            "FreeShow isn't responding, so I've stopped.",
            "Wait a minute. Still stuck? Ask for help to close it and open it again.",
        ),
        (
            presenter_lost(app, Lost::Moved),
            "I can't find FreeShow any more, so I've stopped.",
            "Its port number may have changed. Tell the person who looks after this PC.",
        ),
        (
            presenter_lost(app, Lost::Unreachable),
            "I can't reach the computer with FreeShow, so I've stopped.",
            "Check the network. I'll tell you here when it's back.",
        ),
        (
            presenter_back(app),
            "FreeShow is back.",
            "Put the right slide up. Then press “Let voxxa change slides”.",
        ),
        (
            manual(ManualBy::Stop),
            "I've stopped. You're in charge now.",
            "When you want me back, press “Let voxxa change slides”.",
        ),
        (
            manual(ManualBy::Moved),
            "You're in charge now.",
            "When the slide is right, press “Let voxxa change slides” and I'll go on.",
        ),
        (
            manual(ManualBy::Songs),
            "You changed the songs, so I've stopped.",
            "You're in charge now. When you want me back, press “Let voxxa change slides”.",
        ),
        (
            audio_input_changed("Desk USB", false),
            "The microphone was changed to Desk USB.",
            "Press “Open the check”, and I'll see if I can hear with it.",
        ),
        (
            audio_input_changed("Desk USB", true),
            "You chose Desk USB, but I still use the old microphone.",
            "To switch, press “STOP”, then “Let voxxa change slides”.",
        ),
        (
            gate_verdict(Verdict::Ready),
            "Your Stream Deck turned me on.",
            "I'll change the slides when they sing.",
        ),
        (
            gate_verdict(Verdict::NotReady),
            "Your Stream Deck tried to turn me on, but I'm not ready.",
            "Press “Open the check” to see what to fix.",
        ),
        (
            gate_verdict(Verdict::TimedOut),
            "Your Stream Deck tried to turn me on, but the check took too long.",
            "Press “Let voxxa change slides” to try again.",
        ),
        (
            gate_verdict(Verdict::NotOpened),
            "Your Stream Deck tried to turn me on, but I couldn't start the check.",
            "Open my window. Then press “Let voxxa change slides”.",
        ),
    ];
    for (flag, text, detail) in said {
        assert_eq!(
            (flag.text.as_str(), flag.detail.as_deref()),
            (text, Some(detail))
        );
    }
}

#[test]
fn flag_event_emits_the_flag_as_json_on_the_flag_channel() {
    let flag = presenter_lost("FreeShow", Lost::Frozen);
    match flag_event(&flag) {
        GuiEvent::Emit(name, payload) => {
            assert_eq!(name, "flag");
            assert_eq!(
                serde_json::from_str::<Value>(&payload).unwrap(),
                wire(&flag)
            );
        }
        other => panic!("expected an Emit, got {other:?}"),
    }
}
