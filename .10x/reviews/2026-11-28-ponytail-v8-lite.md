# Ponytail lane — V8-lite (2026-11-28)

Independent pass, as the process rule asks (user, 2026-11-11). The task: plan step **V8-lite** of `specs/2026-11-26-prompts-round-3.md`
(§ V8-lite tasks 1 and 2 over `specs/2026-11-24-church-autoadvance-plan.md` § V8 task 1; tasks 2–5 deferred, FA-72, R17) plus the
Phase 2 check on ADR-025. Method: `ponytail` at level `full` and `ponytail-review` on the lane's own diff. Worktree `C:/dev/v8l-pony`,
branch `v8l/ponytail` off `origin/main` 82ddbf0, own target directory `C:/dev/v8l-pony-target`, `-j 2`, one cargo command at a time.
The 10x lane's worktree was not read. The user was absent: every question ponytail would have asked is decided below (§ 2) and recorded.

Commits (`git log --oneline 82ddbf0..HEAD`): **d2f1a53** (code and tests), **c5eec5d** (ADR-025 status and amendment 1; the tickets
file), then the records commit (this file, the two decision files, `status.md`, `handoff.md`). Nothing was pushed; no PR, no GitHub
write, no workflow ran on GitHub. Safety: no microphone, no audio device, no Presenter, FreeShow, voxxa GUI or installed app started;
`voxxad` ran only inside the tests (`--replay` on the committed public fixtures) and `voxxa-eval` on the same; no key pressed in any
app (fake drivers only; `KeystrokeDriver` and the WorshipTools profile untouched); the private folders untouched except the scan-terms
file, read by `grep -f` and never printed; no recording, lyric or heard word read or printed; no process left running.

## 1. What I built

| File | Change |
|---|---|
| `src-tauri/src/dispatch.rs` (147 → 162 code lines) | `Sent.position_uncertain: bool` (`:26`); `UNCERTAIN_MSG` (`:31`); **setter** `set_position_uncertain` (`:35-37`); **clearer** `clear_position_uncertain` (`:40-42`); the refusal of every non-operator action while the flag is set, as a match arm before the blank arms (`:126`); the stepping loop (`:187-200`): `.inspect_err` sets the flag on a key the driver tried and lost unless the error is the WorshipTools guard's ask (`:191-197`), then `(sent.global, sent.song)` move to the key that landed (`:200`); `dispatch::step` clears after the operator's raw key lands (`:230`). Imports: `Other` and `keystroke` on the existing two `use` lines. |
| `src-tauri/src/commands/mod.rs` (744 → 745) | `manual_step` clears the flag before the conductor-path Next/Back is dispatched (`:602`); the raw path is cleared by `dispatch::step` itself. |
| `src-tauri/tests/dispatch.rs` (+70 lines, not counted) | fake: `lost: Mutex<Option<usize>>` (`:25`), `lose_key(nth)` (`:39-41`), the lost key in `log` (`:46-54`: an error back, the screen unmoved); the `Sent` literal gains the field (`:210`); tests `partial_key_sequence_updates_sent_per_key_and_flags_uncertain` (`:439`) and `an_operator_step_clears_position_uncertain_and_the_next_goto_is_sent` (`:465`). |
| `.10x/adrs/025-commands-from-files-and-keys-safety-rules.md` | status line (§§ 1–4 and § 6 Accepted 2026-11-28; § 5 deferred; § 7 Proposed) and amendment 1 (the citations, what V8-lite built by `path:line`, what the flag does not cover). |
| `.10x/reviews/2026-11-28-v8-lite-tickets.md` | V8L-01, V8L-02, V8L-03 (plan V8 steps 2, 3, 4): the plan's text, the files by `path:line`, "deferred behind the first autonomous Sunday (R17, FA-72)"; not filed (FA-02 batch). |
| Records | this file; `decisions/sde/church-autoadvance.md` and `decisions/security/church-autoadvance.md` ("V8-lite"); `status.md` (the V8-lite paragraph, "Last Updated"); `handoff.md` (the V8-lite section; the wiring row and the V8-lite ceiling row in the tables, one sentence under the ceilings). |

Not touched: `lib.rs` (no new export: `commands/` reaches the setter and clearer through `crate::dispatch`), `listen.rs`, `http_api/`,
presenters, voxxad, GUI, conductor, `events.rs` (replay), `Cargo.toml`, `ci.yml`, `scripts/loc_budget.py`. No `position_confirmed`
command (§ 2.3). No `trace` line.

## 2. Assumptions and decisions (the user was absent)

1. **The confirm is the existing operator step**, as the brief prefers: `dispatch::step` (the raw Next/Back with no song active) and
   `commands::manual_step` (the conductor path with a song active, which reaches `drive` with `operator == false` and would otherwise be
   refused). No `position_confirmed` command: nothing can call one before V14's Resume card (ADR-025 § 2 "asks in the app's terms"),
   and a command nobody can call is not built. The Resume card becomes the clearer's second caller.
2. **The WorshipTools guard's ask does not set the flag.** `KeystrokeDriver::tap` runs the guard before `send` (`presenters/keystroke.rs:249-256`),
   so `Other(FRONT_MSG)` means nothing was pressed and the position is still known. Setting the flag there would put a red hold behind
   every amber "Bring WorshipTools Presenter to the front." (the pilot's main flow) and break `tests/worshiptools.rs:324-336`, which pins
   `sent` unchanged (whole struct, the new field included) after a refusal. The exemption is a string compare with `keystroke::FRONT_MSG`
   (`dispatch.rs:194`); a `CtlError` variant for "refused, nothing sent" would be cleaner but is a presenters-row change, out of scope.
3. **"Nothing is sent" covers every automatic action**, blank included (`dispatch.rs:126` refuses Goto, Blank and Unblank while the flag
   is set and `operator` is false). The brief's test names the Goto; ADR-034 § 2's hold reads "current slide kept, nothing sent" and a
   keystroke app's blank is a key too. The conductor's Blank at a prayer is therefore held while uncertain; the operator's Blank button
   still works. The first test pins the Blank refusal as well.
4. **The refusal is an `Err`, like the focus guard's** (`FOCUS_MSG`): `commands::dispatch` shows it as `presenter-error` (the GUI's red
   "didn't take the last slide change: …" sentence, `src/simple/logic.js:25`), voxxad logs an `error` line. `UNCERTAIN_MSG` is "position
   uncertain: press Next or Back to confirm the slide"; it names no slide, song or word. V14 owns the operator sentence (FA-62).
5. **`sent.song` moves per key as well as `sent.global`** (`dispatch.rs:200`). `step_from` (`presenters/mod.rs:24-44`) models the blank a
   WorshipTools song opens on by shifting the start one slide down when the song changes; after a lost key with `sent.song` still the old
   song, the next run would shift again and press one key too many. With the target song recorded per key, every `step_from` case gives the
   right count (worked through for the same-song, next-song and nothing-sent cases). For drivers without blanks the label is harmless:
   `step_from` ignores the song for them and nothing else reads `sent.song`.
6. **Operator actions pass but do not clear** (`operator == true`: the song chip, HTTP gotos, the Blank button). The brief names Next or Back
   as the confirm; a chip or HTTP goto while uncertain would need 3 more lines to clear. Open for the comparator (§ 8).
7. **The "before" eval** is the committed baseline: `replay_of_the_committed_fixtures_passes_the_baseline` pins all 22 cells of every row
   and passed at 82ddbf0 (the 286-test run) and after; the CI eval step was run on the final tree (§ 6). The eval binaries were not run
   separately before the change.
8. **ADR-025:** §§ 1–4 and § 6 accepted; § 5 left deferred; § 7 left Proposed (the brief names §§ 1–4 and § 6 only; § 7 is V13's
   validator). FA-33 has no per-line founder answer in the batch tables; the item's recommendation (a) at `founder-action-items.md:541`,
   the spec's "not built in v1" (`spec.md:477`, `:805`) and the blanket line `:239` are what is cited (inferred, stated in the amendment).
9. **Tickets:** plan step 5 (GUI tests for the two sentences) is folded into V8L-01 and V8L-03, which own the sentences; FA-72's
   trigger wording ("V8 steps 2–4 after V8c proves re-anchor") is quoted beside the brief's sentence.
10. **Commits:** code and tests in one (d2f1a53), ADR and tickets in one (c5eec5d), the records in one. The Rust gates ran on d2f1a53's
    tree, which the two later commits do not change; the root gates and the scan ran before each commit.
11. **Line count:** 16 of the ≤ 20 share. The setter and clearer as named free functions are 6 of the 16 (the brief asks for named
    functions); methods on `Sent` would be 8. `UNCERTAIN_MSG` as a const (1 line) mirrors `FOCUS_MSG`; inlined, rustfmt breaks it to 3.

## 3. Ponytail review of the change (ponytail-review, on my own diff)

**What this change does:** when voxxa steps a keystroke app through several slides with Right or Left keys and one key is lost, voxxa
now remembers how many keys landed instead of where it meant to go, raises a flag, and sends nothing automatic until the operator
presses Next or Back in voxxa. Load assumed: one operator, one PC, keys 60 ms apart, at most a few keys per move.

**Must fix**
1. **The guard's ask would have set the hold** (`src-tauri/src/dispatch.rs:191-197`, first design; fixed before the first build)
   - **What this is:** the loop sets the flag on any key error.
   - **Problem:** the WorshipTools driver refuses a key with "Bring WorshipTools Presenter to the front." before sending it
     (`presenters/keystroke.rs:249-256`). Presenter behind another window is the common case, so every amber ask would have been followed
     by a red hold and an extra operator step, and `tests/worshiptools.rs:324-336` would fail.
   - **Fix (done):** the error text equal to `keystroke::FRONT_MSG` does not set the flag (`dispatch.rs:194`); nothing was pressed, so the
     position is still known.
   - **If we skip it:** the pilot's main recovery flow gains a red hold on every Sunday the window order changes.

**Should fix**
2. **One clear site has no test** (`src-tauri/src/commands/mod.rs:602`)
   - **What this is:** the operator's Next/Back with a song active clears the flag before the conductor's Goto is dispatched.
   - **Problem:** `manual_step` needs a Tauri `AppHandle`; no test constructs one, so the line is read, not run. The raw-step clear
     (`dispatch.rs:230`) is tested.
   - **Fix:** none inside V8-lite; a commands test harness is its own step. Left, one call, reviewed by eye.
   - **If we skip it:** a later refactor of `manual_step` could drop the line and the hold would never clear during a song.
3. **The GUI is told the target after a partial run** (`src-tauri/src/dispatch.rs:93-95`, `tell_gui`)
   - **What this is:** `commands::dispatch` emits `slide-advanced` when `drive` was Ok or `sent` moved.
   - **Problem:** after a lost key `sent` has moved, so the GUI is told the Goto's target while the screen is two slides behind. Before
     V8-lite the GUI was told nothing and stayed on the previous slide: wrong either way.
   - **Fix:** V14 draws "Not sure. Holding slide n of m." from the flag (FA-62); a `!after.position_uncertain` term in `tell_gui` would be
     0 lines but only swaps one wrong slide for another. Left, named for V14.
   - **If we skip it:** the song strip and stage window name the target slide until the operator confirms.
4. **An operator Goto while uncertain does not clear** (`src-tauri/src/dispatch.rs:126`)
   - **What this is:** the song chip and HTTP gotos pass the refusal (`operator == true`) and press keys from the per-key position.
   - **Problem:** the operator has acted on the screen, yet the next conductor move is still refused until Next or Back.
   - **Fix:** 3 lines (`if operator { clear_position_uncertain(sent) }` after a successful Goto). Left: the brief names Next or Back as
     the confirm; the comparator decides.
   - **If we skip it:** one extra Next or Back after a chip click while uncertain.

**Nice to have**
5. **The string compare with `keystroke::FRONT_MSG`** (`dispatch.rs:194`): a `CtlError` variant "refused, nothing sent" would say it in
   the type; presenters row, not this step.
6. **`UNCERTAIN_MSG` reads oddly behind the GUI's prefix** ("… didn't take the last slide change: position uncertain: …",
   `src/simple/logic.js:25`); V14 replaces the sentence.

**Verdict: Ship.** Finding 1 was fixed before the first commit; 2–4 are left with their reasons above. **Lean:** −0 lines inside the
brief's constraints (named setter and clearer, the const). **Not checked:** CI on Linux and macOS (no OS-specific path in the change);
the real driver's error on a lost `SendInput` (enigo 0.2 returns an error; never exercised against a window, by the safety rules); a
key the app drops without an error (Presenter run as administrator) is counted as landed, by design (ticket V8L-03); the 10x lane.

## 4. Setter and clearer

| Role | `path:line` | Callers today |
|---|---|---|
| field | `src-tauri/src/dispatch.rs:26` (`Sent.position_uncertain: bool`, `Default` false) | read at `dispatch.rs:126`; V13a's `/state`, V14 later |
| setter | `src-tauri/src/dispatch.rs:35-37` (`set_position_uncertain(&mut Sent)`) | `dispatch.rs:195` (a lost key); V8b's verify and V13s's hold later |
| clearer | `src-tauri/src/dispatch.rs:40-42` (`clear_position_uncertain(&mut Sent)`) | `dispatch.rs:230` (`step`, after the raw key lands); `src-tauri/src/commands/mod.rs:602` (`manual_step`, conductor path); V14's Resume card later |
| refusal | `src-tauri/src/dispatch.rs:126` (`UNCERTAIN_MSG`, `:31`) | every non-operator action while set |
| per-key | `src-tauri/src/dispatch.rs:200` | the stepping loop |

Nothing else writes the field (`grep -n position_uncertain src-tauri/src`: `:26`, `:36`, `:41`, `:126` and the two call sites).

## 5. Budgets (`python scripts/loc_budget.py`, tokei 15.0.0, exit 0 both times, every row OK)

Before (82ddbf0, this worktree before any edit):

| Row | Used / cap |
|---|---|
| conductor (aligner/) | 1169 / 1200 |
| conductor evidence (ADR-009 minimum, aligner/evidence/) | 215 / 500 |
| presenters/ total | 1396 / 2000 |
| importers/ + planning_center/ | 1373 / 1600 |
| everything else in src-tauri/src | 894 / 904 |
| wiring (dispatch.rs, listen.rs, http_api/, commands/) | **1288 / 1438** |
| discovery (src/discovery/) | 223 / 250 |
| updater (src/updater/) | 98 / 150 |
| voxxad binary (src/cli/voxxad/) | 552 / 600 |
| recognizer (transcription/ + recognizer code + vad/) | 557 / 825 |
| voxxa-eval (src/cli/voxxa-eval/) | 594 / 600 |
| onset (src-tauri/src/aligner/onset/) | 0 / 750 |
| input chain (src-tauri/src/input/) | 0 / 600 |
| position (src-tauri/src/position/) | 0 / 900 |
| GUI (src/, index.html, stage.html) | 2860 / 3000 |
| Simple mode (src/simple/*) | 450 / 600 |
| health check (src/health/) | 0 / 450 |
| driver presenters/freeshow.rs | 128 / 400 |
| driver presenters/keystroke.rs | 396 / 400 |
| driver presenters/openlp_v2.rs | 180 / 400 |
| driver presenters/opensong.rs | 130 / 400 |
| driver presenters/propresenter7_rest.rs | 169 / 400 |
| driver presenters/propresenter7_ws.rs | 186 / 400 |
| runtime npm dependencies | none |

After (d2f1a53 and later; the Rust tree is the same in c5eec5d and the records commit):

| Row | Used / cap |
|---|---|
| conductor (aligner/) | 1169 / 1200 |
| conductor evidence (ADR-009 minimum, aligner/evidence/) | 215 / 500 |
| presenters/ total | 1396 / 2000 |
| importers/ + planning_center/ | 1373 / 1600 |
| everything else in src-tauri/src | 894 / 904 |
| wiring (dispatch.rs, listen.rs, http_api/, commands/) | **1304 / 1438** |
| discovery (src/discovery/) | 223 / 250 |
| updater (src/updater/) | 98 / 150 |
| voxxad binary (src/cli/voxxad/) | 552 / 600 |
| recognizer (transcription/ + recognizer code + vad/) | 557 / 825 |
| voxxa-eval (src/cli/voxxa-eval/) | 594 / 600 |
| onset (src-tauri/src/aligner/onset/) | 0 / 750 |
| input chain (src-tauri/src/input/) | 0 / 600 |
| position (src-tauri/src/position/) | 0 / 900 |
| GUI (src/, index.html, stage.html) | 2860 / 3000 |
| Simple mode (src/simple/*) | 450 / 600 |
| health check (src/health/) | 0 / 450 |
| driver presenters/freeshow.rs | 128 / 400 |
| driver presenters/keystroke.rs | 396 / 400 |
| driver presenters/openlp_v2.rs | 180 / 400 |
| driver presenters/opensong.rs | 130 / 400 |
| driver presenters/propresenter7_rest.rs | 169 / 400 |
| driver presenters/propresenter7_ws.rs | 186 / 400 |
| runtime npm dependencies | none |

The one row that moved: **wiring 1288 → 1304 / 1438** (134 left; 16 of the ≤ 20 share in ADR-028 amendment 1 § 5): per file (tokei
`--files`) `dispatch.rs` 147 → 162, `commands/mod.rs` 744 → 745, `listen.rs` 159, `http_api/mod.rs` 238 unchanged. The remaining
wiring ceilings (V8c 20, V8b 30, V3b task 6 15, V9 10, V13a 40, V13s 15, V11 20) sum to 150 against 134 left. No cap raised; no row
added; no dependency.

## 6. Gates and tests

On d2f1a53's tree (Windows 11, Git Bash, rustc 1.99.1, `CARGO_TARGET_DIR=C:/dev/v8l-pony-target`, `-j 2`, one cargo command at a
time, the log in the lane's scratchpad): `cargo fmt --check` clean (`cargo fmt` had changed nothing in the edits); `cargo clippy
--all-targets -- -D warnings` clean; `cargo clippy --all-targets --features cli -- -D warnings` clean; `cargo test --features cli`
**288 passed, 0 failed, 1 ignored** in 31 test binaries (before, at 82ddbf0 in this worktree: 286 passed, 0 failed, 1 ignored); the
CI eval step (`cargo build --features cli --bin voxxad --bin voxxa-eval && cargo run --features cli --bin voxxa-eval`) exit 0,
`OK: no metric is worse than fixtures/baseline.json`. From the root: `python scripts/loc_budget.py` exit 0 (§ 5); the media-guard
job's loop: 420 tracked paths at d2f1a53, 421 at c5eec5d, 0 media outside the 15 allowed recordings; `git grep -lIP '[\x00\x0b]'`
empty on every staged file.

The eight numbers, identical before and after (pinned per row and per cell by `replay_of_the_committed_fixtures_passes_the_baseline`,
which passed in both runs; the table below is the final tree's CI eval step):

| fixture | slides | gotos | hits | missed | precision | recall | median ms | p95 ms | false/set | double | blank ms | unblank ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| jump-be-thou-my-vision | 4 | 4 | 4 | 0 | 1.00 | 1.00 | 1200 | 5850 | 0 | 0 | - | - |
| prayer-before-first-song | 2 | 2 | 2 | 0 | 1.00 | 1.00 | 1710 | 2800 | 0 | 0 | 6800 | 1710 |
| prayer-between-songs | 4 | 4 | 4 | 0 | 1.00 | 1.00 | 2490 | 4870 | 0 | 0 | 7280 | 2490 |
| prayer-then-reprise | 3 | 3 | 3 | 0 | 1.00 | 1.00 | 2900 | 2900 | 0 | 0 | 200 | 1500 |
| prayer-without-pause | 2 | 2 | 2 | 0 | 1.00 | 1.00 | 1900 | 2900 | 0 | 0 | 6600 | - |
| refrain-it-is-well | 6 | 6 | 6 | 0 | 1.00 | 1.00 | 2120 | 3900 | 0 | 0 | - | - |
| total | 21 | 21 | 21 | 0 | 1.00 | 1.00 | 2310 | 4870 | 0 | 0 | 7280 | 2490 |

V2's nine columns on the same run, total row: `0.25 0.00 0 0 0.00 0 2800 3900 74.30` (as recorded by V2). Replay never calls `drive`
(`cli/voxxad/events.rs:194-243` is the conductor alone; `--presenter none` keeps `drive` out of the sink), so the action lines of every
committed session log are byte-identical by construction and by `replay_determinism`.

Tests in `src-tauri/tests/dispatch.rs`: 13 → 15. `partial_key_sequence_updates_sent_per_key_and_flags_uncertain` (`:439`): four
Rights from slide 0 to global 4, the third lost → `p.take() == ["next", "next"]`, `sent.global == Some(2)`, the flag set, the screen
at 2; then a Goto and a Blank are refused with "position uncertain", press nothing, `sent.global` still 2.
`an_operator_step_clears_position_uncertain_and_the_next_goto_is_sent` (`:465`): the same lost run; a lost operator step keeps the
flag; the operator's Next lands → flag cleared, `sent.global == Some(3)`; the next automatic Goto to global 5 presses two keys and the
screen agrees (`(5, false)`, `(sent.global, sent.song) == (Some(5), Some(1))`). `tests/worshiptools.rs:324-336` (unchanged) pins that
the guard's ask leaves `sent` unchanged, the new field included.

## 7. Lane scan (layout § 4.4) on the staged files of every commit, counts per file

Scan 1 = the private-terms file (`grep -c -i -F -f`), scan 2 = the regex; "whole / added" = the whole staged file and its added lines.

| Commit | File | Scan 1 whole / added | Scan 2 whole / added (class) |
|---|---|---|---|
| d2f1a53 | `src-tauri/src/dispatch.rs` | 0 / 0 | 0 / 0 |
| | `src-tauri/src/commands/mod.rs` | 0 / 0 | 2 / 0 (the `password` configuration field name, pre-existing) |
| | `src-tauri/tests/dispatch.rs` | 0 / 0 | 0 / 0 |
| c5eec5d | `.10x/adrs/025-commands-from-files-and-keys-safety-rules.md` | 0 / 0 | 0 / 0 |
| | `.10x/reviews/2026-11-28-v8-lite-tickets.md` | 0 / 0 | 0 / 0 |
| records | `.10x/reviews/2026-11-28-ponytail-v8-lite.md` | 0 / 0 | 0 / 0 |
| | `.10x/decisions/sde/church-autoadvance.md` | 4 / 0 (pre-existing entries) | 19 / 0 (pre-existing entries) |
| | `.10x/decisions/security/church-autoadvance.md` | 0 / 0 | 11 / 0 (pre-existing entries) |
| | `.10x/status.md` | 8 / 0 (pre-existing, FA-12 (c)) | 5 / 0 (pre-existing) |
| | `.10x/handoff.md` | 9 / 0 (pre-existing, FA-12 (c)) | 12 / 0 (pre-existing) |

Zero private terms in every added line of every commit; the pre-existing hits in `status.md`, `handoff.md` and the decision files
stay per FA-12 (c).

## 8. Not built, open questions, deviations, tech debt

- **Not built, on purpose:** `position_confirmed` (no caller before V14); plan V8 steps 2–5 (tickets V8L-01 … V8L-03; step 5 folded
  in); any `trace` line; any GUI, presenters, voxxad or conductor change; any `statusLight` sentence.
- **Open question (comparator):** should an operator Goto (song chip, HTTP goto) while uncertain also clear the flag (§ 3 finding 4,
  3 lines)? Should the conductor's Blank be held while uncertain (§ 2.3; the first test pins "yes")?
- **Open question (comparator):** `sent.song` moving per key (§ 2.5) is this lane's reading of `step_from`'s blank model; the 10x lane
  may have moved `sent.global` only, which miscounts by one after a lost key while passing a WorshipTools blank.
- **Deviations from the prompt's letter:** the refusal covers Blank and Unblank, not only the Goto; the WorshipTools guard's ask is
  exempt from the setter; the "before" eval is the pinned baseline, not a separate run.
- **Tech debt:** `tell_gui` after a partial run (§ 3 finding 3, V14); the string compare with `keystroke::FRONT_MSG` (finding 5); no
  test for `commands/mod.rs:602` (finding 2); a key dropped without an error counts as landed (V8L-03); `UNCERTAIN_MSG` wording (V14).
- **Records gap:** FA-33 has no per-line founder answer in `founder-action-items.md`; the amendment cites the item's recommendation,
  the spec's "not built in v1" and the blanket line `:239` (inferred).
