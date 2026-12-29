//! The start gate's races, on the real `Gate`, `Sent` and `Sessions`, in the app's
//! own order (`position::start`, § 3.7). What needs the app (the re-anchor read, the re-slice, the
//! mic open, the loop) is a fake. A press from task B lands at a named step of A's start, applied as
//! `enter_manual` applies it on the same `Sent`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex as StdMutex, PoisonError};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};
use time::UtcOffset;
use tokio::sync::{Mutex, Notify, OwnedMutexGuard};
use voxxa_lib::evidence::reader::ReaderConfig;
use voxxa_lib::flags::ManualBy;
use voxxa_lib::gate::{following_on, http, Following, Gate, FOLLOWING_MSG, NO_READY_MSG};
use voxxa_lib::listen::{self, Heard, Input};
use voxxa_lib::position::manual::enter_manual;
use voxxa_lib::position::start::{self, start, Start};
use voxxa_lib::position::STOP_FIRST;
use voxxa_lib::session::{self, Session};
use voxxa_lib::transcription::recognizer::PassTimes;
use voxxa_lib::transcription::{Hypothesis, Recognizer};
use voxxa_lib::{
    hotkeys, rehearsal, Action, Conductor, PresenterKind, Sent, Sessions, SmartConfig, Song,
    VadEngine,
};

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
/// re-anchor read (Manual), the re-slice, or the mic open; or nowhere. `Rearm` is right after op 4:
/// there the start waits until a task that waited for `Booth::rearmed` has had its turn.
#[derive(Clone, Copy, PartialEq, Debug)]
enum At {
    Never,
    Keys,
    Read,
    Reslice,
    Rearm,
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
    rearmed: Notify,
    events: Arc<StdMutex<Vec<String>>>,
    conductor: Mutex<Option<Conductor>>,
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
    run: Option<Arc<AtomicBool>>,
}

/// One start of A on the booth: where B's press lands, whether the re-anchor reads a slide, the
/// microphone, and what the start did.
struct Run<'a> {
    b: &'a Booth,
    at: At,
    p: Press,
    read_ok: bool,
    mic: Mutex<Mic<'a>>,
    did: StdMutex<Did>,
}

/// The microphone of one start: B's press can land while it opens.
struct Mic<'a> {
    b: &'a Booth,
    press: Option<Press>,
    open: bool,
    opened: bool,
}

impl start::Mic for Mic<'_> {
    type Sound = ();
    fn open(&mut self) -> Result<(), String> {
        if let Some(p) = self.press {
            self.b.press(p);
        }
        (self.open, self.opened) = (true, true);
        self.b.event("begin");
        Ok(())
    }
    fn close(&mut self) {
        self.open = false;
    }
}

impl<'a> Run<'a> {
    fn new(b: &'a Booth, read_ok: bool, at: At, p: Press) -> Run<'a> {
        let mic = Mic {
            b,
            press: (at == At::Mic).then_some(p),
            open: false,
            opened: false,
        };
        Run {
            b,
            at,
            p,
            read_ok,
            mic: Mutex::new(mic),
            did: StdMutex::default(),
        }
    }
    fn press(&self, here: At) {
        if self.at == here {
            self.b.press(self.p);
        }
    }
    /// The start, and what the app does with a session that has begun: its log open, its loop spawned.
    async fn go(&self) -> Result<(), String> {
        let at = start::Press::now(&self.b.sent, &self.b.sessions).await;
        let begun = start(self, at).await;
        self.did.lock().unwrap().mic_opened = self.mic.lock().await.opened;
        if let Some(begun) = begun? {
            session::put(&self.b.sessions.log, self.b.logs.as_deref().map(open_log));
            let mut did = self.did.lock().unwrap();
            (did.idle, did.spawned, did.run) = (Some(begun.idle), true, Some(begun.run));
        }
        Ok(())
    }
}

impl<'a> Start for Run<'a> {
    type Mic = Mic<'a>;
    type Keys = Option<hotkeys::Keep>;
    fn parts(&self) -> (&Gate, &Mutex<Sent>, &Sessions, &Mutex<Mic<'a>>) {
        (&self.b.gate, &self.b.sent, &self.b.sessions, &self.mic)
    }
    async fn loaded(&self) -> bool {
        true
    }
    fn keys(&self) -> Option<hotkeys::Keep> {
        let keys = self.b.keys.as_ref();
        let kept = keys.map(|k| hotkeys::hold(|| k.bind()));
        self.press(At::Keys);
        self.did.lock().unwrap().registered_once_held = keys.map(|k| k.registered());
        kept
    }
    /// The read runs with the old session still on; then the anchor's count test and, after a mic
    /// change, the old run's end.
    async fn reanchor(&self, noted: u32) -> Result<(), String> {
        self.did.lock().unwrap().read_saw_old_run = self.b.old.as_ref().map(|r| r.load(SeqCst));
        self.press(At::Read);
        if !self.read_ok {
            return Err("Not ready".into());
        }
        let sent = self.b.sent.lock().await;
        sent.unstopped(noted)?;
        if self.b.gate.new_mic().is_some() {
            self.b.sessions.stop();
        }
        Ok(())
    }
    async fn arm(&self) -> Result<(), String> {
        Ok(())
    }
    async fn end_old(&self) {
        self.b.sessions.close(&self.mic).await;
    }
    async fn songs(&self) {
        self.press(At::Reslice);
        tokio::time::sleep(self.b.reslice).await;
    }
    /// The counted op 4 and the gate's note, as the app applies them.
    async fn rearm(&self, noted: u32) -> Result<(), String> {
        let op = self.b.sent.lock().await.rearm(noted)?;
        self.b.gate.operator(op, self.b.sessions.is_running());
        self.did.lock().unwrap().op4 = true;
        if self.at == At::Rearm {
            self.b.rearmed.notify_one();
            tokio::time::sleep(ms(20)).await;
        }
        Ok(())
    }
    fn mend(&self) {
        if let Some(c) = self.b.conductor.blocking_lock().as_mut() {
            c.set_config(whole(ReaderConfig::default()));
        }
    }
}

/// The settings with the reader that looks at whole windows.
fn whole(reader: ReaderConfig) -> SmartConfig {
    SmartConfig {
        reader: Some(reader),
        ..SmartConfig::default()
    }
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
    /// A's start with voxxa in `mode`.
    async fn start(
        &self,
        mode: Following,
        read_ok: bool,
        at: At,
        p: Press,
    ) -> (Result<(), String>, Did) {
        assert_eq!(self.mode().await, mode);
        let run = Run::new(self, read_ok, at, p);
        let answer = run.go().await;
        (answer, run.did.into_inner().unwrap())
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

/// The log `Sessions.log` holds now, if any, also after a crash that held it.
fn log_path(b: &Booth) -> Option<PathBuf> {
    let log = b.sessions.log.lock();
    let log = log.unwrap_or_else(PoisonError::into_inner);
    log.as_ref().map(|s| s.path.clone())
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
async fn a_stop_or_off_after_the_press_ends_a_start_that_waits_its_turn() {
    // The press counts, not the moment the start gets its turn. Songs that are read again hold the
    // start up and void its Ready too: the answer is the STOP all the same, for a second press as well.
    for off in [false, true] {
        let b = Booth::default();
        b.ready();
        let change = b.gate.changing().await;
        let run = || Run::new(&b, true, At::Never, Press::F20);
        let (one, two) = (run(), run());
        let person = async {
            tokio::time::sleep(ms(20)).await;
            match off {
                true => b.sessions.off(&one.mic).await,
                false => b.press(Press::F20),
            }
            drop(change);
        };
        let (first, second, ()) = tokio::join!(one.go(), two.go(), person);
        let stop_first = Err(STOP_FIRST.into());
        assert_eq!((&first, &second), (&stop_first, &stop_first), "off {off}");
        for run in [one, two] {
            let did = run.did.into_inner().unwrap();
            assert!(!did.op4 && !did.mic_opened, "off {off}: {did:?}");
        }
        assert!(!b.sessions.is_running(), "off {off}");
    }
}

/// STOP in a rehearsal, as `manual::follow` applies it with no session running. It ends the rehearsal and
/// every start that was pressed before it. It is over with that: the next start that a person presses goes.
#[tokio::test]
async fn a_stop_in_a_rehearsal_ends_what_was_pressed_before_it_and_nothing_after() {
    let b = Booth::default();
    let rehearsal = rehearsal::begin(1).await;
    let pressed = start::Press::now(&b.sent, &b.sessions).await;
    rehearsal::stop();
    b.press(Press::F20);
    assert!(!rehearsal.run.on.load(SeqCst));
    drop(rehearsal);
    rehearsal::over().await;
    b.ready();
    let run = Run::new(&b, true, At::Never, Press::F20);
    let begun = start(&run, pressed).await;
    assert_eq!(begun.map(|_| ()), Err(STOP_FIRST.into()));
    assert!(!b.sessions.is_running() && !run.did.lock().unwrap().op4);
    b.ready();
    let (answer, did) = b.start(Following::Off, true, At::Never, Press::F20).await;
    assert_eq!(answer, Ok(()));
    assert!(did.spawned && b.sessions.is_running(), "{did:?}");
    assert_eq!(b.sent.lock().await.following(), 0, "it changes slides");
}

#[tokio::test]
async fn an_off_between_the_rearm_and_the_mic_leaves_no_session() {
    let b = Booth::default();
    b.ready();
    let run = Run::new(&b, true, At::Rearm, Press::F20);
    let person = async {
        b.rearmed.notified().await;
        b.sessions.off(&run.mic).await;
    };
    let (answer, ()) = tokio::join!(run.go(), person);
    assert_eq!(answer, Err(STOP_FIRST.into()));
    assert!(!b.sessions.is_running());
    assert!(!run.mic.lock().await.open, "the microphone is closed");
}

#[tokio::test]
async fn a_stop_while_the_mic_opens_ends_the_session() {
    let b = Booth::default();
    b.ready();
    let run = Run::new(&b, true, At::Mic, Press::F20);
    assert_eq!(run.go().await, Err(STOP_FIRST.into()));
    assert!(!b.sessions.is_running());
    assert!(!run.mic.lock().await.open, "the microphone is closed");
    assert_eq!(b.sent.lock().await.following(), 2, "the STOP stands");
}

#[tokio::test]
async fn a_hand_move_while_the_mic_opens_leaves_a_session_in_manual() {
    // Only a STOP ends the start then: a person who presses Next drives, and voxxa listens on.
    let b = Booth::default();
    b.ready();
    let (answer, did) = b.start(Following::Off, true, At::Mic, Press::Moved).await;
    assert_eq!(answer, Ok(()));
    assert!(did.spawned && b.sessions.is_running(), "{did:?}");
    assert_eq!(b.mode().await, Following::Manual);
}

#[tokio::test]
async fn a_start_from_off_refuses_before_begin_or_goes_on_past_a_hand_move() {
    // Runs 3 and 4: from Off with STOP clear. F20 during the re-slice, after the
    // noted count: op 4 refuses before `begin`, so no mic, no session, voxxa Off with STOP set.
    let b = Booth::default();
    b.ready();
    let (answer, did) = b.start(Following::Off, true, At::Reslice, Press::F20).await;
    assert_eq!(answer, Err(STOP_FIRST.into()));
    assert!(!did.op4 && !did.mic_opened && !did.spawned, "{did:?}");
    assert!(!b.sessions.is_running(), "nothing has started");
    assert_eq!(b.sent.lock().await.following(), 2, "B's STOP stands");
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
    async fn mode(&self) -> Following {
        following_on(&self.sent, &self.sessions).await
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
    async fn press(&self) -> start::Press {
        start::Press::now(&self.0.sent, &self.0.sessions).await
    }
    async fn start(&self, _: start::Press) -> Result<(), String> {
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

/// What the log got in this test binary, and from which test's thread.
struct Said(StdMutex<Vec<(ThreadId, String)>>);
static SAID: Said = Said(StdMutex::new(Vec::new()));

impl log::Log for Said {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        let line = (thread::current().id(), record.args().to_string());
        self.0.lock().unwrap().push(line);
    }
    fn flush(&self) {}
}

/// Crashes in its first pass, on a word that was heard; with `off`, a person turned voxxa off in it.
struct Crashes<'a> {
    b: &'a Booth,
    off: bool,
}

impl Recognizer for Crashes<'_> {
    fn feed(&mut self, _: &[f32]) -> Vec<Hypothesis> {
        if self.off {
            self.b.sessions.stop();
        }
        panic!("no letter at 3 of zephyrquill");
    }
    fn bias(&mut self, _: &str) {}
    fn hop(&self) -> Duration {
        Duration::from_secs(1)
    }
}

/// A runtime for the start; the loop and its end run outside it, as on the app's own thread.
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .unwrap()
}

#[test]
fn a_loop_that_crashes_ends_as_a_lost_device_unless_voxxa_was_off_by_then() {
    let _ = log::set_logger(&SAID);
    log::set_max_level(log::LevelFilter::Info);
    let dir = tempfile::tempdir().unwrap();
    for (off, reason) in [(false, "device_lost"), (true, "stopped")] {
        let b = Booth {
            logs: Some(dir.path().to_path_buf()),
            ..Booth::default()
        };
        // Twice: what one crash leaves behind is in the way of no later start.
        for round in 1..=2 {
            let at = format!("off {off}, round {round}");
            b.ready();
            let run = Run::new(&b, true, At::Never, Press::F20);
            assert_eq!(runtime().block_on(run.go()), Ok(()), "{at}");
            let (flag, idle) = {
                let mut did = run.did.lock().unwrap();
                (did.run.take().unwrap(), did.idle.take())
            };
            let log = log_path(&b);
            // The loop as the app runs it, with a sound that goes on; the crash comes while it holds
            // the log and the set, as when an event is written down.
            let (tx, rx) = std::sync::mpsc::channel();
            tx.send(vec![0.0f32; 32000]).unwrap();
            let vad = Mutex::new(VadEngine::new());
            let mut says = Crashes { b: &b, off };
            let ended = listen::caught(&flag, || {
                let _held = (b.sessions.log.lock(), b.sessions.set.lock());
                let clock = |_| Instant::now();
                listen::run(
                    rx,
                    &flag,
                    &vad,
                    None,
                    &b.conductor,
                    &mut says,
                    clock,
                    |_, _| {},
                )
            });
            assert_eq!(ended, (!off, true), "{at}: lost, crashed");
            assert!(b.sessions.log.is_poisoned(), "{at}");
            assert!(
                start::end(&run, &flag, ended, PassTimes::of(&mut [])),
                "{at}"
            );
            assert!(!b.sessions.is_running(), "{at}: it counts as off");
            assert!(
                !run.mic.blocking_lock().open,
                "{at}: the microphone is closed"
            );
            let lines = std::fs::read_to_string(log.unwrap()).unwrap();
            let last: serde_json::Value =
                serde_json::from_str(lines.lines().last().unwrap()).unwrap();
            let ends = (&last["state"], &last["info"]["reason"]);
            assert_eq!(ends, (&"stop".into(), &reason.into()), "{at}");
            drop(idle);
        }
    }
    let said = SAID.0.lock().unwrap();
    let here = thread::current().id();
    let ours = |(from, line): &&(ThreadId, String)| *from == here && line.contains("by itself");
    assert_eq!(said.iter().filter(ours).count(), 4, "a line for each crash");
    let heard = said.iter().any(|(_, line)| line.contains("zephyrquill"));
    assert!(!heard, "a heard word is in the log");
}

#[test]
fn after_a_crash_the_next_session_still_reads_whole_windows() {
    // The reader is out of the conductor while it works. Without it the conductor would go on by the old
    // rule, which hears no windows, and nobody would know.
    let song: Song = serde_json::from_value(serde_json::json!({ "title": "Alpha Hymn", "slides": [
        { "id": 0, "text": "alpha bravo charlie delta echo foxtrot" },
        { "id": 1, "text": "golf hotel india juliet kilo lima" },
    ]}))
    .unwrap();
    let sung = |text: &str, from: u64| {
        let word = |(i, w): (u64, &str)| Heard {
            text: w.into(),
            at: from + 200 * i,
        };
        Input::Window((0..).zip(text.split(' ')).map(word).collect())
    };
    let zero = Instant::now();
    // Settings that nobody can choose: a sum runs over at the second word, in a build with checks.
    let broken = ReaderConfig {
        end: usize::MAX,
        ..ReaderConfig::default()
    };
    let mut c = Conductor::new(vec![song], whole(broken));
    c.anchor(0, 0, zero, false);
    let b = Booth {
        conductor: Mutex::new(Some(c)),
        ..Booth::default()
    };
    let run = Run::new(&b, true, At::Never, Press::F20);
    let (_, flag) = b.sessions.begin(|| Ok(())).unwrap();
    let hear = |input: &Input, ms_after: u64| {
        let mut c = b.conductor.blocking_lock();
        c.as_mut().unwrap().apply(input, zero + ms(ms_after))
    };
    let first = sung("alpha bravo charlie delta echo foxtrot", 0);
    let ended = listen::caught(&flag, || {
        hear(&first, 1200);
        false
    });
    assert_eq!(ended, (true, true));
    assert!(start::end(&run, &flag, ended, PassTimes::of(&mut [])));
    let place = b
        .conductor
        .blocking_lock()
        .as_ref()
        .unwrap()
        .current_index();
    assert_eq!(place, 0, "it keeps its place");
    // A new session, whose stream counts from 0 again.
    let next = hear(&sung("golf hotel india juliet kilo lima", 9000), 10_200);
    assert!(
        matches!(
            next,
            Action::Goto {
                global_index: 1,
                ..
            }
        ),
        "the reader is gone"
    );
}
