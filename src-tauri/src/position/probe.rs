//! The presenter probe (T-03): while Songs runs it asks the connected app every second, on its own
//! line ([`Pinger`]), whether it answers. A lost app puts voxxa in Manual (STOP, source 3) with a
//! `presenter_lost` flag naming the cause the probe can tell (FD-26, FD-42); when the app answers
//! again it offers Start Listening, and voxxa never restarts by itself (T-37 owns recovery).

use crate::flags::{self, Flag, Lost};
use crate::presenters::{PingError, Pinger};
use async_trait::async_trait;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use std::time::Duration;

/// One ask a second (T-03 § 3 Timing).
const TICK: Duration = Duration::from_secs(1);

/// What the probe does as it starts and on a transition. The app's sink sends the flags' session
/// clear, emits the flag event, writes the session log's `status` line, enters STOP through
/// `set_following` and writes the short hold on `Sent`; a test's sink records them.
#[async_trait]
pub trait Sink: Send {
    /// The session's flag clear (T-33's; FD-44: `presenter_lost` too), once, before the first ask,
    /// so it can never drop a flag this session's probe raises.
    fn begin(&mut self);
    /// STOP (source 3). It waits for the `Sent` lock, so a voxxa send in flight delays it and is
    /// never cancelled.
    async fn stop(&mut self);
    /// One `status` line: `presenter_lost` with its cause's `reason_code`, or `presenter_back`.
    fn log(&mut self, state: &'static str, reason_code: Option<u8>);
    /// One `flag` event.
    fn flag(&mut self, flag: Flag);
    /// The short automatic hold on `Sent` (FA-102): on at a first timeout, off at an answer.
    fn hold(&mut self, on: bool);
}

/// The connected app as the probe asks it: its line and its `display_name()`.
pub type Target = (Arc<dyn Pinger>, &'static str);

/// The probe for one session, until `run` is cleared. `target` gives the connected app each tick
/// (`None`: an app with nothing to ask); `paths` is the running processes' list.
pub async fn watch(
    mut target: impl FnMut() -> Option<Target>,
    paths: fn() -> Vec<String>,
    sink: &mut impl Sink,
    run: &AtomicBool,
) {
    let mut probe = Probe {
        lost: None,
        held: false,
        paths,
        seen: false,
    };
    sink.begin();
    loop {
        tokio::time::sleep(TICK).await;
        if !run.load(SeqCst) {
            break;
        }
        let Some((line, app)) = target() else {
            continue;
        };
        let mut asked = line.ping().await;
        // One slow answer is not a loss (Amendment 2): a first timeout holds every conductor move
        // (FA-102) and the second ask goes at once; that ask decides.
        if asked == Err(PingError::Timeout) {
            probe.hold(sink, true);
            asked = line.ping().await;
        }
        // Off while it asked: the session is over, and so is what the probe has to say.
        if !run.load(SeqCst) {
            break;
        }
        match asked {
            Ok(()) => probe.answered(sink, app),
            Err(e) => probe.failed(sink, app, cause(e, line.local())).await,
        }
    }
    // As the watchdog releases its own: no session starts held.
    sink.hold(false);
}

/// The cause one failed ask says (FD-42). A timeout here is the second in a row.
fn cause(e: PingError, local: bool) -> Lost {
    match e {
        PingError::Auth => Lost::Password,
        PingError::Status => Lost::Frozen,
        _ if !local => Lost::Unreachable,
        PingError::Refused => Lost::Closed,
        PingError::Timeout => Lost::Frozen,
    }
}

/// Is FreeShow running here? The process list discovery reads, on a blocking thread; empty off
/// Windows, where a refusal reads `closed`.
async fn freeshow_running(paths: fn() -> Vec<String>) -> bool {
    let found = tokio::task::spawn_blocking(move || paths().iter().any(|p| is_freeshow(p)));
    found.await.unwrap_or(false)
}

/// FreeShow's executable at the end of a process path, in any case.
fn is_freeshow(path: &str) -> bool {
    let name = path.rsplit(['\\', '/']).next().unwrap_or(path);
    name.eq_ignore_ascii_case("FreeShow.exe")
}

/// What the probe knows between asks: the cause while the app is lost, whether the short hold is
/// on, where it reads the running processes, and whether FreeShow ran at this loss's first refusal.
struct Probe {
    lost: Option<Lost>,
    held: bool,
    paths: fn() -> Vec<String>,
    seen: bool,
}

impl Probe {
    /// The short hold, written only when it changes.
    fn hold(&mut self, sink: &mut impl Sink, on: bool) {
        if self.held != on {
            self.held = on;
            sink.hold(on);
        }
    }

    /// An answer. After a loss: the `presenter_back` flag with Start Listening, then its line, then
    /// the hold's lift (the flag first, decision 2); voxxa stays in Manual. After one slow answer:
    /// the lift only.
    fn answered(&mut self, sink: &mut impl Sink, app: &str) {
        if self.lost.take().is_some() {
            sink.flag(flags::presenter_back(app));
            sink.log("presenter_back", None);
        }
        self.hold(sink, false);
    }

    /// A failed ask. A loss's first refusal here says `closed` at once, Manual included; the
    /// process list, read after it, tells a closed FreeShow from one whose port moved, so a slow
    /// list delays the cause, never Manual. `moved` needs FreeShow running at that first refusal
    /// and still at the next: a quitting FreeShow can list its processes past its port for a
    /// moment, and a reopened one lists them before its API listens. Once `closed` stands it
    /// stays until an answer; a `moved` FreeShow that quits reads `closed`.
    async fn failed(&mut self, sink: &mut impl Sink, app: &str, cause: Lost) {
        let again = matches!(self.lost, Some(Lost::Closed | Lost::Moved));
        if cause != Lost::Closed || !again {
            self.lose(sink, app, cause).await;
            self.seen = cause == Lost::Closed && freeshow_running(self.paths).await;
        } else if self.lost == Some(Lost::Moved) || std::mem::take(&mut self.seen) {
            let running = freeshow_running(self.paths).await;
            let cause = if running { Lost::Moved } else { Lost::Closed };
            self.lose(sink, app, cause).await;
        }
    }

    /// A loss, or a new cause while lost: the flag, then its line, then STOP once per loss
    /// (G-0017 item 2). Only STOP waits for the `Sent` lock, so a voxxa send in flight delays
    /// Manual, never the flag or the line.
    async fn lose(&mut self, sink: &mut impl Sink, app: &str, cause: Lost) {
        if self.lost == Some(cause) {
            return;
        }
        let first = self.lost.replace(cause).is_none();
        sink.flag(flags::presenter_lost(app, cause));
        // `reason_code` 1 closed, 2 password, 3 frozen, 4 moved, 5 unreachable: `Lost`'s order.
        sink.log("presenter_lost", Some(cause as u8 + 1));
        if first {
            sink.stop().await;
        }
    }
}
