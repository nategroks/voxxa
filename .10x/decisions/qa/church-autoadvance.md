# QA — church-autoadvance

## 2026-11-19 — Q7 final (`q7/base` @ 6386f6b; both verifiers passed)
Details: `reviews/2026-11-19-qa-report.md` §11; the lanes and rulings: `reviews/2026-11-19-ponytail-q7.md`.
- **Both verifiers passed at 6386f6b.** Gates 1-7 and the CI eval step pass (210 passed, 1 ignored; the table unchanged from Q6). The socket mutants (TCP connect, and a UDP socket that never connects) fail the zero-sockets test; a 1 ms change to one logged action fails the determinism test at that fixture only; the NSIS script names neither tool. No test is hidden from CI: all 201 base tests still run with `--features cli`, plus 10 new.
- **Decision: the QA position is final.** Ready to merge once the PR's first CI run shows the evidence in QA report §9-§10 (Linux and Windows socket tests green, the Linux mutant red then green, full-eval green or warning on three OSes with times and the Node 20 check). Then the orchestrator runs full-eval once by hand on `main` (`workflow_dispatch`) and records its tables.
- **Release readiness of Increment 1′:** complete as a developer preview of the CLI; not a church release (p95 4.87 s against 2.5 s, #84; synthetic speech only, #73; founder checklist open).
- **Tickets:** 12 open (1 medium, 11 low), including Q7-08 to Q7-13 added at the close; Q7 closes #47 and #75.

## 2026-11-19 — Q7 verifier fixes (aa16e90)
- Gate 4 was flaky on Windows: `replay_opens_no_socket` counted Winsock-AFD events by pid alone. Fixed: only socket and connect events inside each child's start-to-exit window count (security review §10), with unit tests that fail if the window or the event filter is removed.
- Re-proved at aa16e90: 4 of 4 full `cargo test --features cli` runs pass (210 passed, 1 ignored); the CI eval step exits 0 with the table unchanged; the socket mutant fails; the determinism mutant fails; the NSIS installer names neither tool (control names both). QA report §10.

## 2026-10-24 — Windows verification of Increment 0 (local Windows session, handoff task 1)

Machine: Windows 11 Pro 10.0.26300, AMD Ryzen 3 1200 (4 cores, no SMT), fresh toolchain
installed via winget: Node 24.22.1, rustc/cargo 1.99.1 (stable-x86_64-pc-windows-msvc),
CMake 4.4.4, VS 2022 Build Tools (MSVC 14.44.35207, VCTools workload), LLVM (see below).
Branch: `claude/trusting-newton-v71ebu` @ d976698.

### Finding 1 — whisper-rs-sys 0.11.1 + LLVM ≥ 23 produces an empty `whisper_full_params`
- Symptom: `cargo clippy` / `cargo test` fail with ~60 × `E0609: no field … on type
  whisper_full_params` inside `whisper-rs-0.13.2/src/whisper_params.rs`; the generated
  `bindings.rs` has `pub struct whisper_full_params { pub _address: u8 }` with a layout test
  that expects 264 bytes.
- Not the header: clang 23.1.4 parses `wrapper.h` with zero diagnostics and its AST has
  every field of the struct.
- Isolated repro (scratch crate, same `wrapper.h` and clang args as whisper-rs-sys's
  build.rs, `allowlist_type("whisper_full_params")`):

  | bindgen | libclang | Result |
  |---|---|---|
  | 0.69.5 (pinned by whisper-rs-sys 0.11.x as `^0.69`) | 23.1.4 | empty struct (bug) |
  | 0.72.1 | 23.1.4 | all fields |
  | 0.69.5 | 20.1.8 | all fields |

- `WHISPER_DONT_GENERATE_BINDINGS=1` (bundled bindings) is **not** a workaround on Windows:
  those bindings were generated for a 64-bit LP64 target and fail their own layout
  asserts on MSVC (`attempt to compute 12_usize - 16_usize, which would overflow`, ×3).
- Gotcha: changing that env var does not rerun whisper-rs-sys's build script
  (it only watches `wrapper.h`); `cargo clean -p whisper-rs-sys` is required between tries.
- Unexplained: CI's `windows-latest` (image windows-2025-vs2026 20261021, "LLVM version:
  23.1.1") passes. Either 23.1.1 vs 23.1.4 differs in a way bindgen 0.69 depends on, or CI
  got its bindings another way. Not chased further.
- Local workaround used: LLVM 20.1.8 (`winget install LLVM.LLVM --version 20.1.8`).
- **Recommended fix (cloud owns `src-tauri/`):** move to whisper-rs ≥ 0.14.2
  (whisper-rs-sys ≥ 0.12.1 requires bindgen `^0.71`; whisper-rs 0.16.0 / -sys 0.15.0
  requires `^0.72`), ideally as part of P1.2 since the recognizer moves behind a trait
  there anyway. Until then, `docs/` or CONTRIBUTING should say "LLVM ≤ 22 on Windows".

### Finding 2 — `.github/workflows/build.yml` is invalid YAML (cloud owns workflows)
- Line 105: `releaseName: 'Voxxa ${{ github.ref_name || inputs.version || 'dev' }}'` nests
  single quotes inside a single-quoted scalar. GitHub cannot parse the file, so it reports
  a 0-second "workflow file issue" failure on every push (runs 40149187244, 40148590077)
  and the tag-triggered release build has never run.
- Same file: upload glob `bundle/**/*.nsis` matches nothing (NSIS output is
  `bundle/nsis/*-setup.exe`); `macos-13` runners are retired.

### Results (LLVM 20.1.8, clean whisper-rs-sys build)

| Step | Result | Time on Ryzen 3 1200 |
|---|---|---|
| `npm ci && npm run build` | ok | 0.1 min |
| `cargo fmt --check` | ok | <0.1 min |
| `cargo clippy --all-targets -- -D warnings` | ok | 1.1 min (whisper.cpp already built; cold ≈ 5.5 min) |
| `cargo test` | ok, 0 tests in 3 targets (as expected before P1.1) | 1.7 min |
| `npx tauri build` | ok | 4.8 min |

Artefacts: `bundle/nsis/Voxxa_0.1.0_x64-setup.exe` (3.3 MB) and
`bundle/msi/Voxxa_0.1.0_x64_en-US.msi` (4.6 MB), both unsigned.
Tauri warns that identifier `com.voxxa.app` ends in `.app` (conflicts with macOS bundle
extension); worth changing before the first public release, since the identifier also
names the settings folder and is costly to change later.

### Install test (non-admin, WebView2, tray, Models tab, SmartScreen)
(pending — needs a standard user account and the founder at the screen)

## 2026-11-11 — Q2 verification of the merged base (Phase 5)

Full report: `reviews/2026-11-11-qa-report.md`; tickets: `reviews/2026-11-11-q2-tickets.md`.

### Decisions
- **QA mode = simulate plus one real model download** (user decision). No microphone, no live keystrokes; the presenter always pointed at a local mock and `get_presenter_info` was checked before each dispatch; outbound traffic went through an allow-listing proxy. The founder runs the manual checklist (M1–M14) on the booth PC before any pilot.
- **Fix-now bar applied:** wrong content on the audience screen, crash or freeze, data loss or corruption, listening impossible on ordinary hardware, ADR-007 fixtures, ADR-011 violation. 18 triaged items plus Q2-44 (found by the verifier) are fixed with tests on `q2/10x` (1568810..b09373d); 34 items are tickets (14 medium, 20 low).
- **Every fix has a test that fails without it** (stash or patch-back, then re-mutated by the adversarial verifier). Wrong-slide fixes are tested at the dispatcher (`tests/dispatch.rs`, 10 tests with recording fake presenters that model the screen) or the conductor (`aligner` tests). The GUI-only fix (Q2-18) is covered by the committed CDP smoke `scripts/qa/cdp-smoke.mjs`.
- **ADR-011:** the stage window cannot default to an audience-facing output (created hidden, no position or monitor, opens on the primary display on an operator action). Not a violation. Copy and placement are ticket Q2-30.
- **Wrong-slide items kept as tickets** (adjudicated, not on the audience screen by default): Q2-22 pptx order (Low, synthetic trigger only), Q2-23 Pro7 WS cannot blank, Q2-24 Keystroke after restart, Q2-41 Next at a song's end, Q2-45 .pro7 blank slides, Q2-46 refused blank not retried, Q2-48 shorter Pro7 name.
- **Cut-list evidence gathered, no decision** (user decision): QA report §9 feeds ADR-012.

### How to rerun the GUI checks
1. Build a scratch copy with `additionalBrowserArgs: --remote-debugging-port=9222` on both windows (the WebView2 env var is ignored by wry) and `--features tauri/custom-protocol`. Never commit the switch (ticket Q2-53).
2. Start `python scripts/qa/mock_pro7.py`, launch the scratch exe, run `node scripts/qa/cdp-smoke.mjs`. Last result: 24/24.
3. Stop only the PIDs you started.

### Gates at the Q2 head (b09373d)
All seven pass on Windows: 45 unit + 33 integration tests; budgets GUI 2951/3000, everything else 2489/2500 (11 lines of headroom, the next tight spot).

## 2026-11-13 — Q5: `voxxa-eval` is the QA instrument for auto-advance (ADR-015)
- **What it measures:** each fixture's `voxxad` actions against the operator's `truth.jsonl`: precision (hits ÷ all gotos), recall, median/p95 latency, false advances per set (a wrong slide, a goto outside its row's span, a blank during singing), double advances (a goto to the slide already shown with no blank since, or a blank on a blank screen: the Q3-08 regression check), missed slides, blank and unblank latency (worst per row, `miss` when Voxxa never blanked or never came back). Definitions: `fixtures/README.md` "Metrics" and ADR-015 Decision 6.
- **Quality gate:** CI replays the committed session logs on Ubuntu, Windows and macOS and fails when any metric is worse than `fixtures/baseline.json` (exit 1, `FAIL <row>: <metric> is <v>, baseline needs <=|>= <limit>`). It needs no model and no audio, so it measures the conductor; a recogniser change, or a change to a `SmartConfig` default (Q5-07), needs the logs re-recorded locally (`voxxa-eval --full --record`).
- **Proved locally:** replay passes the committed baseline (exit 0); a scratch baseline with `total.p95_ms` 1000 exits 1 with `FAIL total: p95_ms is 8900, baseline needs <= 1000`. `tests/voxxa_eval.rs` holds the same proof, so `cargo test` also guards the gate.
- **Limits:** the two fixtures are stand-ins (synthetic speech, not singing; Q5-01). Use them to catch regressions, not to claim accuracy in a church. Latency is measured from action lines, not words (Q4-13). The 1 s early tolerance assumes a human operator's reaction time. Explicit `unblank` actions are never scored as false or double advances (known gap, pinned by a test). Neither fixture has an opening prayer before the first song; the 10x lane's fixture of that shape found Q5-04.
- **First numbers** (Whisper Tiny; replay gives the same table): precision 1.00, recall 1.00, latency median 2,900 ms and p95 8,900 ms (a late advance into verse 2, Q4-04), blank 200 ms after a pause but 6,600 ms into a prayer with no pause (Q4-03), unblank 1,500 ms. Q6 tunes against these and tightens the baseline.
- **Q5 final (c10e963, 2026-11-13):** the scorer and gate were mutation-tested in three verifier rounds. Rounds 1 and 2 left survivors that are now killed by tests, and closed two gate gaps (a dropped threshold switched its gate off; a replay that ran Whisper passed locally). In round 3 verifier A passed (full mode reproduced on a fresh clone, replay identical on LF and CRLF checkouts, more than 80 adversarial scoring checks). Verifier B failed: 63 of 70 mutants killed, six survive the tests. The two that matter are an action before the first row's window scored as a hit (Q5-08) and a total row that drops fixtures (Q5-09). **QA position: do not merge Q5 until Q5-08 and Q5-09 (and Q5-10's M52 and M55) have tests that fail under their mutants and a verifier confirms it.** `voxxa_eval` has 26 tests; 168 tests in all.

## 2026-11-13 — Q6 final: the conductor against the budget (ADR-016), `q6/base` @ 4edd7f6
- **Evidence added:** three synthetic text-to-speech fixtures of public-domain hymns (a repeated refrain, a jump, a prayer between songs), made offline with System.Speech straight to WAV files, plus Q5-04's opening-prayer reproduction. Six fixtures in all, all synthetic spoken audio, no singing (Q5-01). A fixture audit found them fit to decide on (truth rows re-derived three ways; generator byte-reproducible on the reference PC).
- **Decision measured twice, independently:** 1.67 false advances per 10 sung songs and p95 11.23 s at 733c7e1 (stream time at file speed, no inference time; live is worse, Q4-02). So the ADR-009 minimum was built.
- **Before → after (replay; full mode equal):** precision 0.93 → 1.00, recall 0.68 → 1.00, false advances 1 → 0, median 4.12 → 2.31 s, p95 11.23 → 4.87 s, unblank 8.49 → 2.49 s; blank and double unchanged. Table per fixture: `reviews/2026-11-13-q6-eval-before-after.md`.
- **Scripted tests** (`tests/conductor_evidence.rs` 19, `tests/conductor_unchanged.rs` 2): repeated chorus (labelled, unlabelled, two-slide chorus), bridge jump and verse jump, dropped and misheard words, an unrelated transcript, operator override (early step, step back, restart, dwell after a step), schema, and two traces of `MachineState`, blanking and `manual_step` taken from the pre-Q6 conductor.
- **Verifiers:** three rounds. Rounds 1 and 2 left conductor lines no test observed; each now has a test that fails under its mutant. Round 3 at 4edd7f6: both verifiers failed, on one item. Verifier B's mutation pass killed about 30 mutants by tests and 3 more only by the CI eval step; 2 low survivors remain (Q6-04, Q6-05).
- **Open, and it blocks the merge:** `jump-be-thou-my-vision` is worse on `median_ms` (900 → 1,200) and `p95_ms` (900 → 5,850) because its recall rose from 0.25 to 1.00, and its 1,000 ms cells cannot be met by any conductor that follows the jump. Gate 4 fails two `voxxa_eval` tests and the CI eval step exits 1 on those two cells. **QA position: do not merge Q6 until the user decides** (a one-time exception, 1,500 / 6,000, or keep `q6/base` out of `main`), and until the CI eval step and `cargo test` pass on that decision. Also for the user: the `total` row's blank and unblank cells ended Q6 500 ms looser than before it, because of the new prayer fixture.
- **Lesson for the gate:** a per-fixture latency threshold reads a recall gain as a regression when a fixture's old hits were few. Any later threshold rule should say how a row is judged when its recall rises.

## 2026-11-18 — Q6 close-out: QA position changed to "ready to merge" (`q6/base` @ 97cc21b)
- **The blocking item is closed by the user's decision** (2026-11-18): the jump row's cells are 1,500 / 6,000, and the `total` row's blank 7,500 and unblank 2,500 are accepted. The CI eval step and both `voxxa_eval` tests pass.
- **Final numbers** (replay; full mode with Whisper Tiny equal, on both 733c7e1 and the head): total 21/21 hits, precision and recall 1.00, 0 false and 0 double advances, median 2,310 ms, p95 4,870 ms, blank 7,280 ms, unblank 2,490 ms. No fixture worse than at 733c7e1 except the jump row's approved cells. Table: `reviews/2026-11-13-q6-eval-before-after.md` §7.
- **More scripted tests:** `tests/conductor_scripted.rs` (5, from the ponytail re-run: repeated chorus, bridge jump, lossy words, operator step, and a 27-step trace recorded at 733c7e1) and `tests/conductor_evidence.rs` now 25. The four scenarios fail on the 733c7e1 conductor, so they test the new behaviour; the traces pass there unchanged, so `MachineState`, blanking and `manual_step` are as before.
- **Verifiers:** after two more rounds with findings (c5ae273, d57f060), both verifiers passed at 97cc21b. Verifier A checked every goto against the audio segments, no goto during a prayer, and replay byte-identical across CRLF and LF checkouts. Verifier B ran 51 mutants; four non-blocking survivors are tickets Q6-13 and Q6-14.
- **QA position: ready to merge** once CI is green on all jobs. The latency limb of the budget is still missed (Q6-03), and all six fixtures are still synthetic speech (Q5-01).
- **Note for Q7:** `voxxa-eval --full` writes recognised words to stderr. Redirect it (`2>/dev/null`) so no recognised text reaches an agent's output.

## 2026-11-19 — Q7: close of Increment 1′ (`q7/10x`)
Report: `reviews/2026-11-19-qa-report.md`. Tickets: `reviews/2026-11-19-q7-tickets.md`.
- **Full fixture eval:**
  - On the Windows reference PC, Whisper Tiny at the head gives exactly the replay table on all six fixtures: 21/21 hits, 0 false, 0 double, median 2,310 ms, p95 4,870 ms, blank 7,280 ms, unblank 2,490 ms, exit 0.
  - On three OSes in CI, it runs as `.github/workflows/full-eval.yml`. That job is report-only (user decision), uses a SHA-256-pinned model, and has not run on GitHub yet; its first run is on the Q7 PR.
- **Replay determinism is a PR-gate test on three OSes:** `tests/replay_determinism.rs`.
  - Every committed log must replay to its own action lines byte for byte, and two replays must agree byte for byte.
  - Four logs held the 733c7e1 conductor's actions. They were re-recorded (20e3301). Their recogniser lines were identical (576/926/482/343 lines), and the table was unchanged, so `baseline.json` is unchanged.
  - Mutation: replay printing the wall time fails it on all seven logs.
- **Decision: the determinism contract is "a log's actions are today's conductor's".** A conductor change that moves actions must re-record the affected logs in the same PR, with the reason in the commit; the runbook says how. Since Q7, all six logs store their whole `SmartConfig`.
- **Gates at the head:** all pass, with 207 tests under `--features cli` (56 unit + 151 integration). Plain `cargo test` passes 147 and skips the four CLI test files (Q7-04).
- **QA position:** ready to merge once CI is green on all jobs, the new full-eval job included (it may warn, but must not fail). Increment 1′ is complete as a developer preview. It is not ready for churches: p95 is 4.87 s against a 2.5 s budget (#84), the fixtures are synthetic speech only (#73), and the founder checklist is open.
- **How to rerun:** `cargo test --features cli --test replay_determinism`; `voxxa-eval --full` with stderr filtered to `voxxa-eval:` lines (see the finish entry below); see `docs/runbooks/eval-regression.md`.

## 2026-11-19 — Q7 finish on `q7/base` (merge of `q7/10x`, grafts, review fixes)
Details: `reviews/2026-11-19-qa-report.md` section 9.
- **Decision: a plain `cargo test` fails the CLI tests, on purpose (closes Q7-04).** The `[[test]] required-features` blocks are gone. Each test file that runs `voxxad` or `voxxa-eval` checks `cfg!(feature = "cli")` and panics with "run: cargo test --features cli". Plain run: 197 passed, 10 failed with the hint; `--features cli` (CI): 207 passed.
- **Not grafted as written:** ponytail's `option_env!("CARGO_BIN_EXE_voxxad")` guard. Cargo 1.99.1 sets that variable even for a bin that `required-features` skips. So the guard never fires, and a stale binary can pass the tests (seen here: `replay_determinism` 2/2 on an old `voxxad.exe`).
- **One log list:** `tests/common/mod.rs` `committed_logs()` feeds both `replay_determinism` and `replay_no_sockets`.
- **The determinism rule is in `fixtures/README.md` now:** every committed log replays to its own action lines; an action-changing conductor PR re-records the affected logs with `voxxa-eval --full --record` and says why; all six logs store the whole `SmartConfig`, so a default change needs a re-record (#78).
- **Re-proved at the finish:** gates 1-7 and the CI eval step pass (table unchanged, exit 0); determinism passes, and a 1 ms change to one logged action fails it at that fixture only; the socket mutant fails the socket test (11 AFD events) and passes after the revert; the NSIS script names neither tool (control with `--features cli` names both).
- **QA position: ready to merge once the first CI run shows** the evidence listed in the QA report section 9: the Linux and Windows socket-test lines, the Linux mutant red then green, and full-eval green or warning on three OSes, with times and the Node 20 check. Increment 1′ stays a developer preview, not a church release.
- **How to rerun (replaces the line above):** `cargo test --features cli --test replay_determinism`; full mode with `2> >(grep '^voxxa-eval' >&2)` in bash, not `2>/dev/null`, which also hid voxxa-eval's own errors.

## 2026-11-19 — Q8: Simple mode and the first-run flow (`q8/10x`, ADR-017)
**Method (user decisions 2 and 3).**
- (a) The built GUI in headless Edge with a scripted backend: `npm run build && npm run test:gui:e2e -- <dir>`. Listen, the 20-second test and every audio path ran only here, with placeholder words.
- (b) The real app as a scratch build (`com.voxxa.qa10x`, CDP on port 9341), driven by `scripts/qa/simple-mode-real-app.mjs` with an allow-list of clicks: never Listen, the test, Next/Prev/Blank/Stage, key events, the keystroke presenter, the HTTP API or a model load. A ProPresenter mock (`scripts/qa/mock_pro7.py 1025`) stood in for the presentation app.
- (c) The pure light table in CI: `npm run test:gui`.

**Usability walk-through.** The research plan's usability test (`specs/2026-10-24-user-research-plan.md` § 2; objective O7: "go from download to green with the quick-start card and no call"; the § 4 reaction prompts), run as tasks. Screenshots: mock `01`-`21`, real `r01`-`r11`.

| # | Task | Mocked GUI | Real app (guarded) |
|---|---|---|---|
| U1 | First launch shows the set-up guide | pass (01) | pass (r01) |
| U2 | Choose the microphone | pass: list, choice saved, Settings shows it (20) | pass: 1 real device listed (names not recorded), Next with Default; no stream opened |
| U3 | Find the presentation app | pass both ways: none found says "arrow keys, keep your presentation app in front" (04); found, one click connects (05) | pass: auto-detect found the mock on 127.0.0.1:1025; one click connected; the presenter changed from keystroke to ProPresenter REST (r02, r03) |
| U4 | Get the voice model | pass: Tiny download with a progress bar, then "ready" (06) | partial: "Tiny (75MB) is on this computer." shown (r04); "Use it" not pressed (a failed load renames the user's model file, Q2-50) |
| U5 | Load this Sunday's songs | pass: the test step asks first and opens the existing file picker (07) | partial: the request is shown (r05); no songs loaded |
| U6 | 20-second test reaches green | pass: silence fails with "I couldn't hear anything…" (09); sound and words pass with "You're ready" (10); no heard text shown | not run (forbidden) |
| U7 | Start following, see song and slide | pass: Songs, then amber "Waiting for a song" (12), then green "Following <title>, slide 2 of 3" and "Song 2 of 3" (13) | not run (forbidden) |
| U8 | "What does amber mean?" | the sentence answers it: waiting for a song, talking not a song (14), or the screen is blank | grey sentence shown (r06) |
| U9 | "What would you do when it turns red?" | each red sentence names the action: check the cable, check the app is open (15, 16) | no red state reachable safely |
| U10 | Stop | pass: Off stops listening, grey (11) | not run (never started) |
| U11 | Find a setting | pass: Advanced, one click, every old panel (18-21) | pass (r08-r10); HTTP API left off |
| U12 | "No call" | Call for help says the bundle comes in the next update and to call the tech lead; no command runs (17) | same (r07) |
| U13 | Three controls only | pass: mode switch, Call for help, Advanced; Songs + Scripture disabled | pass (r06) |

**Verdict.** Every task completes on the mocked GUI. On the real app, every task that is safe without a microphone passes. Not proven: the device step on real audio, the 20-second test, Listen to green, Off (U6, U7, U10) and the model load (U4). They belong to the founder's run, which is not a merge gate (user decision 3): a founder checklist item and ticket Q8-01 below.

**Defect found:** the `hidden` attribute did not hide flex boxes, so the diagnostic modal and the welcome overlay covered the window at every start, and every presenter form showed at once. Fixed in Q8 (SDE record). The founder should still look through the old panels once.

**Tickets for the orchestrator (label `q8`):**
- Q8-01 (medium) The founder's usability run: the research plan's script on the founder's machine with a real microphone and presentation app (U2-U10 above); then five volunteers (O7).
- Q8-02 (low) Red "Lyrics don't match what I hear" is not mapped: `blank_hold` is amber because a prayer looks the same. Decide a time-based rule from pilot data.
- Q8-03 (low) Songs are loaded only in Advanced or the first-run test step; Simple mode has no song step for later Sundays. Read the presentation app's playlist (strategy: priority 1).
- Q8-04 (low) The browser test runs in CI on Windows only.
- Q8-05 (low) `main.js`'s own listening flag can drift when the HTTP API starts or stops listening. The Simple switch follows the backend, but its click goes through the old Listen button, which then needs two clicks (pre-existing).
- Q8-06 (low) The first-run model download checks no hash (same as Models, #9).

**Gates:** all pass. (1) `npm ci && npm run build`; (2) `cargo fmt --check`; (3) `cargo clippy --all-targets -- -D warnings`, with and without `--features cli`; (4) `cargo test --features cli` with `VOXXA_REQUIRE_SOCKET_TRACE=1`: 210 passed (56 unit + 154 integration), 1 ignored, 0 failed, unchanged from Q7; (5) `cargo-deny check licenses advisories bans`: ok; (6) `python scripts/loc_budget.py`: all OK; (7) the `dictat` grep prints nothing. The CI eval step: "OK: no metric is worse". `npm run test:gui`: 6/6. `npm run test:gui:e2e`: 77/77. Only binaries match the control-byte grep.

## 2026-11-19 — Q8 finish on `q8/base` (merge of `q8/10x`, review fixes, ponytail grafts; ADR-017 updated)
Commits after the merge (b4eacca), one each: 3ab4b6c the switch sends one toggle at a time (must-fix 1); 70e3519 row 5 carries the `presenter-error` reason (must-fix 2); 68df936 Space/Enter on Simple mode's and the guide's buttons no longer reach the Listen shortcut (both reviews); fa87345 the saved presenter is reconnected at start, never keystroke, never a form that needs a secret, and row 6 is red when the connected kind is not the one chosen (graft, should-fix 4); 91c3fc2 the status text is written only when it changes (graft); 9653f48 the 20-second test is green only on a `slide-advanced` inside the window, with "refused" and "not recognised" fails (graft); 42f7121 keystroke users are told to click into their app during the test (graft); 21b5b77 `still(0)` in the device step (nit 5). No graft was skipped.

**New checks.** `npm run test:gui`: 6/6 (`node:test` top-level tests; new cases inside them: row 5 with reason, `true` and blank payloads; row 6 for a kind other than the chosen one, and the matching kind; the `testVerdict` rows followed, refused and not recognised, a pass after one refusal, and order against "no words"). `npm run test:gui:e2e`: **91/91** (was 77): two same-tick clicks on Songs then Off end stopped with one `start_listening`; Off 150 ms after Songs ends stopped (the mock's `start_listening` now takes 300 ms); a real Space key (CDP `Input.dispatchKeyEvent`) on a focused `#fr-next` moves to step 2 and on `#s-help` shows the help message, neither calling `start_listening`; row 5 shows `dispatch.rs`'s focus message; a reload reconnects the saved ProPresenter form; an unchanged status gets no DOM write in 2.5 s; the keystroke sentence in the test step; the "Try again" test passes on a `slide-advanced` event. The switch, Space and text-write checks were run against the code before their fix and failed there (7, 6 and 1 failures).

**Usability walk-through, changed rows.** U3: a restart now keeps the presentation app chosen (real app, below). U6: green now needs a slide change the presenter took, with the sentence "Voxxa followed the song and changed the slide. You're ready." (mock 10). U9: the red row 5 names the presenter's reason (mock 15). Every other row as above.

**Real app, guarded (way b).** Scratch config outside git: identifier `com.voxxa.qafinish`, `additionalBrowserArgs` with `--remote-debugging-port=9343` on both windows; built with `npm run tauri build -- --no-bundle --config <scratch>`. Startup re-read before the launch: `run()` builds `AudioEngine::new()` (no stream; `audio.start()` is called only from `start_listening`, `commands/mod.rs:229`), the VAD, the keystroke controller (no I/O) and the tray; the page adds `get_status`, `get_presenter_info`, `list_audio_devices`, `select_audio_device` (stores a name) and, with a saved non-keystroke form, `connect_presenter`. Nothing opens an input stream. `scripts/qa/simple-mode-real-app.mjs` (now with `VOXXA_CDP_PORT`) with the ProPresenter mock on 127.0.0.1:1025: **27/27** (screenshots `r01`-`r11`). Then a real restart (stop by PID, start again): the backend started on keystroke and Simple mode reconnected the mock (`get_presenter_info` = `pro_presenter7_rest`, connected; one more `/v1/version` probe in the mock's log; not listening; screenshot `r12`). Never Listen, never the 20-second test, never the keystroke presenter chosen, no stage window, no HTTP API. App and mock stopped by PID; `%LOCALAPPDATA%\com.voxxa.qafinish` deleted.

**Gates** (Windows 11, rustc 1.99.1, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`): all pass. (1) `npm ci && npm run build`; (2) `cargo fmt --check`; (3) `cargo clippy --all-targets -- -D warnings`, with and without `--features cli`; (4) `cargo test --features cli`: 210 passed, 1 ignored, 0 failed (run without `VOXXA_REQUIRE_SOCKET_TRACE`); (5) `cargo-deny check licenses advisories bans`: ok; (6) `python scripts/loc_budget.py`: all OK, GUI 2,780 / 3,000, Simple mode **341 / 600**; (7) the `dictat` grep prints nothing. The CI eval step: 21/21 hits, "OK: no metric is worse". Only binaries match the control-byte grep. `src-tauri/` is unchanged.

**Tickets changed.** Q8-05 stands (the old Listen button can still drift with the HTTP API; the switch's `pending` then waits 3 polls). New, low: Q8-07 a refused start shows `Songs` for up to 3 s before the switch falls back to `Off`; Q8-08 a church on ProPresenter's WebSocket API or on OpenLP with a login sees row 6 red after each start until it reconnects in Advanced (passwords are never saved); Q8-09 the keystroke driver's profile chosen in Settings is not restored at start (pre-existing; the reconnect never touches keystroke).

## 2026-11-19 — Q8 verifier findings closed on `q8/base`
Three findings from the round-1 verifiers, one commit each, each with a check that fails without it.
- ef84473 (verifier A) Row 9 after a webview reload: the page loses its song list, the backend keeps following, and the light read "Following <title>, slide <global index + 1> of 0." Row 9 now needs a position (`slides` > 0) and `songPosition`'s fallback carries no slide number, so the light says "Following the song." (ADR-017 row 9) and the song line keeps the title. `simple_logic.test.mjs` passes the fallback through `statusLight`; e2e step 8 reloads mid-song with the mock's setlist set (screenshot 22). Under the old line 22 the e2e check fails with "slide 0 of 0" and the unit test fails.
- 3f75c09 (verifier B) A panel leaked into the default view passed. `onlySimple()` in e2e (first view, after a reload, following a song, back from Advanced): no visible control outside `#simple`, nothing else on screen (toasts allowed). Mutants now caught by e2e: tab bar above `#app`, `#privacy-card` above `#app`, tab bar below `#simple`, `#section-settings` below `#simple` and unhidden.
- b191945 (verifier B) A hidden Skip passed because `element.click()` clicks hidden elements. e2e's `click()` and `clickButton()` throw on an element that fails `checkVisibility()`; Skip is checked visible on all four steps. Mutant `firstrun_skip_hidden` now fails ("Skip is visible on step 1", then "not visible, a user could not click it: #fr-skip").

**Checks.** `npm run test:gui`: 6/6 (new assertions inside the existing tests). `npm run test:gui:e2e`: **102/102** (was 91). Real app, guarded (`com.voxxa.qafinish`, CDP 9343, ProPresenter mock on 127.0.0.1:1025, scratch config outside git, `--no-bundle`; startup re-read: `audio.start()` only from `start_listening`, `commands/mod.rs:229`, and `src-tauri/`, `main.js`, `index.html` unchanged since 9e96282): `simple-mode-real-app.mjs` 27/27, plus a read-only probe of the same "only Simple mode" check: no leaks, first run closed (screenshot r13). Never Listen, never the 20-second test, never the keystroke presenter chosen, no stage window, no HTTP API; app and mock stopped by PID, `%LOCALAPPDATA%\com.voxxa.qafinish` deleted.

**Gates** (Windows 11, rustc 1.99.1, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`): all pass. (1) `npm ci && npm run build`; (2) `cargo fmt --check`; (3) `cargo clippy --all-targets -- -D warnings`, with and without `--features cli`; (4) `cargo test --features cli`: 210 passed, 1 ignored, 0 failed (without `VOXXA_REQUIRE_SOCKET_TRACE`); (5) `cargo-deny check licenses advisories bans`: ok; (6) `python scripts/loc_budget.py`: all OK, GUI 2,780 / 3,000, Simple mode 341 / 600 (unchanged; the fix is two edited lines); (7) the `dictat` grep prints nothing. CI eval step: 21/21, "OK: no metric is worse". Only binaries match the control-byte grep.

## 2026-11-19 — Q8 verifier round 2 closed on `q8/base`
Three findings, one commit each, each with a check that fails without it.
- bb46628 (fix) The 20-second test decided "started" from one `get_status` 1 s after the Listen click, so a start slower than that read "Listening didn't start" and was never stopped (mic open after the guide closed; "Try again" then ran with `wasRunning` true and never stopped either). `run()` (`src/simple/firstrun.js:173-218`) now waits until the click settles (the Listen button turns `active`, or `main.js` shows the refusal as an error toast; up to 15 s), stops whatever it started, waits for a start still in flight (up to 15 s more) so it is stopped too, and shows "Try again" only once the Listen button is off. e2e: a start refused after 1.6 s says "didn't start" with nothing listening; a 1.6 s start runs the full test and leaves nothing listening 2.5 s after the verdict. Under the old `run()` the second case fails ("Listening didn't start", `__mock.st.running` true) and the rest of the run cascades.
- 9ef8937 (test) Mutant css-amber-red-swap survived because `light()` checked only the class. It now also requires the computed background of `#s-light`: grey `rgb(107, 114, 128)`, amber `rgb(245, 158, 11)`, green and red the resolved `--success` and `--danger`, four distinct. The mutant now fails rows 10, 7, 8, 5 and 6.
- 808f14b (test) Mutants advanced-offscreen (`position: fixed; top: -100px`) and advanced-transparent (`opacity: 0`) survived the plain `checkVisibility()`. `seen()` adds `opacityProperty`/`visibilityProperty` and requires the box inside the window; `click()`, `clickButton()` and the three-controls check use it. `click()` first scrolls a panel the user can scroll (`overflow` auto or scroll), so `#diag-btn` below the fold of Settings still counts; a fixed or `body`-clipped element does not move. Both mutants now fail "default view shows exactly three controls" and the click on `#s-advanced`.

**Checks.** `npm run test:gui`: 6/6. `npm run test:gui:e2e`: **106/106** (was 102; screenshots 01-22 re-taken). Real app, guarded (scratch config outside git, `com.voxxa.qafinish`, CDP 9343, `npm run tauri build -- --no-bundle --config <scratch>`, ProPresenter mock on 127.0.0.1:1025; startup re-read: `src-tauri/`, `main.js`, `index.html`, `stage.html` unchanged since 9e96282, `audio.start()` only from `start_listening`, `commands/mod.rs:229`): `simple-mode-real-app.mjs` **27/27** (r01-r11), plus a read-only probe of the new checks: three controls on screen by `seen()`, light grey `rgb(107, 114, 128)`, not listening (r13). Never Listen, never the 20-second test, never the keystroke presenter chosen, no stage window, no HTTP API. App and mock stopped by PID; `%LOCALAPPDATA%\com.voxxa.qafinish` deleted. The tauri build rewrote `src-tauri/Cargo.toml` and two `gen/schemas` files with LF endings only; restored with `git checkout`.

**Gates** (Windows 11, rustc 1.99.1, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`): all pass. (1) `npm ci && npm run build`; (2) `cargo fmt --check`; (3) `cargo clippy --all-targets -- -D warnings`, with and without `--features cli`; (4) `cargo test --features cli`: 210 passed, 1 ignored, 0 failed (without `VOXXA_REQUIRE_SOCKET_TRACE`); (5) `cargo-deny check licenses advisories bans`: ok; (6) `python scripts/loc_budget.py`: all OK, GUI 2,780 / 3,000, Simple mode **352 / 600**; (7) the `dictat` grep prints nothing. CI eval step: 21/21, "OK: no metric is worse". Only binaries match the control-byte grep.

## 2026-11-19 — Q8 final (`q8/base` @ ee431ce): verifier round 3, not ready to merge
**QA position: not ready to merge.** In verifier round 3 at ee431ce, verifier B passed and **verifier A failed**. The set-up guide stops main.js's shortcut keys only when the focus is inside the guide. When the focus is on the page body (when the guide opens on a fresh profile, and during the 20-second test after its Start button is removed), Space starts or stops listening and `s` opens the stage window behind the guide (`src/simple/firstrun.js:31`; `src/main.js:1563`). This is ticket **Q8-10** (medium). **The PR must not be merged until Q8-10 is fixed with e2e checks that press keys with the focus on `document.body`, each check fails on ee431ce, and a verifier confirms the fix.** Everything else in the exit criteria is met, apart from the founder's run, which is not a merge gate (user decision 3). Full record: `reviews/2026-11-19-ponytail-q8.md` §§ 6-8; tickets: `reviews/2026-11-19-q8-tickets.md`.

**What verifier A checked at ee431ce (round 3).**
- Gates 1-7, with `cargo test --features cli` run with `VOXXA_REQUIRE_SOCKET_TRACE=1`: 210 passed, 1 ignored. The CI eval step: 21/21. `test:gui` 6/6. e2e 106/106.
- Its own mocked probe: 53/53, plus 7 key-press notes. Every ADR-017 row was checked with its class, computed colour and exact sentence. Every Advanced panel works against the mock.
- The guarded real app (`com.voxxa.qaverifya`, CDP 9344): `simple-mode-real-app.mjs` 27/27 and a read-only probe 30/30. The ProPresenter mock's log holds only `/v1/version`. The app never listened, and Windows' microphone-usage registry has no Voxxa entry afterwards. App and mock were stopped by PID, and the scratch `%LOCALAPPDATA%` folder was deleted.

**What verifier B checked (passed).**
- `src-tauri/` has no diff against f8500e3. No panel was deleted: every old element id is still there except the five welcome-overlay ids.
- The budget has one new row (Simple mode 352 / 600), and the GUI row is 2,780 / 3,000. There is no runtime dependency, `dist/` holds no mock, and no scratch config is committed.
- 26 of 28 mutants were killed. The two survivors are minor: Q8-11 (M6b) and Q8-12 (M3c).

**Usability walk-through, final** (research plan § 2 usability test and objective O7, with the § 4 reaction prompts; this replaces the tables above):

| Step | Task | Mocked GUI | Real app (guarded) |
|---|---|---|---|
| U1 | First launch shows the set-up guide | pass | pass |
| U2 | Choose the microphone | pass (choice saved, re-applied at start, shown in Settings) | pass (enumeration only; names not recorded) |
| U3 | Find the presentation app | pass (found: one click connects; none found: "arrow keys" sentence) | pass (the mock found and connected; reconnected after a real restart, r12) |
| U4 | Get the voice model | pass (Tiny download with progress) | partial: state shown, "Use it" not pressed (Q2-50) |
| U5 | Load this Sunday's songs | pass (the test step asks and opens the file picker) | partial: request shown, no songs loaded |
| U6 | 20-second test reaches green | pass by clicks (green only on a slide change the presenter took; slow and refused starts handled); **fails with the keyboard** (Q8-10) | not run (forbidden) |
| U7 | Start following, see song and slide | pass (amber "Listening…", then green "Following <title>, slide n of m") | not run (forbidden) |
| U8 | "What does amber mean?" | the sentence answers it | grey sentence shown |
| U9 | "What would you do when it turns red?" | each red sentence names an action; row 5 gives the presenter's reason | no red state reachable safely |
| U10 | Stop | pass (Off stops listening, grey) | not run (never started) |
| U11 | Find a setting | pass (Advanced, one click) | pass (HTTP API left off) |
| U12 | "No call" | placeholder message, no command | placeholder message |
| U13 | Three controls only | pass (by `seen()`: on screen, opaque, visible) | pass |

**Verdict:** the script passes on the mocked GUI by mouse. U6 fails by keyboard until Q8-10 is fixed. On the real app, every step that is safe without a microphone passes. The founder's run (Q8-01: U2-U10 with a real microphone and presentation app, plus a look through the old panels) is a founder checklist item, not a merge gate.

**Tickets:** 16 open (2 medium, 14 low), `reviews/2026-11-19-q8-tickets.md`. The six listed in the Q8 section above are Q8-01 to Q8-06 there, and the three from the finish are Q8-07 to Q8-09. New: Q8-10 (the merge blocker), Q8-11 and Q8-12 from verifier B, and Q8-13 to Q8-16 from the comparator and the lane reports. Q8 closes no earlier issue outright; #7 is fixed in part (fa87345).

**Q8-10 closed (2026-11-19, orchestrator).** Q8-10 was fixed by the orchestrator in 88aa63b: a capture-phase `keydown` listener on `window` blocks every key while the guide is shown. Four new e2e checks press Space and `s` with the focus on the page body, on step 1 and during the 20-second test. All four fail on the old code (41 passed, 6 failed) and pass with the fix. An independent verifier confirmed it at 88aa63b: 13 shortcut keys were blocked with the focus on the body, the buttons and the select, and the guide's own keyboard controls still work. The old-code mutant and the bubble-phase mutant both fail. The verifier's one survivor, keys blocked even after the guide closes, is killed by fce3e58 ("s reaches main.js again" after Skip; 117 e2e checks). QA position: ready to merge once CI is green. U6 (the 20-second test) now also passes by keyboard.

## 2026-11-19 — Q9 (10x lane, `q9/10x`): Call for help, runbook links, the exit demo
**Method:** as in Q8, with both ways of GUI testing.

**(a) Mocked browser.** `tests/gui/e2e.mjs` (158 checks; Q8: 117) and `tests/gui/mock-tauri.js`. The mock gained the four Q9 commands, with configurable preview and save delays and a refused save. It writes and opens nothing; it records the calls.

**(b) The real app, guarded.**
- **Build:** a scratch build with identifier `com.voxxa.qa9x` and CDP on port 9351, from a config outside git, built with `npm run tauri build -- --no-bundle --config`.
- **Run:** started with `VOXXA_HELP_DIR=<scratch>`, and a placeholder `voxxad` session log in `<scratch>/sessions`. Driven by `scripts/qa/call-for-help-real-app.mjs`.
- **Startup check, before the first launch:** `audio.start()` is called only from `start_listening` (`src-tauri/src/commands/mod.rs:229`). `select_audio_device` only stores a name, and the preview's report only lists devices.
- **Never done in the real app:** Listen, the 20-second test, the keystroke presenter, the stage window, the HTTP API, a model button, Save (which would call `open_help_email`) or a real runbook link.
- **Cleanup:** the app was stopped by PID (8304). `%LOCALAPPDATA%\com.voxxa.qa9x` and the scratch bundles were deleted afterwards. No `voxxa-help-*.zip` appeared on the real Desktop. `src-tauri/Cargo.toml` and `gen/schemas` were restored after each build (#91).

**Rust tests (`src-tauri/tests/help_bundle.rs`, 8 tests, on all three OSes in CI):**
- **#102:** fails on the old `Heard: {text}` line.
- **Redaction:** found a real gap, `passphrase`, which was fixed before the commit.
- **The words window:** newest log by name, `-10` after `-2`, the 120 s cut, `window` lines left out, no log, and a log with no words.
- **The preview writes nothing.**
- **The zip:** with and without the words file (absent, not empty); never overwrites; a failed write leaves no file.
- **The mailto:** no recipient; only encoded characters; names the file and its path; the folder is the second target.
- **Links resolve:** the backend's three names and `logic.js`'s `RUNBOOKS` are files in `docs/runbooks/`, and every relative link in the four new docs exists.

**Logic test (`test:gui`, 7 tests):**
- the runbook column in the row table;
- every red row links a runbook;
- each runbook file exists.

**E2E Call for help (mocked):**
- Space on the button opens the review and starts nothing.
- Save waits for the files.
- `#simple` is inert, and 8 Tab presses never reach it.
- Every file is listed with its size.
- The words are shown, with the box on by default and the agreed label.
- The other files are one click away.
- `localStorage` reaches the preview.
- Nothing is written before Save.
- With the dialog open, Space and `s` on the page body do nothing.
- Cancel and Escape write nothing.
- Unchecked, the zip has no words file. A slow save pressed twice is sent once.
- After the write, `open_help_email` is called once, and the path and the next steps are shown.
- Checked, the zip has all three files.
- A refused save shows its reason, Save works again, and no e-mail is opened.
- With no log, there are two files, no box, and a sentence saying so.

**E2E runbook links:** rows 1, 3, 5 and 6 show "What to do" and call `open_runbook` with the right name; rows 4, 7 and 9 show no link.

**Mutation checks:**

| Mutant | Result |
|---|---|
| `inert` removed | 2 e2e checks fail (inert; Tab reached `#simple` after 1 press) |
| The old `Heard:` line | `no_recognised_text_reaches_the_diagnostics_buffer` fails |

**Usability script, only the Call-for-help step (user decision 4):**

| # | Task | Mocked GUI | Real app (guarded) |
|---|---|---|---|
| U12 | "No call": Call for help | pass: review → Save → path shown and the e-mail draft and folder opened once (screenshots 18-21) | pass up to the review screen (02, 03); the bundle was written through the real backend into the scratch folder; Save and the e-mail step were not pressed (rule) |
| U9 (part) | "What would you do when it turns red?" | each red sentence now has "What to do", which opens the matching runbook (15, 16) | no red state reachable safely |

**Exit demo, the real backend in the guarded app, placeholder words:**
- The review screen listed `diagnostic-report.json (0.7 KB)`, `operator-settings.json (0.4 KB)` and `words-last-2-minutes.txt (0.2 KB)`.
- Box checked, `voxxa-help-20261119-212707.zip` (1,143 bytes) holds:
  - report, 713 bytes;
  - settings, 370 bytes;
  - words, 168 bytes. Only the two `hypothesis` lines within 120 s of the log's end (130.0 s and 170.0 s) are in it. The earlier line and the `window` line are not.
- Box unchecked, `voxxa-help-20261119-212709.zip` (889 bytes) has the report and the settings only.
- In both zips:
  - the presenter password, `voxxa.pcoSecret` and the HTTP API `token` are `[redacted]`;
  - `recentSetlists` is left out;
  - the report's `recent_log` has no `Heard:` line.
- A second write without a new review was refused. `open_runbook("../../evil")` was refused.

**Not tested:** the real `open` of a mail program and Explorer (never triggered, by rule). Only the URL and the folder it would open are tested, in Rust. CI has not run Q9 yet.

## 2026-11-19 — Q9 finish on `q9/base`: exit demo re-taken
**(a) Mocked browser.**
- `npm run test:gui:e2e` passed 160/160, with screenshots 01-26.
- New since the 10x lane: when the e-mail step fails, the message says the folder is open. When the error starts with `folder: `, it says the folder did not open.
- `test:gui` passed 7/7.

**(b) The real app, guarded.**
- **Build:** a scratch build with identifier `com.voxxa.qa9finish` and CDP on port 9353, from a config outside git, built with `npm run tauri build -- --no-bundle --config`.
- **Startup check, before the first launch:** the input stream opens only in `audio.start()`. Its only caller is `start_listening` (`src-tauri/src/commands/mod.rs:229`), which runs on Listen (`src/main.js:700`), the tray toggle or the HTTP API. None of these was used.
- **Run:** started with `VOXXA_HELP_DIR=<scratch>` and a placeholder session log in `<scratch>/sessions`. Driven by `scripts/qa/call-for-help-real-app.mjs`: 10/10 passed.
- **The review screen listed:** `diagnostic-report.json (0.7 KB)`, `operator-settings.json (0.4 KB)` and `words-last-2-minutes.txt (0.1 KB)`, with the box on (screenshot `02-real-review`).
- **Box checked:** `voxxa-help-20261119-221649.zip` (1,125 bytes, deflate) holds three files: the report (713 bytes), the settings (370 bytes) and the words (142 bytes). The words file has only the lines at 130.0 s and 170.0 s. The earlier line and the `window` line are not in it.
- **Box unchecked:** `voxxa-help-20261119-221650.zip` (886 bytes) holds the report and the settings only.
- **In both zips:**
  - the 3 placeholder secrets are `[redacted]`;
  - the setlists are left out;
  - there is no `Heard:` line.
- **Refusals:** a second write without a new review, and `open_runbook("../../evil")`.
- **Never done:** Save, the e-mail step, the folder step, Listen, the 20-second test, a presenter, the stage window and the HTTP API.
- **Cleanup:**
  - The app was stopped by PID (11816).
  - `%LOCALAPPDATA%\com.voxxa.qa9finish` and both scratch zips were deleted.
  - The real Desktop had no `voxxa-help-*.zip` before or after.
  - `src-tauri/Cargo.toml` (line endings only) was restored after the build.

**Not tested:** the real `open` of a mail program and Explorer, by rule. CI has not run the finished `q9/base` yet.

## 2026-11-19 — Q9 final (`q9/base` @ 89f4ccb): verifier round 3, both passed
**QA position: ready to merge once CI is green.** Both exit criteria are met. **Bundle produced:** the real backend, in the guarded real app, wrote the zip into a scratch folder with the box checked (three files) and unchecked (two files, the words file absent), with every placeholder secret redacted and no heard text in the report. **Links resolve:** `every_runbook_link_resolves` (Rust) and "each runbook link resolves to a file in docs/runbooks" (Node) check the three runbooks, the four docs' relative links and, through `runbook_url`, the exact GitHub URL. Full record: `reviews/2026-11-19-ponytail-q9.md` §§ 6-7; tickets: `reviews/2026-11-19-q9-tickets.md`.

**Verifier rounds.**
- **Round 1 (8ade143): did not pass.** Five findings: redaction missed names with `key` in the middle and Planning Center's application and client IDs (3e3efd7); survivors M2b and M5b, because the Rust tests called only the pure helpers (5ba1c00, new `tests/help_commands.rs` running the real preview and Save steps); survivor M5c (708fa62); the quick-start printed on two pages (84ca89c, now 41 lines and kept to one page by a test).
- **Round 2 (c0fae68): did not pass.** The quick-start sent the volunteer to a releases page with no release (82ff710, with a test).
- **Round 3 (89f4ccb): both passed.**
  - **Verifier A** (exit criteria, privacy, real app): every gate, `cargo test --features cli` with `VOXXA_REQUIRE_SOCKET_TRACE=1` 221 passed; e2e 160/160; its own mocked harness 21/21, with a layer that really writes the zip; a scratch Rust crate 30/30 over 7 runs (18 placeholder secrets, the 129,999 / 130,000 ms cut, the newer `-2` log, both zips, a second Save refused, `runbook_url`). Every label and message in the quick-start and the runbooks matched the code. Guarded real app `com.voxxa.qa9va` (CDP 9354, PID 13408): 14/14, both zips in the scratch folder, Save never pressed.
  - **Verifier B** (scope, network, privacy, mutants): every gate; no manifest, lock file, capability, config, budget script or workflow changed; no network code; `dist/` holds no mock. 30 mutants, 29 killed. The survivor, a Debug-level heard-text line (M1c), reaches the buffer only under `RUST_LOG=debug` (Q9-11).

**Where each check ran.**
- **Mocked browser:** every Call for help path, including Save, the e-mail and folder step, both failure messages, both box states, no log, Cancel, Escape, the key block, `inert`, and every runbook link click. Listen, the 20-second test and the audio paths ran only here.
- **Rust tests with temp folders:** #102, redaction, the words window, the zip with and without the words file, no overwrite, a failed write, the preview and Save commands for real (`VOXXA_HELP_DIR`), the `mailto:` URL, `runbook_url`, links resolve, and the quick-start's length and install step.
- **Guarded real app** (four scratch identifiers across the run: `qa9x`, `qa9p`, `qa9finish`, `qa9va`): Simple mode, Call for help up to the review screen, and the bundle written through the real `write_help_bundle` into a scratch folder. Never Listen, the 20-second test, a presenter, the stage window, the HTTP API, a model button, Save, a runbook link or the e-mail and folder step. Each app was stopped by PID and its `%LOCALAPPDATA%` folder deleted. No `voxxa-help-*.zip` appeared on the real Desktop.

**Usability script, Call-for-help step only (user decision 4):** U12 passes in the mock end to end, and in the real app up to the review screen and the backend write. The "What to do" part of U9 passes in the mock. The founder's run should add both (Q9-07, Q9-12).

**Not tested:** the real launch of a mail program and Explorer (by rule; Q9-12); CI has not run Q9 yet; the browser test still runs only on Windows (Q8-04).

**Tickets:** 16 open (1 medium, 15 low). The test and tooling ones: Q9-07, Q9-11, Q9-12, Q9-15.

## 2026-11-20 — Q9W (10x lane, `q9w/10x`): exit demo
ADR-019 and the Q9W exit list. Placeholder titles only ("Song A", "Bravo Hymn"); no recognised words anywhere.

**Unit tests (Rust, fake presenters and pure helpers; no test creates enigo or presses a key):**
- Discovery by process with a fake process list: `src-tauri/tests/worshiptools.rs:108` (hit with kind, profile, source, empty host and port 0, and the JSON the GUI reads; misses on an empty list and on look-alikes). Name matching: `presenters/keystroke.rs` test `presenter_is_known_by_its_process_name_or_path`.
- The foreground guard: `keystroke.rs` test `worshiptools_keys_go_only_to_presenter_in_front` (`keys_allowed`; unreadable front window refused; other profiles unaffected; `FRONT_MSG` word for word).
- No step across songs: `worshiptools.rs:148` (inside a song: Rights; song change: no key, the ask, first slide recorded; a mid-song landing; a chip back to an earlier song); `:179` raw Next/Prev unchanged; `:193` other profiles still step across.
- `can_blank` false with no red error: `worshiptools.rs:203` (conductor blank skipped, operator blank "not supported", no key) and `:224` (through `gui_sink`: a prayer emits no `presenter-error`; the song change emits only the ask).
- The exact key map: `keystroke.rs` tests `the_worshiptools_key_map_is_right_left_and_no_blank` (never F10/F11/F12/Up/Down/numpad +/-/".") and `other_profiles_keep_their_keys`; `can_blank_and_the_song_end_stop_come_from_the_profile`.

**GUI, mocked backend:** `tests/gui/simple_logic.test.mjs:143,160` (both amber sentences word for word, look-alikes stay red, the can't-clear sentences); `tests/gui/e2e.mjs:529-579`, section 9 (step 2 names WorshipTools Presenter and connects with its profile, the pick next to another app, amber guard and song-change ask on the light, info toasts, the can't-clear row, the restart reconnect, and no reconnect for a universal form). Results: `test:gui` 9/9, e2e 176/176.

**GUI, the real app (guarded scratch build):** identifier `com.voxxa.qa9wx` (inlined in the binary; `com.voxxa.app` absent), CDP 9361, built with `npm run tauri build -- --no-bundle --config <scratch>`, never committed. Startup opens no audio input (checked in code first). With WorshipTools Presenter running on LHMEZPC01, step 2 ("Find your presentation app") showed "Found WorshipTools Presenter. It has no remote control, so Voxxa presses its keys for you. Keep WorshipTools Presenter in front during the service." and saved `{"kind":"keystroke","keystroke_profile":"worship_tools_presenter"}`; `get_presenter_info` then reported `can_blank: false`. After the app was stopped by PID and started again, `can_blank` was false at once (the profile was reconnected). Only "Next" on step 1, "Skip setup", "Advanced" and "Set-up guide" were clicked; Listen, the test, Next/Previous/Blank, the HTTP API and the stage window were never touched; Presenter's process was never touched. Both PIDs stopped; `%LOCALAPPDATA%\com.voxxa.qa9wx` deleted. (The first CDP pass read step 1 before step 2 rendered and skipped the guide; the second pass reopened the guide and is the one recorded.)

**Not tested here:** a real key reaching Presenter, the guard against a real foreground switch, Presenter as administrator, and the F10 unblank; these are founder checklist M15 and M16 (in `handoff.md`). CI has not run Q9W yet.

## 2026-11-20 — Q9W base (`q9w/base`): exit demo re-taken after the merge, fixes and grafts
**Gates** (Windows, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`). npm ci and the build pass. fmt passes. clippy `-D warnings` passes with and without `--features cli`. `cargo test --features cli`: 235 passed, 0 failed, 1 ignored (2 tests are new: `tests/dispatch.rs` 13, `tests/worshiptools.rs` 8). cargo-deny: advisories, bans and licences pass. The budget passes: everything else 2316 / 2317, discovery 210 / 250, GUI 2784 / 3000, Simple mode 450 / 600. The `dictat` grep is empty. The CI eval step scores 21/21: "OK: no metric is worse". `test:gui`: 9/9. e2e: 185/185 (9 more checks than the lane).

**GUI, mocked backend** (e2e section 9). After the guard's sentence and after the song-change ask, there is no `.toast-error`, and a delivered slide turns the light green. The ask arrives as dispatch now sends it: `slide-advanced` for the new song's first slide, then the ask. The light shows the ask, and the song line shows the new song. In Advanced, the song chip's ask is a bare info toast, and the strip's active chip moves to the new song. A refused Next shows the guard's sentence as info, and no toast says "failed". Screenshots: `31-advanced-worshiptools-asks-as-info` and 27-30.

**GUI, the real app (guarded scratch build).** Identifier `com.voxxa.qa9wf`, inlined in the binary as two immediates; neither `com.voxxa.app` nor `xa.app` is in it. CDP on 9363. Built with `npm run tauri build -- --no-bundle --config <scratch>` and never committed. Startup opens no audio input: `lib.rs:73` builds `AudioEngine::new()` only, `select_audio_device` stores a name, and capture opens only in `start_listening_with_state` (`commands/mod.rs:229`). WorshipTools Presenter was running (8 `Presenter` processes, untouched).
- Run 1 (fresh profile): step 1 Next led to step 2. Step 2 said "Found WorshipTools Presenter. It has no remote control, so Voxxa presses its keys for you. Keep WorshipTools Presenter in front during the service." It saved `{"kind":"keystroke","keystroke_profile":"worship_tools_presenter"}`, and `get_presenter_info` changed from `can_blank: true` to `false`. Skip setup was pressed.
- Run 2 (restart): the first run stayed closed, and `can_blank` was false from the start (the profile was reconnected).
- Only Next on step 1, Skip setup and read-only invokes were used. Listen, the 20-second test, Next/Previous/Blank, the HTTP API and the stage window were never touched. Both PIDs (9912, 14300) were stopped. `%LOCALAPPDATA%\com.voxxa.qa9wf` was deleted. The installed Voxxa that was already running (not started here) was left alone.

**Not tested here:** the same as the lane (M15, M16). Also untested: what Left does on Presenter's first slide (added to M16). CI has not run `q9w/base` yet.

## 2026-11-20 — Q9W base (`q9w/base`): exit demo re-taken after the verifier fixes (4fb1346)
**Gates** (Windows, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`). npm ci and the build pass. fmt passes. clippy `-D warnings` passes with and without `--features cli`. `cargo test --features cli`: 236 passed, 0 failed, 1 ignored (`tests/worshiptools.rs` 9; the keystroke unit tests are 6, and the call-site test runs on Windows only). cargo-deny: advisories, bans and licences pass. The budget passes: everything else 2315 / 2317, discovery 217 / 250, presenters 1374 / 2000, keystroke.rs 396 / 400, GUI 2784 / 3000, Simple mode 450 / 600. The `dictat` grep is empty. The CI eval step: "OK: no metric is worse". `test:gui`: 9/9. e2e: 185/185. No GUI file changed.

**Mutants re-run** (each must now fail a test): the guard call deleted, `cfg!(windows)` flipped, the guard result ignored, `ends_with("presenter.exe")`, the process hit dropped from the merge, and `tell_gui` reduced to `ok` or comparing the whole `Sent`. All six fail. Every keystroke test driver records keys, so none could press one.

**GUI, the real app (guarded scratch build).** Identifier `com.voxxa.qa9wf`. Neither `com.voxxa.app` nor `xa.app` is in the binary. CDP on 9363. Built with `npm run tauri build -- --no-bundle --config <scratch>`, never committed. Startup still opens no audio input: `lib.rs:73` builds `AudioEngine::new()` only, and capture opens only in `start_listening_with_state` (`commands/mod.rs:229`). WorshipTools Presenter was running (8 `Presenter` processes, untouched).
- Run 1 (fresh profile): step 2 said "Found WorshipTools Presenter. It has no remote control, so Voxxa presses its keys for you. Keep WorshipTools Presenter in front during the service." It saved `{"kind":"keystroke","keystroke_profile":"worship_tools_presenter"}`, and `can_blank` changed from true to false. The log shows `profile=WorshipToolsPresenter`. Skip setup was pressed.
- Run 2 (restart): the first run stayed closed, and `can_blank` was false from the start (the profile was reconnected).
- Only Next on step 1, Skip setup and read-only invokes were used. Listen, the 20-second test, Next/Previous/Blank, the HTTP API and the stage window were never touched. Both PIDs (7232, 12656) were stopped. `%LOCALAPPDATA%\com.voxxa.qa9wf` was deleted. The installed Voxxa that was already running (PID 10228, not started here) was left alone.

**Not tested here:** the same as before (M15, M16, and Left on Presenter's first slide). CI has not run `q9w/base` yet.

## 2026-11-20 — Q9W base (`q9w/base`): exit demo re-taken after verifier round 2 (7a8a457)
**Gates** (Windows, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`). npm ci and the build pass. fmt passes. clippy `-D warnings` passes with and without `--features cli`. `cargo test --features cli`: 237 passed, 0 failed, 1 ignored (`tests/worshiptools.rs` now has 10 tests). cargo-deny: advisories, bans and licences pass. The budget passes: discovery 223 / 250; the other rows are unchanged (everything else 2315 / 2317, presenters 1374 / 2000, keystroke.rs 396 / 400, GUI 2784 / 3000, Simple mode 450 / 600). The `dictat` grep is empty. The CI eval step: 21/21, "OK: no metric is worse". `test:gui`: 9/9. e2e: 188/188 (3 new checks). The control-byte grep matches nothing.

**Mutants re-run:** `gui-advanced-profile-not-set` fails 2 e2e checks (186 passed, 2 failed). `disc-not-wired` fails `discovery_runs_the_process_strategy`.

**GUI, the real app (guarded scratch build).** Identifier `com.voxxa.qa9wf`; `com.voxxa.app` and `xa.app` are not in the binary. CDP on 9363. Built with `npm run tauri build -- --no-bundle --config <scratch>`, never committed. The build left line-ending-only changes in `src-tauri/Cargo.toml` and `src-tauri/gen/schemas/*.json`, which were restored with `git checkout`. Startup opens no audio input: `lib.rs:73` builds `AudioEngine::new()` only (`audio/mod.rs:23`), and capture opens only in `start_listening_with_state` (`commands/mod.rs:229`). Neither file changed since 006372c. WorshipTools Presenter was running (8 `Presenter` processes, untouched, still 8 afterwards).
- Run 1 (fresh profile): step 2 said "Found WorshipTools Presenter. It has no remote control, so Voxxa presses its keys for you. Keep WorshipTools Presenter in front during the service." It saved `{"kind":"keystroke","keystroke_profile":"worship_tools_presenter"}`, and `can_blank` changed from true to false (log: `profile=WorshipToolsPresenter`). Skip setup was pressed.
- Run 2 (restart): the first run stayed closed, and `can_blank` was false from the start (the log shows the profile reconnected). Then Advanced → Settings. Connect with keystroke and universal gave `can_blank` true. The selects were set to ProPresenter and universal, and Auto-detect was run. It listed one row, "WorshipTools Presenter" with meta "process" (no host:port). Clicking the row set the selects to keystroke and `worship_tools_presenter`. Connect then gave `can_blank` false, and the log shows `profile=WorshipToolsPresenter`. This is the live proof that `discover_all` passes the real process list.
- Used: Next on step 1, Skip setup, the Advanced and Settings tabs, the two selects, Auto-detect, the discovered row, Connect (it only sets the driver's profile; listening was off and nothing was dispatched), and read-only invokes. Never used: Listen, the 20-second test, Next/Previous/Blank, the HTTP API or the stage window. Both PIDs (14924, 13732) were stopped. `%LOCALAPPDATA%\com.voxxa.qa9wf` was deleted. The installed Voxxa (PID 10228, not started here) was left alone.

**Not tested here:** M15, M16, and Left on Presenter's first slide. CI has not run `q9w/base` yet.

## 2026-11-20 — Q9W final (`q9w/base` @ b0de71b): verifier round 3, both passed
**QA position: ready to merge once CI is green.** Every exit criterion is met:
- **Unit tests** (Rust, fake presenters, fake process lists, a recording sender; no test can reach enigo): discovery by process (`tests/worshiptools.rs:121,164,210`), the foreground guard (`presenters/keystroke.rs:397,422`), no step across songs (`tests/worshiptools.rs:244,281,330,344`), `can_blank` false with no red error at a blank (`:354,375`; ProPresenter WS `tests/dispatch.rs:376`), and the exact key map (`keystroke.rs:441,470,488`).
- **GUI tests:** the amber sentences word for word (`tests/gui/simple_logic.test.mjs`, e2e section 9) and the restart reconnect (e2e reload: WorshipTools reconnected, universal not).
- **All gates pass** at b0de71b (finisher, verifiers A and B): 237 passed, 1 ignored; `test:gui` 9/9; e2e 188/188; the CI eval step 21/21, "OK: no metric is worse".
- **M15 and M16** are in the founder checklist (`handoff.md`, "Still open from earlier steps").

Full record: `reviews/2026-11-20-ponytail-q9w.md` §§ 6-8; tickets: `reviews/2026-11-20-q9w-tickets.md`.

**Verifier rounds.**
- **Round 1 (1927856): did not pass.** INTEGRATIONS overstated Auto-detect (e47b2c0); the guard's call site, a ProPresenter look-alike, the process hit in the merge and the GUI tell had surviving mutants (8022bfd, 63b03d6, 97279a8, 4fb1346).
- **Round 2 (006372c): did not pass.** Two survivors: Advanced → Auto-detect not setting the profile (d538a4b, e2e) and the process strategy not wired into discovery (7a8a457, Rust).
- **Round 3 (b0de71b): both passed.**
  - **Verifier A** (exit criteria, real app): every gate; 8 tests of its own on a `git archive` copy (never committed) with the real driver, a fake front window and a recording sender, all pass; read-only, the real `process_paths()` found Presenter's 8 processes; guarded real app `com.voxxa.qa9wa` (CDP 9364, PIDs 284 and 5092): step 2 named Presenter, the restart kept the profile. Notes: INTEGRATIONS' "connects" wording (Q9W-12) and the M16 number (Q9V needs a new number for its eval).
  - **Verifier B** (scope, safety, mutants): every gate; 35 Rust and 18 GUI mutants, all killed; scope clean (no manifest, lock, config or capability change); guarded real app `com.voxxa.qa9wb` (CDP 9365, PID 6120): step 2 named Presenter.

**Where each check ran.**
- **Mocked browser** (headless Edge, `tests/gui/e2e.mjs` with `mock-tauri.js`; Node for `simple_logic`): step 2 and the pick, both amber sentences and their info toasts, no red toast after an ask, the light turning green on a delivered slide, the can't-clear row, the restart reconnect, Advanced → Auto-detect and Connect, the song strip following the ask. Listen, the 20-second test and every dispatch ran only here.
- **Rust tests:** everything in the unit-test list above, plus `tell_gui`, the merge, the whole discovery with a fake process list, and the 11 other profiles' maps.
- **Guarded real app** (identifiers `qa9wx`, `qa9wp`, `qa9wf`, `qa9wa`, `qa9wb`; WorshipTools Presenter running, untouched): **the real first-run step 2 named the running WorshipTools Presenter in every run**; the real discovery returned the process hit; `can_blank` false after step 2 and after a real restart; Advanced → Auto-detect listed the real row and Connect set the profile. Never Listen, the 20-second test, Next/Previous/Blank, the HTTP API or the stage window, and no key was sent. Each app was stopped by PID and its `%LOCALAPPDATA%` folder deleted.

**Not tested, by rule** (M15, M16): a real key reaching Presenter, a real foreground switch, Presenter as administrator, the F10 unblank, Left on Presenter's first slide. CI has not run Q9W yet.

**Tickets:** 12 open (2 medium, 10 low). The test ones: Q9W-01 (the halfway multi-key step) and Q9W-11 (`discover_all` with the real process list).

## 2026-11-20 — Q9V (10x lane, `q9v/10x`): exit demo
**QA position: every exit criterion met in this lane.**
- **The media guard passes on the real tree:** `tests/media_guard.rs` 3/3; the ci.yml `media` step, extracted from the file and run with `bash --noprofile --norc -eo pipefail` as GitHub runs it: "media guard: 286 tracked paths, no media outside the 15 allowed recordings", exit 0.
- **It catches a planted file:** in a throwaway clone (branch `scratch-plant-never-push`, never pushed, deleted afterwards) three dummies were staged with `git add -f`: `X.WAV` and `Músicas de adoración/canción.mp4` (four zero bytes each) and an empty `fixtures/private/see-a-victory/dummy.txt`. The ci.yml step printed one `::error::` line naming each path and exited 1; `cargo test --test media_guard` failed `no_tracked_path_is_media_or_under_fixtures_private` with `["Músicas de adoración/canción.mp4", "X.WAV", "fixtures/private/see-a-victory/dummy.txt"]`. (Plain `git status` shows the accented path quoted, which is why both read `-z`.)
- **`--full` prints numbers only:** `tests/eval_numbers_only.rs`, a fake `voxxad` printing "alpha bravo" on stderr and stdout: a failing run, a bad line, an error line and a bad setlist print none of it and name the exit status, line number or line and column; a replay control run does show the words, so the check can see a leak. Written first and seen failing before the fix.
- **`git log --all -- fixtures/private`** prints nothing.
- **The docs give the founder every command** (`fixtures/README.md`, 9 steps). The setlist snippet was run exactly as written in a scratch folder with placeholder slides (BOM input, CRLF, a whitespace-only separator, one slide): no BOM out, valid JSON, and `voxxad` loaded it while refusing the same file with a BOM. `tap-truth.ps1` was run with a silent 2 s WAV and piped keys: rows for slide 0, next, a number, a blank and the next song, an unknown key refused, no BOM.
- **The default CI path is unchanged:** the eval step still prints 21/21, median 2,310 ms, p95 4,870 ms, "OK".

**Mutants (9, all killed):** guard without lower-casing; without the private check; allowlist by file name; the ci.yml step without `-z`; `--full` with stderr inherited; failure showing stdout; error line quoted; bad line quoted; setlist error with serde's message.

**Not tested, by rule:** the real ffmpeg conversion, the real setlist, the real truth taps and the real `--full` run on the private fixture: founder item M17. No GUI change, so no real-app run.

## 2026-11-20 — Q9V final (`q9v/base` @ be4819b): verifier round 2, both passed
**QA position: ready to merge once CI is green.** Every exit criterion is met:
- **The media guard passes on the real tree:** `tests/media_guard.rs` 5/5; the ci.yml `media` step as written, "media guard: 287 tracked paths, no media outside the 15 allowed recordings", exit 0.
- **It catches a planted file in a scratch run:** at 6afd02f the finisher staged three empty dummies (`Músicas/canción.wav`, `clips/Song A.MP4`, `fixtures/private/see-a-victory/setlist.json`) in a throwaway clone: the step printed one `::error::` line for each and exited 1; `no_tracked_path_is_media_or_under_fixtures_private` and the CI-step test both failed naming the three; the clone was deleted. Verifier A repeated it with six paths one at a time and verifier B with five bad paths and one allowed one; the suite itself now plants 17 paths in a temporary repo on every run.
- **`--full` prints numbers only:** `eval_numbers_only` 6 checks; a real Whisper Tiny `--full` run on `prayer-then-reprise` printed the mode line, the table and a `FAIL total` line, with 0 bytes on stderr; verifier A's own fake `voxxad` leaked no placeholder word in any failure shape.
- **`git log --all -- fixtures/private`** prints nothing.
- **The docs give the founder every command:** `fixtures/README.md` steps 1-9 and M17 in `handoff.md`. Verifier A ran the ffmpeg command on a synthetic test-pattern mp4 (16 kHz mono 16-bit, read by `voxxad`), the setlist snippet in PowerShell 5.1 (no BOM, accepted by both readers) and `tap-truth.ps1` with piped keys on a silent WAV (the format `parse_truth` reads).
- **The default CI path is unchanged:** the CI eval step 21/21, "OK: no metric is worse", output identical to 84a3966 (verifier A).

Full record: `reviews/2026-11-20-ponytail-q9v.md` §§ 6-9; tickets: `reviews/2026-11-20-q9v-tickets.md`.

**Verifier rounds.**
- **Round 1 (a4bd409): did not pass.** R2: the `-z` parsing was unproved, because the real tree has no accented path (3980585, a temporary repo with accented paths). C1-C6: no test ran the CI step's bash, so its mutants survived (3980585 runs the `run: |` block on the real tree and on planted files; efa5b7d plants them as index entries so `PRAYER.WAV` fits beside `prayer.wav`). E4c, E4d: replay's quoted error line and stderr were unpinned (6afd02f). The finisher killed every listed mutant; `|| true` after the read loop is not a mutant (no `set -e`).
- **Round 2 (be4819b): both passed.**
  - **Verifier A** (exit criteria): every gate; the planted-file runs, the fake-`voxxad` runs, the real Whisper Tiny run and the founder-tool runs above. Non-blocking: after `b`, Enter in `tap-truth.ps1` moves to the next slide, and the README does not say so (Q9V-10).
  - **Verifier B** (scope, safety, mutants): every gate; scope clean; all named mutants killed on the Rust side, the CI step, the eval and the default path. Two minor survivors, an `if:` gate on the `media` job or its step (Q9V-03); the no-`-z` mutant is caught only while `core.quotepath` is true (Q9V-04).

**Where each check ran.** Rust tests and bash on Windows (Git bash 5.3), in throwaway clones, detached worktrees and temporary repos. No GUI change, so the mocked browser ran only the regression suites (`test:gui` 9/9, e2e 188/188) and the real app was not started.

**Not tested, by rule:** the real ffmpeg conversion of the .mp4, the real setlist, the real truth taps and the real `--full` run on the private fixture (founder item M17). CI has not run Q9V yet: the `media` job, `eval_numbers_only` and the CI-step test run on Linux and macOS for the first time there (on a macOS runner with bash 3.2 the CI-step test prints SKIPPED).

**Tickets:** 10 open (1 medium, 9 low). The test ones: Q9V-03 (the `if:` gate) and Q9V-04 (`core.quotepath`).

## 2026-11-23 — Q10 (10x lane, `q10/10x`): exit demo
- **Comparator** (`tests/updater.rs`, 8 tests): newer offered (`0.1.0 → 0.1.1`, `1.2.3 → 1.10.0`); equal refused; lower refused (`0.1.0 → 0.1.0-rc.1` too); pre-release order (`rc.1 < rc.2 < … < rc.10 < 0.1.0 < 0.1.1-rc.1`, alpha < beta); build metadata alone is no update; nine malformed strings refused on either side (`v0.2.0`, `0.2`, overflow, …); listening refuses; the JSON the GUI reads. Mutation check by reading: `>` on `Version` instead of `cmp_precedence` fails `build_metadata_alone_is_no_update`.
- **GUI (a), mocked browser** under the app's own CSP header: `test:gui` 16/16 (7 new); e2e **209/209** (188 + 21): no check without a click, no control in Simple mode, idle, checking (no button), up to date, refused while listening (word for word, not red), network error (what to do, red), available, confirm (says Voxxa restarts; asking installs nothing), Not now, installing, `install_update` gets the confirmed version, install refused once listening started, one call per click; the stage page loads under the CSP; a planted inline style is refused and counted; **zero CSP violations** over the whole run. Screenshots 33-40.
- **GUI (b), guarded real app:** scratch build (`com.voxxa.qa10x`, CDP 9371, `npm run tauri build -- --no-bundle --config <scratch>`), started with `VOXXA_HELP_DIR` = an empty scratch folder; startup checked in code first (no audio stream: `AudioEngine::new` is `Default`; no network: restoreLastSession and the updater plugin's setup do none). `scripts/qa/csp-real-app.mjs`: **15/15** — real app, not listening, outbound 0; main and stage reloaded under the CSP (sent as a header, no meta); Simple mode, no update control there; amber light `rgb(245, 158, 11)` and an info toast render; Call for help's review renders (Cancel; nothing written, the folder stayed empty); Advanced > Settings shows **Check for updates** (seen, never clicked); outbound still 0; **zero CSP violations**; a planted inline style refused and reported (`style-src-attr`). A second run reported the first run's planted style as a violation: `Log.enable` replays entries logged before it attached. The driver now clears them before reloading; the recorded 15/15 is the third run. The first run also had the amber check fail because Simple mode's poll redraws the light; it now reads the colour in the same turn. Stopped by PID, `%LOCALAPPDATA%\com.voxxa.qa10x` deleted, no Edge left behind.
- **Gates** at ecd8b06's tree: npm ci + build; fmt; clippy without and with `--features cli`; `cargo test --features cli` **259 passed, 0 failed, 1 ignored** (242 + 8 updater + 9 release_config; `media_guard` 5/5 with the Q9V-03 check, CI-step test ran); cargo-deny ok; budgets ok (updater 96/150, everything else 2316/2317, GUI 2859/3000, Simple 450/600); dictat grep empty; CI eval step 21/21, precision and recall 1.00, median 2,310 ms, p95 4,870 ms, "OK: no metric is worse" (unchanged); `python -m unittest discover -s scripts/release` 10/10; actionlint 1.7.7 clean on all five workflows (with `macos-15-intel` declared, a label newer than that actionlint) and PyYAML parses every workflow and winget template; the workflow's bash blocks pass `bash -n`; the signing-path, Azure-override and tag-check blocks were run locally with fake values.
- **Not provable here:** anything that needs GitHub's runners or the secrets (DevOps record lists what the orchestrator's tag run must show). No installer was built or installed on LHMEZPC01.

## 2026-11-23 — Q10 base (`q10/base`): exit demo re-taken after the merge, grafts and review fixes (code head 0571ea6)
- **Comparator and helpers** (`tests/updater.rs`, **9**): the 8 above, plus `check_error`: `ReleaseNotFound` reads "No update is published yet, or GitHub did not answer. Try again later." (no "Could not", so no internet hint); any other error reads "Could not check for updates: …". `Outcome::Available` has no `notes` (JSON `{status, current, version}`).
- **GUI (a), mocked browser** under the app's own CSP header: `npm run test:gui` **18/18** (2 new: a failed download and a failed install are shown as they are, no internet hint; "No update is published yet…" is its own error, never "up to date"); `npm run test:gui:e2e` **209/209**, every Updates state (idle, checking, up to date, refused while listening, network error with the hint, available, confirm, Not now, installing, install refused once listening started, one call per click), the stage page under the CSP, a planted inline style refused and counted, **zero CSP violations** over the run. No headless Edge left (0 `msedge` before and after).
- **GUI (b), guarded real app:** scratch build `com.voxxa.qa10f` (checked in the exe: the identifier constant is `com.voxx`+`a.qa10f`, no `com.voxxa.app`), CDP 9373 via `additionalBrowserArgs` on both windows, `npm run tauri build -- --no-bundle --config <scratch config outside git>`, started with `VOXXA_HELP_DIR` = an empty scratch folder. Startup checked in code first: `AudioEngine::new()` is `Default` (no stream); `setup` only builds the tray; the updater plugin's setup stores config only; `list_audio_devices` enumerates without opening. Presenter was running, so a first-run step 2 would find it by process and connect its key profile: a CDP helper attached **1.2 s** after start, saw "Step 1 of 4", no `voxxa.audioDevice`, focus on `BODY`, and pressed **Skip setup** (the only first-run click). `scripts/qa/csp-real-app.mjs` **15/15**: real app, not listening, outbound 0; main and stage reloaded under the CSP (sent as a header); Simple mode with no update control; amber light `rgb(245, 158, 11)` and the info toast render; Call for help's review renders (Cancel, help folder still empty); Advanced → Settings shows **Check for updates** (seen in a screenshot, never clicked); outbound still 0; **zero CSP violations** in the main and stage windows; a planted inline style refused and reported (`style-src-attr`). Q10-01 shown in the same app: opening Settings logs `Failed to load settings: ReferenceError: settings is not defined`, and the labels stay at the HTML defaults (70%, 10). Stopped by PID 9132 (no WebView2 left for it), `%LOCALAPPDATA%\com.voxxa.qa10f` deleted, `%LOCALAPPDATA%\com.voxxa.app` time unchanged (2026-11-20 10:06), no `voxxa` or `msedge` process left. Never: Listen, the 20-second test, Next/Previous/Blank, the HTTP API, Check for updates, any key event.
- **Gates** at 0571ea6: npm ci + build; fmt; clippy without and with `--features cli`; `cargo test --features cli -j 2` **261 passed, 0 failed, 1 ignored** (+1 updater, +1 release_config; `media_guard` 5/5); cargo-deny ok; budgets ok (updater **98/150**, everything else 2316/2317, GUI 2859/3000, Simple 450/600); dictat grep empty; CI eval step 21/21, "OK: no metric is worse"; `python -m unittest discover -s scripts/release` **11/11**; actionlint 1.7.7 clean on every workflow (with `macos-15-intel` declared) and PyYAML parses every workflow and winget template; the new "Which signing path" block run with nine fake-secret combinations (partial SignPath and partial Azure each warn and fall to `none`; full Azure only with all six); no raw control bytes.

## 2026-11-23 — Q10 base (`q10/base`): verifier fixes, exit demo re-taken (code head 6b2ff4e)
- **Fixed, each with a test that fails without it:**
  - macOS with no Apple secrets (94d5ac5): see the DevOps record. `release_config.rs` +1, failed on the old `build.yml`.
  - "Refused while listening" where it is enforced (833da3c): `tests/updater.rs::both_commands_refuse_while_listening_before_the_network` (source text: the guard before `latest(&app)` in both commands, and after `.download(` before `update.install(`).
  - "Never at startup" on the Rust side (833da3c): `nothing_outside_the_updater_module_reaches_the_updater` (outside `src/updater/` no code line names `tauri_plugin_updater`, `UpdaterExt`, `updater_builder`, `updater(`, `check_for_update` or `install_update`, except the two `generate_handler!` registrations) and `only_the_two_commands_make_the_request` (the one `.check(` and the builder are in `latest()`, called only by the two commands; download, install and restart only in `install_update`).
  - Extra capability files (6b2ff4e): `tests/capabilities.rs::default_json_is_the_only_capability` (the directory holds exactly `default.json`; no capability inlined in `tauri.conf.json`).
- **Mutations** (each applied, run, restored with `git checkout`): the guard removed from `check_for_update`, from the start of `install_update`, and after the download; the verifier's startup spawn in `.setup()` (it compiles); a bare `updater::check_for_update` reference in `.setup()`; a second `latest()` caller in the module; `capabilities/updater.json` with `updater:default`; an inline `app.security.capabilities` with `updater:default`. All eight turned a test red; the regenerated `gen/schemas` files were restored.
- **GUI (a), mocked browser:** `npm run test:gui` **18/18**; `npm run test:gui:e2e` **209/209** (every Updates state, the stage page under the CSP, zero CSP violations, Simple mode with no update control, no update check without a click). 0 `msedge` before and after.
- **GUI (b), guarded real app:** no app code changed since 0571ea6 (`git diff 0571ea6 HEAD` empty for `src`, `index.html`, `stage.html`, `src-tauri/src`, `tauri.conf.json`, `capabilities`, `Cargo.toml`); startup re-read (`AudioEngine::new()` is `Default`, `setup` builds only the tray, the updater plugin stores config only). Scratch build `com.voxxa.qa10f` (the exe holds `a.qa10f` once, no `com.voxxa.app`, no `xa.app`), CDP 9373, `npm run tauri build -- --no-bundle --config <scratch outside git>`, `VOXXA_HELP_DIR` = an empty scratch folder; PID 15624. Presenter running (6 processes, untouched, still 6). The early helper attached after 1.0 s, saw "Step 1 of 4" with no audio device, and pressed **Skip setup**. `scripts/qa/csp-real-app.mjs` **15/15**: real app, not listening, outbound 0; main and stage loaded under the CSP; Simple mode, no update control; amber `rgb(245, 158, 11)` and the info toast render; Call for help's dialog renders; Advanced → Settings shows **Check for updates** (screenshot, never clicked); outbound still 0; **zero CSP violations** in both windows; a planted inline style refused and reported. Stopped by PID 15624 (its WebView2 child gone too), `%LOCALAPPDATA%\com.voxxa.qa10f` deleted, help folder still empty, `%LOCALAPPDATA%\com.voxxa.app` time unchanged (2026-11-20 10:06), no `voxxa` or `msedge` left. Never: Listen, the 20-second test, Next/Previous/Blank, the HTTP API, Check for updates, any key event. The build's LF-only rewrites of `Cargo.toml` and two `gen/schemas` files were restored.
- **Gates** at 6b2ff4e: npm ci + build; fmt; clippy without and with `--features cli`; `cargo test --features cli -j 2` **266 passed, 0 failed, 1 ignored** (+1 release_config, +3 updater, +1 capabilities; `media_guard` 5/5); cargo-deny ok; budgets unchanged (updater 98/150, everything else 2316/2317, GUI 2859/3000, Simple 450/600); dictat grep empty; CI eval step 21/21, "OK: no metric is worse"; `scripts/release` 11/11; actionlint 1.7.7 and PyYAML clean on every workflow and winget template; no raw control bytes.

## 2026-11-23 — Q10 final (`q10/base` @ f424c74): verifier round 2, both passed
**QA position: ready to merge once CI is green.** Every Q10 exit criterion that can be proved on this PC is met:
- **Installers on a tag, drafts only, signing optional:** `build.yml` builds NSIS (`currentUser`) and MSI on Windows, two `.dmg`, an `.AppImage` and a `.deb` into one **draft** release (pre-release for a `-` tag), signs when the secrets exist and says so and goes on when they do not. Proved by `release_config.rs` (11), the release scripts' unit tests (11), actionlint, `bash -n`, and verifier A's trace of every secret combination (`reviews/2026-11-23-ponytail-q10.md` § 8). The tag run itself is the orchestrator's (handoff).
- **winget:** the template in `packaging/winget/` is filled from the final installer in the tag build (artifact `voxxa-winget-manifest`; the fill was run locally against a placeholder file), and `winget.yml` submits only a published full release when `WINGET_TOKEN` exists.
- **Updater, operator-initiated, comparator unit-tested:** `tests/updater.rs` 12 (comparator, listening rule, error sentences, JSON shape, and the source-text rules); verifier A's own 8 offline comparator tests on the copied source; `test:gui` 18/18 (`updates_logic.test.mjs`); e2e 209/209 with every Updates state.
- **CSP no longer null, zero violations shown:** (a) the e2e serves the app's CSP header: 209/209, zero violations, a planted inline style refused; (b) the guarded real app: 15/15 with zero violations in the main and stage windows at 0571ea6 and at 6b2ff4e (`com.voxxa.qa10f`), and verifier A's own run (`com.voxxa.qa10a`, CDP 9374, PID 10480) with zero violations across main, Simple mode and stage.
- **All gates pass** at 6b2ff4e and f424c74 (266 passed, 0 failed, 1 ignored).

**Verifier rounds.**
- **Round 1 (7db02a9): four fixes asked for**, made in 94d5ac5, 833da3c and 6b2ff4e (the section above), with eight mutations each killed.
- **Round 2 (f424c74): both passed.**
  - **Verifier A** (exit criteria): every gate; the comparator on its own tests; the listening rule and "never unasked" by reading and by `git grep`; the `build.yml` trace (cases i-iv, partial setups, the key alone, the tag regex); the guarded real app (CDP clicks only: first-run Skip, Advanced, the Settings tab, Simple, Call for help and Cancel, the `?` button; Check for updates seen, never clicked; no Listen, no test, no Next/Prev/Blank, no keys); the founder docs list exactly the secrets and variables the workflows reference. Its one FAIL line was its own assertion (the toast's `position` is on `#toast-container`). It saw the Q10-01 console error.
  - **Verifier B** (scope and mutants, detached worktree, since removed): every gate; scope clean; 30 mutants, 27 killed (comparator, listening refusal, a startup check in Rust and in the GUI, capabilities, CSP, drafts, NSIS mode, the media job). Three survivors outside the required list: Q10-08.

**Where each check ran.** Rust tests, Python unit tests, actionlint and bash on Windows (Git bash). The GUI in headless Edge with the mock and in WebView2 with scratch builds. Nothing ran on GitHub's runners, macOS or Linux.

**Not tested, by rule or by place:** any real tag run, signed build, SignPath approval, Azure signing, `latest.json` with a real key, winget submission or in-app update (handoff, "From: Q10 → To: Q11"); an installed NSIS or MSI (never on LHMEZPC01); the CSP under WKWebView and WebKitGTK (Q10-10); the first-run advance seen once by the ponytail lane (Q10-02, not reproduced).

**Tickets:** 10 open (2 medium, 8 low). The QA ones: Q10-01 (`loadSettings` error, seen in three real-app runs), Q10-02 (first run advanced by itself), Q10-08 (three survivors), Q10-10 (CSP off Windows).

## 2026-11-25 — V0 (`fix/59-msvc-release-flags`): proof of the #59 guards
**QA position: ready for the PR; the end-to-end proof waits for the next rc.** The comparator re-ran every check below on the final branch, on the booth PC (Windows, Git Bash, rustc 1.99.1), and the fixer re-ran them after the verifier round (numbers below are the fixer's). No release build ran, and no workflow ran on GitHub. The lanes' own runs (ponytail: 12 passed, 4/4, 9 + 5 mutants; 10x: 14 passed, 20 Python tests, 20 mutants) are in their branches.
- **Flag check** (`scripts/ci/test-check-msvc-release-flags.sh`): 12/12. Two pass: a fixed cache, and a fixed cache beside an older broken one. Ten fail, each with `::error::`: the broken cache; only the C line broken; only the C++ line broken; `-O1`; `-Od`; `-O2x` (C++ line); `-DX-O2` (C line); a broken cache beside an older fixed one; a fixed cache from another crate only; no cache. The fixtures hold only flag lines, in a target-folder layout: the two measured lines plus made-up negative cases. In the two "older cache" cases the newer cache sorts first by name in one and last in the other, so only the time order can pass both. Fourteen mutants of the checker are each caught: a missing cache passes; only the C line checked; only the C++ line checked; any `-O` word accepted; any `-O` prefix accepted; a substring `O2` accepted; no trailing word boundary; no leading word boundary; no `::error::`; first by name; last by name; oldest first; any crate's cache; exit 0 at the end. CRLF copies of both scripts also pass, through Git Bash with `-eo pipefail` as `shell: bash` runs it. **Correction:** the comparator's record at 9381c7a said 7 of 7 mutants were caught, but "any `-O` accepted" survived its 6 cases (no fixture had `-O1` or `-Od`); the verifier round found it, with five more survivors (only the C++ line, last by name, the leading and the trailing word boundary, any crate's cache).
- **`release_config.rs`:** 13 passed (+2: `windows_installers_build_whisper_cpp_with_o2` and `the_msvc_release_flags_are_set_nowhere_else`), debug, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`. Nineteen mutants each turned it red. In `build.yml`: the C++ line removed; `-O2` changed to `-O1` in the C line; a copy at workflow level; both lines moved to workflow level; a copy in the macOS/Linux job; both lines moved to the installer step's `env:`; the old cache key; `if: false` on the check; `continue-on-error` on it; a named step between the build and the check; a step with no name there (it survived before the verifier round); the wrong target folder; no `shell: bash`; the check step removed. Elsewhere: a Windows `$GITHUB_ENV` step in `ci.yml`; the C++ variable in `full-eval.yml`'s `env:`; an `[env]` with both variables in `.cargo/config.toml`, `.cargo/config` or `src-tauri/.cargo/config.toml`. The files with no change stayed green.
- **`msvc-release-flags.ps1`:** dot-sourced, it sets and prints both variables. Through `powershell -File` the caller gets neither (the docs say so).
- **Also:** `cargo fmt --check` clean; no control bytes; nothing counted by `scripts/loc_budget.py` changed (tokei is not installed here, so it was not run).
- **Booth number (plan acceptance, ≤ 150 s):** 130 s of compute for Tiny, 30 s encoder, the private song P1, measured by the orchestrator on 2026-11-24/25 with the same two values set by hand (461 s without). Not re-run with the script: lanes never run a release build on the booth PC.
- **On every PR:** the flag-check test runs in `ci.yml`'s `budgets` job (Linux) and in the `check` job's Windows leg ("Release flag check tests (Git Bash)"), which has the same CRLF checkout and Git Bash as `build.yml`'s Windows job.
- **Not checked:** actionlint and PyYAML (neither installed; the YAML was read by eye and checked for LF/CRLF), clippy (CI runs it), the check on a real runner (the next rc).

## 2026-11-28 — V2 (comparator, `v2/final` off 8df5893): the nine columns, `--actions` and `--truth-from-screen` under test; the eight numbers unchanged
**QA position: ready to merge once CI is green; one task deferred (FA-79).** Everything below ran on this PC (Windows, Git Bash, rustc 1.99.1, tokei 15.0.0, `CARGO_TARGET_DIR=C:/dev/v5a-target-fresh`, `-j 2`, one cargo command at a time, no other lane building). Records: `reviews/2026-11-28-v2-comparator.md`; the lane entries are in `reviews/2026-11-28-v2-10x.md` § 7 and `reviews/2026-11-28-ponytail-v2.md` § 7.
- **The eight names are unchanged:** `replay_of_the_committed_fixtures_passes_the_baseline` (`src-tauri/tests/voxxa_eval.rs`) pins all 22 cells of every row (six fixtures and total): cells 2–13 are the values measured at 8df5893 before V2 (total `21 21 21 0 1.00 1.00 2310 4870 0 0 7280 2490`), cells 14–22 the nine columns under the comparator's ruling (total `0.25 0.00 0 0 0.00 0 2800 3900 74.30`; `prayer-before-first-song` prints `-` for the two shares, both its rows being song starts). `baseline.json` untouched; `check` reads `NAMES` only; the eval step exit 0, `OK: no metric is worse`.
- **Tests, 271 → 286 passed, 0 failed, 1 ignored** (`voxxa_eval.rs` 26 → 41). From the ponytail lane (8): the signed error ±400 and 0; 1.5 s early as a false advance and both early counts; the 300 / 301 ms boundary; three song starts incl. after a blank and a new song, `-` with no non-start row; a skip of two, a goto before the first row, the per-10 scaling, a double; wrong-slide seconds (2 s late, a wrong id, another song's slide, nothing shown, an empty truth, an unblank); hides (0.9 s, 6 s, the prayer's blank, the blank start, a blank carried out of a prayer, a blank after the last row); `--actions` on the committed public log, a bad line named by file and line only, an `error` line by number only, a flag without a value; the screen truth (header, 22 cells, ten `n/a` cells, the Correct cells, the parser). Grafted from the 10x lane (7, `v2/10x` 5c9ef45 `tests/voxxa_eval_v2.rs`, adapted to the base's API): the helper on every truth row incl. the blank row and the table's 22 cells; 900 ms early inside the window (a hit and an `early_300`) and 1.2 s early (a false advance, −1,200, both counts); a move back and another song's slide as wrong moves, a double not, a skip of two at 5 per 10 songs; a blank lifted by a goto at exactly 1 s (0) and at 2 s (1), a never-lifted blank (1); wrong-slide seconds 1.90, 42.00 with nothing shown, 0 for the same ids in an unplanned truth order, the total row pooling two sets (2.5 per 10 over 4 starts, 10 rows, 41.3 s); the committed `prayer-then-reprise/truth.jsonl` through `parse_truth` with made-up moves (`[1.0, 1.0, 2000, 2900, 0, 0, 200, 2000]`; the reprise a start); `--actions` on a made-up fixture (a hypothesis line skipped, a truth row by title, the 22 cells, OK against a made-up baseline, exit 2 with no dir and with two). Made-up words only.
- **Gates on the final tree:** fmt; clippy with and without `--features cli` (`-D warnings`); `cargo test --features cli` as above (`eval_numbers_only` 6 checks); the eval step 21 / 21 / 21 with the nine columns appended; `python scripts/loc_budget.py` exit 0, every row OK, voxxa-eval **594 / 600**; the media-guard block 417 tracked paths, nothing refused; no raw control bytes; lane scan 0 private terms in every added line of every commit (counts per file in the comparator record § 7).
- **Found by the lanes' own reviews and fixed before their commits** (ponytail record § 3): `hidden_mid_song` first counted the screen's blank start and a blank carried out of a prayer as hides (6 on the public fixtures); an `error` line of an `--actions` file was printed verbatim.
- **Shared target directory:** both lanes built into `C:/dev/v5a-target-fresh`; cargo's metadata hash is the same for two worktrees of one crate, so one lane's test run executed the other lane's binaries twice (both records). The comparator's run had no other lane building; `process.md` § 3 now asks for a target directory per lane.
- **Not built, so not tested:** `--service-report` (task 6), its unit test on a committed public log and the two example files (FA-79; V13s task 7). The exit line "a `service-*.json` and a `trend.csv` row are produced from a committed public log in CI" moves to V13s.
- **Not checked here:** CI on Linux and macOS (no OS path in the change; the PR's CI runs them), a real `--full` run (never on a lane), the screen kind's real field list (V8c has not merged; only `t` and `slide` are read).

## 2026-11-28 — V18 slice 1 (comparator, `v18/final` off 155180e): card v0 against the Sunday failure modes; the rota and checklist checks; the gates on kit files only
**QA position: slice 1 is complete as the brief specifies; nothing to run (kit and docs only); every gate green on every commit; ready to merge once CI is green.** Record: `reviews/2026-11-28-v18-slice1-comparator.md` (§ 3 numbers, § 5 gates, § 6 scans); the lane entries are in `reviews/2026-11-28-v18-slice1-10x.md` §§ 2–5 and `reviews/2026-11-28-ponytail-v18-slice1.md` §§ 3–5. The card is `kit/templates/minder-role-card.md` at 64a1bc2 (45 lines); the line numbers below are its.
- **Card v0 against `reviews/2026-11-26-r2-43-sre.md` § 3**, on Presenter with today's product (the rows' machine signals and automatic responses are V13s/V14 and are not on the card):

| SRE row | Card v0 line |
|---|---|
| 1 audio device lost; 3 gain too low; 10 recogniser stall | `:19` red: "the microphone or Presenter has a problem. Run the slides yourself." |
| 2 hum; 3 low gain before the service | the checklist's audio section, reached by `:10` ("Go through `service-day-checklist.md`") |
| 4 slides app not reachable (Presenter closed or not in front) | `:11` "Keep Presenter in front, hands off the keys."; `:17` amber: "bring Presenter to the front … do that one thing, then leave the keys" |
| 6 song not rehearsed; a song swapped on the morning | `:25` rule 3: run its slides yourself; the tech lead leaves it out of voxxa's list; click the next song on its blank |
| 7 wrong app owns the projector; a voxxa window on the output | `:12` "voxxa's windows are never on the projector or the stream." |
| 12 lost after 20 s | `:24` rule 2: do nothing; the worship leader carries on |
| 13 double press (voxxa and a person) | `:6` the pitch; `:23` "take your hand off the keys"; `:24` "If you and voxxa both press keys, the slides jump twice." |
| 14 a manual move | `:23` rule 1: click the right slide; "voxxa follows on from the slide you chose" (FA-61: re-anchor, no demotion) |
| 15 voxxa not running after a reboot; a shadow Sunday (voxxa moves nothing) | `:16` grey: "The sentence beside it says what is missing."; `:10` "Shadow mode today? voxxa moves nothing: run the slides as always" |
| 5 token, 8 RDP, 9 GPU fallback, 11 clock, 16 VRAM, 17 exclusive grab | not the minder's (FreeShow-only or the tech lead's; the no-RDP window FA-67 is the Sunday policy) |

  Every row a minder can act on has one line that says what the minder does, not what the machine does.
- **Scope check against the lane brief:** sections in order (Before `:8`, During `:21`, After `:29`); the ten-minute checklist by file name and its new line (`:10`); the four colours (`:16-19`); three rules with FA-61's wording (`:23-25`); song position and slide number on the card, then Clear All, then Off (`:31-38`); who to tell and how, roles only (`:39`, `:41`); the projector/stream line (`:12`); the rule of the room (`:27`); the pitch (`:6`); the v1 foot note (`:45`). `grep -w -E 'AI|Voxxa|F1[345]|F20|HOLD|STOP FOLLOWING|health check|badge|pedal|Stream Deck|Pause|Resume|Run screen'`: 1 hit, the foot note's "Run screen".
- **Plain language** (`writing-skills:plain-language`, then `de-ai`, on the final card): 350 words on the prose lines (374 whole file), 54 sentences, average 6.1 words, longest 23, 0 over 25; passives 2 of 54 (the pitch, the blameless line), kept; 0 jargon-list and 0 de-ai-list hits; Flesch about 84 (an awk estimate, no library). The lanes: 10x 55 sentences / longest 24 / 2 passives / 346 words; ponytail 54 / 17 / 1 / 357.
- **Rota checks** (`kit/templates/rota.template.csv`, the ponytail's, unchanged): header + 8 rows, 6 fields in every row (`awk -F,`); minder Name 1,2,3,1,2,3,1,2 (no name twice in a row); tapper on rows 4 and 8 only (one in four, FA-66), never that row's minder (FA-71); `pressed_record` yes 7 / no 1; `manual_song` 3 on row 3, 5 on row 7 (one a month, F6); `notes` one example `song 2 slide 4` (labels and numbers; no word from a slide); the 8 dates are Sundays (`date -d … +%a`), 2026-12-06 … 2027-01-24. `rota.README.md` is exactly 5 lines.
- **Checklist:** `git diff 155180e HEAD -- kit/templates/service-day-checklist.md` +3 −0 (`:5` the blanks line with a two-space hard break, `:6` the note, `:7` blank); nothing else changed. **README:** `kit/README.md:105`, `:108` changed, 0 added. **Private folder:** `kit/private-folder.md:34` added.
- **Contradiction left in place (outside this slice, by the prompt):** `service-day-checklist.md:26` (a pedal or Stream Deck with F13, F14, F15) and `:46-48` (Pause, Resume, Off mid-song) describe controls that do not exist before V13a and tell the minder to press keys; the card says hands off. V13s's checklist rewrite (layout § 3.3) settles it; until then the tech lead strikes those lines on the printed copy (handoff).
- **Gates on every commit (kit and docs only; no cargo, no npm, no Python on the repository):** the media-guard `run:` block from `ci.yml:181-215` over `git ls-files`: 425 tracked paths at d7c5f24 and 64a1bc2, 428 at the records commit, nothing refused; the lyric-key grep over `kit/**/*.json` empty (11 JSON files, none touched); `git check-ignore -v` on every touched file: none ignored; `git grep -lIP '[\x00\x0b]' -- kit/` empty; index blobs LF; lane scan 0 private terms in every added line of every commit and 0 regex hits in every added kit line (counts per file in the record § 6).
- **Not tested (not in this slice):** the card in a volunteer's hands (task 11: two volunteers pass v0, the founder's checklist); the drill (task 5); the printed page at 14 pt (no application started; 29 non-blank lines); CI on Linux and macOS beyond the PR's run (docs only).

## 2026-11-29 — V10 (comparator, `v10/final` off 17468f8): the mock's tests, the contrast numbers pinned, the e2e walk
Record: `reviews/2026-11-29-v10-comparator.md` § 4; the mock record `reviews/2026-11-29-v10-run-mock.md` §§ 3, 4, 9, 10.
- **Tests (Windows 11, Node 24.22, npm 11, Edge headless; no cargo).** `npm run test:gui` 18 → **20 passed, 0 failed** (`tests/gui/run_mock.test.mjs`: the tokens copied into `run-mock.css` equal the shipped `:root` values; every contrast number of the record is what WCAG 2.2's formula gives, four significant figures, and both new tokens pass AA); `npm run test:gui:e2e` 209 → **247 passed, 0 failed**, 0 CSP violations, 26 mock screenshots (the step walks all 26 states under the app's CSP and checks the computed colours: dark text `rgb(10, 10, 15)` on the amber and green chips, STOP FOLLOWING white 20 px bold on `--danger`). The node test runs on all three OSes in CI; the page walk on Windows only, as before.
- **What the lanes proved that this branch keeps.** The 10x lane planted one fault (`.run-stop` as a literal red, 14 px, under 44 px) in a copy of the mock and the read-only checker named the copy and its three hits before it read the real mock; on the real mock it reported 12 differences from Simple mode, the fixable ones fixed in 7fef1c9 (type sizes, spacing base, radius, `hidden` for the shadow card), the rest kept on purpose (STOP at 20 px bold, the grey chip's white text, the corrected accent token, the harness frame, the strip's own scale). Not re-run on this branch (no page, style or script change after it).
- **Not tested:** the mock in a volunteer's hands (FA-07 b), the founder's walkthrough, a screen reader, the real webview (never started), CI on Linux and macOS beyond the node test.
- **Gates:** `scripts/loc_budget.py` exit 0, GUI row 2,860 / 3,000 and Simple mode 450 / 600 unchanged, health check 0 / 450; no Rust, no budget row touched; lane scan results are in the final message.

## V3e, agent half (2026-11-29): what was tested and what was not

- **Tested (measured, V3e lane, 2026-11-29):** `freeshow_probe.py --self-test` against a built-in fake on 127.0.0.1 (shape A moves, shape B does not, the no-key request reports 401, a planted text field, name, path and dict key and a made-up key reach neither stdout nor the record, the key is only in `Authorization`); `freeshow_out.py --self-test` (`verified`, `verified` on a backward move, `mismatch` against a stuck fake, `timeout` against a fake slower than `timeout_s`, no leak, a non-loopback host refused). Both run in CI's `budgets` job on ubuntu (about 2 s locally). `loc_budget.py` exit 0, no row moved.
- **Not tested, by design:** everything against a real FreeShow: FS1–FS14 and LR1 are "not run" and the verdict is pending the founder's rows (`reviews/2026-11-29-v3e-freeshow.md`). The fake's 204-for-everything and 401 shapes come from the source (`src/electron/utils/api.ts:135-156`), not from a live reply. Windows and macOS CI do not run the two scripts.
- **Open for QA:** the checklist's FS6 depends on the test show's third slide being a chorus slide; FS9 needs the three public-domain hymn `.txt` files, which are not in this checkout (one `.txt` is committed).

## 2026-11-30 — V19a (build lane, `v19a/build`): the audit's measurements, the token test, the overhaul mock in the e2e
Record: `reviews/2026-11-30-v19a-interface-audit.md` §§ 1, 3, 5, 11–13.
- **Method (measured, Windows 11, Node 24.22.1, Edge headless; no cargo):** a scratch copy of `tests/gui/e2e.mjs` (never committed) walked the
  shipped GUI on the mock at 420 × 600 and at 200 % (210 CSS px at scale 2) and measured, after every screenshot, each visible text's size and
  composited contrast, each control's box, horizontal overflow, and the Tab order on two views. 46 screenshots per size, 44 states.
- **Numbers:** 21 distinct elements under AA (white on the accent 4.467; opacity-dimmed text 2.71–3.84); 18 controls under 24 px, 26 under 44;
  at 200 %, 8 controls unreachable and horizontal overflow on 21 of 44 states; Tab order in Simple mode Off → Songs → Call for help → Advanced
  with the UA's ring; 0 reduced-motion rules; 14 + 2 motion lines (the prompt's grep counts confirmed).
- **Tests added:** `tests/gui/overhaul_tokens.test.mjs` (5 cases, all three CI systems): every colour token's hex equals its OKLCH source within
  1/255; text, muted text, the field border and the focus ring on all four surfaces; on-accent text for A, B, C and their hover; chips; accents
  not red, OKLab distance to `--danger` for normal vision, protanopia and deuteranopia (Machado 2009); alpha borders; the concentric switch; no
  motion in the constant tier; nothing under 14 px. `test:gui` 20 → **25 passed**. e2e section 11 walks the overhaul mock: 26 states with V10's
  words, nothing moving (also under emulated reduced motion), controls ≥ 44 px, tabular numbers, three accents; e2e 247 → **280 passed, 0 failed**,
  0 CSP violations. One fault caught while building: the Resume card's number field was 4ch wide (under 44 px); fixed with `min-width`.
- **Not tested:** the guarded scratch build (no build slot this run): the real webview's zoom, the tray, the stage on a second display; macOS
  and Linux webviews (the floor table is cited); a screen reader; 4× CPU; messy input; a volunteer.

## 2026-11-29 — V3b, code tasks: what is tested, what is not (QA)

- **Tested (all signals made up in memory; no recording read):** the high-pass drops a 60 Hz tone by more than 17 dB and leaves 440 Hz within 0.3 dB of the gain; the level line's rms and peak match a known tone within 0.3 dB, one line per whole second, stamped at the second's end; the floor, the hum shares and the reasons for four feeds (a -60 dBFS room: clean; 60 + 180 Hz at -55: reason 2; hiss at -45: reason 1; digital silence: no floor, no flag); `degraded()` follows the feed second by second and the third reason holds until the next level line; the gate opens on a 400/800/1,200 Hz tone at -35 dBFS that Silero ignores, stays shut on hum alone at -60 dBFS and on silence, and an engine never given a gate (or given then cleared) does nothing; the chain off writes no trace line, gives the same log twice and replays to the same actions and states; the chain on adds 8 level lines to an 8 s run and replay skips them; a trace line carries no string but `type` and `kind` and stays out of stdout; a ±1e30 dB gain leaves every sample and number finite. Python: 13 cases agree with their reference rules, byte-identical across two builds.
- **Bugs caught while testing:** the level line was stamped at the start of the chunk that completed the second (t = 900, not 1,000), now stamped at the audio time of the window's end; the high-pass overshoots a hard-clipped signal to about 2.05 times full scale (a test bound of 2 was wrong; the chain does not clip after the filter: finite and bounded, not ±1).
- **Mutation-style checks:** not run (no mutation tool on this PC); the decision cases were chosen so that each rule's removal changes the expected moves (for example `no_dr_through_quiet` moves at 11 s if dead reckoning counts wall time).
- **Not tested:** the chain on a real feed, a real mix or real singing (the founder's tasks 4 and 5); Silero's verdict on every tone (the two gate tests assume it ignores a steady three-sine tone: it did, on this build); the GUI path (it passes `None`); CPU cost of the filters per chunk (the chain is about 10 float operations per sample; not profiled).

## 2026-12-01 — V8b (build lane, `v8b/build`): what is tested, what is not (QA)
Record: `reviews/2026-12-01-v8b-freeshow.md` §§ 3, 5, 6.
- **Tested against the in-process stub (`tests/common/freeshow_stub.rs`), which keeps the 1.6.7 contract cited line by line:** the flat body and the 1-based wire index (`index: 4` for slide 3, `index: 1` for slide 0, no `data` key on any request); the 0-based read-back; a stub that lands elsewhere and a locked stub both hold the conductor with the one sentence and leave `sent` unchanged; a read-back held 1.5 s past the 750 ms cap holds the conductor after exactly one jump (no retry); every jump names show and layout, the two song selects name show and first slide; a session of every driver method sends only the seven allowed actions and none of the never-call or binding-refused names; the sentinel planted in the fixtures never reaches the log; the bearer is only in `Authorization`, the probe has none, a wrong password is refused without naming either; an open API is refused after one probe, allowed with `require_password: false`; an operator's show change is asked, not pulled back; the stub's own contract (a nested body moves nothing, `index − 1` stored, 204 for unknown actions); in `tests/dispatch.rs`, the select-then-goto order with a Blank before it, `Ok(false)` keeping the blank-and-ask, the chip trusted on an ids-only state, and `Unverified` through the one setter.
- **Pinned for later steps:** the kit binding's `refused`, `never_read`, `parsed_only`, `require_password`, `verify_after_move`, `verify_timeout_ms` and `keep_fields` against the driver (`freeshow_refused_actions_never_sent`); `AMBER_ASKS` in `tests/gui/simple_logic.test.mjs` still passes with the two FreeShow sentences added (25 GUI tests).
- **Bugs caught while building:** two drivers' `PresenterState` literals needed the new field (compile); the stub borrowed a request after moving it (compile); an unused show id and a doc list continuation under `-D warnings`.
- **Not tested:** FreeShow itself (no live install is touched by a lane: the founder's V8B-1 … V8B-5 rows are the live check); the verify latency (no median exists; the timeout is the 750 ms cap); the `get_output` reply when the first active output is not the lower third (V8B-OUTPUT-ID); the GUI's password field in a real webview (the e2e walks the mock; `npm run build` only); `reconnectPresenter()` with a saved password at launch; voxxad's `VOXXA_FS_KEY` end to end (row V8B-3); the three-OS matrix (this PC is Windows; CI runs the rest on the draft PR); mutation checks (no tool on this PC).
- **QA position:** ready for the review transaction once CI is green on the draft PR; UNVERIFIED live until the founder's five rows.
- **FA-102 (added during the build), tested:** slide 5 of a 4-slide song is refused before any request (a fake records no call; the stub receives no request), with the numbers in the sentence and the flag set; a song outside the loaded order (count 0) is refused before the select; the show side: `goto_slide(4)` on a 4-slide show sends nothing after one `get_show_layout`, slide 3 goes, the count is read once per show; a 3-slide show under a 4-slide song refuses slide 4 at the show bound and holds; a title without a show, and an empty title, select nothing. **Not tested:** FreeShow's real `get_show_layout` reply (its shape is from the source; row V8B-2's two verify lines plus the log's refusal line, if any, are the live check); a layout edited mid-service (the count is read once per show by design).

## 2026-12-02 — V19b slice 1 (build lane, `v19b/build`): what is tested, what is not (QA)
Record: `reviews/2026-12-02-v19b-slice1.md` §§ 3–5.
- **Unit (`npm run test:gui`, 25 → 35 passed, 0 failed):** `tests/gui/tokens.test.mjs`, 10 cases on the shipped files: hex = OKLCH source for 17 tokens; text 16.46 / 15.52 / 14.42 / 12.88 and muted 8.565 / 8.077 / 7.502 / 6.701 on the four surfaces; `--border-strong` 3.799 / 3.841 / 3.783 / 3.655; the ring 8.893 / 8.386 / 7.79 / 6.957; dark text on the accent 8.893, on hover 7.101; `--danger` as text 5.195 / 4.899 / 4.55 / 4.064 (the first three carry body-size red text); chips 8.579, 9.102, 3.763, 4.834; every light ≥ 3.164 on every surface; the accent's hue 198.1 and its OKLab distances to `--danger` 0.347 / 0.267 / 0.173 and to `--ok` 0.145 / 0.141 / 0.135 (normal, protan, deutan); the stage 18.63, its dim 8.077 and 8.896, chip text 8.911 / 9.454 / 9.236; alpha borders; the concentric switch; `font: inherit`; `user-select` on `button` only; the ring and its fallback; the five rules that may paint `--danger` in `main.css`, one in `simple.css`, none in `stage.css`; `opacity` only on disabled controls, the edit hint and the toast keyframes; 0 motion in `simple.css` and `stage.css`, 3 tokenised declarations and 2 keyframes in `main.css`, the reduced-motion rule word for word; no `oklch()`, `color-mix()`, `text-wrap`, indigo or V10 token name. `run_mock.test.mjs` re-pinned to V10's values (the V10 mock keeps V10's look).
- **e2e (`node tests/gui/e2e.mjs`, headless Edge, 280 → 309 passed, 0 failed, 0 CSP violations):** 29 new rows and one replaced (the record § 3 lists them): the selected mode `rgb(9, 194, 199)` on `rgb(8, 13, 14)`; the four light colours unchanged; 0 visible reds on the grey, amber and green rows, in Advanced while listening and on the stage in four states, the light and the error toast the only reds on the mic-lost row; Call for help's border `rgba(255, 255, 255, 0.4)`; the switch 12 px with 7 px buttons; a Tab stop's ring `2px solid` accent at 2 px; every button, input and select in the body's font (the diagnostic textarea's monospace excepted on purpose); the listening badge and button on the accent with no animation; only toasts and the edit hint animate; under emulated reduce 0 moving elements on the main page and the stage; the help overlay on the scrim with its card on surface 3; the stage chips green / amber / amber / accent with dark text, the BLANK pill `rgb(241, 246, 247)` on `rgb(4, 6, 7)` with no animation; 34 shared tokens equal the overhaul mock's. Screenshots: 12 states × 2 (420 px and 200 %) + the stage under the CSP (record § 4).
- **Bugs caught while testing:** my first rows assumed the badge says "Listening" (it carries the machine state's word, "Singing", while following: the row now reads the class and the colours); the mic-lost row shows main.js's error toast, a legitimate red (the row allows `.toast-error`); the first help-review screenshot showed the mock's placeholder words file open (reshot without a words record). CSS itself needed no change after the first e2e run.
- **Not tested:** the real webview (Tauri not launched; the e2e drives headless Edge against the mock); macOS 10.15's WebKit (no Mac: `:focus:not(:focus-visible)` is dropped there by design so the ring always shows; untested); the three-OS matrix (CI on the draft PR); the icons in a built installer (`npx tauri build` not run: no build slot and the founder's FA-91 rule); the stage window at its own 520 × 480 size (shot at 420 × 600 like every other page); mutation checks (no tool on this PC); the Ship Audit rows that need a device, a throttle or a screen reader (N/A for a desktop webview, as the V19a audit recorded).
- **QA position:** ready for the review transaction once CI is green on the draft PR.

## 2026-12-03 — W5 (build lane, `w5/canva-pull`): what is tested, what is not (QA)
Record: `specs/2026-12-03-prompts-w5.md` § 2; tickets `reviews/2026-12-03-w5-tickets.md`.
- **`canva_pull.py --self-test` (14 asserts, against an in-process `ThreadingHTTPServer` fake Canva on a loopback port the test opens):** the consent URL's `code_challenge_method=s256`, scope, client id and `/callback` redirect; the fake's token endpoint accepts the exchange only with the right Basic header, the code and a verifier whose S256 equals the challenge it saw in the consent URL, and a refresh only with the refresh token it last issued (rotation); the token file holds the rotated token (mode 0600 checked where the OS keeps modes); a callback with a wrong state is refused and the error names neither the code nor the token; the listing follows the continuation (3 listing calls for 2 folders); PNG for a plain title, MP4 for a title with "VIDEO" and for an id under `video`; every export job polled exactly twice; the filenames (`welcome-slide.png`, a two-page design as `-1` and `-2`, the video by title, the video by id); the manifest's ids and numbers only; the second pull skips the unchanged design, re-exports the changed one and removes the two files of the design that left the folder (exports 4 → 5); the three count lines; no secret, access token, code, refresh token, download URL, client id, title word or temp path in stdout.
- **`freeshow_place.py --self-test` (22 asserts, a temp FreeShow data dir in the v11 shapes with made-up ids):** the section's show id and its layout id reused; filename order with `.json` and `.txt` skipped and an upper-case extension accepted; media types image, video, image; the video's `loop: false`; `nextTimer` 8 on the pictures only, `actions.nextAfterMedia` on the video only, `end` on the last only; absolute media paths; the old slide and media entry gone (rebuilt, not appended); created and used stamps kept, modified bumped; the Announcements show reused by name with two refs of `{id, background}` only; the index entries; the project list `[section, rotation, section, show, section, announcements]`; one media folder (the pull's parent) named Canva; the counters of both runs (1 then 0 items added, 1 then 0 folder added, 4 then 5 backups, 9 backup files); a second run byte-identical but for `timestamps.modified`; a project with an empty rotation section and no announcements section gets a new rotation show under it and a new section with the Announcements show (2 refs added); with the process check saying FreeShow runs, exit 2 and the three files unchanged; no filename, path or id in stdout.
- **Bugs caught while building:** two runs inside one second shared a backup stamp (`%H%M%S`) and the second overwrote the first's copies; the stamp now carries the milliseconds. A first assertion assumed the second project had an announcements section (it has none by design; the assertion now checks the created section). The first draft was 303 lines (cap 250) and 3.13 warned on a backslash in the docstring; rewritten.
- **Not tested:** the real Canva API (the fake encodes the documented shapes: `items[].design.{id, title, updated_at}`, `continuation`, `job.{id, status, urls}`; W5-01); the real FreeShow data and FreeShow's reading of the written files (the shapes are the v11/v12 scripts' that played on 2026-12-02; the first real run is the orchestrator's); `tasklist` itself (the refusal test replaces the checker); a multi-page video design's MP4 (W5-06); the loopback callback through a real browser; CI's run of the two self-tests (on the draft PR); the three-OS matrix (this PC is Windows).
- **QA position:** ready for the review transaction once CI is green on the draft PR; UNVERIFIED live until the orchestrator's first run.

## 2026-12-03 — V13s (build lane, `v13s/build`): what is tested, what is not (QA)

- **The ten named tests of the block's exit list pass** (`tests/readiness.rs`): `watchdog_holds_when_no_window_8s_while_voice` (owed voice, 7.9 s no stall, 8.5 s hold reason 2 value 8500, a window does not clear it, Resume does, silence is no stall), `watchdog_holds_when_pass_time_p95_over_1500ms` (a 5 s window and 1 s clear in the test's config: ten 1,600 ms passes hold with value 1600, ten 300 ms passes clear after `clear_ms`), `watchdog_holds_on_sound_without_words_30s` (29 s no, 30 s hold value 30, words restart the span, within 10 dB of the floor is not sound, no level line never fires), `watchdog_holds_on_audio_gap_2s` (1.9 s no, 2.1 s hold value 2100, the clear after 10 s healthy, a closed source is no gap, no chunk ever counts from the start), `watchdog_runs_while_decoder_blocks` (the real loop with a recogniser that sleeps 400 ms per chunk, eight chunks relayed at once; the thread held within 3 s while the loop thread was still inside `feed`; the line reached the sink on the next event; the flag released at exit), `rearm_requires_green_check` (the shared state's rule through every branch), `manifest_mismatch_is_red_for_build_or_model_amber_for_song` (build, model, FreeShow version red; a changed song's text amber; the rows' codes and numbers; the file round-trips with no title), `remote_session_is_red` (the hidden row red, health 3, Start still allowed; the watchdog's reason 5 holds and re-trips after Resume), `default_device_is_red` ("Default", none, unlisted, no sample; green, quiet and hum from the numbers), `check_ready_dispatches_nothing` (the binary on the public setlist against the FreeShow stub on its own loopback port: 11 lines of `name code number colour`, the stub saw `get_output` and `get_shows` only, the manifest written then diffed, `--rdp 1` red, `--json` the page's shape, `--presenter keystroke` amber or red by the process).
- **Also:** `the_watchdogs_hold_is_beside_the_operators`, `the_watchdog_trace_line_carries_numbers_only`, `the_rows_colours_and_the_top_line` (every row's code, colour and the Start rule; the 11 printed lines' shape), `the_plan_date_and_the_canary_parser`, `the_canary_replays_the_public_recording_within_budget` (Whisper Tiny on the committed public recording through `--check-ready --canary`: the row green, the manifest's action list non-empty and the same on the second run; skips without the model). `tests/service_report.rs` (2), `tests/http_api.rs` (`state_json` takes the health code), `tests/gui/health_logic.test.mjs` (7: every approved sentence word for word, the four NEW ones, the top-line rule, the post-states, the today line), the e2e section 12 (the page in three colours, the HOLD test, Start disabled only on a red Slides-app row, Not now, Esc and Off, a failed check, screenshots at 420 px and 200 %).
- **Bugs caught while building:** the first heartbeat stamped chunks as the loop consumed them, so a slow pass would have tripped `audio_gap` on a live feed (the relay thread stamps the capture instead); the first per-song demotion scored a song's rows without its blanks, so voxxad's prayer blank read as a spurious press and demoted song 0 on the public log; two `.then` handlers on one open page started listening twice on a double click (Songs while the page is open now re-runs the check only); a `Beat` with an old chunk tripped `audio_gap` inside the remote-session test; the page's elements were looked up before Simple mode's root existed.
- **Not tested:** the real desk feed's 10 s sample, the real FreeShow's answer and the LAN self-probe against the firewall (V13S-06), a real remote session (injected by rule), `Presenter.exe` elevated (code 4 never produced), VRAM (not measured), the reboot key on a PC with an update pending, the hotkeys bound at check time on a real keyboard, the GUI's `check_ready` in the app itself (the e2e runs the mock; the command's `gather` runs only in the CLI tests through `Probe`), the three-OS matrix (this PC is Windows; the stubs compile for the others). The full `cargo test --features cli` count is in the record and the final report.
- **QA position:** ready for the review transaction (V13S-01 answered (a), every gate exit 0); UNVERIFIED on the booth until the founder's `--check-ready` run.
