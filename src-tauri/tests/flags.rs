//! T-33 (TS-33-1): the top-right flags as the backend sends them. Each constructor's kind,
//! cause and action, omitted fields absent (never null), and every text and detail inside
//! the limits for the longest app name and a 40-character device. The words themselves are
//! not asserted beyond naming the app or device.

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

/// The fields the lanes test (kind, cause, action), and that the words fit the limits.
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
fn presenter_back_names_the_app_has_no_cause_and_offers_start_listening() {
    for app in APPS {
        let flag = presenter_back(app);
        assert_contract(&flag, "presenter_back", None, Some("listen"));
        assert!(flag.text.contains(app));
    }
}

#[test]
fn manual_carries_stop_or_moved_and_offers_start_listening() {
    for (by, name) in [(ManualBy::Stop, "stop"), (ManualBy::Moved, "moved")] {
        assert_contract(&manual(by), "manual", Some(name), Some("listen"));
    }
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
    let flag = audio_input_changed(device);
    assert_contract(&flag, "audio_input_changed", None, Some("open_check"));
    assert!(flag.text.contains(device));
}

#[test]
fn audio_input_changed_shortens_a_two_hundred_character_device_to_fit_the_headline() {
    let device: String = "Mikrofon (USB-Audio é) "
        .chars()
        .cycle()
        .take(200)
        .collect();
    assert_eq!(device.chars().count(), 200);
    let flag = audio_input_changed(&device);
    assert_contract(&flag, "audio_input_changed", None, Some("open_check"));
    let start: String = device.chars().take(100).collect();
    assert!(flag.text.contains(&start), "the name's start still shows");
    assert_eq!(
        flag.text.chars().count(),
        MAX_TEXT,
        "the cut name fills the headline, no more"
    );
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
