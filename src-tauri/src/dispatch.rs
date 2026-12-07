//! The decision of what reaches the audience screen: turns one conductor
//! [`Action`] into presenter calls. Pure over the [`PresentationController`]
//! trait plus [`Sent`], so tests drive it with fake presenters
//! (`tests/dispatch.rs`); `commands::dispatch` wires it to the app.

use crate::aligner::Action::{self, Blank, Unblank};
use crate::presenters::CtlError::{self, Other, Unsupported};
use crate::presenters::{step_from, PresentationController, PresenterKind, PresenterState};
use std::time::Duration;

/// What Voxxa last sent to the presenter. Voxxa has sent nothing at launch,
/// so it starts "no slide, not blanked".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sent {
    /// Setlist-global index of the last slide sent; None while unknown. It can
    /// go below 0: a Prev from the first song lands on a slide before it.
    pub global: Option<i64>,
    /// Song of that slide. Goto drivers address slides inside one presentation
    /// (one song), so a song change needs the right presentation selected.
    pub song: Option<usize>,
    /// Voxxa last sent a blank. Toggle drivers depend on this being right.
    pub blank: bool,
    /// A move did not land where it was sent (a key failed part-way through
    /// a sequence), so where the app is is unknown (ADR-025 § 2). Private:
    /// written only by [`Sent::mark_position_uncertain`] (the one setter) and
    /// [`Sent::confirm_position`] (the one clearer); read by
    /// [`Sent::position_uncertain`].
    position_uncertain: bool,
    /// HOLD (ADR-034 § 2): no conductor move is sent. Private: written only
    /// by [`Sent::follow`], set by 1 and cleared by 2 (a second HOLD, `/resume`).
    holding: bool,
    /// STOP FOLLOWING: no conductor move is sent for the rest of the session.
    /// Private: written only by [`Sent::follow`], set by 3 and cleared by 4
    /// (Off then Songs).
    stopped: bool,
    /// The watchdog's own hold (ADR-034 § 3), beside the operator's so its
    /// auto-clear never releases a HOLD a person pressed. Private: written
    /// only by [`Sent::follow`], set by 5, cleared by 6 and by Resume (2).
    watchdog: bool,
    /// The watchdog's current hold reason as the `get_status` code (V21, ADR-034
    /// amendment 2): 0 none, 3 `audio_gap`, 4 `decoder_stall`, 5 `slow`,
    /// 6 `sound_no_words`. Private: written only by [`Sent::set_watchdog_reason`].
    watchdog_reason: u8,
    /// The presenter probe's short automatic hold (T-03, FA-102): from a first timeout until the
    /// probe's next clean ask decides. Written only by `Sent::hold_unsure`; `following()` does not
    /// read it. That method, `held`, `may_reconnect` and `reconnect` live in `position/`.
    pub(crate) unsure: bool,
    /// How many times [`Sent::mark_position_uncertain`] has run (T-06 round 4): the probe's clean
    /// read lifts the check's own hold only while no mark has come since (`position/`).
    pub(crate) marks: u32,
}

impl Sent {
    /// The one writer of `holding`, `stopped` and `watchdog` (ADR-034 §§ 1
    /// and 3): 1 HOLD on, 2 HOLD off (Resume: the watchdog's hold too), 0 HOLD
    /// toggled, 3 STOP FOLLOWING, 4 re-arm, 5 watchdog hold, 6 watchdog clear;
    /// the flags are independent. Returns the code applied, the `kind_code`
    /// of the `operator` trace.
    pub fn follow(&mut self, op: u8) -> u8 {
        let op = op + u8::from(op == 0) * (2 - u8::from(!self.holding));
        self.holding = op == 1 || (self.holding && op != 2);
        self.stopped = op == 3 || (self.stopped && op != 4);
        // T-06: the lock-free mirror the `manual` flag is decided from, before the `Sent` lock.
        crate::position::manual::MANUAL.store(self.stopped, std::sync::atomic::Ordering::Relaxed);
        self.watchdog = op == 5 || (self.watchdog && !matches!(op, 2 | 6));
        // The reason follows the flag (V21): cleared with it, so `hold_reason` never names a
        // stale watchdog hold after a Resume.
        self.watchdog_reason *= u8::from(self.watchdog);
        op
    }
    /// 0 following, 1 holding (a person's HOLD or the watchdog's), 2 stopped
    /// (a stop outranks a hold): `/state`.
    pub fn following(&self) -> u8 {
        u8::from(self.holding || self.watchdog).max(2 * u8::from(self.stopped))
    }
    /// The watchdog thread's current reason as the `get_status` code (V21): 0
    /// none, else 3..6. Kept beside the flag so a persisting cause names itself.
    pub fn set_watchdog_reason(&mut self, code: u8) {
        self.watchdog_reason = code;
    }
    /// Why the follower is holding, for `get_status` (V21, ADR-034 amendment 2): 2 STOP (outranks),
    /// 1 the operator's HOLD, else the watchdog's named reason (3..6, or 0 none, kept 0 by `follow`).
    pub fn hold_reason(&self) -> u8 {
        [[self.watchdog_reason, 1][usize::from(self.holding)], 2][usize::from(self.stopped)]
    }
    /// The one setter (ADR-025 § 2): the stepping loop on a failed key; V8b's
    /// verify and V13s's hold call it too. While set, `drive` sends no
    /// conductor move.
    pub fn mark_position_uncertain(&mut self) {
        self.position_uncertain = true;
        self.marks = self.marks.wrapping_add(1);
    }
    /// The one clearer: the operator moved (Next, Back, a song chip), so the
    /// app is where they see it.
    pub fn confirm_position(&mut self) {
        self.position_uncertain = false;
    }
    /// Is the app's position uncertain? V14 shows it; V13s's `/state` reports it.
    pub fn position_uncertain(&self) -> bool {
        self.position_uncertain
    }
    /// The Resume card's answer (V14): the screen shows the slide voxxa counts
    /// (`global`, the one the card asked about) with 0, the one before it with
    /// -1, the one after with 1. Only while the position is uncertain and only
    /// by one slide: a late or repeated answer changes nothing (false).
    pub fn resume(&mut self, delta: i64) -> bool {
        let answered = self.position_uncertain && (-1..=1).contains(&delta);
        if answered {
            self.global = self.global.map(|g| g + delta);
            self.confirm_position();
        }
        answered
    }
}

pub const FOCUS_MSG: &str = "focus your presentation app: Voxxa's own window has the keyboard";
/// The refusal of a conductor move while the position is uncertain, logged by
/// the caller like the focus guard's (`presenter-error`; voxxad's `error` line).
pub const UNCERTAIN_MSG: &str = "a key failed part-way: press Next or Back to confirm the slide";
/// The refusal while HOLD or STOP FOLLOWING (FA-62's words land with V10 and V14).
pub const HELD_MSG: &str = "voxxa is holding: press HOLD again, or Off then Songs after a stop";

/// Drivers whose unblank presses the same toggle as blank.
fn is_toggle(kind: PresenterKind) -> bool {
    matches!(kind, PresenterKind::Keystroke | PresenterKind::OpenSong)
}

/// The keystroke driver types into the focused window. When that is Voxxa,
/// the keys would land in Voxxa's own shortcuts and loop, so refuse.
pub fn refuse_if_focused(
    p: &dyn PresentationController,
    voxxa_focused: bool,
) -> Result<(), CtlError> {
    if voxxa_focused && p.kind() == PresenterKind::Keystroke {
        return Err(CtlError::Other(FOCUS_MSG.into()));
    }
    Ok(())
}

/// A move whose one read-back disagreed or never came holds every automatic
/// move (ADR-032 Decision 7, through ADR-025 § 2's one setter).
fn hold_unverified(sent: &mut Sent, r: Result<(), CtlError>) -> Result<(), CtlError> {
    r.inspect_err(|e| {
        if matches!(e, CtlError::Unverified(_)) {
            sent.mark_position_uncertain()
        }
    })
}

/// Blank or unblank. A toggle driver is only pressed when the wanted state
/// differs from what Voxxa last sent; other drivers are idempotent.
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
    if want {
        p.blank().await?;
    } else {
        hold_unverified(sent, p.unblank().await)?;
    }
    sent.blank = want;
    Ok(())
}

/// A presentation name as compared: letters and digits, lower-cased. The
/// FreeShow driver maps the app's show names with it too (ADR-032 Decision 5).
pub fn norm_name(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// A setlist title as looked for in the app: a subtitle in brackets
/// ("Amazing Grace (My Chains Are Gone)", as Planning Center lists it) is
/// often not in the app's name.
pub fn title_key(title: &str) -> String {
    norm_name(title.split('(').next().unwrap_or(title))
}

/// Is `title` the presentation the app has selected? Drivers that cannot
/// report it trust an operator action (the operator can see the app).
async fn presentation_is(p: &dyn PresentationController, title: &str, operator: bool) -> bool {
    if !p.capabilities().can_query_state {
        return operator;
    }
    let want = title_key(title);
    match p.current_state().await {
        // The app's name may add to the title ("Be Thou My Vision (Irish)"),
        // never drop from it: "Grace" is not "Amazing Grace".
        Ok(PresenterState {
            presentation_name: Some(name),
            ..
        }) => !want.is_empty() && norm_name(&name).contains(&want),
        // Ids and no name (FreeShow): the id match needs `{item.show_id}`
        // (V17), so the operator is trusted as with a driver that reports nothing.
        Ok(PresenterState {
            presentation_id: Some(_),
            ..
        }) => operator,
        _ => false,
    }
}

/// Does `commands::dispatch` tell the GUI (`slide-advanced`)? When `drive`
/// was Ok, or a refusal still moved the song or slide in `sent`: the
/// song-change ask records the new song's first slide (ADR-019 § 3), so the
/// stage and the song strip follow. The guard's refusal and the goto drivers'
/// "select …" leave the position as it was (a blank may change) and tell nothing.
pub fn tell_gui(ok: bool, before: Sent, after: Sent) -> bool {
    ok || (before.global, before.song) != (after.global, after.song)
}

/// Send one conductor action. `operator` marks button, tray, HTTP and
/// song-chip actions; conductor actions pass false. `song_slides` is the slide
/// count the loaded setlist defines for the Goto's song (FA-102,
/// `Conductor::bound`); `None` leaves that bound unchecked.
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
        // ADR-022 § 4, ADR-034 § 2: the fire-time re-check. A move the conductor
        // fires under HOLD, STOP or an automatic hold (the watchdog's, the probe's
        // short one, T-03) is cancelled here, a Blank included; the operator's own
        // actions pass and no flag moves.
        _ if sent.held() && !operator => return Err(Other(HELD_MSG.into())),
        // A blank the driver cannot do: the conductor's is skipped, so a prayer
        // raises no red error; the operator's is refused (ADR-019 § 4).
        Blank | Unblank if !p.capabilities().can_blank && !operator => return Ok(()),
        Blank | Unblank if !p.capabilities().can_blank => return Err(Unsupported("blank")),
        // T-06 Amendment 2: a conductor blank or unblank reads the output first (the check).
        Blank | Unblank => {
            p.refuse_if_moved(!operator).await?;
            return set_blank(p, sent, matches!(action, Blank), voxxa_focused).await;
        }
        // ADR-025 § 2: after a move that did not land, nothing automatic moves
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
    // FA-102: voxxa moves only to a slide the loaded song defines. Any other
    // target is refused before a request, with the numbers, and holds every
    // automatic move until the operator confirms (ADR-025 § 2).
    if let Some(n) = song_slides.filter(|&n| slide as usize >= n) {
        sent.mark_position_uncertain();
        let why = format!("slide {} is past the song's {n} slides", slide + 1);
        return Err(Other(why));
    }
    // Focus is checked only where a key is really pressed: a Goto that sends
    // nothing must still record where the screen is.
    // A toggle driver unblanks before it steps: in PowerPoint and Keynote any
    // key ends the black, so a step first and then the toggle would black out
    // the verse. Idempotent drivers unblank after the goto (ProPresenter's
    // unblank re-triggers the current slide).
    let unblank_first = is_toggle(p.kind()) && sent.blank;
    if p.capabilities().can_goto_slide {
        // Goto drivers address the slide inside the selected presentation. A
        // song change, and the song chip, select it first (ADR-032 Decision
        // 5); a driver that cannot (`Ok(false)`) is asked by name as before.
        let new_song = sent.song != Some(song);
        let selected = (new_song || operator) && p.select_presentation(title, !operator).await?;
        if new_song && !selected && !presentation_is(p, title, operator).await {
            let _ = set_blank(p, sent, true, voxxa_focused).await;
            return Err(CtlError::Other(format!(
                "select \"{title}\" in your presentation app"
            )));
        }
        if unblank_first {
            set_blank(p, sent, false, voxxa_focused).await?;
        }
        if new_song || sent.global != Some(target) {
            // Fire, then verify once (ADR-032 Decision 7): a read-back that
            // disagrees or never comes holds every automatic move (ADR-025 § 2).
            hold_unverified(sent, p.goto_slide(slide).await)?;
        }
    } else if let Some(cur) = step_from(p, sent, (song, slide, target, title))? {
        // Keystroke-style drivers step through the setlist with next/prev.
        // With nothing sent yet the position is unknown, so nothing is pressed,
        // except where songs open on a blank (WorshipTools Presenter: see
        // `step_from`, which also asks for the song changes keys can't make).
        let (delta, fwd) = (target - cur, target > cur);
        if delta != 0 {
            refuse_if_focused(p, voxxa_focused)?;
        }
        if unblank_first {
            set_blank(p, sent, false, voxxa_focused).await?;
        }
        for i in 0..delta.unsigned_abs() {
            if i > 0 {
                tokio::time::sleep(Duration::from_millis(60)).await;
            }
            // Counted per key (ADR-025 § 2): a key that fails part-way leaves
            // the position at the last key that went, flagged uncertain. A
            // first key that fails sent nothing (the guard's refusal): certain.
            let key = if fwd { p.next_slide() } else { p.prev_slide() };
            key.await.inspect_err(|_| {
                if i > 0 {
                    sent.mark_position_uncertain()
                }
            })?;
            // The song too: `cur` counts in the target song's slots (a passed
            // WorshipTools blank, `step_from`), so the pair stays consistent.
            (sent.global, sent.song) = (Some(cur + (i as i64 + 1) * delta.signum()), Some(song));
        }
    }
    // Every driver records the song, the stepping ones too (ADR-019 § 3).
    (sent.global, sent.song) = (Some(target), Some(song));
    // The operator's own move is the confirm (a Blank is not), once it landed (T-06 round 5,
    // FA-102): one that returned early above confirms nothing. The manual step's Next and Back
    // come in as conductor Gotos and confirm in `commands::manual_step`.
    if operator {
        sent.confirm_position();
    }
    if sent.blank {
        set_blank(p, sent, false, voxxa_focused).await?;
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
    // One key is one slide whatever `delta` says, and 0 is no step (V14 review).
    if delta == 0 {
        return Err(Other("no step: Next is 1, Back one -1".into()));
    }
    refuse_if_focused(p, voxxa_focused)?;
    if is_toggle(p.kind()) {
        set_blank(p, sent, false, voxxa_focused).await?;
    }
    if delta > 0 {
        p.next_slide().await?;
    } else {
        p.prev_slide().await?;
    }
    // An unknown position stays unknown until a detection places the deck.
    if let Some(g) = sent.global.as_mut() {
        *g += i64::from(delta.signum());
    }
    // The operator's own key is the confirm (ADR-025 § 2).
    sent.confirm_position();
    Ok(())
}
