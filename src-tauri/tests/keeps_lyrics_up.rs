//! The lyrics stay up while people sing words voxxa mishears, and come
//! back once enough of them were heard. No real lyrics here: the song and the
//! sung lines are made-up words, and a misheard word differs from the right one
//! by a few letters.

use std::time::{Duration, Instant};
use voxxa_lib::{Action, Conductor, Setlist, Slide, SmartConfig, Song};

const VERSE_1: &str = "iguronu ovivareko fivase jax mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti nidedole apodu ixe";

/// Each scores under 70 against the song by itself, so it does not match; the
/// newest 8 words score 64 to 75 at each of them.
const MISHEARD: [&str; 4] = [
    "jab nigugunu ozeka gerigize olukido kizavob omajupog yozuti tidalogi abodi ixe",
    "iqa umekolape esi odapobet onij ibobituy ajipazeg funinano odapibib vujujez",
    "gupuyana odozoruj vujojad yusef baloyelel ubije pul ebisi ojetip",
    "voqa naliyini varetufo ojalo vaj uqe gitegut iqe ili",
];

fn singing(t0: Instant) -> Conductor {
    let set: Setlist = serde_json::from_str(include_str!("fixtures/made-up-set.json")).unwrap();
    let mut c = Conductor::new(set.setlist, SmartConfig::default());
    let action = c.on_transcript(VERSE_1, t0);
    assert!(matches!(action, Action::Goto { .. }), "{action:?}");
    c
}

fn at(t0: Instant, ms: u64) -> Instant {
    t0 + Duration::from_millis(ms)
}

/// Hear one text every `every` ms from `from` ms, with a tick each 200 ms and
/// sound all the time. Returns when the lyrics went off, in ms.
fn hear(c: &mut Conductor, t0: Instant, from: u64, every: u64, texts: &[&str]) -> Option<u64> {
    let end = from + every * texts.len() as u64;
    let mut off = None;
    for ms in (from..end).step_by(200) {
        c.on_speech(at(t0, ms));
        if (ms - from).is_multiple_of(every) {
            c.on_transcript(texts[((ms - from) / every) as usize], at(t0, ms));
        }
        c.tick(at(t0, ms));
        off = off.or(c.is_blank().then_some(ms));
    }
    off
}

fn blanked_by_silence(t0: Instant) -> Conductor {
    let mut c = singing(t0);
    for ms in (200..12_000).step_by(200) {
        c.tick(at(t0, ms));
    }
    assert!(c.is_blank());
    c
}

#[test]
fn misheard_singing_keeps_the_lyrics_up() {
    let t0 = Instant::now();
    let mut c = singing(t0);
    let texts = [MISHEARD, MISHEARD].concat();
    assert_eq!(hear(&mut c, t0, 2000, 2000, &texts), None);
}

/// After a blank none of these brings the lyrics back by itself (each scores
/// under 85); the 20 words of the three together score over 60.
const SUNG_ON: [&str; 3] = [
    "peguda ixe zamubiyo umegiju uligo opumabod",
    "voqa nikujeni vareguro obalu jal unu jiyegut",
    "iqe iji iji jegig ozeneyo ajifeka odabebub",
];

#[test]
fn twenty_misheard_words_bring_the_lyrics_back() {
    let t0 = Instant::now();
    let mut c = blanked_by_silence(t0);
    for (i, text) in (0..).zip(&SUNG_ON[..2]) {
        let action = c.on_transcript(text, at(t0, 13_000 + 2000 * i));
        assert!(matches!(action, Action::Noop), "{i}: {action:?}");
        assert!(c.is_blank(), "{i}: 12 words are not enough");
    }
    // They sang verse 3 meanwhile, so that slide comes up, not the one from before the blank.
    let action = c.on_transcript(SUNG_ON[2], at(t0, 17_000));
    let shown = matches!(
        action,
        Action::Goto {
            slide_in_song: 2,
            ..
        }
    );
    assert!(shown && !c.is_blank(), "{action:?}");
}

/// Blanked on verse 3, the room comes back in on the end of verse 2 and sings on. voxxa moved
/// back to verse 2, not an operator, so verse 3 is not held off as a slide an operator just left.
#[test]
fn the_slide_from_before_the_blank_can_come_next() {
    let t0 = Instant::now();
    let mut c = singing(t0);
    let slide = |a: Action| match a {
        Action::Goto { slide_in_song, .. } => Some(slide_in_song),
        _ => None,
    };
    let verse_3 =
        "zamibiyo umuliru uliga opamasud voqa nikeyena varepuro obalu jax uqu yiyegut iqa iji";
    c.manual_step(2, at(t0, 1000));
    c.on_transcript(verse_3, at(t0, 3000));
    c.notify_external_blank();
    let back = "erisi aketip evu aqi ojo xuj pigazu tefivi fupinaba xuj uqu exaz xuj";
    assert_eq!(slide(c.on_transcript(back, at(t0, 14_000))), Some(1));
    assert_eq!(slide(c.on_transcript(verse_3, at(t0, 17_000))), Some(2));
}

/// The set's first song with verse 1 again as its last slide, as a chorus comes twice.
#[test]
fn a_repeated_slide_comes_back_where_the_song_was() {
    let t0 = Instant::now();
    let mut set: Setlist = serde_json::from_str(include_str!("fixtures/made-up-set.json")).unwrap();
    let slides = &mut set.setlist[0].slides;
    let (last, again) = (slides.len(), slides[0].clone());
    slides.push(again);
    let mut c = Conductor::new(set.setlist, SmartConfig::default());
    c.on_transcript(VERSE_1, t0);
    c.manual_step(last as i32, at(t0, 1000));
    c.notify_external_blank();
    let action = c.on_transcript(VERSE_1, at(t0, 9000));
    let slide = match action {
        Action::Goto { slide_in_song, .. } => slide_in_song,
        other => panic!("{other:?}"),
    };
    assert_eq!(slide, last);
}

/// The operator's Blank after a sung verse, then talk: the sung words must not count with it.
#[test]
fn talk_never_undoes_a_blank_by_hand() {
    let t0 = Instant::now();
    let mut c = singing(t0);
    c.on_transcript(VERSE_1, at(t0, 3000));
    assert!(!c.is_blank());
    c.notify_external_blank();
    c.resume(at(t0, 20_000));
    for (i, text) in (0..).zip([
        "good morning church please turn",
        "in your bibles to romans",
        "where the apostle paul tells",
    ]) {
        let action = c.on_transcript(text, at(t0, 21_000 + 2000 * i));
        assert!(
            matches!(action, Action::Noop) && c.is_blank(),
            "{i}: {action:?}"
        );
    }
}

#[test]
fn words_from_before_a_blank_do_not_count_after_it() {
    let t0 = Instant::now();
    let mut c = singing(t0);
    c.on_transcript(VERSE_1, at(t0, 1000));
    c.on_transcript(VERSE_1, at(t0, 2000));
    for ms in (2200..14_000).step_by(200) {
        c.tick(at(t0, ms));
    }
    assert!(c.is_blank());
    let action = c.on_transcript(SUNG_ON[1], at(t0, 15_000));
    assert!(matches!(action, Action::Noop) && c.is_blank(), "{action:?}");
}

/// 20 misheard words of one song say nothing about another one.
#[test]
fn another_songs_words_do_not_bring_these_lyrics_back() {
    let t0 = Instant::now();
    let mut c = singing(t0);
    c.jump_to_song(1, at(t0, 1000));
    c.notify_external_blank();
    for (i, text) in (0..).zip(SUNG_ON) {
        let action = c.on_transcript(text, at(t0, 13_000 + 2000 * i));
        assert!(
            matches!(action, Action::Noop) && c.is_blank(),
            "{i}: {action:?}"
        );
    }
}

#[test]
fn a_lyric_quoted_in_a_prayer_keeps_the_lyrics_off() {
    let t0 = Instant::now();
    let mut c = blanked_by_silence(t0);
    let prayer = [
        "and this morning i want to tell you",
        "Aqi iji iqa uyasij golut depam uza rof",
        "so whatever you are walking through today",
        "he is with you and he hears you",
    ];
    for (i, text) in (0..).zip(prayer) {
        let action = c.on_transcript(text, at(t0, 13_000 + 2000 * i));
        assert!(
            matches!(action, Action::Noop) && c.is_blank(),
            "{text}: {action:?}"
        );
    }
}

#[test]
fn talk_in_short_texts_after_a_song_still_takes_the_lyrics_off() {
    // The song's last words leave the newest 8 after two short texts; from
    // then on the 5 s limit runs as before.
    let t0 = Instant::now();
    let mut c = singing(t0);
    let talk = [
        "good morning church please turn",
        "in your bibles to romans",
        "where the apostle paul tells",
        "us that nothing can separate",
        "us from the love of",
        "our families and this week",
    ];
    let off = hear(&mut c, t0, 2000, 2000, &talk).expect("never off");
    assert!((7000..=9200).contains(&off), "off at {off} ms");
}

const TALK: [&str; 3] = [
    "good morning church please turn in your bibles",
    "to romans where the apostle paul tells us",
    "that nothing can separate us from the love",
];

/// The made-up set after an item of two picture slides, as FreeShow's slides are read: no words.
fn after_pictures(slide: &str) -> Conductor {
    let mut set: Setlist = serde_json::from_str(include_str!("fixtures/made-up-set.json")).unwrap();
    let slides = vec![Slide::new(0, slide.into()), Slide::new(1, slide.into())];
    let pictures = Song {
        title: "Pictures".into(),
        slides,
        sections: Vec::new(),
    };
    set.setlist.insert(0, pictures);
    Conductor::new(set.setlist, SmartConfig::default())
}

/// Blank slides joined are a space, which every heard text has.
#[test]
fn an_item_with_no_words_never_starts() {
    let t0 = Instant::now();
    for slide in ["", "\n", "."] {
        let mut c = after_pictures(slide);
        for (i, text) in (0..).zip(TALK) {
            let action = c.on_transcript(text, at(t0, 2000 * i));
            assert!(matches!(action, Action::Noop), "{slide:?}: {action:?}");
        }
    }
}

#[test]
fn a_song_starts_beside_an_item_with_no_words() {
    let action = after_pictures("").on_transcript(VERSE_1, Instant::now());
    let song = matches!(action, Action::Goto { song_index: 1, .. });
    assert!(song, "{action:?}");
}

/// A person can put such an item up: talk takes it off as it does a song, and never brings it back.
#[test]
fn talk_neither_keeps_up_nor_brings_back_an_item_with_no_words() {
    let t0 = Instant::now();
    let mut c = after_pictures("");
    c.jump_to_song(0, t0);
    let off = hear(&mut c, t0, 2000, 2000, &[TALK, TALK].concat()).expect("never off");
    assert!((7000..=9200).contains(&off), "off at {off} ms");
    for (i, text) in (0..).zip(TALK) {
        let action = c.on_transcript(text, at(t0, 20_000 + 2000 * i));
        assert!(matches!(action, Action::Noop) && c.is_blank(), "{action:?}");
    }
}

#[test]
fn the_new_bar_is_in_the_settings_and_old_logs_get_it() {
    let now = serde_json::to_value(SmartConfig::default()).unwrap();
    assert_eq!(now["evidence"]["line_match"], 60.0);
    let mut old = now.clone();
    old["evidence"]
        .as_object_mut()
        .unwrap()
        .remove("line_match");
    let read: SmartConfig = serde_json::from_value(old).unwrap();
    assert_eq!(serde_json::to_value(read).unwrap(), now);

    // It is read, not just stored: over 100 the rule is off and the misheard verse goes dark.
    let t0 = Instant::now();
    let mut c = singing(t0);
    let mut off = SmartConfig::default();
    off.evidence.line_match = 101.0;
    c.set_config(off);
    let texts = [MISHEARD, MISHEARD].concat();
    assert!(hear(&mut c, t0, 2000, 2000, &texts).is_some());
}

/// The graphics card failed while somebody talked, and for some seconds nothing was heard. What the clocks
/// counted before that says nothing any more.
#[test]
fn another_listener_starts_the_clocks_anew() {
    let t0 = Instant::now();
    let talk = &[
        "good morning church please turn",
        "in your bibles to romans",
    ];
    for changes in [false, true] {
        let mut c = singing(t0);
        assert_eq!(hear(&mut c, t0, 9000, 2000, talk), None);
        if changes {
            c.hears_anew(at(t0, 17_000));
        }
        c.on_speech(at(t0, 17_200));
        let action = c.tick(at(t0, 17_200));
        assert_eq!(matches!(action, Action::Blank), !changes, "{action:?}");
    }
}

/// The slide that a person put up stays, also when no word follows. `resume` would empty it.
#[test]
fn another_listener_leaves_a_slide_that_a_person_put_up() {
    let t0 = Instant::now();
    let mut c = singing(t0);
    c.anchor(0, 2, at(t0, 9000), false);
    c.on_speech(at(t0, 9200));
    c.hears_anew(at(t0, 12_000));
    for ms in (12_200..90_000).step_by(200) {
        let action = c.tick(at(t0, ms));
        assert!(matches!(action, Action::Noop), "{ms}: {action:?}");
    }
    assert!(!c.is_blank());
}
