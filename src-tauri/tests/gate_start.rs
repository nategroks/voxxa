//! The start gate's races, on the real `Gate`, `Sent` and `Sessions`. The app's
//! `start_listening_with_state` needs a tauri `State`, so `Booth::start` runs its order on
//! the same parts: `admit`, the STOP count noted, the Manual branch (in place, or the hand-back
//! after a mic change), the re-slice, the counted op 4, `Sessions::begin`. What needs the app (the
//! re-anchor read, the re-slice, the mic open, the loop) is a fake. A press from task B lands at a
//! named step of A's start, applied as `enter_manual` applies it on the same `Sent`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};
use time::UtcOffset;
use tokio::sync::{Mutex, OwnedMutexGuard};
use voxxa_lib::flags::ManualBy;
use voxxa_lib::gate::{http, Following, Gate, FOLLOWING_MSG, NO_READY_MSG};
use voxxa_lib::position::manual::enter_manual;
use voxxa_lib::position::STOP_FIRST;
use voxxa_lib::session::{self, Session};
use voxxa_lib::transcription::recognizer::PassTimes;
use voxxa_lib::{hotkeys, PresenterKind, Sent, Sessions};

/// A stub of the global key registry: the plugin needs a running app. It records every
/// register and unregister in order; `bind` registers only when F20 is not registered, as the
/// app's `bind` does.
#[derive(Default)]
struct Keys {
    f20: AtomicBool,
    log: StdMutex<Vec<&'static str>>,
}

impl Keys {
    fn bind(&self) {
        if !self.f20.swap(true, SeqCst) {
            self.log.lock().unwrap().push("register");
        }
    }
    fn unregister(&self) {
        self.f20.store(false, SeqCst);
        self.log.lock().unwrap().push("unregister");
    }
    fn registered(&self) -> bool {
        self.f20.load(SeqCst)
    }
    fn log(&self) -> Vec<&'static str> {
        self.log.lock().unwrap().clone()
    }
}

/// Where task B's press lands in task A's start: right after the keys are bound, during the
/// re-anchor read (Manual), the re-slice, or the mic open; or nowhere.
#[derive(Clone, Copy, PartialEq, Debug)]
enum At {
    Never,
    Keys,
    Read,
    Reslice,
    Mic,
}

/// B's press: F20 (op 3, source 0), or the probe's report of a move made in the presentation app
/// before the re-anchor's guard (`hand_move(app, 4)`).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Press {
    F20,
    Moved,
}

/// The booth's state a start reads and writes, and the old session's run flag, if one runs. Some
/// tests add the key registry, a folder for the session logs, a slow re-slice and a record of
/// what the old loop and the new session did, in order.
#[derive(Default)]
struct Booth {
    gate: Gate,
    sent: Mutex<Sent>,
    sessions: Arc<Sessions>,
    old: Option<Arc<AtomicBool>>,
    keys: Option<Arc<Keys>>,
    logs: Option<PathBuf>,
    reslice: Duration,
    events: Arc<StdMutex<Vec<String>>>,
}

/// What A's start did, besides its answer.
#[derive(Default, Debug)]
struct Did {
    op4: bool,
    mic_opened: bool,
    spawned: bool,
    read_saw_old_run: Option<bool>,
    registered_once_held: Option<bool>,
    idle: Option<OwnedMutexGuard<()>>,
}

impl Booth {
    /// voxxa in Manual with a session begun through `Sessions::begin`: STOP applied while it runs.
    fn manual() -> Booth {
        let mut b = Booth::default();
        let (_, run) = b.sessions.begin(|| Ok(())).unwrap();
        b.old = Some(run);
        b.press(Press::F20);
        b
    }
    /// A check that ends Ready, with no slides app saved.
    fn ready(&self) {
        self.gate
            .checking()
            .done(true, PresenterKind::Keystroke, None);
    }
    /// B's press, as `hand_move` and F20's `set_following` apply it through the step, with the
    /// gate's note (`Shared::operator`) when a code applied.
    fn press(&self, p: Press) {
        // With the registry stubbed, a global key reaches voxxa only while it is bound.
        if p == Press::F20 && self.keys.as_ref().is_some_and(|k| !k.registered()) {
            return;
        }
        let running = self.sessions.is_running();
        let (source, by) = match p {
            Press::F20 => (0, ManualBy::Stop),
            Press::Moved => (4, ManualBy::Moved),
        };
        let (op, _) = enter_manual(&mut self.sent.try_lock().unwrap(), 3, source, running, by);
        if op > 0 {
            self.gate.operator(op, running);
        }
    }
    /// The counted op 4 and the gate's note, as the app applies them.
    async fn op4(&self, noted: u32, did: &mut Did) -> Result<(), String> {
        let op = self.sent.lock().await.rearm(noted)?;
        self.gate.operator(op, self.sessions.is_running());
        did.op4 = true;
        Ok(())
    }
    /// The order. The Manual branch re-arms in place while the mic is the session's own; after
    /// a mic change it runs the hand-back: the re-anchor read with the old session still running,
    /// its anchor's count test and the old run's end, `stop_session`'s
    /// `Sessions::stop`, then the start from Off's steps.
    async fn start(
        &self,
        mode: Following,
        read_ok: bool,
        at: At,
        p: Press,
    ) -> (Result<(), String>, Did) {
        let mut did = Did::default();
        let answer = self.run(mode, read_ok, (at, p), &mut did).await;
        (answer, did)
    }
    async fn run(
        &self,
        mode: Following,
        read_ok: bool,
        (at, p): (At, Press),
        did: &mut Did,
    ) -> Result<(), String> {
        self.gate.admit(Instant::now(), mode)?;
        let press = |here: At| {
            if at == here {
                self.press(p);
            }
        };
        let noted = self.sent.lock().await.stops();
        let _keys = (self.keys.as_ref()).map(|k| hotkeys::hold(|| k.bind()));
        press(At::Keys);
        did.registered_once_held = self.keys.as_ref().map(|k| k.registered());
        if mode == Following::Manual {
            did.read_saw_old_run = self.old.as_ref().map(|r| r.load(SeqCst));
            press(At::Read);
            if !read_ok {
                return Err("Not ready".into());
            }
            if self.gate.new_mic().is_none() {
                return self.op4(noted, did).await;
            }
            {
                let sent = self.sent.lock().await;
                sent.unstopped(noted)?;
                self.sessions.stop();
            }
            self.sessions.stop();
        }
        did.idle = Some(self.sessions.idle.clone().lock_owned().await);
        press(At::Reslice);
        tokio::time::sleep(self.reslice).await;
        self.op4(noted, did).await?;
        self.sessions.begin(|| {
            press(At::Mic);
            did.mic_opened = true;
            self.event("begin");
            Ok(())
        })?;
        *self.sessions.log.lock().unwrap() = self.logs.as_deref().map(open_log);
        did.spawned = true;
        Ok(())
    }
    fn event(&self, e: &str) {
        self.events.lock().unwrap().push(e.into());
    }
    fn events(&self) -> Vec<String> {
        self.events.lock().unwrap().clone()
    }
    /// The old session's listening loop as the app runs it on `spawn_blocking`, holding `idle`'s
    /// owned guard to its end: once its run flag clears, a last pass (200 ms), `Sessions::end`, 200
    /// ms more, then the tail in the app's order (the log closed, the keys released through
    /// `hotkeys::release`, `listening-stopped`). `direct` is another end of it: the keys unregistered
    /// with no mark to look at.
    fn old_loop(&self, direct: bool) -> tokio::task::JoinHandle<()> {
        let guard = self.sessions.idle.clone().try_lock_owned().unwrap();
        let (sessions, run) = (self.sessions.clone(), self.old.clone().unwrap());
        let (keys, events) = (self.keys.clone().unwrap(), self.events.clone());
        tokio::task::spawn_blocking(move || {
            while run.load(SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            std::thread::sleep(Duration::from_millis(200));
            let current = sessions.end(&run);
            events.lock().unwrap().push(format!("end {current}"));
            std::thread::sleep(Duration::from_millis(200));
            if current {
                session::close(&sessions.log, "stopped", PassTimes::of(&mut []));
                match direct {
                    true => keys.unregister(),
                    false => hotkeys::release(|| keys.unregister()),
                }
                events.lock().unwrap().push("stopped".into());
            }
            drop(guard);
        })
    }
}

fn open_log(dir: &std::path::Path) -> Session {
    Session::open(Some(dir), UtcOffset::UTC, Instant::now(), true).unwrap()
}

/// A session begun through `Sessions::begin` with its log open in a temp folder and
/// F20 registered (its start bound the keys), its loop on `spawn_blocking` holding `idle`. In
/// Manual with a mic change and a fresh Ready for the hand-back; following with a Ready for Off.
fn session(dir: &std::path::Path, handback: bool) -> Booth {
    let mut b = Booth {
        keys: Some(Arc::default()),
        logs: Some(dir.to_path_buf()),
        reslice: Duration::from_millis(300),
        ..Booth::default()
    };
    let (_, run) = b.sessions.begin(|| Ok(())).unwrap();
    b.old = Some(run);
    *b.sessions.log.lock().unwrap() = Some(open_log(dir));
    b.keys.as_ref().unwrap().bind();
    b.keys.as_ref().unwrap().log.lock().unwrap().clear();
    if handback {
        b.press(Press::F20);
        let _ = b
            .gate
            .mic(true, Following::Manual, Some("Laptop microphone"));
    }
    b.ready();
    b
}

/// The log `Sessions.log` holds now, if any.
fn log_path(b: &Booth) -> Option<PathBuf> {
    b.sessions
        .log
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| s.path.clone())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_new_session_begins_after_the_old_loops_tail_and_f20_stays_bound_across_it() {
    // Two parts, one test in order: the keys' mark is process-wide.
    let dir = tempfile::tempdir().unwrap();
    // Part one. Run 1, the hand-back; run 2, Off then a start at once from Off.
    for handback in [true, false] {
        let b = session(dir.path(), handback);
        let old_log = log_path(&b);
        let tail = b.old_loop(false);
        let mode = match handback {
            true => Following::Manual,
            false => {
                b.sessions.stop();
                Following::Off
            }
        };
        let (answer, did) = b.start(mode, true, At::Never, Press::F20).await;
        assert_eq!(answer, Ok(()), "handback {handback}");
        tail.await.unwrap();
        assert_eq!(
            b.events(),
            ["end true", "stopped", "begin"],
            "handback {handback}"
        );
        assert!(b.sessions.is_running(), "handback {handback}");
        let ours = log_path(&b);
        assert!(
            ours.is_some() && ours != old_log,
            "the new session's log is still open"
        );
        let keys = b.keys.as_ref().unwrap();
        assert!(
            keys.registered() && keys.log().is_empty(),
            "{:?}",
            keys.log()
        );
        drop(did);
        b.sessions.stop();
    }
    // Part two. Runs 1 to 3: B's F20 during the hand-back's re-slice, after its op 4 (the mic open), and
    // during a quick start from Off's re-slice. The old tail's release leaves the keys bound, so
    // each press reaches op 3: before op 4 the start is refused and voxxa is Off with STOP set;
    // after it the new session runs in Manual.
    for (handback, at, began) in [
        (true, At::Reslice, false),
        (true, At::Mic, true),
        (false, At::Reslice, false),
    ] {
        let b = session(dir.path(), handback);
        let tail = b.old_loop(false);
        let mode = match handback {
            true => Following::Manual,
            false => {
                b.sessions.stop();
                Following::Off
            }
        };
        let (answer, did) = b.start(mode, true, at, Press::F20).await;
        tail.await.unwrap();
        let run = format!("handback {handback}, {at:?}");
        assert_eq!(answer.is_ok(), began, "{run}: {answer:?}");
        if !began {
            assert_eq!(answer, Err(STOP_FIRST.into()), "{run}");
        }
        assert_eq!((did.op4, b.sessions.is_running()), (began, began), "{run}");
        assert_eq!(
            b.sent.lock().await.following(),
            2,
            "{run}: Off with STOP set, or Manual"
        );
        let keys = b.keys.as_ref().unwrap();
        assert!(
            keys.registered() && keys.log().is_empty(),
            "{run}: {:?}",
            keys.log()
        );
        assert_eq!(did.registered_once_held, Some(true), "{run}");
        b.sessions.stop();
    }
    // Run 4: Off with no start in progress: the tail releases the keys, and F20 then
    // reaches nothing.
    let b = session(dir.path(), false);
    let tail = b.old_loop(false);
    b.sessions.stop();
    tail.await.unwrap();
    b.press(Press::F20);
    let keys = b.keys.as_ref().unwrap();
    assert_eq!((keys.log(), keys.registered()), (vec!["unregister"], false));
    assert_eq!(
        b.sent.lock().await.following(),
        0,
        "the press applied nothing"
    );
    // Run 5: a release already unregistering holds the mark's lock; A's `hold` waits for it, then
    // binds, so F20 is registered again once A's `hold` returns. A noted the count before its
    // `hold`, so every press from then on counts against the start.
    let keys = Arc::new(Keys::default());
    keys.bind();
    keys.log.lock().unwrap().clear();
    let (inside, inside_rx) = std::sync::mpsc::channel();
    let (open, open_rx) = std::sync::mpsc::channel::<()>();
    let k = keys.clone();
    let tail = std::thread::spawn(move || {
        hotkeys::release(|| {
            inside.send(()).unwrap();
            open_rx.recv().unwrap();
            k.unregister();
        })
    });
    inside_rx.recv().unwrap();
    let k = keys.clone();
    let a = std::thread::spawn(move || {
        let _keys = hotkeys::hold(|| k.bind());
        k.registered()
    });
    std::thread::sleep(Duration::from_millis(100));
    open.send(()).unwrap();
    tail.join().unwrap();
    assert!(a.join().unwrap(), "F20 registered once A's hold returns");
    assert_eq!(keys.log(), ["unregister", "register"]);
    // Control: the other end, which unregisters with no mark to read. B's press during the
    // hand-back's re-slice then reaches nothing: op 4 runs and the new session follows (the gap).
    let b = session(dir.path(), true);
    let tail = b.old_loop(true);
    let (answer, did) = b
        .start(Following::Manual, true, At::Reslice, Press::F20)
        .await;
    tail.await.unwrap();
    assert_eq!(answer, Ok(()));
    assert!(did.op4 && !b.keys.as_ref().unwrap().registered());
    assert_eq!(
        b.sent.lock().await.following(),
        0,
        "the gap that the direct end leaves"
    );
}

#[tokio::test]
async fn a_stop_or_a_hand_move_after_the_noted_count_wins_over_the_rearm_in_place() {
    // Runs 1 and 2: voxxa in Manual, a fresh Ready; B's F20, or the
    // probe's report of a move made in FreeShow, lands while A's start is between `admit` and op 4.
    // Op 4 never runs: A answers "STOP came first" and voxxa stays in Manual.
    for p in [Press::F20, Press::Moved] {
        let b = Booth::manual();
        b.ready();
        let (answer, did) = b.start(Following::Manual, true, At::Read, p).await;
        assert_eq!(answer, Err(STOP_FIRST.into()), "{p:?}");
        assert!(!did.op4, "{p:?}: op 4 never runs");
        assert_eq!(b.sent.lock().await.following(), 2, "{p:?}: still Manual");
        assert!(b.sessions.is_running(), "{p:?}: the session runs on");
    }
    // An F20 press right after the keys are bound: the count is noted before that, so op 4 does
    // not swallow it.
    let b = Booth::manual();
    b.ready();
    let (answer, did) = b.start(Following::Manual, true, At::Keys, Press::F20).await;
    assert_eq!(answer, Err(STOP_FIRST.into()), "a press as the keys bind");
    assert!(!did.op4);
    assert_eq!(b.sent.lock().await.following(), 2);
    // Control: with no press, the same start re-arms the same session in place.
    let b = Booth::manual();
    b.ready();
    let (answer, did) = b
        .start(Following::Manual, true, At::Never, Press::F20)
        .await;
    assert_eq!(answer, Ok(()));
    assert!(did.op4 && !did.mic_opened, "in place: no new session");
    assert_eq!(b.sent.lock().await.following(), 0);
}

#[tokio::test]
async fn a_start_from_off_refuses_before_begin_or_runs_whole_in_manual() {
    // Runs 3 and 4: from Off with STOP clear. F20 during the re-slice, after the
    // noted count: op 4 refuses before `begin`, so no mic, no session, voxxa Off with STOP set.
    let b = Booth::default();
    b.ready();
    let (answer, did) = b.start(Following::Off, true, At::Reslice, Press::F20).await;
    assert_eq!(answer, Err(STOP_FIRST.into()));
    assert!(!did.op4 && !did.mic_opened && !did.spawned, "{did:?}");
    assert!(!b.sessions.is_running(), "nothing has started");
    assert_eq!(b.sent.lock().await.following(), 2, "B's STOP stands");
    // F20 during the mic open: op 4 ran first, so the session begins and runs whole, in Manual.
    let b = Booth::default();
    b.ready();
    let (answer, did) = b.start(Following::Off, true, At::Mic, Press::F20).await;
    assert_eq!(answer, Ok(()));
    assert!(did.op4 && did.mic_opened && did.spawned, "{did:?}");
    assert!(b.sessions.is_running());
    assert_eq!(
        b.sent.lock().await.following(),
        2,
        "the session runs in Manual"
    );
    // A hand move during the re-slice while Off is the move only: the start goes on.
    let b = Booth::default();
    b.ready();
    let (answer, _) = b
        .start(Following::Off, true, At::Reslice, Press::Moved)
        .await;
    assert_eq!(answer, Ok(()));
    assert_eq!(b.sent.lock().await.following(), 0, "following");
}

#[tokio::test]
async fn the_hand_back_after_a_mic_change_ends_the_old_session_only_past_its_read_and_its_count() {
    // Runs 5 to 7: voxxa in Manual on a session begun through `begin`, a mic
    // change since, a fresh Ready.
    let handback = || {
        let b = Booth::manual();
        let _ = b
            .gate
            .mic(true, Following::Manual, Some("Laptop microphone"));
        b.ready();
        b
    };
    // Run 5: the read runs with the old session still on; then it ends, op 4, a new session.
    let b = handback();
    let (answer, did) = b
        .start(Following::Manual, true, At::Never, Press::F20)
        .await;
    assert_eq!(answer, Ok(()));
    assert_eq!(
        did.read_saw_old_run,
        Some(true),
        "the read ran on the old session"
    );
    assert!(!b.old.as_ref().unwrap().load(SeqCst), "the old run ended");
    assert!(did.op4 && did.mic_opened && did.spawned, "{did:?}");
    assert!(b.sessions.is_running());
    assert_eq!(b.sent.lock().await.following(), 0);
    assert!(
        b.gate.new_mic().is_none(),
        "the new session holds the selected mic"
    );
    // Run 6: a failed read refuses before the old session ends: it runs on in Manual.
    let b = handback();
    let (answer, did) = b
        .start(Following::Manual, false, At::Never, Press::F20)
        .await;
    assert!(answer.is_err() && !did.op4 && !did.mic_opened, "{did:?}");
    assert!(b.old.as_ref().unwrap().load(SeqCst) && b.sessions.is_running());
    assert_eq!(b.sent.lock().await.following(), 2);
    assert!(b.gate.new_mic().is_some());
    // Run 7: F20 during the read: the anchor's count test refuses; the old session runs on in Manual.
    let b = handback();
    let (answer, did) = b.start(Following::Manual, true, At::Read, Press::F20).await;
    assert_eq!(answer, Err(STOP_FIRST.into()));
    assert!(!did.op4 && !did.mic_opened, "{did:?}");
    assert!(b.old.as_ref().unwrap().load(SeqCst) && b.sessions.is_running());
    assert_eq!(b.sent.lock().await.following(), 2);
    assert!(b.gate.new_mic().is_some());
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

impl Booth {
    /// Where voxxa stands, as `gate::following` reads it in the app.
    async fn mode(&self) -> Following {
        let stopped = self.sent.lock().await.following() == 2;
        match (self.sessions.is_running(), stopped) {
            (false, _) => Following::Off,
            (true, false) => Following::On,
            (true, true) => Following::Manual,
        }
    }
    /// A start from the window, short: `ARMING` held to the end, `admit`, a mic open that takes
    /// `mic`, `begin`.
    async fn window_start(&self, mic: Duration) -> Result<(), String> {
        let _one = voxxa_lib::setsource::ARMING.lock().await;
        self.gate.admit(Instant::now(), self.mode().await)?;
        tokio::time::sleep(mic).await;
        self.sessions.begin(|| Ok(())).map(|_| ())
    }
}

/// The Companion's side of the same booth: its start is the window's start.
struct Companion(Arc<Booth>);

impl http::Booth for Companion {
    fn gate(&self) -> &Gate {
        &self.0.gate
    }
    async fn following(&self) -> Following {
        self.0.mode().await
    }
    async fn start(&self) -> Result<(), String> {
        self.0.window_start(ms(50)).await
    }
    fn ask(&self, _: u64) {}
    fn flag(&self, _: voxxa_lib::flags::Flag) {}
}

#[tokio::test]
async fn two_starts_at_once_begin_one_session() {
    // A double press on a fresh Ready; `ARMING` serialises the two, so one
    // session begins and the other start reads Following.
    let b = Booth::default();
    b.ready();
    let (x, y) = tokio::join!(b.window_start(ms(50)), b.window_start(ms(50)));
    assert_eq!([&x, &y].iter().filter(|r| r.is_ok()).count(), 1);
    assert!([x, y].contains(&Err(FOLLOWING_MSG.into())));
    // The Companion's fast path and the window together: one session; HTTP 409 or the
    // window refused.
    let b = Arc::new(Booth::default());
    b.ready();
    let http = Arc::new(Companion(b.clone()));
    let (h, w) = tokio::join!(http::http_start(http), b.window_start(ms(50)));
    let (code, _) = http::reply(h);
    assert_eq!(
        u8::from(code.as_u16() == 204) + u8::from(w.is_ok()),
        1,
        "{code} {w:?}"
    );
    assert!(code.as_u16() == 409 || w == Err(FOLLOWING_MSG.into()));
    assert!(b.sessions.is_running());
}

#[tokio::test]
async fn a_change_racing_a_start_waits_for_it_and_voids_the_ready_after() {
    // A holds `ARMING` from `admit` to `begin`; a Refresh or a load in that time waits,
    // lands after `begin`, and voids the Ready, so the next start is refused.
    let b = Booth::default();
    b.ready();
    let changed = async {
        tokio::time::sleep(ms(50)).await;
        let guard = b.gate.changing().await;
        let after_begin = b.sessions.is_running();
        drop(guard);
        after_begin
    };
    let (started, after_begin) = tokio::join!(b.window_start(ms(200)), changed);
    assert_eq!(started, Ok(()));
    assert!(after_begin, "the change waited for the start");
    let next = b.gate.admit(Instant::now(), Following::Off);
    assert_eq!(next, Err(NO_READY_MSG.into()));
}

#[tokio::test]
async fn a_start_during_a_reconnect_waits_for_it_and_is_refused_against_every_ready() {
    // A's reconnect holds `ARMING` through a connect that sleeps; C runs a check
    // meanwhile that ends Ready; B's start waits for A, then `admit` refuses both the old Ready and
    // C's (the guard's second bump). Zero sessions.
    let b = Booth::default();
    b.ready();
    let reconnect = async {
        let _change = b.gate.changing().await;
        tokio::time::sleep(ms(200)).await;
    };
    let check = async {
        tokio::time::sleep(ms(50)).await;
        b.ready();
    };
    let start = async {
        tokio::time::sleep(ms(100)).await;
        b.window_start(Duration::ZERO).await
    };
    let ((), (), started) = tokio::join!(reconnect, check, start);
    assert_eq!(started, Err(NO_READY_MSG.into()));
    assert!(!b.sessions.is_running());
}
