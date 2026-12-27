//! The text score compares 64 letters at a time and gives the same number, to the last
//! digit, as the letter-by-letter table it replaced. The table lives on in this file only
//! ([`old`]). Seen through `evidence::line_match` (letters) and `evidence::score` (words).
//! Made-up and random texts only.

use std::time::{Duration, Instant};
use voxxa_lib::evidence::{line_match, score, tokens, KEEP_WORDS, SHOW_WORDS};
use voxxa_lib::{Setlist, Slide, Song};

/// The score as it was before it was made faster, word for word.
mod old {
    pub fn partial_ratio(s1: &str, s2: &str) -> f64 {
        if [s1, s2].iter().any(|s| !s.contains(char::is_alphanumeric)) {
            return 0.0;
        }
        let (shorter, longer) = if s1.len() <= s2.len() {
            (s1, s2)
        } else {
            (s2, s1)
        };
        let shorter_chars: Vec<char> = shorter.chars().collect();
        let longer_chars: Vec<char> = longer.chars().collect();
        if shorter_chars.is_empty() || longer_chars.is_empty() {
            return 0.0;
        }

        let mut best_score: f64 = 0.0;
        let window_len = shorter_chars.len();
        if window_len > longer_chars.len() {
            return simple_ratio(&shorter_chars, &longer_chars);
        }
        for i in 0..=(longer_chars.len() - window_len) {
            let window = &longer_chars[i..i + window_len];
            let score = simple_ratio(&shorter_chars, window);
            if score > best_score {
                best_score = score;
            }
            if best_score >= 100.0 {
                return 100.0;
            }
        }
        best_score
    }

    fn simple_ratio(a: &[char], b: &[char]) -> f64 {
        let matches = lcs_length(a, b);
        let total = a.len() + b.len();
        if total == 0 {
            return 0.0;
        }
        (2.0 * matches as f64 / total as f64) * 100.0
    }

    pub fn lcs_length<T: PartialEq>(a: &[T], b: &[T]) -> usize {
        let m = a.len();
        let n = b.len();
        let mut prev = vec![0usize; n + 1];
        let mut curr = vec![0usize; n + 1];
        for i in 1..=m {
            for j in 1..=n {
                if a[i - 1] == b[j - 1] {
                    curr[j] = prev[j - 1] + 1;
                } else {
                    curr[j] = curr[j - 1].max(prev[j]);
                }
            }
            std::mem::swap(&mut prev, &mut curr);
            curr.fill(0);
        }
        prev[n]
    }
}

fn song(text: &str) -> Song {
    Song {
        title: "A".into(),
        slides: vec![Slide::new(0, text.into())],
        sections: Vec::new(),
    }
}

/// Today's score of `heard` against a song of one slide.
fn now(heard: &str, text: &str) -> f64 {
    line_match(&[heard.to_string()], 1, &song(text))
}

/// The same number to the last bit; a failure names the lengths, not the texts.
fn same(heard: &str, text: &str) -> f64 {
    let (new, old) = (
        now(heard, text),
        old::partial_ratio(heard, &text.to_lowercase()),
    );
    let (a, b) = (heard.chars().count(), text.chars().count());
    assert_eq!(
        new.to_bits(),
        old.to_bits(),
        "{a} and {b} letters: {new}, was {old}"
    );
    new
}

/// Numbers below `n` (xorshift, fixed seed).
struct Dice(u32);

impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as usize % n
    }

    fn text(&mut self, letters: &[char], len: usize) -> String {
        (0..len)
            .map(|_| letters[self.roll(letters.len())])
            .collect()
    }
}

/// The lengths around one, two and three blocks of 64.
const LENGTHS: [usize; 9] = [1, 7, 63, 64, 65, 127, 128, 129, 193];

#[test]
fn hand_worked_scores() {
    // In the song as it stands: every letter.
    assert_eq!(now("bcd", "abcde"), 100.0);
    // Three of four letters, in order: 2 x 3 / 8.
    assert_eq!(now("abcd", "abxd"), 75.0);
    // The best of xay, ayb and ybc holds two of three: 2 x 2 / 6.
    assert_eq!(now("abc", "xaybc"), 2.0 * 2.0 / 6.0 * 100.0);
    // More bytes but fewer letters: the whole texts are compared, 2 x 1 / (3 + 4), not a window.
    assert_eq!(now("ééa", "abcd"), 2.0 / 7.0 * 100.0);
    // One a in common, though the other a of 129 letters stands two blocks of 64 further on.
    let (heard, text) = (
        format!("a{}a", "x".repeat(127)),
        format!("a{}", "y".repeat(128)),
    );
    assert_eq!(now(&heard, &text), 2.0 / 258.0 * 100.0);
    // No letter or digit in one of them.
    assert_eq!(now("...", "a... b"), 0.0);
    assert_eq!(now("a", " \n"), 0.0);
    // Words: a and c of the slide a b c, out of three heard.
    let (heard, slide) = (tokens("a x c"), tokens("a b c"));
    assert_eq!(score(&heard, 3, &slide, false), 2.0 / 3.0);
}

#[test]
fn random_texts_score_as_before_to_the_last_digit() {
    let alphabets: [Vec<char>; 4] = [
        "ab ".chars().collect(),
        "abcdefghijklmnopqrstuvwxyz ' ".chars().collect(),
        // Two, three and four bytes a letter, and one that grows when lowered.
        "aeé ñßøжд\u{130}\u{2019}漢字\u{1d11e}\u{10400}"
            .chars()
            .collect(),
        // So many letters that few are in both texts.
        ('\u{4e00}'..'\u{4f00}').collect(),
    ];
    let mut dice = Dice(0x2545_f491);
    let (mut above, mut fewer_letters) = (0, 0);
    for letters in &alphabets {
        for a in LENGTHS {
            for b in LENGTHS {
                let (heard, text) = (dice.text(letters, a), dice.text(letters, b));
                above += usize::from(same(&heard, &text) > 0.0);
                let text = text.to_lowercase();
                let (h, t) = (heard.chars().count(), text.chars().count());
                let crossed =
                    heard.len() < text.len() && h > t || heard.len() > text.len() && h < t;
                fewer_letters += usize::from(crossed);
            }
        }
    }
    // The comparison is not of zeros, and it met the text with more bytes but fewer letters.
    assert!(above > 200, "{above} of 324 above 0");
    assert!(
        fewer_letters > 0,
        "no text with more bytes but fewer letters"
    );
}

#[test]
fn random_words_score_as_before() {
    let vocabulary = ["ab", "abc", "né", "o", "vek", "rup"].map(String::from);
    let mut dice = Dice(0x9e37_79b9);
    for a in LENGTHS {
        for b in LENGTHS {
            let mut words = |n| Vec::from_iter((0..n).map(|_| vocabulary[dice.roll(6)].clone()));
            let (heard, slide) = (words(a), words(b));
            let was = old::lcs_length(&heard, &slide) as f64 / a as f64;
            assert_eq!(score(&heard, a, &slide, false), was, "{a} and {b} words");
        }
    }
}

#[test]
fn made_up_lyrics_score_as_before() {
    let read = std::fs::read_to_string("tests/fixtures/made-up-set.json").unwrap();
    let songs = serde_json::from_str::<Setlist>(&read).unwrap().setlist;
    let lyrics: Vec<String> = (songs.iter())
        .map(|s| Vec::from_iter(s.slides.iter().map(|s| s.text.clone())).join(" "))
        .collect();
    let mut compared = 0;
    for heard in &lyrics {
        // As the conductor asks for it: 8 and 20 words, here from the middle of a song.
        let heard = tokens(heard);
        for words in [KEEP_WORDS, SHOW_WORDS] {
            let from = heard.len().saturating_sub(words) / 2;
            let heard = heard[from..].iter().take(words).cloned();
            let heard = Vec::from_iter(heard).join(" ");
            for song in &lyrics {
                same(&heard, song);
                compared += 1;
            }
        }
    }
    assert!(compared >= 8, "{compared} compared");
}

/// A set of songs is scored twice a second. Only a ratio, each side its best
/// of three, so a busy PC does not matter; one letter at a time gives about 1.
#[test]
fn a_song_scores_many_times_faster_than_letter_by_letter() {
    let letters: Vec<char> = "abcdefghijklmnopqrstuvwxyz ".chars().collect();
    let mut dice = Dice(0x1234_5678);
    let (heard, lyrics) = (dice.text(&letters, 128), dice.text(&letters, 400));
    let best_of_three = |score: &dyn Fn() -> f64| -> Duration {
        let time = |_| {
            let start = Instant::now();
            std::hint::black_box(score());
            start.elapsed()
        };
        (0..3).map(time).min().unwrap()
    };
    let new = best_of_three(&|| now(&heard, &lyrics));
    let old = best_of_three(&|| old::partial_ratio(&heard, &lyrics));
    assert!(old > new * 5, "{new:?} now, {old:?} letter by letter");
}
