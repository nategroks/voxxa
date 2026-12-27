//! Made-up words that come as often as words do in real text, where a few common ones make up most of
//! it. `made_up` never uses a word twice, and that hides slides that are alike in their common words
//! only. No lyrics: a word is spelled from its number.

/// Draws words, sizes and chances by a fixed rule: the same seed gives the same songs.
pub struct Voice {
    seed: u64,
    /// How often each word and those before it come, the most common first.
    often: Vec<f64>,
}

impl Voice {
    /// 2,000 words; the n-th most common comes 1/n as often as the first (Zipf).
    pub fn new(seed: u64) -> Voice {
        let mut sum = 0.0;
        let often = (1..=2_000).map(|n| {
            sum += 1.0 / f64::from(n);
            sum
        });
        Voice {
            often: often.collect(),
            seed,
        }
    }

    /// From 0 up to 1.
    fn draw(&mut self) -> f64 {
        self.seed = (self.seed)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.seed >> 32) as f64 / f64::from(u32::MAX) * 0.999_999
    }

    pub fn chance(&mut self, share: f64) -> bool {
        self.draw() < share
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.draw() * n as f64) as usize
    }

    pub fn word(&mut self) -> String {
        let at = self.draw() * self.often[self.often.len() - 1];
        let n = self.often.partition_point(|sum| *sum <= at);
        let part = |n: usize| [b"bdfgklmnprstvz"[n % 14], b"aeiou"[n / 14 % 5]].map(char::from);
        [part(n % 70), part(n / 70)].concat().into_iter().collect()
    }

    pub fn words(&mut self, n: usize) -> Vec<String> {
        (0..n).map(|_| self.word()).collect()
    }

    /// A song: 3 to 14 words a slide; every third slide is the chorus; some have one closing line in
    /// all verses, and some a verse that is another one but for two words.
    pub fn song(&mut self, slides: usize) -> Vec<Vec<String>> {
        let size = |voice: &mut Voice| 3 + voice.below(12);
        let closing = if self.chance(0.3) {
            size(self).min(5)
        } else {
            0
        };
        let closing = self.words(closing);
        let chorus = size(self);
        let chorus = self.words(chorus);
        let mut song: Vec<Vec<String>> = Vec::new();
        for n in 0..slides {
            let size = size(self);
            song.push(match n % 3 {
                1 => chorus.clone(),
                0 => [self.words(size), closing.clone()].concat(),
                _ => self.words(size),
            });
        }
        if slides > 3 && self.chance(0.3) {
            song[3] = song[0].clone();
            for _ in 0..2 {
                let at = self.below(song[3].len());
                song[3][at] = self.word();
            }
        }
        song
    }
}
