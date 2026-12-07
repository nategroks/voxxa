//! Where the presentation app is and whether it answers (ADR-036's row). T-03: the reconnect rule
//! and the short automatic hold on `Sent`.

// The `Sent` methods T-03 adds, here and not in `dispatch.rs` (the wiring row, T-03 § 6). Outside
// `dispatch.rs` they reach STOP, the holds and the uncertain position only through their public
// writers, which they do not call; they write only `unsure`, the field T-03 adds.
impl crate::dispatch::Sent {
    /// May the presentation app be reconnected? Refused while a session runs and voxxa follows
    /// (`following()` 0, or 1 under a short automatic watchdog hold); allowed in Manual or Off.
    /// A read only: nothing changes.
    pub fn may_reconnect(&self, running: bool) -> Result<(), String> {
        if running && self.following() < 2 {
            return Err("Stop following first, then connect.".into());
        }
        Ok(())
    }
    /// After the new driver is swapped in: nothing has been sent to it yet, so the sent slide is
    /// forgotten; STOP, the holds and the uncertain position are kept.
    pub fn reconnect(&mut self) {
        (self.global, self.song, self.blank) = (None, None, false);
    }
    /// Is every conductor move held: a person's HOLD or STOP, the watchdog's hold, or the probe's
    /// short automatic hold? `drive` refuses a conductor move while it is.
    pub fn held(&self) -> bool {
        self.following() > 0 || self.unsure
    }
    /// The probe's short automatic hold (T-03, FA-102), set at a first timeout and lifted by the
    /// next clean answer or the probe's exit. `following()` does not read it.
    pub fn hold_unsure(&mut self, on: bool) {
        self.unsure = on;
    }
}
