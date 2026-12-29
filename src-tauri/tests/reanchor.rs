//! The big button in Manual re-anchors on FreeShow's slide before op 4,
//! through `position::anchor::reanchor_on`, the steps the app's `reanchor` runs on the parts it
//! takes from `AppState` (which no test builds). Against the in-process FreeShow stub, with a real
//! `Conductor`, `Sent`, `Gate` and `Sessions`; op 4 is the counted `Sent::rearm`, as the app
//! applies it after the re-anchor. The set is the example's, re-sliced from the stub's shows:
//! Song A (show A, song 0, 4 slides), Song B (B, song 1, 4) and Song C with a Chorus (C, song 2, 5).

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use voxxa_lib::evidence::reader::ReaderConfig;
use voxxa_lib::flags::ManualBy;
use voxxa_lib::gate::{Following, Gate};
use voxxa_lib::listen::{Heard, Input};
use voxxa_lib::position::anchor::{
    reanchor_on, send_on, By, CANT_READ, NO_SLIDE_KNOWN, OUTSIDE_SET,
};
use voxxa_lib::position::manual::{enter_manual, step_on, take_back};
use voxxa_lib::position::{rearm_on, Answer, Baseline, HELD_MSG, STOP_FIRST};
use voxxa_lib::setsource::{install_on, rebuild_into, BuiltSet, Slot};
use voxxa_lib::{
    drive, make_controller, Action, Conductor, PresentationController, PresenterConfig,
    PresenterKind, Sent, Sessions, Setlist, SmartConfig, Song,
};

#[allow(dead_code)]
#[path = "common/freeshow_stub.rs"]
mod stub;
use stub::{State, Stub, LAYOUT_A, LAYOUT_B, LAYOUT_C, SHOW_A, SHOW_B, SHOW_C, SHOW_D};
#[path = "common/made_up.rs"]
mod made_up;
use made_up::made_up;

const PASSWORD: &str = "stub-password";
const SETLIST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../setlist.example.json");
/// No action at all from the ticks.
const NONE: [&str; 0] = [];

fn songs() -> Vec<Song> {
    let setlist: Setlist =
        serde_json::from_str(&std::fs::read_to_string(SETLIST).unwrap()).unwrap();
    setlist.setlist
}

/// The stub's output: `index` of `show`'s `layout`, or cleared (`None`).
fn put(stub: &Stub, out: Option<(&str, &str, u32)>) {
    let out = out.map(|(show, layout, index)| (show.into(), layout.into(), index));
    stub.state.lock().unwrap().out = out;
}

/// Every `get_output` past the driver's 750 ms read, or answered at once again.
fn silent(stub: &Stub, on: bool) {
    stub.state.lock().unwrap().silent = if on { usize::MAX } else { 0 };
}

/// The next jump: swallowed by a locked output, or landed and its read-back this late.
fn answers(stub: &Stub, locked: bool, late: Duration) {
    let mut state = stub.state.lock().unwrap();
    state.locked = locked;
    (state.delay, state.delay_from_move) = (late, state.moves + 1);
}

/// A booth in Manual: FreeShow connected, the set re-sliced from it, voxxa's verified jump to
/// `slide` of song 0 (adopted into the record, the conductor there), a session begun through
/// `Sessions::begin` (`old` is its run flag), then STOP.
struct Booth {
    stub: Stub,
    d: Box<dyn PresentationController>,
    set: BuiltSet,
    conductor: Mutex<Option<Conductor>>,
    sent: Mutex<Sent>,
    gate: Gate,
    sessions: Sessions,
    old: Arc<AtomicBool>,
}

impl Booth {
    async fn manual(slide: usize) -> Booth {
        let stub = Stub::start(State::with_password(PASSWORD));
        let mut d = make_controller(PresenterKind::FreeShow);
        d.connect(Booth::config(&stub)).await.unwrap();
        let set = rebuild_into(d.as_ref(), songs(), None).await;
        let mut c = Conductor::new(set.songs.clone(), SmartConfig::default());
        let now = Instant::now();
        let mut go = c.jump_to_song(0, now);
        for _ in 0..slide {
            go = c.manual_step(1, now);
        }
        let mut sent = Sent::default();
        drive(d.as_ref(), &mut sent, &go, false, false, Some(4))
            .await
            .unwrap();
        let sessions = Sessions::default();
        let (_, old) = sessions.begin(|| Ok(())).unwrap();
        sent.follow(3);
        let (conductor, sent) = (Mutex::new(Some(c)), Mutex::new(sent));
        let gate = Gate::default();
        Booth {
            stub,
            d,
            set,
            conductor,
            sent,
            gate,
            sessions,
            old,
        }
    }
    fn config(stub: &Stub) -> PresenterConfig {
        PresenterConfig {
            host: Some(stub.host()),
            port: Some(stub.port()),
            password: Some(PASSWORD.into()),
            ..Default::default()
        }
    }
    /// As the start notes it after `admit`.
    async fn noted(&self) -> u32 {
        self.sent.lock().await.stops()
    }
    async fn reanchor_at(&self, now: Instant, noted: u32) -> Result<(), String> {
        let parts = (&self.conductor, &self.sent);
        let gate = (&self.gate, &self.sessions);
        reanchor_on(self.d.as_ref(), &self.set.apps, parts, gate, (now, noted)).await
    }
    async fn reanchor(&self, noted: u32) -> Result<(), String> {
        self.reanchor_at(Instant::now(), noted).await
    }
    /// The in-place re-arm as the app runs it: the re-anchor, then the counted op 4.
    async fn rearm(&self, noted: u32) -> Result<(), String> {
        self.reanchor(noted).await?;
        let op = rearm_on(self.d.as_ref(), (&self.conductor, &self.sent), noted).await?;
        self.gate.operator(op, self.sessions.is_running());
        Ok(())
    }
    /// The conductor's slide, `Sent.global` and `Sent.song`.
    async fn at(&self) -> (usize, Option<i64>, Option<usize>) {
        let index = (self.conductor.lock().await.as_ref()).map(|c| c.current_index());
        let sent = *self.sent.lock().await;
        (index.unwrap(), sent.global, sent.song)
    }
    /// A conductor move (not the operator's) through `drive`, as `commands::dispatch` sends it.
    async fn conduct(&self, action: &Action) -> Result<(), String> {
        let mut sent = self.sent.lock().await;
        let moved = drive(self.d.as_ref(), &mut sent, action, false, false, None);
        moved.await.map_err(|e| e.to_string())
    }
    /// The conductor's next slide in its song, as a Next from the follower would send it.
    async fn next(&self) -> Action {
        let mut c = self.conductor.lock().await;
        c.as_mut().unwrap().manual_step(1, Instant::now())
    }
    /// `Sent` whole and `at()`, each under its own lock.
    async fn snapshot(&self) -> (Sent, (usize, Option<i64>, Option<usize>)) {
        let sent = *self.sent.lock().await;
        (sent, self.at().await)
    }
    /// The set-global index of `slide` of `song`.
    fn global(&self, song: usize, slide: usize) -> usize {
        let before = self.set.songs[..song].iter().map(|s| s.slides.len());
        before.sum::<usize>() + slide
    }
    /// One probe ask through the driver's line (its ticket and `seen` inside).
    async fn ask(&self) -> Answer {
        self.d.pinger().unwrap().ping().await.unwrap()
    }
    async fn asks(&self, n: usize) -> Vec<bool> {
        let mut seen = Vec::new();
        for _ in 0..n {
            seen.push(self.ask().await.moved);
        }
        seen
    }
    /// Every action but `Noop` of `n` ticks 200 ms apart from `from`, as its debug name.
    async fn ticks(&self, from: Instant, n: u32) -> Vec<String> {
        let mut cl = self.conductor.lock().await;
        let c = cl.as_mut().unwrap();
        (1..=n)
            .map(|i| c.tick(from + Duration::from_millis(200 * u64::from(i))))
            .filter(|a| !matches!(a, Action::Noop))
            .map(|a| format!("{a:?}"))
            .collect()
    }
    /// `slide` of `song` sung from `from`, 5 words every 1.5 s: the slides gone to.
    async fn sing(&self, song: usize, slide: usize, from: Instant) -> Vec<(usize, usize)> {
        let text = self.set.songs[song].slides[slide].text.clone();
        let words: Vec<&str> = text.split_whitespace().collect();
        let mut cl = self.conductor.lock().await;
        let c = cl.as_mut().unwrap();
        let mut gone = Vec::new();
        for (i, chunk) in words.chunks(5).enumerate() {
            let at = from + Duration::from_millis(1500 * (i as u64 + 1));
            if let Action::Goto {
                song_index,
                slide_in_song,
                ..
            } = c.on_transcript(&chunk.join(" "), at)
            {
                gone.push((song_index, slide_in_song));
            }
        }
        gone
    }
}

#[tokio::test]
async fn the_rearm_anchors_on_the_slide_the_operator_moved_to_in_the_same_show() {
    // voxxa left slide 1 of song 0, and the operator moved FreeShow to its slide 2. The
    // re-arm anchors there, in the conductor, `Sent` and the record, with no jump sent; the next
    // line sung moves on to slide 3, never back. The check hold ends with it, and a
    // silence clock from before the hand-back blanks nothing.
    let b = Booth::manual(1).await;
    b.sent.lock().await.mark_position_uncertain();
    silent(&b.stub, true);
    let check = b.d.refuse_if_moved(true).await;
    assert!(check.is_err(), "the check's read failed: its hold");
    silent(&b.stub, false);
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    let t0 = Instant::now();
    b.conductor.lock().await.as_mut().unwrap().on_speech(t0);
    let selects = b.stub.selects().len();
    let back = t0 + Duration::from_secs(10);
    assert_eq!(b.reanchor_at(back, b.noted().await).await, Ok(()));
    assert_eq!(b.at().await, (2, Some(2), Some(0)), "conductor, Sent");
    assert_eq!(b.stub.selects().len(), selects, "no jump sent");
    assert!(!b.sent.lock().await.position_uncertain(), "the hold ended");
    let ask = b.ask().await;
    assert_eq!(
        (ask.moved, ask.reread),
        (false, None),
        "the record holds slide 2, with no failed read left to answer"
    );
    assert_eq!(b.ticks(back, 150).await, NONE, "30 s of silence: no Blank");
    let after = back + Duration::from_secs(31);
    assert_eq!(b.sing(0, 3, after).await, [(0, 3)], "on to slide 3");
}

/// With the reader on. The room has sung slide 2, whose words are slide 0's too (a
/// chorus), the operator puts up slide 3 in FreeShow and presses the big button half a second after
/// the last word. Nothing new is sung: the windows still hold the chorus, and slide 3 stays.
#[tokio::test]
async fn words_sung_before_start_listening_never_move_the_operators_slide() {
    for reader in [None, Some(ReaderConfig::default())] {
        let b = Booth::manual(2).await;
        let words = made_up(24);
        let (chorus, t0) = (&words[..8], Instant::now());
        let at = |ms| t0 + Duration::from_millis(ms);
        // The 5 s of sound up to `ms`; the chorus ends at 10 s.
        let window = |ms: u64| {
            let said = chorus.iter().zip((8_400..).step_by(200));
            let heard = said.filter(|(_, at)| at + 5_000 >= ms);
            let heard = heard.map(|(text, at)| Heard {
                text: text.clone(),
                at,
            });
            Input::Window(heard.collect())
        };
        if let Some(c) = b.conductor.lock().await.as_mut() {
            let slides = [chorus, &words[8..16], chorus, &words[16..]];
            for (i, slide) in slides.iter().enumerate() {
                assert!(c.update_slide_text(i, slide.join(" ")));
            }
            let config = SmartConfig::default();
            c.set_config(SmartConfig { reader, ..config });
            let sung = c.apply(&window(10_000), at(10_000));
            assert!(matches!(sung, Action::Noop));
        }
        put(&b.stub, Some((SHOW_A, LAYOUT_A, 3)));
        let noted = b.noted().await;
        assert_eq!(b.reanchor_at(at(10_500), noted).await, Ok(()));
        let p = b.d.as_ref();
        let rearmed = rearm_on(p, (&b.conductor, &b.sent), noted).await;
        assert_eq!(rearmed, Ok(4));
        let mut went = Vec::new();
        for ms in (10_600..=16_600).step_by(500) {
            let mut c = b.conductor.lock().await;
            let action = c.as_mut().unwrap().apply(&window(ms), at(ms));
            drop(c);
            let sent = b.conduct(&action).await;
            went.extend((!matches!(action, Action::Noop)).then_some((ms, sent)));
        }
        assert_eq!(went, []);
        let theirs = Some((SHOW_A.into(), LAYOUT_A.into(), 3));
        assert_eq!(b.stub.out(), theirs);
    }
}

#[tokio::test]
async fn after_an_operator_show_change_the_next_goto_lands_in_that_show() {
    // The operator put up song 2's show in FreeShow (its slide 0). The re-arm anchors at
    // song 2 slide 0; after op 4 the next conductor Goto passes the jump's backstop (no `Moved`,
    // no "another song") and lands in song 2's show.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_C, LAYOUT_C, 0)));
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    let c0 = b.global(2, 0);
    assert_eq!(b.at().await, (c0, Some(c0 as i64), Some(2)));
    assert_eq!(b.conduct(&b.next().await).await, Ok(()));
    assert_eq!(b.stub.out(), Some((SHOW_C.into(), LAYOUT_C.into(), 1)));
}

#[tokio::test]
async fn a_read_that_fails_refuses_the_rearm_and_changes_nothing() {
    // The output read fails. The re-arm is refused with the can't-read sentence before op 4;
    // the conductor, `Sent` (the check hold included) and the record stay as they were, and the
    // read's guard does not stick (`busy`), so the next probe ask is a clean one.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    b.sent.lock().await.mark_position_uncertain();
    let before = b.snapshot().await;
    silent(&b.stub, true);
    assert_eq!(b.rearm(b.noted().await).await, Err(CANT_READ.into()));
    let after = b.snapshot().await;
    assert_eq!(after, before, "op 4 never ran; the hold stands");
    silent(&b.stub, false);
    assert_eq!(b.asks(1).await, [true], "the record still holds slide 1");
    // `last` too: a clear after the failed read anchors on voxxa's slide 1, the one stored before.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    silent(&b.stub, true);
    assert_eq!(b.rearm(b.noted().await).await, Err(CANT_READ.into()));
    silent(&b.stub, false);
    put(&b.stub, None);
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    assert_eq!(b.at().await, (1, Some(1), Some(0)));
}

#[tokio::test]
async fn a_cleared_output_anchors_on_the_last_slide_and_waits_for_a_voice() {
    // A cleared output with a slide remembered: voxxa's jump to slide 1, then the operator's
    // clear in FreeShow. Anchored on slide 1 with `Sent.blank` set; no action from `tick` until a
    // voice; a line of slide 1 then puts it back with its Goto.
    let b = Booth::manual(1).await;
    put(&b.stub, None);
    let back = Instant::now();
    assert_eq!(b.reanchor_at(back, b.noted().await).await, Ok(()));
    assert_eq!(b.at().await, (1, Some(1), Some(0)));
    assert!(b.sent.lock().await.blank, "Sent.blank");
    assert_eq!(b.ticks(back, 150).await, NONE, "nothing before a voice");
    let after = back + Duration::from_secs(31);
    assert_eq!(b.sing(0, 1, after).await, [(0, 1)], "slide 1 put back");
}

#[tokio::test]
async fn on_a_cleared_output_the_next_moves_land_in_the_last_slides_own_show() {
    // The operator put up song 1's show (slide 2) in FreeShow, a probe ask took it,
    // then the operator cleared the output. Anchored on that slide, in its own show: after op 4 a
    // conductor Unblank puts it back there, and the next conductor Goto lands in that show too.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_B, LAYOUT_B, 2)));
    assert_eq!(b.asks(1).await, [true]);
    put(&b.stub, None);
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    let b2 = b.global(1, 2);
    assert_eq!(b.at().await, (b2, Some(b2 as i64), Some(1)));
    assert_eq!(b.conduct(&Action::Unblank).await, Ok(()));
    assert_eq!(b.stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 2)));
    assert_eq!(b.conduct(&b.next().await).await, Ok(()));
    assert_eq!(b.stub.out(), Some((SHOW_B.into(), LAYOUT_B.into(), 3)));
}

#[tokio::test]
async fn a_cleared_output_with_nothing_remembered_or_a_show_outside_the_set_refuses() {
    // A cleared output with no slide stored since `connect`, and a show that
    // is not in today's set. Each refuses the re-arm before op 4 and moves nothing.
    let mut b = Booth::manual(1).await;
    b.d.connect(Booth::config(&b.stub)).await.unwrap();
    put(&b.stub, None);
    let before = b.snapshot().await;
    assert_eq!(b.rearm(b.noted().await).await, Err(NO_SLIDE_KNOWN.into()));
    assert_eq!(b.snapshot().await, before);
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_D, LAYOUT_A, 0)));
    let before = b.snapshot().await;
    assert_eq!(b.rearm(b.noted().await).await, Err(OUTSIDE_SET.into()));
    assert_eq!(b.snapshot().await, before);
    // A slide of a song's show past the slides the set holds for it (the show grew since the set
    // was built): not a slide of today's set either.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 4)));
    assert_eq!(b.rearm(b.noted().await).await, Err(OUTSIDE_SET.into()));
    assert_eq!(b.snapshot().await, before);
}

#[tokio::test]
async fn a_driver_that_cannot_read_its_slide_changes_nothing() {
    // The keystroke driver (Presenter) has no output to read, so the re-anchor answers Ok
    // and leaves the conductor and `Sent` as they were.
    let b = Booth::manual(1).await;
    let keys = make_controller(PresenterKind::Keystroke);
    let before = b.snapshot().await;
    let (parts, gate) = ((&b.conductor, &b.sent), (&b.gate, &b.sessions));
    let at = (Instant::now(), b.noted().await);
    let anchored = reanchor_on(keys.as_ref(), &b.set.apps, parts, gate, at);
    assert_eq!(anchored.await, Ok(()));
    assert_eq!(b.snapshot().await, before);
}

#[tokio::test]
async fn after_the_rearm_the_probe_and_the_jump_read_the_same_slide_and_no_latch_counts() {
    // The one record: after a re-arm on the operator's slide a probe tick answers "not
    // moved", and after a re-arm on a cleared output too.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    assert_eq!(b.asks(1).await, [false], "on the operator's slide");
    let b = Booth::manual(1).await;
    put(&b.stub, None);
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    assert_eq!(b.asks(1).await, [false], "on a cleared output");
    // A latch set before the re-arm: the operator's Blank read a move made in FreeShow.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 3)));
    b.d.blank().await.unwrap();
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    assert_eq!(b.asks(1).await, [false], "the operator's Blank's latch");
    // A conductor song change refused by the check before a move latches too; after
    // the re-arm the next one passes the check.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    let refused = b.d.select_presentation("Song B", true).await;
    assert!(refused.is_err(), "refused over the move");
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    let passed = b.d.select_presentation("Song B", true).await;
    assert!(matches!(passed, Ok(true)), "{passed:?}");
}

#[tokio::test]
async fn a_probe_ask_in_flight_across_the_anchor_is_discarded() {
    // A probe ask that took its ticket before the anchor and answers after it with the
    // slide voxxa left is discarded (the anchor holds `sending()`), so it reports no hand move.
    let record = Arc::new(StdMutex::new(Baseline::<u32>::default()));
    record.lock().unwrap().adopt(Some(1));
    let ticket = record.lock().unwrap().ticket();
    let anchored = Baseline::anchor(&record, async { Ok(Some(3)) }).await;
    assert_eq!(anchored.unwrap(), Some((3, false)), "the operator's slide");
    let late = record.lock().unwrap().seen(ticket, Ok(Some(1)));
    assert_eq!(late, Ok(Answer::default()), "discarded");
    let ticket = record.lock().unwrap().ticket();
    let next = record.lock().unwrap().seen(ticket, Ok(Some(3)));
    assert_eq!(next, Ok(Answer::default()), "compared with slide 3");
}

#[tokio::test]
async fn a_report_from_before_the_guard_wins_over_the_rearm() {
    // In Manual the operator moves FreeShow, and a probe ask takes and
    // reports it (its ticket and `seen` both before the re-anchor). The count is noted, the
    // re-anchor runs, then the report's op 3 lands through the step (source 4): the counted
    // op 4 is refused, and voxxa stays in Manual on the operator's slide.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    assert!(b.ask().await.moved, "the report");
    let noted = b.noted().await;
    assert_eq!(b.reanchor(noted).await, Ok(()));
    let running = b.sessions.is_running();
    enter_manual(&mut *b.sent.lock().await, 3, 4, running, ManualBy::Moved);
    assert_eq!(b.sent.lock().await.rearm(noted), Err(STOP_FIRST.into()));
    assert_eq!(b.sent.lock().await.following(), 2);
    assert_eq!(b.at().await, (2, Some(2), Some(0)));
    assert_eq!(b.asks(1).await, [false], "the operator's slide");
}

impl Booth {
    /// The big button's in-place re-arm while `queued`, a conductor move worked out before it,
    /// waits for the presenter lock the re-anchor holds for its read: the
    /// re-anchor and the counted op 4 as the app runs them, and `queued` sent as
    /// `commands::dispatch` sends it (`send_on`) once that lock is free. The reply for `queued`.
    async fn rearm_across(&mut self, queued: &Action) -> Result<(), String> {
        let noted = self.noted().await;
        let pres = self.presenter();
        let (parts, gates) = ((&self.conductor, &self.sent), (&self.gate, &self.sessions));
        let (held, apps) = (pres.lock().await, &self.set.apps);
        let rearm = async move {
            let at = (Instant::now(), noted);
            let anchored = reanchor_on(held.as_ref(), apps, parts, gates, at).await;
            drop(held);
            anchored?;
            let op = parts.1.lock().await.rearm(noted)?;
            gates.0.operator(op, gates.1.is_running());
            Ok::<(), String>(())
        };
        let (moved, rearmed) =
            tokio::join!(send_on(&pres, parts, queued, (false, By::Loop)), rearm);
        assert_eq!(rearmed, Ok(()), "the re-arm");
        self.d = pres.into_inner();
        moved.0
    }
    /// `action` sent as `commands::dispatch` sends it (`send_on`): the listening loop's
    /// (`By::Loop`), or the operator's (`By::Hand`).
    async fn send(&mut self, action: &Action, by: By) -> Result<(), String> {
        let pres = self.presenter();
        let parts = (&self.conductor, &self.sent);
        let (moved, _) = send_on(&pres, parts, action, (false, by)).await;
        self.d = pres.into_inner();
        moved
    }
    /// The driver behind the app's presenter lock, for `send_on`; the caller puts it back.
    fn presenter(&mut self) -> Mutex<Box<dyn PresentationController>> {
        let keys = make_controller(PresenterKind::Keystroke);
        Mutex::new(std::mem::replace(&mut self.d, keys))
    }
    /// The conductor's own Blank after a voice now and 5 s of silence.
    async fn silence(&self) -> Action {
        let t0 = Instant::now();
        let mut cl = self.conductor.lock().await;
        let c = cl.as_mut().unwrap();
        c.on_speech(t0);
        let mut ticks = (1..=50).map(|i| c.tick(t0 + Duration::from_millis(200 * i)));
        let blank = |a: &Action| matches!(a, Action::Blank);
        ticks.find(blank).expect("a silence Blank")
    }
}

#[tokio::test]
async fn a_conductor_move_from_before_the_anchor_never_goes_out_after_the_rearm() {
    // voxxa left slide 0 and the operator moved FreeShow to slide 2.
    // The conductor, still at slide 0, works out its move to slide 1 as the big button re-anchors,
    // and that move waits for the presenter lock the re-anchor holds for its read. The re-anchor
    // anchors on slide 2 and op 4 runs before the move gets the lock: the move is refused as held,
    // nothing is sent, FreeShow stays on the operator's slide, and the next line moves on from it.
    let held: Result<(), String> = Err(HELD_MSG.into());
    let mut b = Booth::manual(0).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    let queued = b.next().await;
    let selects = b.stub.selects().len();
    assert_eq!(b.rearm_across(&queued).await, held, "the move from before");
    assert_eq!(b.stub.selects().len(), selects, "no jump sent");
    assert_eq!(b.stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 2)));
    assert_eq!(b.at().await, (2, Some(2), Some(0)), "conductor, Sent");
    assert_eq!(b.sent.lock().await.following(), 0, "following");
    let next = b.next().await;
    assert_eq!(
        b.send(&next, By::Loop).await,
        Ok(()),
        "the next line's move"
    );
    assert_eq!(b.stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 3)));
    // A silence Blank worked out before the anchor and queued the same way: refused, so the slide
    // the re-arm anchored on stays up, and `Sent` and the conductor do not count it blank.
    let mut b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 3)));
    let queued = b.silence().await;
    assert_eq!(b.rearm_across(&queued).await, held, "the Blank from before");
    let up = Some((SHOW_A.into(), LAYOUT_A.into(), 3));
    assert_eq!(b.stub.out(), up, "not blanked");
    assert!(!b.sent.lock().await.blank);
    let blank = b.conductor.lock().await.as_ref().map(|c| c.is_blank());
    assert_eq!(blank, Some(false));
    // The operator's own Blank goes out, and the conductor is told once it went.
    assert_eq!(b.send(&Action::Blank, By::Hand).await, Ok(()), "by hand");
    assert_eq!(b.stub.out(), None);
    let blank = b.conductor.lock().await.as_ref().map(|c| c.is_blank());
    assert_eq!(blank, Some(true));
}

impl Booth {
    /// The operator's Next as `commands::manual_step` sends it (`step_on`), while the listening
    /// loop moves the conductor on between the press and its send: the step waits for the presenter
    /// lock, the loop's line moves the conductor to its next slide, then the lock is free. The
    /// step's reply and the loop's move.
    async fn next_across_a_line(&mut self) -> (Result<(), String>, Action) {
        let pres = self.presenter();
        let parts = (&self.conductor, &self.sent);
        let held = pres.lock().await;
        let line = async {
            let moved = parts
                .0
                .lock()
                .await
                .as_mut()
                .unwrap()
                .manual_step(1, Instant::now());
            drop(held);
            moved
        };
        let ((stepped, _), line) = tokio::join!(step_on(&pres, parts, 1, false), line);
        self.d = pres.into_inner();
        (stepped, line)
    }
}

#[tokio::test]
async fn the_operators_next_goes_out_when_the_conductor_moved_before_its_send() {
    // A person's press is never swallowed. voxxa follows on slide 1; the
    // operator presses Next (the conductor's step to slide 2), and before that Goto gets the
    // presenter lock the listening loop moves the conductor on to slide 3. The operator's Goto
    // still goes out, one jump with no show selected first (a step is a conductor Goto to
    // `drive`): FreeShow shows slide 2, and the hand move puts voxxa in Manual (as
    // `hand_move` applies it). The loop's own move to slide 3 is then refused as held.
    let mut b = Booth::manual(1).await;
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    assert_eq!(b.sent.lock().await.following(), 0, "following");
    let jumps = b.stub.selects().len();
    let (stepped, line) = b.next_across_a_line().await;
    assert_eq!(stepped, Ok(()), "the operator's Next");
    assert_eq!(b.stub.selects().len(), jumps + 1, "one jump");
    assert_eq!(b.stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 2)));
    let running = b.sessions.is_running();
    let (op, flag) = enter_manual(&mut *b.sent.lock().await, 3, 2, running, ManualBy::Moved);
    assert_eq!((op, flag.is_some()), (3, true), "Manual, with its flag");
    assert_eq!(
        b.send(&line, By::Loop).await,
        Err(HELD_MSG.into()),
        "the loop's move"
    );
    assert_eq!(b.stub.out(), Some((SHOW_A.into(), LAYOUT_A.into(), 2)));
    assert_eq!(b.at().await, (3, Some(2), Some(0)), "conductor, Sent");
}

#[tokio::test]
async fn next_and_back_after_a_check_that_came_too_late_go_from_the_slide_on_screen() {
    // The second reading: with the reader on, voxxa's jump from slide 1 to slide 2 lands
    // and its read-backs come too late, or a locked output swallows it. Two that show slide 1 put
    // the conductor back on it; after two that are late the jump counts as up.
    // Next and Back count from the slide FreeShow shows, whichever it is.
    for (locked, late, delta, up) in [
        (false, 1500, 1, 3),
        (false, 1500, -1, 1),
        (true, 0, 1, 2),
        (true, 0, -1, 0),
        (true, 1500, 1, 2),
        (true, 1500, -1, 0),
    ] {
        let mut b = Booth::manual(1).await;
        assert_eq!(b.rearm(b.noted().await).await, Ok(()));
        let reader = Some(ReaderConfig::default());
        b.conductor
            .lock()
            .await
            .as_mut()
            .unwrap()
            .set_config(SmartConfig {
                reader,
                ..SmartConfig::default()
            });
        let go = b.next().await;
        answers(&b.stub, locked, Duration::from_millis(late));
        let checked = b.conduct(&go).await;
        answers(&b.stub, false, Duration::ZERO);
        if late == 0 {
            assert!(checked.is_err(), "another slide, twice");
            let sent = *b.sent.lock().await;
            take_back(&b.conductor, sent, &go, 3).await;
            assert_eq!(b.at().await, (1, Some(1), Some(0)), "put back");
        } else {
            assert_eq!(checked, Ok(()), "no answer says nothing about the slide");
            assert_eq!(b.at().await, (2, Some(2), Some(0)));
        }
        let shown = Some((SHOW_A.into(), LAYOUT_A.into(), if locked { 1 } else { 2 }));
        assert_eq!(b.stub.out(), shown);
        let pres = b.presenter();
        let parts = (&b.conductor, &b.sent);
        if locked && late > 0 {
            // The slide that counted as up is not there: refused once, and that press is Manual.
            assert!(step_on(&pres, parts, delta, false).await.0.is_err());
            assert_eq!(b.stub.out(), shown, "nothing went");
            let running = b.sessions.is_running();
            enter_manual(&mut *b.sent.lock().await, 3, 2, running, ManualBy::Moved);
        }
        assert_eq!(step_on(&pres, parts, delta, false).await.0, Ok(()));
        let up = Some((SHOW_A.into(), LAYOUT_A.into(), up));
        assert_eq!(b.stub.out(), up, "locked {locked}, late {late}, {delta}");
    }
}

#[tokio::test]
async fn a_slide_only_the_probe_or_the_blanks_read_saw_is_the_one_a_clear_anchors_on() {
    // voxxa's jump to slide 1; the operator moves FreeShow to slide 3, which one
    // clean probe tick takes; then clears it, and one more tick. The re-arm anchors on slide 3,
    // not on voxxa's slide 1, and waits for a voice.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(b.asks(1).await, [true]);
    put(&b.stub, None);
    b.asks(1).await;
    let back = Instant::now();
    assert_eq!(b.reanchor_at(back, b.noted().await).await, Ok(()));
    assert_eq!(b.at().await, (3, Some(3), Some(0)));
    assert!(b.sent.lock().await.blank);
    assert_eq!(b.ticks(back, 50).await, NONE);
    // No tick between the move and the operator's Blank, whose read alone saw slide 3.
    let b = Booth::manual(1).await;
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 3)));
    b.d.blank().await.unwrap();
    assert_eq!(b.reanchor(b.noted().await).await, Ok(()));
    assert_eq!(b.at().await, (3, Some(3), Some(0)));
}

/// The hand-back's booth: Manual, the mic changed in the session, the operator's move to slide 2.
async fn handback() -> Booth {
    let b = Booth::manual(1).await;
    let _ = b
        .gate
        .mic(true, Following::Manual, Some("Laptop microphone"));
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 2)));
    b
}

impl Booth {
    /// The rest of the hand-back's order: the old session's end (`Sessions::stop`), the
    /// counted op 4, then `begin` on the new mic, with no `Conductor::resume`.
    async fn begin_new(&self, noted: u32) -> Result<Arc<AtomicBool>, String> {
        self.sessions.stop();
        let op = self.sent.lock().await.rearm(noted)?;
        self.gate.operator(op, self.sessions.is_running());
        Ok(self.sessions.begin(|| Ok(()))?.1)
    }
}

#[tokio::test]
async fn the_hand_back_after_a_mic_change_anchors_then_ends_the_old_run() {
    // The read runs with the old session on, and the anchor ends
    // the old run; then the old session ends, op 4, and a new session begins on the anchor. Its
    // silence clock does not run until a voice, a probe tick answers "not moved", and the next
    // line moves on from the operator's slide.
    let b = handback().await;
    let noted = b.noted().await;
    // The read's answer waits until the old run was looked at, however slow the machine is.
    let reads = || {
        b.stub
            .actions()
            .iter()
            .filter(|a| *a == "get_output")
            .count()
    };
    let before = reads();
    b.stub.state.lock().unwrap().holds = vec!["get_output"];
    let during = async {
        while reads() == before {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let on = b.old.load(SeqCst);
        b.stub.state.lock().unwrap().holds.clear();
        on
    };
    let (anchored, on) = tokio::join!(b.reanchor(noted), during);
    assert_eq!(anchored, Ok(()));
    assert!(on, "the old run is on while FreeShow answers the read");
    assert!(!b.old.load(SeqCst), "the anchor ended the old run");
    let new = b.begin_new(noted).await.unwrap();
    assert!(new.load(SeqCst) && b.sessions.is_running());
    assert_eq!(b.sent.lock().await.following(), 0);
    assert_eq!(b.at().await, (2, Some(2), Some(0)));
    assert!(b.gate.new_mic().is_none(), "the new session's mic");
    b.d.new_session(true);
    let back = Instant::now();
    assert_eq!(b.ticks(back, 150).await, NONE, "30 s, no voice: no Blank");
    assert_eq!(b.asks(1).await, [false]);
    let after = back + Duration::from_secs(31);
    assert_eq!(b.sing(0, 3, after).await, [(0, 3)]);
}

#[tokio::test]
async fn a_hand_back_refused_at_its_read_or_its_count_leaves_the_old_session_in_manual() {
    // The refusals: a failed read returns before the anchor, so the old session runs on in
    // Manual, untouched. An F20 press after the noted count and before the anchor (op 3
    // through the step, source 0) makes the anchor answer "STOP came first" after it anchored,
    // with the old run untouched and the mic-changed bit still set.
    let b = handback().await;
    let before = b.snapshot().await;
    silent(&b.stub, true);
    assert_eq!(b.reanchor(b.noted().await).await, Err(CANT_READ.into()));
    assert!(b.old.load(SeqCst) && b.sessions.is_running(), "the old run");
    assert_eq!(b.snapshot().await, before);
    let b = handback().await;
    let noted = b.noted().await;
    enter_manual(&mut *b.sent.lock().await, 3, 0, true, ManualBy::Stop);
    assert_eq!(b.reanchor(noted).await, Err(STOP_FIRST.into()));
    assert_eq!(b.at().await, (2, Some(2), Some(0)), "anchored first");
    assert!(b.old.load(SeqCst) && b.sessions.is_running(), "the old run");
    assert_eq!(b.sent.lock().await.following(), 2);
    assert!(b.gate.new_mic().is_some());
    // The in-place re-arm (no mic change) never ends its own session.
    let b = Booth::manual(1).await;
    assert_eq!(b.reanchor(b.noted().await).await, Ok(()));
    assert!(b.old.load(SeqCst) && b.sessions.is_running());
}

#[tokio::test]
async fn an_anchored_hand_back_keeps_its_baseline_so_a_move_in_the_first_second_counts() {
    // The reset at a session's start (`new_session`) drops the
    // baseline only for a start from Off (tests/freeshow.rs). A hand-back
    // anchored it: the new session keeps it, so a move made in FreeShow before the new probe's
    // first ask is reported by that ask.
    let b = handback().await;
    let noted = b.noted().await;
    assert_eq!(b.reanchor(noted).await, Ok(()));
    b.begin_new(noted).await.unwrap();
    b.d.new_session(true);
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(b.asks(1).await, [true]);
}

#[tokio::test]
async fn a_latch_the_old_session_left_does_not_hold_the_new_sessions_first_goto() {
    // The old probe's last ask, after the anchor, saw a move made
    // in FreeShow and latched it. The new session's reset zeroes the latch and keeps the baseline,
    // so the new session's first conductor Goto goes out and is not refused on the latch.
    let b = handback().await;
    let noted = b.noted().await;
    assert_eq!(b.reanchor(noted).await, Ok(()));
    put(&b.stub, Some((SHOW_A, LAYOUT_A, 3)));
    assert_eq!(b.asks(1).await, [true], "the old probe's last ask");
    b.begin_new(noted).await.unwrap();
    b.d.new_session(true);
    assert_eq!(b.conduct(&b.next().await).await, Ok(()));
}

#[tokio::test]
async fn a_start_from_off_after_a_blank_by_hand_counts_what_freeshow_shows() {
    // Blank by hand, then a line of slide 1 sung in Manual, then Off and Songs.
    // With slide 1 put up by a click in FreeShow, talk takes it off, and slide 2 comes up when it
    // is sung with every third word misheard. With the output still cleared, a start counts it so.
    const TALK: [&str; 3] = [
        "good morning church please turn in your bibles",
        "to romans where the apostle paul tells us",
        "that nothing can separate us from the love",
    ];
    let up = Some((SHOW_A.into(), LAYOUT_A.into(), 1));
    for (clicked, sung) in [(false, false), (true, false), (true, true)] {
        let mut b = Booth::manual(0).await;
        b.sent.lock().await.follow(4);
        assert_eq!(b.send(&Action::Blank, By::Hand).await, Ok(()));
        enter_manual(&mut *b.sent.lock().await, 3, 2, true, ManualBy::Moved);
        if clicked {
            put(&b.stub, Some((SHOW_A, LAYOUT_A, 1)));
        }
        let t0 = Instant::now();
        b.sing(0, 1, t0).await;
        b.sessions.stop();
        let parts = (&b.conductor, &b.sent);
        assert_eq!(rearm_on(b.d.as_ref(), parts, b.noted().await).await, Ok(4));
        let t1 = t0 + Duration::from_secs(60);
        let blank = {
            let mut c = b.conductor.lock().await;
            c.as_mut().unwrap().resume(t1);
            c.as_ref().unwrap().is_blank()
        };
        b.d.new_session(false);
        assert_eq!((blank, b.sent.lock().await.blank), (!clicked, !clicked));
        let slide = b.set.songs[0].slides[2].text.clone();
        let words: Vec<&str> = slide.split_whitespace().collect();
        let misheard = words.chunks(5).map(|line| {
            let word = |(i, w): (usize, &&str)| [*w, "zzzzz"][usize::from(i % 3 == 2)].to_string();
            line.iter()
                .enumerate()
                .map(word)
                .collect::<Vec<_>>()
                .join(" ")
        });
        let talk = TALK.iter().cycle().take(7).map(|t| t.to_string());
        let heard: Vec<String> = if sung {
            misheard.collect()
        } else {
            talk.collect()
        };
        for (i, text) in (1..).zip(heard) {
            let at = t1 + Duration::from_secs(2 * i);
            let action = b
                .conductor
                .lock()
                .await
                .as_mut()
                .unwrap()
                .on_transcript(&text, at);
            assert_eq!(b.send(&action, By::Loop).await, Ok(()));
        }
        let next = Some((SHOW_A.into(), LAYOUT_A.into(), 2));
        assert_eq!(
            b.stub.out(),
            if sung { next } else { None },
            "{clicked} {sung}"
        );
        assert_ne!(b.stub.out(), up);
    }
}

#[tokio::test]
async fn a_stop_while_a_start_asks_freeshow_lands_at_once_and_wins() {
    // After a Blank by hand a start asks FreeShow, which gives no answer here, so
    // the driver gives up after 750 ms. A STOP meanwhile does not wait for that. With no answer the
    // next start counts the output as voxxa last sent it: blank.
    let mut b = Booth::manual(0).await;
    assert_eq!(b.send(&Action::Blank, By::Hand).await, Ok(()));
    silent(&b.stub, true);
    let (noted, parts) = (b.noted().await, (&b.conductor, &b.sent));
    let stop = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        let pressed = Instant::now();
        b.sent.lock().await.follow(3);
        pressed.elapsed()
    };
    let (started, waited) = tokio::join!(rearm_on(b.d.as_ref(), parts, noted), stop);
    assert_eq!(started, Err(STOP_FIRST.into()));
    assert!(waited < Duration::from_millis(300), "{waited:?}");
    assert_eq!(rearm_on(b.d.as_ref(), parts, b.noted().await).await, Ok(4));
    let blank = b.conductor.lock().await.as_ref().unwrap().is_blank();
    assert!(blank && b.sent.lock().await.blank);
}

#[tokio::test]
async fn other_songs_in_manual_and_the_hand_back_after_them_send_nothing() {
    // Slide 1 of song 0 is up when the songs change; its song is the second one now. The
    // place moves with it, and the big button then anchors on FreeShow's own slide as ever: no
    // jump at the change, none at the hand-back, none from 30 s of silence.
    let mut b = Booth::manual(1).await;
    let mut order = songs();
    order.rotate_right(1);
    let new = rebuild_into(b.d.as_ref(), order, None).await;
    let (selects, out) = (b.stub.selects().len(), b.stub.out());
    let slot = Slot::new(Some(b.set.clone()));
    let (parts, cfg) = ((&b.conductor, &b.sent), SmartConfig::default());
    install_on(&slot, parts, new.clone(), Vec::new(), cfg, true).await;
    b.set = new;
    let there = (b.global(1, 1), Some(b.global(1, 1) as i64), Some(1));
    assert_eq!(b.at().await, there, "the same slide, in the new numbers");
    let back = Instant::now();
    assert_eq!(b.rearm(b.noted().await).await, Ok(()));
    assert_eq!(b.at().await, there);
    assert_eq!(b.ticks(back, 150).await, NONE);
    assert_eq!((b.stub.selects().len(), b.stub.out()), (selects, out));
    let after = back + Duration::from_secs(31);
    assert_eq!(b.sing(1, 2, after).await, [(1, 2)], "then it follows on");
}
