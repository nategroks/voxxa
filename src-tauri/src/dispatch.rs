//! The decision of what reaches the audience screen: turns one conductor
//! [`Action`] into presenter calls. Pure over the [`PresentationController`]
//! trait plus [`Sent`], so tests drive it with fake presenters
//! (`tests/dispatch.rs`); `commands::dispatch` wires it to the app.

use crate::aligner::Action::{self, Blank, Unblank};
use crate::presenters::CtlError::{self, Other, Unsupported};
use crate::presenters::{step_from, PresentationController, PresenterKind};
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
}

impl Sent {
    /// The one writer of `holding` and `stopped` (ADR-034 § 1): 1 HOLD on,
    /// 2 HOLD off, 0 HOLD toggled, 3 STOP FOLLOWING, 4 re-arm; the two flags
    /// are independent. Returns the code applied, the `kind_code` of the
    /// `operator` trace.
    pub fn follow(&mut self, op: u8) -> u8 {
        let op = op + u8::from(op == 0) * (2 - u8::from(!self.holding));
        self.holding = op == 1 || (self.holding && op != 2);
        self.stopped = op == 3 || (self.stopped && op != 4);
        op
    }
    /// 0 following, 1 holding, 2 stopped (a stop outranks a hold): `/state`.
    pub fn following(&self) -> u8 {
        u8::from(self.holding).max(2 * u8::from(self.stopped))
    }
    /// The one setter (ADR-025 § 2): the stepping loop on a failed key; V8b's
    /// verify and V13s's hold call it too. While set, `drive` sends no
    /// conductor move.
    pub fn mark_position_uncertain(&mut self) {
        self.position_uncertain = true;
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
        p.unblank().await?;
    }
    sent.blank = want;
    Ok(())
}

/// Is `title` the presentation the app has selected? Drivers that cannot
/// report it trust an operator action (the operator can see the app).
async fn presentation_is(p: &dyn PresentationController, title: &str, operator: bool) -> bool {
    if !p.capabilities().can_query_state {
        return operator;
    }
    let norm = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    // A subtitle in brackets ("Amazing Grace (My Chains Are Gone)", as
    // Planning Center lists it) is often not in the app's name.
    let want = norm(title.split('(').next().unwrap_or(title));
    match p.current_state().await.map(|s| s.presentation_name) {
        // The app's name may add to the title ("Be Thou My Vision (Irish)"),
        // never drop from it: "Grace" is not "Amazing Grace".
        Ok(Some(name)) => !want.is_empty() && norm(&name).contains(&want),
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
/// song-chip actions; conductor actions pass false.
pub async fn drive(
    p: &dyn PresentationController,
    sent: &mut Sent,
    action: &Action,
    voxxa_focused: bool,
    operator: bool,
) -> Result<(), CtlError> {
    let (song, slide, target, title) = match action {
        Action::Noop => return Ok(()),
        // ADR-022 § 4, ADR-034 § 2: the fire-time re-check. A move the conductor
        // fires under HOLD or STOP is cancelled here, a Blank included; the
        // operator's own actions pass and neither flag moves.
        _ if sent.following() > 0 && !operator => return Err(Other(HELD_MSG.into())),
        // A blank the driver cannot do: the conductor's is skipped, so a prayer
        // raises no red error; the operator's is refused (ADR-019 § 4).
        Blank | Unblank if !p.capabilities().can_blank && !operator => return Ok(()),
        Blank | Unblank if !p.capabilities().can_blank => return Err(Unsupported("blank")),
        Blank | Unblank => {
            let want = matches!(action, Blank);
            return set_blank(p, sent, want, voxxa_focused).await;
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
    // The operator's own move is the confirm (a Blank is not); a key that
    // fails part-way below sets the flag again. The manual step's Next and
    // Back come in as conductor Gotos and confirm in `commands::manual_step`.
    if operator {
        sent.confirm_position();
    }
    // Focus is checked only where a key is really pressed: a Goto that sends
    // nothing must still record where the screen is.
    // A toggle driver unblanks before it steps: in PowerPoint and Keynote any
    // key ends the black, so a step first and then the toggle would black out
    // the verse. Idempotent drivers unblank after the goto (ProPresenter's
    // unblank re-triggers the current slide).
    let unblank_first = is_toggle(p.kind()) && sent.blank;
    if p.capabilities().can_goto_slide {
        // Goto drivers address the slide inside the selected presentation.
        let new_song = sent.song != Some(song);
        if new_song && !presentation_is(p, title, operator).await {
            let _ = set_blank(p, sent, true, voxxa_focused).await;
            return Err(CtlError::Other(format!(
                "select \"{title}\" in your presentation app"
            )));
        }
        if unblank_first {
            set_blank(p, sent, false, voxxa_focused).await?;
        }
        if new_song || sent.global != Some(target) {
            p.goto_slide(slide).await?;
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
        *g += delta as i64;
    }
    // The operator's own key is the confirm (ADR-025 § 2).
    sent.confirm_position();
    Ok(())
}
