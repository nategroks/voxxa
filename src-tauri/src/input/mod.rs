//! The input chain (ADR-030 amendment 1, plan V3b task 6): a gain and a 100 Hz
//! high-pass in front of the VAD and the recogniser, and once per second the
//! level and hum numbers of the feed, with a `degraded` flag. Off unless
//! `listen::run` is given an `InputConfig`; with none the samples are never
//! touched, so every committed log replays as before. The numbers describe
//! the feed after the gain and before the high-pass, so hum shows.

use crate::vad::VadEngine;
use serde::{Deserialize, Serialize};

const RATE: f64 = 16_000.0;
/// One level line per second of audio; the floor moves once per 100 ms block.
const WINDOW: usize = 16_000;
const BLOCK: usize = 1_600;
const HUM_HZ: [f64; 4] = [60.0, 180.0, 300.0, 420.0];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputConfig {
    /// Applied first, kept within +-60 dB; the booth's raw singing sits near -34 dBFS and the same take +12 dB gave 152 passes.
    pub gain_db: f32,
    /// Level of the 300-4,000 Hz energy gate in dBFS, OR'd with Silero in `vad/`. `None` = off.
    pub band_gate_db: Option<f32>,
}

impl InputConfig {
    pub const HIGHPASS_HZ: f32 = 100.0;
    /// Degraded limits, from the booth: floor about -60 dBFS, singing about -34. An onset needs the singing
    /// 10 dB over the floor, plus 6 dB to spare, so a floor above -50 leaves no room (ADR-030 amendment 1).
    pub const FLOOR_LIMIT_DB: f32 = -50.0;
    /// Share of the second's power at 60, 180, 300 and 420 Hz together (the booth's ground loop).
    pub const HUM_LIMIT: f32 = 0.5;
}

/// `trace` kind `level`: numbers only (ADR-003 amendment 1). `why` is a bit set: 1 floor over the limit,
/// 2 hum share over the limit, 4 band energy before an onset candidate (set by the onset module).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub peak_db: f32,
    pub rms_db: f32,
    pub floor_db: f32,
    pub hum_60: f32,
    pub hum_180: f32,
    pub hum_300: f32,
    pub hum_420: f32,
    pub degraded: bool,
    pub why: u8,
}

/// One second-order section (RBJ cookbook, transposed direct form II).
#[derive(Clone, Copy)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    pub fn new(highpass: bool, hz: f32, q: f32) -> Biquad {
        let w = 2.0 * std::f32::consts::PI * hz / RATE as f32;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q));
        let edge = if highpass {
            (1.0 + c) / 2.0
        } else {
            (1.0 - c) / 2.0
        };
        let a0 = 1.0 + alpha;
        let b1 = if highpass { -(1.0 + c) } else { 1.0 - c };
        Biquad {
            b: [edge / a0, b1 / a0, edge / a0],
            a: [-2.0 * c / a0, (1.0 - alpha) / a0],
            z: [0.0; 2],
        }
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// Two sections in series.
pub fn cascade(pair: &mut [Biquad; 2], x: f32) -> f32 {
    let y = pair[0].run(x);
    pair[1].run(y)
}

pub struct InputChain {
    gain: f32,
    /// Two Butterworth sections: 4th order, so 60 Hz falls about 18 dB.
    highpass: [Biquad; 2],
    n: usize,
    peak: f32,
    sumsq: f64,
    /// Goertzel state per hum frequency: (coefficient, s1, s2); a 1 s window puts each on a whole bin.
    hum: [(f64, f64, f64); 4],
    block: (usize, f64),
    floor: Option<f32>,
    late: u8,
    why: u8,
}

impl InputChain {
    /// What `listen::run` calls at the start of a session: sets the VAD's band gate from `input`, so one config
    /// governs both, and `None` clears a gate an earlier session left on a shared engine (the GUI keeps one).
    pub fn start(input: Option<InputConfig>, vad: &mut VadEngine) -> Option<InputChain> {
        vad.set_band_gate(input.as_ref().and_then(|c| c.band_gate_db));
        input.map(InputChain::new)
    }

    pub fn new(config: InputConfig) -> InputChain {
        let q = [0.5412, 1.3066];
        InputChain {
            gain: 10f32.powf(config.gain_db.clamp(-60.0, 60.0) / 20.0),
            highpass: q.map(|q| Biquad::new(true, InputConfig::HIGHPASS_HZ, q)),
            n: 0,
            peak: 0.0,
            sumsq: 0.0,
            hum: HUM_HZ.map(|f| (2.0 * (std::f64::consts::TAU * f / RATE).cos(), 0.0, 0.0)),
            block: (0, 0.0),
            floor: None,
            late: 0,
            why: 0,
        }
    }

    /// Condition `samples` in place. Returns the level line when a second of audio completes in them.
    pub fn process(&mut self, samples: &mut [f32]) -> Option<Level> {
        let mut level = None;
        for s in samples {
            let x = (*s * self.gain).clamp(-1.0, 1.0);
            let sq = f64::from(x) * f64::from(x);
            (self.peak, self.sumsq, self.block.1) =
                (self.peak.max(x.abs()), self.sumsq + sq, self.block.1 + sq);
            for h in &mut self.hum {
                (h.1, h.2) = (f64::from(x) + h.0 * h.1 - h.2, h.1);
            }
            *s = cascade(&mut self.highpass, x);
            (self.n, self.block.0) = (self.n + 1, self.block.0 + 1);
            if self.block.0 == BLOCK {
                self.floor = self.floor_after(power_db(self.block.1 / BLOCK as f64));
                self.block = (0, 0.0);
            }
            if self.n == WINDOW {
                level = Some(self.level());
            }
        }
        level
    }

    /// The floor follows quiet down at once and rises at most 2 dB/s (0.2 dB per block); digital silence is no
    /// floor, at the start or later (a mute or a dropout leaves the floor where it was).
    fn floor_after(&self, block_db: f32) -> Option<f32> {
        match (self.floor, block_db > -90.0) {
            (Some(f), true) => Some(block_db.min(f + 0.2)),
            (floor, real) => floor.or(real.then_some(block_db)),
        }
    }

    fn level(&mut self) -> Level {
        let (n, mean_square) = (WINDOW as f64, self.sumsq / WINDOW as f64);
        let share = |h: &(f64, f64, f64)| match mean_square < 1e-10 {
            true => 0.0,
            false => (2.0 * (h.1 * h.1 + h.2 * h.2 - h.0 * h.1 * h.2) / (n * n) / mean_square)
                .min(1.0) as f32,
        };
        let [hum_60, hum_180, hum_300, hum_420] = self.hum.each_ref().map(share);
        let floor_db = self.floor.unwrap_or(-120.0);
        self.why = u8::from(floor_db > InputConfig::FLOOR_LIMIT_DB)
            | (u8::from(hum_60 + hum_180 + hum_300 + hum_420 > InputConfig::HUM_LIMIT) << 1)
            | self.late;
        let peak_db = power_db(f64::from(self.peak) * f64::from(self.peak));
        let level = Level {
            peak_db,
            rms_db: power_db(mean_square),
            floor_db,
            hum_60,
            hum_180,
            hum_300,
            hum_420,
            degraded: self.degraded(),
            why: self.why,
        };
        (self.n, self.peak, self.sumsq, self.late) = (0, 0.0, 0.0, 0);
        self.hum.iter_mut().for_each(|h| (h.1, h.2) = (0.0, 0.0));
        level
    }

    /// What the onset module reads: while true it does not arm and words alone move the slide.
    pub fn degraded(&self) -> bool {
        self.why != 0
    }

    /// The onset module's third reason (band energy in the 200 ms before a candidate); it holds until the next level line.
    pub fn note_band_before_onset(&mut self) {
        (self.late, self.why) = (4, self.why | 4);
    }
}

/// dBFS of a mean-square power; -120 stands for nothing (so the line never holds a NaN or an infinity).
fn power_db(power: f64) -> f32 {
    (10.0 * power.max(1e-12).log10()) as f32
}
