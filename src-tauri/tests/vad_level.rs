//! The detector hears a quiet feed as it hears a loud one. The voices are the two
//! committed spoken prayers (written for voxxa, read by two computer voices); every other signal is made up in memory.

use std::time::{Duration, Instant};
use voxxa_lib::{listen::Input, Action, Conductor, Leveller, SmartConfig, Song, VadEngine};

const VOICES: [&str; 2] = [
    "tests/fixtures/voxxad/prayer.wav",
    "tests/fixtures/voxxad/prayer-second-voice.wav",
];
/// Silero's window: 32 ms at 16 kHz.
const WINDOW: usize = 512;

fn wav_16k_mono(path: &str) -> Vec<f32> {
    let bytes = std::fs::read(path).unwrap();
    let data = (12..bytes.len())
        .find(|&i| &bytes[i..i + 4] == b"data")
        .unwrap();
    // PCM, one channel, 16000 Hz, 16 bits.
    assert_eq!(&bytes[20..28], &[1, 0, 1, 0, 0x80, 0x3e, 0, 0]);
    (bytes[data + 8..].as_chunks::<2>().0.iter())
        .map(|&b| f32::from(i16::from_le_bytes(b)) / 32768.0)
        .collect()
}

/// `audio` with its level moved by `db`.
fn moved(audio: &[f32], db: f32) -> Vec<f32> {
    let k = 10f32.powf(db / 20.0);
    audio.iter().map(|s| s * k).collect()
}

fn rms_db(audio: &[f32]) -> f32 {
    10.0 * (audio.iter().map(|s| s * s).sum::<f32>() / audio.len() as f32).log10()
}

/// White hiss at `db` dBFS rms (xorshift, fixed seed). `smooth` above 0 turns it into the rumble of a room: that
/// share of each sample stays in the next.
fn noise(db: f32, secs: usize, smooth: f32) -> Vec<f32> {
    let (mut x, mut last) = (0x2545_f491_u32, 0.0f32);
    let raw: Vec<f32> = (0..secs * 16_000)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            last = smooth * last + (x as f32 / u32::MAX as f32 * 2.0 - 1.0);
            last
        })
        .collect();
    let off = db - rms_db(&raw);
    moved(&raw, off)
}

/// Mains hum, 60, 180, 300 and 420 Hz, at `db` dBFS rms in all; 60 Hz is `over` dB above each of the others.
fn hum(db: f32, over: f32, secs: usize) -> Vec<f32> {
    let k = 10f64.powf(f64::from(over) / 20.0);
    let raw: Vec<f32> = (0..secs * 16_000)
        .map(|i| {
            let sine = |hz: f64| (std::f64::consts::TAU * hz * i as f64 / 16_000.0).sin();
            (k * sine(60.0) + sine(180.0) + sine(300.0) + sine(420.0)) as f32
        })
        .collect();
    let off = db - rms_db(&raw);
    moved(&raw, off)
}

/// Four people talking at once in a room, 120 s at `db` dBFS rms: the prayers, each from its own place, over rumble.
fn talk(db: f32) -> Vec<f32> {
    let voices = VOICES.map(wav_16k_mono);
    let at = |v: usize, i: usize| voices[v % 2][(i + v * 37_123) % voices[v % 2].len()];
    let all: Vec<f32> = (0..120 * 16_000)
        .map(|i| (0..4).map(|v| at(v, i)).sum())
        .collect();
    let all = moved(&all, db - rms_db(&all));
    let room = noise(-62.0, 120, 0.9);
    all.iter().zip(room).map(|(a, r)| a + r).collect()
}

/// The whole windows of `audio`.
fn windows(audio: &[f32]) -> &[[f32; WINDOW]] {
    audio.as_chunks().0
}

/// Whether the detector is on after each window.
fn marks(vad: &mut VadEngine, audio: &[f32]) -> Vec<bool> {
    (windows(audio).iter())
        .map(|w| {
            vad.process(w);
            vad.is_in_speech()
        })
        .collect()
}

/// The share of the time the detector is on, in percent.
fn share(audio: &[f32]) -> f32 {
    let on = marks(&mut VadEngine::new(), audio);
    100.0 * on.iter().filter(|&&on| on).count() as f32 / on.len() as f32
}

/// `voice` with hiss `under` dB below it: what a feed that is turned down does to the detector shows only when
/// something sounds under the voice.
fn over_hiss(voice: &[f32], under: f32) -> Vec<f32> {
    let hiss = noise(rms_db(voice) - under, voice.len() / 16_000 + 1, 0.0);
    voice.iter().zip(hiss).map(|(v, h)| v + h).collect()
}

/// A made-up band at -20 dBFS: three-note chords, a bass, a snare on every other beat and a hat on the rest.
fn band(secs: usize) -> Vec<f32> {
    let hits = noise(-6.0, secs, 0.0);
    let raw: Vec<f32> = (0..secs * 16_000)
        .map(|i| {
            let (at, beat) = (i as f64 / 16_000.0, (i % 8_000) as f32 / 16_000.0);
            let root = [220.0, 174.6, 196.0, 164.8][i / 32_000 % 4];
            let sine = |hz: f64| (std::f64::consts::TAU * hz * at).sin() as f32;
            let note = |hz: f64| -> f32 {
                (1..=4u8)
                    .map(|h| sine(hz * f64::from(h)) / f32::from(h))
                    .sum()
            };
            let chord = note(root) + note(root * 1.25) + note(root * 1.5);
            let drum = if i / 8_000 % 2 == 1 { 20.0 } else { 80.0 };
            0.2 * chord
                + 0.5 * sine(root / 2.0) * (-4.0 * beat).exp()
                + hits[i] * (-drum * beat).exp()
        })
        .collect();
    let off = -20.0 - rms_db(&raw);
    moved(&raw, off)
}

/// 60 s of `voice`, over and over, under a band that is `over` dB louder.
fn under_band(voice: &[f32], over: f32) -> Vec<f32> {
    let sung: Vec<f32> = voice.iter().copied().cycle().take(60 * 16_000).collect();
    let sung = moved(&sung, -20.0 - over - rms_db(&sung));
    sung.iter().zip(band(60)).map(|(v, b)| v + b).collect()
}

#[test]
fn a_quiet_feed_is_heard_as_long_as_a_loud_one() {
    // Each voice three times over, so that one word is not 5 points.
    let [prayer, second] = VOICES.map(|path| wav_16k_mono(path).repeat(3));
    let feeds = [
        ("the prayer", prayer.clone()),
        ("the second voice", second.clone()),
        ("the prayer over hiss", over_hiss(&prayer, 6.0)),
        ("the second voice over hiss", over_hiss(&second, 6.0)),
    ];
    for (name, feed) in feeds {
        let on = [0.0, -15.0, -30.0].map(|db| share(&moved(&feed, db)));
        println!("{name}: on for {on:.1?} % at 0, -15 and -30 dB");
        assert!(on[0] > 50.0, "{name}: not heard at all, {on:.1?}");
        // Longer is no fault: without the levelling a clean voice is heard for longer when it is quiet, too.
        assert!(
            on.iter().all(|share| on[0] - share <= 5.0),
            "{name}: {on:.1?}"
        );
    }
}

#[test]
fn the_first_line_after_a_quiet_room_is_heard_as_soon_as_without_the_levelling() {
    // The lifted detector alone is up to 3.3 s late here; the one that gets the feed as it came is not.
    let room = &noise(-60.0, 10, 0.0)[..WINDOW * 312];
    // (voice, its dBFS, ms to its first mark with no levelling: at a session's start, after 20 s of it)
    let cases = [
        (0, -12.0, [928, 992]),
        (0, -20.0, [928, 1056]),
        (0, -30.0, [928, 960]),
        (1, -12.0, [800, 2912]),
        (1, -20.0, [2752, 3360]),
        (1, -30.0, [3040, 4096]),
    ];
    let mut late = Vec::new();
    for (voice, db, without) in cases {
        let voice = wav_16k_mono(VOICES[voice]);
        let voice = over_hiss(&moved(&voice, db - rms_db(&voice)), 6.0);
        let sung: Vec<f32> = voice.iter().copied().cycle().take(WINDOW * 625).collect();
        for (before, without) in [vec![], sung].into_iter().zip(without) {
            let from = before.len() / WINDOW + 312;
            let on = marks(
                &mut VadEngine::new(),
                &[&before[..], room, &voice[..]].concat(),
            );
            let first = on[from..].iter().position(|&on| on).map(|i| (i + 1) * 32);
            println!("{db} dBFS: {first:?} ms, {without} ms without the levelling");
            if first.is_none_or(|ms| ms > without + 200) {
                late.push((db, first, without));
            }
        }
    }
    assert!(late.is_empty(), "heard late: {late:?}");
}

/// A window at `db` dBFS rms whose first sample is far under the rest, so no gain here ever cuts that one.
fn window(db: f32) -> [f32; WINDOW] {
    let a = 10f32.powf(db / 20.0);
    let mut w: [f32; WINDOW] = std::array::from_fn(|i| if i % 2 == 0 { a } else { -a });
    w[0] = a / 1000.0;
    w
}

/// The gain in dB after `n` windows at `db` dBFS.
fn gain_after(leveller: &mut Leveller, n: usize, db: f32) -> f32 {
    let w = window(db);
    let out = (0..n).map(|_| leveller.apply(&w)[0]).last().unwrap();
    20.0 * (out / w[0]).log10()
}

#[test]
fn the_gain_falls_at_once_and_climbs_slowly() {
    let mut l = Leveller::default();
    // Worked out by hand. (windows of 32 ms, their dBFS, the gain after them)
    let steps = [
        // From the start the gain climbs 0.32 dB a window, to the 20 dB that are missing.
        (10, -35.0, 3.2),
        (52, -35.0, 19.84),
        (200, -35.0, 20.0),
        // A louder feed: no window is lifted past the target by its own loudness, so the first one has its 5 dB.
        (1, -20.0, 5.0),
        (99, -20.0, 5.0),
        // A quieter one: 0.4 % of the way per window, so 8 s for about two thirds of it.
        (1, -40.0, 5.08),
        (249, -40.0, 17.66),
        (2000, -40.0, 25.0),
        // A quiet room, up to -55 dBFS, says nothing about the feed: the gain stays. 30 dB is the most there is.
        (3000, -60.0, 25.0),
        (3000, -55.0, 25.0),
        (3000, -54.0, 30.0),
        // A shout has no gain, and after it the gain climbs again.
        (1, -6.0, 0.0),
        (10, -35.0, 3.2),
    ];
    for (n, db, gain) in steps {
        let got = gain_after(&mut l, n, db);
        assert!(
            (got - gain).abs() < 0.03,
            "{n} windows at {db} dBFS: {got} dB, not {gain}"
        );
    }
    // A click in a quiet window, -29.8 dBFS in all, gets 14.8 dB: its peak would be 3.8, and is cut at full scale.
    gain_after(&mut l, 100, -35.0);
    let mut click = window(-40.0);
    click[1] = 0.7;
    let peak = (l.apply(&click).iter()).fold(0.0f32, |most, s| most.max(s.abs()));
    assert_eq!(peak, 1.0, "the cut");
}

#[test]
fn a_loud_feed_goes_through_bit_for_bit() {
    let mut l = Leveller::default();
    for w in windows(&noise(-6.0, 5, 0.0)) {
        let same = (l.apply(w).iter().zip(w)).all(|(a, b)| a.to_bits() == b.to_bits());
        assert!(same, "a loud window was changed");
    }
}

#[test]
fn digital_silence_stays_silence_and_moves_nothing() {
    let mut l = Leveller::default();
    let before = gain_after(&mut l, 1000, -35.0);
    for _ in 0..1000 {
        assert_eq!(l.apply(&[0.0; WINDOW]), [0.0; WINDOW]);
    }
    assert_eq!(gain_after(&mut l, 1, -35.0), before);
    // At the engine: 10 s of nothing are not speech, and a quiet voice after them is heard.
    let voice = moved(&wav_16k_mono(VOICES[0]), -30.0);
    let marks = marks(
        &mut VadEngine::new(),
        &[vec![0.0; WINDOW * 312], voice].concat(),
    );
    let (nothing, voice) = marks.split_at(312);
    assert!(!nothing.contains(&true), "speech in silence");
    let on = voice.iter().filter(|&&on| on).count();
    assert!(
        on * 2 > voice.len(),
        "on for {on} of {} windows",
        voice.len()
    );
}

#[test]
fn a_quiet_room_is_not_speech() {
    // Hiss, and two kinds of rumble, at a quiet room's level.
    for smooth in [0.0, 0.9, 0.99] {
        let on = share(&noise(-60.0, 40, smooth));
        assert_eq!(on, 0.0, "a room at -60 dBFS (smooth {smooth}) is speech");
    }
    // A quiet feed can be mostly hum. Of the mixes tried four equal tones were the worst: they count as
    // speech from -55 dBFS on, where the gain starts to move.
    for (db, over) in [(-60.0, 0.0), (-56.0, 0.0), (-55.0, 6.0)] {
        let on = share(&hum(db, over, 60));
        assert_eq!(on, 0.0, "hum at {db} dBFS, 60 Hz {over} dB over, is speech");
    }
}

/// What voxxa does first, and when, with a slide the operator put up: it hears `audio`, and not one word of it.
fn first_move(audio: &[f32]) -> Option<(Duration, Action)> {
    let song: Song = serde_json::from_value(serde_json::json!({ "title": "Made up", "slides": [
        { "id": 0, "text": "alpha bravo charlie delta" }, { "id": 1, "text": "golf hotel india juliet" }] }))
    .unwrap();
    let mut conductor = Conductor::new(vec![song], SmartConfig::default());
    let t0 = Instant::now();
    let up = conductor.jump_to_song(0, t0);
    assert!(matches!(up, Action::Goto { .. }));
    let marks = marks(&mut VadEngine::new(), audio);
    marks.iter().zip(1..).find_map(|(&on, i)| {
        let after = Duration::from_millis(32 * i);
        if on {
            conductor.apply(&Input::Speech, t0 + after);
        }
        let tick = conductor.apply(&Input::Tick, t0 + after);
        (!matches!(tick, Action::Noop)).then_some((after, tick))
    })
}

#[test]
fn quiet_talk_does_not_take_down_a_slide_the_operator_put_up() {
    // A song chip: no silence clock runs until the detector hears a voice. At -59 dBFS, or after a louder sound, the
    // slide still goes. After a hand-back no sound takes it down, only the song's words start the clock.
    let went = first_move(&talk(-60.0));
    assert!(went.is_none(), "{went:?}");
}

#[test]
fn a_voice_under_a_louder_band_keeps_its_slide() {
    // Whisper hears nothing without a mark, and 5 s without one empty the screen. A voice under a band passes the
    // detector's threshold only now and then, so a count that lets go of those windows loses the voice.
    for path in VOICES {
        let went = first_move(&under_band(&wav_16k_mono(path), 2.0));
        assert!(went.is_none(), "{path}: {went:?}");
    }
}

#[test]
fn whisper_listens_through_a_louder_band() {
    // The screen can stay up on a mark every few seconds, and the words between them are lost all the same.
    for path in VOICES {
        let on = marks(&mut VadEngine::new(), &under_band(&wav_16k_mono(path), 3.0));
        // The listening loop decodes while the last mark is less than a second old: this window's or one of the 31
        // before it.
        let listens = (0..on.len()).filter(|&i| on[i.saturating_sub(31)..=i].contains(&true));
        let share = 100.0 * listens.count() as f32 / on.len() as f32;
        println!("{path}: listens for {share:.1} %");
        assert!(share >= 55.0, "{path}: {share:.1} %");
    }
}

#[test]
fn a_broken_window_is_silence() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut broken = window(-35.0);
        broken[100] = bad;
        // The voice after it is heard as after a silent window. It is a quiet one: a running level or a detector that
        // the window had broken would miss it.
        let voice = moved(&over_hiss(&wav_16k_mono(VOICES[0]), 6.0), -30.0);
        let after = |w: [f32; WINDOW]| {
            let audio = [voice[..WINDOW * 60].to_vec(), w.to_vec(), voice.clone()].concat();
            marks(&mut VadEngine::new(), &audio)
        };
        let (heard, wanted) = (after(broken), after([0.0; WINDOW]));
        assert!(heard == wanted, "{bad} was not silence");
        assert!(heard[62..].contains(&true), "the voice is not heard at all");
    }
}

#[test]
fn a_reset_engine_hears_what_a_new_one_hears() {
    let voice = over_hiss(&wav_16k_mono(VOICES[0]), 6.0);
    let mut used = VadEngine::new();
    // Ends inside a window and inside speech, at another level.
    used.process(&voice[..WINDOW * 60 + 100]);
    assert!(used.is_in_speech());
    used.reset();
    let quiet = moved(&voice, -30.0);
    let (heard, wanted) = (
        marks(&mut used, &quiet),
        marks(&mut VadEngine::new(), &quiet),
    );
    assert!(
        heard == wanted,
        "the engine kept something of the feed before"
    );
}

/// A detector whose band gate counts each loud window as speech, whatever the voice detector makes of it, so the
/// rules for the start and the end of a mark show window by window.
fn gated() -> VadEngine {
    let mut vad = VadEngine::new();
    vad.set_band_gate(Some(-45.0));
    vad
}

/// A tone of 1 kHz at -35 dBFS in the windows that are `loud`, nothing in the others.
fn beats(loud: &[bool]) -> Vec<f32> {
    let tone = |i: usize| 0.025 * (std::f32::consts::TAU * i as f32 / 16.0).sin();
    (0..loud.len() * WINDOW)
        .map(|i| if loud[i / WINDOW] { tone(i) } else { 0.0 })
        .collect()
}

#[test]
fn a_mark_starts_after_250_ms_of_sound_and_ends_after_300_ms_of_quiet() {
    // 31 windows of sound, 20 of nothing. 250 ms are full in the 8th window, 300 ms in the 10th.
    let loud: Vec<bool> = (0..51).map(|i| i < 31).collect();
    let on = marks(&mut gated(), &beats(&loud));
    let wanted: Vec<bool> = (0..51).map(|i| (7..31 + 9).contains(&i)).collect();
    assert_eq!(on, wanted);
}

#[test]
fn a_mark_that_goes_on_for_40_s_ends_with_its_sound() {
    // Hum that the detector takes for a voice.
    let mut vad = VadEngine::new();
    let on = marks(&mut vad, &hum(-50.0, 0.0, 40));
    let on = on.iter().filter(|&&on| on).count();
    assert!(on > 1100, "on for {on} of 1250 windows: the case is gone");
    let after = marks(&mut vad, &[0.0; WINDOW * 20]);
    assert!(!after[19], "on after 640 ms of nothing");
}
