//! The `Recognizer` trait and Whisper's rolling window. The
//! window, hop, gate, bias flag and stream timestamps are tested with a fake
//! decoder, so they run in CI. The test that runs Whisper Tiny on the 10 s
//! fixture skips when the model is not downloaded (CI has none) and is run
//! locally.

use anyhow::anyhow;
use std::time::Duration;
use std::time::Instant;
use voxxa_lib::transcription::fallback::Change;
use voxxa_lib::transcription::recognizer::{hop_for, words_from_tokens, PassTimes, SLOW_PASS_MS};
use voxxa_lib::transcription::{
    self, Decode, DecoderSettings, Hypothesis, Recognizer, Rolling, Stitcher, Word,
};
use voxxa_lib::{TranscriptionEngine, WhisperModel};

/// A prayer written for voxxa, read by a computer voice (fixtures/SOURCES.md), 16 kHz mono 16-bit PCM, 15.3 s.
const PRAYER_WAV: &str = "tests/fixtures/voxxad/prayer-second-voice.wav";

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

/// Remembers every window and prompt it is given and hears one word per
/// second of window, at 0.25 s, 1.25 s, ... from the window's start.
#[derive(Default)]
struct Fake {
    windows: Vec<usize>,
    prompts: Vec<Option<String>>,
    fail: Vec<usize>,
    /// After so many windows a model with this pass time listens.
    changes: Vec<(usize, Option<u128>)>,
}

impl Decode for Fake {
    fn decode(&mut self, window: &[f32], prompt: Option<&str>) -> anyhow::Result<Vec<Word>> {
        self.windows.push(window.len());
        self.prompts.push(prompt.map(String::from));
        if self.fail.contains(&(self.windows.len() - 1)) {
            return Err(anyhow!("whisper failed"));
        }
        let secs = window.len() / 16000;
        Ok((0..secs)
            .map(|i| (format!("w{i}"), i as f32 + 0.25, 0.9))
            .collect())
    }
    fn changed(&mut self) -> Option<Change> {
        let mut changes = self.changes.iter();
        let (_, pass_ms) = *changes.find(|(n, _)| *n == self.windows.len())?;
        Some(Change {
            pass_ms,
            ..Change::default()
        })
    }
}

/// The card failed, or is back. A hop that is too short for the processor would leave the loop behind for good.
#[test]
fn another_listener_brings_its_own_hop() {
    let mut r = Rolling::new(Fake {
        changes: vec![(2, Some(290)), (5, None)],
        ..Fake::default()
    });
    let hyps = feed_secs(&mut r, 6);
    let ends: Vec<f32> = hyps.iter().map(|h| h.end).collect();
    // The place of the next window is set when a pass begins, so it still has the old hop.
    assert_eq!(ends, [1.0, 2.0, 3.0, 3.5, 4.0, 4.5, 5.0, 6.0]);
    assert_eq!(r.changed(), None, "only what the last feed changed");
}

/// Feed `secs` of silence in 100 ms chunks.
fn feed_secs(r: &mut Rolling<Fake>, secs: usize) -> Vec<Hypothesis> {
    (0..secs * 10).flat_map(|_| r.feed(&[0.0; 1600])).collect()
}

#[test]
fn rolling_decodes_once_a_second_over_the_last_five_seconds() {
    let mut r = Rolling::new(Fake::default());
    let hyps = feed_secs(&mut r, 8);
    let ends: Vec<f32> = hyps.iter().map(|h| h.end).collect();
    assert_eq!(ends, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    // The window grows to 5 s, then slides.
    assert_eq!(r.fed(), 8 * 16000);
    let windows = &r.decoder().windows;
    assert_eq!(windows[..], [1, 2, 3, 4, 5, 5, 5, 5].map(|s| s * 16000));
}

#[test]
fn word_times_are_stream_time_not_window_time() {
    let mut r = Rolling::new(Fake::default());
    let hyps = feed_secs(&mut r, 8);
    // At 8 s the window is 3..8 s: the fake's word at 0.25 s is at 3.25 s.
    let last = hyps.last().unwrap();
    let starts: Vec<f32> = last.words.iter().map(|w| w.1).collect();
    assert_eq!(starts, [3.25, 4.25, 5.25, 6.25, 7.25]);
    assert_eq!(last.text(), "w0 w1 w2 w3 w4");
    // As the conductor takes them: the same words, their starts in ms.
    let heard = last.heard().into_iter().map(|w| (w.text, w.at));
    let want = [3250, 4250, 5250, 6250, 7250].into_iter().enumerate();
    assert!(heard.eq(want.map(|(i, at)| (format!("w{i}"), at))));
    for h in &hyps {
        assert!(h.words.windows(2).all(|w| w[0].1 <= w[1].1), "{h:?}");
        assert!(h.words.iter().all(|w| w.1 >= h.end - 5.0 && w.1 <= h.end));
    }
}

#[test]
fn a_closed_gate_skips_hops_but_keeps_stream_time() {
    let mut r = Rolling::new(Fake::default());
    assert_eq!(feed_secs(&mut r, 2).len(), 2);
    r.gate(false);
    assert!(
        feed_secs(&mut r, 3).is_empty(),
        "nothing decoded while closed"
    );
    r.gate(true);
    let hyps = feed_secs(&mut r, 1);
    // The next hop decodes the newest 5 s, timed in stream seconds.
    assert_eq!(hyps.len(), 1);
    assert_eq!(hyps[0].end, 6.0);
    assert_eq!(hyps[0].words[0].1, 1.25);
}

#[test]
fn several_hops_in_one_feed_decode_once_on_the_newest_window() {
    let mut r = Rolling::new(Fake::default());
    // 3.5 s at once (a loop that fell behind and drained its queue).
    let hyps = r.feed(&vec![0.0; 56000]);
    assert_eq!(hyps.len(), 1);
    assert_eq!(hyps[0].end, 3.5);
    // The next boundary is 4 s, not 1 s.
    assert!(r.feed(&[0.0; 4000]).is_empty());
    assert_eq!(r.feed(&[0.0; 4000])[0].end, 4.0);
}

#[test]
fn bias_reaches_the_engine_only_when_enabled() {
    let mut r = Rolling::new(Fake::default());
    r.bias("Iguronu ovivareko, fivase jax\nUlukodu mifatot omojopog");
    feed_secs(&mut r, 1);
    r.bias_enabled = true;
    feed_secs(&mut r, 1);
    r.bias("   ");
    feed_secs(&mut r, 1);
    let biased = "Iguronu ovivareko, fivase jax Ulukodu mifatot omojopog";
    let prompts = &r.decoder().prompts;
    assert_eq!(prompts[..], [None, Some(biased.to_string()), None]);
}

#[test]
fn a_failed_decode_is_one_hypothesis_with_an_error_and_an_empty_one_is_none() {
    let fake = Fake {
        fail: vec![1],
        ..Fake::default()
    };
    let mut r = Rolling::new(fake);
    let hyps = feed_secs(&mut r, 3);
    let errors: Vec<_> = hyps.iter().map(|h| h.error.as_deref()).collect();
    assert_eq!(errors, [None, Some("whisper failed"), None]);
    assert!(hyps[1].words.is_empty());
    // A window the fake hears nothing in gives no hypothesis at all.
    let mut r = Rolling::new(Fake::default());
    r.hop_ms = 500;
    let hyps = feed_secs(&mut r, 1);
    assert_eq!(r.decoder().windows, [8000, 16000]);
    assert_eq!(hyps.iter().map(|h| h.end).collect::<Vec<_>>(), [1.0]);
}

/// `text`'s words, one every `step` seconds from `from`.
fn timed(text: &str, from: f32, step: f32) -> Vec<Word> {
    (text.split_whitespace().enumerate())
        .map(|(i, w)| (w.to_string(), from + i as f32 * step, 0.9))
        .collect()
}

/// What the stitcher hands on for a window that ends with its last word.
fn next(s: &mut Stitcher, words: &[Word]) -> Option<String> {
    s.next(words, words.last().unwrap().1 + 0.4)
}

#[test]
fn the_stitcher_hands_on_only_the_words_a_window_adds() {
    let mut s = Stitcher::default();
    // The first window is all new.
    let first = timed(
        "Iguronu ovivareko, fivase jax mimeguyu eseku gefebite",
        0.5,
        0.4,
    );
    assert_eq!(
        next(&mut s, &first).as_deref(),
        Some("Iguronu ovivareko, fivase jax mimeguyu eseku gefebite")
    );
    // One second later: the window lost two words at its start and gained
    // three at its end; Whisper heard the cut-off "ovivareko" as "vareko" and the
    // case and commas differ. Three new words are under the conductor's 4,
    // so they are held ...
    let mut second = timed(
        "vareko fivase jax mimeguyu Eseku, gefebite ulukodu mifatot omojopog",
        0.9,
        0.4,
    );
    second[0].1 = 0.95;
    assert_eq!(next(&mut s, &second), None);
    // ... until the next hop brings a fourth.
    let third = timed(
        "mimeguyu eseku gefebite ulukodu mifatot omojopog yoyuti",
        2.1,
        0.4,
    );
    assert_eq!(
        next(&mut s, &third).as_deref(),
        Some("ulukodu mifatot omojopog yoyuti")
    );
    // A window with nothing new gives nothing.
    let fourth = timed("eseku gefebite ulukodu mifatot omojopog yoyuti", 2.5, 0.4);
    assert_eq!(next(&mut s, &fourth), None);
}

/// A made-up text sung at `rate` words a second from the stream's start, one decode per `hop` seconds.
/// As Whisper does, it mishears the word its window's end cuts ("...ish"), and says nothing of a
/// window under a second (whisper.cpp 1.7.1, `whisper_full_with_state`).
struct Sung {
    said: Vec<String>,
    rate: f32,
    hop: f32,
    passes: usize,
}

impl Decode for Sung {
    fn decode(&mut self, window: &[f32], _: Option<&str>) -> anyhow::Result<Vec<Word>> {
        self.passes += 1;
        let end = self.passes as f32 * self.hop;
        let start = end - window.len() as f32 / 16_000.0;
        let words = (self.said.iter().enumerate()).filter_map(|(i, word)| {
            let (from, to) = (i as f32 / self.rate, (i as f32 + 0.8) / self.rate);
            let cut = if to > end { "ish" } else { "" };
            (from >= start && from < end && end >= 1.0)
                .then(|| (format!("{word}{cut}"), from - start, 0.9))
        });
        Ok(words.collect())
    }
}

/// At two passes a second a window's end cuts a word at almost every hop. The conductor
/// still gets every word once and in order, at both rates; under four at the very end stay held. The
/// refrain returns after more words than the stitcher keeps: sooner, it can be taken for the first one.
#[test]
fn the_stitcher_hands_on_the_same_words_at_one_and_at_two_passes_a_second() {
    let refrain = "zamtor ulib neska fovvi lurda oppit gren sahuul ";
    let text = "brolka nim tessaro uv klent ragoos hibba dwey marnoc ist feluvi togg ".to_string()
        + refrain
        + "skarn wex ilodda pumret vy choss andrulka befitt zor quillam nedge ossk "
        + "tibrem ollow jask perrin dofe muxal rin bantock hesh ulvi crade noy fesk wolt "
        + refrain;
    let said: Vec<String> = text.split_whitespace().map(String::from).collect();
    for rate in [1.5, 2.0, 2.5, 3.0] {
        for hop_ms in [1000, 500] {
            let mut r = Rolling::new(Sung {
                said: said.clone(),
                rate,
                hop: hop_ms as f32 / 1000.0,
                passes: 0,
            });
            r.hop_ms = hop_ms;
            let mut stitcher = Stitcher::default();
            let mut handed: Vec<String> = Vec::new();
            for _ in 0..(said.len() as f32 / rate) as usize * 10 + 20 {
                for h in r.feed(&[0.0; 1600]) {
                    let text = stitcher.next(&h.words, h.end).unwrap_or_default();
                    handed.extend(text.split(' ').filter(|w| !w.is_empty()).map(String::from));
                }
            }
            let at = format!("{rate} words a second, a pass every {hop_ms} ms");
            let words: Vec<&str> = (handed.iter())
                .map(|w| w.strip_suffix("ish").unwrap_or(w))
                .collect();
            assert!(words.len() + 4 > said.len(), "{at}: {}", words.len());
            assert_eq!(words, said[..words.len().min(said.len())], "{at}");
        }
    }
}

/// A held word is handed on as the newest window hears it, not as the window that cut it did.
#[test]
fn a_held_word_is_handed_on_as_the_newest_window_hears_it() {
    let mut s = Stitcher::default();
    assert!(next(&mut s, &timed("brolka nim tessaro uv", 0.0, 0.5)).is_some());
    assert_eq!(
        next(&mut s, &timed("brolka nim tessaro uv klen", 0.0, 0.5)),
        None
    );
    let whole = timed("nim tessaro uv klent ragoos hibba dwey", 0.5, 0.5);
    assert_eq!(
        next(&mut s, &whole).as_deref(),
        Some("klent ragoos hibba dwey")
    );
    // More new words than the stitcher keeps are handed on all the same.
    let mut s = Stitcher::default();
    let long: Vec<String> = (0..40).map(|i| format!("lej{i}")).collect();
    let long = long.join(" ");
    assert_eq!(next(&mut s, &timed(&long, 20.0, 0.1)), Some(long));
}

/// Verse 2, a 2 s pause, a prayer: the
/// first window after the pause can still hold the verse's last four words from
/// before it. They are recognised as heard, and only what follows is new:
/// first the word that waited for more before the pause. (Word times
/// cannot tell them apart: after a pause Whisper may time new words seconds
/// early, into the silence.)
#[test]
fn words_from_before_a_short_pause_are_not_handed_on_again() {
    let mut s = Stitcher::default();
    let verse = timed(
        "aketip evu aqi ojo xuj pigazu tefivi fupinaba xuj uqu",
        6.0,
        0.4,
    );
    assert!(next(&mut s, &verse).is_some());
    // "exaz" ends the verse, and is held: one word.
    assert_eq!(
        next(&mut s, &timed("tefivi fupinaba xuj uqu exaz", 8.0, 0.4)),
        None
    );
    let window = timed(
        "fupinaba xuj uqu exaz peguda sotamir lufeko ove jadimub",
        8.4,
        0.3,
    );
    let new = next(&mut s, &window);
    assert_eq!(
        new.as_deref(),
        Some("exaz peguda sotamir lufeko ove jadimub")
    );
}

/// The detector marked nothing for a whole window. What the next window holds and was handed
/// on is known, for the room may have sung on all the while; a line from before it is new again, also
/// when something was written in the quiet after it.
#[test]
fn after_a_window_without_a_mark_only_the_words_it_can_hold_are_known() {
    let line = "brolka nim tessaro uv klent ragoos hibba dwey";
    let long = Duration::from_millis(5400);
    let mut s = Stitcher::default();
    assert_eq!(next(&mut s, &timed(line, 10.0, 0.4)).as_deref(), Some(line));
    s.silence(long);
    let on = timed("klent ragoos hibba dwey marnoc ist feluvi togg", 11.6, 0.4);
    assert_eq!(next(&mut s, &on).as_deref(), Some("marnoc ist feluvi togg"));

    let mut s = Stitcher::default();
    assert_eq!(next(&mut s, &timed(line, 10.0, 0.4)).as_deref(), Some(line));
    assert_eq!(next(&mut s, &timed("zamtor ulib", 16.0, 0.4)), None);
    s.silence(long);
    // A chunk with a mark comes before the window does: the silence before it counts.
    s.silence(Duration::ZERO);
    assert_eq!(next(&mut s, &timed(line, 20.0, 0.4)).as_deref(), Some(line));
}

/// Whisper puts a window's first words up to seconds too early when quiet comes before them. After a
/// gap the later words still say that it is the same singing, so none is handed on twice.
#[test]
fn words_that_whisper_timed_too_early_are_still_known_after_a_gap() {
    let at = |times: [f32; 5]| -> Vec<Word> {
        let line = "brolka nim tessaro uv klent".split(' ');
        line.zip(times)
            .map(|(w, t)| (w.to_string(), t, 0.9))
            .collect()
    };
    let gap = Duration::from_millis(6300);
    // Sung from 13.0 to 14.6 without a mark. The first word is timed at the window's start, in one
    // pass as in the next; then the first two.
    for (old, new) in [
        (
            [10.1, 13.4, 13.8, 14.2, 14.6],
            [12.1, 13.4, 13.8, 14.2, 14.6],
        ),
        (
            [10.1, 10.5, 13.8, 14.2, 14.6],
            [12.1, 12.4, 13.8, 14.2, 14.6],
        ),
    ] {
        let mut s = Stitcher::default();
        assert!(s.next(&at(old), 15.0).is_some());
        s.silence(gap);
        let mut on = at(new);
        on.extend(timed("marnoc", 16.6, 0.4));
        assert_eq!(s.next(&on, 17.0), None, "one new word waits");
        on.extend(timed("ist feluvi togg", 17.0, 0.4));
        assert_eq!(s.next(&on, 18.0).as_deref(), Some("marnoc ist feluvi togg"));
    }
    // The same line sung again after the gap is new.
    let mut s = Stitcher::default();
    assert!(s.next(&at([10.1, 10.4, 10.8, 11.2, 11.6]), 15.0).is_some());
    s.silence(gap);
    let again = s.next(&at([15.4, 15.8, 16.2, 16.6, 17.0]), 17.4);
    assert_eq!(again.as_deref(), Some("brolka nim tessaro uv klent"));
}

/// The newest window says when the last word was sung, not the one that cut it off: 0.7 s before the
/// next word is no pause.
#[test]
fn a_waiting_word_that_the_next_window_places_later_is_kept() {
    let mut s = Stitcher::default();
    assert!(next(&mut s, &timed("brolka nim tessaro uv", 9.0, 0.4)).is_some());
    let mut on = timed("brolka nim tessaro uv klent", 9.0, 0.4);
    on[4].1 = 11.0;
    assert_eq!(s.next(&on, 12.0), None);
    s.silence(Duration::from_millis(1100));
    on[4].1 = 11.9;
    on.extend(timed("marnoc ist feluvi", 12.6, 0.4));
    assert_eq!(
        s.next(&on, 14.0).as_deref(),
        Some("klent marnoc ist feluvi")
    );
}

/// Words that wait for a fourth end with a real pause. Before the next line they would say
/// that the room is still on the old one. A pause takes both: no mark, and no word that follows soon.
#[test]
fn words_that_wait_are_dropped_at_a_pause_and_not_while_the_room_sings_on() {
    let line = "brolka nim tessaro uv klent";
    let after = "marnoc ist feluvi togg";
    let held = |silent: u64| {
        let mut s = Stitcher::default();
        assert!(next(&mut s, &timed("brolka nim tessaro uv", 10.0, 0.4)).is_some());
        assert_eq!(next(&mut s, &timed(line, 10.0, 0.4)), None);
        s.silence(Duration::from_millis(silent));
        s
    };
    // A pass in the pause: the window's end is 2 s after the word that waits.
    let mut s = held(1700);
    assert_eq!(s.next(&timed(line, 10.0, 0.4), 13.6), None);
    let new = next(&mut s, &timed(after, 13.8, 0.4));
    assert_eq!(new.as_deref(), Some(after));
    // No pass in the pause: the next word comes 2 s after it.
    let new = next(&mut held(1700), &timed(after, 13.6, 0.4));
    assert_eq!(new.as_deref(), Some(after));
    // The detector marks a voice all the while: a slow song with long notes.
    let new = next(&mut held(500), &timed(after, 13.6, 2.0));
    assert_eq!(new, Some(format!("klent {after}")));
    // It marks nothing, and the words go on.
    let new = next(&mut held(3000), &timed(after, 12.8, 1.2));
    assert_eq!(new, Some(format!("klent {after}")));
}

#[test]
fn a_repeated_phrase_lines_up_by_word_time() {
    // "uqu uza, uqu uza": the new window's start lines up with either
    // "uqu uza" equally well by the words alone; times decide.
    let mut s = Stitcher::default();
    let sent = timed("volufuv upeyajo ove sejepubeg uqu uza uqu uza", 10.0, 0.5);
    next(&mut s, &sent).unwrap();
    // Starts at the second "uqu" (13 s) and adds "volufuv upeyajo ove sejepubeg" and more.
    let new = timed("uqu uza volufuv upeyajo ove sejepubeg uqu", 13.0, 0.5);
    assert_eq!(
        next(&mut s, &new).as_deref(),
        Some("volufuv upeyajo ove sejepubeg uqu")
    );
}

#[test]
fn word_text_comes_from_the_segment_and_times_from_space_led_tokens() {
    let tok = |text: &str, t: f32, p: f32| (text.to_string(), t, p);
    // U+FFFD is what a token cut inside a UTF-8 letter decodes to on its
    // own; the segment's text has the whole letter.
    let tokens = [
        tok(" Dopik", 0.0, 0.9),
        tok(" lem", 0.5, 0.8),
        tok(",", 0.8, 0.6),
        tok(" mo", 1.0, 0.6),
        tok("\u{fffd}", 1.2, 0.4),
        tok("\u{fffd}wa", 1.3, 0.5),
        tok(" ", 1.5, 0.1),
        tok(" Rofim", 1.6, 0.7),
    ];
    let words = words_from_tokens(" Dopik lem, mo\u{ef}wa Rofim", &tokens);
    let want: Vec<Word> = vec![
        ("Dopik".into(), 0.0, 0.9),
        ("lem,".into(), 0.5, 0.7),
        ("mo\u{ef}wa".into(), 1.0, 0.5),
        ("Rofim".into(), 1.6, 0.7),
    ];
    assert_eq!(words.len(), want.len(), "{words:?}");
    for (got, want) in words.iter().zip(&want) {
        assert_eq!((&got.0, got.1), (&want.0, want.1), "{words:?}");
        assert!((got.2 - want.2).abs() < 1e-6, "{words:?}");
    }
    // More words than space-led tokens: the rest take the last known start.
    let words = words_from_tokens("golut pemak", &[tok(" golut", 2.0, 0.8)]);
    assert_eq!(
        words,
        [("golut".into(), 2.0, 0.8), ("pemak".into(), 2.0, 0.8)]
    );
    assert!(words_from_tokens("", &[]).is_empty());
}

/// Whisper Tiny on 10 s of a prayer, fed in 100 ms chunks
/// with the gate open. Hypotheses come every second, their ends rise by one
/// hop, and every word's start is stream time: inside its window and in order.
#[test]
fn whisper_tiny_on_a_10_s_wav_gives_monotonically_increasing_timestamps() {
    let mut engine = TranscriptionEngine::new();
    if !engine.is_model_downloaded(&WhisperModel::Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not in {:?}", engine.model_dir());
        return;
    }
    engine.load_model(&WhisperModel::Tiny, |_, _| None).unwrap();
    let mut audio = wav_16k_mono(PRAYER_WAV);
    audio.truncate(164_000);
    let mut r = Rolling::new(engine);
    let mut hyps = Vec::new();
    for chunk in audio.chunks(1600) {
        let started = Instant::now();
        let heard = r.feed(chunk);
        if let Some(h) = heard.first() {
            let ms = started.elapsed().as_millis();
            eprintln!("hop end {:>4.1} s  {ms:>5} ms  {}", h.end, h.text());
        }
        hyps.extend(heard);
    }
    assert!(hyps.iter().all(|h| h.error.is_none()), "{hyps:?}");
    assert!(
        hyps.len() >= 8,
        "{} hypotheses in 10 s of speech",
        hyps.len()
    );
    assert!(hyps.windows(2).all(|p| p[1].end > p[0].end), "{hyps:?}");
    for h in &hyps {
        let starts: Vec<f32> = h.words.iter().map(|w| w.1).collect();
        assert!(starts.windows(2).all(|p| p[0] <= p[1]), "{h:?}");
        assert!(
            starts.iter().all(|&t| t >= h.end - 5.0 && t <= h.end),
            "{h:?}"
        );
    }
    // Stream time, not window time: as the window slides, its first word
    // starts later (in window time it would always be near 0). Whisper
    // times the same word a few 10 ms ticks apart in two windows, so a
    // step back of up to 50 ms is jitter, not a reset.
    let first: Vec<f32> = hyps.iter().map(|h| h.words[0].1).collect();
    eprintln!("first word starts: {first:?}");
    assert!(first.windows(2).all(|p| p[1] >= p[0] - 0.05), "{first:?}");
    assert!(first[first.len() - 1] - first[0] >= 3.0, "{first:?}");
    let late = hyps.iter().filter(|h| h.end > 6.0).collect::<Vec<_>>();
    assert!(late.iter().all(|h| h.words.iter().all(|w| w.1 >= 1.0)));
    let all: String = hyps
        .iter()
        .map(Hypothesis::text)
        .collect::<Vec<_>>()
        .join(" ");
    assert!(all.to_lowercase().contains("morning"), "{all}");
}

/// The pass times are nearest-rank percentiles, and a
/// session with no pass reads 0, not a panic.
#[test]
fn pass_times_are_nearest_rank_and_an_empty_session_is_zero() {
    let times = |n, median, p95, max| PassTimes {
        n,
        median,
        p95,
        max,
    };
    assert_eq!(PassTimes::of(&mut []), times(0, 0, 0, 0));
    assert_eq!(PassTimes::of(&mut [700]), times(1, 700, 700, 700));
    // 100 unsorted passes of 1..=100 ms: rank 50, 95 and 100.
    let mut v: Vec<u32> = (1..=100).rev().collect();
    assert_eq!(PassTimes::of(&mut v), times(100, 50, 95, 100));
    // 20 passes: ceil(0.95 * 20) = 19, so the slowest pass is not the p95.
    let mut v: Vec<u32> = (1..=20).collect();
    assert_eq!(PassTimes::of(&mut v), times(20, 10, 19, 20));
    assert_eq!(SLOW_PASS_MS, 1000);
}

/// Two passes a second where the timed pass took 300 ms or less, else one; none was
/// timed on the processor.
#[test]
fn two_passes_a_second_only_where_a_pass_takes_300_ms_or_less() {
    let hops = [Some(0), Some(299), Some(300), Some(301), Some(700), None].map(hop_for);
    assert_eq!(hops, [500, 500, 500, 1000, 1000, 1000]);
}

/// Every decoder pass is timed, a failed one too, and the time is wall-clock.
#[test]
fn rolling_times_every_pass_including_a_failed_one() {
    struct Slow(Fake);
    impl Decode for Slow {
        fn decode(&mut self, w: &[f32], p: Option<&str>) -> anyhow::Result<Vec<Word>> {
            std::thread::sleep(std::time::Duration::from_millis(25));
            self.0.decode(w, p)
        }
    }
    let mut r = Rolling::new(Slow(Fake {
        fail: vec![1],
        ..Fake::default()
    }));
    let _ = (0..50).flat_map(|_| r.feed(&[0.0; 1600])).count();
    assert_eq!(r.pass_ms.len(), r.decoder().0.windows.len());
    assert_eq!(r.pass_ms.len(), 5);
    assert!(r.pass_ms.iter().all(|&ms| (25..1000).contains(&ms)));
}

/// One reused `WhisperState`, and the other settings, decode the same
/// window to the same words as a fresh state per window. Skips without the
/// Tiny model (CI has none); run locally. Compares, never prints, the words.
#[test]
fn a_reused_state_hears_what_a_fresh_state_hears() {
    let probe = TranscriptionEngine::new();
    if !probe.is_model_downloaded(&WhisperModel::Tiny) {
        eprintln!("skipped: ggml-tiny.bin is not in {:?}", probe.model_dir());
        return;
    }
    let audio = wav_16k_mono(PRAYER_WAV);
    let heard = |decoder: DecoderSettings| {
        let mut engine = TranscriptionEngine::new();
        engine.set_decoder(decoder);
        engine.load_model(&WhisperModel::Tiny, |_, _| None).unwrap();
        let windows = [&audio[..80_000], &audio[16_000..96_000]];
        windows.map(|w| engine.words(w, None).unwrap().len())
    };
    let fresh = heard(DecoderSettings::default());
    let reused = heard(DecoderSettings {
        reuse_state: true,
        ..DecoderSettings::default()
    });
    assert_eq!(fresh, reused);
    let tuned = DecoderSettings {
        reuse_state: true,
        temperature_inc: Some(0.0),
        max_tokens: Some(48),
        n_threads: Some(2),
        audio_ctx: Some(300),
    };
    let tuned = heard(tuned);
    assert!(tuned.iter().all(|&n| n > 0), "{tuned:?}");
}

/// A Songs start refuses with no model loaded.
#[tokio::test]
async fn a_songs_start_needs_a_model() {
    let dir = std::env::temp_dir().join(format!("voxxa-arm-{}", std::process::id()));
    let engine = TranscriptionEngine::with_model_dir(dir);
    assert_eq!(engine.decoder(), DecoderSettings::default());
    let engine = tokio::sync::Mutex::new(engine);
    let refused = transcription::arm(&engine).await.unwrap_err();
    assert!(refused.starts_with("No Whisper model loaded"), "{refused}");
}

/// The app's decoder comes with the model that came in, so Tiny picked after
/// Base (a build without the card allows it during Songs) never keeps Base's shorter encoder context.
/// Skips without the two models (CI has none); run locally.
#[tokio::test]
async fn the_apps_decoder_comes_with_the_model() {
    let engine = TranscriptionEngine::new();
    let models = [WhisperModel::Base, WhisperModel::Tiny];
    if !models.iter().all(|m| engine.is_model_downloaded(m)) {
        eprintln!("skipped: Base and Tiny are not in {:?}", engine.model_dir());
        return;
    }
    let engine = tokio::sync::Mutex::new(engine);
    for (model, frames) in models.iter().zip([Some(512), None]) {
        transcription::load(&engine, model).await.unwrap();
        transcription::arm(&engine).await.unwrap();
        let engine = engine.lock().await;
        assert_eq!(engine.decoder().audio_ctx, frames, "{model:?}");
        assert!(engine.decoder().reuse_state, "{model:?}");
    }
}
