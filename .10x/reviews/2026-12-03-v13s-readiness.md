# V13s — Sunday readiness: the build lane's record (2026-12-03)

Branch `v13s/build` off main 002d1cb (rc.5 + W5), one build lane per FA-80; the review transaction runs on the draft PR
#215 (https://github.com/nategroks/voxxa/pull/215; never merged by the lane).
Numbers only: no lyric, no slide text, no heard word, no private path. Measured with tokei 15.0.0 and
`python -I scripts/loc_budget.py` at each commit; `cargo fmt`'d Rust. The founder's overrides since the block was written
are folded in (FA-80, FA-102, FA-104, FA-109, FA-110, FA-67; the brief of 2026-12-03). Commits, oldest first: ee0be49
(ADR-034's text), 4f5edc1 (the page), c71c6ee (runbooks and kit), 4a2bef2 (the test scaffolds), 77a8131 (the watchdog's
flag), f1112c2 (voxxad compaction), 152c350 (the founder's rows, the report writer), 1cc7d77 (the readiness row),
2583852 (the page's arguments), then the records commit. Lane scan: 0 hits on every added line of every commit.

## 0. Phase 2 check and the founder's answers (ADR-034 § 11; batch 16, FA-111 … FA-113)

ADR-034's full text is ee0be49; the founder answered the same day (verbatim "1. Yes 2. Yes add it 3. Yes proceed with
SHA-256", then "Add what lines you need then we can refine later"): ADR-034 is **Accepted**, ADR-028 amendment 3 records
the rows, `scripts/loc_budget.py` has them.

| Row | Path | Cap | Estimate at the check | Measured at the end |
|---|---|---|---|---|
| `readiness` | `src-tauri/src/readiness/` | 900 = 300 × 3 at the approval (FA-111); **1,300 since the same-day amendment** (the measured number plus the V12 write it owes, under the founder's "add what lines you need then we can refine later"; never higher) | about 680 by module | **1,285** / 1,300 (reported over the 900 the same hour; V13S-01 answered (a); the slimming pass is V13S-13; § 6) |
| `service report` | `src-tauri/src/cli/voxxa-eval/report.rs` | 720 = 240 × 3 (FA-112, on the measured number) | about 110 | 240 |
| `sha2` | direct dependency (FA-113) | — | — | in `Cargo.toml`, `Cargo.lock` +1 line; nothing new downloads |

The alternative (the watchdog in the wiring row's 62 remaining lines, the manifest to V12) was given with its cost and not
taken. FA-17 ((c) both, nothing more until the Windows product is finished) and FA-21 (yes, operator window only) were
recorded in the same batch.

## 1. The health page (task 4; commits 4f5edc1 and 2583852)

- **Files:** `src/health/logic.js` (the pure part: rows by code and number, the top lines, the three post-state sentences
  V14 imports, the today line), `src/health/health.js` (the page), `src/health/health.css` (tokens v2 only).
  **Row `health check (src/health/)`: 0 → 182 / 450.** The row passed its 150 estimate at the first commit (ADR-028's
  review trigger for a tripled row): the lines over are the tech lead's collapsed rows, the failed-check line, the Esc
  and Off paths, the 200 % stacking rule, the saved device and profile handed to the check, and the key release.
- **Simple mode entry:** `src/simple/simple.js` 450 → **457 / 600** (+7 of the ≤ 10): the import, `toggle` opens the page
  with the loaded songs and re-renders, Off closes it, Songs while open re-runs the check.
- **Words:** every row sentence, the top lines, the holding, stopped and watchdog sentences and the today line are the
  founder's approved list (FA-110, 2026-12-03) word for word, pinned by `tests/gui/health_logic.test.mjs` (7 tests; the
  list is embedded in the test). The sentences the list lacks (§ 11) are marked `NEW` in `logic.js` and pinned too.
- **The rule:** the worst colour wins; a grey "not yet" row (the HOLD test before a press) is a note; "Good to go, with a
  note" may start; only a red Slides-app row disables Start Songs; Practice is never red; an unknown code is a grey row
  with no words. `/state`'s health code is 1 green, 2 amber, 3 red from the same rule (`readiness::check::evaluate`
  computes it the same way on the backend; the page draws from the backend's codes).
- **What the page sends the check:** `check_ready { device, profile, songs }`, the saved device by name and the presenter
  form's key profile from `localStorage` (what `firstrun.js` wrote), the songs Simple mode holds (`src/health/health.js:69`).
  The keys bound for the HOLD test are released on Not now, Esc and Off (`release_hotkeys`); Songs start binds them again.
- **The HOLD test:** the page listens to the operator `trace` event: code 1 (HOLD on) then 2 (HOLD off) turns the row
  green; one press alone is not the test; "Check again" with no press moves the row from grey 5 to amber 1.
- **No shadow line, no AI, no slide text** on the page (FA-109, FA-70; checked by the e2e).
- **Contrast (WCAG 2.2, sRGB luminance, on the shipped `:root`):**

| Pair | Ratio | Floor | |
|---|---|---|---|
| top band green: `--on-status` on `--ok` | 8.58 | 4.5 | pass |
| top band amber: `--on-status` on `--warn` (a hold is amber with dark text) | 9.10 | 4.5 | pass |
| top band red: `--on-danger` on `--danger`, 20 px bold (large text) | 3.76 | 3.0 | pass (as the V10 mock's STOP: white 20 px bold on red) |
| top band before the check: `--text` on `--surface` | 15.52 | 4.5 | pass |
| row sentences: `--text` on `--bg` | 16.46 | 4.5 | pass |
| today line and tech-lead rows: `--text-dim` on `--bg` | 8.56 | 4.5 | pass |
| Start Songs: `--on-accent` on `--accent` | 8.89 | 4.5 | pass |
| dots green / amber / red / grey on `--bg` (UI 1.4.11) | 8.58 / 9.10 / 5.20 / 4.04 | 3.0 | pass |

- **Screenshots** (`tests/gui/e2e.mjs` section 12; titles only, never a lyric, ADR-011), by colour, at 420 × 600 and at
  200 % (210 × 300 CSS px, scale 2): `health-420-01-amber-hold-not-yet`, `health-420-02-green`, `health-420-03-amber`,
  `health-420-04-red`, and `health-200pct-01…04`. At 200 % the sentence stacks under the row's name (the `@media
  (max-width: 300px)` rule) so nothing is clipped. The files are in the lane's scratch folder, not the repo.
- **e2e** (`npm run test:gui:e2e`, headless Edge under the app's CSP): **350 passed, 0 failed, 0 CSP violations**; the
  existing Songs steps go through the page (`songs()` = choose Songs, wait for the check, press Start Songs); the two-click
  and the Off-150-ms steps press Start Songs. **`npm run test:gui`: 35 → 42 passed.**
- **no-vibe-tells Quick Scan on `src/health/` (before the PR):** one hit, `outline: none` on the focused page container,
  removed (main.css's `:focus-visible` rules apply); every other line of the scan empty (purple, emoji, placeholder,
  small text, spinners, raw errors, prefs wipe, hard-coded colours, div buttons, transition all, slow or linear motion,
  scale(0), 100vh, gradients, grey borders, console.log). `prefers-reduced-motion` is honoured by main.css's global rule;
  nothing on the page transitions or animates (the e2e's `movingIn`).
- **Law pass, in one line each:** one primary action (Start Songs, the accent; the top band is status, not action); the
  action is 48 px tall in the thumb zone with Check again beside it; a note may start, only a red Slides app blocks; the
  rows are one grid with one look per role; nothing is recalled from another screen (the page says the thing to do);
  the HOLD test is the one thing the app cannot do itself; Not now, Esc and Off all leave.

## 2. Runbooks and kit (task 6; commit c71c6ee)

- `docs/runbooks/sunday-window.md` (47 lines: the booth policy as FA-67 was answered, the 17 failure modes of the SRE
  review as one table with what voxxa shows, does, and what the minder does), `watchdog-tripped.md` (41: the five hold
  codes and their clears, the thresholds for the tech lead), `panic-pressed.md` (32). `help::RUNBOOKS` admits the three
  names (`src-tauri/src/help/mod.rs:19`, "everything else" +1).
- `kit/templates/service-day-checklist.md` is "run the check, read the colour" with the audio rows, the booth rows and the
  report step; `kit/prompts/06-live-readiness.md` reads the check page and the last two `reports\service-*.json` for the
  mode; `kit/prompts/07-review.md` reads the report's `scored` and `slo` blocks and its `demote` list;
  `kit/templates/service-report.example.json` and `trend.example.csv` with made-up numbers in the writer's shape;
  `incident.template.md` already fits the block (≤ 120 words, indices and seconds, the failure-mode number or "new").

## 3. The watchdog's hold flag (task 2, the wiring part; commit 77a8131)

`Sent::follow` gains codes 5 (watchdog hold) and 6 (clear); Resume (2) clears the watchdog's hold too; `following()`
reads 1 for either hold; a stop outranks both; the watchdog's clear never releases a HOLD a person pressed. Wiring +2
(`dispatch.rs` 202 → 204). Test `the_watchdogs_hold_is_beside_the_operators` (`tests/readiness.rs`).

## 4. The service report writer (task 7; commit 152c350)

`src-tauri/src/cli/voxxa-eval/report.rs`: **240 code lines** (its own row, 720, FA-112); `main.rs` 188 → 193 (+5: the
`mod`, the valued-flags constant, the usage line, the early return), so the voxxa-eval row is 599 / 600. What it writes
from a session log: `service-<date>-<slot>.json` (the date and slot from the log's name or its start line; version,
`config_fnv1a`, `setlist` fingerprint, `hops` from the stop line's pass times, `levels` and `traces` as numbers, `scored` =
the eight names and the nine V2 columns when `--truth` is given, `slo` S1–S10 where the inputs exist else `null`,
`demote` = the song positions that met a trigger: a spurious press, an early move past 1 s, a watchdog hold inside the
song, two or more overrides inside it; two `lost` wait on V11's follow line; a song's rows are every truth row from its
first to the next song's first, its blanks included, its actions from the early allowance on), and one `trend.csv` row
under one header. Tests (`tests/service_report.rs`, 2): on the public `prayer-then-reprise` log with its truth, the field
set, no string value longer than 16 characters, byte-identical to `fixtures/service-report.example.json` and
`fixtures/trend.example.csv` (both made by the writer from that log), a second run appends one row; on the public
`pd-hymns` log without truth, scores `null`, the date from the start line. `tests/voxxa_eval.rs` 41 before and after.

## 5. The readiness tests (commits 4a2bef2 and 1cc7d77)

`tests/readiness.rs`: the ten names of the block's exit list, all green, and five more (§ 8). The canary test skips
without the Tiny model (CI has none) and ran here: the public recording (11.7 s of audio) through the live build twice,
within its budget.

## 6. The readiness row (tasks 1, 2, 3, 4's Rust, 5's wiring; commit 1cc7d77)

**Measured: 1,285 code lines against the 900 approved at the check (V13S-01); 1,285 / 1,300 after FA-111's same-day amendment.** By module, with the Phase 2 estimate beside each:

| Module | Holds | Estimate | Measured |
|---|---|---|---|
| `mod.rs` | the shared state (the last check, the re-arm rule, the Resume flag) and the four one-line wrappers the call sites use | 20 | 68 |
| `heartbeat.rs` | the relay thread that stamps each chunk as captured, the sink wrapper (voice, windows, words, the level line, the watchdog's pending lines), the recogniser wrapper (a feed of ≥ 5 ms is a pass), the p95 over a window | 60 | 119 |
| `watchdog.rs` | `WatchdogConfig` with the block's defaults and `load()`, the five reasons, the pure `tick`, auto-clear for 1 and 3, `resume`, the 500 ms thread that holds through `Sent::follow(5)` and clears through 6, the GUI event | 120 | 192 |
| `remote.rs` | `GetSystemMetrics(SM_REMOTESESSION)`, the `RebootRequired` key through `RegOpenKeyExW`, stubs off Windows | 40 | 48 |
| `manifest.rs` | `Manifest` and `SongEntry`, FNV-1a, SHA-256, `now` (a known song keeps its practice fields), `read`, `write`, `diff`, `today` | 90 | 128 |
| `check.rs` | `Inputs`, `App`, `CanaryResult`, `Row` with the colour rule, the pure `evaluate` (six rows, four hidden rows, the top code, the Start rule, the today pair), the page's JSON, the printed lines | 150 | 228 |
| `gui.rs` | the `check_ready` and `release_hotkeys` commands, `Probe` (what both front doors gather the same way), the level sample, the folders, the newest manifest | 40 | 180 |
| `cli.rs` | `--check-ready`'s 18 flags and usage, the setlist load, the plan date, the LAN address and the self-probe, the model hash, the FreeShow probe, the canary against the manifest, the gather | 110 | 245 |
| `canary.rs` | voxxad on itself in shadow within a budget, the parser | 50 | 77 |
| **total** | | **680** | **1,285** |

The factor over the estimate is 1.9, the one V2 measured for rustfmt's widths (the chains, the struct literals, the
argument lists); the scope is the block's, nothing added, nothing cut. One compaction pass (the `Probe` shared by the page
and the CLI, the wrappers folded behind four one-line methods) moved lines between files and left the total at 1,285.
The honest options were put in V13S-01; the answer was (a): the cap at 1,300 = the measured number plus the V12 `--learn`
write it still owes, under the founder's "add what lines you need then we can refine later", never higher. `loc_budget.py`
exits 0 with the row at 1,285 / 1,300 (15 left); the slimming pass (about 135 lines on paper, by file) is V13S-13.

**Wiring: 1,376 → 1,384 / 1,438 (+8 of the ≤ 15):** `dispatch.rs` +2 (the flag, § 3), `listen.rs` +1 (`Trace::Watchdog`),
`http_api/mod.rs` +1 (`state_json` takes the health code; `get_state` reads it), `commands/mod.rs` +4 (the re-arm gate
before every Songs start, the watchdog thread per session, the three wrappers at the loop's call, Resume and STOP
FOLLOWING reaching the shared state, the watchdog trace as a GUI event). The first draft was +25 (rustfmt split three
call sites); the four wrapper methods on `Shared` brought it to +8.

**voxxad: 599 → 593 / 600:** eleven lines freed by behaviour-preserving compaction first (f1112c2: the error line, the
session-name suffix, one `Kind::Status` helper, the keystroke warning, the device list line), then `--check-ready`
dispatched to the readiness module before the normal flags (5 lines in `main()`), the shared state, the thread and the
three wrappers (+5), the usage line (+1); net −6 against the baseline, +12 gross against the ≤ 8 (the compaction paid).

**Everything else: 895 → 901 / 904:** `lib.rs` +5 (the `mod` line, the `AppState` field and its constructor line, the
two command registrations), `help/mod.rs` +1 (the runbook names).

**Nothing dispatches during the check:** `check_ready` binds no presenter and starts no loop; the FreeShow probe is the
driver's own connect (the open-API refusal, then `get_shows`); the CLI test's stub saw exactly `get_output` and
`get_shows` per run. The check clears a stale HOLD first (no session is live) and binds the hotkeys for the HOLD test.

**`--check-ready` on the fake second church** (the public `pd-hymns` setlist, the FreeShow stub on a loopback port of its
own, temp folders, `--rdp 0 --vram-mib 500 --seconds 0`): 11 lines, every one `name code number colour`:
`sound 3 - red` (no device pinned), `slides_app 0 1 green`, `songs 3 …` / `songs 1 3 amber` with a manifest, `practice 2 -
amber` then `practice 0 <age> green`, `hold_test 1 0 amber` (the CLI has no key to press), `log 0 1 green`,
`remote_session 0 0 green`, `pending_reboot …`, `vram_mib 0 500 green`, `canary_ms 0 - green` or the canary's number,
`top 3 1 red` (red for the mic, Start still allowed). `--json` prints the page's shape; `--rdp 1` turns the hidden row red
and the top red.

**The canary** (`the_canary_replays_the_public_recording_within_budget`): Whisper Tiny on the committed public TTS
recording through `voxxad --check-ready --canary`, the action list and pass p95 written to the manifest, the same list on
the second run; one run alone under 15 s on this PC; the test's budget is 90 s against the check's default 30 s because
the readiness binary runs its fifteen tests at once on the four cores (the first full run tripped the 30 s budget under
that load).

## 7. Rows before → after / cap

| Row | Before (002d1cb) | After | Cap |
|---|---|---|---|
| health check (`src/health/`) | 0 | 182 | 450 |
| Simple mode (`src/simple/*`) | 450 | 457 | 600 |
| GUI (`src/`, `index.html`, `stage.html`) | 2,810 | 2,810 | 3,000 |
| wiring (`dispatch.rs`, `listen.rs`, `http_api/`, `commands/`) | 1,376 | 1,384 | 1,438 |
| everything else in `src-tauri/src` | 895 | 901 | 904 |
| voxxad (`src/cli/voxxad/`) | 599 | 593 | 600 |
| voxxa-eval (`src/cli/voxxa-eval/`, without `report.rs`) | 594 | 599 | 600 |
| service report (`src-tauri/src/cli/voxxa-eval/report.rs`) | — | 240 | 720 (FA-112) |
| readiness (`src-tauri/src/readiness/`) | — | **1,285** | 1,300 (FA-111 as amended the same day; approved at 900; V13S-01 answered, V13S-13 the slimming pass) |
| every other row | unchanged | unchanged | unchanged |

No cap raised; one dependency, `sha2` (FA-113, already in the lock); the media guard's tracked paths: no media added.

## 8. Tests before → after

`cargo test --features cli`: **334 passed, 0 failed, 1 ignored** at 002d1cb → **351 passed, 0 failed, 1 ignored** (36
binaries; `--no-fail-fast`): `tests/readiness.rs` +15 (the ten named tests, `the_watchdogs_hold_is_beside_the_operators`,
`the_watchdog_trace_line_carries_numbers_only`, `the_rows_colours_and_the_top_line`, `the_plan_date_and_the_canary_parser`,
`the_canary_replays_the_public_recording_within_budget`), `tests/service_report.rs` +2; every other binary unchanged and
green, `replay_determinism` 36 and `voxxa_eval` 41 included (replay byte-identical). `npm run test:gui` 35 → 42. The e2e
350 passed, 0 CSP violations.

## 9. The latency cost of each threshold (FA-104)

On the happy path every threshold costs a slide change **0 ms by construction**: the watchdog never waits before a move;
the wrappers add one mutex lock per loop event and one `Instant` pair per decoder pass, the relay one channel hop per
chunk (microseconds; not measured). What a trip costs is a hold, never a wrong move: `audio_gap` holds 2.0 to 2.5 s after
the last captured chunk (the threshold plus one 500 ms tick) and clears after 10 s of chunks; `decoder_stall` 8.0 to
8.5 s after the last window while voice is owed, until Resume; `slow` within one tick of the pass-time p95 over 30 s
passing 1.5 s, and clears after 10 s under it (a slow pass during a song keeps the follower aligning and the slide where
it is until the clear); `sound_no_words` after 30 s of sound 10 dB over the floor with no words, until Resume;
`remote_session` within one tick, until Resume after the session is gone. Every number is config (`watchdog.json`).

## 10. Deviations from the block and the brief, with the reason

1. The sentences are FA-110's list, not FA-62's (the brief's override).
2. No seventh "shadow today" line on the page; `--shadow` has no GUI trace (FA-109).
3. The report writer measures 240, not the Phase 2 message's 110; the readiness row 1,285, not 680: rustfmt's widths
   (the 1.9 factor V2 measured), no scope added. Both reported to the orchestrator the same hour; the readiness row's cap
   was set at 1,300 under the founder's words (V13S-01 answered (a); FA-111 amended the same day; V13S-13 the slimming pass).
4. The hidden tech-lead rows are a collapsed `For the tech lead` section on the page (numbers only), not a panel in
   Advanced (V13S-09).
5. The canary runs from `--check-ready` only (voxxad on itself); the page's row reads "not run" (V13S-07).
6. VRAM is injected (`--vram-mib`) or "not measured" (V13S-02); the GUI's hum is the floor-within-30-dB rule, not the
   chain's share (FA-87 a, V13S-04); the elevated-target red (code 4) is in the list and never produced (V8 step 4).
7. The HOLD test from `--check-ready` is amber 1 (the CLI has no key to press); the page does the test.
8. The manifest is written by `--check-ready --write-manifest` until V12's `--learn` writes it (V13S-05); the FreeShow
   version comes from `--freeshow-version` or the old manifest, not from the profile file (the CLI takes no profile).
9. The watchdog's hold is a third flag on `Sent` (codes 5 and 6), not the operator's `holding` (ADR-034 § 3's "sets the
   holding flag" would have let the auto-clear release a HOLD a person pressed); `following()` reads 1 for either.
10. The audio heartbeat is the capture time through a relay thread, not the loop's consumption (a blocked decoder would
    have tripped `audio_gap` on a live feed); a pass is a `feed` of 5 ms or more (the trait has no decode hook).
11. voxxad's keystroke warning is `eprintln!` (V13S-11); the canary test's budget is 90 s (§ 6).
12. `--service-report` takes `--truth` for the scored block; `--truth-from-screen` stays the existing flag (the block's
    "with --truth-from-screen when FreeShow was live" is the checklist's instruction to the tech lead, not a second code
    path in the writer).

## 11. Sentences the approved list lacks, written in its voice, for the founder

| Where | Code | Sentence |
|---|---|---|
| Slides app | 2 (amber) | FreeShow answers on the network, not just this PC. Tell the tech lead. |
| Songs | 0 with one song | 1 song loaded for today. |
| Practice | 1 with several changed songs | Learned 3 weeks ago, and 2 songs' words changed. I'll suggest on those. |
| Practice | 2 (amber, no manifest) | No rehearsal on record yet. I'll suggest on every song today. |
| the check itself failed | — | I couldn't run the check. Press Check again. |
| the re-arm refused (`REARM_MSG`) | — | Following stopped and no check has run since: choose Songs and read the check page first. |
| the page | — | For the tech lead (the collapsed section's label); Start Songs; Check again; Not now; What to do |

Not in the list and not written: a sentence for Presenter not running (V13S-03; code 3's FreeShow sentence shows).

## 12. Gates

| Gate | Result |
|---|---|
| `cargo fmt --all -- --check` | ok |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo clippy --all-targets --features cli -- -D warnings` | clean |
| `cargo test --features cli` | 351 passed, 0 failed, 1 ignored (36 binaries) |
| replay / golden tests (`replay_determinism`, `replay_no_sockets`, `voxxa_eval`) | unchanged and green; replay byte-identical |
| `python -I scripts/loc_budget.py` | exit 0, every row OK (readiness 1,285 / 1,300 after the FA-111 amendment; it exited 1 on that row alone while V13S-01 was open) |
| the media guard (`tests/media_guard.rs`) | 5 passed; no media added |
| `npm run test:gui` | 42 passed |
| `npm run test:gui:e2e` | 350 passed, 0 CSP violations |
| no-vibe-tells Quick Scan on `src/health/` | 0 hits after the one fix |
| lane scan | 0 hits on every commit |
| new dependency | `sha2` only (FA-113) |
