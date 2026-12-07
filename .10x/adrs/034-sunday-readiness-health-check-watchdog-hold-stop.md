# ADR-034: Sunday readiness: health check, watchdog, HOLD and STOP FOLLOWING

**Status:** **Accepted** (2026-12-03, V13s: the founder answered § 11 the same day, batch 16 in `specs/2026-11-24-founder-action-items.md`: FA-111 the `readiness` row at 900, amended the same day to 1,300 once the build measured 1,285 (the measured number plus the V12 write it owes, never higher; V13S-13 the slimming pass), FA-112 the `service report` row at 3 × the measured 240 = 720, FA-113 `sha2` for the model checksum; "Add what lines you need then we can refine later") · drafted Proposed 2026-11-26, full text 2026-12-03 · **Date:** 2026-11-26, text and acceptance 2026-12-03 · **Feature:** church-autoadvance · **Reversibility:** Medium (a new module and, if approved, two new rows; thresholds are config and sentences are copy) · **Owner:** nategroks · **Author:** 10x-Team, from `round2/50` R8, R10, C13–C15, FA-52, FA-58, FA-59, FA-62, FA-67 and the V13a/V13s prompts in `round2/52`; the full text by V13s's build lane (Senior Engineer + SDE + Security Engineer + SRE + UI consultant) with the founder's later answers FA-80, FA-102, FA-104, FA-109 and FA-110 folded in

Amends ADR-022 § 3 (adds the no-minder gate; the 2-Sunday gate is unchanged) and § 4 (the watchdog runs off-thread), ADR-024 § 6 (hotkeys and routes) and ADR-025 § 2 (hold and stop states beside `position_uncertain`). V13a built § 1 and the flags of § 2 (merged 2026-11-30); V13s builds the rest.

## Context
- None of this existed in code at the draft: no watchdog, no hold, no panic (measured, 43 F1–F2). V13a (merged 2026-11-30) built the controls and the two flags; the watchdog, the check, the manifest and the report are still missing (measured at 002d1cb, 2026-12-03: `rg readiness src-tauri/src` finds nothing).
- The listening loop decodes inline (`src-tauri/src/listen.rs:186`, `recognizer.feed`). A watchdog on that thread stalls with the decoder. (measured)
- The audio layer falls back to the default device (`src-tauri/src/audio/mod.rs:49-62`) and can pick the wrong input silently. (measured)
- RDP takes the console; a locked console drops keys and may move the audio. (cited, 51 risk 7)
- Escape is refused: ADR-025 § 7 forbids it, voxxa is never the front window, and Escape's effect in Presenter is undocumented (C14).
- The founder's rules since the draft: a hold is the answer to every doubt and nothing dispatches while holding or checking (FA-102, 2026-12-01); every lane reports its latency against ≤ 1 s (FA-104); no shadow-day wording in the shipped app (FA-109); the sentences are first person, direct, each red or amber line ending in the one thing to do next (FA-110, the approved list of 2026-12-03); voxxa may auto-start on service days but never opens the mic by itself (FA-67 as answered 2026-11-27); one build lane and one review transaction per step (FA-80).

## Decision
1. **Controls (R8, FA-58; built in V13a).**
   - **F15 HOLD** (toggle): pause following and cancel pending moves. Listening, aligning and logging go on.
   - **F20 STOP FOLLOWING** (no confirm): dispatch off for the rest of the service. Listening and logging go on.
   - **F14 Back one** (the existing manual step), on the pedal or Companion page.
   - Routes `POST /api/v1/pause`, `/resume`, `/panic` and `GET /api/v1/state`, with the existing token and origin rules, on `127.0.0.1` only. `/state` is numbers and codes only: `following` (0 following, 1 holding, 2 stopped), `song`, `slide`, `position_uncertain`, `health` (0–3), `t`.
   - **No Escape.** Off only in the mode switch. No key or route stops listening. Keys a profile already uses (WorshipTools F6–F12) are never registered for it. FreeShow's output lock is the external panic. Companion or Stream Deck is a docs recipe, colour from `/state` (FA-59 a; "not now").
2. **Defined post-states.** The words are the founder's approved list (FA-110, 2026-12-03), word for word; the strings live in one pure function beside `statusLight` (`src/health/logic.js`; V14 imports them, no second copy).
   - **Holding:** current slide kept, nothing sent. "Holding slide n of m. Press HOLD again when you want me to move." Cleared by HOLD or `/resume`.
   - **Stopped:** current slide kept, nothing sent. "Stopped. You're driving for the rest of the service. I'll keep listening and logging." Cleared only by Off then Songs, and only after the health check has run again since the stop and was not red (`rearm_requires_green_check`; "Good to go, with a note" may start, § 4).
   - **Watchdog hold:** "I'm running slow. Holding slide n of m until I catch up."
   - Each change writes a `trace` line (`kind: operator` or `kind: watchdog`), numbers only. A manual move re-anchors the follower and does not demote the song (FA-61 as answered 2026-11-27; `demote_on_manual_move` is an off-by-default switch; on Tier B a press on Presenter's own keyboard is invisible to voxxa and costs a wrong suggestion card, never a wrong screen, spec § 4.7). No shadow line anywhere in the shipped app (FA-109 supersedes FA-52's one GUI line; `--shadow` stays a CLI and lab flag).
3. **Off-thread watchdog with heartbeats.** The loop's own events are the heartbeats: the readiness module wraps the event sink and the recogniser (`readiness::observe`, `readiness::Timed`), so `listen.rs` changes by zero lines and both front doors (the GUI, `voxxad`) publish the same numbers: last audio chunk, last decoded window, last VAD voice, last words, last pass time, and the last second's RMS and floor from the `level` line when the input chain is on. A watchdog thread wakes every 500 ms and sets a hold reason when:
   - audio chunks: none for 2 s → `audio_gap` (1);
   - decoded windows: voice heard and no window for 8 s → `decoder_stall` (2);
   - pass time: p95 over the last 30 s above 1.5 s → `slow` (3);
   - level against words: RMS above the floor + 10 dB for 30 s with no words → `sound_no_words` (4);
   - `GetSystemMetrics(SM_REMOTESESSION)` true → `remote_session` (5), a system check, not a heartbeat.

   A hold sets the `holding` flag through `Sent::follow` (codes 5 on and 6 off, the watchdog's own flag beside the operator's so that HOLD pressed by a person is never cleared by the watchdog's auto-clear), cancels pending moves and blocks dispatch; aligning continues. `slow` and `audio_gap` clear automatically after 10 s healthy; the rest clear on Resume (`/resume` or HOLD off), and a condition that persists trips again on the next tick. A `trace` line `kind: watchdog` `{t, reason_code, value, action}` per change (action 1 hold, 0 clear; the value is the measured number: the gap in ms, the stall in ms, the p95 in ms, the seconds of sound without words, 1 for a remote session; on a clear, the ms healthy). **Thresholds are config with these defaults** (`WatchdogConfig`, `#[serde(default)]`; FA-104): `gap_ms` 2000, `stall_ms` 8000, `slow_p95_ms` 1500 over `p95_window_ms` 30000, `sound_no_words_ms` 30000 at `sound_over_floor_db` 10, `clear_ms` 10000; the review record states what each costs a slide change. The watchdog must run while the decoder blocks: `watchdog_runs_while_decoder_blocks` uses a fake recogniser that sleeps.
4. **Health check page: 6 rows and one top line.** Run from Simple mode when Songs is chosen (the page opens before listening starts; Start Songs on the page is the one way on), and by `voxxad --check-ready`.
   - Rows: **Sound**, **Slides app**, **Songs**, **Practice** (never red), **HOLD test** (a real F15 or `/pause` press, then Resume), **Log**. Each row is a code, a number and a colour; the page turns the code into the approved sentence (`src/health/logic.js`, tested word for word against the list); `--check-ready` prints the code, the number and the colour and no sentence.
   - Top line: "Good to go" / "Good to go, with a note" / "Not ready yet". The worst colour wins; a grey "not yet" row counts as a note. "Good to go, with a note" may start Songs. Only a red Slides-app row blocks (FA-62 as answered through FA-110).
   - **Sound:** the device pinned by name, never "Default" (`default_device_is_red`); 10 s of level and floor against the kit § 8 thresholds (peaks −20..−6 dBFS, floor ≥ 30 dB below); a hum fail is amber and disables the onset trigger for the service. Until V3b task 6's numbers reach the GUI (FA-87 a: nobody passes an `InputConfig` yet), the Sound row reads the existing `MicLevel` peak only, so hum is "not measured" there and the row cannot show code 2 in the GUI.
   - **Slides app:** FreeShow: `get_shows` with the password answers (the driver's own connect), and a self-probe to the PC's own LAN address is refused ("FreeShow answers only on loopback", ADR-032 Decision 9); an answer on the LAN address is amber. Presenter: process found; `Presenter.exe` running while the profile is FreeShow → amber "Presenter is open. Keep it in front all service." The elevated-target red (code 4) exists in the sentence list and is produced only once V8 step 4 lands (not in this step).
   - **Songs:** today's setlist loaded, the count, the date check (a date in the setlist's file name that is not today → "This looks like last week's plan."), per-song status from the manifest (`promoted` → voxxa moves it; anything else → suggest-only).
   - **Practice:** manifest age and diff; never red. No manifest yet → amber "No rehearsal on record yet. I'll suggest on every song today." (a sentence the approved list lacks; listed for the founder).
   - **HOLD test:** satisfied only by a real F15 or `/pause` press within the page, then Resume (the page reads the operator `trace` events 1 then 2). From `--check-ready` the row is code 1 (amber): the CLI has no key to press.
   - **Log:** the report folder and the session folder are writable (a file created and removed).
   - **Hidden tech-lead rows**, numbers in Advanced only: remote session (red), pending reboot flag (amber the day before; the Windows Update `RebootRequired` key), VRAM used (red above 1,800 MiB; the number is injected or "not measured" until a driver-free reader exists: ticket), the **canary replay** of the committed public TTS fixture through the live build and follower in ≤ 30 s against the manifest's recorded action list, its pass time compared with the manifest's (red at 1.5×). The canary runs `voxxad` on itself (`--stdin-audio`, `--shadow`) and so belongs to `--check-ready`; the GUI's page shows "not run" for it.
   - **Nothing dispatches during the check** (`check_ready_dispatches_nothing`): the check runs with no presenter bound and the loop is not started by it.
   - `/state`'s `health` field is filled from the last check (1 green, 2 amber, 3 red; 0 before any check). The page's text matches the approved list word for word.
5. **Service manifest, frozen at the last rehearsal.** Written when a `--learn` session stops (V12; the writer is a library call) and by `voxxad --check-ready --write-manifest <path>` until then: version, model SHA-256, backend, config hash (FNV-1a over the `SmartConfig` JSON), setlist fingerprint, FreeShow version from the profile when the profile is FreeShow (FA-51), per song `{fp, practice_fp?, status?}`, the canary's expected action list and pass time. The check recomputes and diffs: build, model, backend or FreeShow version differs → red; a song differs or is not `promoted` → that song amber, suggest-only. Hashes and indices only, never titles or words. `practice_fp` and `status` are optional and read as "not rehearsed → suggest-only" until V12 fills them.
6. **RDP check.** `GetSystemMetrics(SM_REMOTESESSION)` true → a red row and a `remote_session` hold (Win32 FFI in `keystroke.rs`'s style, with a non-Windows stub); unit-tested with an injected value, never by opening a remote session. Booth policy (FA-67 as answered 2026-11-27): no RDP Sat 18:00 – Sun 14:00; Windows Update active hours cover services, auto-restart off; voxxa may auto-start with Windows on service days but never opens the mic by itself: Songs is armed by a person and the check runs within 30 min of the service.
7. **Device pinned by name.** "Default" is red (`default_device_is_red`).
8. **Per-service report, numbers only.** The checklist's last step runs `voxxa-eval --service-report <session.jsonl> [--truth <file>] [--out <dir>]`, with `--truth-from-screen` when FreeShow was live. It writes `reports\service-<date>-<slot>.json` and one `trend.csv` row (S1–S10 where the inputs exist, else `null`), and lists the songs that hit a demotion trigger (S1 > 0, early > 1.0 s live, a watchdog hold inside the song, ≥ 2 overrides, two `lost`); V12's `status` write applies them. A unit test on a committed public log checks the field set and that no string value longer than a fingerprint appears.
9. **Runbooks.** `docs/runbooks/sunday-window.md`, `watchdog-tripped.md` and `panic-pressed.md`, each linked from its status row, each under 60 lines and saying only what the minder does (founder: no user documentation until the product is final).
10. **Two gates (FA-52, C13).**
    - **Gate 1** (ADR-022 § 3, unchanged): 2 scored shadow Sundays meeting the Correct bar → songs mode with a minder at the PC.
    - **Gate 2** (no minder; Tier A only, R10): ≥ 4 consecutive green Sundays, ≥ 300 scored occurrences, 0 early moves beyond the line (0.3 s on rehearsal truth, 1.0 s live), 0 spurious presses, two volunteers passed the card. Thresholds tighten, never loosen.
    - 51 § 2.7 and 52 V15 add "one fault drill run" (F6) to gate 2. Kept, because FA-52 allows tightening. The computable formulas are in 51 § 2.7.
11. **Budget (the founder's decision at this Phase 2 check; FA-54's "× 3", FA-79 c).** ADR-028's rule is "a new module gets a new recorded row". Two rows are proposed, estimated at the design module by module (lines of rustfmt'd Rust as tokei counts them; the measured numbers at merge replace the estimates in the review record and in ADR-028 amendment 3):
    - **`readiness (src-tauri/src/readiness/)`, cap 900 = 300 × 3** (as proposed; FA-111 approved it, then amended it the same day to 1,300 when the build measured 1,285: ADR-028 amendment 3, V13S-13 the slimming pass)**.** Estimate by module: `mod.rs` 20 (the shared state: health, the re-arm rule), `heartbeat.rs` 60 (the sink and recogniser wrappers), `watchdog.rs` 120 (config, five reasons, auto-clear, the thread), `remote.rs` 40 (`SM_REMOTESESSION` and the reboot flag, FFI and stubs), `manifest.rs` 90 (SHA-256, FNV-1a, write, read, diff), `check.rs` 150 (the six rows and the hidden rows as one pure `evaluate`), `cli.rs` 110 (`--check-ready`'s flags, the probes, the printed lines), `canary.rs` 50, the `check_ready` Tauri command 40: **about 680**, 220 under the cap, 380 over the draft's 300 (the draft had no canary, no CLI and no GUI command in it).
    - **`service report (src-tauri/src/cli/voxxa-eval/report.rs)`, cap 3 × the measured size (V2 measured 93 for the writer; with its own entry and the scoring call about 110 → 330).** voxxa-eval is at 594 / 600: the writer cannot fit (FA-79, both V2 lanes measured it), and it cannot live in the library because the scored block needs voxxa-eval's own `score.rs`. `main.rs` takes ≤ 4 lines (the three flags in the existing list and one early return).
    - **Alternative:** the watchdog in the wiring row's remaining lines (62 left at 002d1cb, against the open ceilings V8c 20, V11 20, V9 10 and this step's 15) and the manifest moved to V12: the watchdog alone is about 180 lines with its heartbeat, so it does not fit the wiring row either; the honest alternative is to defer the manifest, the canary and the CLI to V12 and build only the watchdog and the page, which leaves `--check-ready`, `rearm_requires_green_check`'s "pass again" and the Practice and Songs rows without their input. Not recommended.
    - Other shares, unchanged: health page row 450 (estimate 150); wiring ≤ 15 (the two wrappers, the watchdog start, the re-arm gate, `/state`'s health, the two `Sent::follow` codes); voxxad ≤ 8 net (`--check-ready` is dispatched to the readiness module before the normal flags are parsed; the row has 1 line left at 002d1cb, so the step frees lines in `voxxad` by compaction first and reports the count); "everything else" 5 of its 9 left (the `mod` line, the `AppState` field and its constructor line, the command registration, the three runbook names); Simple mode ≤ 10. No cap is raised.
    - **One dependency question beside the rows:** the model SHA-256 needs `sha2`, which is already in `Cargo.lock` (0.10.9, through the updater and reqwest) but not a direct dependency; adding it follows the `semver` and `getrandom` precedent ("already in the tree") and compiles nothing new. If the founder says no, the manifest records the model file's size and FNV-1a instead and the field is named `model_fnv1a`.

## Alternatives Considered
| Alternative | Why not |
|---|---|
| Escape as a reserved panic key | refused (C14, ADR-025 § 7) |
| One gate of four shadow Sundays | mixes "minder at the PC" with "nobody at the PC" (C13) |
| Watchdog on the listening thread | it would stall with the decoder it watches (measured, `listen.rs:186`) |
| Heartbeat publish calls inside `listen.rs` | 15 wiring lines and a new `run` parameter at every caller; the sink and recogniser wrappers see the same events and cost the row nothing |
| Widen voxxa's API for a stage button | FreeShow's output lock is the external panic; the API stays on loopback (R8) |
| Companion buttons as voxxa code | a docs recipe is enough (FA-59 a, R17) |
| The service report inside the readiness row | the scored block needs voxxa-eval's `score.rs`, which is a binary, not the library |
| A seventh "shadow today" line on the page | refused (FA-109) |

## Consequences
- **Positive:** every Sunday starts from a measured check; doubt holds the slide instead of guessing (FA-102); the minder has three controls with known outcomes; each service leaves a numbers-only record for the gates; the thresholds are numbers the founder can turn.
- **Negative:** two more modules and rows; a HOLD test press every Sunday; a red Slides-app row blocks Songs; the canary adds up to 30 s to `--check-ready`.
- **Risks:** the thresholds (2 s, 8 s, 1.5 s, 30 s, 1,800 MiB) are first guesses (inferred); a watchdog that trips too often trains minders to ignore amber; on Presenter, voxxa sees manual moves only through its own hotkeys (R10); the latency cost of each threshold on a slide change is stated in the review record and is zero on the happy path (the watchdog only ever adds a hold, never a wait).

## Dependencies
ADR-022 § 3–4, ADR-024 § 6, ADR-025 § 2 and § 7, ADR-028 (rows; amendment 3 records this step's rows), ADR-032 (Slides-app row, `position_uncertain`), ADR-037 (tokens v2 for the page); V13a (merged), V2 (merged), V3b task 6 (the `level` line exists; the GUI passes no `InputConfig` yet, FA-87 a), V10 (the mock the sentences were approved on), V14 (draws the status sentences, opens the page); FA-52, FA-54, FA-58, FA-59, FA-62, FA-67, FA-79, FA-80, FA-102, FA-104, FA-109, FA-110.

## Review trigger
The founder's answer on the two rows (§ 11); the first watchdog hold on a live Sunday; any panic; the approved sentences change; gate 2 reached; the readiness row passes its 300 estimate (it will at merge: the number is in the record) or 95 % of its cap.

## Amendment 1 (2026-12-04, V17a; ADR-038): three Songs codes and the Slides-app probe
- **§ 4 Songs:** when FreeShow is the connected presenter the check asks it again for every song of the built set (`setsource::check`, through `check_slot`) and the row is red with code **6** when a show is missing or ambiguous ("I can't find n of your songs in FreeShow. What to do: check the title in FreeShow matches the plan."), **7** when a song's fingerprint differs from the set's, a song the set never matched included ("FreeShow changed n songs since I built the set. What to do: Refresh from FreeShow."), **8** when a slide has more than 3 lines ("n slides are longer than 3 lines, so I'd fall behind on them. What to do: run the formatter, then Refresh."), in that precedence after "no songs loaded" (3), each carrying its count (`SetCheck::worst`); `Row::colour` reads 6 to 8 as red; the page's `REFRESH` codes carry a "Refresh from FreeShow" link that re-slices the set, hands the songs to the window and runs the check again. The singular forms ("1 song", "1 slide is … on it") are the lane's. `voxxad --check-ready` passes no set (ticket V17A-01). A red Songs row never blocks Start Songs; only the Slides-app row does, unchanged.
- **§ 4 Slides app:** the probe asks the driver `answers()` (the trait's new method; FreeShow: `get_output` answered at all) instead of `current_state().is_ok()`, so an open FreeShow with a cleared output reads "open and answering" (the V13s defect, closed); the follower keeps `NO_SLIDE`.
- **§ 11 Budget:** the readiness row measured 1,307 after the step (the set logic sits in `setsource/`, its own row at 361 / 660, ADR-028 amendment 5); the cap is 1,307 = the measured number, under the founder's standing word, stated in the PR (ticket V17A-05); V13S-13 stands.

## Amendment 2 (2026-12-04, V21): the watchdog self-clears, names its hold, and logs each move's fate

Booth session 5 (2026-12-04, FA-127) was the first green live follow, but only after four invisible fixes. The watchdog
held the follower for the rest of a song and never said so: `slow` tripped at p95 9,185 ms and `decoder_stall` at a 15,374 ms
decode gap (the V21 review put the two numbers back on their reasons, as booth session 5 records them) against defaults made for a faster PC, `decoder_stall` has no self-clear, and the Run card showed nothing because the only
visible line was "action goto", written before dispatch. This amendment closes those four.

- **§ 3 Self-clear (every reason).** The old rule was "only `audio_gap` and `slow` clear by themselves; the rest on Resume."
  Now **every reason self-clears after `clear_ms` healthy** (`decoder_stall` and `sound_no_words` included): a hold the watchdog
  set is released by the watchdog, never left for the operator. A cause that persists trips again on the next tick (the resume
  rule is unchanged). The watchdog's purpose is unchanged: a real freeze still holds, and holds again while it lasts.
- **§ 3 Defaults for the measured PC.** On this 4-core booth PC the tiny model's pass median is 2.3 s with spikes to 4.1 / 9.2 /
  18.1 s (FreeShow rendering, Defender, other load). The defaults become `slow_p95_ms` **4,000** (4 × the loop's 1,000 ms HOP)
  and `stall_ms` **20,000**; the others are unchanged. The booth's `%APPDATA%\voxxa\watchdog.json` override (`slow_p95_ms` 30000,
  `stall_ms` 30000, `clear_ms` 5000; FA-126) stays until the founder removes it.
- **§ 2/§ 4 The hold is named.** `get_status` carries `hold_reason` (0 none, 1 operator HOLD, 2 STOP, 3 `audio_gap`,
  4 `decoder_stall`, 5 `slow`, 6 `sound_no_words`); `Sent` keeps the watchdog's current reason (0 none, the get_status code
  otherwise; the internal `remote_session` reason maps to 0 because it is a check-time red, not a live-hold chip). The Run card
  and the Simple sentence (one light, `run.js` `light`) name the reason in the founder's voice (FA-110); the new per-reason hold
  sentences are listed for the founder in the V21 record. The stage strip shows the hold ("‖ voxxa holding", from the trace and
  the poll) but not its reason: its three words are FA-60's approved strip, and naming the reason there needs short approved
  words that fit at 200 % (the V21 review corrected the build's record, ticket V21-08). The stage and Simple status stop saying
  "Hearing talking, not a song" while no voice has been heard this session (`get_status.heard_voice`, the heartbeat's VAD voice,
  reset at each session's start): they say "Hearing nothing yet". That guard sits on `blank_hold` only, which the conductor enters
  after speech (`aligner/mod.rs:374-391`, `:505-513`), so it shows only when `blank_hold` stands with no voice this session (a
  state carried from an earlier session, inferred, not run); a dead-silent feed stays `listening` (ticket V21-04).
- **§ 3 Each move's fate.** After each conductor move a `trace` line `{"kind":"dispatch","result":0|1,"reason_code":n}` is
  written to the session log beside the "action" line (numbers only): result 1 sent, 0 refused; `reason_code` 0 sent, 1 held,
  2 position uncertain, 3 other. A refused move is now visible in the log. A `Noop` has no action line and no fate line (the V21
  review; the schema is ADR-013 amendment 2).
- **§ 4/§ 8 Pass time.** The health page shows the last session's pass p95 (the heartbeat's last 200 passes) and reads red when
  p95 > `slow_p95_ms`; the GUI's session stop line gains `passes` as `voxxad` writes it, `{n, median, p95, max}` over every pass
  of the session (the V21 review).
- **Presenter sanity at Songs (new).** When the saved presenter is FreeShow but the active presenter is a keystroke driver (a
  failed reconnect falls back to keystroke, booth session 5 cause 1), the health page's Slides-app row is red with a
  What-to-do and Start Songs is refused; the diagnostic report names only the active presenter (unchanged: it already does).
- **§ 11 Budget.** The watchdog thread was compacted (the `held` change-tracking replaced by the reason report), so `readiness/`
  stays within its 1,300 cap; the hold-reason and dispatch-trace plumbing sits in the wiring and session rows, the pass-time and
  presenter-sanity display in the GUI and health rows. No cap is raised. The exact rows are in the V21 record and the PR.

## Amendment 3 (2026-12-07, T-03): a second automatic hold, the presenter probe's

The founder's decision on G-0017 item 1 (2026-12-07, FA-102 "hold when unsure"): when T-03's presenter probe gets no
answer from the slides app within its 750 ms, voxxa sends no conductor move until the probe's next clean ask decides. The
watchdog's hold could not carry it, because every watchdog tick writes `follow(5)` or `follow(6)` and would clear it within
500 ms (`readiness/watchdog.rs:233-237`).

- **§ 3 A second automatic hold.** `Sent` keeps the probe's short hold in a flag of its own, `unsure`, beside the
  watchdog's. Only the probe writes it (`Sent::hold_unsure`, in `position/`): on at a first timeout, off at the next clean
  answer or at the probe's exit, so no session starts held. A second timeout, a refusal, a 401 or another status is a loss:
  STOP (source 3), with the hold left on under it until an answer.
- **What reads it.** `Sent::held()` is `following() > 0 || unsure`. `drive` refuses a conductor Goto or Blank under it with
  `HELD_MSG` (`reason_code` 1), and `manual_step` sends the operator's Next or Back raw, as under every hold. `following()`,
  `hold_reason()` and `get_status` do not read it, so the Run card never shows it as a person's HOLD (`src/run/logic.js`);
  it shows nothing of its own and lasts at most one ask.
- **After T-06.** A listening-loop send that times out sets the same hold and counts as one timeout; a refused send sets
  nothing. The T-03 and T-06 specs hold the rule (T-03 § 3, The short automatic hold; What counts toward the loss rule).
- **Budget.** The field is one wiring line (`dispatch.rs`); its writers and `held()` sit in the `position` row (ADR-036
  amendment 1). No cap is raised.

## Amendment 4 (2026-12-07, T-06): two more reasons a move is refused, and the send that times out

- **Amendment 2 § 3's `dispatch` line gains two `reason_code`s.** 4: moved in the presentation app (the backstop in the jump,
  or the check before a conductor song change, blank or unblank, found a slide, a show or a clear voxxa did not put there);
  the listening loop then puts voxxa in Manual. 5: the check could not read the app; the listening loop holds every
  automatic Goto (ADR-025 amendment 1), and a refused conductor Blank is taken back so the conductor blanks again by its own
  silence rule. Numbers only, as before (`session::refusal_code`, `listen.rs`'s `Trace::Dispatch`).
- **Amendment 3's "after T-06" is built.** A listening-loop send whose request got no reply in time (a driver error carrying
  `presenters::TIMEOUT_MSG`) marks one timeout for the probe, which takes it before its next ask, and sets the short hold in
  the same short `Sent` lock (the probe's wanted value too, so a late write cannot undo it). A refused send, the check's failed
  read and a read-back that does not confirm mark nothing. The mark is taken before the ask, so the ask that decides goes at
  once (T03-N2's 3.75 s choice). Only while a session runs.
- **Budget.** No readiness line (1,300 / 1,300); the mark, its statics and `after_send` sit in the `position` row.
