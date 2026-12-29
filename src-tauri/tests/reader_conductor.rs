//! The conductor with the reader (`SmartConfig.reader`): the waits, the words that
//! count after a blank or a move at the end of a slide, the slide just left, today's rule beside it,
//! the operator's moves, and what a trace line says. What no move may pass (STOP, HOLD, Manual, an
//! uncertain position, the set's bounds) is tested where it is enforced, in `dispatch.rs`. No lyrics
//! here: the words are drawn by a fixed rule.

use std::time::{Duration, Instant};
use voxxa_lib::evidence::reader::{ReaderConfig, Why, BACK, BEGIN, END, FAR, NEXT};
use voxxa_lib::listen::{Heard, Input};
use voxxa_lib::{Action, Conductor, SmartConfig, Song};

#[path = "common/made_up.rs"]
mod made_up;
use made_up::made_up;

/// Eight words a slide, no word twice.
const WORDS: usize = 8;
/// The slides of each song, and its sections. Song 0 is one part, song 1 has none and is short, song 2
/// has two.
const SONGS: [(usize, &[&[usize]]); 3] =
    [(4, &[&[0, 1, 2, 3]]), (2, &[]), (4, &[&[0, 1], &[2, 3]])];

fn songs(words: &[String]) -> Vec<Song> {
    let mut slides = words.chunks(WORDS).map(|w| w.join(" "));
    let song = |&(n, parts): &(usize, &[&[usize]])| {
        let slides: Vec<_> = (0..n)
            .map(|i| serde_json::json!({ "id": i, "text": slides.next().unwrap() }))
            .collect();
        let parts: Vec<_> = (parts.iter())
            .map(|p| serde_json::json!({ "kind": "verse", "slides": p }))
            .collect();
        serde_json::from_value(
            serde_json::json!({ "title": "Made up", "slides": slides, "sections": parts }),
        )
        .unwrap()
    };
    SONGS.iter().map(song).collect()
}

/// A conductor, a clock in ms, and every word said so far with its time.
struct Room {
    c: Conductor,
    words: Vec<String>,
    said: Vec<Heard>,
    t0: Instant,
}

impl Room {
    fn new(reader: Option<ReaderConfig>) -> Room {
        let words = made_up(10 * WORDS + 20);
        let config = SmartConfig {
            reader,
            ..SmartConfig::default()
        };
        Room {
            c: Conductor::new(songs(&words), config),
            words,
            said: Vec::new(),
            t0: Instant::now(),
        }
    }

    /// The same songs, but this slide is switched off in FreeShow.
    fn with_off(mut self, song: usize, slide: usize, cfg: ReaderConfig) -> Room {
        let mut songs = songs(&self.words);
        songs[song].slides[slide].kind = Some("off".into());
        let config = SmartConfig {
            reader: Some(cfg),
            ..SmartConfig::default()
        };
        self.c = Conductor::new(songs, config);
        self
    }

    /// The slide went up at 0 ms, by the operator's hand, and sound has been heard since.
    fn showing(song: usize, slide: usize, cfg: ReaderConfig) -> Room {
        let mut room = Room::new(Some(cfg));
        room.c.anchor(song, slide, room.t0, false);
        room
    }

    /// The end of slide 1 is sung up to 10 s, then nobody sings: voxxa empties the screen at 15 s. The
    /// clock stands at `ms`.
    fn emptied(cfg: ReaderConfig, ms: u64) -> Room {
        let mut room = Room::showing(0, 1, cfg);
        let sung = room.line(0, 1, 4, WORDS);
        assert_eq!(room.say(sung, 10_000), "-");
        assert_eq!(room.ticks(10_000, ms), [(15_000, "blank".to_string())]);
        room
    }

    fn at(&self, ms: u64) -> Instant {
        self.t0 + Duration::from_millis(ms)
    }

    /// Words `from..to` of one slide.
    fn line(&self, song: usize, slide: usize, from: usize, to: usize) -> Vec<String> {
        let before: usize = SONGS[..song].iter().map(|s| s.0).sum();
        let first = (before + slide) * WORDS;
        self.words[first + from..first + to].to_vec()
    }

    /// Words of no song.
    fn talk(&self, from: usize, to: usize) -> Vec<String> {
        self.words[10 * WORDS..][from..to].to_vec()
    }

    /// The words are said, 200 ms apart, the last one just before `ms`; then the window that ends there.
    fn say(&mut self, words: Vec<String>, ms: u64) -> String {
        self.apply(Input::Speech, ms);
        self.say_unheard(words, ms)
    }

    /// [`Room::say`] where the voice detector heard nothing.
    fn say_unheard(&mut self, words: Vec<String>, ms: u64) -> String {
        let first = ms - 200 * words.len() as u64;
        let word = |(i, text)| Heard {
            text,
            at: first + 200 * i as u64,
        };
        self.said.extend(words.into_iter().enumerate().map(word));
        self.window(ms)
    }

    /// The 5 s of sound that end at `ms`.
    fn window(&mut self, ms: u64) -> String {
        let inside = |w: &&Heard| w.at < ms && w.at + 5000 >= ms;
        let words = self.said.iter().filter(inside).cloned().collect();
        self.apply(Input::Window(words), ms)
    }

    fn heard(&mut self, words: Vec<String>, ms: u64) -> String {
        self.apply(Input::Heard(words.join(" ")), ms)
    }

    fn apply(&mut self, input: Input, ms: u64) -> String {
        name(&self.c.apply(&input, self.at(ms)))
    }

    /// Ticks every 200 ms after `from`, up to `to`: what came, and when.
    fn ticks(&mut self, from: u64, to: u64) -> Vec<(u64, String)> {
        (from / 200 + 1..=to / 200)
            .map(|i| (200 * i, self.apply(Input::Tick, 200 * i)))
            .filter(|(_, went)| went != "-")
            .collect()
    }

    /// Nobody sings from `from` to `to`: the loop's ticks, and its windows with the words said before.
    /// What came, and when.
    fn quiet(&mut self, from: u64, to: u64) -> Vec<(u64, String)> {
        let mut came = Vec::new();
        for ms in (from..=to).step_by(100) {
            came.push((ms, self.apply(Input::Tick, ms)));
            if ms % 500 == 100 {
                came.push((ms, self.window(ms)));
            }
        }
        came.retain(|(_, went)| went != "-");
        came
    }

    /// The band plays on from `from` to `to`, so the detector stays on and the passes go on, two a
    /// second. No two of them hear a word the same way: the last one is cut, one in four is misheard,
    /// and each starts up to 100 ms earlier or later. What came, and when.
    fn band(&mut self, from: u64, to: u64) -> Vec<(u64, String)> {
        let mut came = Vec::new();
        for ms in (from..=to).step_by(100) {
            self.apply(Input::Speech, ms);
            came.push((ms, self.apply(Input::Tick, ms)));
            if ms % 500 != 0 {
                continue;
            }
            let pass = ms / 500;
            let mut words = Vec::new();
            for (i, word) in (0..).zip(&self.said) {
                let cut = (ms.saturating_sub(word.at) / 60).min(6) as usize;
                if cut < 2 || word.at + 5000 < ms {
                    continue;
                }
                let text = match (i + pass) % 4 {
                    0 => word.text.chars().rev().collect(),
                    _ => word.text[..cut].to_string(),
                };
                let at = word.at + 50 * ((i + 3 * pass) % 5) - 100;
                words.push(Heard { text, at });
            }
            if !words.is_empty() {
                came.push((ms, self.apply(Input::Window(words), ms)));
            }
        }
        came.retain(|(_, went)| went != "-");
        came
    }

    /// The song and slide the conductor holds.
    fn here(&self) -> Option<(usize, usize)> {
        let mut first = 0;
        for (song, (n, _)) in SONGS.iter().enumerate() {
            if self.c.current_song() == Some(song) {
                return Some((song, self.c.current_index() - first));
            }
            first += n;
        }
        None
    }

    fn rule(&self) -> Option<u8> {
        self.c.reader_move().map(|why| why.rule)
    }
}

fn name(action: &Action) -> String {
    match action {
        Action::Noop => "-".into(),
        Action::Blank => "blank".into(),
        Action::Unblank => "unblank".into(),
        Action::Goto {
            song_index: song,
            slide_in_song: slide,
            ..
        } => format!("{song}/{slide}"),
    }
}

fn cfg() -> ReaderConfig {
    ReaderConfig::default()
}

fn warm() -> ReaderConfig {
    ReaderConfig {
        warm: 25.0,
        ..cfg()
    }
}

fn ahead() -> ReaderConfig {
    ReaderConfig {
        ahead: true,
        ..cfg()
    }
}

#[test]
fn a_window_moves_the_slide_and_says_why_in_numbers() {
    let mut room = Room::showing(0, 1, cfg());
    let sung = [room.line(0, 1, 4, 8), room.line(0, 2, 0, 2)].concat();
    assert_eq!(room.say(sung.clone(), 10_000), "0/2");
    let why = Why {
        rule: NEXT,
        right: 2,
        score: 6.6,
    };
    assert_eq!(room.c.reader_move(), Some(why));
    assert_eq!(room.here(), Some((0, 2)));
    // It speaks of the last input only.
    room.apply(Input::Tick, 10_200);
    assert_eq!(room.c.reader_move(), None);
    // Without the setting a window changes nothing.
    let mut room = Room::new(None);
    room.c.anchor(0, 1, room.t0, false);
    assert_eq!(room.say(sung, 10_000), "-");
    assert_eq!(room.here(), Some((0, 1)));
}

#[test]
fn a_window_with_the_words_of_an_off_slide_starts_and_moves_nothing() {
    let mut room = Room::new(None).with_off(0, 1, cfg());
    let sung = room.line(0, 1, 0, 8);
    assert_eq!(room.say(sung, 5_000), "-");
    let mut room = Room::new(None).with_off(0, 1, cfg());
    room.c.anchor(0, 0, room.t0, false);
    let sung = room.line(0, 1, 0, 8);
    assert_eq!(room.say(sung, 10_000), "-");
    let sung = room.line(0, 2, 0, 4);
    assert_eq!(room.say(sung, 12_000), "0/2");
}

/// The next slide that is on follows in the same part of the song, so the move at the end goes there.
#[test]
fn at_the_end_of_a_slide_voxxa_steps_over_an_off_slide() {
    let mut room = Room::new(None).with_off(0, 1, ahead());
    room.c.anchor(0, 0, room.t0, false);
    let end = room.line(0, 0, 4, 8);
    assert_eq!(room.say(end, 10_000), "-");
    assert_eq!(room.apply(Input::Tick, 10_500), "0/2");
}

#[test]
fn two_moves_are_a_second_and_a_half_apart() {
    let mut room = Room::showing(0, 1, cfg());
    let sung = [room.line(0, 1, 4, 8), room.line(0, 2, 0, 3)].concat();
    assert_eq!(room.say(sung, 10_000), "0/2");
    // The next slide's words are there at once.
    let sung = room.line(0, 3, 0, 5);
    assert_eq!(room.say(sung, 11_499), "-");
    assert_eq!(room.window(11_500), "0/3");
}

#[test]
fn another_song_waits_eight_seconds_after_a_move() {
    let mut room = Room::showing(0, 1, cfg());
    let sung = room.line(2, 1, 1, 7);
    assert_eq!(room.say(sung, 7_999), "-");
    assert_eq!(room.window(8_000), "2/1");
    assert_eq!(room.rule(), Some(BEGIN));
}

#[test]
fn in_the_dark_no_move_waits() {
    let mut room = Room::new(Some(cfg()));
    let sung = room.line(0, 0, 0, 6);
    assert_eq!(room.say(sung, 1_300), "0/0");
    room.c.notify_external_blank();
    room.apply(Input::Tick, 1_400);
    let sung = room.line(2, 1, 0, 6);
    assert_eq!(room.say(sung, 2_600), "2/1", "1.3 s after the last move");
    assert_eq!(room.rule(), Some(BEGIN));
}

#[test]
fn after_a_blank_only_words_heard_since_bring_the_song_back() {
    let mut room = Room::showing(0, 1, cfg());
    let sung = room.line(0, 1, 0, 6);
    assert_eq!(room.say(sung, 10_000), "-");
    room.c.notify_external_blank();
    assert_eq!(room.window(10_200), "-", "its words are from before");
    // The bar is 5 words since the blank, and 4 of the slide.
    let sung = [room.talk(0, 1), room.line(0, 2, 2, 5)].concat();
    assert_eq!(room.say(sung, 11_000), "-");
    let sung = room.line(0, 2, 5, 6);
    assert_eq!(room.say(sung, 11_200), "0/2");
    assert_eq!(room.rule(), Some(BACK));
}

/// A room that starts its line again after a pause: the same words, and new ones.
#[test]
fn after_five_seconds_of_silence_the_same_words_are_new() {
    let mut room = Room::showing(0, 1, cfg());
    let line = room.line(0, 1, 0, 5);
    assert_eq!(room.say(line.clone(), 10_000), "-");
    assert_eq!(room.ticks(10_000, 16_000), [(15_000, "blank".to_string())]);
    assert_eq!(room.say(line, 18_000), "0/1");
}

#[test]
fn the_move_at_the_end_of_a_slide_does_nothing_unless_it_is_on() {
    let mut room = Room::showing(0, 1, cfg());
    let end = room.line(0, 1, 4, 8);
    assert_eq!(room.say(end, 10_000), "-");
    assert_eq!(room.ticks(10_000, 14_000), []);
    assert_eq!(room.here(), Some((0, 1)));
}

#[test]
fn at_the_end_of_a_slide_the_next_one_comes_half_a_second_later() {
    let ended = || {
        let mut room = Room::showing(0, 1, ahead());
        let end = room.line(0, 1, 4, 8);
        assert_eq!(room.say(end, 10_000), "-");
        assert_eq!(room.apply(Input::Tick, 10_499), "-");
        room
    };
    let why = Why {
        rule: END,
        right: 4,
        score: 4.0,
    };
    let mut room = ended();
    assert_eq!(room.apply(Input::Tick, 10_500), "0/2");
    assert_eq!(room.c.reader_move(), Some(why));
    assert_eq!(room.ticks(10_600, 14_000), [], "once");
    // On whatever comes first. A window is read all the same, and today's rule gets its text.
    let mut room = ended();
    assert_eq!(room.window(10_500), "0/2");
    let line = room.line(2, 1, 0, 8);
    assert_eq!(room.heard(line, 10_500), "2/1");
    let mut room = ended();
    let talk = room.talk(0, 4);
    assert_eq!(room.heard(talk, 10_500), "0/2");
    // The loop throws the answer to a sound away, and the log keeps one of many: the move waits for
    // the next input.
    let mut room = ended();
    assert_eq!(room.apply(Input::Speech, 10_500), "-");
    assert_eq!(room.here(), Some((0, 1)));
    assert_eq!(room.apply(Input::Tick, 10_600), "0/2");
}

/// The end of a slide that has just come waits for the dwell, like any move.
#[test]
fn a_slide_that_came_a_second_ago_is_not_left_at_its_end() {
    let ended = |ms: u64| {
        let mut room = Room::showing(0, 1, ahead());
        let end = room.line(0, 1, 4, 8);
        assert_eq!(room.say(end, ms), "-");
        room.ticks(ms, 3_000)
    };
    assert_eq!(ended(1_400), []);
    assert_eq!(ended(1_500), [(2_000, "0/2".to_string())]);
}

#[test]
fn a_later_window_with_the_same_end_does_not_put_the_move_off() {
    let mut room = Room::showing(0, 1, ahead());
    let end = room.line(0, 1, 4, 8);
    assert_eq!(room.say(end, 10_000), "-");
    assert_eq!(room.window(10_400), "-");
    assert_eq!(room.apply(Input::Tick, 10_500), "0/2");
}

#[test]
fn the_move_at_the_end_is_off_when_the_place_or_the_screen_changed_meanwhile() {
    let ended = || {
        let mut room = Room::showing(0, 1, ahead());
        let end = room.line(0, 1, 4, 8);
        assert_eq!(room.say(end, 10_000), "-");
        room
    };
    let mut room = ended();
    room.c.manual_step(-1, room.at(10_100));
    assert_eq!(room.ticks(10_100, 14_000), []);
    assert_eq!(room.here(), Some((0, 0)));
    let mut room = ended();
    room.c.notify_external_blank();
    assert_eq!(room.ticks(10_100, 14_000), []);
    assert_eq!((room.here(), room.c.is_blank()), (Some((0, 1)), true));
    // The song changes while a move waits for a third slide, and song 1 has only two: no panic.
    let mut room = Room::showing(0, 2, ahead());
    let end = room.line(0, 2, 4, 8);
    assert_eq!(room.say(end, 10_000), "-");
    room.c.jump_to_song(1, room.at(10_100));
    assert_eq!(room.ticks(10_100, 14_000), []);
    assert_eq!(room.window(14_000), "-");
    assert_eq!(room.here(), Some((1, 0)));
}

#[test]
fn the_move_at_the_end_stays_inside_a_part_of_the_song() {
    // The last slide of a part, a song without parts, and the last slide of all.
    for (song, slide) in [(2, 1), (1, 0), (2, 3)] {
        let mut room = Room::showing(song, slide, ahead());
        let end = room.line(song, slide, 4, 8);
        assert_eq!(room.say(end, 10_000), "-");
        assert_eq!(room.ticks(10_000, 14_000), [], "{song}/{slide}");
    }
    let mut room = Room::showing(2, 0, ahead());
    let end = room.line(2, 0, 4, 8);
    assert_eq!(room.say(end, 10_000), "-");
    assert_eq!(room.ticks(10_000, 14_000), [(10_600, "2/1".to_string())]);
}

/// Slide 1 ended at 10 s and slide 2 came at 10.6 s.
fn moved_at_the_end() -> Room {
    let mut room = Room::showing(0, 1, ahead());
    let end = room.line(0, 1, 4, 8);
    assert_eq!(room.say(end, 10_000), "-");
    assert_eq!(room.ticks(10_000, 10_600), [(10_600, "0/2".to_string())]);
    room
}

#[test]
fn a_slide_left_too_early_comes_back_with_three_words_heard_since() {
    // The end that moved it is in the next windows too, and does not count.
    let mut room = moved_at_the_end();
    assert_eq!(room.window(12_200), "-");
    let mut room = moved_at_the_end();
    let sung = room.line(0, 1, 3, 5);
    assert_eq!(room.say(sung, 12_100), "-", "two words since");
    let sung = room.line(0, 1, 5, 6);
    assert_eq!(room.say(sung, 12_300), "0/1");
    assert_eq!(room.rule(), Some(FAR));
}

#[test]
fn a_slide_that_came_back_is_not_left_at_its_end_again_before_another_move() {
    let mut room = moved_at_the_end();
    let sung = room.line(0, 1, 3, 6);
    assert_eq!(room.say(sung, 12_300), "0/1");
    let end = room.line(0, 1, 6, 8);
    assert_eq!(room.say(end, 14_000), "-");
    assert_eq!(room.ticks(14_000, 18_000), []);
    // On to slide 2 by its words, back to slide 1 by its words: now its end counts again.
    let sung = room.line(0, 2, 0, 2);
    assert_eq!(room.say(sung, 20_000), "0/2");
    let sung = room.line(0, 1, 0, 4);
    assert_eq!(room.say(sung, 26_000), "0/1");
    let end = room.line(0, 1, 4, 8);
    assert_eq!(room.say(end, 28_000), "-");
    assert_eq!(room.ticks(28_000, 32_000), [(28_600, "0/2".to_string())]);
}

#[test]
fn todays_rule_gets_no_text_in_the_hop_the_reader_moved_in() {
    let mut room = Room::showing(0, 1, cfg());
    let sung = [room.line(0, 1, 4, 8), room.line(0, 2, 0, 2)].concat();
    assert_eq!(room.say(sung, 10_000), "0/2");
    // On its own it would show song 2 for this.
    let line = room.line(2, 1, 0, 8);
    assert_eq!(room.heard(line.clone(), 10_000), "-");
    room.c.notify_external_blank();
    // The next hop, dark, with four words of a slide: it hears again.
    let sung = room.line(2, 1, 0, 4);
    assert_eq!(room.say(sung, 20_000), "-");
    assert_eq!(room.heard(line, 20_000), "2/1");
}

#[test]
fn in_the_dark_todays_rule_reads_only_beside_four_words_of_a_slide() {
    for (right, went) in [(3, "-"), (4, "2/1")] {
        let mut room = Room::new(Some(cfg()));
        let sung = [room.talk(0, 8), room.line(2, 1, 2, 2 + right)].concat();
        assert_eq!(room.say(sung, 10_000), "-");
        let line = room.line(2, 1, 0, 8);
        assert_eq!(room.heard(line, 10_000), went, "{right} right words");
    }
    // While a slide shows it reads every text the reader makes no move on.
    let mut room = Room::showing(0, 1, cfg());
    let talk = room.talk(0, 8);
    assert_eq!(room.say(talk, 10_000), "-");
    let line = room.line(2, 1, 0, 8);
    assert_eq!(room.heard(line, 10_000), "2/1");
}

/// Two texts without a match, 5 s: the slide goes. Three of its words in a window between them say
/// that the room still sings it; its last three too, which are its end.
#[test]
fn three_words_of_the_song_keep_the_slide_up_beside_texts_that_match_nothing() {
    for (from, right, blanks) in [(2, 2, true), (2, 3, false), (5, 3, false)] {
        let mut room = Room::showing(0, 1, cfg());
        let talk = room.talk(0, 5);
        assert_eq!(room.heard(talk.clone(), 10_000), "-");
        let sung = room.line(0, 1, from, from + right);
        assert_eq!(room.say(sung, 12_000), "-");
        assert_eq!(room.heard(talk, 12_000), "-");
        room.apply(Input::Speech, 15_100);
        let went = room.apply(Input::Tick, 15_200);
        assert_eq!(went == "blank", blanks, "{right} right words");
    }
}

/// The reader's own move is no hand move to today's rule: its next text does not bar the slide the
/// reader left, and the room may go back to it.
#[test]
fn todays_rule_is_told_where_the_reader_went() {
    let mut room = Room::showing(0, 1, cfg());
    let sung = [room.line(0, 1, 4, 8), room.line(0, 2, 0, 2)].concat();
    assert_eq!(room.say(sung, 10_000), "0/2");
    let talk = room.talk(0, 5);
    assert_eq!(room.say(talk.clone(), 12_000), "-");
    assert_eq!(room.heard(talk, 12_000), "-");
    let sung = room.line(0, 1, 0, 3);
    assert_eq!(room.say(sung, 14_000), "0/1");
}

/// The words that start the silence clock after a hand-back may be the reader's.
#[test]
fn after_a_hand_back_the_readers_words_start_the_silence_clock() {
    let mut room = Room::showing(0, 1, cfg());
    room.apply(Input::Speech, 1_000);
    assert_eq!(room.ticks(1_000, 60_000), []);
    let sung = room.line(0, 1, 2, 5);
    assert_eq!(room.say_unheard(sung, 60_000), "-");
    assert_eq!(room.ticks(60_000, 70_000), [(65_000, "blank".to_string())]);
}

/// Windows come for 5 s after the detector's last mark. A slide that the reader brings up from
/// the dark on words from there, of the song sung last or of another, starts the silence clock, as
/// today's rule does it: or the screen would be empty again in a moment, while the room sings. Words
/// that only keep the slide up do not.
#[test]
fn a_slide_brought_back_on_words_without_a_mark_stays_for_five_seconds() {
    for (song, slide) in [(0, 2), (2, 1)] {
        let mut room = Room::emptied(cfg(), 18_000);
        room.apply(Input::Speech, 18_000);
        let line = room.line(song, slide, 0, 6);
        let up = format!("{song}/{slide}");
        assert_eq!(room.say_unheard(line, 22_400), up);
        assert_eq!(room.ticks(22_400, 23_400), [], "{up}");
        let line = room.line(song, slide, 6, 8);
        assert_eq!(room.say_unheard(line, 23_400), "-");
        let went = room.ticks(23_400, 32_000);
        assert_eq!(went, [(27_400, "blank".to_string())], "{up}");
    }
}

/// The operator went on before the room did. The slide they left stays away until the room sings
/// theirs, as for today's rule.
#[test]
fn the_reader_does_not_go_back_to_the_slide_the_operator_left() {
    let mut room = Room::showing(0, 1, cfg());
    room.apply(Input::Tick, 200);
    room.c.manual_step(1, room.at(8_000));
    let sung = room.line(0, 1, 0, 4);
    assert_eq!(room.say(sung, 10_000), "-");
    assert_eq!(room.here(), Some((0, 2)));
    // Another slide is not barred.
    let sung = room.line(0, 3, 0, 3);
    assert_eq!(room.say(sung, 16_000), "0/3");
    // And once the room has sung the operator's slide, the one before it is a slide like any other.
    let mut room = Room::showing(0, 1, cfg());
    room.apply(Input::Tick, 200);
    room.c.manual_step(1, room.at(8_000));
    let theirs = room.line(0, 2, 0, 4);
    assert_eq!(room.say(theirs.clone(), 10_000), "-");
    assert_eq!(room.heard(theirs, 10_000), "-");
    let sung = room.line(0, 1, 0, 4);
    assert_eq!(room.say(sung, 16_000), "0/1");
}

/// The words before a hand move are still in the windows of the next 5 s. They are the room's on the
/// slide it left, not on the one somebody just put up.
#[test]
fn words_sung_before_a_hand_move_never_undo_it() {
    // The room sang `slide` to its end at 10 s. Slide 2 has the words of slide 0, a repeated chorus.
    let sung = |slide: usize| {
        let mut room = Room::showing(0, slide, cfg());
        let chorus = room.line(0, 0, 0, WORDS);
        assert!(room.c.update_slide_text(2, chorus.join(" ")));
        let line = room.line(0, [0, 1, 0, 3][slide], 0, WORDS);
        assert_eq!(room.say(line, 10_000), "-");
        room
    };
    // A start on slide 3, after the chorus and after another slide.
    for slide in [2, 1] {
        let mut room = sung(slide);
        room.c.anchor(0, 3, room.at(10_100), false);
        assert_eq!(room.quiet(10_100, 16_000), [], "from slide {slide}");
        assert_eq!(room.here(), Some((0, 3)));
    }
    // Next after the chorus; two Nexts, two Backs: only the slide left last was barred.
    for (slide, steps) in [(2, &[1][..]), (1, &[1, 1]), (3, &[-1, -1])] {
        let mut room = sung(slide);
        for (i, &step) in steps.iter().enumerate() {
            let ms = 10_100 + 200 * i as u64;
            room.c.manual_step(step, room.at(ms));
            room.apply(Input::Tick, ms + 100);
        }
        let there = room.here();
        // At 15 s the silence rule clears the screen, with a reader or without.
        assert_eq!(room.quiet(10_400, 14_900), [], "{steps:?} from {slide}");
        assert_eq!(room.here(), there);
    }
    // What is sung from then on counts as ever.
    let mut room = sung(1);
    room.c.anchor(0, 3, room.at(10_100), false);
    let new = room.line(0, 0, 0, 3);
    assert_eq!(room.say(new, 12_000), "0/0");
}

/// The same while the band keeps the detector on. The passes go on, and each hears the old words
/// another way: they are old by when they were sung, not by how they are spelt.
#[test]
fn an_old_word_heard_another_way_is_not_a_new_one() {
    // The room sang slide 1 of song 0; its last word starts at `end`.
    let sung = |end: u64| {
        let mut room = Room::showing(0, 1, cfg());
        let line = room.line(0, 1, 0, WORDS);
        let word = |(i, text)| Heard {
            text,
            at: end - 300 * (WORDS as u64 - 1 - i),
        };
        room.said = (0..).zip(line).map(word).collect();
        assert_eq!(room.band(3_000, end), [], "to {end}");
        room
    };
    for end in (10_000..10_500).step_by(100) {
        for after in [100, 700, 1_000] {
            let moved = end + after;
            let two_nexts = || {
                let mut room = sung(end);
                room.c.manual_step(1, room.at(moved));
                room.apply(Input::Tick, moved);
                room.c.manual_step(1, room.at(moved));
                room
            };
            let mut room = two_nexts();
            assert_eq!(room.band(moved, moved + 9_000), [], "{end} {after}");
            // And then the big button.
            let mut room = two_nexts();
            room.apply(Input::Tick, moved);
            room.c.anchor(0, 3, room.at(moved + 50), false);
            assert_eq!(room.band(moved + 100, moved + 9_000), [], "{end} {after}");
            // The operator's Blank.
            let mut room = sung(end);
            room.c.notify_external_blank();
            assert_eq!(room.band(moved, moved + 9_000), [], "{end} {after}");
        }
    }
}

/// The room has begun slide 2, misheard, when the operator goes on to slide 3 by hand or in the app.
/// The next pass hears those words right. They are old all the same, though slide 2 was never up and
/// so is not the slide the operator left.
#[test]
fn old_words_do_not_bring_up_a_slide_that_was_never_shown() {
    for in_the_app in [false, true] {
        let mut room = Room::showing(0, 1, cfg());
        let line = room.line(0, 2, 0, 4);
        let misheard = line.iter().map(|w| w.chars().rev().collect());
        assert_eq!(room.say(misheard.collect(), 10_000), "-");
        match in_the_app {
            true => room.c.anchor(0, 3, room.at(10_100), false),
            false => {
                room.c.manual_step(1, room.at(10_100));
                room.c.manual_step(1, room.at(10_100));
            }
        }
        for (word, text) in room.said.iter_mut().zip(line) {
            word.text = text;
        }
        assert_eq!(room.quiet(10_100, 14_000), [], "in the app {in_the_app}");
        assert_eq!(room.here(), Some((0, 3)));
    }
}

/// The next pass may place a word a little later than the last one did. It is the same old word.
#[test]
fn an_old_word_placed_a_little_later_is_not_a_new_one() {
    let mut room = Room::showing(0, 1, cfg());
    let line = room.line(0, 1, 0, 5);
    assert_eq!(room.say(line, 10_000), "-");
    room.c.notify_external_blank();
    assert_eq!(room.window(10_100), "-");
    room.said.last_mut().unwrap().at += 150;
    // With the old one it would be 5 words, enough to come back.
    let four = room.line(0, 2, 0, 4);
    assert_eq!(room.say(four, 11_000), "-");
}

/// With the move at a slide's end on: the operator's Next, and Back onto the slide that was sung.
/// Its last word is still in the windows and does not end it a second time.
#[test]
fn an_old_last_word_does_not_end_the_slide_the_operator_went_back_to() {
    let mut room = Room::showing(0, 1, ahead());
    let line = room.line(0, 1, 0, WORDS);
    assert_eq!(room.say(line, 10_000), "-");
    room.c.manual_step(1, room.at(10_200));
    room.apply(Input::Tick, 10_200);
    room.c.manual_step(-1, room.at(10_400));
    assert_eq!(room.quiet(10_400, 14_800), []);
    assert_eq!(room.here(), Some((0, 1)));
}

/// Off, then Songs: the new session's stream counts from 0 again, and what it holds is new.
#[test]
fn the_words_of_a_new_session_are_new() {
    let mut room = Room::showing(0, 1, cfg());
    let line = room.line(0, 1, 0, WORDS);
    assert_eq!(room.say(line, 600_000), "-");
    room.c.manual_step(1, room.at(610_000));
    let line = room.line(0, 3, 0, 3);
    let word = |(i, text): (u64, String)| Heard {
        text,
        at: 1_000 + 300 * i,
    };
    let words = (0..).zip(line).map(word).collect();
    assert_eq!(room.apply(Input::Window(words), 660_000), "0/3");
}

/// A cleared output handed back soon after the last word: after the pause the room sings the same
/// slide again, and it comes back with its words.
#[test]
fn the_same_slide_sung_again_after_a_dark_hand_back_comes_back() {
    let mut room = Room::showing(0, 1, cfg());
    let line = room.line(0, 1, 0, WORDS);
    assert_eq!(room.say(line.clone(), 10_000), "-");
    room.c.notify_external_blank();
    room.c.anchor(0, 1, room.at(12_000), true);
    assert_eq!(room.quiet(12_100, 16_000), []);
    assert_eq!(room.ticks(16_000, 60_000), []);
    assert_eq!(room.say(line[..6].to_vec(), 61_200), "0/1");

    // No pause at all: the room sings one half line over and over.
    let mut room = Room::showing(0, 1, cfg());
    for ms in (6_000..=16_000).step_by(2_000) {
        assert_eq!(room.say(line[..4].to_vec(), ms), "-", "{ms}");
    }
    room.c.notify_external_blank();
    room.c.anchor(0, 1, room.at(16_100), true);
    assert_eq!(room.say(line[..4].to_vec(), 18_000), "-", "too few yet");
    assert_eq!(room.say(line[..4].to_vec(), 20_000), "0/1");
}

/// Two hand moves in a row: the slide that today's rule must not go back to is the one the room sang,
/// not the one passed on the way.
#[test]
fn todays_rule_stays_away_from_the_slide_that_was_sung() {
    let old_words_after = |first: i32, second: i32| {
        let mut room = Room::showing(0, 1, cfg());
        let line = room.line(0, 1, 0, WORDS);
        assert_eq!(room.say(line.clone(), 10_000), "-");
        assert_eq!(room.heard(line.clone(), 10_000), "-");
        room.c.manual_step(first, room.at(10_300));
        assert_eq!(room.ticks(10_300, 10_500), []);
        room.c.manual_step(second, room.at(10_600));
        assert_eq!(room.ticks(10_600, 12_000), []);
        // The late half of the line, misheard before, reaches today's rule as new text.
        let late = [12_200, 12_700, 13_200].map(|ms| room.heard(line[4..].to_vec(), ms));
        (late.concat(), room.here())
    };
    assert_eq!(old_words_after(1, 1), ("---".into(), Some((0, 3))));
    // Back on the slide that was sung: its own words keep it there.
    assert_eq!(old_words_after(1, -1), ("---".into(), Some((0, 1))));
    // Until the room sings it, the slide they came back from is the one to stay away from.
    let mut room = Room::showing(0, 1, cfg());
    room.apply(Input::Tick, 200);
    room.c.manual_step(1, room.at(8_000));
    room.apply(Input::Tick, 8_000);
    room.c.manual_step(-1, room.at(8_500));
    let passed = room.line(0, 2, 0, 3);
    assert_eq!(room.say(passed, 12_000), "-");
    assert_eq!(room.here(), Some((0, 1)));
}

/// The slide the operator left is known by its words: its repeat elsewhere in the song is the same
/// slide, and stays away with it.
#[test]
fn the_repeat_of_the_slide_the_operator_left_stays_away_too() {
    let mut room = Room::showing(0, 0, cfg());
    let chorus = room.line(0, 0, 0, WORDS);
    assert!(room.c.update_slide_text(2, chorus.join(" ")));
    room.apply(Input::Tick, 200);
    room.c.manual_step(1, room.at(8_000));
    // The room is still on the chorus.
    assert_eq!(room.say(chorus[..4].to_vec(), 10_000), "-");
    assert_eq!(room.here(), Some((0, 1)));
}

/// The slide the operator left is a slide of its own song: in the next song that number is free.
#[test]
fn the_slide_the_operator_left_bars_nothing_in_the_next_song() {
    let mut room = Room::showing(0, 1, cfg());
    room.apply(Input::Tick, 200);
    room.c.manual_step(1, room.at(8_000));
    let sung = room.line(2, 0, 0, 6);
    assert_eq!(room.say(sung, 20_000), "2/0");
    let sung = room.line(2, 1, 0, 3);
    assert_eq!(room.say(sung, 23_000), "2/1");
    // The operator starts the next song too.
    let mut room = Room::showing(0, 1, cfg());
    room.apply(Input::Tick, 200);
    room.c.manual_step(1, room.at(8_000));
    room.apply(Input::Tick, 8_000);
    room.c.jump_to_song(2, room.at(9_000));
    let sung = room.line(2, 1, 0, 3);
    assert_eq!(room.say(sung, 12_000), "2/1");
}

/// With the reader on: a slide handed back before a song stays through the band's intro. The
/// words sung before the hand-back do not start its silence clock.
#[test]
fn words_sung_before_a_hand_back_do_not_start_the_silence_clock() {
    for slide in [1, 2] {
        let mut room = Room::showing(0, 1, cfg());
        let sung = room.line(0, 1, 2, WORDS);
        assert_eq!(room.say(sung, 10_000), "-");
        room.c.anchor(0, slide, room.at(10_100), false);
        assert_eq!(room.quiet(10_100, 30_000), [], "slide {slide}");
    }
}

/// The operator saves a setting while voxxa listens (`set_smart_config`).
#[test]
fn a_saved_setting_leaves_what_the_reader_remembers() {
    let save = |room: &mut Room, reader| {
        room.c.set_config(SmartConfig {
            reader: Some(reader),
            ..SmartConfig::default()
        })
    };
    // Dark: the words from before the blank stay old.
    let mut room = Room::showing(0, 1, cfg());
    let sung = room.line(0, 1, 0, 6);
    assert_eq!(room.say(sung, 10_000), "-");
    room.c.notify_external_blank();
    room.apply(Input::Tick, 10_100);
    save(&mut room, cfg());
    assert_eq!(room.quiet(10_200, 16_000), []);
    // A hand move: so do the words from before it.
    let mut room = Room::showing(0, 1, cfg());
    let sung = room.line(0, 1, 0, 6);
    assert_eq!(room.say(sung, 10_000), "-");
    room.c.manual_step(1, room.at(10_100));
    room.apply(Input::Tick, 10_200);
    save(&mut room, cfg());
    assert_eq!(room.quiet(10_300, 14_900), []);
    // The new setting is the one that counts.
    save(&mut room, ReaderConfig { key: 3, ..cfg() });
    let next = room.line(0, 3, 0, 2);
    assert_eq!(room.say(next.clone(), 18_000), "-");
    save(&mut room, cfg());
    assert_eq!(room.window(18_200), "0/3");
}

/// What waits half a second after a slide's end goes with the setting that let it.
#[test]
fn a_move_at_the_end_does_not_outlive_its_setting() {
    let mut room = Room::showing(0, 1, ahead());
    let end = room.line(0, 1, 4, WORDS);
    assert_eq!(room.say(end, 10_000), "-");
    room.c.set_config(SmartConfig {
        reader: Some(cfg()),
        ..SmartConfig::default()
    });
    assert_eq!(room.ticks(10_000, 14_000), []);
}

#[test]
fn after_a_minute_in_the_dark_the_last_song_counts_like_any_other() {
    let never = ReaderConfig { cold: 0.0, ..cfg() };
    for (cfg, at, went) in [
        (never, 90_000, "0/3"),
        (cfg(), 69_800, "0/3"),
        (cfg(), 90_000, "-"),
    ] {
        let mut room = Room::showing(0, 1, cfg);
        room.c.notify_external_blank();
        assert_eq!(room.ticks(10_000, at - 2_000), []);
        let sung = [room.talk(0, 1), room.line(0, 3, 1, 6)].concat();
        assert_eq!(room.say(sung, at), went, "at {at} ms");
    }
}

/// The band plays, or the singer breathes: the song that was up a moment ago is back with three words.
/// Another song still needs its six right words.
#[test]
fn a_moment_after_the_lyrics_went_away_three_words_bring_the_song_back() {
    let (back, other) = ((0, 3), (2, 1));
    let four = || ReaderConfig { again: 4, ..warm() };
    for (cfg, at, (song, slide), words, went) in [
        (cfg(), 20_000, back, 3, "-"),
        (warm(), 20_000, back, 2, "-"),
        (warm(), 20_000, back, 3, "0/3"),
        // The lyrics went away at 15 s.
        (warm(), 39_800, back, 3, "0/3"),
        (warm(), 40_000, back, 3, "-"),
        (warm(), 20_000, other, 5, "-"),
        (warm(), 20_000, other, 6, "2/1"),
        (four(), 20_000, back, 3, "-"),
        (four(), 20_000, back, 4, "0/3"),
    ] {
        let mut room = Room::emptied(cfg, at - 2_000);
        let sung = room.line(song, slide, 1, 1 + words);
        assert_eq!(room.say(sung, at), went, "{words} words at {at} ms");
    }
}

/// At an opening less is right, of three heard all the same. The shown slide and the one that comes
/// next are back with two right words, and the next song of the set begins with its first four: after
/// talk it needs four right too, but of five heard.
#[test]
fn a_moment_after_the_lyrics_went_away_an_opening_needs_two_right_words() {
    let (shown, expected, later, next_song) = ((0, 1), (0, 2), (0, 3), (1, 0));
    for (cfg, talk, (song, slide), words, went) in [
        (cfg(), 2, expected, 2, "-"),
        (cfg(), 2, expected, 3, "0/2"),
        (warm(), 0, expected, 2, "-"),
        (warm(), 1, expected, 2, "0/2"),
        (warm(), 2, expected, 2, "0/2"),
        // Fewer than half of the words.
        (warm(), 3, expected, 2, "-"),
        (warm(), 1, shown, 2, "0/1"),
        (warm(), 1, later, 2, "-"),
        (cfg(), 0, next_song, 4, "-"),
        (cfg(), 0, next_song, 5, "1/0"),
        (warm(), 0, next_song, 3, "-"),
        (warm(), 0, next_song, 4, "1/0"),
    ] {
        let mut room = Room::emptied(cfg, 18_000);
        let said = [room.talk(0, talk), room.line(song, slide, 0, words)].concat();
        let case = format!("{talk} of talk, {words} of {song}/{slide}");
        assert_eq!(room.say(said, 20_000), went, "{case}");
    }
}

/// Someone cleared the screen: that is no break in the song, and the words come back as after talk.
#[test]
fn a_screen_that_a_person_cleared_comes_back_no_sooner() {
    for (words, went) in [(3, "-"), (5, "0/3")] {
        let mut room = Room::showing(0, 1, warm());
        let sung = room.line(0, 1, 4, WORDS);
        assert_eq!(room.say(sung, 10_000), "-");
        room.c.notify_external_blank();
        assert_eq!(room.ticks(10_000, 18_000), []);
        let sung = room.line(0, 3, 1, 1 + words);
        assert_eq!(room.say(sung, 20_000), went, "{words} words");
    }
}

/// The conductor may be dark by its own blank already when a person clears the screen: with Blank, or
/// in the slides app, of which it hears only at the hand-back. That counts all the same.
#[test]
fn a_persons_clear_counts_on_a_screen_that_was_dark_already() {
    // Blank; a hand-back; one in another song.
    for handed_back in [None, Some((0, 1)), Some((2, 2))] {
        let song = handed_back.map_or(0, |(song, _)| song);
        for (words, went) in [(3, "-".to_string()), (5, format!("{song}/3"))] {
            let mut room = Room::emptied(warm(), 18_000);
            match handed_back {
                Some((song, slide)) => room.c.anchor(song, slide, room.at(18_000), true),
                None => room.c.notify_external_blank(),
            }
            let sung = room.line(song, 3, 1, 1 + words);
            let case = format!("{handed_back:?}, {words} words");
            assert_eq!(room.say(sung, 20_000), went, "{case}");
        }
    }
    // Nor do the words from before that Blank count, with the setting or without it.
    for cfg in [warm(), cfg()] {
        let mut room = Room::emptied(cfg, 18_000);
        let sung = room.line(0, 3, 1, 3);
        assert_eq!(room.say(sung, 18_600), "-");
        room.c.notify_external_blank();
        let sung = room.line(0, 3, 3, 7);
        assert_eq!(room.say(sung, 20_000), "-");
        let sung = room.line(0, 3, 7, 8);
        assert_eq!(room.say(sung, 20_200), "0/3");
    }
}

/// Nor does an earlier blank of voxxa's own count once the lyrics were back.
#[test]
fn a_clear_after_the_song_came_back_is_a_persons_too() {
    let mut room = Room::emptied(warm(), 18_000);
    let sung = room.line(0, 2, 1, 4);
    assert_eq!(room.say(sung, 20_000), "0/2");
    room.c.notify_external_blank();
    let sung = room.line(0, 3, 1, 4);
    assert_eq!(room.say(sung, 28_000), "-");
    let sung = room.line(0, 3, 1, 6);
    assert_eq!(room.say(sung, 36_000), "0/3");
}

/// voxxa empties the screen for words of no song too, and someone may sing on beside them.
#[test]
fn three_words_bring_the_song_back_after_words_of_no_song_too() {
    let mut room = Room::showing(0, 1, warm());
    let sung = room.line(0, 1, 4, WORDS);
    assert_eq!(room.say(sung, 8_000), "-");
    let talk = room.talk(0, 5);
    assert_eq!(room.heard(talk.clone(), 10_000), "-");
    assert_eq!(room.heard(talk, 12_000), "-");
    room.apply(Input::Speech, 15_100);
    assert_eq!(room.apply(Input::Tick, 15_200), "blank");
    let sung = room.line(0, 3, 1, 4);
    assert_eq!(room.say(sung, 20_000), "0/3");
}

/// All reader settings in one run: a slide is left at its end, the band plays, three words
/// bring the song back, and the next slide comes with two words of its opening missing.
#[test]
fn all_reader_settings_work_together() {
    let stored = r#"{"ahead":true,"cold":60,"pace":true,"warm":25,"skip":2}"#;
    let mut room = Room::showing(0, 0, serde_json::from_str(stored).unwrap());
    let end = room.line(0, 0, 4, WORDS);
    assert_eq!(room.say(end, 10_000), "-");
    let came = [(10_600, "0/1".to_string()), (15_000, "blank".to_string())];
    assert_eq!(room.ticks(10_000, 18_000), came);
    let sung = room.line(0, 1, 2, 5);
    assert_eq!(room.say(sung, 20_000), "0/1");
    assert_eq!(room.rule(), Some(BACK));
    let sung = room.line(0, 2, 2, 4);
    assert_eq!(room.say(sung, 24_000), "0/2");
    assert_eq!(room.rule(), Some(NEXT));
}

/// Three words of the song among as many others are talk about it.
#[test]
fn half_of_what_was_heard_must_be_the_songs_then_too() {
    let mut room = Room::emptied(warm(), 18_000);
    let said = [room.talk(0, 4), room.line(0, 3, 1, 4)].concat();
    assert_eq!(room.say(said, 20_000), "-");
}

/// The slides app refused the slide that the words brought back. The screen is as long in the dark as
/// before, for both times that count from there: 25 s and a minute.
#[test]
fn a_refused_return_does_not_start_the_time_in_the_dark_anew() {
    // Dark at 15 s.
    for (cfg, words, first, then) in [(warm(), 3, 36_000, 42_000), (cfg(), 5, 70_000, 76_000)] {
        let mut room = Room::emptied(cfg, first - 2_000);
        let sung = room.line(0, 3, 1, 1 + words);
        assert_eq!(room.say(sung, first), "0/3");
        room.c.goto_refused(Some(1), true);
        assert_eq!(room.ticks(first, then - 1_000), []);
        let sung = [room.talk(0, 5 - words), room.line(0, 3, 1, 1 + words)].concat();
        assert_eq!(room.say(sung, then), "-", "{words} words");
    }
}

#[test]
fn the_setting_is_absent_from_a_config_without_it_and_can_change_while_it_runs() {
    let plain = serde_json::to_value(SmartConfig::default()).unwrap();
    assert!(plain.get("reader").is_none(), "{plain}");
    let on = SmartConfig {
        reader: Some(ahead()),
        ..SmartConfig::default()
    };
    let wire = serde_json::to_string(&on).unwrap();
    let back: SmartConfig = serde_json::from_str(&wire).unwrap();
    assert_eq!(back.reader, Some(ahead()));
    let mut room = Room::showing(0, 1, cfg());
    room.c.set_config(SmartConfig::default());
    let sung = [room.line(0, 1, 4, 8), room.line(0, 2, 0, 2)].concat();
    assert_eq!(room.say(sung, 10_000), "-");
    room.c.set_config(on);
    assert_eq!(room.window(10_200), "0/2");
}

/// The reader runs in the app with these settings and no others, whatever a window has stored. The
/// moves at the end of a slide (`ahead`, `pace`) and the quicker way back from the dark (`warm`) stay
/// off there. Every value stands here, so that a changed default is seen.
#[test]
fn the_app_reads_with_the_same_settings_whatever_its_config_says() {
    let want = ReaderConfig {
        alike: 0.65,
        alike_from: 4,
        cut_from: 3,
        miss: 0.5,
        end: 2,
        key: 2,
        far: 3,
        skip: 1,
        deep: 2,
        lead: 1.0,
        favour: 0.6,
        keep: 3,
        other: 2.0,
        floor: 5,
        share: 0.5,
        dark_lead: 1.0,
        back: 4,
        back_open: 2,
        begin: 6,
        begin_open: 4,
        slack: 1.0,
        cold: 60.0,
        warm: 0.0,
        again: 3,
        agree: 4,
        dwell: 1.5,
        song_dwell: 8.0,
        ahead: false,
        tail_score: 2.5,
        tail_ms: 500,
        pace: false,
        mem_seen: 2,
        mem_share: 0.8,
        mem_other: 2,
        mem_most: 2,
    };
    let reads = r#""reader":{"ahead":true,"pace":true,"key":3,"warm":25},"#;
    for stored in [reads, r#""reader":null,"#, ""] {
        let config = format!("{{{stored}\"silence_to_blank_secs\":9.0}}");
        let mut whole = serde_json::to_value(SmartConfig::default()).unwrap();
        let config: serde_json::Value = serde_json::from_str(&config).unwrap();
        let config = config.as_object().unwrap().clone();
        whole.as_object_mut().unwrap().extend(config);
        let app = serde_json::from_value::<SmartConfig>(whole).unwrap();
        let app = app.for_app();
        assert_eq!(app.reader.as_ref(), Some(&want), "{stored}");
        assert_eq!(app.silence_to_blank_secs, 9.0);
    }
    // The app begins with them, and the one command that changes its config uses nothing else of what
    // the window sends.
    let start = include_str!("../src/lib.rs");
    assert!(start.contains("smart_config: Arc::new(Mutex::new(SmartConfig::default().for_app()))"));
    // A checkout on Windows may end its lines with \r\n.
    let commands = include_str!("../src/commands/mod.rs").replace("\r\n", "\n");
    let set = commands.split("fn set_smart_config").nth(1).unwrap();
    let (first, _) = set.split_once("*state.smart_config").unwrap();
    assert!(first.contains("let cfg = cfg.for_app();"));
    assert_eq!(commands.matches("*state.smart_config").count(), 1);
    // The window never sees them: it would store them, and an older voxxa that is put back would then
    // run the reader without what it learned.
    let get = commands.split("fn get_smart_config").nth(1).unwrap();
    let (get, _) = get.split_once("\n}\n").unwrap();
    assert!(get.contains("cfg.reader = None;"));
}

/// Settings has two sliders for another song, and says that they count only for the older of the two
/// ways to hear one. Five words from the middle of a slide are too few for the reader: there today's rule
/// moves, and higher values hold it back. From six words on the reader moves, whatever they are.
#[test]
fn the_two_sliders_for_another_song_reach_todays_rule_alone() {
    let hears = |words: usize, song_confidence_floor, min_song_dwell_secs| {
        let config = SmartConfig {
            song_confidence_floor,
            min_song_dwell_secs,
            ..SmartConfig::default()
        };
        let mut room = Room::showing(0, 1, cfg());
        room.c.set_config(config.for_app());
        let sung = room.line(2, 1, 2, 2 + words);
        let reader = room.say(sung.clone(), 10_000);
        [reader, room.heard(sung, 10_000)]
    };
    assert_eq!(hears(5, 0.6, 8.0), ["-", "2/1"]);
    assert_eq!(hears(5, 0.9, 30.0), ["-", "-"]);
    assert_eq!(hears(6, 0.6, 8.0), ["2/1", "-"]);
    assert_eq!(hears(6, 0.9, 30.0), ["2/1", "-"]);
}

#[test]
fn the_reader_reads_the_operators_new_words_of_a_slide() {
    let mut room = Room::showing(0, 1, cfg());
    let new = room.talk(0, 8);
    assert!(room.c.update_slide_text(2, new.join(" ")));
    let sung = [room.line(0, 1, 4, 8), room.line(0, 2, 0, 2)].concat();
    assert_eq!(room.say(sung, 10_000), "-", "its old words");
    assert_eq!(room.say(new[..2].to_vec(), 16_000), "0/2");
}
