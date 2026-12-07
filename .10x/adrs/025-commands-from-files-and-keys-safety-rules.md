# ADR-025: Safety rules for every command voxxa sends: keys go only to a known window, positions are counted per key, files never run programs freely

**Status:** Accepted for §§ 1–4 and § 6 (2026-11-28, V8-lite's Phase 2 check, on the founder's go of 2026-11-27 on the round-3 outputs — the commit gate of `specs/2026-11-24-process.md` § 3, recorded in `specs/2026-11-24-founder-action-items.md:239-240` after batch 6 (`:231`) — and FA-72 as answered 2026-11-27 (`:236`: V8 steps 2–4 deferred, after V8c proves re-anchor); § 5's file-command controls stay deferred per FA-33, option (a) (`:538-542`; spec § 4.6 "not built in v1", `specs/2026-11-24-church-autoadvance-spec.md:477`, `:805`); § 7 stays Proposed until V8b and V13 build it; § 2's per-key position is what V8-lite builds (status note below). Was Proposed (2026-11-24) · **Date:** 2026-11-24 · **Feature:** church-autoadvance · **Reversibility:** Easy (guards; nothing users depend on) · **Owner:** nategroks · **Author:** 10x-Team synthesiser (Security Engineer lens), from drafts 11, 14 and review 20

Amends ADR-006's keystroke fallback (every keystroke profile gets a target, not only WorshipTools). Constrains ADR-024.

## Context
- Only the WorshipTools profile checks the front window (`src-tauri/src/presenters/keystroke.rs:59-63`). Every other keystroke profile types into whatever is in front; `voxxad --presenter keystroke` has no window to check and types into a terminal if one is focused (`docs/INTEGRATIONS.md:260-266`).
- Dispatch sends N Rights 60 ms apart and writes `sent.global` only after the loop; an error mid-loop returns early with the position stale (`src-tauri/src/dispatch.rs:163-175`). WorshipTools has no read-back to notice (review 20 S-10).
- Presenter run as administrator silently drops synthetic keys (runbook; review 20 S-12) **[UNVERIFIED that SendInput reports no error]**.
- The founder asked for CLI commands paired with the layout. Draft 14 proposed a `run` argv in `layout.json` fired by heard phrases; review 20 rated it Critical (S-01). Draft 11 proposed an allowlist with hashes and trust-on-first-use, with gaps (S-03, S-05).
- Strategy rank 4: zero outbound network calls during a service (`.10x/specs/2026-10-24-software-strategy.md:29`).

## Decision
1. **Every keystroke profile has a target.** Profiles without a known executable capture one: when Songs is turned on, the operator clicks the presentation window and voxxa records its process. Keys go only to that process; otherwise nothing is sent and the light is amber ("Bring <app> to the front."). `voxxad --presenter keystroke` refuses to start without `--target-exe <name>` (V8; ≤ 5 lines of ADR-028's voxxad share). The WorshipTools guard additionally checks the foreground window class or title from a booth test card (S-11), once the card exists.
2. **Positions are counted per key.** `sent.global` moves by ±1 after each key that succeeds. If a sequence fails part-way, `position_uncertain` is set: no automatic moves until the operator confirms where the app is (the Resume card asks in the app's terms, with no default button).
3. **Elevated targets are refused** with a red sentence when the target process is elevated and voxxa is not.
4. **No free program execution.** No `run` key in any file; the validator refuses it.
5. **CLI steps are not built in v1.** If ever built, all of these hold:
   - off unless `layout.json` has a `programs` allowlist; never callable from a service file or a cue in `auto`;
   - absolute path inside `%ProgramFiles%` or `<church_root>\tools`; voxxa copies the program to a voxxa-owned folder, hashes the copy (SHA-256) and runs the copy;
   - refused types: `.bat`, `.cmd`, `.vbs`, `.js`, `.hta`, `.lnk`; refused basenames: cmd, powershell (except below), pwsh, wscript, cscript, mshta, rundll32, regsvr32, curl, bitsadmin;
   - the only interpreters: `C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -File <pinned .ps1>` (the script refuses `Import-Module`, dot-sourcing, `iex`, `Invoke-Expression`: best effort) and `osascript <pinned .scpt>`;
   - argv from typed placeholders only (u32, app token, parsed scripture reference); no placeholder for heard words, titles or slide text;
   - cleared environment (`SystemRoot`, fixed `PATH`, `TEMP`), null stdin, 2 s timeout (max 5 s), output discarded, exit code and duration logged;
   - approval only through the GUI, stored outside the church folder (`%LOCALAPPDATA%\com.voxxa.app\trust\`, Tauri's app-local-data folder) as an HMAC over (canonical path, SHA-256, approved-at) keyed by a secret in the OS credential store; any mismatch → hints only.
6. **HTTP and WebSocket steps** (when a profile's steps are enabled): only GET/POST; only the configured presenter host; non-loopback hosts show an amber "credentials cross the network unencrypted" warning, pin the IP and the identity response; multi-step moves on apps that can blank run blank → steps → unblank and stay blank with "position unknown" if any step fails; steps are never retried automatically.
7. **Refused app actions** (compiled into each profile): content-editing or free-text actions (FreeShow `create_show`, `set_plain_text`, `set_show`, `add_group`, `rearrange_groups`, `send_rest_command`, `emit_action`, `delete_project`, `remove_project_item`; ProPresenter `PUT`/`DELETE`, stage messages, messages with text tokens; OpenSong alerts and song loads); global key refusals: Esc, Enter, Alt+Tab, Alt+F4, Ctrl+W/Q/N/O/S/P/V, Delete, F10 (except where a test card proves it safe), any Win-key chord, Ctrl+Alt+Del; at most 4 chords per action.

## Alternatives Considered
| Alternative | Pros | Cons | Why Not |
|---|---|---|---|
| `run` argv in the layout without a shell (draft 14) | covers any API through `curl.exe` | the file is the payload, speech the trigger; `PATH` hijack; breaks "no outbound calls" | Critical finding S-01 |
| Trust-on-first-use hashes in `<church_root>\trusted.json` (draft 11) | simple | whoever edits the file edits the trust record | trust outside the church folder, HMAC (S-03) |
| Keep the universal profile unguarded (today) | no setup | types into chats, browsers, terminals; the follower moves more often | target for every keystroke profile (S-09) |
| Re-read the app's position after every key | exact | WorshipTools has no read-back | per-key counting plus an uncertainty flag; read-back (#185, Q12) where possible |

## Consequences
### Positive
- Closes a pre-existing wrong-slide bug before the follower makes more moves.
- The founder's "CLI commands" exist as a safe inbound surface (the HTTP API from any shell) and a documented, gated outbound design.
### Negative
- The universal profile needs one extra click per service; `voxxad` keystroke users must name the target.
- No outbound CLI integrations in v1.
### Risks
- The elevation check may need Win32 calls whose cost is unverified.
- Window-class checks depend on the app's version; a changed class shows amber, never a silent pass.

## Dependencies
- Depends on: ADR-006, ADR-019, ADR-028 (budget for dispatch changes).
- Constrains: ADR-024, every future driver.
- Plan steps: V8 (dispatch and keystroke safety), V13 (refusals in the validator).

## Review trigger
A church asks for a CLI integration; an app adds a read-back API; a key sent to a wrong window is reported.

## Status note (2026-11-28, V8-lite; `v8l/final`, the comparator's merge of lanes `v8l/10x` and `v8l/ponytail`)
- **Accepted:** §§ 1–4 and § 6, on the founder's go of 2026-11-27 on the round-3 outputs (the commit gate in `specs/2026-11-24-process.md` § 3, recorded in `specs/2026-11-24-founder-action-items.md:239-240` after batch 6, `:231`) and FA-72 as answered 2026-11-27 (`:236`: V8 steps 2–4 deferred, after V8c proves re-anchor). § 5 stays deferred: FA-33 recommends option (a), "defer until a named need" (`:538-542`); the spec carries it as "not built in v1" (`specs/2026-11-24-church-autoadvance-spec.md:477`, `:805`); no per-line founder answer to FA-33 is recorded, the blanket line `:239` covers it (inferred). § 7 is unchanged, Proposed, for V8b's and V13's refusal lists.
- **Built by V8-lite (§ 2)** in `src-tauri/src/dispatch.rs` and one line of `src-tauri/src/commands/mod.rs`: the flag is the private field `Sent::position_uncertain` (`dispatch.rs:28`); the one setter `Sent::mark_position_uncertain` (`:35`), the one clearer `Sent::confirm_position` (`:40`), the reader `Sent::position_uncertain()` (`:44`); nothing else can write it (private: a `Sent { .. }` literal outside the module no longer compiles). The stepping loop writes `(sent.global, sent.song)` after each key that went (`:214`; the song too, in the target song's slots, so `step_from`'s count of the blank a WorshipTools song opens on stays right after a lost key, #183) and calls the setter when a key fails after one went (`:207-211`). `drive` holds a conductor Goto while the flag is set (`:145`, a guarded arm after the Blank and Unblank arms) with `UNCERTAIN_MSG` (`:52`), logged by the caller like the focus guard's refusal, nothing sent; a conductor Blank or Unblank moves no slide and still goes through (a Blank hides; an Unblank shows the slide the app already shows). The confirm is the operator's own move: an operator Goto (the song chip, `:162-164`), the raw key with no song active (`:248`), and the manual step's Next or Back with a song active, which `commands::manual_step` dispatches as a conductor Goto (ADR-019 § 3: it must not vouch for a new song) and clears for first (`commands/mod.rs:604`); a key that fails part-way sets the flag again; an operator Blank is not a confirm. No `position_confirmed` command (nobody could call one before V13a and V14); the Resume card this section describes (asks in the app's terms, no default button) is V14's and becomes the clearer's next caller.
- **"Part-way":** a first key that fails sent nothing (the WorshipTools guard's pre-send refusal, `presenters/keystroke.rs:249-256`, ADR-019 § 2; the focus guard), so the position stays certain and the conductor resumes by itself once the app is in front (Q9W's amber flow unchanged; `tests/worshiptools.rs`, `the_song_change_ask_tells_the_gui_and_the_guards_refusal_does_not`, pins `sent` unchanged after the ask). The flag is set only when a key fails after at least one went: a structural rule, no compare on the guard's sentence.
- **Not covered, by design:** a key the OS accepts and the app drops without an error (Presenter run as administrator; Context above, [UNVERIFIED]) counts as landed; § 3's check (ticket V8L-03) answers it, not this flag. A first-key *timeout* on a network stepping driver (OpenSong, ProPresenter WS) after the request may have landed is not told apart from a refusal; V8b's verify (§ 6, ADR-032 Decision 7) is the answer there.
- **Tests:** `partial_key_sequence_updates_sent_per_key_and_flags_uncertain`, `operator_confirm_clears_position_uncertain_and_the_next_goto_is_sent`, `an_uncertain_position_holds_every_driver_until_the_operator_moves` (`src-tauri/tests/dispatch.rs:436`, `:480`, `:524`) and `a_lost_key_in_a_song_change_keeps_the_blank_count` (`src-tauri/tests/worshiptools.rs:390`). Wiring row 1,288 → 1,308 / 1,438 (the ≤ 20 of ADR-028 amendment 1 § 5 to the line; tokei 15.0.0). Replay byte-identical. No dependency; no presenters, voxxad, GUI or conductor line.
- **Deferred with tickets** (FA-72, R17, after V8c proves re-anchor; drafted in `reviews/2026-11-28-v8-lite-tickets.md` as V8L-01 … V8L-03 for the FA-02 batch, not filed): § 1 (a target for every keystroke profile; `voxxad --target-exe`) and § 3 (elevated targets). § 4's validator refusal of `run` is V13's. § 6 and § 7 are V8b's and V13's; V8b's verify sets the flag through the one setter (ADR-032 Decision 7). § 5 stays deferred (FA-33 (a): no named program; the rules stay recorded here).
- **Dependencies gain:** ADR-032 Decision 7 (V8b's verify calls the setter), ADR-034 §§ 1–2 (V13a's `/state` reads the flag; V13s's hold sits beside it with the same one-setter-one-clearer shape), V14 (shows it; the Resume card clears it).

## Amendment 1 (2026-12-07, T-06): a hand move in the app, the check's own hold, and a confirm that landed

§ 2 keeps its one setter and its one clearer. T-06 (spec final at e88549e; its § Phase B record) adds three things around
them, for FreeShow first and for every driver that later gains a readable output (`presenters::Baseline`).

- **A move made in the presentation app is a hand move.** voxxa keeps one record of what it last put on the output. A
  conductor Goto whose read differs from it (another slide, another show, or a clear voxxa did not make) is refused before
  any request with `MOVED_MSG` (`reason_code` 4), and so is a conductor song change, blank or unblank, which now reads the
  output first (the check). The listening loop then puts voxxa in Manual (STOP, source 4). The flag is not set: the
  operator's slide is where the app is. The record holds no baseline after a move request that got no reply in time (the
  app may still apply it), and none at a session's start (no probe watched the app while no session ran), so neither
  voxxa's own late move nor a move made while Off reads as a hand move (the T-06 review).
- **A read that fails closes the check** (FA-102, hold when unsure). The conductor's song change, blank or unblank is refused
  with `UNREAD_MSG` (`reason_code` 5), and the listening loop calls the one setter. That hold ends at a person's move, as
  every hold does, and also at the presenter probe's next clean read: the probe's sink calls the one clearer, for the check's
  own hold only. `Sent` counts the setter's calls (`marks`), and the clean read lifts the hold only while the count still
  equals the one stored at the check's refusal, so a hold a later move set waits for a person. This is the clearer's one new
  caller (T-06 open point 8).
- **An operator Goto is the confirm only once it landed** (G-0017 item 3). `drive` clears the flag after the move is
  recorded, no longer before the first request, so a song chip the app never answered, or whose selection, read or jump
  failed, leaves the hold set; a raw step already worked this way. Next and Back keep their confirm before the send in
  `commands::manual_step` (T-06 open point 7).
- **Tests:** `tests/dispatch.rs` (`a_song_chip_ends_the_hold_only_once_its_goto_lands`), `tests/manual.rs`
  (`a_clean_read_lifts_the_checks_hold_only_while_no_mark_came_since`, and the review's two pure record tests),
  `tests/freeshow.rs` (the backstop, the check and the probe's record against the FreeShow stub). Wiring row 1,433 → 1,437 / 1,438 (the `marks` field and its bump are 2 of T-06's
  4 lines).
