//! The order of a start, and of the end of a session's loop, on what they reach in the app:
//! the app runs them on `AppState`, `tests/gate_start.rs` on stand-ins. The press that asks for a start
//! counts, not the moment the start gets its turn: a STOP or an Off that comes while it waits, loads or
//! reads the songs ends it before the microphone opens and before a slide can move.

use super::STOP_FIRST;
use crate::audio::AudioEngine;
use crate::dispatch::Sent;
use crate::gate::{following_on, Following, Gate, NO_SETLIST};
use crate::practice::store;
use crate::presenters::hotkeys;
use crate::session;
use crate::setsource::{self, ARMING};
use crate::transcription::recognizer::PassTimes;
use crate::{AppState, Sessions};
use std::future::Future;
use std::sync::{atomic::AtomicBool, mpsc::Receiver, Arc};
use std::time::Instant;
use tauri::{Emitter, Manager};
use tokio::sync::{Mutex, MutexGuard, OwnedMutexGuard};

/// The STOPs a person pressed and the Offs, up to the press that asks for a start.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    stops: u32,
    offs: u32,
}

impl Press {
    /// Taken first of all, before the start waits for its turn or the window checks for it. The Offs are
    /// read before the wait for `Sent`, which a send in flight holds: an Off waits for no lock.
    pub async fn now(sent: &Mutex<Sent>, sessions: &Sessions) -> Press {
        let offs = sessions.offs();
        let stops = sent.lock().await.presses;
        Press { stops, offs }
    }
    /// Neither came since, else "STOP came first". Returns the count the re-arm goes on from, read under
    /// the same lock: from there on a hand move counts against the start too.
    pub async fn stands(self, sent: &Mutex<Sent>, sessions: &Sessions) -> Result<u32, String> {
        let sent = sent.lock().await;
        let stands = (self.stops, self.offs) == (sent.presses, sessions.offs());
        (stands.then(|| sent.stops())).ok_or_else(|| STOP_FIRST.into())
    }
}

/// The sound a session listens to.
pub trait Mic: Send {
    type Sound: Send;
    fn open(&mut self) -> Result<Self::Sound, String>;
    fn close(&mut self);
}

impl Mic for AudioEngine {
    type Sound = Receiver<Vec<f32>>;
    fn open(&mut self) -> Result<Self::Sound, String> {
        self.start().map_err(|e| e.to_string())
    }
    fn close(&mut self) {
        self.stop();
    }
}

/// What a start reaches, step by step.
pub trait Start: Sync {
    type Mic: Mic;
    type Keys: Send;
    fn parts(&self) -> (&Gate, &Mutex<Sent>, &Sessions, &Mutex<Self::Mic>);
    /// Are songs loaded?
    fn loaded(&self) -> impl Future<Output = bool> + Send;
    /// The operator's keys, bound until the start returns.
    fn keys(&self) -> Self::Keys;
    /// From Manual: the conductor goes on from the slide that is up in the app.
    fn reanchor(&self, noted: u32) -> impl Future<Output = Result<(), String>> + Send;
    /// The app's decoder, ready to listen.
    fn arm(&self) -> impl Future<Output = Result<(), String>> + Send;
    /// After a mic change: the session on the old mic ends.
    fn end_old(&self) -> impl Future<Output = ()> + Send;
    /// The songs, read again.
    fn songs(&self) -> impl Future<Output = ()> + Send;
    /// The counted op 4.
    fn rearm(&self, noted: u32) -> impl Future<Output = Result<(), String>> + Send;
    /// After a crash of the loop: the conductor gets its settings anew. Its reader was out at work and is
    /// lost, and without one a session would follow by the old rule alone. It keeps its place.
    fn mend(&self);
}

/// A session that has begun. What the start holds to its return goes with it.
pub struct Begun<S: Start> {
    /// Where voxxa stood: Off, or in Manual on a mic that is not the selected one any more.
    pub from: Following,
    pub sound: <S::Mic as Mic>::Sound,
    pub run: Arc<AtomicBool>,
    /// The last loop's exit tail has run; the new loop holds this to the end of its own.
    pub idle: OwnedMutexGuard<()>,
    _held: (S::Keys, MutexGuard<'static, ()>),
}

/// One start, for the press `at`: a new session, or `None` when voxxa was in Manual and follows again on
/// the session's own mic.
pub async fn start<S: Start>(s: &S, at: Press) -> Result<Option<Begun<S>>, String> {
    let one = ARMING.lock().await;
    let (gate, sent, sessions, mic) = s.parts();
    // Before anything else can refuse: songs that went in meanwhile void the Ready too, and then the
    // window would call for a check that nobody asked for.
    let noted = at.stands(sent, sessions).await?;
    if !s.loaded().await {
        return Err(NO_SETLIST.into());
    }
    // The start gate: a fresh Ready with no change since, and not following.
    let from = following_on(sent, sessions).await;
    gate.admit(Instant::now(), from)?;
    let keys = s.keys();
    // Manual re-arms in place on the session's own mic, whose decoder is armed: it waits on no
    // engine lock, which the live loop holds for a whole pass.
    if from == Following::Manual && gate.new_mic().is_none() {
        s.reanchor(noted).await?;
        s.rearm(noted).await?;
        return at.stands(sent, sessions).await.map(|_| None);
    }
    // On the hand-back before the old session ends, so a refusal here leaves it running.
    s.arm().await?;
    // After a mic change a new session begins on the selected mic, anchored on the app's slide
    // while the old session still runs; the anchor ends the old run.
    if from == Following::Manual {
        s.reanchor(noted).await?;
        s.end_old().await;
    }
    // A new session begins only after the last loop's exit tail has run.
    let idle = sessions.idle.clone().lock_owned().await;
    s.songs().await;
    // The audio lock from the re-arm to the last look: an Off waits for it, so it comes before the
    // microphone opens, which the look sees, or ends the session that has begun.
    let mut mic = mic.lock().await;
    s.rearm(noted).await?;
    at.stands(sent, sessions).await?;
    let (sound, run) = sessions.begin(|| mic.open())?;
    // A STOP while the microphone opened. After a mic change there was a session before this start: it
    // goes on in Manual, as after any STOP.
    if let (Following::Off, Err(e)) = (from, at.stands(sent, sessions).await) {
        sessions.stop();
        mic.close();
        return Err(e);
    }
    let _held = (keys, one);
    Ok(Some(Begun {
        from,
        sound,
        run,
        idle,
        _held,
    }))
}

/// The end of the loop of the session `run`, before its exit tail lets go of `idle`: `lost` and `crashed`
/// as `listen::caught` says. False when a newer session stands; then this end is no news. After a crash
/// nobody else has closed the microphone.
pub fn end<S: Start>(
    s: &S,
    run: &Arc<AtomicBool>,
    (lost, crashed): (bool, bool),
    passes: PassTimes,
) -> bool {
    let (.., sessions, mic) = s.parts();
    let news = sessions.end(run);
    if news && crashed {
        mic.blocking_lock().close();
        s.mend();
    }
    if news {
        let why = ["stopped", "device_lost"][usize::from(lost)];
        session::close(&sessions.log, why, passes);
    }
    news
}

impl Start for tauri::AppHandle {
    type Mic = AudioEngine;
    type Keys = hotkeys::Keep;
    fn parts(&self) -> (&Gate, &Mutex<Sent>, &Sessions, &Mutex<AudioEngine>) {
        let s = self.state::<AppState>().inner();
        (&s.readiness.gate, &s.sent, &s.sessions, &s.audio)
    }
    async fn loaded(&self) -> bool {
        self.state::<AppState>().conductor.lock().await.is_some()
    }
    fn keys(&self) -> hotkeys::Keep {
        hotkeys::keep(self)
    }
    async fn reanchor(&self, noted: u32) -> Result<(), String> {
        super::reanchor(&self.state::<AppState>(), Instant::now(), noted).await
    }
    async fn arm(&self) -> Result<(), String> {
        crate::transcription::arm(&self.state::<AppState>().transcription).await
    }
    async fn end_old(&self) {
        let state = self.state::<AppState>();
        state.sessions.close(&state.audio).await;
        state.vad.lock().await.reset();
    }
    /// The set re-sliced from FreeShow as Refresh does, unless inside a song. Where the set stays
    /// as it is, what was learned since counts all the same.
    async fn songs(&self) {
        let state = self.state::<AppState>();
        match setsource::at_songs_app(&state).await {
            Some(songs) => drop(self.emit("set-refreshed", songs)),
            None => {
                setsource::learned_since(&state.sessions, &state.conductor, store::this_pc).await
            }
        }
    }
    async fn rearm(&self, noted: u32) -> Result<(), String> {
        super::rearm(self, noted).await
    }
    fn mend(&self) {
        let state = self.state::<AppState>();
        let config = state.smart_config.blocking_lock().clone();
        let mut conductor = state.conductor.blocking_lock();
        if let Some(c) = conductor.as_mut() {
            c.set_config(config);
        }
    }
}
