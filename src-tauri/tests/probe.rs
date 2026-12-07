//! T-03: the presenter probe (`voxxa_lib::position::probe`) on a paused clock (`tokio::time::pause`
//! through `start_paused`). A stub line answers as the test scripts it; a stub sink records what the
//! app's sink would do (the flag event, the `status` line, STOP, the short hold) and writes the hold
//! and STOP into a real `Sent`. No app, no network, no FreeShow. The flags' words are T-33's: the
//! tests read `kind`, `cause`, `action` and the length limits only.

use async_trait::async_trait;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration, Instant};
use voxxa_lib::flags::{Flag, MAX_DETAIL, MAX_TEXT};
use voxxa_lib::position::probe::{self, Sink};
use voxxa_lib::position::{PingError, Pinger};
use voxxa_lib::{
    drive, Action, Capabilities, CtlError, PresentationController, PresenterConfig, PresenterKind,
    PresenterState, Sent,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// What the stub app does with an ask.
#[derive(Clone, Copy, Debug)]
enum App {
    /// Answers after this many milliseconds.
    Answers(u64),
    /// Never answers: the ask gives up at its 750 ms.
    Hangs,
    Refuses,
    Auth,
    Status,
}

/// The stub line: each ask takes the next scripted answer, the last one repeating.
struct Line {
    script: Mutex<Vec<App>>,
    local: bool,
    /// How many asks it has had.
    asks: Mutex<usize>,
}

impl Line {
    fn new(first: App, local: bool) -> Line {
        Line {
            script: Mutex::new(vec![first]),
            local,
            asks: Mutex::new(0),
        }
    }
    fn set(&self, script: &[App]) {
        *self.script.lock().unwrap() = script.to_vec();
    }
}

#[async_trait]
impl Pinger for Line {
    async fn ping(&self) -> Result<(), PingError> {
        *self.asks.lock().unwrap() += 1;
        let app = {
            let mut script = self.script.lock().unwrap();
            if script.len() > 1 {
                script.remove(0)
            } else {
                script[0]
            }
        };
        match app {
            App::Answers(n) => {
                sleep(ms(n)).await;
                Ok(())
            }
            App::Hangs => {
                sleep(ms(750)).await;
                Err(PingError::Timeout)
            }
            App::Refuses => Err(PingError::Refused),
            App::Auth => Err(PingError::Auth),
            App::Status => Err(PingError::Status),
        }
    }
    fn local(&self) -> bool {
        self.local
    }
}

/// What the app's sink would have done, in order.
#[derive(Clone, Debug, PartialEq)]
enum Did {
    /// The session's flag clear (T-33's), sent as the probe starts.
    Begin,
    Flag(Flag),
    Log(&'static str, Option<u8>),
    Stop,
    Hold(bool),
}

/// The stub sink: each call recorded with its time; STOP and the hold written into `sent`.
#[derive(Clone)]
struct Rec {
    did: Arc<Mutex<Vec<(Instant, Did)>>>,
    sent: Arc<tokio::sync::Mutex<Sent>>,
}

impl Rec {
    fn push(&self, did: Did) {
        self.did.lock().unwrap().push((Instant::now(), did));
    }
    /// What was done at or after `t`, and when.
    fn since(&self, t: Instant) -> Vec<(Instant, Did)> {
        let did = self.did.lock().unwrap();
        did.iter().filter(|(at, _)| *at >= t).cloned().collect()
    }
    /// What was done at or after `t`, in order.
    fn done(&self, t: Instant) -> Vec<Did> {
        self.since(t).into_iter().map(|(_, d)| d).collect()
    }
}

#[async_trait]
impl Sink for Rec {
    fn begin(&mut self) {
        self.push(Did::Begin);
    }
    async fn stop(&mut self) {
        self.sent.lock().await.follow(3);
        self.push(Did::Stop);
    }
    fn log(&mut self, state: &'static str, reason_code: Option<u8>) {
        self.push(Did::Log(state, reason_code));
    }
    fn flag(&mut self, flag: Flag) {
        self.push(Did::Flag(flag));
    }
    fn hold(&mut self, on: bool) {
        self.sent.try_lock().unwrap().hold_unsure(on);
        self.push(Did::Hold(on));
    }
}

/// No FreeShow among the running processes.
fn nothing_running() -> Vec<String> {
    vec![r"C:\Windows\explorer.exe".into()]
}

/// A probe running against one stub line on this PC (`local`) or another computer.
struct Probe {
    line: Arc<Line>,
    rec: Rec,
    run: Arc<AtomicBool>,
    task: tokio::task::JoinHandle<()>,
    start: Instant,
}

fn start(local: bool, first: App, paths: fn() -> Vec<String>) -> Probe {
    let line = Arc::new(Line::new(first, local));
    let rec = Rec {
        did: Arc::default(),
        sent: Arc::default(),
    };
    let run = Arc::new(AtomicBool::new(true));
    let (asked, mut sink, running) = (line.clone(), rec.clone(), run.clone());
    let task = tokio::spawn(async move {
        let target = move || Some((asked.clone() as Arc<dyn Pinger>, "FreeShow"));
        probe::watch(target, paths, &mut sink, &running).await;
    });
    Probe {
        line,
        rec,
        run,
        task,
        start: Instant::now(),
    }
}

impl Probe {
    /// Three answered asks (the probe's at 1, 2 and 3 s), then the app does `then` from 1 ms after
    /// the third answer: the worst start for a hang (T-03 § 3 Timing). Returns that moment.
    async fn after_three_answers(&self, then: &[App]) -> Instant {
        while *self.line.asks.lock().unwrap() < 3 {
            sleep(ms(1)).await;
        }
        sleep(ms(1)).await;
        self.line.set(then);
        Instant::now()
    }
}

/// The `presenter_lost` flags' causes, the STOPs and the `presenter_lost` lines in `did`.
fn losses(did: &[(Instant, Did)]) -> (Vec<&'static str>, usize, Vec<Option<u8>>) {
    let causes = (did.iter())
        .filter_map(|(_, d)| match d {
            Did::Flag(f) if f.kind == "presenter_lost" => f.cause,
            _ => None,
        })
        .collect();
    let stops = did.iter().filter(|(_, d)| *d == Did::Stop).count();
    let lines = (did.iter())
        .filter_map(|(_, d)| match d {
            Did::Log("presenter_lost", code) => Some(*code),
            _ => None,
        })
        .collect();
    (causes, stops, lines)
}

/// Was everything in `did` done by `deadline`?
fn by(did: &[(Instant, Did)], deadline: Instant) -> bool {
    did.iter().all(|(at, _)| *at <= deadline)
}

/// When each thing in `did` was done, in ms after `t`.
fn times(did: &[(Instant, Did)], t: Instant) -> Vec<u128> {
    did.iter().map(|(at, _)| (*at - t).as_millis()).collect()
}

/// Every flag inside T-33's limits, with no action on a loss.
fn within_limits(did: &[(Instant, Did)]) {
    for (_, d) in did {
        if let Did::Flag(f) = d {
            assert!(f.text.chars().count() <= MAX_TEXT, "{}", f.kind);
            let detail = f.detail.as_deref().unwrap_or_default();
            assert!(detail.chars().count() <= MAX_DETAIL, "{}", f.kind);
            if f.kind == "presenter_lost" {
                assert_eq!(f.action, None);
            }
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_refusal_here_with_no_freeshow_running_reads_closed_within_1_s() {
    // FD-42: refused on this PC and no FreeShow process: `closed`, reason 1. Manual, its line and
    // its flag come within 1 s, once each.
    let p = start(true, App::Answers(0), nothing_running);
    let t = p.after_three_answers(&[App::Refuses]).await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["closed"], 1, vec![Some(1)]));
    assert!(by(&did, t + ms(1000)), "{:?}", times(&did, t));
    within_limits(&did);
    assert_eq!(p.rec.sent.lock().await.following(), 2, "Manual");
}

/// FreeShow among the running processes (another program too); a Windows path's case can differ.
fn freeshow_running() -> Vec<String> {
    vec![
        r"C:\Windows\explorer.exe".into(),
        r"C:\Program Files\FreeShow\freeshow.EXE".into(),
    ]
}

#[tokio::test(start_paused = true)]
async fn a_refusal_here_with_freeshow_running_reads_closed_then_moved_with_one_stop() {
    // FD-42, T03-R6: Manual and `closed` come first; the process list, read off the tick, finds
    // FreeShow running at the first refusal and still at the next, so the cause moves to `moved`
    // (its port changed or its API was turned off) within 2 s (booth line 4): two flags, two
    // lines, one STOP; further refusals say nothing new.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Refuses]).await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(
        losses(&did),
        (vec!["closed", "moved"], 1, vec![Some(1), Some(4)])
    );
    assert!(by(&did, t + ms(2000)), "{:?}", times(&did, t));
    within_limits(&did);
}

/// Set when the one test that reads it lets the operator reopen FreeShow.
static REOPENED: AtomicBool = AtomicBool::new(false);

fn freeshow_once_reopened() -> Vec<String> {
    match REOPENED.load(SeqCst) {
        true => freeshow_running(),
        false => nothing_running(),
    }
}

#[tokio::test(start_paused = true)]
async fn a_closed_freeshow_starting_again_stays_closed_until_it_answers() {
    // Booth line 3 (review): FreeShow closes mid-song, `closed`. The operator reopens it, and its
    // process runs before its API listens, so the asks are still refused while FreeShow runs.
    // That is no `moved`: one flag, one line with reason 1, then `presenter_back` when it answers.
    let p = start(true, App::Answers(0), freeshow_once_reopened);
    let t = p.after_three_answers(&[App::Refuses]).await;
    sleep(ms(3000)).await;
    REOPENED.store(true, SeqCst);
    sleep(ms(4000)).await;
    p.line.set(&[App::Answers(0)]);
    sleep(ms(1500)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["closed"], 1, vec![Some(1)]));
    let back = Did::Log("presenter_back", None);
    assert_eq!(did.iter().filter(|(_, d)| *d == back).count(), 1);
}

/// How many times the one test that reads it has read the process list.
static LISTED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// FreeShow quitting: its processes still listed at the first read, after its port has closed.
fn freeshow_quitting() -> Vec<String> {
    match LISTED.fetch_add(1, SeqCst) {
        0 => freeshow_running(),
        _ => nothing_running(),
    }
}

#[tokio::test(start_paused = true)]
async fn a_freeshow_whose_processes_outlive_its_port_on_quit_reads_closed_only() {
    // Review: a quitting FreeShow can list its processes for a moment after its API port has
    // closed. Seen at one refusal only, that is no `moved`: one flag, one line, reason 1, one STOP.
    let p = start(true, App::Answers(0), freeshow_quitting);
    let t = p.after_three_answers(&[App::Refuses]).await;
    sleep(ms(5000)).await;
    assert_eq!(losses(&p.rec.since(t)), (vec!["closed"], 1, vec![Some(1)]));
}

/// Set when the one test that reads it lets FreeShow quit.
static QUIT: AtomicBool = AtomicBool::new(false);

fn freeshow_until_it_quits() -> Vec<String> {
    match QUIT.load(SeqCst) {
        true => nothing_running(),
        false => freeshow_running(),
    }
}

#[tokio::test(start_paused = true)]
async fn a_moved_freeshow_that_then_quits_reads_closed_with_no_second_stop() {
    // A change of cause while lost (T-03 § 3): one more flag and one more line, never a second STOP.
    let p = start(true, App::Answers(0), freeshow_until_it_quits);
    let t = p.after_three_answers(&[App::Refuses]).await;
    sleep(ms(3000)).await;
    QUIT.store(true, SeqCst);
    sleep(ms(3000)).await;
    let (causes, stops, lines) = losses(&p.rec.since(t));
    assert_eq!(causes, ["closed", "moved", "closed"]);
    assert_eq!((stops, lines), (1, vec![Some(1), Some(4), Some(1)]));
}

#[tokio::test(start_paused = true)]
async fn a_401_reads_password_within_1_s() {
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Auth]).await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["password"], 1, vec![Some(2)]));
    assert!(by(&did, t + ms(1000)), "{:?}", times(&did, t));
    within_limits(&did);
}

#[tokio::test(start_paused = true)]
async fn another_status_reads_frozen_at_once_with_no_short_hold() {
    // FD-42: a status other than 200, 204 or 401 is one-shot `frozen`; only a timeout sets the
    // short hold and asks again.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Status]).await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["frozen"], 1, vec![Some(3)]));
    assert!(by(&did, t + ms(1000)), "{:?}", times(&did, t));
    assert_eq!(holds(&did), Vec::<bool>::new());
}

#[tokio::test(start_paused = true)]
async fn another_status_on_another_computer_reads_frozen_too() {
    // FD-42: the app answered, so the network is up: `unreachable` is for a refusal or two
    // timeouts there only.
    let p = start(false, App::Answers(0), nothing_running);
    let t = p.after_three_answers(&[App::Status]).await;
    sleep(ms(2000)).await;
    assert_eq!(losses(&p.rec.since(t)), (vec!["frozen"], 1, vec![Some(3)]));
}

#[tokio::test(start_paused = true)]
async fn a_refusal_on_another_computer_reads_unreachable_within_1_s() {
    // FD-42: the process list says nothing about another computer, so a refusal there is
    // `unreachable` (closed, asleep, off the network or on a new address), FreeShow running here
    // or not.
    let p = start(false, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Refuses]).await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["unreachable"], 1, vec![Some(5)]));
    assert!(by(&did, t + ms(1000)), "{:?}", times(&did, t));
    within_limits(&did);
}

/// The short hold's writes in `did`, in order.
fn holds(did: &[(Instant, Did)]) -> Vec<bool> {
    (did.iter())
        .filter_map(|(_, d)| match d {
            Did::Hold(on) => Some(*on),
            _ => None,
        })
        .collect()
}

#[tokio::test(start_paused = true)]
async fn two_timeouts_in_a_row_here_read_frozen_within_2_5_s_under_the_short_hold() {
    // T-03 § 3 Timing (Amendment 2, FA-102): the first timeout sets the short hold and the second
    // ask goes at once; the second timeout is the loss, `frozen` on this PC, by t + 2.5 s (1 s +
    // 2 x 750 ms) with no send in flight. The hold stays on under STOP.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Hangs]).await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["frozen"], 1, vec![Some(3)]));
    assert!(by(&did, t + ms(2500)), "{:?}", times(&did, t));
    assert_eq!(holds(&did), [true], "on at the first timeout, kept");
    assert_eq!(did[0].1, Did::Hold(true), "the hold first");
    within_limits(&did);
}

#[tokio::test(start_paused = true)]
async fn one_slow_answer_here_is_no_loss_and_the_answer_lifts_the_hold() {
    // Amendment 2: one timeout, then an answer on the second ask: no STOP, no line, no flag; the
    // short hold covered that one ask only.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p
        .after_three_answers(&[App::Hangs, App::Answers(300), App::Answers(0)])
        .await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec![], 0, vec![]));
    assert_eq!(holds(&did), [true, false]);
    assert_eq!(did.len(), 2, "nothing else: {:?}", times(&did, t));
}

#[tokio::test(start_paused = true)]
async fn on_another_computer_one_slow_answer_is_no_loss_and_two_timeouts_read_unreachable() {
    // Open point 7, settled at the close-out (the founder's decision 1): a remote timeout follows
    // the same two-in-a-row rule under the short hold, and two in a row read `unreachable` by
    // t + 2.5 s.
    let p = start(false, App::Answers(0), freeshow_running);
    let t = p
        .after_three_answers(&[App::Hangs, App::Answers(300), App::Answers(0)])
        .await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec![], 0, vec![]), "one slow answer");
    assert_eq!(holds(&did), [true, false]);
    let t = Instant::now() + ms(1);
    sleep(ms(1)).await;
    p.line.set(&[App::Hangs]);
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["unreachable"], 1, vec![Some(5)]));
    assert!(by(&did, t + ms(2500)), "{:?}", times(&did, t));
    assert_eq!(holds(&did), [true], "on at the first timeout, kept");
}

#[tokio::test(start_paused = true)]
async fn the_app_back_after_a_loss_says_so_flag_first_and_voxxa_stays_in_manual() {
    // Close-out (decision 2: the flag first): two timeouts in a row are the loss, the hold on from
    // the first; then the app answers: the `presenter_back` flag with Start Listening, then its
    // line, then the hold's lift. STOP stays on: voxxa never restarts by itself (reading 2, T-37).
    // Ten more answers say nothing.
    let p = start(true, App::Answers(0), freeshow_running);
    p.after_three_answers(&[App::Hangs]).await;
    sleep(ms(3000)).await;
    let t = Instant::now();
    p.line.set(&[App::Answers(0)]);
    sleep(ms(1500)).await;
    let back = p.rec.done(t);
    let [Did::Flag(flag), Did::Log("presenter_back", None), Did::Hold(false)] = &back[..] else {
        panic!("not the flag, the line, then the lift: {back:?}");
    };
    assert_eq!(
        (flag.kind, flag.cause, flag.action),
        ("presenter_back", None, Some("listen"))
    );
    within_limits(&p.rec.since(t));
    assert_eq!(p.rec.sent.lock().await.following(), 2, "still Manual");
    let quiet = Instant::now();
    sleep(ms(10_000)).await;
    assert_eq!(p.rec.since(quiet), [], "ten more answers say nothing");
}

/// A presenter that records each slide it is sent (ProPresenter-like: goto, a name it reports).
struct Fake {
    calls: Mutex<Vec<u32>>,
}

#[async_trait]
impl PresentationController for Fake {
    fn kind(&self) -> PresenterKind {
        PresenterKind::ProPresenter7Rest
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities::FULL
    }
    fn is_connected(&self) -> bool {
        true
    }
    async fn connect(&mut self, _: PresenterConfig) -> Result<(), CtlError> {
        Ok(())
    }
    async fn disconnect(&mut self) -> Result<(), CtlError> {
        Ok(())
    }
    async fn next_slide(&self) -> Result<(), CtlError> {
        Err(CtlError::Unsupported("next"))
    }
    async fn prev_slide(&self) -> Result<(), CtlError> {
        Err(CtlError::Unsupported("prev"))
    }
    async fn goto_slide(&self, index: u32) -> Result<(), CtlError> {
        self.calls.lock().unwrap().push(index);
        Ok(())
    }
    async fn current_state(&self) -> Result<PresenterState, CtlError> {
        let name = Some("Alpha Hymn".to_string());
        Ok(PresenterState {
            presentation_name: name,
            ..Default::default()
        })
    }
}

/// The conductor's Goto to slide `slide` of the one placeholder song.
fn goto(slide: usize) -> Action {
    Action::Goto {
        song_index: 0,
        slide_in_song: slide,
        global_index: slide,
        slide_text: String::new(),
        next_slide_text: None,
        song_title: "Alpha Hymn".into(),
    }
}

#[tokio::test(start_paused = true)]
async fn a_first_timeout_holds_the_next_conductor_move_until_the_ask_that_decides() {
    // Round 6, item 1 (FA-102): between a first timeout and the ask that decides, a conductor Goto
    // is refused and nothing reaches the app; the answer lifts the hold and the same Goto goes.
    let p = start(true, App::Answers(0), freeshow_running);
    let fake = Fake {
        calls: Mutex::default(),
    };
    let sent = &p.rec.sent;
    fire(&fake, sent, 0).await.unwrap();
    // The asks: 4.000 s times out at 4.750, the second answers at 5.050.
    p.after_three_answers(&[App::Hangs, App::Answers(300), App::Answers(0)])
        .await;
    sleep(ms(4800 - 3001)).await;
    assert!(fire(&fake, sent, 1).await.is_err());
    assert_eq!(*fake.calls.lock().unwrap(), [0], "none under the hold");
    sleep(ms(300)).await;
    assert_eq!(holds(&p.rec.since(p.start)), [true, false]);
    fire(&fake, sent, 1).await.unwrap();
    assert_eq!(*fake.calls.lock().unwrap(), [0, 1], "lifted: it goes");
}

#[tokio::test(start_paused = true)]
async fn the_flag_and_its_line_go_out_at_once_and_stop_waits_for_a_send_in_flight() {
    // Round 6, item 2 ("show delay notice asap"): a voxxa send holds the `Sent` lock when the
    // probe decides. The flag and the `presenter_lost` line go out at once; STOP waits for the
    // lock and lands when the send returns; the send is never cancelled.
    let p = start(true, App::Answers(0), nothing_running);
    let fake = Arc::new(Fake {
        calls: Mutex::default(),
    });
    let gate = Arc::new(tokio::sync::Notify::new());
    let t = p.after_three_answers(&[App::Refuses]).await;
    let (sent, send_fake, send_gate) = (p.rec.sent.clone(), fake.clone(), gate.clone());
    let send = tokio::spawn(async move {
        let mut sent = sent.lock().await;
        drive(&*send_fake, &mut sent, &goto(2), false, false, None).await?;
        send_gate.notified().await; // the app is slow to answer this send
        Ok::<(), CtlError>(())
    });
    sleep(ms(1500)).await;
    let lost = Did::Log("presenter_lost", Some(1));
    let said = matches!(&p.rec.done(t)[..], [Did::Flag(_), line] if *line == lost);
    let early = losses(&p.rec.since(t));
    assert!(said, "the flag and the line, and no STOP yet: {early:?}");
    gate.notify_one();
    send.await.unwrap().unwrap();
    sleep(ms(10)).await;
    assert_eq!(losses(&p.rec.since(t)).1, 1, "STOP once the send returned");
    assert_eq!(*fake.calls.lock().unwrap(), [2], "the send went");
    assert_eq!(p.rec.sent.lock().await.following(), 2);
}

#[tokio::test(start_paused = true)]
async fn the_sessions_flag_clear_goes_out_before_the_probe_asks_and_only_then() {
    // FD-44 (review): a session start clears `presenter_lost`. The probe sends that clear itself,
    // once, before its first ask, so the clear can never drop a flag this session's probe raised
    // (Simple mode's status poll could see the session only after the probe's first flag).
    let p = start(true, App::Refuses, nothing_running);
    sleep(ms(1500)).await;
    let did = p.rec.done(p.start);
    assert_eq!(did.first(), Some(&Did::Begin), "{did:?}");
    assert_eq!(did.iter().filter(|d| **d == Did::Begin).count(), 1);
    assert_eq!(
        losses(&p.rec.since(p.start)),
        (vec!["closed"], 1, vec![Some(1)])
    );
}

#[tokio::test(start_paused = true)]
async fn off_ends_the_probe_and_it_says_nothing_more() {
    // § 4 "Off during a loss": the probe exits with the session's run flag and emits nothing
    // more; its exit only lifts the hold. Off here comes while it waits for its next ask.
    let p = start(true, App::Answers(0), nothing_running);
    let t = p.after_three_answers(&[App::Refuses]).await;
    p.run.store(false, SeqCst);
    p.task.await.unwrap();
    assert_eq!(p.rec.done(t), [Did::Hold(false)]);
}

#[tokio::test(start_paused = true)]
async fn off_during_the_second_ask_says_nothing_of_its_answer() {
    // Off between a first timeout (4.750 s) and the second ask's (5.500 s): no `frozen` after Off.
    let p = start(true, App::Answers(0), nothing_running);
    let t = p.after_three_answers(&[App::Hangs]).await;
    sleep(ms(4800 - 3001)).await;
    p.run.store(false, SeqCst);
    p.task.await.unwrap();
    assert_eq!(p.rec.done(t), [Did::Hold(true), Did::Hold(false)]);
}

#[tokio::test(start_paused = true)]
async fn an_app_with_nothing_to_ask_is_skipped_and_a_reconnected_line_is_asked_next_tick() {
    // § 3 "Why its own HTTP client": a keys-only app has no line (`pinger()` is `None`), so the
    // probe asks nothing; after a reconnect in Manual it asks the new app's line from its next tick.
    let line = Arc::new(Line::new(App::Refuses, true));
    let connected = Arc::new(AtomicBool::new(false));
    let rec = Rec {
        did: Arc::default(),
        sent: Arc::default(),
    };
    let (asked, now, mut sink) = (line.clone(), connected.clone(), rec.clone());
    tokio::spawn(async move {
        let target = move || {
            let line = asked.clone() as Arc<dyn Pinger>;
            now.load(SeqCst).then_some((line, "FreeShow"))
        };
        probe::watch(target, nothing_running, &mut sink, &AtomicBool::new(true)).await;
    });
    sleep(ms(5500)).await;
    let did = rec.done(Instant::now() - ms(5500));
    assert_eq!(did, [Did::Begin], "nothing to ask, only the clear");
    connected.store(true, SeqCst);
    let t = Instant::now();
    sleep(ms(1000)).await;
    assert_eq!(losses(&rec.since(t)), (vec!["closed"], 1, vec![Some(1)]));
}

/// The conductor fires a Goto to `slide` through `drive`, as the listening loop does.
async fn fire(fake: &Fake, sent: &tokio::sync::Mutex<Sent>, slide: usize) -> Result<(), CtlError> {
    let mut sent = sent.lock().await;
    drive(fake, &mut sent, &goto(slide), false, false, None).await
}

#[tokio::test(start_paused = true)]
async fn a_loss_keeps_the_short_hold_until_an_answer_and_the_probes_exit_lifts_it() {
    // Round 6, item 1: two timeouts are the loss and the hold stays under STOP; Off ends the
    // probe, and its exit lifts the hold, so no session starts held. It says nothing more.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Hangs]).await;
    sleep(ms(5000)).await;
    assert_eq!(holds(&p.rec.since(t)), [true], "kept under STOP");
    let off = Instant::now();
    p.run.store(false, SeqCst);
    p.task.await.unwrap();
    assert_eq!(p.rec.done(off), [Did::Hold(false)], "the lift only");
    let mut sent = p.rec.sent.lock().await;
    sent.follow(4);
    assert!(!sent.held(), "the next session starts with no hold");
}
