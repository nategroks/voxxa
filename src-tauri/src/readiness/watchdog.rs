//! The off-thread watchdog: wakes every 500 ms, reads the heartbeat, holds the
//! slide through `Sent::follow(5)` and clears it through `follow(6)`; every change is one `trace`
//! line of numbers. It never waits before a move: on the happy path it costs a slide change
//! nothing; it only ever adds a hold.

use super::heartbeat::Beat;
use super::Shared;
use crate::dispatch::Sent;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// The thresholds: each has a default below, and each is a number that a church can turn
/// (`<data dir>/voxxa/watchdog.json`, any subset of the fields).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatchdogConfig {
    /// No audio chunk for this long: `audio_gap` (1).
    pub gap_ms: u64,
    /// Voice heard and no decoded window for this long: `decoder_stall` (2).
    pub stall_ms: u64,
    /// Pass-time p95 over `p95_window_ms` above this: `slow` (3).
    pub slow_p95_ms: u32,
    pub p95_window_ms: u64,
    /// RMS over the floor by `sound_over_floor_db` for this long with no words: `sound_no_words` (4).
    pub sound_no_words_ms: u64,
    pub sound_over_floor_db: f32,
    /// `audio_gap` and `slow` clear by themselves after this long healthy.
    pub clear_ms: u64,
    pub tick_ms: u64,
}

impl Default for WatchdogConfig {
    fn default() -> Self {
        WatchdogConfig {
            gap_ms: 2000,
            // Defaults for a PC without a graphics card, where a pass now and then takes far longer than the
            // others: stall 20 s, slow 4,000 ms = 4 hops of 1,000 ms.
            stall_ms: 20_000,
            slow_p95_ms: 4000,
            p95_window_ms: 30_000,
            sound_no_words_ms: 30_000,
            sound_over_floor_db: 10.0,
            clear_ms: 10_000,
            tick_ms: 500,
        }
    }
}

impl WatchdogConfig {
    /// The file beside the sessions, when there is one; the defaults otherwise.
    pub fn load() -> WatchdogConfig {
        let path = dirs::data_dir().map(|d| d.join("voxxa").join("watchdog.json"));
        (path.and_then(|p| std::fs::read_to_string(p).ok()))
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }
}

/// The hold reasons, by `reason_code`: 1 `audio_gap`, 2 `decoder_stall`, 3 `slow`,
/// 4 `sound_no_words`, 5 `remote_session`. Every reason clears by itself after `clear_ms`
/// healthy, and a cause that persists trips again; Resume drops them all.
pub const REASONS: usize = 5;

/// One `trace` line of `kind: watchdog`: the reason, the measured number (the gap or stall in
/// ms, the p95 in ms, the seconds of sound, 1 for a remote session; on a clear the ms healthy)
/// and the action, 1 hold or 0 clear.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub reason_code: u8,
    pub value: f64,
    pub action: u8,
}

impl Change {
    /// The GUI's `trace` event for one change, with the epoch time of the emit.
    pub fn event(&self, t: u64) -> Value {
        json!({ "kind": "watchdog", "t": t, "reason_code": self.reason_code, "value": self.value, "action": self.action })
    }
}

/// The pure part: which reasons are active after each reading of the heartbeat.
pub struct Watchdog {
    pub config: WatchdogConfig,
    started: Instant,
    active: [bool; REASONS],
    healthy_since: [Option<Instant>; REASONS],
    loud_since: Option<Instant>,
    owed_since: Option<Instant>, // the first voice that no window has answered yet
}

impl Watchdog {
    pub fn new(config: WatchdogConfig, now: Instant) -> Watchdog {
        Watchdog {
            config,
            started: now,
            active: [false; REASONS],
            healthy_since: [None; REASONS],
            loud_since: None,
            owed_since: None,
        }
    }

    pub fn holding(&self) -> bool {
        self.active.iter().any(|&a| a)
    }

    pub fn active(&self, reason_code: u8) -> bool {
        self.active.get(reason_code as usize - 1) == Some(&true)
    }

    /// Resume: every reason is dropped; a condition that persists trips again on the next tick.
    pub fn resume(&mut self) {
        self.active = [false; REASONS];
        self.healthy_since = [None; REASONS];
        self.loud_since = None;
    }

    /// One tick at `now`: the changes it makes. `p95_ms` is the pass-time p95 over the config's
    /// window, `remote` the system check.
    pub fn tick(
        &mut self,
        now: Instant,
        beat: &Beat,
        p95_ms: Option<u32>,
        remote: bool,
    ) -> Vec<Change> {
        let c = self.config;
        let ms = |t: Instant| now.saturating_duration_since(t).as_millis() as u64;
        // 1: no chunk for gap_ms while the source is open.
        let gap = ms(beat.chunk.unwrap_or(self.started));
        // 2: voice after the last window, and none for stall_ms since that voice: a silence before it is no stall.
        let owed = (beat.voice).filter(|&v| beat.window.is_none_or(|w| w < v));
        self.owed_since = owed.map(|v| self.owed_since.unwrap_or(v));
        let stall = self.owed_since.max(owed.and(beat.window)).map_or(0, ms);
        // 3: the p95 over the window.
        let p95 = p95_ms.unwrap_or(0);
        // 4: sound over the floor for sound_no_words_ms with no words since it started.
        let loud = match (beat.rms_db, beat.floor_db) {
            (Some(rms), Some(floor)) => rms > floor + c.sound_over_floor_db,
            _ => false,
        };
        self.loud_since = match (loud, self.loud_since) {
            (false, _) => None,
            (true, None) => Some(now),
            (true, Some(l)) => Some(beat.words.filter(|&w| w > l).unwrap_or(l)),
        };
        let loud_ms = self.loud_since.map_or(0, ms);
        let bad = [
            gap >= c.gap_ms && !beat.closed,
            stall >= c.stall_ms,
            p95 > c.slow_p95_ms,
            loud_ms >= c.sound_no_words_ms,
            remote,
        ];
        let values = [gap, stall, p95.into(), loud_ms / 1000, remote.into()];
        let mut changes = Vec::new();
        for i in 0..REASONS {
            let reason_code = i as u8 + 1;
            if bad[i] {
                self.healthy_since[i] = None;
                if !self.active[i] {
                    self.active[i] = true;
                    changes.push(Change {
                        reason_code,
                        value: values[i] as f64,
                        action: 1,
                    });
                }
            } else if self.active[i] {
                let healthy = ms(*self.healthy_since[i].get_or_insert(now));
                if healthy >= c.clear_ms {
                    self.active[i] = false;
                    changes.push(Change {
                        reason_code,
                        value: healthy as f64,
                        action: 0,
                    });
                }
            }
        }
        changes
    }
}

/// The thread: every `tick_ms` while `run` is set, one tick against the shared heartbeat; a
/// change goes to the heartbeat's pending lines, and the hold state plus its reason to `Sent`
/// (`follow` 5 on, 6 off; `set_watchdog_reason` the `get_status` code). A Resume
/// (`Shared::operator(2)`) drops the reasons. On exit the flag is released so a later session
/// does not start held.
pub fn spawn(
    shared: Arc<Shared>,
    sent: Arc<tokio::sync::Mutex<Sent>>,
    run: Arc<AtomicBool>,
    remote: fn() -> bool,
) -> JoinHandle<()> {
    spawn_with(WatchdogConfig::load(), shared, sent, run, remote)
}

/// The thread with a given config (the tests' short thresholds).
pub fn spawn_with(
    config: WatchdogConfig,
    shared: Arc<Shared>,
    sent: Arc<tokio::sync::Mutex<Sent>>,
    run: Arc<AtomicBool>,
    remote: fn() -> bool,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut dog = Watchdog::new(config, Instant::now());
        while run.load(SeqCst) {
            thread::sleep(Duration::from_millis(config.tick_ms));
            if shared.take_resume() {
                dog.resume();
            }
            let now = Instant::now();
            let p95 = shared
                .heartbeat
                .p95_ms(now, Duration::from_millis(config.p95_window_ms));
            for change in dog.tick(now, &shared.heartbeat.beat(), p95, remote()) {
                shared.heartbeat.push_change(change);
            }
            // The hold and its named reason go to `Sent` each tick: the first active
            // reason as the `get_status` code (1..4 -> 3..6; `remote_session` -> 0, a check-time
            // red). `follow(6)` zeroes the reason with the flag, so only a hold sets it.
            let holding = dog.holding();
            let mut s = sent.blocking_lock();
            s.follow(if holding { 5 } else { 6 });
            if holding {
                let i = dog.active.iter().position(|&a| a).unwrap_or(4);
                s.set_watchdog_reason((i as u8 + 3) * u8::from(i < 4));
            }
        }
        sent.blocking_lock().follow(6);
    })
}
