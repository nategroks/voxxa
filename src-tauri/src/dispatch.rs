//! The decision of what reaches the audience screen: turns one conductor
//! [`Action`] into presenter calls. Pure over the [`PresentationController`]
//! trait plus [`Sent`], so tests drive it with fake presenters
//! (`tests/dispatch.rs`); `commands::dispatch` wires it to the app.

use crate::aligner::Action::{self, Blank, Unblank};
use crate::position::manual::{begins, stopped, unless_stopped};
use crate::presenters::CtlError::{self, Other, Unsupported};
use crate::presenters::{open_song, step_from};
use crate::presenters::{PresentationController, PresenterKind, PresenterState};
use std::time::Duration;

/// What voxxa last sent to the presenter. voxxa has sent nothing at launch,
/// so it starts "no slide, not blanked".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sent {
    /// Setlist-global index of the last slide sent; None while unknown. It can
    /// go below 0: a Prev from the first song lands on a slide before it.
    pub global: Option<i64>,
    /// Song of that slide. Goto drivers address slides inside one presentation
    /// (one song), so a song change needs the right presentation selected.
    pub song: Option<usize>,
    /// voxxa last sent a blank. Toggle drivers depend on this being right.
    pub blank: bool,
    /// A move did not land where it was sent (a key failed part-way through
    /// a sequence), so where the app is is unknown. Private:
    /// written only by [`Sent::mark_position_uncertain`] (the one setter) and
    /// [`Sent::confirm_position`] (the one clearer); read by
    /// [`Sent::position_uncertain`].
    position_uncertain: bool,
    /// A Next or Back got no reply in time and may have arrived all the same: `global` may be off, and
    /// a person's own Next does not say so. Only "Yes" to the slide that is up ends this doubt
    /// ([`Sent::resume`]), or that the count itself is gone (another app or set).
    pub(crate) late_key: bool,
    /// STOP (Manual): no conductor move is sent until the big button re-arms. Private: written
    /// only by [`Sent::follow`], set by 3 and cleared by 4 (the re-arm).
    stopped: bool,
    /// The watchdog's own hold, the only hold there is. Private: written only by
    /// [`Sent::follow`], set by 5, cleared by 6, by the re-arm (4) and by the stale-hold clear with no session (2).
    watchdog: bool,
    /// The watchdog's current hold reason as the `get_status` code:
    /// 0 none, 3 `audio_gap`, 4 `decoder_stall`, 5 `slow`,
    /// 6 `sound_no_words`. Private: written only by [`Sent::set_watchdog_reason`].
    watchdog_reason: u8,
    /// The presenter probe's short automatic hold: from a first timeout until the
    /// probe's next clean ask decides, with the ticket of the session whose probe writes it.
    /// Written only by `Sent::unsure_ticket` and `Sent::hold_unsure`; `following()` does
    /// not read it. Those methods, `held`, `may_reconnect` and `reconnect` live in `position/`.
    pub(crate) unsure: crate::position::Unsure,
    /// How many times [`Sent::mark_position_uncertain`] has run: the probe's clean
    /// read lifts the check's own hold only while no mark has come since (`position/`).
    pub(crate) marks: u32,
    /// How many STOPs [`Sent::follow`] applied: a start's noted count (`position/`).
    pub(crate) stops: u32,
    /// Those of them that a person pressed as STOP (`position::manual`): they end a start until its
    /// microphone is open, which a hand move does not.
    pub(crate) presses: u32,
}

impl Sent {
    /// The one writer of `stopped` and `watchdog` : 3 STOP, 4 re-arm (the big
    /// button; the watchdog's hold too), 5 watchdog hold, 6 watchdog clear, 2 the
    /// watchdog's clear with no session (`readiness::gui`). The codes 0 and 1 are
    /// not used any more. The flags are independent. Returns the code applied, the `kind_code` of the
    /// `operator` trace.
    pub fn follow(&mut self, op: u8) -> u8 {
        self.stopped = op == 3 || (self.stopped && op != 4);
        self.stops = self.stops.wrapping_add(u32::from(op == 3));
        // The lock-free mirror the `manual` flag is decided from, before the `Sent` lock.
        crate::position::manual::MANUAL.store(self.stopped, std::sync::atomic::Ordering::Relaxed);
        self.watchdog = op == 5 || (self.watchdog && !matches!(op, 2 | 4 | 6));
        // The reason follows the flag: cleared with it, so `hold_reason` never names a
        // stale watchdog hold after a re-arm.
        self.watchdog_reason *= u8::from(self.watchdog);
        op
    }
    /// 0 following, 1 holding (the watchdog's), 2 stopped (a stop outranks a hold): `/state`.
    pub fn following(&self) -> u8 {
        u8::from(self.watchdog).max(2 * u8::from(self.stopped))
    }
    /// The watchdog thread's current reason as the `get_status` code: 0
    /// none, else 3..6. Kept beside the flag so a persisting cause names itself.
    pub fn set_watchdog_reason(&mut self, code: u8) {
        self.watchdog_reason = code;
    }
    /// Why the follower is holding, for `get_status`: 2 STOP (outranks),
    /// else the watchdog's named reason (3..6, or 0 none, kept 0 by `follow`). 1 is not
    /// used any more.
    pub fn hold_reason(&self) -> u8 {
        [self.watchdog_reason, 2][usize::from(self.stopped)]
    }
    /// The one setter: the stepping loop on a failed key, a
    /// jump that the app did not confirm. While set, `drive` sends no
    /// conductor move.
    pub fn mark_position_uncertain(&mut self) {
        self.position_uncertain = true;
        self.marks = self.marks.wrapping_add(1);
    }
    /// The setter for a key without a reply in time (`late_key`).
    fn mark_late_key(&mut self) {
        self.late_key = true;
        self.mark_position_uncertain();
    }
    /// The one clearer: the operator moved (Next, Back, a song chip), so the
    /// app is where they see it, unless a late key left the count in doubt.
    pub fn confirm_position(&mut self) {
        self.position_uncertain = self.late_key;
    }
    /// Is the app's position uncertain? The window shows it and `/state` reports it.
    pub fn position_uncertain(&self) -> bool {
        self.position_uncertain
    }
    /// The Resume card's answer: the screen shows `slide`, the one the card
    /// asked about, with 0, the one before it with -1, the one after with 1. Only
    /// while the position is uncertain, only while voxxa still counts that slide and
    /// only by one: a late or repeated answer changes nothing (false). After a
    /// late key only 0 ends the doubt: nobody can count how many such keys arrived,
    /// or what a person moved in between, so the card asks again, about the slide counted then.
    pub fn resume(&mut self, slide: i64, delta: i64) -> bool {
        if !(self.position_uncertain && self.global == Some(slide) && (-1..=1).contains(&delta)) {
            return false;
        }
        self.global = Some(slide + delta);
        self.late_key &= delta != 0;
        self.confirm_position();
        true
    }
}

pub const FOCUS_MSG: &str =
    "Click your slides app first. I can only change its slides while its window is in front.";
/// The refusal of a conductor move while the position is uncertain, logged by
/// the caller like the focus guard's (`presenter-error`; voxxad's `error` line).
pub const UNCERTAIN_MSG: &str = "a key failed part-way: move the slide by hand to confirm it";
/// The refusal of a conductor move while voxxa holds: STOP, the watchdog's hold or the probe's
/// short one.
pub const HELD_MSG: &str =
    "I'm holding. Press STOP, then “Let voxxa change slides”, to hand back to me.";

/// Drivers whose unblank presses the same toggle as blank.
fn is_toggle(kind: PresenterKind) -> bool {
    kind == PresenterKind::Keystroke
}

/// The keystroke driver types into the focused window. When that is voxxa,
/// the keys would land in voxxa's own shortcuts and loop, so refuse.
pub fn refuse_if_focused(
    p: &dyn PresentationController,
    voxxa_focused: bool,
) -> Result<(), CtlError> {
    if voxxa_focused && p.kind() == PresenterKind::Keystroke {
        return Err(CtlError::Other(FOCUS_MSG.into()));
    }
    Ok(())
}

/// A move whose read-backs disagreed holds every automatic move (through the one setter).
fn hold_unverified(sent: &mut Sent, r: Result<(), CtlError>) -> Result<(), CtlError> {
    r.inspect_err(|e| {
        if matches!(e, CtlError::Unverified(_)) {
            sent.mark_position_uncertain()
        }
    })
}

/// Blank or unblank. A toggle driver is only pressed when the wanted state
/// differs from what voxxa last sent; other drivers are idempotent.
async fn set_blank(
    p: &dyn PresentationController,
    sent: &mut Sent,
    want: bool,
    voxxa_focused: bool,
) -> Result<(), CtlError> {
    if sent.blank == want && is_toggle(p.kind()) {
        return Ok(());
    }
    refuse_if_focused(p, voxxa_focused)?;
    unless_stopped()?;
    match want {
        true => p.blank().await?,
        false => hold_unverified(sent, p.unblank().await)?,
    }
    sent.blank = want;
    Ok(())
}

/// A presentation name as compared: letters and digits, lower-cased. The
/// FreeShow driver maps the app's show names with it too.
pub fn norm_name(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// A setlist title as looked for in the app: a subtitle in brackets
/// ("Song A (Another Chorus)", as Planning Center lists it) is
/// often not in the app's name.
pub fn title_key(title: &str) -> String {
    norm_name(title.split('(').next().unwrap_or(title))
}

/// What is wrong when `title` is not the presentation the app has selected: the
/// ask to open it, or the app's own error when it does not answer. A lost app
/// has no other song up, and nobody can open one there.
async fn not_up(p: &dyn PresentationController, title: &str, operator: bool) -> Option<CtlError> {
    let want = title_key(title);
    let up = match p.current_state().await {
        // The app's name may add to the title ("Song B (Old Tune)"),
        // never drop from it: "Song" is not "Song A".
        Ok(PresenterState {
            presentation_name: Some(name),
            ..
        }) => !want.is_empty() && norm_name(&name).contains(&want),
        // Ids and no name (FreeShow): the id match needs `{item.show_id}`,
        // so the operator is trusted as with a driver that reports nothing.
        Ok(PresenterState {
            presentation_id: Some(_),
            ..
        }) => operator,
        // Drivers that cannot report it trust an operator action (the operator
        // can see the app).
        Err(Unsupported(_)) => operator,
        // FreeShow's cleared output is an error of this kind too, but it answers.
        Err(e) if !matches!(e, Other(_)) || !p.answers().await => return Some(e),
        _ => false,
    };
    (!up).then(|| Other(open_song(p.kind(), title)))
}

/// Does `commands::dispatch` tell the GUI (`slide-advanced`)? When `drive`
/// was Ok, or a refusal still moved the song or slide in `sent`: the
/// song-change ask records the new song's first slide, so the
/// stage and the song strip follow. The guard's refusal and the goto drivers'
/// `open_song` leave the position as it was (a blank may change) and tell nothing.
pub fn tell_gui(ok: bool, before: Sent, after: Sent) -> bool {
    ok || (before.global, before.song) != (after.global, after.song)
}

/// Send one conductor action. `operator` marks button, tray, HTTP and
/// song-chip actions; conductor actions pass false. `song_slides` is the slide
/// count the loaded setlist defines for the Goto's song
/// (`Conductor::bound`); `None` leaves that bound unchecked. When the caller said that
/// the send is voxxa's own ([`begins`]), a STOP that waits for it wins over all that has not gone
/// yet ([`unless_stopped`]).
pub async fn drive(
    p: &dyn PresentationController,
    sent: &mut Sent,
    action: &Action,
    voxxa_focused: bool,
    operator: bool,
    song_slides: Option<usize>,
) -> Result<(), CtlError> {
    let (song, slide, target, title) = match action {
        Action::Noop => return Ok(()),
        // The fire-time re-check. A move the conductor
        // fires under STOP or an automatic hold (the watchdog's, the probe's
        // short one) is cancelled here, a Blank included; the operator's own
        // actions pass and no flag moves.
        _ if sent.held() && !operator => return Err(Other(HELD_MSG.into())),
        // A blank the driver cannot do: the conductor's is skipped, so a prayer
        // raises no red error; the operator's is refused.
        Blank | Unblank if !p.capabilities().can_blank && !operator => return Ok(()),
        Blank | Unblank if !p.capabilities().can_blank => return Err(Unsupported("blank")),
        // A conductor blank or unblank reads the output first (the check).
        Blank | Unblank => {
            p.refuse_if_moved(!operator).await?;
            return set_blank(p, sent, matches!(action, Blank), voxxa_focused).await;
        }
        // After a move that did not land, nothing automatic moves
        // until the operator does. A Blank or Unblank (above) moves no slide.
        _ if sent.position_uncertain() && !operator => return Err(Other(UNCERTAIN_MSG.into())),
        Action::Goto {
            song_index,
            slide_in_song,
            global_index,
            song_title,
            ..
        } => (
            *song_index,
            *slide_in_song as u32,
            *global_index as i64,
            song_title.as_str(),
        ),
    };
    // voxxa moves only to a slide the loaded song defines. Any other
    // target is refused before a request, with the numbers, and holds every
    // automatic move until the operator confirms.
    if let Some(n) = song_slides.filter(|&n| slide as usize >= n) {
        sent.mark_position_uncertain();
        let why = format!("slide {} is past the song's {n} slides", slide + 1);
        return Err(Other(why));
    }
    unless_stopped()?;
    let new_song = sent.song != Some(song);
    let jumps = p.capabilities().can_goto_slide && (new_song || sent.global != Some(target));
    if p.capabilities().can_goto_slide {
        // Goto drivers address the slide inside the selected presentation. A
        // song change, and the song chip, select it first;
        // a driver that cannot (`Ok(false)`) is asked by name as before.
        let selected = (new_song || operator) && p.select_presentation(title, !operator).await?;
        let why = match new_song && !selected {
            true => not_up(p, title, operator).await,
            false => None,
        };
        // A selection that went has ended a clear too, and the song's first slide is up.
        let first = selected.then_some((target - i64::from(slide), song));
        stopped(sent, first, unless_stopped())?;
        if let Some(why) = why {
            let _ = set_blank(p, sent, true, voxxa_focused).await;
            return Err(why);
        }
        if jumps {
            // Fire once, then verify: two
            // read-backs that disagree hold every automatic move.
            let jumped = hold_unverified(sent, p.goto_slide(slide).await);
            stopped(sent, first, jumped)?;
        }
    } else if let Some(cur) = step_from(p, sent, (song, slide, target, title))? {
        // Keystroke-style drivers step through the setlist with next/prev.
        // With nothing sent yet the position is unknown, so nothing is pressed,
        // except where songs open on a blank (WorshipTools Presenter: see
        // `step_from`, which also asks for the song changes keys can't make).
        let (delta, fwd) = (target - cur, target > cur);
        // A toggle driver unblanks before it steps: in PowerPoint and Keynote any
        // key ends the black, so a step first and then the toggle would black out
        // the verse. Idempotent drivers unblank after the goto (ProPresenter's
        // unblank re-triggers the current slide).
        if is_toggle(p.kind()) {
            set_blank(p, sent, false, voxxa_focused).await?;
        }
        for i in 0..delta.unsigned_abs() {
            if i > 0 {
                tokio::time::sleep(Duration::from_millis(60)).await;
            }
            // Focus is checked only where a key is really pressed: a Goto that sends
            // nothing must still record where the screen is.
            refuse_if_focused(p, voxxa_focused)?;
            unless_stopped()?;
            // Counted per key: a key that fails part-way leaves
            // the position at the last key that went, flagged uncertain. A
            // first key that fails sent nothing (the guard's refusal): certain,
            // but one without a reply in time may have arrived.
            let key = if fwd { p.next_slide() } else { p.prev_slide() };
            key.await.inspect_err(|e| match e.no_reply() {
                true => sent.mark_late_key(),
                false if i > 0 => sent.mark_position_uncertain(),
                false => {}
            })?;
            // The song too: `cur` counts in the target song's slots (a passed
            // WorshipTools blank, `step_from`), so the pair stays consistent.
            (sent.global, sent.song) = (Some(cur + (i as i64 + 1) * delta.signum()), Some(song));
        }
    }
    // Every driver records the song, the stepping ones too.
    (sent.global, sent.song) = (Some(target), Some(song));
    // The operator's own move is the confirm (a Blank is not), once it landed:
    // one that returned early above confirms nothing. The manual step's Next and Back
    // come in as conductor Gotos and confirm in `position::manual::step_on`.
    if operator {
        sent.confirm_position();
    }
    if sent.blank {
        // A jump that went has ended a clear by itself, so there a STOP leaves no empty screen in mind.
        // After a key, or with nothing sent, the screen is still dark.
        let lit = set_blank(p, sent, false, voxxa_focused).await;
        stopped(sent, jumps.then_some((target, song)), lit)?;
    }
    Ok(())
}

/// The operator's Next/Prev with no song active: one raw key. Like a Goto,
/// a toggle driver unblanks first: any key ends PowerPoint's black, so the
/// key alone would leave `sent.blank` inverted. Other drivers are unchanged.
pub async fn step(
    p: &dyn PresentationController,
    sent: &mut Sent,
    delta: i32,
    voxxa_focused: bool,
) -> Result<(), CtlError> {
    // One key is one slide whatever `delta` says, and 0 is no step.
    if delta == 0 {
        return Err(Other("no step: Next is 1, Back one -1".into()));
    }
    begins(false);
    refuse_if_focused(p, voxxa_focused)?;
    if is_toggle(p.kind()) {
        set_blank(p, sent, false, voxxa_focused).await?;
    }
    let fwd = delta > 0;
    let key = if fwd { p.next_slide() } else { p.prev_slide() };
    // Where voxxa counts the slides, a key without a reply in time leaves the count in doubt.
    let counts = sent.global.is_some() && !p.capabilities().can_goto_slide;
    key.await.inspect_err(|e| {
        if counts && e.no_reply() {
            sent.mark_late_key()
        }
    })?;
    // An unknown position stays unknown until a detection places the deck.
    if let Some(g) = sent.global.as_mut() {
        *g += i64::from(delta.signum());
    }
    // OpenSong's black stays through a Next: lift it once the slide is there.
    if sent.blank && p.kind() == PresenterKind::OpenSong {
        set_blank(p, sent, false, voxxa_focused).await?;
    }
    // ProPresenter's Next and Back trigger a slide, and that ends a clear. A toggle driver unblanked
    // above; the other apps are asked at the next start (`position::rearm_on`).
    sent.blank &= p.kind() != PresenterKind::ProPresenter7Rest;
    // The operator's own key is the confirm.
    sent.confirm_position();
    Ok(())
}
