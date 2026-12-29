//! "Let voxxa change slides" in Manual re-anchors on the presentation app's slide before
//! op 4, so voxxa follows on from where the operator left the slide and never jumps back.

use super::manual::begins;
use crate::dispatch::{drive, tell_gui, Sent, HELD_MSG};
use crate::gate::Gate;
use crate::presenters::{Here, PresentationController};
use crate::setsource::SongApp;
use crate::{Action, AppState, Conductor, Sessions};
use std::time::Instant;
use tokio::sync::Mutex;

/// The re-arm's refusals: the output could not be read; it is cleared with no
/// slide stored since connect; it shows a show that is not in today's set.
pub const CANT_READ: &str =
    "I can't see which slide is up in FreeShow. Press “Let voxxa change slides” to try again.";
pub const NO_SLIDE_KNOWN: &str =
    "FreeShow isn't showing a slide. Put one up there. Then press “Let voxxa change slides”.";
pub const OUTSIDE_SET: &str = "FreeShow shows a slide that isn't from today's songs. Put one of today's songs up, then press “Let voxxa change slides”.";
/// The three, by which the Companion's start tells a Not ready at the re-anchor (409 and the
/// `not_ready` flag) from a start that failed after Ready (500).
pub const REFUSALS: [&str; 3] = [CANT_READ, NO_SLIDE_KNOWN, OUTSIDE_SET];

/// The song of the set whose show is `show`, and `index` as the slide inside it: the set is sliced
/// from the show's own entries, one voxxa slide per entry (`setsource::rebuild_into`).
pub fn song_at(apps: &[Option<SongApp>], show: &str, index: u32) -> Option<(usize, usize)> {
    let ours = |a: &Option<SongApp>| a.as_ref().is_some_and(|a| a.show_id == show);
    let song = apps.iter().position(ours)?;
    let count = apps[song].as_ref()?.slide_count;
    ((index as usize) < count).then_some((song, index as usize))
}

/// The first three steps on the parts, under the presenter lock the caller holds: the app's slide
/// read and adopted into its record, mapped into the set, then the conductor and `Sent` anchored
/// there and the check hold ended (a re-arm is a person acting). On the hand-back after a mic
/// change the old run ends here, under the conductor lock, unless a STOP or a hand move came since
/// `noted`. A driver that cannot read its slide changes nothing.
pub async fn reanchor_on(
    p: &dyn PresentationController,
    apps: &[Option<SongApp>],
    (conductor, sent): (&Mutex<Option<Conductor>>, &Mutex<Sent>),
    (gate, sessions): (&Gate, &Sessions),
    (now, noted): (Instant, u32),
) -> Result<(), String> {
    let Some(Here(show, index, cleared)) = p.anchor_here().await.map_err(|e| e.to_string())? else {
        return Ok(());
    };
    let (song, slide) = song_at(apps, &show, index).ok_or(OUTSIDE_SET)?;
    let mut c = conductor.lock().await;
    let c = c.as_mut().ok_or(crate::gate::NO_SETLIST)?;
    c.anchor(song, slide, now, cleared);
    let mut sent = sent.lock().await;
    let global = Some(c.current_index() as i64);
    (sent.global, sent.song, sent.blank) = (global, Some(song), cleared);
    sent.confirm_position();
    if gate.new_mic().is_some() {
        sent.unstopped(noted)?;
        sessions.stop();
    }
    Ok(())
}

/// The app's re-anchor: the presenter lock for the whole read (no voxxa send overlaps it), the
/// set's FreeShow ids, then [`reanchor_on`] on `AppState`'s parts.
pub async fn reanchor(state: &AppState, now: Instant, noted: u32) -> Result<(), String> {
    let p = state.presenter.lock().await;
    let apps = (crate::setsource::lock(&state.sessions.set).as_ref()).map(|s| s.apps.clone());
    let (apps, parts) = (apps.unwrap_or_default(), (&*state.conductor, &*state.sent));
    let gate = (&*state.readiness.gate, &*state.sessions);
    reanchor_on(p.as_ref(), &apps, parts, gate, (now, noted)).await
}

/// Whose move `send_on` sends: the listening loop's; the operator's Next or Back one
/// (`manual::step_on`); or the operator's other moves (a Blank, a song chip). A person's press
/// always goes out, so only the loop's meets the conductor's look, and only the
/// loop's ends when a STOP waits for it (`manual::unless_stopped`). To `drive` a step stays a
/// conductor Goto: it confirms no song change and selects no presentation, and the holds it was
/// worked out under are `drive`'s, as before.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Loop,
    Step,
    Hand,
}

/// Did a Goto that `drive` answered with Ok send a slide change to the app? It also says Ok to a
/// slide that is up already, and to the first song in an app that is moved step by step: nobody
/// knows which slide is up there, so it presses no key and only notes the place. Where songs open on
/// a blank it knows one (`step_from`). The set-up guide's test counts what went out.
fn moved(p: &dyn PresentationController, before: Option<i64>, after: Option<i64>) -> bool {
    let from = before.is_some() || p.capabilities().can_goto_slide || p.songs_open_on_blank();
    from && before != after
}

/// One move as `commands::dispatch` sends it, on the parts, in the app's lock order: the presenter
/// lock, then the conductor's look at the move, released before the send, then
/// `Sent` for `drive`. The re-anchor holds the presenter lock from its read to the anchor, so the
/// look comes after any anchor: a loop move the conductor no longer holds is refused as held.
/// One worked out in Manual before the anchor, which waited for the lock while
/// the re-anchor read, never goes out after op 4. A Blank by hand that went out is told to the
/// conductor before the presenter lock is free, so the loop's move that waited behind it is refused
/// too. Returns `drive`'s result and, when the GUI is told (`tell_gui`), whether a slide
/// change went out to the app ([`moved`]).
pub async fn send_on(
    pres: &Mutex<Box<dyn PresentationController>>,
    (conductor, sent): (&Mutex<Option<Conductor>>, &Mutex<Sent>),
    action: &Action,
    (focused, by): (bool, By),
) -> (Result<(), String>, Option<bool>) {
    let p = pres.lock().await;
    let c = conductor.lock().await;
    if by == By::Loop && c.as_ref().is_some_and(|c| !holds(c, action)) {
        return (Err(HELD_MSG.into()), None);
    }
    let n = c.as_ref().and_then(|c| c.bound(action));
    drop(c);
    let mut sent = sent.lock().await;
    begins(by == By::Loop);
    let before = *sent;
    let r = drive(p.as_ref(), &mut sent, action, focused, by == By::Hand, n).await;
    let tell = tell_gui(r.is_ok(), before, *sent)
        .then(|| r.is_ok() && moved(p.as_ref(), before.global, sent.global));
    // Let go first: `reanchor_on` and `rearm_on` take the conductor, then `Sent`.
    drop(sent);
    if by == By::Hand && r.is_ok() && matches!(action, Action::Blank) {
        if let Some(c) = conductor.lock().await.as_mut() {
            c.notify_external_blank();
        }
    }
    (r.map_err(|e| e.to_string()), tell)
}

/// Is `action` still the conductor's own move: a Goto to the slide it is on while it counts the
/// lyrics up (it does from the Goto on, so blank means a Blank came since), a Blank or an Unblank
/// that matches whether it counts itself blank? An anchor or a hand move since moves it.
pub(super) fn holds(c: &Conductor, action: &Action) -> bool {
    match action {
        Action::Goto { global_index, .. } => !c.is_blank() && *global_index == c.current_index(),
        Action::Blank | Action::Unblank => c.is_blank() == matches!(action, Action::Blank),
        Action::Noop => true,
    }
}
