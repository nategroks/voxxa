//! What Silero hears of a quiet feed: each window is lifted toward one loudness, because the
//! detector misses a voice with a band under it when the feed is quiet. Only the detector gets the lifted window, and
//! it gets the window as it came beside it.

/// The loudness the feed's running level is brought to, in dBFS, and the most it is lifted, in dB.
const TARGET_DB: f32 = -15.0;
const MOST_DB: f32 = 30.0;
/// A window at or under this is the room, not the feed: neither the running level nor the gain moves. Quiet talk in
/// the room is lifted only by the gain a louder sound left.
const QUIET_DB: f32 = -55.0;
/// The share of the way to a window's loudness the running level goes per 32 ms window. The fall takes about 8 s,
/// so a pause keeps the gain.
const RISE: f32 = 0.1;
const FALL: f32 = 0.004;
/// The most the gain climbs in a window: 10 dB a second. It falls at once, and no window is lifted past the target by
/// its own loudness.
const CLIMB_DB: f32 = 0.32;

pub struct Leveller {
    /// The feed's running level, in dBFS.
    level: f32,
    /// The last window's gain, in dB.
    gain: f32,
}

impl Default for Leveller {
    fn default() -> Self {
        Self {
            level: -90.0,
            gain: 0.0,
        }
    }
}

impl Leveller {
    /// `window` as the detector gets it.
    pub fn apply(&mut self, window: &[f32]) -> Vec<f32> {
        let sum: f32 = window.iter().map(|s| s * s).sum();
        let db = 10.0 * (sum / window.len() as f32).max(1e-12).log10();
        if db > QUIET_DB {
            let share = if db > self.level { RISE } else { FALL };
            self.level += share * (db - self.level);
            let wanted = (TARGET_DB - self.level.max(db)).clamp(0.0, MOST_DB);
            self.gain = wanted.min(self.gain + CLIMB_DB);
        }
        let k = 10f32.powf(self.gain / 20.0);
        window.iter().map(|s| (s * k).clamp(-1.0, 1.0)).collect()
    }
}
