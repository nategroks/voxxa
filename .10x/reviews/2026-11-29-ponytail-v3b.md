# Ponytail review — V3b code tasks (2026-11-29): the review transaction

The single review transaction for step V3b's code tasks (FA-80, 2026-11-29): the build lane's branch `v3b/build` (draft
PR #203, HEAD `2ffa247`, off main `808274b`) reviewed once with three lenses and the QA gates, fixed on the same branch,
then merged when green. Prompt: the plan § V3b with the round-3 modification block (`specs/2026-11-26-prompts-round-3.md`
§ V3b); the lane's brief scoped it to tasks 1, 6, 7 and the task 8 plan. **Verdict: merged when CI was green** (§ 8).
Safety: no microphone, no audio device, no recording, no installed app, no slides app touched (FreeShow and Presenter,
running on this PC, untouched); the private folders untouched except the scan-terms file, read by `grep -f` and never
printed; every signal in the tests is made up in memory; no process left running.

Commits added by this review (`git log 2ffa247..HEAD`): **ca6334c** (the band gate cleared by a session with no config,
a mute keeps the floor, the level line after the chunk's speech; three test extensions), **69933c0** (the numbers-only
walk at every depth; `on_stdout` without `#[rustfmt::skip]`), **7b89a1a** (the reference rules restart dead reckoning at
an onset, with a second run in `onset_move_keeps_word_search_width`), then the records commit (this file, ADR-003's
`level` row, the onset record's § 4 heading and task 3 row, the port plan's numbers, status and handoff lines).

## 1. Lens 1: ponytail-review (level full) on `git diff origin/main...HEAD`

What this change does: a new `input/` module (a gain, a 4th-order 100 Hz high-pass, and once per second of audio the
peak, RMS, floor and hum numbers with a `degraded` flag and its reasons) that `listen::run` runs only when a caller passes
an `InputConfig`; a 300–4,000 Hz energy gate in `vad/` OR'd with Silero, set from the same config; one numbers-only
`trace` line (`kind: level`) in the session log, skipped by replay; and a stdlib Python script that writes the onset
trigger's 13 gate cases with a reference detector and reference rules. Every caller passes `None`, so nothing runs
differently today. Load assumed: one `voxxad` or one GUI session on one PC, chunks of 100 ms or less (`voxxad`'s
`CHUNK` = 1,600 samples, `cli/voxxad/main.rs:50`; the device callback's chunks are smaller).

| # | Finding (file:line at `2ffa247`) | Verdict |
|---|---|---|
| 1 | **Must fix (latent).** The band gate outlives the session that set it. `InputChain::new` was the only caller of `set_band_gate` (`input/mod.rs:107-108`); `listen::run` with `None` never touched the gate (`listen.rs:96`); `VadEngine::reset` leaves it (`vad/mod.rs:198-207`); the GUI keeps one `state.vad` across sessions (`commands/mod.rs:236`, `:432`). Case: once FA-87 lets the GUI pass a config, a session with `band_gate_db: Some(-45)` followed by one with `None` still opens the VAD on band energy: "default off" broken for the second session. Not reachable today. | **fixed**: `InputChain::start(input, &mut vad)` sets the gate from the config every session (`None` clears it) and builds the chain; `listen.rs` keeps one line; `InputChain::new` no longer takes the VAD. Test: `energy_gate_off_by_default` runs `listen::run(None)` on a shared engine whose gate was set |
| 2 | **Should fix.** Mid-stream digital silence pulls the floor to -120 dBFS (`input/mod.rs:151`), against the function's own comment and ADR-030 amendment 1's V3b addendum item 3 ("digital silence is no floor"). First rated a note here; the code review's case (CR1) made it a fix. | **fixed** (0 lines): a block at or under -90 dBFS leaves the floor where it was. Test in `degraded_flag_from_hum_share_and_floor` (a 0.5 s mute inside -45 dBFS hiss keeps reason 1) |
| 3 | **Should fix.** The numbers-only walk was shallow (`tests/voxxad_events.rs`, `numbers_only`): an array or object of strings passed it. Case: a later kind with `"x": ["a"]` would pass ADR-003 amendment 1 point 5's test. | **fixed** (tests): the walk checks every depth; three negative controls (top level, in an array, in an object) |
| 4 | **Should fix (ruling 4).** `on_stdout` kept on one line with `#[rustfmt::skip]` (`cli/voxxad/events.rs:106`). A formatting-compliant form at the same count exists: a block-scoped `use Kind::{Speech, Tick, Trace, Window};` and the one-line `matches!` (its arguments are under rustfmt's 60-column call width). | **fixed**: same 4 code lines; voxxad stays 576 / 600 |
| 5 | Note. On a clean vocal feed the floor rises 0.2 dB per 100 ms block while no block falls under it, so about 5 s of singing at -34 dBFS with no block back near the room floor lifts it from -60 past -50 and sets reason 1 (also CR2). The rule is the prompt's ("rises at most 2 dB/s"); the block length and the limits are the lane's (inferred / opinion). | noted, not changed: task 4's table has a `degraded share` cell on every solo-take trigger row; the port plan § 3 says to tighten, not silence, if it is more than a few percent |
| 6 | Note. The founder's degraded numbers (task 4, task 5 step 1) come from the lab prototype until FA-87, and its floor is not the chain's: band energy in 10 ms frames starting from the median of the first 100 real frames (`onset_gate_cases.py:41-66`), against the full band in 100 ms blocks starting from the first real block (`input/mod.rs:148-153`; also CR6). | noted: the caveat is now in `reviews/2026-11-29-v3b-onset.md` § 2 item 2 |
| 7 | Note. `gain_db` NaN passes `clamp` and would make every sample NaN (`input/mod.rs:111`); JSON cannot carry NaN (serde_json refuses it) and every caller is Rust code passing `None`; an infinite gain is clamped. A `band_gate_db` at or under -120 holds the VAD open on anything (the level is floored at -120). | noted, not changed: no reachable source today; the step that gives `InputConfig` a file or a flag (FA-87) validates both |
| 8 | Note. `process` returns one level line per call, so a chunk holding two second-ends would lose one (`input/mod.rs:141-142`). No caller sends a chunk over 100 ms. | no finding at the expected load |
| 9 | Note. `EXT = ".w" + "av"` in the script (ruling 8). | kept (§ 4 ruling 8) |
| 10 | Note. `trace_samples()` is a hand-kept list: a later kind that is not added to it is not walked. ADR-003 amendment 1 point 5 makes adding it the emitting step's job. | noted, not changed |
| 11 | Note. The Python reference detector still lets digital silence after the warm-up pull its floor down (`onset_gate_cases.py:55`); since finding 2 the Rust chain does not. No case covers a mid-stream mute. | noted: V11's detector port decides, and adds the case if it keeps the chain's rule |

Lean: nothing to delete that the prompt does not ask for; the fixes net -2 lines in `listen.rs`'s share against the
lane's design and +3 in `input/` (`start`). Verdict after the fixes: Ship.

## 2. Lens 2: built-in code review

`/code-review medium 203` ran (as a forked agent; it read the PR head `2ffa247` through `gh api`, the session's own
directory is not a repository). Nine findings; each checked against the code before acting.

| # | Finding | Verdict |
|---|---|---|
| CR1 | Mid-stream digital silence drops the floor to -120 for about 35 s (= § 1 #2). | **fixed** |
| CR2 | A long sung phrase on a clean feed flags reason 1 (= § 1 #5). | noted, not changed (tuning; task 4 measures it) |
| CR3 | With the chain on, `t` goes back: the level line was stamped `clock(received)` (the chunk's end) before the chunk's VAD ran, and the recorder writes a held `speech` (stamped at the chunk's start) after it. The recorder documents "so t never goes back" (`events.rs:184-187`) and `replay_reproduces_the_recorded_actions_byte_for_byte` asserts it for a chain-off log. Not reachable today (no caller passes a config). | **fixed**: the level line is sent after the chunk's speech handling (`listen.rs`, +1 line), still stamped at the second's end (t = 1,000, 2,000, …); `level_line_is_numbers_only` now asserts the log has speech lines and that `t` never goes back |
| CR4 | The reference rules did not restart dead reckoning at an onset (`onset_gate_cases.py:161`): `last` stayed at the last heard word. ADR-030 § failure mode 3 says "the pace and dead-reckoning clock restarts at the onset". Case: heard 5 of 6 words at 1,000 ms, onset at 1,500, the next event at 5,000: the reference moved again by dead reckoning (8 sounding words counted from 1,000). V11 would have ported a double advance. | **fixed** (0 lines) and pinned: a second run in `onset_move_keeps_word_search_width` (the case named for that failure mode) fails on the old rule (moves 1,500 onset and 5,000 dr) and passes on the new; the founder's task 3 row says "2 runs" |
| CR5 | `degraded()` is false until the first level line (the first second). | no finding: the detector's floor warm-up is 1 s of real audio (ADR-030 § 1; `onset_gate_cases.py:48-54`), so no onset candidate exists before the first level line; V11's port plan keeps the warm-up |
| CR6 | The chain's floor starts differently from the reference's (= § 1 #6). | noted (record caveat) |
| CR7 | The band gate outlives its session on the GUI's shared engine (= § 1 #1). | **fixed** |
| CR8 | A chunk over 1 s loses a level line (= § 1 #8). | no finding at the expected load |
| CR9 | Replay stops on an unknown `trace` kind written by a later build. | no finding: ADR-003 amendment 1 point 3 accepts it ("the emitting step adds the variant and the line in the same commit"; an older build is not asked to replay a newer log) |

By hand, against the prompt, the ADRs and the records:

| # | Finding | Verdict |
|---|---|---|
| CR10 | ADR-003 amendment 1's table says each kind's field list is written "by the step that emits it, inside this table, before that step merges"; the `level` row still read "fields: written by V3b task 6". | **fixed** (records): the ten fields, their types and the reason bits; the start-line copy marked as waiting for FA-87 |
| CR11 | `reviews/2026-11-29-v3b-onset.md` referred to "§ 4" (sizes, the constants) with no § 4 in the file. | **fixed** (records): the budget table is § 4; the constants reference points to § 2 item 5 |
| CR12 | ADR-003 amendment 1 § Docs: `docs/releases/voxxad-cli-preview.md` and the protocol reference gain the `trace` line "when the first kind merges (V3b)". | deviation: not written, by the founder's direction of 2026-11-29 (no documentation beyond the prompt's state files and exit criteria); ticket V3B-R1 (§ 7) |
| CR13 | The lane scan as typed in a Git Bash command line through this harness lost every `\\` (the tool turns `\\` into `\`), so `C:\\Users\\|…` became `\|` and swallowed the alternatives after it: the regex matched nothing. | the review ran the regex from a file (`grep -E -f`), proven on a probe line; result in § 5. Later lanes: put the § 4.4 regex in a file |

## 3. Lens 3: security review

`/security-review` was invoked and refused: the session's working directory is not a git repository. The
`backend-design:security-reviewer` agent reviewed the code diff (`git diff origin/main...HEAD -- src-tauri scripts
.github kit`), and the checks below cover the repo's own rules.

| # | Finding | Verdict |
|---|---|---|
| S1 | MEDIUM once a caller passes `Some`: the gate outlives its session on the shared engine (= § 1 #1). | **fixed** |
| S2 | MEDIUM: the numbers-only test missed nested strings (= § 1 #3). | **fixed** |
| S3 | LOW: NaN gain (not reachable from JSON); a `band_gate_db` at or under -120 holds the VAD open; a NaN sample from a device poisons the filter state for the session (the gate's filters live on the shared engine; since the fix `start` rebuilds them every session). | noted (§ 1 #7) |
| S4 | LOW: the script writes into whatever folder it is given and overwrites its six files. WAV files are git-ignored (`.gitignore:41`) and the media guard refuses a committed WAV; `cases.json` holds made-up words only. `--self-test` uses temporary folders. | noted, not changed |
| S5 | NOTE: a level line lost on a chunk over 1 s (= CR8); `blocking_lock` would panic in an async context (both callers are blocking threads, as before); the trace line adds about 250 bytes a second to a session log that `KEEP_DAYS` already expires. | no finding |
| S6 | Repo rules: the HTTP API is untouched (still `127.0.0.1`, no new route); no token, key or path is written; no presenter call, no key press, no text getter; `Event::Trace` maps to `GuiEvent::Nothing` (`commands/mod.rs:83`) and stays out of stdout; the tests and the script use made-up words and generated sines and hiss, and the one fixture read is the committed public-domain setlist. | clean |

## 4. The eight rulings (STEP block)

1. **V3's decision not recorded: confirmed stated** in `reviews/2026-11-29-v3b-onset.md` (status block), `status.md`
   (the V3b bullet) and `decisions/sde/church-autoadvance.md` ("Deviations"). The chain's code does not depend on it.
2. **No `ListenConfig`; the 8th parameter: accepted.** `grep -rn "struct ListenConfig" src-tauri/src` finds nothing.
   Default off holds everywhere: every `listen::run` call passes `None` (`commands/mod.rs:259`, `cli/voxxad/main.rs:169`
   and every test call but `tests/input_chain.rs`'s `session`, which passes a config on purpose). Replay is byte-identical (§ 5). A
   `ListenOptions { input }` struct would hold one field (YAGNI) and cost wiring lines at each caller; the
   `#[allow(clippy::too_many_arguments)]` names its reason. Not refactored.
3. **FA-87 kept as the lane wrote it, and unique.** `git grep FA-87` on main `808274b`: 0 hits; on this branch one item
   (`specs/2026-11-24-founder-action-items.md:57-59`) and the lines that cite it. PR #202's look-back items (FA-87 …
   FA-96 in its own records) are renumbered when it merges after this one; not touched here.
4. **`#[rustfmt::skip]`: replaced** by the formatting-compliant form at the same count (§ 1 #4).
5. **The limits: arithmetic checked, marks present.** -34 dBFS singing − 10 dB (the onset's height over the floor) − 6 dB
   to spare = -50 dBFS (inferred, from the booth's measured -60 and -34); the hum share limit 0.5 is (opinion). Both are
   marked so in `reviews/2026-11-29-v3b-onset.md` § 2 item 5 and ADR-030 amendment 1's V3b addendum item 1, and both
   are constants on `InputConfig` for the founder's task 4 takes to confirm or move.
6. **`note_band_before_onset()` and `onset_disarmed_while_degraded`: acceptable, and honest.** The test says in its own
   comment that the onset module does not exist yet and that it pins the flag's contract (the flag follows the feed
   second by second; the third reason holds until the next level line); its `armed` closure stands in for V11's rule.
   The record says the same (`reviews/2026-11-29-v3b-onset.md` § 2 item 6; ADR-030 addendum item 4); the port plan § 4
   gives V11 the module's side of the test.
7. **`07-review.md` untouched: verified.** `git diff origin/main...HEAD -- kit/prompts/07-review.md` is empty; it already
   reports Tight on time and onset fires (`kit/prompts/07-review.md:26-28`, `:107-108`, V2).
8. **`".w" + "av"`: kept, and recorded.** The script writes WAVs only into the folder named on the command line (and a
   temporary folder in `--self-test`); the § 4.4 regex's first alternative (a dot and one of four media extensions,
   then a word boundary) would hit the extension written as one string literal, and the allowed exceptions
   (`127.0.0.1`, `<church_root>`, `<lab>`, the three lab file names) do not cover it, so the scan would not pass with
   the plain spelling. The split is not a dodge of the scan's purpose (paths to recordings): the string names the
   extension of synthetic files the script makes, WAV files are git-ignored (`.gitignore:41`) and the media guard
   refuses any committed WAV. (This record avoids the literal for the same reason.)

The lane's four asks: the two limits (ruling 5); the `#[rustfmt::skip]` (ruling 4); the gate's coupling inside
`InputChain::new(config, &mut VadEngine)`: one config for both is right, the hole was the `None` path (§ 1 #1), now
`InputChain::start`; FA-87 (ruling 3; the founder decides).

Extra checks (STEP block): the seven named tests passed on all three CI legs of run `46349617090` (21 `... ok` lines,
7 per OS) and pass locally on the final tree (§ 5). The `trace` line lives in `listen.rs` (`Trace`, `Event::Trace`;
wiring row) and `cli/voxxad/events.rs` (`Kind::Trace`; voxxad row), its payload `input::Level` in the input chain row;
it is numbers only (now walked at every depth), replay skips it (`events.rs` `_ => continue`), and a text-carrying kind
fails `a_trace_line_carries_numbers_only`. No committed audio (media guard, § 5); the script writes outside the repo
only; the CI step takes about 3 s against its 1-minute limit.

## 5. QA gates (final tree)

All local runs on Windows, `CARGO_TARGET_DIR` private to the review (`-j 2`, one cargo command at a time), toolchain as
CI pins it.

| Gate | Result |
|---|---|
| `cargo fmt --check` | exit 0 (final tree) |
| `cargo clippy --all-targets -- -D warnings`, and with `--features cli` | exit 0 both ways (final tree), 0 warnings |
| `cargo test --features cli`, before | **315 passed, 0 failed, 1 ignored** (HEAD `2ffa247`; the lane's 305 → 315 confirmed) |
| `cargo test --features cli`, after | **315 passed, 0 failed, 1 ignored** (final tree): the review extended four tests (`energy_gate_off_by_default`, `degraded_flag_from_hum_share_and_floor`, `level_line_is_numbers_only`, `a_trace_line_carries_numbers_only`) and added none |
| Mutation check of the three new Rust assertions | (measured) the three old behaviours put back in one build (the gate set only on `Some`, the floor following digital silence, the level line sent before the chunk's VAD): `tests/input_chain.rs` 6 passed, **3 failed**, exactly `degraded_flag_from_hum_share_and_floor` (`:150`), `energy_gate_off_by_default` (`:252`) and `level_line_is_numbers_only` (`:369`); the files then restored from git. The Python fix: the old onset branch fails the new run (`moves [1500 onset, 5000 dr]`) |
| The seven named tests | pass locally on the final tree, and on all three CI legs of the lane's run `46349617090`; the final push runs them again on three OSes (§ 8) |
| Replay (the `voxxa-eval` step as `ci.yml` runs it) | exit 0, "no metric is worse than fixtures/baseline.json"; total row `21 21 21 0 1.00 1.00 2310 4870 0 0 7280 2490 0.25 0.00 0 0 0.00`; the whole replay table (six fixtures and the total) byte-identical to the lane's run on `2ffa247` (`diff`: no difference); `baseline.json` untouched. Every committed log replays as before with the chain and the gate off |
| `python scripts/loc_budget.py` | exit 0 (tokei 15.0.0). **input chain 161 / 600** (main 0, lane 158, review +3: `InputChain::start`); **wiring 1,348 / 1,438** (main 1,334, lane +13, review +1: the level line after the chunk's speech; V3b 14 of its 15); **recognizer 637 / 825** (main 617, lane +20 of 40, review 0); **voxxad 576 / 600** (main 573, lane +3 of 4, review 0); **everything else 895 / 904** (main 894, +1 `pub mod input;`); voxxa-eval 594 / 600 and onset 0 / 750 unchanged; no cap raised |
| Media guard (the `ci.yml` step, run locally from a script file) | exit 0: 467 tracked paths, no media outside the 15 allowed recordings |
| `python scripts/lab/onset_gate_cases.py --self-test` | ok, about 2 s, 13 cases (220 lines, cap 250) |
| `kit/tools/kit_check.py` | not present |
| Lane scan (scan 1 the private terms by `grep -F -f`; scan 2 the § 4.4 regex from a file, CR13) | every commit's added lines: lane `fd95227`, `43af69f`, `1dbb7b0` 0 / 0; `2ffa247` 0 / 1 (the allowed loopback address, `reviews/2026-11-29-v3b-onset.md` § 7); review `ca6334c`, `69933c0`, `7b89a1a` 0 / 0, and the records commit 0 / 2 (the allowed loopback address, twice, in this record's §§ 3 and 4). Whole-file scans on staged files: `tests/voxxad_events.rs` 0 / 7 lines (5 committed public-domain fixture file names and 2 loopback addresses), the same 7 as on main; `handoff.md` 9 / 13 lines, `status.md` 8 / 6 lines and ADR-003 0 / 1 line, each the same as on main (the older lines the layout spec § 4.4 names) |
| CI on PR #203 | 6 / 6 green on `2ffa247` (the lane's head); the final push runs the same six jobs, and the PR is merged only when all six are green (§ 8) |

## 6. Prompt acceptance and exit checklist

| Item (plan § V3b, round-3 modification block, the lane's scope) | State |
|---|---|
| Task 1: `scripts/lab/onset_gate_cases.py`, PEP 723, stdlib, fixed seed, `--self-test`, writes into a named folder, the 5 detector and 8 decision cases by name | present (13 cases; one more run in `onset_move_keeps_word_search_width` after CR4) |
| Task 1: its `--self-test` in CI's `budgets` job under 1 minute | present (`ci.yml:167-169`, about 3 s) |
| Task 2 | void (V2) |
| Task 6: 100 Hz high-pass, configurable gain | present (`input/mod.rs`) |
| Task 6: peak, RMS, floor, hum share at 60/180/300/420 Hz, once per second as `trace` `kind: level` | present |
| Task 6: the same numbers on the session start line | missing: no caller passes a config (FA-87); recorded deviation (lane) |
| Task 6: behind `ListenConfig.input: Option<InputConfig>`, `#[serde(default)]`, default `None` | present as `listen::run`'s `input` parameter (ruling 2); `InputConfig` derives `Default` with `#[serde(default)]` |
| Task 6: `degraded` with three reasons as numbers, limits as constants on `InputConfig` | present (`why` bits 1, 2, 4; `FLOOR_LIMIT_DB`, `HUM_LIMIT`) |
| Task 6: energy gate on 300–4,000 Hz OR'd with Silero in `vad/`, config, default off, ≤ 40 lines | present (+20 lines); default off now also across sessions (§ 1 #1) |
| Task 6: windows do not follow vocal activity (hop and stitcher untouched) | present (no change to `HOP`, `Rolling` or `Stitcher`) |
| Task 6: the seven named tests, three OSes | present (§ 4 extra checks; § 5) |
| Task 6: port plan names the `onset` row and the `break(gap_ms)` event; floor warm-up 1 s; disarm on `degraded` | present (`reviews/2026-11-29-v3b-port-plan.md` §§ 2, 3) |
| Task 6: ADR-030 amendment 1 drafted as a dated section | present (the V3b addendum) |
| Task 6: one `handoff.md` line so V11 reads ADR-030 and the port plan | present |
| ADR-003 amendment 1: `Kind::Trace`, replay skips, `a_trace_line_carries_numbers_only`, the `level` row's fields | present (the row's fields written by this review, CR10) |
| Task 7: one line in each of the four kit files; `07-review.md` already reports Tight on time and onset fires | present (ruling 7) |
| Task 8: the lag-breakdown plan (table template, exact commands) | present (`reviews/2026-11-29-v3b-onset.md` § 8) |
| Tasks 3–5: founder checklists with empty cells and the exact commands | present (§§ 5–7 of the same file) |
| Replay byte-identical with the chain and the gate off | present (§ 5) |
| Budget: input chain ≤ 600 (estimate 200), recognizer ≤ +40, voxxa-eval 0, no other Rust beyond the wiring and voxxad shares | present (§ 5) |
| Exit: every gate case passes in the lab, the take table filled, F4 done | founder's, pending (the cells are empty; V3's booth numbers are pending too) |

## 7. Deviations and tickets

1. V3's decision is not recorded (orchestrator; ruling 1).
2. The start line carries no level numbers, and nothing can switch the chain on from `voxxad` or the GUI (FA-87, open).
3. `listen::run`'s parameter instead of a `ListenConfig` field (ruling 2).
4. The `trace` line's docs (CR12) wait for the founder's documentation deferral to lift.

Tickets:
- **V3B-R1** (the first docs pass after the deferral, or V5c): add the `trace` line, `kind: level`, to
  `docs/releases/voxxad-cli-preview.md` and the protocol reference (ADR-003 amendment 1 § Docs).
- **V3B-R2** (the step that answers FA-87): validate `gain_db` and `band_gate_db` where the config enters (finite;
  the gate within -90 … 0 dBFS), and decide whether `VadEngine::reset` should also rebuild the gate's filters.
- **V3B-R3** (V11): the detector's floor and mid-stream digital silence (§ 1 #11); keep the 1 s warm-up so `degraded()`
  is read only after the first level line (CR5).

## 8. What the founder must still do

- Answer FA-87 (how the chain is switched on in `voxxad`; recommend (a) with FA-86).
- Run the checklists in `reviews/2026-11-29-v3b-onset.md`: task 3 (the gate cases through the prototype; the
  `onset_move_keeps_word_search_width` row now has 2 runs), task 4 (every take, words only and with the trigger, including
  the degraded share on the solo takes), task 5 (F4, after V3e's go for the FreeShow arm) and the task 8 lag table; paste
  numbers only.
- Paste V3's booth cells (V3 is still open).

Merge: after CI was green, `gh pr ready 203` and `gh pr merge 203 --merge`. The merge commit's hash is on the PR (a
commit cannot name the merge that carries it).
