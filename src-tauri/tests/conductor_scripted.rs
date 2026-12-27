//! Checked through the public `Conductor` API
//! only, on scripted recogniser output: a repeated chorus, a bridge jump,
//! dropped and misheard words and an operator override, plus a 27-step trace
//! of `MachineState`, blanking and `manual_step` recorded before
//! the evidence tracker. The sections are in setlist.json v1's
//! `sections[].slides` form. Placeholder words only: no song text.

use std::time::{Duration, Instant};
use voxxa_lib::{Action, Conductor, MachineState, Setlist, SmartConfig};

/// Song 0: verse, chorus, verse, bridge, verse. Song 1: two slides.
/// Every slide shares a few filler words, as lyrics do.
const SETLIST: &str = r#"{"setlist":[
  {"title":"Placeholder One","slides":[
    {"id":0,"text":"alpha bravo the charlie delta and echo foxtrot golf my hotel india juliet kilo lima"},
    {"id":1,"text":"mike november the oscar papa and quebec romeo sierra my tango uniform victor"},
    {"id":2,"text":"whiskey xray the yankee zulu and amber bronze copper my dune ember fjord glacier"},
    {"id":3,"text":"harbor island the jungle kettle and lagoon meadow nectar my orchard prairie quarry"},
    {"id":4,"text":"river summit the tundra upland and valley willow yarrow my zephyr anchor beacon"}],
   "sections":[{"kind":"verse","slides":[0]},{"kind":"chorus","slides":[1]},
               {"kind":"verse","slides":[2]},{"kind":"bridge","slides":[3]},
               {"kind":"verse","slides":[4]}]},
  {"title":"Placeholder Two","slides":[
    {"id":5,"text":"cobalt dagger the falcon garnet and hazel indigo jasper my kestrel lantern marble"},
    {"id":6,"text":"nickel opal the pebble quartz and raven saffron topaz my umber violet walnut"}]}
]}"#;

fn conductor() -> Conductor {
    let setlist: Setlist = serde_json::from_str(SETLIST).unwrap();
    Conductor::new(setlist.setlist, SmartConfig::default())
}

fn slide_words(song: usize, slide: usize) -> Vec<String> {
    let setlist: Setlist = serde_json::from_str(SETLIST).unwrap();
    let text = &setlist.setlist[song].slides[slide].text;
    text.split_whitespace().map(String::from).collect()
}

/// The recogniser's output for a slide sung from `ms`: 5 words every 1.5 s.
fn sing(words: &[String], ms: &mut u64) -> Vec<(u64, String)> {
    words
        .chunks(5)
        .map(|chunk| {
            *ms += 1500;
            (*ms, chunk.join(" "))
        })
        .collect()
}

/// Feeds the hops and returns every goto as (ms, song, slide), every other
/// non-Noop action as (ms, usize::MAX, 0).
fn run(c: &mut Conductor, t0: Instant, hops: &[(u64, String)]) -> Vec<(u64, usize, usize)> {
    let mut out = Vec::new();
    for (ms, text) in hops {
        match c.on_transcript(text, t0 + Duration::from_millis(*ms)) {
            Action::Noop => {}
            Action::Goto {
                song_index,
                slide_in_song,
                ..
            } => out.push((*ms, song_index, slide_in_song)),
            _ => out.push((*ms, usize::MAX, 0)),
        }
    }
    out
}

/// Sings the given slides of song 0 in order; returns the slides gone to.
fn follow(slides: &[usize], drop: impl Fn(Vec<String>) -> Vec<String>) -> Vec<usize> {
    let mut c = conductor();
    let mut ms = 0;
    // The first slide is heard whole: starting a song is not the tracker's job.
    let hops: Vec<_> = (slides.iter().enumerate())
        .flat_map(|(i, &s)| {
            let words = slide_words(0, s);
            sing(&if i == 0 { words } else { drop(words) }, &mut ms)
        })
        .collect();
    let gotos = run(&mut c, Instant::now(), &hops);
    assert!(gotos.iter().all(|g| g.1 == 0), "{gotos:?}");
    gotos.iter().map(|g| g.2).collect()
}

#[test]
fn a_repeated_chorus_is_shown_again_after_each_verse() {
    assert_eq!(follow(&[0, 1, 2, 1, 4, 1], |w| w), [0, 1, 2, 1, 4, 1]);
}

#[test]
fn a_jump_to_the_bridge_and_back_to_the_chorus_is_followed() {
    assert_eq!(follow(&[0, 1, 3, 1], |w| w), [0, 1, 3, 1]);
}

#[test]
fn dropped_and_misheard_words_still_advance_once_per_slide() {
    // Every third word lost and every fifth misheard.
    let lossy = |w: Vec<String>| -> Vec<String> {
        (w.into_iter().enumerate())
            .filter(|(i, _)| i % 3 != 2)
            .map(|(i, w)| if i % 5 == 4 { "mumble".into() } else { w })
            .collect()
    };
    assert_eq!(follow(&[0, 1, 2], lossy), [0, 1, 2]);
}

#[test]
fn the_operator_wins_and_tracking_resumes_from_the_operators_slide() {
    let mut c = conductor();
    let t0 = Instant::now();
    let mut ms = 0;
    let verse = sing(&slide_words(0, 0), &mut ms);
    assert_eq!(run(&mut c, t0, &verse[..2]), [(1500, 0, 0)]);
    // The band skips to the bridge; the operator steps there.
    let step = c.manual_step(3, t0 + Duration::from_millis(3100));
    assert!(matches!(
        step,
        Action::Goto {
            slide_in_song: 3,
            ..
        }
    ));
    // Words of the first verse heard before the step change nothing.
    assert_eq!(run(&mut c, t0, &verse[2..]), []);
    // The room keeps singing the verse the operator left, well past the
    // dwell: the screen stays on the operator's slide.
    let again = sing(&slide_words(0, 0), &mut ms);
    assert_eq!(run(&mut c, t0, &again), []);
    // The bridge is sung: no goto back; then the next verse: one goto.
    ms += 2000;
    let bridge = sing(&slide_words(0, 3), &mut ms);
    assert_eq!(run(&mut c, t0, &bridge), []);
    let next = sing(&slide_words(0, 4), &mut ms);
    let gotos = run(&mut c, t0, &next);
    assert_eq!(
        gotos.iter().map(|g| (g.1, g.2)).collect::<Vec<_>>(),
        [(0, 4)]
    );
}

/// One line per input: ms, what was applied, the action, the state, blank.
fn trace(c: &mut Conductor, t0: Instant, script: &[(u64, String)]) -> Vec<String> {
    let mut out = Vec::new();
    for (ms, step) in script {
        let (ms, step) = (*ms, step.as_str());
        let now = t0 + Duration::from_millis(ms);
        let action = match step.split_once(' ') {
            Some(("step", d)) => c.manual_step(d.parse().unwrap(), now),
            Some(("heard", text)) => c.on_transcript(text, now),
            _ if step == "tick" => c.tick(now),
            _ if step == "external-blank" => {
                c.notify_external_blank();
                Action::Noop
            }
            _ => panic!("bad step {step}"),
        };
        let action = match action {
            Action::Goto {
                song_index,
                slide_in_song,
                ..
            } => format!("goto {song_index}/{slide_in_song}"),
            other => format!("{other:?}").to_lowercase(),
        };
        let state = format!("{:?}", c.state());
        out.push(format!(
            "{ms} {step:.12} -> {action} {state} {}",
            c.is_blank()
        ));
    }
    out
}

#[test]
fn machine_state_blanking_and_manual_step_behave_as_before() {
    let v = |s: usize, from: usize| slide_words(0, s)[from..from + 5].join(" ");
    let (a, b, c2) = (v(0, 0), v(0, 5), v(0, 10));
    let other = "seven eight nine ten eleven twelve";
    let script: Vec<(u64, String)> = vec![
        (0, "tick".into()),
        (500, "heard seven eight nine ten".into()),
        (1000, format!("heard {a}")),
        (2500, format!("heard {b}")),
        (3000, "tick".into()),
        (6000, "tick".into()),
        (8000, "tick".into()),
        (8500, "tick".into()),
        (9000, format!("heard {c2}")),
        (9100, "tick".into()),
        (9500, "step 1".into()),
        (9600, "step 9".into()),
        (9700, "step 1".into()),
        (9800, "step -4".into()),
        (9900, "step -1".into()),
        (10000, "external-blank".into()),
        (10500, format!("heard {a}")),
        (11000, "tick".into()),
        (12000, format!("heard {other}")),
        (14000, format!("heard {other}")),
        (16000, "tick".into()),
        (17500, "tick".into()),
        (18000, format!("heard {other}")),
        (18100, "tick".into()),
        (19000, format!("heard {a}")),
        (25000, "tick".into()),
        (26000, "tick".into()),
    ];
    let mut c = conductor();
    let got = trace(&mut c, Instant::now(), &script);
    // Recorded before the evidence tracker.
    let want = [
        "0 tick -> noop Listening true",
        "500 heard seven  -> noop Listening true",
        "1000 heard alpha  -> goto 0/0 Singing false",
        "2500 heard and ec -> noop Singing false",
        "3000 tick -> noop Singing false",
        "6000 tick -> noop InterVerseSilence false",
        "8000 tick -> blank BlankHold true",
        "8500 tick -> noop BlankHold true",
        "9000 heard hotel  -> goto 0/0 Singing false",
        "9100 tick -> noop Singing false",
        "9500 step 1 -> goto 0/1 Singing false",
        "9600 step 9 -> goto 0/4 Singing false",
        "9700 step 1 -> noop Singing false",
        "9800 step -4 -> goto 0/0 Singing false",
        "9900 step -1 -> noop Singing false",
        "10000 external-bla -> noop Singing true",
        "10500 heard alpha  -> goto 0/0 Singing false",
        "11000 tick -> noop Singing false",
        "12000 heard seven  -> noop Singing false",
        "14000 heard seven  -> noop Singing false",
        "16000 tick -> noop Singing false",
        "17500 tick -> noop InterVerseSilence false",
        "18000 heard seven  -> blank BlankHold true",
        "18100 tick -> noop BlankHold true",
        "19000 heard alpha  -> goto 0/0 Singing false",
        "25000 tick -> noop InterVerseSilence false",
        "26000 tick -> blank BlankHold true",
    ];
    assert_eq!(got, want, "\n{}", got.join("\n"));
}

/// A manual move re-anchors the
/// conductor on the operator's slide and voxxa keeps following from there. The
/// song is not demoted (no such state exists; `demote_on_manual_move` stays an
/// off-by-default idea), the slide stays the song's, and the next verse sung
/// moves on as it would have. The follower's grace after a manual move
/// (`no_send_within_manual_grace`) waits for a follower that is not built yet.
#[test]
fn manual_move_reanchors_without_demote() {
    let mut c = conductor();
    let t0 = Instant::now();
    let mut ms = 0;
    let verse = sing(&slide_words(0, 0), &mut ms);
    assert_eq!(run(&mut c, t0, &verse), [(1500, 0, 0)]);
    // The operator presses Next: the conductor moves to the chorus and says so.
    let step = c.manual_step(1, t0 + Duration::from_millis(ms + 100));
    assert!(
        matches!(
            step,
            Action::Goto {
                song_index: 0,
                slide_in_song: 1,
                ..
            }
        ),
        "{step:?}"
    );
    assert_eq!((c.current_song(), c.current_index()), (Some(0), 1));
    assert_eq!(c.state(), voxxa_lib::MachineState::Singing);
    // Back one re-anchors the same way, in the same song.
    let back = c.manual_step(-1, t0 + Duration::from_millis(ms + 200));
    assert!(
        matches!(
            back,
            Action::Goto {
                song_index: 0,
                slide_in_song: 0,
                ..
            }
        ),
        "{back:?}"
    );
    assert_eq!((c.current_song(), c.current_index()), (Some(0), 0));
    // voxxa keeps following from the operator's slide: the chorus sung next is one goto, nothing else.
    let chorus = sing(&slide_words(0, 1), &mut ms);
    let gotos = run(&mut c, t0, &chorus);
    assert_eq!(
        gotos.iter().map(|g| (g.1, g.2)).collect::<Vec<_>>(),
        [(0, 1)],
        "{gotos:?}"
    );
}

/// Off then Songs inside a song keeps the slide. Listening off for a minute leaves the
/// silence clock a minute old: without `resume` the first ticks blank (Singing, then
/// InterVerseSilence, then BlankHold); with it no Blank comes for `silence_to_blank_secs`.
/// The room is heard 1 s after the jump, so the clock runs; with no sound at all nothing
/// blanks either way, and the control arm would pin nothing.
#[test]
fn a_resume_inside_a_song_keeps_the_slide_for_the_silence_window() {
    let window = Duration::from_secs_f64(SmartConfig::default().silence_to_blank_secs);
    let blanks = |c: &mut Conductor, from: Instant| {
        (1..=window.as_millis() as u64 / 200)
            .map(|i| c.tick(from + Duration::from_millis(200 * i)))
            .filter(|a| matches!(a, Action::Blank))
            .count()
    };
    for resumed in [false, true] {
        let t0 = Instant::now();
        let mut c = conductor();
        assert!(matches!(c.jump_to_song(0, t0), Action::Goto { .. }));
        c.on_speech(t0 + Duration::from_secs(1));
        let back = t0 + Duration::from_secs(60);
        if resumed {
            c.resume(back);
        }
        assert_eq!(
            blanks(&mut c, back),
            usize::from(!resumed),
            "resumed {resumed}"
        );
        assert_eq!(c.is_blank(), !resumed, "resumed {resumed}");
    }
}

/// Every action but `Noop` of `ticks` 200 ms ticks from `from`, with the ms after `from` it came at.
fn ticks(c: &mut Conductor, from: Instant, ticks: u64) -> Vec<(u64, &'static str)> {
    (1..=ticks)
        .map(|i| (200 * i, c.tick(from + Duration::from_millis(200 * i))))
        .filter_map(|(ms, a)| match a {
            Action::Noop => None,
            Action::Blank => Some((ms, "blank")),
            Action::Unblank => Some((ms, "unblank")),
            _ => Some((ms, "goto")),
        })
        .collect()
}

/// No sound yet is not silence. A jump before the room has made any sound, then
/// a tick every 200 ms for 30 s: the slide stays, and the conductor never counts itself blank.
#[test]
fn a_jump_before_any_sound_never_blanks_off_the_missing_clock() {
    let t0 = Instant::now();
    let mut c = conductor();
    assert!(matches!(c.jump_to_song(0, t0), Action::Goto { .. }));
    assert_eq!(ticks(&mut c, t0, 150), [], "no Blank in 30 s");
    assert!(!c.is_blank());
}

/// A jump at `t0`, then one line of its first slide sung 1 s later: returns when it was sung.
fn sung_then_silent(c: &mut Conductor, t0: Instant) -> Instant {
    assert!(matches!(c.jump_to_song(0, t0), Action::Goto { .. }));
    let sung = t0 + Duration::from_millis(1000);
    c.on_transcript(&slide_words(0, 0)[..5].join(" "), sung);
    sung
}

/// After real singing, real silence still blanks as configured (`silence_to_blank_secs` 3.0,
/// `unrecognized_speech_to_blank_secs` 5.0): `InterVerseSilence` at 3 s, one Blank at 5 s.
#[test]
fn a_line_sung_then_silence_still_blanks_as_configured() {
    let t0 = Instant::now();
    let mut c = conductor();
    let sung = sung_then_silent(&mut c, t0);
    let states: Vec<_> = (1..=40)
        .map(|i| {
            let action = c.tick(sung + Duration::from_millis(200 * i));
            (200 * i, c.state(), matches!(action, Action::Blank))
        })
        .collect();
    let pause = MachineState::InterVerseSilence;
    let silent = states.iter().find(|(_, at, _)| *at == pause);
    assert_eq!(silent.map(|(ms, ..)| *ms), Some(3000));
    let blanks: Vec<u64> = (states.iter())
        .filter(|(.., blank)| *blank)
        .map(|(ms, ..)| *ms)
        .collect();
    assert_eq!(blanks, [5000], "one Blank, at 5 s");
}

/// A jump, one line sung, then silence up to the silence rule's Blank: returns when it came.
fn blanked_by_silence(c: &mut Conductor, t0: Instant) -> Instant {
    let sung = sung_then_silent(c, t0);
    let blank = ticks(c, sung, 25);
    assert_eq!(blank, [(5000, "blank")]);
    sung + Duration::from_millis(5000)
}

/// A conductor Blank the check refused because it could not read
/// the app is taken back. The conductor no longer counts itself blank, waits in
/// `InterVerseSilence`, and blanks again only by its own silence rule: none on the next tick,
/// one 5 s after the refusal.
#[test]
fn a_refused_blank_is_taken_back_and_comes_again_by_the_silence_rule() {
    let t0 = Instant::now();
    let mut c = conductor();
    let refused = blanked_by_silence(&mut c, t0);
    c.blank_refused(refused);
    assert!(!c.is_blank(), "it believes no blank that never went");
    assert_eq!(c.state(), MachineState::InterVerseSilence);
    assert_eq!(ticks(&mut c, refused, 30), [(5000, "blank")]);
}

/// The same refusal, then a line of the current slide sung before the retry: nothing was blank, so
/// it answers `Noop`, never an Unblank or a Goto as after a blank.
#[test]
fn after_a_refused_blank_a_matched_line_answers_as_if_nothing_was_blank() {
    let t0 = Instant::now();
    let mut c = conductor();
    let refused = blanked_by_silence(&mut c, t0);
    c.blank_refused(refused);
    let line = slide_words(0, 0)[5..10].join(" ");
    let heard = c.on_transcript(&line, refused + Duration::from_millis(2000));
    assert!(matches!(heard, Action::Noop), "{heard:?}");
}

/// Off then Songs inside a song with nothing heard. A
/// jump into song 0 with no voice, then the begin path's `resume` a minute later: silence from the
/// resume, `InterVerseSilence` at 3 s (`silence_to_blank_secs`) and one Blank at 5 s
/// (`unrecognized_speech_to_blank_secs`), none before.
#[test]
fn a_start_from_off_inside_a_song_with_nothing_heard_blanks_at_5_s() {
    let t0 = Instant::now();
    let mut c = conductor();
    assert!(matches!(c.jump_to_song(0, t0), Action::Goto { .. }));
    let back = t0 + Duration::from_secs(60);
    c.resume(back);
    let states: Vec<_> = (1..=40)
        .map(|i| {
            let action = c.tick(back + Duration::from_millis(200 * i));
            (200 * i, c.state(), matches!(action, Action::Blank))
        })
        .collect();
    let pause = MachineState::InterVerseSilence;
    let silent = states.iter().find(|(_, at, _)| *at == pause);
    assert_eq!(silent.map(|(ms, ..)| *ms), Some(3000));
    let blanks: Vec<u64> = (states.iter())
        .filter(|(.., blank)| *blank)
        .map(|(ms, ..)| *ms)
        .collect();
    assert_eq!(blanks, [5000], "one Blank, at 5 s");
}

/// The hand-back's conductor half. A voice heard in song 0, then
/// `Conductor::anchor` on its slide 3 ten seconds later, as the re-anchor does, and no `resume`
/// (the begin path skips it on the hand-back): 30 s of silence, 60 s of a band's sound and 30 s of
/// silence after it keep the anchored slide up. The first words of the song start the clock, and
/// its Blank comes 5 s after them. The second arm calls `resume` right after the anchor, the call
/// the begin path must skip: one Blank 5 s in.
#[test]
fn the_anchor_waits_for_the_songs_words_and_a_resume_after_it_would_blank_in_5_s() {
    for resumed in [false, true] {
        let t0 = Instant::now();
        let mut c = conductor();
        assert!(matches!(c.jump_to_song(0, t0), Action::Goto { .. }));
        c.on_speech(t0 + Duration::from_secs(50));
        let back = t0 + Duration::from_secs(60);
        c.anchor(0, 3, back, false);
        if resumed {
            c.resume(back);
            assert_eq!(ticks(&mut c, back, 150), [(5000, "blank")]);
            continue;
        }
        assert_eq!(ticks(&mut c, back, 150), [], "30 s, no sound");
        let band = back + Duration::from_secs(30);
        assert_eq!(sound(&mut c, band, 300), [], "60 s of sound, no words");
        let quiet = band + Duration::from_secs(60);
        assert_eq!(ticks(&mut c, quiet, 150), [], "30 s of silence after it");
        assert_eq!((c.is_blank(), c.current_index()), (false, 3));
        let sung = quiet + Duration::from_secs(30);
        let heard = c.on_transcript(&slide_words(0, 3)[..5].join(" "), sung);
        assert!(matches!(heard, Action::Noop), "{heard:?}");
        assert_eq!(ticks(&mut c, sung, 40), [(5000, "blank")]);
    }
}

/// [`ticks`] with a sound before every one of them.
fn sound(c: &mut Conductor, from: Instant, n: u64) -> Vec<(u64, &'static str)> {
    let one = |i| {
        let before = from + Duration::from_millis(200 * i);
        c.on_speech(before);
        let went = ticks(c, before, 1);
        went.into_iter().map(move |(ms, name)| (200 * i + ms, name))
    };
    (0..n).flat_map(one).collect()
}

/// After a hand-back any move inside the song, or to another one, is made on its words too.
#[test]
fn after_a_hand_back_a_move_by_words_starts_the_silence_clock() {
    for (song, slide) in [(0, 3), (1, 0)] {
        let (t0, mut c) = (Instant::now(), conductor());
        c.anchor(0, 2, t0, false);
        let mut now = t0 + Duration::from_secs(10);
        let mut went = false;
        for chunk in slide_words(song, slide).chunks(5) {
            now += Duration::from_millis(1500);
            went |= matches!(c.on_transcript(&chunk.join(" "), now), Action::Goto { .. });
        }
        assert!(went, "song {song}");
        assert_eq!(ticks(&mut c, now, 40), [(5000, "blank")], "song {song}");
    }
}

/// Talk that matches nothing still takes the operator's slide down, by its own rule: a
/// second text without a match, and 5 s since the first.
#[test]
fn after_a_hand_back_unmatched_talk_still_blanks() {
    let (t0, mut c) = (Instant::now(), conductor());
    c.anchor(0, 3, t0, false);
    let talk = "please find a seat before we begin today";
    let first = t0 + Duration::from_secs(20);
    for ms in [0, 1000] {
        let heard = c.on_transcript(talk, first + Duration::from_millis(ms));
        assert!(matches!(heard, Action::Noop), "{heard:?}");
    }
    let from = first + Duration::from_millis(1000);
    assert_eq!(sound(&mut c, from, 40), [(4000, "blank")]);
}

/// The recogniser listens on for 5 s after the detector's last mark.
/// Once there are marks, words are no voice: whatever is written in the quiet, of the slide that is
/// up or of no song, the blank comes 5 s after the last mark. Words that bring the lyrics back do
/// start the clock, or the slide would go again at once.
#[test]
fn words_after_the_last_mark_hold_up_no_blank_but_keep_what_they_bring_back() {
    let line = |from: usize| slide_words(0, 0)[from..from + 5].join(" ");
    for quiet in [line(5), "seven eight nine ten eleven twelve".into()] {
        let (t0, mut c) = (Instant::now(), conductor());
        let at = |ms| t0 + Duration::from_millis(ms);
        c.on_speech(t0);
        assert!(matches!(c.on_transcript(&line(0), t0), Action::Goto { .. }));
        for ms in [1000, 2000, 3000, 4000] {
            assert!(matches!(c.on_transcript(&quiet, at(ms)), Action::Noop));
        }
        assert_eq!(ticks(&mut c, at(4000), 10), [(1000, "blank")]);
        c.on_speech(at(8000));
        assert!(matches!(
            c.on_transcript(&line(0), at(12000)),
            Action::Goto { .. }
        ));
        assert_eq!(ticks(&mut c, at(12000), 40), [(5000, "blank")]);
    }
}

/// A resume outside a song changes nothing: a fresh conductor stays where it is.
#[test]
fn a_resume_outside_a_song_changes_nothing() {
    let t0 = Instant::now();
    let mut c = conductor();
    c.resume(t0);
    assert!(matches!(c.tick(t0 + Duration::from_secs(1)), Action::Noop));
    assert_eq!((c.current_song(), c.is_blank()), (None, true));
}
