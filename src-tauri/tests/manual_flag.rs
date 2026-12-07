//! T-06 round 6 (G-0017 item 2, "show delay notice asap") and the close-out: the `manual` flag goes
//! out at the moment voxxa decides, before `follow_in` waits for the `Sent` lock that a voxxa send
//! in flight holds; voxxa enters Manual when that send returns. The decision reads `MANUAL`, the
//! lock-free mirror `Sent::follow` stores on every code.
//!
//! `MANUAL` is one static per process and every `Sent::follow` writes it, so every case is in one
//! test, in order, in this binary of its own: no other test here calls `Sent::follow`. A real
//! `tokio::sync::Mutex<Sent>`; the test holding its lock stands in for a send in flight.

use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use voxxa_lib::flags::{Flag, ManualBy};
use voxxa_lib::position::manual::{follow_in, MANUAL};
use voxxa_lib::Sent;

type Shared = Arc<tokio::sync::Mutex<Sent>>;

/// What one `follow_in` did while the test held the lock, and after it let go.
#[derive(Debug, PartialEq)]
struct Seen {
    /// The flags' causes recorded before the lock was let go.
    during: Vec<&'static str>,
    /// `following()` while the lock was still held.
    following_during: u8,
    code: u8,
    /// Every flag's cause, once it returned.
    after: Vec<&'static str>,
}

/// `follow_in` with `step` from a session that is `running`, started while the test holds the
/// `Sent` lock; `during` runs on the held `Sent` before the test lets go.
async fn under_a_send(
    sent: &Shared,
    running: bool,
    step: (u8, u8, ManualBy),
    during: impl FnOnce(&mut Sent),
) -> Seen {
    let flags: Arc<Mutex<Vec<Flag>>> = Arc::default();
    let mut held = sent.lock().await;
    let (s, rec) = (sent.clone(), flags.clone());
    let task = tokio::spawn(async move {
        let emit = move |f: &Flag| rec.lock().unwrap().push(f.clone());
        follow_in(&s, running, step, emit).await
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    let causes = |flags: &Mutex<Vec<Flag>>| -> Vec<&'static str> {
        let flags = flags.lock().unwrap();
        for f in flags.iter() {
            assert_eq!((f.kind, f.action), ("manual", Some("listen")));
        }
        flags.iter().map(|f| f.cause.unwrap_or_default()).collect()
    };
    let (seen_during, following_during) = (causes(&flags), held.following());
    during(&mut held);
    drop(held);
    let code = task.await.unwrap();
    Seen {
        during: seen_during,
        following_during,
        code,
        after: causes(&flags),
    }
}

/// No flag before the wait or after it; the step applied `code`.
fn no_flag(seen: Seen, code: u8) {
    assert!(seen.during.is_empty() && seen.after.is_empty(), "{seen:?}");
    assert_eq!(seen.code, code, "{seen:?}");
}

#[tokio::test]
async fn the_manual_flag_goes_out_at_the_decision_and_manual_when_the_send_returns() {
    let sent: Shared = Arc::default();
    let (moved, stop) = (ManualBy::Moved, ManualBy::Stop);

    // A hand move from the screen while a session runs and voxxa follows: the flag is out while
    // the send still holds the lock, and STOP is not applied yet. Then STOP, the mirror, no repeat.
    let seen = under_a_send(&sent, true, (3, 2, moved), |_| {}).await;
    assert_eq!((seen.during, seen.following_during), (vec!["moved"], 0));
    assert_eq!((seen.code, seen.after), (3, vec!["moved"]));
    assert_eq!(sent.lock().await.following(), 2);
    assert!(MANUAL.load(Relaxed), "the mirror says Manual");

    // Already in Manual: no flag either way; a hand move writes no line (0), a STOP press its own.
    no_flag(under_a_send(&sent, true, (3, 2, moved), |_| {}).await, 0);
    no_flag(under_a_send(&sent, true, (3, 0, stop), |_| {}).await, 3);

    // Close-out: a re-arm made outside `follow_in` (T-04's counted op 4, T-05's re-arm call
    // `Sent::follow` themselves) clears the mirror, so the next STOP press says so at once too.
    sent.lock().await.follow(4);
    assert!(!MANUAL.load(Relaxed), "an op 4 outside follow_in: exact");
    let seen = under_a_send(&sent, true, (3, 0, stop), |_| {}).await;
    assert_eq!((seen.during, seen.following_during), (vec!["stop"], 0));
    assert_eq!((seen.code, seen.after), (3, vec!["stop"]));

    // Step 3's race: in Manual, a STOP press reads the mirror (Manual) and raises nothing yet; a
    // re-arm lands through the held lock before the step runs. The flag then goes after the wait,
    // once: later, never lost and never twice.
    let rearm = |s: &mut Sent| {
        s.follow(4);
    };
    let seen = under_a_send(&sent, true, (3, 0, stop), rearm).await;
    assert!(seen.during.is_empty(), "{seen:?}");
    assert_eq!((seen.code, seen.after), (3, vec!["stop"]));

    // The probe's STOP (source 3), a re-arm (op 4), or no session running: no flag either way.
    sent.lock().await.follow(4);
    no_flag(under_a_send(&sent, true, (3, 3, stop), |_| {}).await, 3);
    no_flag(under_a_send(&sent, true, (4, 2, stop), |_| {}).await, 4);
    no_flag(under_a_send(&sent, false, (3, 2, moved), |_| {}).await, 0);
    no_flag(under_a_send(&sent, false, (3, 0, stop), |_| {}).await, 3);
}
