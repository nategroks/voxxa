//! The presenter probe (`voxxa_lib::position::probe`) on a paused clock (`tokio::time::pause`
//! through `start_paused`). A stub line answers as the test scripts it; a stub sink records what the
//! app's sink would do (the flag event, the `status` line, STOP, the short hold) and writes the hold
//! and STOP into a real `Sent`. No app, no network, no FreeShow. The
//! tests read the flags' `kind`, `cause`, `action` and the length limits only.

use async_trait::async_trait;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use tokio::time::{sleep, Duration, Instant};
use voxxa_lib::flags::{Flag, MAX_DETAIL, MAX_TEXT};
use voxxa_lib::position::probe::{self, Sink};
use voxxa_lib::position::{self, Answer, PingError, Pinger};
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
    /// Answers at once, and its record saw a move made in the app.
    Moved,
    /// Answers at once, the check's failed read answered (with this mark count).
    Reread(u32),
    /// An ask that failed during a voxxa send: it gives up at its 750 ms and says nothing.
    Skipped,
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
    async fn ping(&self) -> Result<Answer, PingError> {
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
                Ok(Answer::default())
            }
            App::Hangs => {
                sleep(ms(750)).await;
                Err(PingError::Timeout)
            }
            App::Refuses => Err(PingError::Refused),
            App::Auth => Err(PingError::Auth),
            App::Status => Err(PingError::Status),
            App::Moved => Ok(Answer {
                moved: true,
                reread: None,
            }),
            App::Reread(count) => Ok(Answer {
                moved: false,
                reread: Some(count),
            }),
            App::Skipped => {
                sleep(ms(750)).await;
                Err(PingError::Skipped)
            }
        }
    }
    fn local(&self) -> bool {
        self.local
    }
}

/// What the app's sink would have done, in order.
#[derive(Clone, Debug, PartialEq)]
enum Did {
    /// The session's flag clear, sent as the probe starts.
    Begin,
    Flag(Flag),
    Log(&'static str, Option<u8>),
    Stop,
    Hold(bool),
    /// A move made in the app, sent to Manual.
    Moved,
    /// The check's hold offered back, with its mark count.
    Reread(u32),
}

/// The stub sink: each call recorded with its time; STOP and the hold written into `sent`, the
/// hold with the ticket `begin` takes, as the app's sink does.
#[derive(Clone)]
struct Rec {
    did: Arc<Mutex<Vec<(Instant, Did)>>>,
    sent: Arc<tokio::sync::Mutex<Sent>>,
    ticket: u32,
    /// listening-loop sends that got no reply in time, not yet taken by the probe.
    marks: Arc<Mutex<usize>>,
    /// The app's own ticket and mark (`position::take_ticket`, `take_mark`) in place of
    /// `marks`. They are process statics, so only a test that holds `STATICS` sets this.
    statics: bool,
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
    async fn begin(&mut self) {
        let mut sent = self.sent.lock().await;
        self.ticket = match self.statics {
            true => position::take_ticket(&mut sent),
            false => sent.unsure_ticket(),
        };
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
        self.sent.try_lock().unwrap().hold_unsure(self.ticket, on);
        self.push(Did::Hold(on));
    }
    async fn moved(&mut self) {
        self.sent.lock().await.follow(3);
        self.push(Did::Moved);
    }
    async fn reread(&mut self, count: u32) {
        self.push(Did::Reread(count));
    }
    fn marked(&mut self) -> bool {
        if self.statics {
            return position::take_mark();
        }
        let mut marks = self.marks.lock().unwrap();
        let marked = *marks > 0;
        *marks = marks.saturating_sub(1);
        marked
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
    start_on(Arc::default(), local, first, paths)
}

/// A probe on a given `Sent`: two sessions' probes share the app's one.
fn start_on(
    sent: Arc<tokio::sync::Mutex<Sent>>,
    local: bool,
    first: App,
    paths: fn() -> Vec<String>,
) -> Probe {
    launch(sent, local, first, paths, false)
}

/// A probe on this PC, FreeShow running, whose sink takes the app's own ticket and mark:
/// only a test that holds `STATICS` starts one.
fn start_app(sent: Arc<tokio::sync::Mutex<Sent>>, first: App) -> Probe {
    launch(sent, true, first, freeshow_running, true)
}

fn launch(
    sent: Arc<tokio::sync::Mutex<Sent>>,
    local: bool,
    first: App,
    paths: fn() -> Vec<String>,
    statics: bool,
) -> Probe {
    let line = Arc::new(Line::new(first, local));
    let rec = Rec {
        did: Arc::default(),
        sent,
        ticket: 0,
        marks: Arc::default(),
        statics,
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
    /// the third answer: the worst start for a hang. Returns that moment.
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

/// Every flag inside the limits, with no action on a loss.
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
    // Refused on this PC and no FreeShow process: `closed`, reason 1. Manual, its line and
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
    // Manual and `closed` come first; the process list, read off the tick, finds
    // FreeShow running at the first refusal and still at the next, so the cause moves to `moved`
    // (its port changed or its API was turned off) within 2 s: two flags, two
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
    // FreeShow closes mid-song, `closed`. The operator reopens it, and its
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
    // A quitting FreeShow can list its processes for a moment after its API port has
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
    // A change of cause while lost: one more flag and one more line, never a second STOP.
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
    // A status other than 200, 204 or 401 is one-shot `frozen`; only a timeout sets the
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
    // The app answered, so the network is up: `unreachable` is for a refusal or two
    // timeouts there only.
    let p = start(false, App::Answers(0), nothing_running);
    let t = p.after_three_answers(&[App::Status]).await;
    sleep(ms(2000)).await;
    assert_eq!(losses(&p.rec.since(t)), (vec!["frozen"], 1, vec![Some(3)]));
}

#[tokio::test(start_paused = true)]
async fn a_refusal_on_another_computer_reads_unreachable_within_1_s() {
    // The process list says nothing about another computer, so a refusal there is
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
    // The first timeout sets the short hold and the second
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
    // One timeout, then an answer on the second ask: no STOP, no line, no flag; the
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
    // A remote timeout follows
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
    // The flag first: two timeouts in a row are the loss, the hold on from
    // the first; then the app answers: the `presenter_back` flag with the big button, then its
    // line, then the hold's lift. STOP stays on: voxxa never restarts by itself.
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
    // Between a first timeout and the ask that decides, a conductor Goto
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
    // A voxxa send holds the `Sent` lock when the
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
    // A session start clears `presenter_lost`. The probe sends that clear itself,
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
    // The probe exits with the session's run flag and emits nothing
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

/// How many times the one test that reads it has read the process list.
static STOP_WAIT_READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn nothing_running_counted() -> Vec<String> {
    STOP_WAIT_READS.fetch_add(1, SeqCst);
    nothing_running()
}

#[tokio::test(start_paused = true)]
async fn off_while_stop_waits_for_a_send_ends_the_probe_as_stop_lands() {
    // Off while the loss's STOP waits for a voxxa send in
    // flight. STOP lands when the send returns, and the probe ends there: no process read, no
    // further flag or line, and its exit lifts the hold at once, not a tick later.
    let p = start(true, App::Answers(0), nothing_running_counted);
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
    assert_eq!(losses(&p.rec.since(t)), (vec!["closed"], 0, vec![Some(1)]));
    let off = Instant::now();
    p.run.store(false, SeqCst);
    gate.notify_one();
    send.await.unwrap().unwrap();
    sleep(ms(10)).await;
    assert_eq!(
        p.rec.done(off),
        [Did::Stop, Did::Hold(false)],
        "STOP, then the exit"
    );
    assert_eq!(STOP_WAIT_READS.load(SeqCst), 0, "no process read after Off");
}

/// How many times the one test that reads it has read the process list, and whether it has let
/// the blocked read return.
static GATED_READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static RELEASED: AtomicBool = AtomicBool::new(false);

/// FreeShow running; the second read blocks until the test lets it return: a slow process list.
fn freeshow_slow_at_the_second_read() -> Vec<String> {
    if GATED_READS.fetch_add(1, SeqCst) == 1 {
        while !RELEASED.load(SeqCst) {
            std::thread::sleep(ms(1));
        }
    }
    freeshow_running()
}

/// Lets the blocked read return when the test ends, even on a failed assert, so the runtime's
/// shutdown never waits on it.
struct Release;

impl Drop for Release {
    fn drop(&mut self) {
        RELEASED.store(true, SeqCst);
    }
}

/// Runs the probes until `done` holds, the clock still. While a process read runs on its blocking
/// thread, the paused clock does not move by itself; the test moves it with `advance`.
async fn until(done: impl Fn() -> bool) {
    let real = std::time::Instant::now();
    while !done() {
        assert!(real.elapsed() < ms(10_000), "the probes never got there");
        tokio::task::yield_now().await;
    }
}

#[tokio::test(start_paused = true)]
async fn off_during_a_slow_process_read_then_songs_leaves_the_new_sessions_hold_alone() {
    // The old session's probe is lost under the short hold (a timeout, then a refusal)
    // and reads the process list at its next refusal; Off comes during that slow read, then
    // Songs (the start's re-arm). The new session starts with no short hold, its first timeout
    // sets one, and the old probe's late exit leaves it set; after Off the old probe says nothing.
    let _release = Release;
    let sent = Arc::<tokio::sync::Mutex<Sent>>::default();
    let old = start_on(
        sent.clone(),
        true,
        App::Answers(0),
        freeshow_slow_at_the_second_read,
    );
    // The asks: 4.000 s times out at 4.750, the second is refused (`closed`, STOP, the first
    // read); 5.750 is refused and the second read blocks.
    old.after_three_answers(&[App::Hangs, App::Refuses]).await;
    sleep(ms(2000)).await;
    tokio::time::advance(ms(750)).await;
    until(|| GATED_READS.load(SeqCst) == 2).await;
    let off = Instant::now();
    old.run.store(false, SeqCst);
    sent.lock().await.follow(4);
    let new = start_on(sent.clone(), true, App::Hangs, nothing_running);
    until(|| new.rec.done(off).contains(&Did::Begin)).await;
    let held = sent.lock().await.held();
    assert!(!held, "the new session starts with no short hold");
    // The new session's asks: off + 1 s times out at off + 1.75 s; the second decides at 2.5 s.
    tokio::time::advance(ms(1000)).await;
    until(|| *new.line.asks.lock().unwrap() == 1).await;
    tokio::time::advance(ms(750)).await;
    until(|| *new.line.asks.lock().unwrap() == 2).await;
    assert_eq!(holds(&new.rec.since(off)), [true], "its first timeout");
    assert!(sent.lock().await.held());
    // The old probe's read returns at off + 2 s, inside the new session's short hold.
    tokio::time::advance(ms(250)).await;
    RELEASED.store(true, SeqCst);
    sleep(ms(100)).await;
    let held = sent.lock().await.held();
    assert!(held, "the old probe's late exit leaves the new hold");
    old.task.await.unwrap();
    assert_eq!(
        old.rec.done(off),
        [Did::Hold(false)],
        "after Off, nothing but its exit"
    );
}

#[tokio::test(start_paused = true)]
async fn an_app_with_nothing_to_ask_is_skipped_and_a_reconnected_line_is_asked_next_tick() {
    // A keys-only app has no line (`pinger()` is `None`), so the
    // probe asks nothing; after a reconnect in Manual it asks the new app's line from its next tick.
    let line = Arc::new(Line::new(App::Refuses, true));
    let connected = Arc::new(AtomicBool::new(false));
    let rec = Rec {
        did: Arc::default(),
        sent: Arc::default(),
        ticket: 0,
        marks: Arc::default(),
        statics: false,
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
    // Two timeouts are the loss and the hold stays under STOP; Off ends the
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

/// The hand moves sent to Manual, and the mark counts of the check's holds offered back.
fn t06(did: &[(Instant, Did)]) -> (usize, Vec<u32>) {
    let moved = did.iter().filter(|(_, d)| *d == Did::Moved).count();
    let rereads = (did.iter())
        .filter_map(|(_, d)| match d {
            Did::Reread(count) => Some(*count),
            _ => None,
        })
        .collect();
    (moved, rereads)
}

/// Listening-loop sends that got no reply in time, marked for the probe.
fn mark(p: &Probe, sends: usize) {
    *p.rec.marks.lock().unwrap() += sends;
}

#[tokio::test(start_paused = true)]
async fn a_move_made_in_the_app_puts_voxxa_in_manual_and_is_no_loss() {
    // One ask reports a move made in the app: one hand move (Manual), no loss.
    let p = start(true, App::Answers(0), nothing_running);
    let t = p.after_three_answers(&[App::Moved, App::Answers(0)]).await;
    sleep(ms(3000)).await;
    let did = p.rec.since(t);
    assert_eq!(t06(&did), (1, vec![]));
    assert_eq!(losses(&did), (vec![], 0, vec![]));
    assert_eq!(p.rec.sent.lock().await.following(), 2, "Manual");
}

#[tokio::test(start_paused = true)]
async fn a_refusal_is_a_loss_and_never_a_hand_move() {
    let p = start(true, App::Answers(0), nothing_running);
    let t = p.after_three_answers(&[App::Refuses]).await;
    sleep(ms(3000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did).1, 1, "STOP");
    assert_eq!(t06(&did), (0, vec![]));
}

#[tokio::test(start_paused = true)]
async fn an_ask_that_failed_during_a_voxxa_send_says_nothing() {
    // A timeout during voxxa's own send is skipped: no loss, no hold, no hand
    // move, and no count toward the two-timeouts rule.
    let p = start(true, App::Answers(0), nothing_running);
    let t = p
        .after_three_answers(&[App::Skipped, App::Answers(0)])
        .await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(did, [], "nothing: {:?}", times(&did, t));
}

#[tokio::test(start_paused = true)]
async fn a_skipped_ask_between_two_timeouts_is_asked_again_at_once_and_the_loss_comes_by_3_25_s() {
    // With the reconnect rule: a first timeout, a skipped ask (asked again at once), then
    // a second timeout: one loss, by t + 3.25 s (1 s + 3 x 750 ms).
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p
        .after_three_answers(&[App::Hangs, App::Skipped, App::Hangs])
        .await;
    sleep(ms(5000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["frozen"], 1, vec![Some(3)]));
    assert!(by(&did, t + ms(3250)), "{:?}", times(&did, t));
}

#[tokio::test(start_paused = true)]
async fn a_timed_out_send_counts_as_one_timeout_and_a_clean_timeout_after_it_is_the_loss() {
    // A listening-loop send with no reply in time is one timeout,
    // under the short hold; the next clean ask decides, and its timeout is the second: the loss.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Hangs, App::Answers(0)]).await;
    mark(&p, 1);
    sleep(ms(3000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["frozen"], 1, vec![Some(3)]));
    assert!(holds(&did)[0], "the hold first");
}

#[tokio::test(start_paused = true)]
async fn a_timed_out_send_then_an_answer_is_no_loss_and_lifts_the_hold() {
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p.after_three_answers(&[App::Answers(0)]).await;
    mark(&p, 1);
    sleep(ms(3000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec![], 0, vec![]));
    assert_eq!(holds(&did), [true, false]);
}

#[tokio::test(start_paused = true)]
async fn two_timed_out_sends_with_only_skipped_asks_between_are_the_loss() {
    // A mark while a timeout waits for its answer is the second timeout; skipped
    // asks in between decide nothing.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p
        .after_three_answers(&[App::Skipped, App::Answers(0)])
        .await;
    mark(&p, 2);
    sleep(ms(3000)).await;
    let did = p.rec.since(t);
    assert_eq!(losses(&did), (vec!["frozen"], 1, vec![Some(3)]));
}

#[tokio::test(start_paused = true)]
async fn a_clean_read_after_the_checks_failed_one_offers_its_hold_back_once() {
    // The line answers `reread` once: one `reread` with its mark count, no loss, no
    // hand move.
    let p = start(true, App::Answers(0), freeshow_running);
    let t = p
        .after_three_answers(&[App::Reread(7), App::Answers(0)])
        .await;
    sleep(ms(3000)).await;
    let did = p.rec.since(t);
    assert_eq!(t06(&did), (0, vec![7]));
    assert_eq!(losses(&did), (vec![], 0, vec![]));
}

/// The app's mark and wanted value are process statics: the tests that use them take
/// this first, so they run one at a time.
static STATICS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Takes `STATICS`, with no mark left, as in a process that has just started.
async fn statics() -> tokio::sync::MutexGuard<'static, ()> {
    let one = STATICS.lock().await;
    position::take_mark();
    one
}

/// A listening-loop send of the session whose loop flag is `run` got no reply in time: what
/// `after_send` does with it under the `Sent` lock.
async fn send_timed_out(sent: &tokio::sync::Mutex<Sent>, run: &AtomicBool) {
    position::send_timed_out(&mut *sent.lock().await, run);
}

#[tokio::test(start_paused = true)]
async fn a_send_timed_out_before_the_probe_took_its_ticket_holds_until_the_first_clean_answer() {
    // Songs, and a listening-loop send gets no reply in time before the probe's `begin`
    // takes the session's ticket. The short hold stays on through the probe's first second, so a
    // conductor move then is refused before any request. The first ask takes the mark as one
    // timeout and asks again at once; that answer lifts the hold.
    let _one = statics().await;
    let sent = Arc::<tokio::sync::Mutex<Sent>>::default();
    let fake = Fake {
        calls: Mutex::default(),
    };
    position::clear_mark(); // the start, as `spawn` makes it before the loop's first send
    send_timed_out(&sent, &AtomicBool::new(true)).await;
    let p = start_app(sent.clone(), App::Answers(0));
    sleep(ms(500)).await;
    let refused = fire(&fake, &sent, 1).await.is_err();
    assert!(refused, "refused in the first second");
    assert_eq!(*fake.calls.lock().unwrap(), [0; 0], "nothing goes out");
    sleep(ms(1000)).await;
    let did = p.rec.since(p.start);
    assert_eq!(holds(&did), [true, false], "counted, then lifted");
    fire(&fake, &sent, 1).await.unwrap();
    assert_eq!(*fake.calls.lock().unwrap(), [1], "lifted: it goes");
}

#[tokio::test(start_paused = true)]
async fn a_send_timed_out_before_the_probe_took_its_ticket_is_the_first_of_two_timeouts() {
    // The first ask still counts that send as one timeout, so a timeout at the ask it makes
    // at once is the loss: `frozen` by 1.75 s (1 s + 750 ms).
    let _one = statics().await;
    let sent = Arc::<tokio::sync::Mutex<Sent>>::default();
    position::clear_mark();
    send_timed_out(&sent, &AtomicBool::new(true)).await;
    let p = start_app(sent.clone(), App::Hangs);
    sleep(ms(3000)).await;
    let did = p.rec.since(p.start);
    assert_eq!(losses(&did), (vec!["frozen"], 1, vec![Some(3)]));
    assert!(by(&did, p.start + ms(1750)), "{:?}", times(&did, p.start));
}

#[tokio::test(start_paused = true)]
async fn a_session_with_no_timed_out_send_starts_with_no_short_hold() {
    // The hold starts on only for a send of this session that timed out. With none, a
    // conductor move in the probe's first second goes, and its first answer writes no hold.
    let _one = statics().await;
    let sent = Arc::<tokio::sync::Mutex<Sent>>::default();
    let fake = Fake {
        calls: Mutex::default(),
    };
    position::clear_mark();
    let p = start_app(sent.clone(), App::Answers(0));
    sleep(ms(500)).await;
    fire(&fake, &sent, 1).await.unwrap();
    assert_eq!(*fake.calls.lock().unwrap(), [1], "it goes");
    sleep(ms(1000)).await;
    let did = p.rec.since(p.start);
    assert_eq!(holds(&did), [false; 0], "no hold at its first ask");
}

#[tokio::test(start_paused = true)]
async fn a_mark_an_earlier_session_left_holds_no_new_session() {
    // A mark is its session's. An old session's send gets no reply in time and Off comes
    // before its probe asks again, so the mark is left. Songs drops it: the new session starts with
    // no short hold, and its first ask counts no timeout. A send of the old loop that returns once
    // the new session runs marks and holds nothing.
    let _one = statics().await;
    let sent = Arc::<tokio::sync::Mutex<Sent>>::default();
    position::clear_mark();
    let old = start_app(sent.clone(), App::Answers(0));
    sleep(ms(1500)).await; // its first ask answered at 1 s
    send_timed_out(&sent, &old.run).await;
    old.run.store(false, SeqCst); // Off before its next ask, at 2 s
    old.task.await.unwrap();
    position::clear_mark(); // Songs
    let new = start_app(sent.clone(), App::Answers(0));
    sleep(ms(10)).await;
    let held = sent.lock().await.held();
    assert!(!held, "the new session starts with no short hold");
    sleep(ms(1000)).await;
    let first = holds(&new.rec.since(new.start));
    assert_eq!(first, [false; 0], "its first ask counts no timeout");
    send_timed_out(&sent, &old.run).await; // the old loop's send returns late
    let held = sent.lock().await.held();
    assert!(!held, "the old loop's late send holds nothing");
    sleep(ms(1000)).await;
    let second = holds(&new.rec.since(new.start));
    assert_eq!(second, [false; 0], "and marks nothing for its second ask");
}

#[tokio::test(start_paused = true)]
async fn an_old_probe_still_asking_after_off_takes_no_mark_of_the_new_session() {
    // The old probe has a timeout pending and its next asks are skipped (a voxxa send
    // overlaps each), so it is still asking after Off. Songs, and a send of the new session gets no
    // reply in time before the new probe's `begin`. The old probe takes no mark after Off: the new
    // probe's first ask counts it and the answer lifts the hold, so the conductor's next move goes.
    let _one = statics().await;
    let sent = Arc::<tokio::sync::Mutex<Sent>>::default();
    let fake = Fake {
        calls: Mutex::default(),
    };
    position::clear_mark();
    let old = start_app(sent.clone(), App::Hangs);
    old.line
        .set(&[App::Hangs, App::Skipped, App::Skipped, App::Answers(0)]);
    // Its first ask times out at 1.75 s; skipped asks run from then to 2.5 s and to 3.25 s.
    sleep(ms(1800)).await;
    old.run.store(false, SeqCst); // Off
    position::clear_mark(); // Songs
    send_timed_out(&sent, &AtomicBool::new(true)).await;
    let new = start_app(sent.clone(), App::Answers(0));
    // The old probe asks again at 2.5 s; the new one first asks at 2.8 s.
    sleep(ms(1100)).await;
    let did = new.rec.since(new.start);
    assert_eq!(holds(&did), [true, false], "the new probe counts the mark");
    fire(&fake, &sent, 1).await.unwrap();
    assert_eq!(*fake.calls.lock().unwrap(), [1], "lifted: the move goes");
    old.task.await.unwrap();
}
