# SDE — church-autoadvance

## Increment 0 (2026-10-25) — reposition, dead weight, licence, CI

### Built (P0.1)
- README rewritten for the church product; landing page `docs/index.html` copy replaced in place (title, meta, hero, six feature cards, three steps, footer licence) with the design untouched; `Cargo.toml` description; release body in `build.yml`. `grep -ri dictat` is clean outside git history.

### Built (P0.2)
- Removed the `mcp` module, the `rmcp` optional dependency and the `mcp` feature; removed `tauri-plugin-store` (code, Cargo, lockfile). Lockfile pruned accordingly.
- Added `LICENSE` (GPL-3.0-or-later, 674 lines), `DCO` (Developer Certificate of Origin 1.1), `CONTRIBUTING.md`, `license` fields in `Cargo.toml` and `package.json`, and `src-tauri/deny.toml` (allow-list of GPL-compatible permissive licences; anything else fails).

### Built (P0.3)
- `.github/workflows/ci.yml`: on pull_request, push to main and manual dispatch; matrix ubuntu-22.04 / windows-latest / macos-latest running frontend build → `cargo fmt --check` → `cargo clippy --all-targets -D warnings` → `cargo test`; separate `cargo deny` job (EmbarkStudios action) and a line-budget job (`scripts/loc_budget.py` via tokei: core Rust ≤ 3,000, GUI ≤ 800). Current counts: 918 and 598.
- `cargo fmt` applied to three files; six clippy findings fixed with minimal edits (`Default` impls for `AudioEngine`, `TranscriptionEngine`, `VadEngine`; derived `Default` for `WhisperModel`; two `2 * 1 * 64` → `2 * 64`).

### Deviations from the prompts (and why)
- Added the `macos-private-api` Cargo feature to `tauri`: the tauri build script refuses a plain `cargo clippy`/`cargo test` while `macOSPrivateApi: true` is set in `tauri.conf.json` (the Tauri CLI adds the feature implicitly). Both the flag and the hidden `overlay.html` that needs it go away in P2.1.
- `cargo deny` surfaced 17 advisories in transitive dependencies. Fixed by compatible updates to `anyhow`, `h2`, `rustls`, `rustls-webpki`, `tokio`, `webpki-root-certs` and `plist` (which carries `quick-xml`). Three `zip` advisories cannot be fixed yet (every `tauri-plugin-updater` release through 2.14.0 requires `zip` 4.x); they are ignored in `deny.toml` with the reasoning and a removal trigger. `unmaintained` is set to `workspace` scope because the `unic-*`, `fxhash` and `proc-macro-error` findings are transitive through tauri with no upgrade.
- Reverted a speculative `tauri-plugin-updater` 2.10.1 → 2.12.0 bump that did not change `zip`; kept the diff to what the gate needed.

### CI finding fixed after the first run
- The Windows job failed in the tauri build script: `RC2175: icons/icon.ico is not in 3.00 format`. Both `icon.ico` and `icon.icns` were PNG files with the wrong extension (pre-existing; the tag-triggered release build would have failed the same way on Windows and macOS). Regenerated both with `npx tauri icon` from `icons/icon.png` and copied only those two files in. shortcut: the master `icon.png` is 128×128, so the 256 px and retina entries are upscaled; replace with a 1024 px master before the first public release.

### Tech debt created or carried
- `overlay.html` and `macOSPrivateApi` remain until P2.1 deletes them.
- `deny.toml` advisory ignores for `zip` must be removed when the updater plugin moves to `zip` 9.
- No automated tests exist yet; `cargo test` passes trivially. P1.1 adds the first aligner tests.

### Verification
Local (Ubuntu, rust 1.97): `cargo fmt --check` ok; `cargo clippy --all-targets -- -D warnings` ok; `cargo deny check licenses advisories bans` ok; `cargo test` ok; `scripts/loc_budget.py` ok. CI on the three-OS matrix: see the workflow run linked in the commit.

## 2026-11-11 — dependency baseline moved to tauri 2.12 (CI fix on PR #1)
- Nine advisories published after 2026-10-25 turned `cargo deny` red: eight in `openssl` (fixed by the compatible 0.10.82) and RUSTSEC-2026-0429 in `zip` 4.x via `tauri-plugin-updater`.
- `tauri-plugin-updater` 2.14.1 depends on `zip` 9 but needs `tauri` 2.12, which needs Rust 1.90; the resolver held `tauri` at 2.10.3 because of `rust-version = "1.77"`. Raised `rust-version` to 1.90 (CI builds on stable 1.97) and updated the tauri family together (`tauri`, `tauri-build`, `tauri-codegen`, `tauri-macros`, `tauri-plugin`, `tauri-runtime`, `tauri-runtime-wry`, `tauri-utils`, `wry`, `tao`, the three plugins). `zip` is now 9.0.0; the three earlier `zip` advisory ignores are deleted from `deny.toml`.
- Verified locally: fmt, clippy -D warnings, test, budgets; CI green on all five jobs at f177fbe. Note for prompt Q1: the merge must keep this baseline (the May branch declares `rust-version = "1.77"` and older tauri plugins).

## 2026-11-11 — Q1: merge of `claude/affectionate-lamport-8al8B` (ADR-010 as amended by A1–A15)
**Merge record.** `git merge --no-ff origin/claude/affectionate-lamport-8al8B` (f7b56e6) onto 97aa915. Six textual conflicts, each resolved hunk by hunk per Appendix A: `build.yml` ours ×2; `README.md` ours; `Cargo.toml` May's dependency block (our `[package]` auto-merged); `Cargo.lock` started from ours, cargo added May's 66 crates, no bare `cargo update`; `commands/mod.rs` May ×2; `vad/mod.rs` May's `backend,` plus the auto-merged `impl Default`. Auto-merges in `audio`, `lib` (no store plugin), `transcription` kept; `text_insert` deleted by git. Follow-up commits: A9/A10 content, A11 README, A12 build.yml + SIGNING.md, fmt, clippy (4 lints), budgets (A8), GUI trim, deps (A2/A5), regenerated schemas. **GUI budget, revised:** the first GUI trim (2e3dcd9) deleted the dead `src/overlay.html` and folded seven duplicate rules in May's `main.css`. The CSS fold was reverted in a later commit: tokei 15 counts any line after an ASCII apostrophe in HTML text as a string, so `index.html` read 408 code lines instead of 351. Three apostrophes in visible text (`Don't`, `you've`, `won't`) became U+2019, which changes no behaviour, and `main.css` is May's again. `overlay.html` stays deleted. Result: GUI 2,966/3,000 (A4: edits to May code only to pass gates; the fold was no longer needed).

**Dependency changes (from → to, why).**
| Crate | From | To | Why |
|---|---|---|---|
| zip | 2 (2.6.1) | 9 (9.0.0) | RUSTSEC-2026-0367/0368/0369/0429; same version the updater already uses |
| quick-xml | 0.36.2 | 0.41.0 | RUSTSEC-2026-0194/0195; `unescape()` gone, entities now `GeneralRef` → `importers::xml_text` |
| pdf-extract (lopdf) | 0.8.2 (0.34) | 0.12.1 (0.42) | RUSTSEC-2026-0187; fixed release exists, so no feature gate |
| rusqlite (libsqlite3-sys) | 0.32.1 (0.30.1) | 0.41.1 (0.39.1) | RUSTSEC-2026-0459; bundled kept (see `decisions/dba/`) |
| reqwest 0.12 | default (native-tls) | rustls-tls-native-roots | Q1 prompt: no OpenSSL at runtime; openssl remains a build-dep of `ort-sys`. Native roots (OS trust store via `rustls-native-certs` 0.8.3, already locked) instead of bundled webpki roots, so church networks with a TLS-inspecting proxy keep working; lock change: +`rustls-native-certs` edges, −`webpki-roots` 1.0.12 |
| env_logger | 0.11 | removed | unused (A5) |
| tauri / tauri-build / updater / shell / global-shortcut | "2" | "2.12" / "2.7" / "2.14" / "2.6" / "2.4" | A2 floors at the locked post-f177fbe versions |
| @tauri-apps/api (npm) | ^2 | removed | unused runtime dependency (A8) |

**Gates (Windows 11, rustc 1.99.1):** frontend build ok; fmt ok; clippy `--all-targets -D warnings` ok; test 37 unit + 4 integration ok; `cargo deny check licenses advisories bans` ok (one warning: `voice_activity_detector` has no licence field, MIT by file); `loc_budget.py` ok (GUI 2,966/3,000). Linux and macOS are CI-only. Re-run from scratch after the review fixes below (npm ci + build, fmt, clippy, test, deny, budgets, `git grep -i dictat`): all pass.

**Review fixes (comparator of the 10x and ponytail lanes, applied as new commits).** GUI budget via U+2019 apostrophes, CSS fold reverted (ponytail graft); reqwest `rustls-tls-native-roots`; README matching bullet and ADR-011 preview wording; website roadmap cards labelled "Coming soon"; metainfo/.desktop/release-body positioning copy (Appendix A row 61); ADR-007 public-domain text in importer tests and `SETLIST_FORMATS.md` (aligner fixtures handed to Q2, see Debt); `.pptx` importer unit test; `loc_budget.py` counts tokei blobs; Cargo.toml OpenSSL comment.

**Debt.** GUI is 34 lines under budget; copyrighted lyric fixtures remain only in `src-tauri/src/aligner/mod.rs` ("How Great Is Our God", "Way Maker"): **hand-off to Q2**, because Q1 must not touch the conductor (ADR-007; the importer tests, `planning_center` tests and `docs/SETLIST_FORMATS.md` now use public-domain hymn text); the 12 Q0 audit defects are untouched (Q2); `fixtures/setlists/pd-hymns.json` and `fixtures/pco/plan-sample.json` still do not fit May's parsers (A15 follow-up); `docs/signing-policy.md` and `SIGNING.md` both describe Windows signing (A6 reconcile, partly done).

## 2026-11-12 — Q3: `voxxad` CLI over the library (ADR-013), 10x lane `q3/10x`
**Commits.** 592949b ADR-013 (Phase 2, before code); 0669328 refactor: the loop moves to the library; 2f588df feat: the `voxxad` binary, budget row, tests and fixtures.

**What was built.**
- `voxxa_lib::listen::run(rx, run, vad, conductor, transcribe, clock, sink) -> bool` (`src-tauri/src/listen.rs`): the body of `commands::start_listening_with_state`, unchanged in order and locking, with three parameters. `clock: FnMut(samples_received) -> Instant`, `transcribe: FnMut(&[f32]) -> Result<String>` (the ADR-004 seam as a closure), `sink: FnMut(Instant, Event)`. `Event` = `Input(Input)`, `Action(Action, Option<usize>)`, `State(MachineState, bool)`, `Mic(MicLevel)`, `Detection(Vec<DetectionRow>)`, `Error(String)`. Returns true when the channel closes while `run` is set (device loss or end of file).
- The GUI calls it with `|_| Instant::now()` and a sink that emits `transcription`, `presenter-error`, `machine-state`, `mic-level`, `song-detection` exactly as before and dispatches through `commands::dispatch`; `listening-stopped {disconnected}` and `Sessions::end` stay in `commands`. `MicLevel` and `DetectionRow` moved to `listen.rs` (same fields and serde names).
- `aligner::Input { Tick, Speech, Heard(String) }` and `Conductor::apply(&Input, now) -> Action`: the only way the loop and replay drive the conductor. `on_speech` carries a comment: it must keep only recording `now`, or `voxxad`'s coalesced speech log stops replaying exactly.
- `src-tauri/src/bin/voxxad/main.rs` (flags, WAV reader, feeder thread, presenter, model pick, session file) and `events.rs` (schema v1 `Line`/`Kind`/`Act`, `Recorder`, `replay`, `fingerprint`, `expired`). Modes: file speed (sample clock, `t` = audio ms), `--realtime` and `--device` (wall clock rounded to whole ms). Ctrl-C clears the run flag, so the `stop` line is written.
- Session log: `<data dir>/voxxa/sessions/session-YYYYMMDD-HHMM[-N].jsonl`, one line per write (no buffering), expired names (> 14 days by the name's date) deleted at start.
- Tests: `src-tauri/tests/voxxad_events.rs` (13 tests, no model or device): every type's exact wire form and round trip; Noop dropped and no slide text on `action`; speech coalescing; replay of a real recorded session byte-identical on actions, recomputed from inputs only (actions and status lines stripped first), different when the transcripts change, refused for another setlist; fingerprint; 14-day expiry; the shared loop on 1 s of silence ticks at 200/400/600/800/1000 ms of audio and reports end of audio, and a stopped session returns false; the binary's `--replay` output and its error lines (8 kHz WAV, missing setlist, no source, unknown flag, unknown presenter). Fixtures: `tests/fixtures/voxxad/pd-hymns-setlist.json` (Amazing Grace, Be Thou My Vision, It Is Well) and `session-pd-hymns.jsonl`, the exit-demo session (Whisper Tiny on synthetic speech of the public-domain text plus a spoken prayer; absolute log path reduced to the file name).
- Mutation check: replay ignoring `speech` lines fails 3 of the tests.

**Exit demo (Windows 11, debug build).** `voxxad --stdin-audio service.wav --setlist pd-hymns-setlist.json --shadow` (47 s: verse 1, verse 2, 7 s gap, prayer, 7 s gap): goto AG/0 at 8.1 s, goto AG/1 at 24.2 s, blank at 29.2 s; the prayer shows nothing. `voxxad --replay <its session log> --setlist …`: the three action lines are byte-identical (`cmp`), and so are all hypothesis and status lines. With `--presenter propresenter7_rest --port 18125 --shadow` against `scripts/qa/mock_pro7.py`, the mock's `/_log` stayed `[]`; the same run without `--shadow` sent version, slide_index, two triggers and a clear. A `--realtime` run fed from stdin also replayed byte-identically.

**Gates (from the worktree root, rustc 1.99.1):** npm ci + build ok; fmt ok; clippy `--all-targets -D warnings` ok; test 102 passed (54 unit + 48 integration, 13 new); cargo-deny licenses/advisories/bans ok; budgets ok: everything else 2,496/2,500 (+13 for the loop and its parameters), conductor 1,153/1,200, voxxad 504/600, no other row changed; `git grep -i dictat` empty.

**Deviations from the prompt.**
- Flags added: `--host`/`--port` (presenter address; needed for the mock), `--model` (default: smallest downloaded), `--log-dir`; `--device default` names the system default; `--stdin-audio -` reads stdin. A source must be given explicitly, so no flag combination opens the microphone by accident.
- Session logs sit in a `sessions/` folder under `<data dir>/voxxa`, so rotation never looks at models or other files.
- `start`, `stop` and `--list-devices`' `devices` are `status` states; `tick` and `speech` exist only in the session log (6 types, ADR-001 allows 8).
- `action` leaves out slide text (the setlist has it).
- `--replay` needs `--setlist` (fingerprint-checked) and prints hypothesis, action and conductor status lines, not start/stop.
- `--shadow` never builds or connects a presenter, so it also does not check that the presenter is reachable.
- `Cargo.toml` gains `default-run = "voxxa"` so `cargo run` and `tauri dev` still start the app.

**Debt / for later prompts.**
- `--presenter keystroke` from a terminal has no own-window guard (voxxad has no window): the keys go to whatever has focus, the terminal included. Q5 docs must say so; candidate ticket (foreground-window check against the console's window).
- Transcription stays synchronous in the loop (Q0): in a debug build `--realtime` falls behind (a 47 s file ended at t = 92 s) and its timing differs from file speed (one extra re-goto of slide 0). Replay is still exact. Measure in release for Q4.
- `--device` was never run (no microphone, by the safety rules): founder checklist.
- The GUI writes no session log; operator inputs (manual steps, song jumps, external blanks) are not `Input`s yet, so a GUI session log would need new variants before it could replay.
- WAV input must already be 16 kHz mono (16-bit PCM or 32-bit float); no resampling of files. No `--language` flag (auto-detect, as the GUI's default).

## 2026-11-12 — Q3 finish on `q3/base`: 10x base + ponytail grafts
**Commits.** f6d18b3 merges `q3/10x` (`--no-ff`); then one commit per item chosen by the comparator:
- 7cc75b2 the 10x review's should-fix: `tests/voxxad_events.rs` held four raw NUL bytes and two raw newlines inside string literals, so git and grep saw a binary file and `rg` skipped it. Now escapes; `rg replay_reproduces src-tauri/tests` finds the test.
- 029acf3 the file feeder uses `sync_channel(64)` (6.4 s of audio), so an hour-long WAV is not copied into the queue a second time (about 230 MB). The clock counts samples, so determinism is unchanged.
- 587be77 replay errors name the line (`<path>: session line N: …`) and a line whose `v` is not 1 is refused; test with a cut-off last line and a `v:2` line.
- 5cb0d76 every stdout line goes through `say()` (`writeln!` on the locked stdout, error ignored). Before: `voxxad --replay … | true` exited 101 with "failed printing to stdout: The pipe is being closed. (os error 232)"; after: exit 0, nothing on stderr.
- 23c459c `--presenter keystroke` without `--shadow` prints one stderr line, "voxxad: keystroke types into the focused window; focus the presentation app", before any audio is read; tested with an 8 kHz WAV so no presenter is built.
- d5cf9cf `--replay` with any live-run flag, and `--realtime` without `--stdin-audio`, are usage errors (they were ignored); tested.
- e8d6306, b0943f7, 1f5e31b ADR-013: the privacy sentence corrected (14-day transcripts under the roaming `%APPDATA%`; `data_local_dir` recorded as the alternative), a release-packaging risk (installers will probably carry `voxxad`; guard `required-features` or a bundler exclusion; ticket **Q3-T1**), and the text matched to the grafted code.

**Gates (from the worktree root, rustc 1.99.1, Windows 11):** npm ci + build ok; fmt ok; clippy `--all-targets -D warnings` ok; test 103 passed (54 unit + 49 integration; `voxxad_events` 14); cargo-deny ok; budgets ok: everything else 2,496/2,500, voxxad 531/600, conductor 1,153/1,200, no other row changed; dictat grep empty.

**Exit demo (debug build, Whisper Tiny).** A 45 s WAV (1 s silence, Amazing Grace verses 1 and 2, 7 s silence, a spoken prayer, 7 s silence; public-domain synthetic speech) with `tests/fixtures/voxxad/pd-hymns-setlist.json`: `--shadow` printed goto Amazing Grace/0 at 8.1 s, goto Amazing Grace/1 at 22.8 s, blank at 27.8 s; the prayer showed nothing. `--replay <its session log>`: the 3 action lines are byte-identical (`cmp`) to stdout and to the log, and every hypothesis and conductor status line matches too; replay wrote nothing to stderr (no model loaded). With `--presenter propresenter7_rest --port 18225 --shadow` against `scripts/qa/mock_pro7.py` the mock's `/_log` stayed `[]`; a control run without `--shadow` sent version, slide_index, triggers 0 and 1 and a clear.

**Debt added.** Q3-T1: check whether `tauri build` bundles `voxxad` (`tauri build --no-bundle` or the CI build job), then guard it or decide to ship and sign it (Q5).

## 2026-11-12 — Q3 verifier fixes on `q3/base` (tests only; no production code changed)
The adversarial verifier's mutations M2–M6 in `listen::run` survived `cargo test`. Each now fails a test (each mutation applied by hand, test run, file restored):
- c54f16e `the_shared_loop_on_real_speech_agrees_with_a_replay_of_its_inputs`: the real VAD on `tests/fixtures/voxxad/amazing-grace-v1.wav` (Amazing Grace verse 1, public-domain text read by the Windows SAPI voice, 16 kHz mono, 12 s; the Q2 `make-wav.ps1` file `ag-v1.wav`) twice, with a fake recogniser that answers with the setlist's verses. Catches M2 (speech not applied: live states diverge from a replay of the recorded inputs), M4 (batch 16000*4: a recogniser slice under 80000 samples; the first transcript's audio time is also checked against a VAD-only oracle) and M6 (action before detection: the order after each transcript must be Heard, Detection, Action). It also checks that leaving the speech inputs out of the replay changes the outputs. `*.wav binary` in `.gitattributes`.
- aa8b2d3 `a_blank_without_a_state_change_still_reaches_the_gui`: blanks the conductor as `commands::blank_output` does once "singing" is reported; the next tick must report (singing, blank) and the tick after the next lyric slide (singing, not blank). Catches M3; the conductor's own inputs never change the blank flag without the state, so only an operator blank shows it.
- d65da8f `a_stop_that_closes_the_channel_mid_loop_is_not_a_device_loss`: the clock clears the run flag once the last chunk is in, so the loop meets a closed channel with the flag clear and must return false. Catches M5; the existing true case stays.

**Gates:** all 7 pass; test 109 passed (54 unit + 55 integration; `voxxad_events` 17, about 16 s in debug, no Whisper model: also run with `APPDATA` pointed at an empty directory); budgets unchanged (tests are not counted). **Exit demo** re-run with the same 45 s WAV, now against the mock on port 18325: same three action lines at 8.1, 22.8 and 27.8 s; replay byte-identical (`cmp`) to stdout and to the log; mock `/_log` stayed `[]`.

## 2026-11-12 — Q3 verifier round 2 on `q3/base` (tests only; no production code changed)
The second verifier's mutations L1–L3 in `listen::run` survived `cargo test`, and so did the minor ones L4, L5 and R2. Each now fails a test in `src-tauri/tests/voxxad_events.rs` (each mutation applied by script, `voxxad_events` run, file restored with `git checkout`):
- 2fa3eb0 `a_failed_or_empty_transcript_drops_its_audio_and_the_loop_goes_on`: three spoken verses of Amazing Grace (the committed 12 s fixture), a six-song setlist (the PD hymns and three filler songs) and a fake recogniser that fails on slice 0, hears a verse in slice 1, hears "" in slice 2 and verses after that. The recogniser must get the VAD's speech in order and none of it twice (L2: keeping the audio after an error fails `fed.len() <= speech.len()`; its slices were 93696, 116224, ...). The GUI must be told exactly: the error, then heard + detection for each non-empty transcript (L3: a `heard ""` and a stale detection follow the empty slice). Every detection has 5 rows (L5: `take(3)` gives 3). The session log has the error line and no `"text":""`; the loop goes on to show slide 0 and a later slide. `listen_to` now wraps `listen_with` (any setlist; a recogniser told the slice number), which also records every slice it hands over.
- 14e8a6e `the_mic_meter_reports_peak_and_rms_per_33_ms_window_of_audio`: one 10 ms chunk at ±1.5, then 200 ms of silence, on the sample clock. Exactly five mic events, at 40, 80, 120, 160 and 200 ms: the first with peak 1.0 (clipped) and RMS sqrt(160 × 2.25 / 800), the others 0 and 0. Catches L1.
- 37dd632: the tick test now also feeds one 1 s chunk and five 1 ms chunks and expects one tick at 1000 ms, not five catch-up ticks (L4); the real-speech replay test now also checks that replay returns the hypothesis lines exactly as recorded (R2).

**Gates:** all 7 pass at 37dd632. Test: 108 passed by the sum of the per-binary results (54 unit + 54 integration; `voxxad_events` 19, about 20 s in debug; also run with `APPDATA` pointed at an empty directory, so no Whisper model is needed). The earlier "109 (55 integration, `voxxad_events` 17)" does not add up against this count (it would be 106); it was probably miscounted. Budgets unchanged: everything else 2496/2500, voxxad 531/600 (tests are not counted). **Exit demo** re-run with the same 45 s WAV (1 s silence, `ag-v1.wav`, `ag-v2.wav`, 7 s silence, `prayer.wav`, 7 s silence) and `tests/fixtures/voxxad/pd-hymns-setlist.json`, Whisper Tiny, `--presenter propresenter7_rest --port 18425 --shadow` against `scripts/qa/mock_pro7.py`: goto Amazing Grace/0 at 8.1 s, goto Amazing Grace/1 at 22.8 s, blank at 27.8 s; the prayer showed nothing. `--replay <session-20261112-1542.jsonl> --setlist …`: the 3 action lines are byte-identical (`cmp`) to stdout and to the log; hypothesis lines match too; replay wrote nothing to stderr. Mock `/_log` stayed `[]`; the mock was stopped by PID.

## 2026-11-12 — Q3 final: `voxxad` CLI on `q3/base` (head f2bcea1), merge on hold
Process record: `reviews/2026-11-12-ponytail-q3.md`. Tickets: `reviews/2026-11-12-q3-tickets.md` (Q3-01 … Q3-13).

**What was built.**
- `voxxa_lib::listen::run` (`src-tauri/src/listen.rs`) is the one listening loop. The GUI and `voxxad` both call it, each with its own clock, recogniser closure and event sink. The GUI's sink emits the same Tauri events in the same order and dispatches through `commands::dispatch`.
- Every conductor input is an `Input` (`Tick`, `Speech`, `Heard`) applied through `Conductor::apply`, by the loop and by replay.
- `voxxad` (`src-tauri/src/bin/voxxad/main.rs`, `events.rs`): file speed on a sample clock, `--realtime` and `--device` on a wall clock rounded to whole ms; `--shadow`; `--presenter` with the five drivers or `none` (the default); `--replay`; `--list-devices`. Output is JSON lines, schema v1: `status`, `hypothesis`, `action`, `error` on stdout, plus `tick` and `speech` in the session log only.
- Session log in `<data dir>/voxxa/sessions/`, 14-day rotation by the date in the file name. Replay is byte-identical on action lines, needs no model, and refuses another setlist, a bad line (`<path>: session line N`) or a `v` other than 1.
- Base: the 10x lane, plus six ponytail grafts (bounded feeder, replay line errors and the `v` check, `say()` for stdout, the keystroke stderr warning, usage errors for ignored flags, ADR-013 privacy and packaging text).
- Tests: `src-tauri/tests/voxxad_events.rs`, 19 tests, no Whisper model or audio device. They cover wire forms, replay of a real recorded session, the loop on silence and on real public-domain speech with a fake recogniser, and the binary's replay and error output. The mutations from verifier rounds 1 and 2 (M2–M6, L1–L5, R2) each fail a test.

**Gates at f2bcea1 (Windows 11, rustc 1.99.1):** all 7 pass. 108 tests (54 unit + 54 integration). Budgets: everything else 2,496/2,500, conductor 1,153/1,200, voxxad 531/600, presenters 1,149/2,000, importers 1,362/1,600, GUI 2,951/3,000.

**Deviations from the prompt.**
- **Budget:** a new row, "voxxad binary (src/bin/voxxad*)", capped at 600 and excluded from "everything else". This was the user's decision. It deviates from ADR-010 Decision 3 and is recorded in `scripts/loc_budget.py` and ADR-013 Decision 7. No other budget was raised. The loop extraction fits the existing rows (+13 in everything else, +16 in the conductor).
- Extra flags: `--host`, `--port`, `--model`, `--log-dir`, `--device default`, `--stdin-audio -`. Flags a mode would ignore are usage errors.
- Session logs go in a `sessions/` subfolder of the data dir.
- `start`, `stop` and `devices` are `status` states. `action` leaves out slide text. `--replay` needs `--setlist` and prints no start or stop line.
- `--shadow` never builds or connects a presenter, so it does not check that the presenter is reachable.
- `Cargo.toml` gains `default-run = "voxxa"`.

**Verifier round 3 close-out.** At f2bcea1 verifier A passed and verifier B failed on two items:
- Q3-01: deleting the `--shadow` guard (`main.rs:312-314`) passed every gate. **Closed** in 912b978 by `shadow_never_connects_to_the_presenter`, which the mutation now fails.
- Q3-02: three mutations of the GUI event sink pass every gate. **Deferred to Q4** by the orchestrator (reasons in the ticket); not merge-blocking.

All 7 gates pass at 912b978 (109 tests).

**Debt (tickets).** Q3-03 release packaging (was Q3-T1); Q3-04 keystroke focus from a terminal; Q3-05 transcripts in the roaming `%APPDATA%`; Q3-06 synchronous transcription (Q4); Q3-07 GUI loop and `--device` not run on hardware; Q3-08 repeated goto in the action stream; Q3-09 no GUI session log or operator inputs; Q3-10 16 kHz mono WAV only; Q3-11 small output gaps; Q3-12 no control-byte gate; Q3-13 slow debug tests.

## 2026-11-12 — Q4: Recognizer trait and streaming hop (ADR-014), 10x lane `q4/10x`
Design: ADR-014 (Accepted on the user's pre-approved Q4 decisions), committed before code (6041344). ADR-013 has a dated amendment pointing to it. Code: cc59ffb; fixture re-record: 77b0b6f.

**What was built.**
- `src-tauri/src/transcription/recognizer.rs` (new):
  - `trait Recognizer { fn feed(&mut self, pcm16k: &[f32]) -> Vec<Hypothesis>; fn bias(&mut self, text: &str); fn gate(&mut self, _open: bool) {} }`.
  - `Hypothesis { words: Vec<(String, f32, f32)>, end: f32, error: Option<String> }`. Word starts and `end` are stream seconds (samples fed / 16,000).
  - `Rolling<D: Decode>`: keeps the last `window_ms = 5000` of audio and decodes it each time the samples fed cross a multiple of `hop_ms = 1000`, while the gate is open. If one `feed` crosses several boundaries, it decodes once, on the newest window. Word starts are clamped to the window and never placed before the previous word (Whisper's token times can land past the window).
  - `bias_enabled` (default false) passes the `bias()` text on as `initial_prompt`.
  - `Decode` is implemented for `TranscriptionEngine` (`voxxad`) and for the GUI's `Arc<Mutex<TranscriptionEngine>>`, which is locked per decode.
- `TranscriptionEngine::words(samples, prompt)` replaces `transcribe`, and `TranscriptionResult` is removed. Settings: `single_segment`, `no_context`, `token_timestamps`; special tokens (`id >= eot`) are dropped. A token that starts with a space starts a word. A word's time is its first token's `t0`; its confidence is the mean token `p`.
- `listen::run` takes `&mut impl Recognizer` instead of the closure. The 5 s batch is gone. For each chunk the loop runs tick, mic and VAD, then sets the gate, then calls `feed`.
  - **Gate:** open only if the VAD said speech within the last second **and** the loop is at most one hop behind the audio.
  - **Lag:** session clock elapsed minus audio received. The floor is re-taken whenever `try_recv` finds the queue empty.
  - **Skip rule:** hops are skipped while behind, never caught up. On a sample clock the lag is always 0, so file speed is deterministic.
  - **Hypotheses:** each is timed at `clock(received)`, the end of its hop's audio. An error becomes `Event::Error`. Empty text is dropped. Otherwise the order is Heard, Detection, Action, as in Q3.
  - **Bias:** after a `Goto`, `recognizer.bias(slide text + next slide text)`.
- GUI (Q3-02, #46): `commands::gui_event(Event) -> GuiEvent` is pure.
  - `Emit(name, json)` covers `transcription`, `machine-state`, `mic-level` and `song-detection`. The payload is serialised once and sent with `app.emit_str`, byte for byte what `emit` sent.
  - `Dispatch(action, total, operator = false)` handles loop actions. `presenter_error(e)` builds the `presenter-error` event.
  - The sink in `start_listening_with_state` only forwards. `TranscriptionEvent` is replaced by `json!({"text": …})` (a single key, so the bytes are the same).
- `voxxad`: `--bias` (off by default). It is recorded as `"bias"` in the `start` line, and `--replay` refuses it.
- `lib.rs`: `pub mod transcription` (the trait and `Rolling` are used by `voxxad` and the tests); re-exports `gui_event`, `presenter_error`, `GuiEvent`.
- Tests (all in `src-tauri/tests/`, none needs a model except the one that skips):
  - `recognizer.rs` (7): the window grows to 5 s and then slides; there is one decode per hop; word times are stream time; a closed gate skips hops but keeps time; several hops in one feed give one decode; bias reaches the engine only when enabled; a failed decode gives one error hypothesis and an empty one gives none; and **`whisper_tiny_on_a_10_s_wav_gives_monotonically_increasing_timestamps`**, which uses the new committed fixture `amazing-grace-v2.wav` (PD text, SAPI voice, 10.3 s) and skips when `ggml-tiny.bin` is missing.
  - `gui_events.rs` (7): the event names, the exact JSON payloads (the f32 mic digits and the detection field order are kept), `operator = false` for every loop action, nothing for tick, speech and error, and `presenter-error`.
  - `voxxad_events.rs` (21, was 20):
    - The harness feeds the real `Rolling` with a fake `Decode`.
    - The two tests that pinned the batch are restated. In the first, the decoder is asked at every whole second with VAD speech in the second before it and only then; the windows are `min(t·16, 80000)` samples; every sample is fed once, in order; hypotheses are timed at the hop end. The second is now `a_failed_or_empty_hop_tells_the_gui_one_error_or_nothing_and_the_loop_goes_on`.
    - New: `overlapping_windows_show_each_slide_once_and_the_prayer_nothing` (scripted words on real VAD speech: goto 0/0, goto 0/1, blank, nothing else; the blank falls during the prayer; replay agrees).
    - A `--bias` usage-error case.

**Gates at 77b0b6f (Windows 11, rustc 1.99.1):** all 7 pass. 124 tests (54 unit + 70 integration). Budgets: everything else 2,270/2,500 (was 2,496; `transcription/` moved out, +25 net in `listen.rs`, `commands/` and `lib.rs`); new recognizer row 374/700 (`transcription/` was 251); voxxad 538/600 (+7); conductor 1,153/1,200 (unchanged; the conductor was not touched); GUI 2,951/3,000 (unchanged).

**Exit demo (Whisper Tiny, release `voxxad`).**
- Command: `voxxad --stdin-audio demo-45s.wav --setlist tests/fixtures/voxxad/pd-hymns-setlist.json --shadow`. The 44.4 s WAV is 3 s silence, `ag-v1`, 1 s, `ag-v2`, 4 s, `prayer`, 6 s.
- Hypothesis `t` values (ms): 4000, 5000, 6000, 7000, 8000, 10000 … 15000, 17000 … 26000, 31000 … 38000, one per second while there was speech. The gaps fall at 9 s (a pause between lines), at 16 s (between the verses), from 27 to 30 s (silence) and after 38 s.
- Actions: goto Amazing Grace/0 at 6.0 s (Q3: 8.1 s); goto Amazing Grace/1 at 22.0 s; blank at 33.0 s, 2.7 s into the prayer. No slide during the prayer.
- Replay: `cmp` of the action lines is byte-identical. The session became `tests/fixtures/voxxad/session-pd-hymns.jsonl`.
- `--realtime` in a debug build: the 44.4 s of audio ended at t = 47.2 s (Q3: 47 s of audio ended at 92 s). Hypotheses came every 2–5 s because hops were skipped. Actions: goto AG/0, goto AG/1, and a blank during the prayer.

**Inference time per hop** (Whisper Tiny, 4-core PC, 5 s window, other lanes and apps running):
- **Debug build** (whisper.cpp RelWithDebInfo, which whisper-rs-sys forces in debug), measured alone: 1.8–2.1 s per hop.
- **Release build**: 7–10 s per hop at best, with spikes to 40–70 s while another lane's `voxxad` was decoding. The file-speed exit demo took 742 s of wall time for 44.4 s of audio.
- Release is consistently slower than debug here. The suspected cause is not verified: `[profile.release] opt-level = "s"` reaches whisper.cpp's C/C++ flags through the cmake and cc crates (MSVC `/O1`). Ticket below.
- Either way, a hop costs more than 1 s on this PC. In real time the gate skips hops, so the design holds and the lag stays bounded. Real-time hypotheses come every 2–5 s, not every 1 s.

**Deviations.**
- **Budget** (user decision): a new row, "recognizer (transcription/ + recognizer code)", capped at 700 and excluded from "everything else". It is recorded in `scripts/loc_budget.py` and ADR-014 Decision 9. No budget was raised.
- **Trait:** a provided `gate` method on top of ADR-004's two, and `end` and `error` on `Hypothesis` (ADR-014 Decision 1). Engines that implement only `feed` and `bias` still compile.
- **Removed:** `TranscriptionEngine::transcribe` and `TranscriptionResult`; nothing else used them.
- **New fixture:** `tests/fixtures/voxxad/amazing-grace-v2.wav`, the 10 s WAV the prompt asks for (PD text, the Q2 `ag-v2.wav`).
- **Not logged:** word times; schema v1 is unchanged (ADR-014 Decision 4).
- **Test tolerance:** the 10 s real-model test allows up to 50 ms of backward jitter in a hypothesis's first-word time. Whisper times the same word 0.13 s and then 0.12 s in two overlapping windows. Within one hypothesis, times are non-decreasing by construction.
- **Event timing:** a hypothesis is now timed at the end of its hop (`clock(received)` after the chunk). Q3 timed the batch transcript at the start of the chunk that completed it.

**Debt / tickets for the orchestrator.**
- Q4-a: release whisper.cpp is ~4x slower than in the debug build (above). Check the flags; try `[profile.release.package.whisper-rs-sys] opt-level = 3` and measure. This matters for the shipped app.
- Q4-b: a hop costs more than 1 s on the dev PC in either build, so real-time and GUI hypotheses arrive every 2–5 s. Q3-06 (inference off the loop thread) is still open but now bounded.
- Q4-c: two unmatched windows in a row now span about 2 s of speech, so a misheard stretch of a song can blank sooner (ADR-014 risk). Measure with `voxxa-eval`.
- Q4-d: `whisper-rs` 0.13 `set_initial_prompt` leaks its CString on every decode with `--bias` (about 200 B a hop). Biasing (E6) has not been measured yet.
- Q4-e: the conductor's word buffer holds overlapping text. This is fine on the PD WAVs and unmeasured on real singing.
- Q4-f: the real-model test takes about 17 s in debug when it runs alone (more under load). CI skips it (no model).
- Q4-g: the GUI sink still forwards `operator` from `gui_event`; a mutation inside the forwarding closure, such as hard-coding `true`, is not caught by a test. The mapping itself is pure and tested.

## 2026-11-12 — Q4 finish on `q4/base` (10x base + comparator's grafts and review fixes)
`q4/10x` merged with `--no-ff` (0d16b0e), then one commit per change: b43151f backpressure test (ponytail graft), b4e9a28 `shortcut:` comment at `set_initial_prompt` (graft), 0165be8 stitcher (must-fix), 84c260d UTF-8 word text, 2bdd2b9 time-based blank rule, 68e403a fixture re-record, 729a515 ADR-014 note. ADR-014 carries a dated note and amended Decisions 2, 3, 7, 8 and the alternatives row.

**Stitcher.** Padding short hops to 4 words (the comparator's first option) failed the new test (Amazing Grace at 2 words/s stopped after slide 1), so new words are held until there are 4: lines every 1 to 3 s of speech (corrected in the verifier round below; "1 to 2 s" was not the measured cadence). With the stitcher bypassed (the 10x first version) Amazing Grace at 2 words/s never left slide 0.

**Gates at 729a515 (Windows 11, rustc 1.99.1):** all 7 pass. 130 tests (55 unit + 75 integration; `voxxad_events` 23, `recognizer` 10). Budgets: conductor 1,176/1,200, recognizer 430/700, everything else 2,271/2,500, voxxad 538/600, GUI 2,951/3,000.

**Exit demo (Whisper Tiny, debug `voxxad`, file speed, `--shadow`, 44.4 s PD WAV: 3 s silence, ag-v1, 1 s, ag-v2, 4 s, prayer 30.3-38.4 s, 6 s):** hypothesis `t` (ms) 6000 8000 10000 11000 14000 17000 18000 20000 22000 23000 25000 32000 34000 35000 36000; actions goto Amazing Grace/0 at 6.0 s, goto Amazing Grace/1 at 23.0 s, blank at 30.6 s (silence rule, 0.3 s into the prayer); nothing shown during the prayer; replay `cmp` byte-identical on action lines. 68 s wall for 44.4 s of audio.

**Inference per hop (Whisper Tiny, 5 s window, 4-core PC):** debug 1.76-1.92 s; release as committed 6.4-6.7 s (whisper.cpp built without optimisation, see ADR-014 note); release with `CMAKE_C/CXX_FLAGS_RELEASE` set 1.79-1.94 s (measured, not committed).

**Mutation checks (by hand, each reverted):**
- (a) gate without the lag condition (`recognizer.gate(recent)`): `a_slow_recogniser_skips_hops_and_the_lag_stays_bounded` fails (a decode starts more than a hop behind). Nothing else catches it.
- (b) gate without the VAD condition: 4 tests fail (`the_shared_loop_ticks_every_200_ms...`, `the_shared_loop_on_real_speech...`, `a_stop_that_closes_the_channel...`, `a_slow_recogniser...`).
- (c) `operator = true` in `gui_event`: `every_loop_action_is_dispatched_as_not_from_the_operator` fails. Q4-g (the forwarding closure in `start_listening_with_state`) stays a known gap.
- Stitcher bypassed: `stitched_hops_show_every_slide_once_in_order_at_any_singing_speed` fails.

**Tickets (update of the 10x list).**
- Q4-a (updated): release whisper.cpp is unoptimised on MSVC. `whisper-rs-sys` 0.11 always builds the cmake `Release` config, and the `cmake` crate replaces `CMAKE_C/CXX_FLAGS_RELEASE` with the `cc` flags minus `/O`. `opt-level = 3` for the package does not help (measured, reverted). Fix candidates: set `CMAKE_C_FLAGS_RELEASE`/`CMAKE_CXX_FLAGS_RELEASE` (`-nologo -MD -Brepro -W0 -O2 -Ob2 -DNDEBUG`) for Windows release builds in CI and packaging (measured 1.8-1.9 s per hop); `set_audio_ctx` for 5 s windows; one reused `WhisperState`.
- Q4-c: closed by the time-based blank rule (2bdd2b9). New risk recorded in ADR-014: a prayer under about 7 s straight after a song may blank only through the silence rule.
- Q4-e: closed by the stitcher (0165be8). New: advances come late in a verse (the 40-word buffer holds the previous verse); conductor tuning for `voxxa-eval`.
- Q4-h (new): after a pause of over 1 s the stitcher is cleared (comparator's rule), so the next window's old words (up to 4 s) are sent once more. Bounded; revisit with `voxxa-eval`.
- Q4-i (new): `voxxad_events` takes about 150 s in debug (not profiled; the conductor's scoring and the VAD run on minutes of audio); adds to Q3-13.

## 2026-11-12 — Q4 verifier round on `q4/base`
The verifier failed the exit criterion and found five test gaps. Fixed in new commits:
- 9f666f1 `feat(listen)`: one `window` line per decoded hop (session log only; replay skips it). This meets the exit criterion literally: one log line per second of speech.
- 10bc9b5 `test(gui)`: `commands::gui_sink` with injected `emit` and `send` closures, plus 3 tests (E4c, E4, E5, E6).
- 63532bc `test(listen)`: device-stall test for the backpressure floor (F2).
- 1a766f7 `test(voxxad)`: `cli.rs` (`Args`, `parse_args`, `recognizer`), the `--bias` test (D3) and the loop's `bias()` test (D4).
- ADR-014 (dated note; Decisions 4, 6, 7 and 8 amended in place), ADR-013 (amendment line) and this record: the cadence wording is corrected to the measured 1 to 3 s.

**Mutation checks (each applied by hand, the test run, the file restored):**
- `send(action, total, !operator)` in `gui_sink`: killed by `the_gui_sink_sends_every_loop_action_with_operator_false`.
- `presenter_error(e)` dropped: killed by `a_failed_send_shows_exactly_one_presenter_error_per_action`.
- `other => GuiEvent::Nothing`: killed by `the_gui_sink_emits_what_gui_event_maps_and_nothing_else`.
- F2 (gate on `lag <= HOP`), and separately `caught_up = lag` removed: both killed by `a_device_stall_does_not_close_the_gate_for_the_rest_of_the_session`.
- D3 (`bias_enabled = true` in `cli::recognizer`): killed by `voxxad_biases_whisper_only_with_the_bias_flag`.
- D4 (the loop's `bias()` call removed): killed by `after_every_goto_the_loop_biases_towards_that_slide_and_the_next`.
- The `Event::Window` sink call removed: killed by `every_decoded_hop_is_one_window_line_in_the_session_log`.

**Not done, with reasons:**
- Held words are not flushed to the conductor when the gate closes on silence. There are at most 3 of them, which the conductor drops (its 4-word floor). Handing them on would also move `last_speech` up to 1 s after the room went quiet. They do reach the session log in the `window` line.
- Q4-g, narrowed: the closure in `start_listening_with_state` passes `gui_sink`'s operator flag to `commands::dispatch`. That needs a Tauri `AppHandle`, so a mutation of that single pass-through argument is still not caught by a test.
- The committed fixture `session-pd-hymns.jsonl` is not re-recorded: the conductor's inputs did not change. The exit demo's new session is identical to the fixture on every `hypothesis`, `tick`, `speech` and `action` line; the only addition is the `window` lines.

**Gates (Windows 11, rustc 1.99.1), at 1a766f7 and again on the docs commit that ends this round** (it also corrects "1 to 2 s" to "1 to 3 s" in a `recognizer.rs` comment and a test message): all 7 pass. 137 tests (55 unit + 82 integration; `voxxad_events` 27, `gui_events` 10, `recognizer` 10 including the real-model test, which ran because the model is present). Budgets: everything else 2,284/2,500, voxxad 548/600, recognizer 430/700, conductor 1,176/1,200, GUI 2,951/3,000.

**Exit demo (Whisper Tiny, debug `voxxad`, file speed, `--shadow`, 44.4 s PD WAV: 3 s silence, ag-v1 3.0-15.0 s, 1 s, ag-v2 16.0-26.3 s, 4 s, prayer 30.3-38.4 s, 6 s):**
- `window` `t` (ms): 4000 5000 6000 7000 8000, 10000 … 15000, 17000 … 26000, 31000 … 38000. That is 29 lines, every 1000 ms while the VAD heard speech; the gaps are VAD silence (about 8.0-9.0 s, 14.4-16.6 s, 26.0-30.6 s).
- Stitched `hypothesis` `t`: 6000 8000 10000 11000 14000 17000 18000 20000 22000 23000 25000 32000 34000 35000 36000.
- Actions: goto Amazing Grace/0 at 6.0 s, goto Amazing Grace/1 at 23.0 s, blank at 30.6 s (0.3 s into the prayer). Nothing is shown during the prayer.
- Replay `cmp` is byte-identical on the action lines, and so are the `hypothesis` lines. A second run gave a byte-identical session log apart from the `start` line.
- Wall time: 69 s for 44.4 s of audio.

**Inference per hop (Whisper Tiny, 5 s window, 4-core PC, debug build):**
- Decode alone, from the real-model test: 1.76-1.91 s.
- In `voxxad`, including VAD and conductor time: 1.85-3.97 s, median 2.48 s, over 29 decodes.
- Release builds were not re-measured in this round (see Q4-a).

## 2026-11-13 — Q4 verifier round 2 on `q4/base`
The verifier found three failures in real runs (Whisper Tiny, `--shadow`, file speed). Fixed in new commits, each with a test that fails without it:
- b2b8d0b `fix(conductor)`: the prayer was not blanked after a 2-4 s pause (transcripts spanned only 4 s; the 5 s rule needed a transcript 5 s after the first unmatched one). `Conductor::tick` now blanks when lyrics are showing, a second unmatched transcript came, the first is 5 s old and the VAD still hears speech. Test: `a_short_prayer_blanks_on_a_tick_while_it_is_spoken` (the gap2 transcript times; no blank without the fix).
- c288ef7 `fix(listen)`, then 065b83f: stale words after a pause re-sent goto 0/1. c288ef7 dropped words timed before the pause; the exit-demo re-run showed Whisper Tiny's word times cannot carry that (first word of a window is timed at the window start; new words after a pause were timed seconds early and dropped, an old word timed late slipped through). 065b83f replaces it: the stitcher keeps the words heard across a pause shorter than a window (5 s) and lines the window's old words up by text. Tests: `words_from_before_a_short_pause_are_not_handed_on_again`; `a_short_prayer_after_a_pause_blanks_and_no_slide_is_shown_twice` (real VAD speech: verse 2, 2 s or 4 s, `prayer.wav`; scripted recogniser; exactly goto 0/1 then a blank while the prayer is spoken; the conductor hears a subsequence of the script; replay agrees); `every_decoded_hop_is_one_window_line_in_the_session_log` now ends with a verse after 12 s of silence.
- 613b894 `fix(conductor)`: a matched transcript in `inter_verse_silence` returned a goto to the slide still showing; it now returns `Noop`. A blank still leads to a goto. Test: `singing_on_after_inter_verse_silence_does_not_show_the_slide_again`.
- fcd2934 `fix(voxxad)`: session-log `t` went back after window (and error) lines; the pending speech line is now written before any later line. Test: `the_session_log_t_never_goes_back_across_a_window_or_error_line`.
- 85e57a5 `test(fixtures)`: `session-pd-hymns.jsonl` re-recorded (user decision 3: the stitcher no longer re-sends words after a short pause). It holds window lines; the replay test checks non-decreasing `t`.
- `tests/fixtures/voxxad/prayer.wav` added (the Q2 synthetic-speech prayer, 8.1 s).

**Mutation checks (applied by hand, test run, file restored):** tick rule off: both prayer tests fail. Stitcher always forgets (the old rule): the loop prayer test and the window-line test fail. Stitcher never forgets: the window-line test fails. `Noop` after inter-verse silence removed: the re-show test fails. Old recorder flush rule: the recorder test fails.

**Gates (Windows 11, rustc 1.99.1), at 85e57a5 plus this docs commit:** all 7 pass. 142 tests (55 unit, of them 32 aligner; 87 integration: `voxxad_events` 31, `recognizer` 11 including the real-model test, `dispatch` 12, `gui_events` 10). Budgets: conductor 1,188/1,200, recognizer 432/700, everything else 2,286/2,500, voxxad 548/600, GUI 2,951/3,000. No budget raised.

**Exit demo (Whisper Tiny, debug `voxxad`, file speed, `--shadow`, setlist `tests/fixtures/voxxad/pd-hymns-setlist.json`).** WAVs built from the Q2 PD media:
- service4 (44.4 s: 3 s, ag-v1, 1 s, ag-v2, 4 s, prayer 30.3-38.4 s, 6 s). Window `t`: 4000-8000, 10000-15000, 17000-26000, 31000-38000, every 1000 ms while the VAD heard speech. Stitched hypothesis `t`: 6000 8000 10000 11000 14000 18000 20000 23000 25000 32000 35000 36000. Actions: goto Amazing Grace/0 at 6000, goto Amazing Grace/1 at 25000, blank at 30600 (silence rule, 0.3 s into the prayer).
- service2 (42.4 s, 2 s before the prayer at 28.3 s): the same gotos; blank at 35000 (tick rule, 5 s after the first unmatched transcript at 30000; the prayer's speech runs to about 35.5 s).
- gap2 (verse 2, 2 s, prayer at 13.3 s): goto 0/1 at 3000, blank at 20000 (tick rule; speech to about 20.5 s). The verifier's gap2 run before the fixes had a second goto 0/1 at 15000 and no blank.
- gap4 (verse 2, 4 s, prayer at 15.3 s): goto 0/1 at 3000, blank at 15600 (silence rule).
- In all four: no goto during or after the prayer, no slide shown twice, no word from before a pause handed on again, session-log `t` never decreases, `voxxad --replay` gives byte-identical action lines (`cmp`), and stdout's action lines equal the session log's. A second recording of service4 was identical apart from the `start` line.
- Wall time (debug): 63-67 s for the 44 s services, 36-44 s for the 24-26 s WAVs.

**Inference per hop (Whisper Tiny, 5 s window, 4-core PC, debug build):** 1777-1896 ms per decode (9 hops of the real-model 10 s WAV test, which passed: monotonic timestamps). Release was not re-measured (Q4-a still applies).

**Known limits, not fixed:** the lyrics stay up for the first 5 s of a prayer (`unrecognized_speech_to_blank_secs`, by design; ADR-014 Risks amended). After a pause shorter than 5 s, a repeat of the words just before it can line up with them and be dropped (the stitcher's existing limit within speech). Q4-h is closed by 065b83f.

## 2026-11-13 — Q4 final: Recognizer trait and streaming hop on `q4/base` (head a4bae0e)
Process record: `reviews/2026-11-12-ponytail-q4.md`. Tickets: `reviews/2026-11-12-q4-tickets.md` (Q4-01 … Q4-13; they replace the letters Q4-a … Q4-i used above). Design: ADR-014 (Accepted, with dated notes of 2026-11-12 and 2026-11-13); ADR-013 amended.

**What was built.**
- **Trait** (`src-tauri/src/transcription/recognizer.rs`): `Recognizer { feed(&mut self, &[f32]) -> Vec<Hypothesis>; bias(&mut self, &str); gate(&mut self, bool) {} }` and `Hypothesis { words: Vec<(String, f32, f32)>, end, error }`. Word starts and `end` are absolute stream seconds.
- **Whisper behind it:** `Rolling<D: Decode>` keeps the last 5 s of audio and decodes it at every 1 s hop while the gate is open. `TranscriptionEngine::words` uses `single_segment`, `no_context` and token timestamps; the word text comes from the whole segment (UTF-8 safe), the start from each word's first token. `initial_prompt` comes from `bias()` only when `bias_enabled` is on (off by default; `voxxad --bias`).
- **Hop loop** (`src-tauri/src/listen.rs`): the 5 s batch is gone. Per chunk: tick, mic level, VAD, gate, `feed`.
  - **Gate:** open only when the VAD heard speech in the last second and the loop is at most one hop behind the audio. Behind, hops are skipped, never caught up; at file speed the lag is always 0, so runs are deterministic.
  - **`window` line:** every decoded hop is logged with its whole text (session log only; replay skips it). At file speed that is one line per 1000 ms of speech.
  - **Stitcher:** the words a window shares with earlier windows are lined up by text and dropped; new words are held until there are 4 and then go to the conductor as one `hypothesis` line (every 1-3 s of speech). The words heard are kept across a pause shorter than 5 s.
  - After each goto the loop calls `bias(slide text + next slide text)`.
- **Conductor** (API unchanged; three behaviour fixes for the faster cadence, all recorded in ADR-014): blank after 5 s of unmatched transcripts instead of after two in a row (2bdd2b9); the same rule also on a tick while speech goes on (b2b8d0b); no goto to the slide still showing after inter-verse silence (613b894, closes Q3-08 / #52).
- **GUI** (Q3-02 / #46, closed): `commands::gui_event` is a pure mapping and `commands::gui_sink` forwards it through injected `emit` and `send` closures; 10 tests in `tests/gui_events.rs`. The GUI's only visible change is the cadence: a `transcription` event every 1-3 s of speech instead of every 5 s. `src/`, `index.html` and `stage.html` are untouched.
- **voxxad:** `--bias` (refused with `--replay`); flags moved to `src/bin/voxxad/cli.rs`; the `window` line; the speech line is written before any later line, so session-log `t` never decreases.
- **Fixtures:** `session-pd-hymns.jsonl` re-recorded (user decision 3; last in 85e57a5); `amazing-grace-v2.wav` (10.3 s, the 10 s WAV test) and `prayer.wav` (8.1 s) added; all public-domain text or synthetic speech.
- **Tests:** 142 (55 unit, 32 of them aligner; 87 integration: `voxxad_events` 31, `recognizer` 11 including the real-model 10 s WAV test, `dispatch` 12, `gui_events` 10). Only the real-model test needs `ggml-tiny.bin`, and it returns early without it.

**Gates at a4bae0e (Windows 11, rustc 1.99.1):** all 7 pass, checked by the finisher and by both round-3 verifiers. Budgets: everything else 2,286/2,500; recognizer 432/700 (new row); conductor 1,188/1,200; voxxad 548/600; presenters 1,149/2,000; importers 1,362/1,600; GUI 2,951/3,000. No budget was raised.

**Exit demo** (verifier A, Whisper Tiny, debug `voxxad`, file speed, `--shadow`, the 44.4 s service WAV): `window` lines at 4000-8000, 10000-15000, 17000-26000 and 31000-38000 ms; stitched `hypothesis` lines at 6000 8000 10000 11000 14000 18000 20000 23000 25000 32000 35000 36000; goto Amazing Grace/0 at 6000, goto Amazing Grace/1 at 25000, blank at 30600 (0.3 s into the prayer); nothing shown during the prayer; replay byte-identical on the action lines; the run is byte-identical to the committed fixture after the `start` line. Inference per hop: 1.8-1.9 s (debug, idle PC); release builds are unoptimised on Windows (Q4-01).

**Deviations from the prompt.**
- **Budget (user decision):** `transcription/` and all new recognizer code moved into one new row, "recognizer (transcription/ + recognizer code)", capped at **700** and excluded from "everything else" (which stays at 2,500). It is a recorded deviation from ADR-010 Decision 3, noted in `scripts/loc_budget.py` and ADR-014 Decision 9. The row sits at 432/700.
- **Trait:** a provided `gate` method and the `end` and `error` fields on top of ADR-004's shape (ADR-014 Decision 1).
- **Implemented on `Rolling<D>`,** not directly on `TranscriptionEngine`; `TranscriptionEngine` implements `Decode`. `transcribe` and `TranscriptionResult` were removed.
- **"Hypotheses every second":** met by the `window` line (one per decoded hop); the conductor's `hypothesis` line comes every 1-3 s after stitching. With `--realtime`, `--device` and in the GUI a window is decoded every 2-5 s on the reference PC (the gate skips hops).
- **Schema:** one new session-log-only type, `window` (7 of ADR-001's 8, additive in v1).
- **Conductor:** ADR-014 Decision 10 put conductor changes out of scope; three blank and re-show fixes were made (above). The API did not change.
- **Extras:** `voxxad --bias`; two WAV fixtures.

**Debt (tickets).** Q4-01 release whisper.cpp unoptimised on Windows; Q4-02 a hop costs more than 1 s, so live decodes come every 2-5 s; Q4-03 blank timing unmeasured (lyrics up 5-7 s into a prayer); Q4-04 late advances in a new verse; Q4-05 scoring time per setlist size; Q4-06 stitcher edge cases; Q4-07 word-time clamp tested only with the real model; Q4-08 GUI glue closures untested; Q4-09 no-model path not checkable on Windows; Q4-10 slow debug tests; Q4-11 `--bias` leak and E6 unmeasured; Q4-12 unused VAD utterance buffer; Q4-13 rough word times, not logged.

## 2026-11-13 — Q5: `voxxa-eval` and the first fixtures (ADR-015), merged on `q5/base`
Two lanes built Q5 independently (`q5/10x`, `q5/ponytail`). The comparator chose the ponytail lane as the base: `q5/base` merges `q5/ponytail` (`--no-ff`), then takes grafts from the 10x lane and the ponytail review's fixes as separate commits. Design: ADR-015 (the 10x lane's ADR, with every Decision rewritten to match the merged code). Tickets: `reviews/2026-11-13-q5-tickets.md` (Q5-01 … Q5-05, Q5-07).

**What was built.**
- **`voxxa-eval`** (`src-tauri/src/bin/voxxa-eval/`, a third binary; 469/600 code lines after the verifier fixes):
  - `main.rs`: flags (`--full`, `--record`, `--baseline`), fixture discovery (every folder in `fixtures/recordings`, or folders given as arguments), the `voxxad` beside it as a subprocess, the table, the gate. Replay (default): `voxxad --replay <fixture>/session.jsonl --setlist …`. `--full`: `audio.wav` rebuilt from `audio.json` into the fixture folder (git-ignored), then `voxxad --stdin-audio … --shadow --model tiny --log-dir .` with a temporary working folder; `--record` copies the session log as `session.jsonl` (its `log` path is relative, no user folder). Exit 0 pass, 1 a metric worse than the baseline, 2 an error.
  - `score.rs` (pure, `serde_json` only): `score(truth, actions) -> Metrics` with spans `[t_i − 1000, t_{i+1} − 1000)`; precision, recall, nearest-rank median/p95, false and double advances, worst blank/unblank per row; truth parser (rows checked against the setlist's songs and slide counts; titles in any ASCII case) and action parser; the per-row threshold check; the plain-text table.
  - `audio.rs`: the `audio.json` part list (silences and committed 16 kHz mono 16-bit WAVs, concatenated) and the WAV writer.
  - Why a subprocess: replay and the WAV reader live in the `voxxad` binary, so the library route would copy them (ADR-015 Decision 1).
- **Fixtures** (JSON only): `fixtures/recordings/prayer-then-reprise/` and `prayer-without-pause/`, each with `audio.json`, `setlist.json`, `truth.jsonl` (part start + 100 ms; the measured onset is 120-130 ms) and `session.jsonl` (Whisper Tiny, debug, file speed, `--shadow`). `fixtures/baseline.json` (thresholds), `fixtures/README.md` (running, `truth.jsonl`, exact metric definitions, baseline rules, recording a real fixture with the hand-added first slide and blank rows, privacy) and `fixtures/SOURCES.md` (stand-ins labelled as synthetic speech; real recordings replace them, Q5-01).
- **CI:** step "voxxa-eval (fixtures vs baseline)" in the `check` job (Ubuntu, Windows, macOS), after `cargo test`, `working-directory: src-tauri`, `shell: bash`: `cargo build --bin voxxad --bin voxxa-eval && cargo run --bin voxxa-eval`. No model, no audio. `cargo test` also enforces the gate; the step keeps the table in the CI log.
- **Budget:** `scripts/loc_budget.py` row "voxxa-eval (src/bin/voxxa-eval*)", cap 600, excluded from "everything else" (recorded deviation, ADR-015 Decision 11). No other row changed.
- **Tests:** `src-tauri/tests/voxxa_eval.rs`, 19 tests: hand-computed metric cases (perfect run, missed slide, false advance, double advance, late advance, the span boundary at 11,999 vs 12,500 ms, a blank before anything is shown, blank and unblank timing, an unblank mid-prayer pinned as neither false nor double, an empty action list), nearest-rank percentiles, the total row, the table, the gate (failure lines, missing row, unknown name), the truth and action parsers (including a row outside the setlist), the recipe, and the binary on the committed fixtures (exit 0; exit 1 naming `p95_ms` with a broken scratch threshold).

**Grafts and review fixes on `q5/base`** (each its own commit): truth rows checked against the setlist (10x pattern); `--full` in a temporary folder with `--log-dir .` instead of rewriting the absolute log path (10x); `shell: bash` on the CI step (10x); README recording steps (first slide row, blank rows, setlist format; 10x); the match window documented as the code has it (README, doc comment, ADR); replay vs `SmartConfig` documented (Q5-07); `unblank_ms` threshold 1,500 → 2,000 (the next 500 ms step strictly above the measurement); three new tests; ADR-015 and these records.

**Measured (stand-ins, Whisper Tiny; replay gives the same table).**

| Fixture | Precision | Recall | Latency median / p95 | False / double | Blank | Unblank |
|---|---|---|---|---|---|---|
| prayer-then-reprise | 1.00 | 1.00 | 2,900 / 8,900 ms | 0 / 0 | 200 ms (after a 4 s pause) | 1,500 ms |
| prayer-without-pause | 1.00 | 1.00 | 2,900 / 8,900 ms | 0 / 0 | 6,600 ms into the prayer | (none: the prayer ends the set) |
| total | 1.00 | 1.00 | 2,900 / 8,900 ms | 0 / 0 | 6,600 ms | 1,500 ms |

- Q4-04 measured: the advance into verse 2 comes 8.9 s after it starts (Q6's budget is p95 ≤ 2.5 s).
- Q4-03 measured: with no pause, the blank comes 6.6 s into a prayer.
- From the 10x lane (Q5-04, verified by replay there and re-checked on `q5/base`): verse 1 after an opening prayer is never shown; the conductor keeps the prayer's words in its buffer before a song is committed.

**Deviations.**
- **Budget (user decision):** the new 600-line row, as above.
- **Fixture folder:** `fixtures/recordings/<name>/`, the recording kit's folder, so a kit recording becomes a fixture in place.
- **`truth.jsonl`:** the prompt's `{t_ms, song, slide}` plus `{"t_ms":…,"blank":true}`; `song` may be a title (the kit writes titles); the kit's `event` lines are skipped.
- **`audio.json` recipe** instead of a committed or scripted `audio.wav` (user decision (1)).
- **`--record` and `--baseline`** beyond the prompt, both optional.
- **No GUI, conductor, `voxxad` or library change; no new crates.**

**Debt.** Q5-01 stand-ins are synthetic speech; Q5-02 the kit has no blank key and no first-slide row; Q5-03 `voxxa-eval` may be bundled (with Q3-03); Q5-04 a song after an opening prayer is not shown (conductor, Q6; add the shape as a third fixture then); Q5-05 debug replay takes about 27 s per OS; Q5-07 replay cannot see a `SmartConfig` default change. Known gap (documented, tested): explicit `unblank` actions are not scored as false or double advances.

## 2026-11-13 — Q5 final: `voxxa-eval` and the first fixtures on `q5/base` (head c10e963), merge on hold
Process record: `reviews/2026-11-13-ponytail-q5.md`. Tickets: `reviews/2026-11-13-q5-tickets.md` (Q5-01 … Q5-05, Q5-07 … Q5-12; 11 open). Design: ADR-015 (Accepted; Decision 8 amended at Q5 close). This section corrects the numbers in the section above, which was written at the finish (a0da74d).

**What was built** (as above, with the verifier fixes):
- `voxxa-eval` (`src-tauri/src/bin/voxxa-eval/main.rs`, `score.rs`, `audio.rs`): replay by default, `--full` (Whisper Tiny, `--shadow`, a temporary folder with `--log-dir .`), `--record`, `--baseline`; exit 0 pass, 1 a metric worse than the baseline, 2 an error. It runs the `voxxad` beside it as a subprocess and scores only its `action` lines.
- Verifier fixes in the code: a metric that has a value but no threshold in its row fails the gate (ae3249f; ADR-015 D8 amended), so dropping a threshold cannot switch its gate off; `voxxa-eval` exits 2 when `voxxad` did not run in the mode asked for (0b7df6d: a recogniser `start` line in replay, or none in full mode).
- Fixtures `prayer-then-reprise` and `prayer-without-pause` (JSON only; `audio.wav` rebuilt from `audio.json` and git-ignored); both session logs re-recorded with the final `--full --record` (3efc3d1; only the start line's `log` field changed, now relative).
- CI step "voxxa-eval (fixtures vs baseline)" in the `check` job on Ubuntu, Windows and macOS, `shell: bash`, no model.
- Tests: 168 (55 unit + 113 integration); `tests/voxxa_eval.rs` 26 (15 in the ponytail lane, 19 after the finish, 23 after verifier round 1, 26 after round 2). Every other suite is unchanged from Q4.

**Gates at c10e963 (Windows 11, rustc 1.99.1):** all 7 pass (finisher, and both round-3 verifiers); the CI step exactly as `ci.yml` runs it exits 0; `git grep -lP '[\x00\x0b]'` matches only binaries.

**Budgets:** voxxa-eval **469/600** (new row); everything else 2,286/2,500; voxxad 548/600; recognizer 432/700; conductor 1,188/1,200; presenters 1,149/2,000; importers 1,362/1,600; GUI 2,951/3,000. No other row changed.

**Eval table** (Whisper Tiny full mode and replay give the same numbers; verifier A reproduced it on a fresh clone):

| Fixture | Slides / gotos / hits / missed | Precision | Recall | Median / p95 | False / double | Blank | Unblank |
|---|---|---|---|---|---|---|---|
| prayer-then-reprise | 3 / 3 / 3 / 0 | 1.00 | 1.00 | 2,900 / 8,900 ms | 0 / 0 | 200 ms | 1,500 ms |
| prayer-without-pause | 2 / 2 / 2 / 0 | 1.00 | 1.00 | 2,900 / 8,900 ms | 0 / 0 | 6,600 ms | - |
| total | 5 / 5 / 5 / 0 | 1.00 | 1.00 | 2,900 / 8,900 ms | 0 / 0 | 6,600 ms | 1,500 ms |

Baseline thresholds: precision and recall 1.0, false and double 0, median 3,000, p95 9,000, blank 500 and 7,000 (total 7,000), unblank 2,000. Gate proven locally: `total.p95_ms` 1000 gives `FAIL total: p95_ms is 8900, baseline needs <= 1000`, exit 1; per-fixture breaks give their own FAIL lines and no FAIL total.

**Deviations from the prompt** (all recorded in ADR-015):
- **Budget (user decision 3):** one new row, "voxxa-eval (src/bin/voxxa-eval*)", capped at **600** and excluded from "everything else" (2,500 unchanged). A recorded deviation from ADR-010 Decision 3, noted in `scripts/loc_budget.py` and ADR-015 Decision 11. Measured 469.
- **Fixtures:** stand-ins from the committed synthetic-speech WAVs (user decision 1), in `fixtures/recordings/<name>/`, with an `audio.json` recipe instead of `audio.wav`.
- **CI:** replays committed session logs instead of running `--stdin-audio` (user decision 2); `--full` does that locally.
- **`truth.jsonl`:** adds `{"t_ms":…,"blank":true}`; `song` may be a title; the kit's `event` lines are skipped.
- **Extra flags:** `--record`, `--baseline`.
- **No GUI, conductor, `voxxad`, library or `Cargo.toml` change; no new crates.**

**Verifiers.** Round 1 (a0da74d) and round 2 (e31ddb8) found surviving mutants and two gate gaps; all fixed (7660b26, ae3249f, 0b7df6d, 624acad). **Round 3 at c10e963: verifier A passed, verifier B failed** (70 mutants, 63 killed; one more caught by the mode check and by CI). Open: M65 (Q5-08) and M66 (Q5-09), which block the merge, and M52, M55, M57, M68 (Q5-10). All are test-only fixes.

**History note.** 1b0cc5d committed an empty `.10x/status.md` (an edit script failed after opening the file); c10e963 restores it. History was not rewritten; the net change to `status.md` across both commits is one line.

**Debt.** Q5-01 stand-ins are synthetic speech; Q5-02 the kit has no blank key and no first-slide row; Q5-03 `voxxa-eval` may be bundled (#47); Q5-04 a song after an opening prayer is not shown until its next verse (Q6); Q5-05 debug replay time; Q5-07 replay cannot see a `SmartConfig` default change; Q5-08 … Q5-10 verifier B's survivors; Q5-11 scorer edge cases (unblank, equal `t_ms`, stale baseline rows); Q5-12 wording and FAIL-line rounding.

## 2026-11-13 — Q6 (10x lane, `q6/10x`): ADR-009 minimum, measured before and after
Design: ADR-016 (Accepted, with a measurement amendment). Numbers: `reviews/2026-11-13-q6-before-after.md`. Decision: both lanes measured 733c7e1 at 1.67 false advances per 10 sung songs and p95 11.23 s (stream time at file speed), so the minimum was built.

**What was built**
- `src-tauri/src/aligner/evidence/` (new, 213 code lines, row "conductor evidence (ADR-009 minimum)" capped at 500):
  - `sections.rs`: `Section { kind, slides }`, `SectionKind` (`verse`, `chorus`/`refrain`, `bridge`, `tag`, anything else `other`), `check_sections`.
  - `mod.rs`: `EvidenceConfig` (priors stay 1.0, next 0.9, chorus 0.8, section start 0.6, other 0.4; decay 0.3; threshold 0.35; margin 0.05; `min_dwell_ms` 1500), `tokens`, `score` (the share of the newest words that extend an LCS alignment of the last 12 words with a slide, or, for a slide being entered, that align with its first newest + 4 words) and `Tracker` (window, per-slide evidence, the verse to resume after a chorus, the slide an operator left).
- `aligner/mod.rs` (conductor row 1,188 → 1,174 of 1,200): `Song.sections` (optional, not serialised when empty), `SmartConfig.evidence` (`#[serde(default)]`), `check_setlist` checks labels, `maybe_advance_within_current` replaced by `follow` (one call to `Tracker::decide`; same buffer clear, unmatched reset, `last_advance`, state and goto as before), `lcs_length` generic over tokens, and (Q5-04) song detection on the newest transcript while the screen is blank.
- Untouched: `MachineState` and transitions, `tick`, `blank_hold`, the unmatched-speech blank rules, the re-show rule, `manual_step`, `jump_to_song`, `notify_external_blank`, `best_slide`, `voxxad`, `voxxa-eval`, the recogniser, the GUI, `Cargo.toml` (no new crates). The tracker notices operator moves by itself (the position changed under it), so `manual_step` did not change.
- 10 `Song { .. }` literals in importers, Hymnary and Planning Center gained `sections: Vec::new()` (importers row 1,362 → 1,386).
- Fixtures: `refrain-it-is-well` labelled and re-recorded; new `prayer-before-first-song` (Q5-04's reproduction); `session-pd-hymns.jsonl` re-recorded. Whisper inputs identical in all three re-recordings; only start lines and recorded actions changed.
- Docs: `docs/SETLIST_FORMATS.md` (section labels), `fixtures/README.md`, `fixtures/SOURCES.md`.

**Tests:** `tests/conductor_evidence.rs` (13: repeated chorus labelled and unlabelled, the labelled "next" after a refrain, bridge jump and the unlabelled jump shape, dropped and misheard words, an unrelated transcript mid-verse, operator early step / step back / restart, `min_dwell_ms`, schema round trip, kinds, bad labels, old config defaults, tokens, the two score rules); `tests/conductor_unchanged.rs` (1: a 23-step trace of states, blanks and `manual_step`, produced at 733c7e1 and pinned); `tests/voxxa_eval.rs` totals updated for six fixtures. All 55 unit tests unchanged and passing.

**Eval (replay; full mode equals replay on the two re-recorded fixtures):** total precision 0.93 → 1.00, recall 0.68 → 1.00, false 1 → 0, median 4,120 → 2,310 ms, p95 11,230 → 4,870 ms, unblank 8,490 → 2,490 ms; blank and double unchanged. Rule after: 0 false advances per 10 songs (met), p95 4.87 s (not met; bounded mostly by the recogniser's first transcript of each part).

**Not met: jump-be-thou-my-vision median 900 → 1,200 ms and p95 900 → 5,850 ms**, because its three missed slides are now hit (recall 0.25 → 1.00). Its thresholds were not loosened (user decision 4), so the replay gate, the CI eval step and two `voxxa_eval` tests fail on exactly those two cells. Proposed for the user: jump `median_ms` 1500, `p95_ms` 6000 (ADR-015's rule); with them the gate prints OK.

**Tuning record:** decay × threshold sweep in replay (0.4/0.3/0.2/0.1 × 0.35/0.30): no cell lost precision or recall; 0.3/0.35 chosen (ADR-016 amendment 1). Leading-words term only for slides being entered (amendment 2). Operator exclusion lifted once the room sings the operator's slide (amendment 3).

**Debt / follow-ups:** no importer writes `sections` yet (OpenSong, ChordPro, OpenLyrics carry the labels); `slide_advance_debounce_ms` and `advance_margin` are unused but kept for the wire; ADR-009's next-song candidate and adapter `current()` re-sync are still open; numbers tuned on synthetic speech only (Q5-01); a function-word-heavy 12-word window can still hold the current slide for an extra transcript (jump's return to verse 1).

## 2026-11-13 — Q6 finish on `q6/base` (SDE + Senior Engineer)
- **Merge:** `q6/10x` (ca84cd9) into `q6/base` with `--no-ff` as d92800c. The comparator chose the 10x lane as the base.
- **Review fixes, one commit each:**
  - should-fix 2: the test `a_chorus_of_two_slides_is_followed_through_both_and_on_to_the_next_verse` (It Is Well with its refrain over two slides; sing 0,1,2,3,1,2,4; exactly those gotos). Three mutants fail it: `same_section` always false, `next()` ignoring `same_section`, and `is_start` testing the last slide. The last of these fails no other test. The mutant `is_start` always true survives (Q6-02).
  - nit 4: one log line per move. `[EVIDENCE]` now carries the song index, and the `[CONDUCTOR]` move line is gone. Conductor row 1,174 → 1,173 of 1,200; evidence row 213 → 215 of 500.
- **Ponytail graft:** none (ADR-016 second amendment, item 3).
- **Must-fix 1 (`jump-be-thou-my-vision` thresholds):** pending a user decision. The committed baseline was not loosened. Option (a), 1,500 / 6,000, is checked on a scratch copy: the gate prints OK and `voxxa_eval` passes 26 of 26.
- **Should-fix 3 (the GUI stores the whole `SmartConfig`):** a GUI change needs the user's approval (decision 5), so it is filed as ticket Q6-01 and not committed.
- **Eval:** "before" re-measured on a 733c7e1 export, and "after" on the head. Both match the 10x lane's tables cell for cell (`reviews/2026-11-13-q6-before-after.md`, "Finish on `q6/base`").

## 2026-11-13 — Q6 final: ADR-009 minimum on `q6/base` (head 4edd7f6), merge on hold
Process record: `reviews/2026-11-13-ponytail-q6.md`. Numbers: `reviews/2026-11-13-q6-eval-before-after.md` (summary) and `reviews/2026-11-13-q6-before-after.md` (per hit). Tickets: `reviews/2026-11-13-q6-tickets.md` (11 open: 2 medium, 9 low). Design: ADR-016 (Accepted, three amendments).

**Decision.** Two independent measurements of 733c7e1: 1 false advance over 6 sung songs (1.67 per 10 songs, limit 1) and p95 11.23 s (limit 2.5 s; stream time at file speed, no inference time). The conductor missed both limbs, so ADR-009's minimum was built.

**What was built** (on top of the 10x lane, as above):
- `src-tauri/src/aligner/evidence/` (`mod.rs`, `sections.rs`): optional `sections[].kind`, repeat-aware priors in `SmartConfig.evidence`, word-token scoring on the last 12 words, an accumulator with decay 0.3, threshold 0.35, margin 0.05 and `min_dwell_ms` 1,500. `aligner/mod.rs`: the next-slide check replaced by `follow()`; song detection reads only the newest transcript while blank (Q5-04).
- Untouched: `MachineState`, `tick`, `blank_hold`, `manual_step`, `jump_to_song`, `notify_external_blank`, the conductor's public methods, `Action`, `Input`, event schema v1, the GUI, `voxxad`, `voxxa-eval`, the recogniser, `Cargo.toml`. No new crates, no sockets.
- Fixtures: three synthetic TTS fixtures (733c7e1), `refrain-it-is-well` labelled and re-recorded, `prayer-before-first-song` added (Q5-04's reproduction), `session-pd-hymns.jsonl` re-recorded. Whisper inputs identical in every re-recording.
- After the merge (d92800c): two review fixes (cf1a4c2, e2fd129) and tests for every mutation survivor of verifier rounds 1 and 2 (69795e4, 0dc1e35, b4f3710).

**Tests:** 189 (55 unit + 134 integration; `conductor_evidence` 19, `conductor_unchanged` 2, `voxxa_eval` 26, `voxxad_events` 31). At 4edd7f6, 187 pass and 2 fail: `replay_of_the_committed_fixtures_passes_the_baseline` and `a_broken_per_fixture_threshold_fails_the_gate_while_total_passes`, both on the `jump-be-thou-my-vision` baseline cells.

**Gates at 4edd7f6 (Windows 11, rustc 1.99.1):** 1 npm, 2 fmt, 3 clippy, 5 cargo-deny, 6 loc budget and 7 the `dictat` grep pass. **Gate 4 fails** (the two tests above) and **the CI eval step exits 1** with `FAIL jump-be-thou-my-vision: median_ms is 1200, baseline needs <= 1000` and `FAIL jump-be-thou-my-vision: p95_ms is 5850, baseline needs <= 1000`. `git grep -lP '[\x00\x0b]'` matches only binaries.

**Budgets:** conductor 1,173 / 1,200; conductor evidence (new row, recorded deviation, user decision 3) 215 / 500; everything else 2,288 / 2,500; importers 1,386 / 1,600; voxxad 548 / 600; recognizer 432 / 700; voxxa-eval 469 / 600; presenters 1,149 / 2,000; GUI 2,951 / 3,000. No cap raised.

**Eval (replay; full mode equal):** total precision 0.93 → 1.00, recall 0.68 → 1.00, false 1 → 0, median 4,120 → 2,310 ms, p95 11,230 → 4,870 ms, unblank 8,490 → 2,490 ms; blank and double unchanged. Rule after: 0 false advances per 10 songs (met); p95 4.87 s (not met).

**Not met, waiting on the user:** `jump-be-thou-my-vision` median 900 → 1,200 ms and p95 900 → 5,850 ms (recall 0.25 → 1.00). The log's floor (1,200 and 3,850 ms) means no conductor that follows the jump can meet the 1,000 ms cells. (a) a one-time exception to decision 4 (1,500 / 6,000), or (b) keep `q6/base` out of `main`. Also for the user: the `total` row ended Q6 with blank 7,500 and unblank 2,500 (was 7,000 and 2,000), because the new fixtures' prayer needs them.

**Verifiers:** rounds 1 and 2 failed on mutation survivors, all killed with tests. Round 3 at 4edd7f6: verifier A and verifier B both failed, on the jump cells only; B's two low survivors are Q6-04 and Q6-05.

**Debt.** Q6-01 GUI stores the whole `SmartConfig`; Q6-03 p95 still 4.87 s; Q6-04/05 test gaps; Q6-06 no importer writes sections; Q6-07/08/09 fixture notes, provenance and an unused generator path; Q6-10 two unused `SmartConfig` fields; Q6-11 ADR-009's graph-wide tracking; Q6-12 generated-schema line endings.

## 2026-11-18 — Q6 close-out on `q6/base` (final head 97cc21b)
Process record: `reviews/2026-11-13-ponytail-q6.md` §10. Final numbers: `reviews/2026-11-13-q6-eval-before-after.md` §7. Per round: `reviews/2026-11-13-q6-before-after.md`.

**What changed after 4edd7f6** (each commit on its own; no conductor behaviour change at the defaults):
- 85c736c: `fixtures/baseline.json`, jump row 1,500 / 6,000 (the user's decision of 2026-11-18). No other cell.
- Grafts from the ponytail re-run, via the comparator: d2fae8e (tests for `prior_chorus` and the tie-break; closes Q6-04 and Q6-05), 8b866d9 (`tests/conductor_scripted.rs`: its four scenarios and its 27-step trace), 55e46a8 (`fixtures/README.md`: missing start-line config fields take today's defaults), 587d2ad (`decay` clamped to 0..=1, no new code line).
- Gate 5: b7a5382 (zip 9.0.5) and 734b467 (chrono replaced by `time` in diagnostics and `voxxad`; generated_at now ends in `Z`; local-time log names; the 14-day expiry unchanged).
- Test pins from the verifier rounds: 2aea4fd (`LEAD_SLACK`), b402c87 (the operator scenario past the dwell), 0050b32 (the resume slide after a two-slide chorus), d41eb35 (every `EvidenceConfig` value changes a decision), dca4637 (an inner apostrophe joins a word).
- Records: c5ae273, d57f060, 97cc21b.

**Gates at 97cc21b (Windows 11, rustc 1.99.1): all pass.** npm, fmt, clippy `-D warnings`, `cargo test` (201 tests in 21 binaries, 0 failed), cargo-deny (advisories, bans, licences ok), loc budget, the `dictat` grep, and the CI eval step ("OK: no metric is worse"). Only binaries match the control-byte grep.

**Tests:** 201 (56 unit + 145 integration): `conductor_evidence` 25, `conductor_scripted` 5, `conductor_unchanged` 2, `voxxa_eval` 26, `voxxad_events` 31.

**Budgets:** conductor 1,173 / 1,200; conductor evidence 215 / 500; everything else 2,309 / 2,500; importers 1,386 / 1,600; voxxad 552 / 600; recognizer 432 / 700; voxxa-eval 469 / 600; presenters 1,149 / 2,000; GUI 2,951 / 3,000. No cap raised.

**Eval (replay; full mode equal), 733c7e1 → 97cc21b:** precision 0.93 → 1.00, recall 0.68 → 1.00, hits 13 → 21, false advances 1 → 0, median 4,120 → 2,310 ms, p95 11,230 → 4,870 ms, blank 7,280 ms unchanged, unblank 8,490 → 2,490 ms. The rule: 0 false advances per 10 songs (met); p95 4.87 s (not met, Q6-03).

**Verifiers:** the rounds at c5ae273 and d57f060 found gaps (gate 5, `LEAD_SLACK`, a weak operator scenario; then the resume slide, the config values, apostrophes), each closed by the commits above. **Both verifiers passed at 97cc21b.** Verifier B's four non-blocking survivors are Q6-13 and Q6-14.

**Not taken from the ponytail re-run:** its deletion of `slide_advance_debounce_ms` and `advance_margin` (Q6-10, the user's call) and its scoring context for slides being entered (Q6-15).

**Debt.** Q6-01 GUI stores the whole `SmartConfig`; Q6-03 p95 still 4.87 s; Q6-06 no importer writes sections; Q6-07/08/09 fixture notes, provenance and an unused generator path; Q6-10 two unused `SmartConfig` fields; Q6-11 ADR-009's graph-wide tracking; Q6-12 generated-schema line endings; Q6-13/14 operator bookkeeping not fully pinned; Q6-15 the ponytail scoring idea.

**Next:** the orchestrator pushes `q6/base`, opens the PR, gets CI green and merges; then files the 12 open Q6 tickets.

## 2026-11-19 — Q8 (10x lane, `q8/10x`): Simple mode in front of the existing panels (ADR-017)
Base f8500e3. ADR first (42abe5c), then code with tests. No backend change: `src-tauri/` is untouched. Simple mode reads `get_status`, `get_presenter_info` and the existing events, and starts or stops listening by clicking the existing Listen button (`src/simple/simple.js`).

**What was built.**
- `src/simple/logic.js` (pure, Node-testable): `statusLight` (the ADR-017 table, 10 rows, first match wins), `songPosition` (global slide index to song n of N, slide k of m), `testVerdict` (the 20-second test). No DOM, no Tauri.
- `src/simple/simple.js`: the default view (mode switch Off / Songs / Songs + Scripture disabled, the light and one sentence, song and slide, Call for help, Advanced). It polls the two status commands once a second; `machine-state`, `listening-stopped`, `presenter-error` and `slide-advanced` update it at once. It adds "Set-up guide" and "Simple mode" links to the existing header, and re-applies the saved microphone at start (before, only opening Settings applied it).
- `src/simple/firstrun.js`: the first-run flow (device, presenter auto-detect, model, 20-second test), skippable, re-openable from Advanced, remembered under the welcome overlay's own key `voxxa.firstLaunchDone`. It writes the same `localStorage` keys as Settings and Models (`voxxa.audioDevice`, `voxxa.presenterForm`, `voxxa.lastModel`), so the old panels show what the volunteer chose. It never connects the keystroke driver itself.
- **Call for help (Q8): a message, no command.** "Call for help comes in the next update. Until then, call your tech lead and read them the sentence next to the light." `generate_diagnostic_report` was not used because it carries every heard transcript (Q7-08, #102).
- **The Advanced move cost the panels nothing:** `#app` gets `hidden`; the diagnostic modal moves out of `#app` unchanged; `main.js` gains one line (a `voxxa-setlist` DOM event in `loadSetlist`). The welcome overlay (markup, CSS, JS) is deleted: the first-run flow replaces it.
- **Defect found and fixed: the `hidden` attribute did not hide flex boxes.** `main.css` gives `#app`, `.modal-overlay`, `.slide-view`, `.presenter-config`, `.discovered-list`, `.pco-step`, `.song-strip` and the old `.welcome-overlay` `display: flex`, which beats the browser's own `[hidden]` rule. Measured in headless Edge with the new rule removed: `#diag-overlay` hidden yet `display: flex` (a fixed, full-window modal at z-index 900), and the same for `#slide-view`, `#presenter-rest-config` and `#discovered-list`. So the shipped GUI showed the diagnostic modal and the welcome overlay over the window at every start, and every presenter form at once. Nobody saw it: Q2 clicked through CDP, and the founder's run is still open. One rule in `src/simple/simple.css` (`[hidden] { display: none !important; }`) makes the attribute win everywhere. The Q8 browser test checks that the modal is hidden by default and opens on its button.

**Budgets** (`scripts/loc_budget.py`, tokei 15): new recorded row "Simple mode (src/simple/*)" **302 / 600** (user decision 2026-11-18, ADR-017 § 5); GUI **2,951 → 2,780 / 3,000** (welcome overlay deleted, 3 lines added for the move). No other row changed, no cap raised, no npm runtime dependency.

**Tests.** `tests/gui/simple_logic.test.mjs` (node:test, 6 tests: every table row, row order, 80 input combinations each give one of four colours, `songPosition`, `testVerdict`). `tests/gui/e2e.mjs` with `tests/gui/mock-tauri.js` (77 checks in headless Edge with a scripted backend; the test server injects the shim, and the test checks the bundle does not contain it). `ci.yml`: "GUI logic tests" on all three OSes, the browser test on Windows. `scripts/qa/simple-mode-real-app.mjs`: the guarded real-app driver (allow-listed clicks only).

**Real app, guarded.** Scratch config outside git (identifier `com.voxxa.qa10x`; `additionalBrowserArgs` with `--remote-debugging-port=9341` on both windows), built with `npm run tauri build -- --no-bundle --config <scratch>`. The startup path was read first: `run()` builds `AudioEngine::new()` (a `Default`, no cpal stream), the VAD, a keystroke controller (no I/O) and the tray. The page calls `list_presenters`, `get_presenter_info`, `set_language` and `load_model` (only with a saved model, and a fresh identifier has none); Simple mode adds `get_status` and `list_audio_devices`. Nothing opens an input stream at startup. 26 of 26 checks passed; the app never listened. App and mock were stopped by PID and the data dir was deleted.

**Gates** (Windows 11, rustc 1.99.1, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`): all pass. (1) `npm ci && npm run build`; (2) `cargo fmt --check`; (3) `cargo clippy --all-targets -- -D warnings`, with and without `--features cli`; (4) `cargo test --features cli` with `VOXXA_REQUIRE_SOCKET_TRACE=1`: 210 passed (56 unit + 154 integration), 1 ignored, 0 failed, unchanged from Q7; (5) `cargo-deny check licenses advisories bans`: ok; (6) `python scripts/loc_budget.py`: all OK; (7) the `dictat` grep prints nothing. The CI eval step: "OK: no metric is worse". `npm run test:gui`: 6/6. `npm run test:gui:e2e`: 77/77. Only binaries match the control-byte grep.

**Deviations.** The 600-line row (recorded). `blank_hold` is amber, not the strategy's red "Lyrics don't match", because no signal tells a wrong setlist from a prayer. "Advanced" reveals the panels instead of opening `voxxa.toml` (there is none). Songs are still loaded in Advanced or in the first-run test step. The model step checks no hash (#9: the GUI cannot hash a file the backend wrote without a new command).

## 2026-11-19 — Q8 finish on `q8/base`
`q8/10x` merged (b4eacca), then the 10x review's fixes and four ponytail grafts, one commit each (3ab4b6c..21b5b77; list and checks in the QA record). Deviation from the review: must-fix 1 said to ignore switch clicks while a toggle is pending, but its own 150 ms check (Songs, then Off) must end stopped, so a click while pending is kept and sent once the first toggle settled (when `get_status` and the Listen button's `active` class both show it); after 3 polls without that, the switch shows the real state and drops the click. Simple mode row 302 → 341 / 600; GUI row 2,780 unchanged; `main.js` and `src-tauri/` unchanged. ADR-017 §§ 1, 2, 4, 6 and Consequences match the code.

## 2026-11-19 — Q8 verifier fixes on `q8/base`
ef84473 row 9 needs a position inside the song (`src/simple/logic.js:22`, `:38`); 3f75c09 and b191945 are test-only (`tests/gui/e2e.mjs`). Simple mode row 341 / 600 unchanged; `src-tauri/`, `main.js`, `index.html` unchanged. ADR-017 row 9 and § 6 updated to match. Checks and gates in the QA record.

## 2026-11-19 — Q8 verifier round 2 on `q8/base`
bb46628 the 20-second test waits for the Listen click to settle and stops what it started, even a late start (`src/simple/firstrun.js:173-218`); 9ef8937 and 808f14b are test-only (`tests/gui/e2e.mjs`: the light's computed colour; `seen()` for clicks and the three controls). Simple mode row 341 → 352 / 600; GUI row 2,780 unchanged; `src-tauri/`, `main.js`, `index.html` unchanged. Known limit: an error toast from elsewhere during the start window would end the wait early; nothing else toasts an error while the guide is open and listening has not started. ADR-017 § 4 (test row) and § 6 updated. Checks and gates in the QA record.

## 2026-11-19 — Q8 final: Simple mode on `q8/base` (head ee431ce), merge on hold
**Head:** `q8/base` @ ee431ce, 24 commits on f8500e3:
- the 10x lane (42abe5c..99fe481), merged as b4eacca;
- the review fixes and ponytail grafts (3ab4b6c..21b5b77) and their records (9e96282);
- the round 1 fixes (ef84473, 3f75c09, b191945) and records (57fafcb);
- the round 2 fixes (bb46628, 9ef8937, 808f14b) and records (ee431ce).

`q8/10x` (99fe481) and `q8/ponytail` (bdc3348) stay local for reference. Process record: `reviews/2026-11-19-ponytail-q8.md`.

**Built:** Simple mode in `src/simple/`:
- `logic.js` is pure: `statusLight` (10 rows), `songPosition` and `testVerdict`.
- `simple.js` holds the view, the switch (one toggle at a time) and Call for help. Call for help is a message at `src/simple/simple.js:24-25` and `:35`, and it calls no command.
- `firstrun.js` holds the guide and the start-up reconnect.
- `simple.css` holds the styles and the global `[hidden]` fix.

Behind it, `#app` is hidden and unchanged. `main.js` gained one line, the welcome overlay was deleted, and `src-tauri/` was not touched.

**Budgets:** GUI 2,780 / 3,000; Simple mode 352 / 600 (a recorded deviation, ADR-017 § 5); every Rust row unchanged; no runtime npm dependency.

**Gates at ee431ce:** all pass (finisher; verifiers A and B). Tests: 210 passed, 1 ignored, with `--features cli`. `test:gui` 6/6. e2e 106/106. The CI eval step: 21/21, "OK: no metric is worse".

**Not done, so the merge is on hold.** Verifier A failed round 3. The guide's key block sits on the overlay box (`src/simple/firstrun.js:31`), so with the focus on the page body, `main.js`'s shortcuts still start or stop listening and open the stage window (ticket Q8-10, medium). The fix is a capture-phase `keydown` listener on `window` while the guide is shown. It costs 1-2 lines in the Simple mode row and needs e2e checks with the focus on `document.body` that fail on ee431ce. Then a verifier confirms. ADR-017 § 1 (line 29) and Consequences (line 111) already describe the fixed behaviour.

**Deviations (all recorded in ADR-017):**
- the 600-line row;
- `blank_hold` is amber, not red (Q8-02);
- Advanced shows the panels, because `voxxa.toml` does not exist;
- Call for help is a message (Q7-08, #102);
- songs are loaded in Advanced (Q8-03);
- the first-run download has no hash check (Q8-06, #9);
- a click on the switch while pending is kept and sent later, not ignored (3ab4b6c).

**Tickets:** 16 open (2 medium, 14 low), `reviews/2026-11-19-q8-tickets.md`. Q8 closes no earlier issue outright; #7 is fixed in part.

**Next:** fix Q8-10 and have a verifier confirm it. Then the orchestrator pushes `q8/base`, opens the draft PR, gets CI green and merges. Then the orchestrator files the tickets, apart from Q8-10 if the fixing commit closes it.

**Q8-10 closed (2026-11-19, orchestrator).** Q8-10 was fixed by the orchestrator in 88aa63b: a capture-phase `keydown` listener on `window` blocks every key while the guide is shown. Four new e2e checks press Space and `s` with the focus on the page body, on step 1 and during the 20-second test. All four fail on the old code (41 passed, 6 failed) and pass with the fix. An independent verifier confirmed it at 88aa63b: 13 shortcut keys were blocked with the focus on the body, the buttons and the select, and the guide's own keyboard controls still work. The old-code mutant and the bubble-phase mutant both fail. The verifier's one survivor, keys blocked even after the guide closes, is killed by fce3e58 ("s reaches main.js again" after Skip; 117 e2e checks). SDE position: ready to merge once CI is green. U6 (the 20-second test) now also passes by keyboard.

## 2026-11-19 — Q9 (10x lane, `q9/10x` from 7797556): Call for help, runbooks, quick-start
**ADR first:** ADR-018 (f105973), then code. ADR-017 is amended (§ 1 Call for help, § 2 runbook column).

**Commits:**
1. f105973: ADR-018.
2. 2c28c15: #102 fix, in its own commit with its test (first code commit).
3. c268b49: docs.
4. b9b6749: GUI.
5. 581d314: backend.
6. fed3e22: `inert` fix.
7. 675c2ac: ADR-017 amendment and the real-app driver.
8. This record.

**Built:**
- **#102:** `listen.rs` logs `Heard N words`, never the text; `voxxa_lib::recent_log` exposes the buffer for the test.
- **`src-tauri/src/help/mod.rs`, four new commands.** No existing command signature or behaviour changed.
  - `help_bundle_preview { storage }` builds three files in memory: the report, the redacted `voxxa.*` settings, and the words of the newest session log's last 120,000 ms. The words file is left out when there is no log.
  - `write_help_bundle { includeWords }` writes the shown files as `voxxa-help-<UTC>.zip` on the Desktop (deflate, `create_new`). Unchecked, the words file is absent.
  - `open_help_email` opens the `mailto:` draft with no recipient (`SUPPORT_EMAIL = ""`), then the zip's folder.
  - `open_runbook { name }` opens one of three runbooks on GitHub.

  Openers go through `tauri-plugin-shell`'s `open` from Rust. `#[allow(deprecated)]`: the plugin points to `tauri-plugin-opener`, which would be a new crate. `zip` and `dirs` are reused, and there is no new crate.
- **`VOXXA_HELP_DIR`** is a QA override: write there, read `<dir>/sessions`, open nothing.
- **`src/simple/help.js`:** the review screen, with each file's name, size and text content; the words file is open, with its checkbox on by default. Then Save, the path, and the e-mail step. While it is shown there is a capture-phase key block, `#simple` is inert, and Escape or Cancel closes it.
- **`statusLight`** returns a runbook on rows 1, 3, 5 and 6, shown as a "What to do" link. No sentence changed.
- **Docs:** `docs/quick-start.md` (58 lines including blanks; one printed page); `docs/runbooks/{no-audio-device,presentation-app-not-reachable,model-missing}.md` (42-50 lines each). Every UI label, message and path was checked against the code (`index.html`, `main.js`, `firstrun.js`, `audio/mod.rs`, `commands/mod.rs:214-221`, `transcription/mod.rs`, `discovery/mod.rs:50-53`).

**Budget (no cap raised, no row added):**

| Row | Before | After | Cap |
|---|---|---|---|
| everything else in src-tauri/src | 2,309 | 2,484 (+175) | 2,500 |
| Simple mode (src/simple/*) | 352 | 433 (+81) | 600 |
| GUI (without src/simple/) | 2,780 | 2,780 (unchanged) | 3,000 |

The first draft of `help/mod.rs` measured 2,571 after rustfmt (over by 71). It was compacted to fit, without dropping any function: one-line constant lists, tuple files, and shorter chains.

**Gates at the finish (Windows, rustc 1.99.1), all pass:**
- `npm ci && npm run build`, fmt, clippy `-D warnings` without and with `cli`;
- `cargo test --features cli`: **218 passed, 1 ignored** (Q8: 210; +8 in `tests/help_bundle.rs`);
- `cargo-deny`, budgets and the dictat grep;
- the CI eval step: 21/21 hits, precision and recall 1.00, 0 false, median 2,310 ms, p95 4,870 ms, unchanged;
- `test:gui` 7/7, e2e **158/158**.

**Deviations:**
- The GUI writes no session log (#53), so the words file exists only where `voxxad` ran. On a GUI-only machine the review says so, and no checkbox is shown.
- "Model missing" is grey, not red, so its link sits on grey row 3.
- The zip is written by the backend (Desktop). The webview passes its `localStorage`, because only the webview can read it.

**Tickets (to file, label `q9`):**

| Ticket | Severity | Description | Where |
|---|---|---|---|
| Q9-01 | low | `SUPPORT_EMAIL` is empty; fill it when a support address exists | `src-tauri/src/help/mod.rs:16` |
| Q9-02 | medium | No words file on GUI-only machines until the GUI writes session logs | #53 |
| Q9-03 | low | Move from the deprecated shell `open` to `tauri-plugin-opener` when the shell plugin drops it | |
| Q9-04 | low | Runbook links need a browser and the internet (GitHub); an offline booth cannot open them. Consider shipping the runbooks with the app | |
| Q9-05 | low | The zip name is in UTC (a 15:27 local save is named `…-2127xx.zip`) | |
| Q9-06 | low | The set-up guide overlay is not `inert` behind: Tab can reach the switch behind it, and Enter then presses it. The same gap was fixed for Call for help in fed3e22 | `src/simple/firstrun.js` |
| Q9-07 | low | The founder's usability run should include Call for help and a red light's "What to do" | Q8-01 |
| Q9-08 | low | The words file may come from an old `voxxad` session; only its header names the date | |

Q9 fixes #102 (close it at merge).

## 2026-11-19 — Q9 finish on `q9/base` (merge of `q9/10x`, grafts and review fixes)
**Merge:** cd28ab5, `git merge --no-ff q9/10x`.

**Commits after the merge, one per graft or fix:**
1. 064c4c8: the OpenSong API key is entered again after every start, in `presentation-app-not-reachable.md`. Graft from the ponytail review, finding 3: the key goes out as `args.password` (`src/main.js:1283-1284`) and is never saved (`src/main.js:1297-1303`).
2. 42ca27f: the same runbook covers a presentation app on another computer: both computers on the same network, and Host set to that computer's address. Graft from the ponytail runbook. The runbook is now 52 lines.
3. 82d24e9: `pub fn runbook_url(name) -> Option<String>` replaces the private `RUNBOOK_URL`, and `open_runbook` uses it. The test checks the exact URL for `no-audio-device` and that `../../evil` and `no-audio-device.md` give `None`. Graft from the ponytail review, nit 7.
4. caa67b1: `recent_words` compares `t` with `end.saturating_sub(120000)`. The new test case (`t` near `u64::MAX`) panicked with "attempt to add with overflow" on the old line. Graft from the ponytail review, nit 9.
5. 9917115: `open_help_email` opens the folder first and the draft second, and returns `Result<(), String>`. A folder error starts with `folder: `, and then the draft is not tried. `help.js`'s fallback message says the folder is open, or that it is not. The mock returns nothing, and e2e checks both failure messages. 10x review should-fix and nit. ADR-018 § 5, § 6 and § 9 are updated.

**Budget:**

| Row | Value | Change |
|---|---|---|
| everything else in src-tauri/src | 2,486 / 2,500 | +2 net: `runbook_url` +1, `open_help_email` +1 |
| Simple mode (src/simple/*) | 436 / 600 | +3, the fallback message |
| GUI (without src/simple/) | 2,780 / 3,000 | unchanged |

No cap was raised and no row was added.

**Gates at the finish (Windows, rustc 1.99.1), all pass:**
- `npm ci && npm run build`, fmt, clippy `-D warnings` without and with `cli`;
- `cargo test --features cli`: 218 passed, 0 failed, 1 ignored. `tests/help_bundle.rs` keeps 8 tests, with more cases in two of them;
- `cargo-deny`, budgets and the dictat grep (prints nothing);
- the CI eval step: 21/21 hits, precision and recall 1.00, 0 false, median 2,310 ms, p95 4,870 ms, unchanged;
- `test:gui` 7/7, and e2e 160/160 (2 new checks).

## 2026-11-19 — Q9 finish on `q9/base`: verifier fixes (redaction, survivors M2b/M5b/M5c, quick-start)

Five verifier failures, each fixed in a new commit with a test that fails without it:

1. 3e3efd7, redaction: `is_secret` caught `key` only at the end of a name and did not know `application_id`, `clientId` or `bearer`. Any name containing `key` is now a secret once `keystroke` is removed from it (the keystroke presenter's profile); `applicationid`, `clientid` and `bearer` join the contains-list. The export test adds `apiKeys`, `privateKeyPem`, `key_id`, `application_id`, `clientId`, `bearer` and `PrivateKey`, nested and at the top level, and keeps `keystroke_profile` and `keystrokeProfile` readable. It failed on the old rule with those five values in the output. ADR-018 § 4 and the security record state the new rule.
2. 5ba1c00, survivors M2b and M5b: the body of `help_bundle_preview` after the report is built is now `help::preview(report, storage, root)` (it sets the pending bundle); the command is three lines of glue. `tests/help_commands.rs` (its own process, because it sets `VOXXA_HELP_DIR` to a temp folder) calls `help::preview` and the real `write_help_bundle` command: the destination holds only `sessions` after the preview, Save unchecked writes a zip with no words file, a second Save is refused ("Press Call for help again"), and a checked box writes it. Mutants run by hand: `include_words || true` in `write_help_bundle` fails it at the unchecked-zip check; a `write_zip` after the pending bundle is set, into the QA folder or into `root`, fails it at the preview check. What is left untested: the three glue lines of `help_bundle_preview` (generating the report and choosing the folder), which need a Tauri `State`. `scripts/qa/call-for-help-real-app.mjs` checks each written zip for the words file's name (5ba1c00) and stores three more placeholder secrets, `application_id`, `clientId` and `apiKeys` (64fc4a0).
3. 708fa62, survivor M5c: the preview test lists the folder before the first `bundle_files` call and after each call. The M5c mutant (a fixed-name `pre.zip` beside the logs) now fails it at the first call.
4. 84ca89c, quick-start: 58 lines and two printed pages became 40 lines on one page. Printed through headless Edge (Letter and A4, 0.4 in margins) in the verifier's GitHub-like 16 px style and its compact 11 pt style: one page each; at 16 px on Letter the content is 969 of 979 px. A test keeps the file at no more than 50 lines of no more than 100 characters.

**Budget:** everything else in src-tauri/src 2,494 / 2,500 (+8: the secret rule +1, `preview` +7 net). Simple mode 436 / 600 and GUI 2,780 / 3,000 unchanged. No cap was raised and no row was added.

**Gates, all pass:** `npm ci && npm run build`; fmt; clippy `-D warnings` without and with `cli`; `cargo test --features cli` 220 passed, 0 failed, 1 ignored (`help_bundle.rs` 9 tests, `help_commands.rs` 1); `cargo-deny`; budgets; the dictat grep prints nothing; the CI eval step 21/21, unchanged; `test:gui` 7/7; e2e 160/160.

**Exit demo, re-taken:** mocked browser (e2e above). The guarded real app (scratch build `com.voxxa.qa9finish`, WebView2 port 9353, `VOXXA_HELP_DIR` a scratch folder; startup opens no audio input: `AudioEngine::start` is reached only from `start_listening`, `commands/mod.rs:229`, which only the Listen toggle invokes, `main.js:700`): 12/12 checks, including both new zip checks. The zips held three and two entries, no placeholder secret (6 values redacted), no slide text, and only the words within the last 2 minutes. Never Listen, the 20-second test, a presenter, the HTTP API or the e-mail and folder step. The app was stopped by PID; `%LOCALAPPDATA%\com.voxxa.qa9finish` and the scratch zips were deleted.

## 2026-11-19 — Q9 finish on `q9/base`: the quick-start's install step (verifier)

- 82ff710: `docs/quick-start.md:3-5` no longer sends the volunteer to the GitHub releases page, which has no release (Q7 user decision: no tag, no GitHub release). It says there is no download page yet: the tech lead gives out the `.msi` or `-setup.exe` installer, built from the repository with `npm install` then `npm run tauri build` (`bundle.targets` "all", `src-tauri/tauri.conf.json:54`). The page is 41 lines. A new test in `tests/help_bundle.rs` fails while the quick-start points to `/releases` (it failed before the fix).
- Not fixed, to ticket (no gh write in this step): `README.md:42` still says "Download from the releases page"; it predates Q9. `docs/index.html` links to `/releases/latest` too.

**Gates, all pass:** `npm ci && npm run build`; fmt; clippy `-D warnings` without and with `cli`; `cargo test --features cli` 221 passed, 0 failed, 1 ignored (`help_bundle.rs` 10 tests); `cargo-deny`; budgets (everything else in src-tauri/src 2,494 / 2,500, Simple mode 436 / 600, GUI 2,780 / 3,000, unchanged); the dictat grep prints nothing; the CI eval step 21/21, no metric worse than the baseline; `test:gui` 7/7; e2e 160/160.

**Exit demo, re-taken:** mocked browser, e2e 160/160. Guarded real app (scratch build `com.voxxa.qa9finish`, port 9353, `VOXXA_HELP_DIR` a scratch folder; startup opens no audio input: `AudioEngine::start` is reached only through `start_listening_with_state`, `commands/mod.rs:229`, from the Listen toggle, `main.js:700`, or the HTTP API, which stays off): 12/12 checks. The first run passed 11/12: the driver was given the long form of the scratch path and the app the 8.3 form, so the folder check compared two spellings of the same folder; the re-run with the app's own spelling passed 12/12. Each zip held three entries (box checked) or two (unchecked), no placeholder secret (6 values redacted), no slide text, no recognised words in the report, and only the words within the last 2 minutes. Never Listen, the 20-second test, a presenter, the HTTP API or the e-mail and folder step. The app was stopped by PID; `%LOCALAPPDATA%\com.voxxa.qa9finish` and the scratch zips were deleted.

## 2026-11-19 — Q9 final: Call for help, runbooks, quick-start on `q9/base` (head 89f4ccb)
**Head:** `q9/base` @ 89f4ccb, 23 commits on 7797556, plus the state commit "state(implementation): Q9 Call for help, runbooks, quick-start":
- the 10x lane (f105973..dadcdbb, ADR-018 first, #102 in the first code commit, 2c28c15), merged as cd28ab5;
- four ponytail grafts (064c4c8, 42ca27f, 82d24e9, caa67b1) and the 10x review's fix (9917115), with records in 8ade143;
- verifier round 1 fixes (3e3efd7, 5ba1c00, 708fa62, 84ca89c) and records (64fc4a0, c0fae68);
- the verifier round 2 fix (82ff710) and its record (89f4ccb).

`q9/10x` (dadcdbb) and `q9/ponytail` (8f87206) stay local for reference. Process record: `reviews/2026-11-19-ponytail-q9.md`.

**Built:**
- **#102 fixed** (2c28c15): `src-tauri/src/listen.rs:182-184` logs `Heard N words`, never the text.
- **`src-tauri/src/help/mod.rs`**, four new commands: `help_bundle_preview` (builds the files in memory as the pending bundle), `write_help_bundle { includeWords }` (writes exactly those files as a new zip on the Desktop; the words file absent when unchecked), `open_help_email` (the zip's folder first, then a `mailto:` draft with the empty `SUPPORT_EMAIL`), `open_runbook` (three names, through `runbook_url`). No existing command changed. `VOXXA_HELP_DIR` sandboxes it for QA and opens nothing.
- **`src/simple/help.js`**, the review screen; `statusLight`'s runbook column and the "What to do" link.
- **Docs:** `docs/quick-start.md` (41 lines, one printed page, kept so by a test) and the three runbooks (42, 45 and 52 lines).

**Budgets:** everything else in `src-tauri/src` 2,309 → **2,494 / 2,500 (6 left)**; Simple mode 352 → **436 / 600**; GUI 2,780 / 3,000 unchanged. No cap raised, no row added, no runtime npm dependency, no new crate.

**Gates at 89f4ccb:** all pass (finisher; verifiers A and B). `cargo test --features cli` (with `VOXXA_REQUIRE_SOCKET_TRACE=1`): 221 passed, 0 failed, 1 ignored (Q8: 210; `help_bundle.rs` 10, `help_commands.rs` 1). `test:gui` 7/7. e2e 160/160. The CI eval step: 21/21 hits, precision and recall 1.00, median 2,310 ms, p95 4,870 ms, "OK: no metric is worse". Only binaries match the control-byte grep.

**Verifier rounds:** round 1 (8ade143) and round 2 (c0fae68) did not pass; each finding was fixed with a test that fails without it. **Round 3 at 89f4ccb: both passed.** Verifier B killed 29 of 30 mutants; the survivor is a Debug-level heard-text line (Q9-11).

**Deviations (recorded in ADR-018):**
- the words file comes only from `voxxad` logs, because the GUI writes none (#53, Q9-02);
- the "model missing" link sits on the grey row 3, because ADR-017 has no red row for it;
- in the real app the bundle was written by calling `write_help_bundle` over CDP, never with Save (the e-mail and folder step is forbidden there);
- the zip name is in UTC (Q9-05);
- the usability script was re-run only for the Call-for-help step (U12) and the "What to do" part of U9.

**Tickets:** 16 open (1 medium, 15 low), `reviews/2026-11-19-q9-tickets.md`, including "Set the support e-mail address" (Q9-01). Q9 fixes #102 (close it at merge) and adds comments to #53, #49, #99, #116, #109, #34, #8 and #121.

**SDE position: ready to merge once CI is green.** Next: the orchestrator pushes `q9/base`, opens the draft PR, gets every CI job green, merges, files the tickets and closes #102. The scratch `voxxa.exe` in `C:/dev/q3-10x-target/release/` carries verifier A's QA identifier (`com.voxxa.qa9va`); never ship it.

## 2026-11-20 — Q9W (10x lane, `q9w/10x` off b154a55): WorshipTools Presenter, found by process, keys guarded, no step across songs
ADR-019 (Accepted, binding) and its Q9W Phase 2 amendment (fdd5f85). The lane resumed after a sign-in timeout: the six commits already on the branch were re-read against ADR-019 and kept; the only leftovers were line-ending-only changes in `src-tauri/gen/schemas/` (and, after the scratch build, `src-tauri/Cargo.toml`), restored with `git checkout`.

**Phase 2 check (fdd5f85).** Every code reference in ADR-019 still matched at b154a55. Two amendments: § 10's number (the new row "discovery (src/discovery/)" capped at 250 over 183 lines; "everything else" down from 2500 to 2317 so its headroom stays 6) and § 2 off Windows (the guard passes there, like the own-window guard).

**Built:**
- **Found by process** (71f3f65). `presenters/keystroke.rs:54` `is_presenter_exe` (name `Presenter` or `Presenter.exe`, or a path ending in it, any case); `:67`/`:100` `process_path`/`process_paths` (`K32EnumProcesses`, `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`, `QueryFullProcessImageNameW`, read-only, kernel32 FFI in the file's existing style, no crate); off Windows both return nothing (`:118`, `:123`). `discovery/mod.rs:43` `presenter_process` turns a process list into the found app (`kind: keystroke`, `keystroke_profile: worship_tools_presenter`, `source: process`, empty host, port 0); `:58` runs it on a blocking thread beside the port probes and mDNS.
- **Guard** (71f3f65). `keystroke.rs:61` `keys_allowed(profile, front_exe)`, pure; `:222` in `tap()` refuses with `FRONT_MSG` (`:49`, "Bring WorshipTools Presenter to the front.") unless the front window's process is Presenter. The own-window guard (`dispatch::refuse_if_focused`) stays.
- **Key map** (71f3f65). `keystroke.rs:164` WorshipTools: Right, Left, no blank. `can_blank` is `keymap().blank.is_some()` (`:245`); `stops_at_song_end()` (`:250`, a new default-false trait method at `presenters/mod.rs:153`) is the per-driver flag.
- **Dispatch** (f386b71, the 6 lines). `dispatch.rs:104-105`: a blank the driver cannot do is skipped for the conductor and refused ("not supported") for the operator. `:145-150`: with the flag, a song change presses nothing, records the new song's first slide (`target - slide`) and returns `Put "<title>" live in Presenter.`. `:173`: `sent.song` is recorded for stepping drivers too. `dispatch::step` (the raw Next/Prev) is untouched.
- **GUI** (7602872). `src/simple/logic.js:11` `AMBER_ASKS`; `:25` shows the two sentences amber, word for word; `:13`/`:18` the blank rows say Voxxa can't clear the screen when `can_blank` is false. `src/simple/firstrun.js:77-80` reconnects any saved keystroke form whose profile is not universal; `:125-129` connects at once when WorshipTools is the only find and says "Found WorshipTools Presenter. It has no remote control, so Voxxa presses its keys for you. Keep WorshipTools Presenter in front during the service."; next to other finds it is a pick. `src/main.js`: Auto-detect fills the key profile and the asks' toasts are info, not error.
- **Docs** (c089b09). Runbook section `docs/runbooks/presentation-app-not-reachable.md:46` (in front, the two amber sentences, F10/F11/F12, not as administrator); `docs/INTEGRATIONS.md:284` (Tier 3, MIDI deferred, `voxxad --presenter keystroke` stays universal).

**Budgets** (`python scripts/loc_budget.py`): presenters 1149 → 1342 / 2000; keystroke.rs 364 / 400; discovery 183 → 210 / 250 (new row); everything else 2311 → **2317 / 2317** (the 6 lines, none left); Simple mode 436 → 450 / 600; GUI 2783 / 3000. No cap raised.

**Gates** (at the records commit, Windows, `CARGO_TARGET_DIR=C:/dev/q3-10x-target`): npm ci + build ok; fmt ok; clippy ok without and with `--features cli`; `cargo test --features cli` 233 passed, 0 failed, 1 ignored (`tests/worshiptools.rs` 7, keystroke unit tests 5 new); cargo-deny ok; budget ok; `dictat` grep empty; CI eval 21/21, "OK: no metric is worse"; `test:gui` 9/9; e2e 176/176.

**Deviations:** `discovery` became `pub mod` in `lib.rs` so `tests/worshiptools.rs` can call `presenter_process` (no new behaviour). The song-change ask travels as the dispatch error (`CtlError::Other`), so it uses the existing `presenter-error` event; Simple mode tells it apart by the exact sentence. A song chip (operator `jump_to_song`) to another song also presses nothing and asks, because it is a song change in dispatch; ADR-019 § 3 names only the raw Next/Prev as unchanged. **The blank rule is shared, so ProPresenter 7 and 6 over WebSocket change too** (added at the base merge, from the ponytail review): their `can_blank` was already false (`presenters/propresenter7_ws.rs:135`). Before Q9W the conductor's blank at a prayer reached `blank()`, came back "not supported" and turned the light red; now it is skipped (no red error), and Simple mode's blank rows say "Voxxa can't clear ProPresenter 7's screen, so the slide stays up." The operator's Blank is still refused as "not supported". Pinned by `src-tauri/tests/dispatch.rs` `pro_presenter_ws_skips_the_conductors_blank_and_refuses_the_operators`. "Other profiles unchanged" in this lane's report meant the other keystroke profiles only.

**SDE position:** done for the lane; the comparator and reviews follow. Live keys in Presenter stay founder checklist M15 and M16.

## 2026-11-20 — Q9W base (`q9w/base`): the 10x lane merged, review fixes and ponytail grafts
`q9w/10x` merged with `--no-ff` (aaca033). Each fix and graft below is a separate commit.

- **Must-fix 1** (705605a). `commands::dispatch` (`src-tauri/src/commands/mod.rs:308-333`) keeps `drive()`'s result and sends `slide-advanced` when it is Ok **or** the song or slide in `sent` moved, then returns the error. The WorshipTools song-change ask (conductor or song chip) now moves the stage, the song strip and Simple mode's song line to the new song. Deviation from the fix as written: it compares `(sent.global, sent.song)`, not the whole `Sent`. The goto drivers' "select …" path may blank first, which changes only `sent.blank`, and that must not show the new slide. Budget: the call site got shorter, so "everything else" is 2316 / 2317. Merging the two `Blank | Unblank if !can_blank` arms was tried. rustfmt spreads the merged arm over 7 lines (2321 / 2317), so the merge was not made. It was not needed. Tests: `tests/worshiptools.rs` `the_song_change_ask_moves_sent_and_the_guards_refusal_does_not` (the ask moves `sent` for the conductor and the chip; the guard's refusal does not) and e2e section 9 (what the GUI shows).
- **Graft 1** (7e5473d). `tests/dispatch.rs:376` pins the shared blank rule for ProPresenter 7 and 6 over WebSocket. The deviation is listed in the lane's record above.
- **Nit 2 and graft 2** (71ab2b5). `src/main.js:560` `stepFailed`: the song chip and Prev/Next show an ADR-019 ask bare, as an info toast, and anything else keeps the red, prefixed toast (GUI 2784 / 3000). The e2e checks that no `.toast-error` appears after each ask. Main.js's error class is `toast-error`, not the graft's `.toast.error`. A delivered slide turns the light green again. In Advanced, the chip's ask and a refused Next are info toasts, and the strip's active chip moves to the new song.
- **Grafts 3 and 4** (38f043d). The runbook explains the red own-window row (nit 6). It also gives the symptom of a missed ask (nit 7), in the runbook and in M16. **Graft 3's fix was changed:** "put it live, then use the song chip" is wrong for this case. Once Voxxa has asked for a song, `sent.song` is that song, so its chip is no song change. Dispatch steps back with Left from the slide Voxxa recorded, and Presenter has just put the song live on its first slide. What Left does there is untested. So the text says to put the song live and click the slide being sung, and not to use the chip for that song. M16 adds checking what Left does on a first slide.
- **ADR-019** (492407a): base-merge amendment. It records the final numbers under § 10 (discovery 210 / 250, everything else 2316 / 2317; no cap raised, 2500 not restored). It also adds the § 3 GUI rule, the § 3 volunteer advice, the shared § 4 rule and the info toasts.

**Residual:** for a song change that lands mid-song, `slide-advanced` carries the conductor's target slide (index and text), while `sent` and the screen are at the song's first slide. The stage is ahead until the next step. That step presses the Rights that close the gap.

## 2026-11-20 — Q9W base (`q9w/base`): verifier fixes
Each code fix has a test that fails without it. Each mutant was re-run against the new test; the lib's mutants were run only with the keystroke test filter, and every test driver records keys.
- **Docs** (e47b2c0). `docs/INTEGRATIONS.md` now says the set-up guide connects Presenter, and Advanced's Auto-detect only lists it: click it, then press Connect. The runbook's key-pressing step covers a found Presenter. Step 5 says the guide connects at once when Presenter is the only app found (`src/simple/firstrun.js:125-129`).
- **Guard call site** (8022bfd, 97279a8). `tap()` calls the pure `guard()` with the front window's executable from an injectable lookup. It sends through an injectable sender, enigo by default (`src-tauri/src/presenters/keystroke.rs`). `the_driver_asks_the_guard_before_every_key` (Windows only; elsewhere tap() skips the guard) connects WorshipTools with explorer.exe in front: next and prev return FRONT_MSG and record no key. With Presenter in front it records Right, Left. Universal with no front window is not checked. It kills `if false`, `!cfg!(windows)` and `let _ = guard(..)`. Every test driver records keys instead of pressing them, which also removes the blank-test hazard.
- **ProPresenter look-alike** (8022bfd, 63b03d6, 97279a8). `ProPresenter.exe` and "ProPresenter" were added to the miss list. The `is_presenter_exe` cases moved to `tests/worshiptools.rs` `presenter_is_found_by_its_process`, run through `presenter_process`. That kills the `ends_with("presenter.exe")` mutant. 8022bfd took keystroke.rs to 432 / 400; 97279a8 brought it back to 396 / 400.
- **Discovery merge** (63b03d6). `discovery::merge(local, mdns, process)` is pure, and `discover_all` returns it. `discovery_keeps_the_process_hit_beside_the_network_hits` kills `let _ = process;`.
- **GUI tell** (4fb1346). `dispatch::tell_gui(ok, before, after)` is used by `commands::dispatch`. `the_song_change_ask_tells_the_gui_and_the_guards_refusal_does_not` drives the way `commands::dispatch` does. It checks Ok → tell, the guard refusal → no tell, the conductor's and the chip's song-change ask → tell, and a blank-only change on a refusal → no tell. It kills `ok` alone and the whole-`Sent` comparison. Budget: to fit "everything else" (2315 / 2317), `drive` records the position in one assignment, and `presentation_is` returns its name check as one match arm. Behaviour is unchanged, and `tests/dispatch.rs` passes.
- **ADR-019**: verifier-fix amendment with the current numbers.

## 2026-11-20 — Q9W base (`q9w/base`): verifier round 2 fixes
Two surviving mutants, each now killed by a new test. Each mutant was re-run against the new test.
- **Advanced → Auto-detect** (d538a4b). The new e2e check is in `tests/gui/e2e.mjs` section 9, at the end. It sets the selects to ProPresenter and universal, sets `__mock.st.found` to the WorshipTools hit, runs Auto-detect and clicks the row. It checks that the row's meta is just "process" (no host:port, `src/main.js:1247`), that the selects read keystroke and `worship_tools_presenter`, and that Connect sends `{kind: "keystroke", keystroke_profile: "worship_tools_presenter"}`. Mutant `gui-advanced-profile-not-set` (`src/main.js:1268` replaced by `void 0;`) fails 2 checks (186 passed, 2 failed). No shipped GUI file changed.
- **Discovery wiring** (7a8a457). `discover_all(timeout)` is `discover_with(timeout, process_paths)`. `discover_with` takes the process list as `fn() -> Vec<String>` (`src-tauri/src/discovery/mod.rs:64-77`). `discovery_runs_the_process_strategy` (`src-tauri/tests/worshiptools.rs`) runs it with a 50 ms budget. It expects exactly one process hit (keystroke, WorshipTools profile) for a fake list holding `C:\Program Files\Presenter\Presenter.exe`, and none for one holding only explorer.exe. The network probes run as in Auto-detect (localhost, plus an mDNS browse of 50 ms). The test counts only process hits, so an app found on the network cannot break it. Mutant `disc-not-wired` (`let _ = process; merge(local, mdns, None)`) fails it. Discovery is 223 / 250.
- **Residual:** `discover_all` passing the real `process_paths` is the one line that is not tested. The real-app demo and M15 cover it (ADR-019, verifier round 2 amendment).

## 2026-11-20 — Q9W final: WorshipTools Presenter found, keys guarded, no step across songs on `q9w/base` (head b0de71b)
**Head:** `q9w/base` @ b0de71b, 23 commits on b154a55 (including the merge), plus the state commit "state(implementation): Q9W WorshipTools Presenter found, keys guarded, no step across songs":
- the 10x lane (fdd5f85..84acaeb; the ADR-019 amendment and the budget row before any code), merged as aaca033;
- the 10x review's must-fix 1 (705605a) and nit 2 (71ab2b5), and four ponytail grafts (7e5473d, 71ab2b5, 38f043d), with the ADR-019 base-merge amendment (492407a) and records (1927856);
- verifier round 1 fixes (e47b2c0, 8022bfd, 63b03d6, 97279a8, 4fb1346) and records (006372c);
- verifier round 2 fixes (d538a4b, 7a8a457) and records (b0de71b).

`q9w/10x` (84acaeb) and `q9w/ponytail` (ee4d431) stay local for reference. Process record: `reviews/2026-11-20-ponytail-q9w.md`.

**Built** (final line numbers):
- **Found by process.** `presenters/keystroke.rs:54` `is_presenter_exe`; `:67`/`:100` `process_path`/`process_paths` (read-only kernel32 FFI; empty off Windows). `discovery/mod.rs:43` `presenter_process` (pure), `:64-77` `discover_all` = `discover_with(timeout, process_paths)`, `:81` `merge` (pure).
- **Guard.** `keystroke.rs:206` `guard(profile, front_exe)` (pure), asked by `tap()` before every key through an injectable front-window lookup and sender (enigo by default); `FRONT_MSG` at `:49`.
- **Key map.** `keystroke.rs:164`: Right, Left, no blank; `can_blank` from the key map (`:268`); `stops_at_song_end()` (`:273`, default false in `presenters/mod.rs`).
- **Dispatch.** `dispatch.rs:110-111` the blank rule (shared by every driver with `can_blank` false); `:151-156` the song-change rule; `:179` `sent.song` recorded for every driver; `:93` `tell_gui`, used by `commands::dispatch` (`commands/mod.rs:308-320`) so the stage and the song strip follow the ask. `dispatch::step` (the raw Next/Prev) is unchanged.
- **GUI.** `src/simple/logic.js:11` `AMBER_ASKS`, `:13` the can't-clear sentence, `:25` the amber row; `src/simple/firstrun.js:77-82` reconnects any non-universal keystroke form, `:125-135` step 2; `src/main.js:560` `stepFailed` and `:877` the loop's toast show the asks as info; Advanced → Auto-detect sets the profile (`:1266-1269`).
- **Docs.** The runbook's WorshipTools section and `docs/INTEGRATIONS.md` Tier 3 (MIDI deferred).

**Budgets** (`python scripts/loc_budget.py`): discovery (new row) **223 / 250**; everything else in `src-tauri/src` **2315 / 2317** (cap lowered from 2500 when discovery moved out; 2 lines left); presenters 1149 → 1374 / 2000 (`keystroke.rs` 396 / 400); GUI 2784 / 3000; Simple mode 436 → 450 / 600. No cap raised, no new crate, no runtime npm dependency.

**Gates at b0de71b:** all pass (finisher; verifiers A and B). `cargo test --features cli` 237 passed, 0 failed, 1 ignored (`tests/worshiptools.rs` 10, `tests/dispatch.rs` 13). `test:gui` 9/9. e2e 188/188. The CI eval step: 21/21 hits, precision and recall 1.00, median 2,310 ms, p95 4,870 ms, "OK: no metric is worse". The control-byte grep matches nothing.

**Verifier rounds:** round 1 (1927856) and round 2 (006372c) did not pass; each surviving mutant got a test that fails under it. **Round 3 at b0de71b: both passed.** Verifier B killed all 35 Rust and 18 GUI mutants.

**Deviations (recorded in ADR-019's amendments and above):** `discovery` is `pub mod`; the ask travels as the dispatch error over `presenter-error`; the song chip to another song also asks; step 2 connects Presenter at once when it is the only find; the guard passes off Windows; the blank rule is shared, so ProPresenter 7 and 6 over WebSocket skip the conductor's blank too; `tell_gui` compares the song and slide, not the whole `Sent`; the volunteer is told to click the slide being sung, not the song chip, after a missed ask.

**Tickets:** 12 open (2 medium, 10 low), `reviews/2026-11-20-q9w-tickets.md`, including "Founder: confirm the F10 unblank key (T3)" (Q9W-02) and the halfway multi-key step (Q9W-01). Q9W fixes #117 (close it at merge) and adds comments to #6, #13, #42, #44, #48, #33 and #39.

**SDE position: ready to merge once CI is green.** Next: the orchestrator pushes `q9w/base`, opens the draft PR, gets every CI job green (the Linux and macOS jobs run the off-Windows stubs for the first time), merges, files the tickets and closes #117; then Q9V. Live keys in Presenter stay founder checklist M15 and M16. The scratch `voxxa.exe` in `C:/dev/q3-10x-target/release/` carries a Q9W QA identifier; never ship it.

## 2026-11-20 — Q9V (10x lane, `q9v/10x` from 84a3966): private See a Victory fixture and the media guard
ADR-019 §§ 7-9 and ADR-015; ADR-019's "Amendment (Q9V)" records the choices below.

**Phase 2 check.** The prompt's references held at 84a3966: `cli/voxxa-eval/main.rs:141` inherited `voxxad`'s stderr, `:146` put its stdout in the failure message, `score.rs:305` quoted a bad line. Three more places could print words: `main.rs:77` (serde's "invalid type" error quotes a setlist value, which may be lyrics), `:101` (`voxxad` error lines, printed whole) and `score.rs:268` (a bad truth line, quoted). R0's `.gitignore:28-41`, `fixtures/README.md` § Private fixtures and `LICENSED_RUNS.md` row 1 were in place; `git ls-files` listed exactly the 15 WAVs and no other media.

**Built** (commits b73a9a9, 7f71681, 5a4bcea, 2584f00):
- **Media guard.** `src-tauri/tests/media_guard.rs`: `refused()` (`:44`, pure) and three tests: the real tree (`:75`, also fails when an allowed WAV is gone), a fake list (`:94`: accented folders, upper- and mixed-case extensions, private paths at the root and nested, an allowlisted name in another folder or case, a new WAV beside the 15) and ci.yml in step (`:141`). `ci.yml` job `media` (`:157`, ubuntu-22.04, bash).
- **Numbers-only `--full`.** `main.rs:150` `voxxad(args, cwd, full)`: stderr null and the exit status only on failure when `full`; `:111` error lines by number; `:80` the setlist error by line and column; `score.rs:269,307` bad truth and `voxxad` lines by number. Replay keeps stderr and stdout on failure. `tests/eval_numbers_only.rs` (`harness = false`, `[[test]]` in `Cargo.toml`): the test binary doubles as a fake `voxxad`; 5 checks.
- **Founder docs.** `fixtures/README.md` "Making the See a Victory fixture", 9 steps: ffmpeg, the BOM-free setlist snippet, `truth.jsonl` by `fixtures/tools/tap-truth.ps1` or by hand, a public-fixture setup check, the `--full` run, the `LICENSED_RUNS.md` row, the pre-commit check. `tap-truth.ps1` fixes #74's two gaps for this route (the first Enter is slide 0; `b` blanks).

**Budgets:** voxxa-eval 469 → **488 / 600**; voxxad 552 / 600 and everything else in src-tauri/src 2315 / 2317, unchanged (no `voxxad` subcommand). No cap raised, no crate added.

**Gates at the records commit's parent (2584f00):** all pass. `cargo test --features cli -j 2`: 240 passed, 0 failed, 1 ignored, plus `eval_numbers_only` 5 checks; fmt; clippy both ways; cargo-deny; budgets; dictat grep empty; the CI eval step 21/21, precision and recall 1.00, median 2,310 ms, p95 4,870 ms, "OK: no metric is worse" (unchanged); the ci.yml media step run locally as written: "286 tracked paths, no media outside the 15"; `test:gui` 9/9; e2e 188/188; control-byte grep empty.

**Deviations:** the CI check is its own job, not a step of `check` (bash 4); truth and `voxxad` bad-line errors and the setlist error are number-only in replay too; a private run exits 1 (no baseline row), documented as a report; the eval files were first edited with a python script fed by a shell heredoc (#56), reviewed by diff before commit.

**Proposed tickets:** guard is name-based (renamed audio, other extensions); lyrics copied out of `fixtures/private/` are not caught; make "media guard" a required check on `main`; `--full` killed mid-run leaves its temporary session log; no `--record` refusal for a private fixture (docs only).

**SDE position: ready for review and the comparator.** Founder checklist item M17 (R0's "M16" for this eval) is proposed in the lane report for the recorder to place.

## 2026-11-20 — Q9V final: private See a Victory fixture and the media guard on `q9v/base` (head be4819b)
**Head:** `q9v/base` @ be4819b, 17 commits on 84a3966 (including the merge), plus the state commit "state(implementation): Q9V media guard, numbers-only eval, private fixture steps":
- the 10x lane (b73a9a9..c5ffb23; see the lane entry above), merged as c847eab, the comparator's base;
- four ponytail grafts: 2b365b8 (runbook and release note: `--full` discards Whisper's log), ddb96b8 (README step 7: what "voxxad failed with exit code: 1" means), 4b53c67 (the `media` job on `ubuntu-latest`), e17fe19 (two look-alike paths in the guard's fine list);
- the 10x review's should-fix 1 (1931c59, the BOM setlist error as printed) and the finisher's 325a467 (README step 6: a `FAIL total` line is normal for one fixture); records a4bd409 (M17 in the handoff);
- verifier round 1 fixes, tests only: 3980585, efa5b7d, 6afd02f; records be4819b.

`q9v/10x` (c5ffb23) and `q9v/ponytail` (ce65275) stay local for reference. Process record: `reviews/2026-11-20-ponytail-q9v.md`.

**Built** (final line numbers):
- **Media guard.** `src-tauri/tests/media_guard.rs`: `refused()` (`:48`, pure), `tracked(root)` (`:85`, `git ls-files -z`), and five tests: accented paths read as written from a temporary repo (`:114`); the real tree (`:131`, also fails when an allowed WAV is no longer tracked); the fake list (`:150`); the ci.yml step run with bash 4 on the real tree and on a temporary repo of 17 planted paths staged as empty-blob index entries, plus no `continue-on-error` (`:261`); the two allowlists in step (`:318`). `ci.yml` job `media` (`:157-199`, `ubuntu-latest`, bash): the 15 exact paths in `declare -A`, `read -d ''` over `git ls-files -z`, `${path,,}`, root and nested `fixtures/private/`, fails when git lists fewer than 100 paths.
- **Numbers-only `--full`.** `cli/voxxa-eval/main.rs:150` `voxxad(args, cwd, full)`: stderr null (`:158`) and the exit status only on failure (`:167`) when `full`; `:111` error lines by number in `--full`; `:80` the setlist error by line and column; `score.rs:269,307` bad truth and `voxxad` lines by number. Replay keeps `voxxad`'s stderr, its stdout on failure and the quoted error lines. `tests/eval_numbers_only.rs` (`harness = false`, a `[[test]]` with `required-features = ["cli"]`): the test binary doubles as a fake `voxxad`; 6 checks.
- **Founder docs.** `fixtures/README.md` § Private fixtures, "Making the See a Victory fixture", 9 steps; `fixtures/tools/tap-truth.ps1`; `fixtures/LICENSED_RUNS.md` points at steps 7-8. Runbook and release note: `--full` discards Whisper's log.
- **ADR-019 "Amendment (Q9V)"** records the choices (own job, exact-path allowlist, number-only errors in both modes, the founder's files, the budget).

**Budgets** (`python scripts/loc_budget.py`): voxxa-eval 469 → **488 / 600**; voxxad 552 / 600, everything else in `src-tauri/src` 2315 / 2317 and discovery 223 / 250, unchanged. No cap raised, no row added, no crate added. The verifier fixes are tests only (not counted).

**Gates:** all pass at 6afd02f (finisher) and at be4819b (verifiers A and B; be4819b changes only `status.md`). `cargo test --features cli` 242 passed, 0 failed, 1 ignored; `media_guard` 5/5 (the CI-step test ran, not skipped); `eval_numbers_only` 6 checks. fmt; clippy with and without `--features cli`; cargo-deny; budgets; dictat grep empty. The CI eval step 21/21, precision and recall 1.00, median 2,310 ms, p95 4,870 ms, "OK: no metric is worse" (unchanged). The ci.yml media step as written: "287 tracked paths", exit 0. `test:gui` 9/9; e2e 188/188. The control-byte grep matches nothing.

**Verifier rounds:** round 1 (a4bd409) did not pass: R2 (the `-z` parsing unproved), C1-C6 (the CI step's own logic untested) and E4c, E4d (replay's error-line quote and stderr unpinned); each got a test that fails under its mutant. **Round 2 at be4819b: both passed.** Verifier B's two minor survivors (an `if:` gate on the job or its step) are Q9V-03.

**Deviations (recorded in ADR-019's Q9V amendment and above):** the CI check is its own job, not a step of the three-OS `check` job; truth, setlist and bad `voxxad`-line errors are number-only in replay too; a private run exits 1 (no baseline row) and is documented as a report; the two allowlist copies are kept (the comparator's ruling); the lane's first edit of the eval files used a python script fed by a shell heredoc (#56), reviewed by diff before commit.

**Tickets:** 10 open (1 medium, 9 low), `reviews/2026-11-20-q9v-tickets.md`. Q9V fixes #105 (Q7-11; close it at merge) and adds comments to #74, #79 and #107.

**SDE position: ready to merge once CI is green.** Next: the orchestrator pushes `q9v/base`, opens the draft PR, gets every CI job green (the `media` job, `eval_numbers_only` and the CI-step test run on GitHub for the first time), merges, files the tickets and closes #105; then Q10. The private eval is founder item M17.

## 2026-11-23 — Q10 (10x lane, `q10/10x` from 68adf2d): operator-initiated updater, strict CSP, draft Windows releases
ADR-020 (new, Accepted on the founder's Q10 decisions of 2026-11-23) and an ADR-008 amendment, committed before any code (2738c00, e1e326e).

**Phase 2 check.** At 68adf2d the updater plugin was initialised (`lib.rs:121`) but never called; its setup only stores config (registry `tauri-plugin-updater-2.14.1/src/lib.rs:268-291`): no startup network call. Without a comparator it installs when `release.version > current` (`src/updater.rs:712-714`), and `semver::Version`'s `Ord` counts build metadata, which semver 2.0 § 10 excludes. `requireSignedVersion` exists in 2.14.1, but the pinned `@tauri-apps/cli` 2.10.1 writes no `version:` into the minisign trusted comment (checked in its native binary), so it stays off (ticket). Tauri's NSIS mode for ADR-008's "per-user" is `currentUser` (there is no `perUser`). The task's "everything else" was 2315 / 2317.

**Built** (commits ea0517c, 990b71b, 7296670, 28293cd, 465fb20, ecd8b06):
- **`src-tauri/src/updater/mod.rs`** (new budget row): `should_update` (`:38`, pure: both sides parse as semver, `cmp_precedence` strictly greater; equal, lower, build-metadata-only and malformed refused), `refused` (`:50`, pure: listening → `Outcome::Listening`, no network), `plugin()` (`:56`, the plugin with `should_update` as default comparator), `check_for_update` (`:92`) and `install_update` (`:108`: refuse, re-check, install only the exact confirmed version `:119`, download, refuse again if listening started, install, `app.restart()` `:132`). 30 s timeout; each check and download counted by `net_stats::record_request`. `Outcome` serialises as `{status: listening | up_to_date | available, ...}`.
- **Wiring** (`lib.rs:17,120,166-167`): `pub mod updater;`, `.plugin(updater::plugin())` in place of the bare builder, two command names. Offset: `conductor` and `smart_config` are built in the `AppState` literal instead of two `let`s (pure values, no behaviour change). `semver = "1"` becomes a direct dependency (already in the lock, 1.0.28).
- **GUI** (GUI row): `src/updates-logic.js` (pure states and sentences), `src/updates.js` (renders the Updates group in Advanced > Settings, `index.html:338`; calls the two commands only on a click), CSS for the sentence. The privacy card now names update checks. Simple mode is unchanged.
- **CSP** (`tauri.conf.json:49`), `devCsp` for Vite; the three inline `style=` attributes removed (`index.html:124`, `main.js` detect bar via CSSOM, model progress bar via a CSS default width).
- **Bundle** (`tauri.conf.json:66-80`): `tsp: true`, `webviewInstallMode` `embedBootstrapper` (silent), `nsis.installMode` `currentUser`; updater `windows.installMode` `passive` (`:88`).
- **Release pipeline:** `build.yml` rewritten (DevOps record); `winget.yml` new; `scripts/release/{updater_manifest,winget_manifest}.py` + `test_release_scripts.py` (stdlib only, 10 tests, run in ci.yml's budgets job); `packaging/winget/` template; `packaging/signpath/artifact-configuration.xml`.
- **Tests:** `tests/updater.rs` (8), `tests/release_config.rs` (9: CSP, updater config, bundle, build.yml and winget.yml invariants), `tests/media_guard.rs` refuses an `if:` on the media job or its step and proves it on planted copies (Q9V-03); `tests/gui/updates_logic.test.mjs` (7); e2e +21 checks.

**Budgets** (`python scripts/loc_budget.py`): **updater (src/updater/) 96 / 150** (new row, ADR-020 § 5); everything else in src-tauri/src 2315 → **2316 / 2317**; GUI 2784 → **2859 / 3000**; Simple mode 450 / 600 unchanged. No cap raised.

**Deviations:** the NSIS value is `currentUser` (Tauri's name for per-user); `timestampUrl` stays `http://timestamp.digicert.com` because DigiCert documents no HTTPS endpoint, with `tsp: true` (RFC 3161 replies are signed by the TSA; the field is used only by Tauri's own `certificateThumbprint` signing, which neither path uses); the Azure `signCommand` now carries the values in an args list (a spawned process does not expand `%VAR%`, so the May scaffold could not have worked); the Windows job no longer uses tauri-action (signing must come before the updater signatures); latest.json is written by one final job. A python heredoc edited `lib.rs` once (#56); reviewed by diff. Three `.pyc` files were committed by mistake in 7296670 and untracked in 28293cd (history not rewritten; `.gitignore` now ignores `__pycache__/`).

**Proposed tickets:** turn on `requireSignedVersion` after a CLI bump that records the signed version; the NSIS installer's inner `voxxa.exe` is unsigned on the SignPath path; pin third-party actions by SHA (Q2-28 still open); `macos-15-intel` is GitHub's last x86_64 image; the "stable" channel of ADR-008 is not built; release notes per version (the draft body is generic).

**SDE position: ready for review and the orchestrator's tag run** (what it must prove: DevOps record).

## 2026-11-23 — Q10 base (`q10/base`): merge of `q10/10x`, grafts and review fixes (code head 0571ea6)
Merged `q10/10x` with `--no-ff` (b5d8df0), then one commit each:
- **19b6991** graft (ponytail review finding 2, Q2-28): every action in `build.yml` and `winget.yml` pinned to a full SHA; `release_actions_are_pinned_to_full_commit_shas`.
- **8319140** graft (ponytail design): the latest.json job is gated on the Windows job's `updater` output; the key is not in its env.
- **d97bc54** graft (ponytail nit): `updater_manifest.py` fails unless the four built platforms have an entry; unknown assets are a `::warning::`; one unittest runs `main()` both ways.
- **e134b6d** SF-3: Azure only with all six values, one `count()` loop for SignPath and Azure; RELEASING.md and SIGNING.md say so. (Its message says the old path would have failed "with a KeyError": wrong, the override step always defines its three values, so it would have signed with empty ones; the fix is the same.)
- **7df6874** SF-2, with the correction: `ReleaseNotFound` is any non-success status in plugin 2.14.1 (`updater.rs:661`), so it is **not** mapped to "up to date"; `updater::check_error` gives it its own sentence; the GUI's internet hint is only for `/^Could not check for updates/`.
- **615a681** nit 5: `Outcome::Available.notes` dropped (no release notes in the GUI are planned).
- **bebe660** SF-1: the rc paragraph in RELEASING.md § 4 and in the draft body.
- **d7ef67d** ADR-020 brought in line with all of the above; ADR-008's amendment still holds.
- **0571ea6** tickets file `reviews/2026-11-23-q10-tickets.md` (Q10-01, Q10-02 from the ponytail lane; Q10-03 to Q10-07 from this lane's proposals). No code for Q10-01/Q10-02.
- **Not applied:** nit 4 (the instance `.version_comparator(...)` in `updater::latest()` duplicates the default that `plugin()` sets, which `updater_builder()` copies, `tauri-plugin-updater` `src/lib.rs:99`). Kept as defence in depth, which the review allowed; ADR-020 § 2 describes both.

**Budgets:** updater **98 / 150**; everything else 2316 / 2317; GUI 2859 / 3000; Simple mode 450 / 600. No cap raised. Exit demo: QA record, "Q10 base".

## 2026-11-23 — Q10 final: operator-initiated updater, strict CSP, draft releases with optional signing on `q10/base` (head f424c74)
**Head:** `q10/base` @ f424c74, 25 commits on 68adf2d (16 on the first-parent line, including the merge), plus the state commit "state(implementation): Q10 signing paths, draft releases, operator-initiated updater, strict CSP":
- the 10x lane (2738c00..5eda044; see the lane entry above), merged as b5d8df0, the comparator's base;
- three grafts and the tickets graft: 19b6991 (every action pinned by SHA), 8319140 (the `latest.json` job learns only `yes`/`no`), d97bc54 (`latest.json` needs all four platforms), 0571ea6 (Q10-01, Q10-02);
- the 10x review's fixes: e134b6d (SF-3, Azure only with all six values), 7df6874 (SF-2, corrected: `ReleaseNotFound` gets its own sentence, never "up to date"), 615a681 (nit 5, `notes` dropped), bebe660 (SF-1, the rc paragraph); d7ef67d (ADR-020 matches); records 7db02a9;
- verifier round 1 fixes: 94d5ac5 (macOS gets each `APPLE_*` only when set), 1244468 (`SIGNING.md`), 833da3c (the listening rule and "never at startup" tested where they are enforced), 6b2ff4e (`default.json` is the only capability); records f424c74.

`q10/10x` (5eda044) and `q10/ponytail` (810c203) stay local for reference. Process record: `reviews/2026-11-23-ponytail-q10.md`. 45 files changed against 68adf2d (+2548 / −126).

**Built** (final line numbers):
- **Updater** (`src-tauri/src/updater/mod.rs`, its own budget row): `should_update` (pure, semver `cmp_precedence`, strictly greater; equal, lower, build-metadata-only and malformed refused), `refused` (pure, listening → `Outcome::Listening`), `check_error` (`ReleaseNotFound` → "No update is published yet, or GitHub did not answer. Try again later."), `plugin()` (the comparator as the plugin's default), `latest()` (the only `.check(`, also sets the comparator on the instance), `check_for_update`, and `install_update` (refuse, re-check, exact confirmed version, download, refuse again if listening started, install, restart). Each check and download is counted by `net_stats`. `Outcome` serialises as `{status, current, version}`.
- **Wiring:** `lib.rs` `pub mod updater;`, `.plugin(updater::plugin())`, two `generate_handler!` names; `semver = "1"` direct (already in the lock). Capabilities unchanged.
- **GUI:** `src/updates-logic.js` (pure states and sentences) and `src/updates.js` (Advanced → Settings → Updates; calls the commands only on a click). The privacy card names update checks. Simple mode has no update control.
- **Config:** strict `csp` and a Vite-only `devCsp`; `tsp: true`; WebView2 `embedBootstrapper` (silent); NSIS `currentUser`; updater `windows.installMode` `passive`; endpoint `releases/latest/download/latest.json`; pubkey unchanged (84F2CD98C608E9C9).
- **Release pipeline:** `build.yml` (draft-only release job, macOS and Linux matrix through tauri-action by `releaseId`, a Windows job through the Tauri CLI with SignPath, Azure or unsigned, the Authenticode check, updater signatures last, winget manifest artifact; one `latest.json` job), `winget.yml`, `scripts/release/` (two scripts, 11 unit tests, run by `ci.yml`'s budgets job), `packaging/winget/`, `packaging/signpath/artifact-configuration.xml`. Every action pinned by SHA.
- **Docs:** `docs/RELEASING.md` (new runbook), `docs/releases/release-body.md` (new), `SIGNING.md`, `docs/signing-policy.md`, `README.md`, `docs/quick-start.md` § 5.
- **Tests:** `tests/updater.rs` 12, `tests/release_config.rs` 11, `tests/capabilities.rs` 3, `tests/media_guard.rs` (Q9V-03), `tests/gui/updates_logic.test.mjs`, e2e +21 checks.

**Budgets** (`python scripts/loc_budget.py` at f424c74): **updater (src/updater/) 98 / 150** (new row, ADR-020 § 5); everything else in src-tauri/src 2315 → **2316 / 2317**; GUI 2784 → **2859 / 3000**; Simple mode 450 / 600. Every other row unchanged. No cap raised; one direct crate edge added (`semver`, already in the tree).

**Gates:** all pass at 6b2ff4e (finisher) and at f424c74 (verifiers A and B; f424c74 changes only records): npm; fmt; clippy with and without `--features cli`; `cargo test --features cli -j 2` **266 passed, 0 failed, 1 ignored**; cargo-deny; budgets; dictat grep empty; the CI eval step 21/21, "OK: no metric is worse" (unchanged); `scripts/release` 11/11; `test:gui` 18/18; e2e 209/209 with zero CSP violations; actionlint 1.7.7 and PyYAML on every workflow; the `media` job unchanged; no raw control bytes.

**Verifier rounds:** round 1 (7db02a9) asked for four fixes (macOS with no Apple secrets; the listening rule and "never at startup" tested where enforced; a second capability file); each got a test that fails without it, and eight mutations were each killed. **Round 2 at f424c74: both passed.** Verifier B killed 27 of 30 mutants; the three survivors are Q10-08.

**Deviations (recorded in ADR-020 and above):** NSIS `currentUser` (Tauri has no `perUser`); `timestampUrl` stays plain http (DigiCert documents no https endpoint; `tsp: true`); the Windows job uses the Tauri CLI, not tauri-action (signing must come before the updater signatures); one job writes `latest.json`; the Azure `signCommand` carries real values; `requireSignedVersion` off (CLI 2.10.1 signs no version; Q10-03); nit 4 not applied (defence in depth). Process slips: one python heredoc on `lib.rs` (#56) and three `.pyc` files committed then untracked, both in the 10x lane.

**Tickets:** 10 open (2 medium, 8 low), `reviews/2026-11-23-q10-tickets.md`. Q10 fixes #8, #10, #142, #148 and #160 (close them at merge) and adds comments to #159, #59, #100 and #134.

**SDE position: ready to merge once CI is green.** Next: the orchestrator pushes `q10/base` (with the `workflow` scope), opens the PR, gets every CI job green, merges, files the tickets and closes the five issues; then tags **`v0.1.0-rc.1`** on `main`'s merge commit, once, which must produce a **draft** pre-release (DevOps record, "Q10 final"). Before any church release, #59 must be fixed: the Windows installers still carry an unoptimised whisper.cpp.

## 2026-11-27/28 — V5a (lanes `v5a/10x` and `v5a/ponytail` off 54d841e; comparator branch `v5a/final` off 3ff5302): the kit skeleton, the guards, the `.txt` importer's sections and credit slide
**Head:** `v5a/final`: eb1d5a6 kit, 4a1fae9 guards, 893fb9e importer (the 10x lane's three commits, cherry-picked clean), 9f260d5 kit text and 85677b7 test pins from the ponytail lane, 397f207 the ponytail record, then the records commit. Records: `reviews/2026-11-28-v5a-comparator.md` (the choice, the grafts, the gates, the scan counts), `reviews/2026-11-27-v5a-10x.md`, `reviews/2026-11-27-ponytail-v5a.md`. Draft PR #193; the comparator merges it when CI is green and tags `kit-v0.1.0` on the merge commit (layout § 4; FA-01 pre-approves V5).

**Choice.** Both lanes built the same importer rule (an identical label → `SectionKind` mapping, the same section coverage, the credit slide in no section; the 10 mechanically converted Rust files byte-identical) and both kits scan at 0 private-term hits in every file. The 10x lane is the base: its kit carries 14 listed, sourced fixes (two regex hits reworded: FS2's answer label and the lab project's name; person-name-shaped placeholders removed from `intake.template.json`; `private-folder.md` rule 7 names the guard that exists now); its `.gitignore` re-includes the voxxad test logs by pattern; its replay test compares every committed setlist's whole JSON (the ADR-016 `refrain` → `chorus` alias normalised) and the action lines of all 7 logs; its three tests sit in one file. The ponytail lane's rows were 3 lines smaller (importers 1,370) and its tests pinned two things the base did not; those pins and two kit sentences were grafted.

**Built**
- **`kit/`** (42 files from the read-only strategy staging draft): `README.md` (+ the FA-47 tier table), `private-folder.md`, 27 templates (`bindings/` 6, `lab/` 1), `prompts/01`–`08`, 5 `skills/*/SKILL.md`. Left out: `templates/congregation-notice.template.md` (FA-70). Fixes to the draft: the 10x record § 5, F1–F14 (lowercase install-folder path, uv 0.13.10 (FA-03), FA-47 approved, FS10 skipped (FA-53), the 500 ms fade (FA-57) in `freeshow.json` and FS12/FS19, the re-anchor wording on the minder card (FA-61), songcheck and kit_check moved to V5b, role placeholders in `intake.template.json`, the README tree, the label and credit sentences in prompt 02 and the song-intake skill, two scan hits removed) plus, from the ponytail lane, the README status paragraph naming the V5b tools and the tag's scope, and the FA-47 approval date in `church-profile.template.json`. The four later-step draft templates (`incident.template.md` V13s, `minder-role-card.md` V18, `repertoire-inventory.template.csv` V17, `rota.template.csv` V18) stay: the brief copies `templates/` whole, each passes every check, and each is marked by step in the README tree.
- **Guards:** `.github/CODEOWNERS` (`/kit/prompts/**`, `/kit/skills/**`, `/kit/templates/bindings/**` → the founder); `.gitignore` + 11 church file names, with `fixtures/recordings/*/truth.jsonl` and `src-tauri/tests/fixtures/voxxad/session-*.jsonl` re-included by path. `git check-ignore --no-index`: 0 of 42 kit files ignored, 13 planted names caught; `git ls-files -ci`: the same 15 allowlisted recordings.
- **Importer** (plan V5 step 9, spec § 4.5, ADR-022 § 7): `src-tauri/src/aligner/mod.rs` gains `Slide.kind: Option<String>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`) and `Slide::new(id, text)`; in `src-tauri/src/importers/txt.rs` `section_label(line) -> Option<SectionKind>` replaces `looks_like_section_label` (`verse`; `chorus` and `refrain`; `bridge`; `tag`; `pre-chorus`, `pre chorus`, `prechorus`, `intro`, `outro`, `ending`, `interlude` → `Other`, the way serde reads `sections[].kind`; the plan's `[UNVERIFIED]` is resolved: every accepted label has a value, so no label is dropped for want of one), and `parse` fills `sections` (a label covers the slides up to the next label; dropped when it covers none; slides before the first label in no section) and sets `kind: Some("credit")` for a slide whose first line starts with `Credit:` (exact case; the slide is in no section and closes the open one: `aligner/evidence/mod.rs` reads section membership for the chorus-end edge, and a never-sung slide must not move it). 20 `Slide { .. }` literals became `Slide::new(..)` (`aligner/mod.rs` tests 8, `hymnary/mod.rs` 2, 7 importers + `planning_center/` 8, `tests/conductor_evidence.rs` 2): a struct literal must name every field, and `kind: None` at each site would have cost about +10 in the conductor row against a share of 3. Tests: `src-tauri/tests/txt_sections.rs` — `txt_section_labels_fill_sections`, `credit_slide_kind_detected`, `old_setlists_replay_unchanged` (TDD in the 10x lane: compile RED, assertion RED on the field-only tree, GREEN); the grafted pins: slides before the first label in no section, a numbered colon label (`Refrain 2:`), an `{id, text}` slide reading back with `kind: None`. `txt.rs`'s 3 unit tests are unchanged.

**Budgets** (tokei 15.0.0): conductor 1,173 → 1,169 / 1,200; importers 1,386 → 1,373 / 1,600; everything else 900 → 894 / 904; no other row changed; no cap changed; no Python row.

**Gates on the final tree:** fmt; clippy with and without `--features cli`; `cargo test --features cli` 271 passed, 0 failed, 1 ignored (268 before); `voxxa-eval` 21 / 21 / 21, "no metric is worse"; `loc_budget.py` exit 0; the `media` job block 417 tracked paths, no media outside the 15 allowed recordings; the lyric-key grep over `kit/**/*.json` empty; lane scan 0 private terms in every file of every commit (regex hits in the allowed classes only; counts per file in the comparator record).

**Deviations and readings** (both lanes agree; the comparator keeps them): `Slide::new` and the literal conversions; the credit slide outside every section, pinned by a test; `kind` is a string, not an enum (V11 may type it); the three tests live in `tests/` (budget), not in `txt.rs`; the four later-step draft templates committed; `VOXXA_FS_KEY` kept upper case (an identifier); `Credit:` matched exactly. Not in V5a: the media-guard and CI job extension, `songcheck.py`, `kit_check.py`, the kit tools row, `fixtures_carry_an_allowed_licence`, the fake second church (V5b, deferred behind the first autonomous Sunday, R17).

**Tech debt:** a `SlideKind` enum when V11 reads `kind`; the other importers still write `sections: Vec::new()`; `fixtures/setlists/pd-hymns.json` is another schema (`{v, songs}`) outside the setlist round-trip test; a setlist written with `refrain` does not round-trip byte for byte (ADR-016's alias, pre-existing); a new public `session-*.jsonl` outside `src-tauri/tests/fixtures/voxxad/` or a `truth.jsonl` outside `fixtures/recordings/` needs its own `.gitignore` negation.

**SDE position: ready to merge once CI is green.** Next: V2 (eval columns), then V8-lite, V13a, V10 mock, V18 slice 1; V8c waits on the founder's probe line; FA-78 open.

## 2026-11-28 — V2 (comparator, `v2/final` off 8df5893; base the ponytail lane): evaluation v2 — the nine columns, `--actions`, `--truth-from-screen`; `--service-report` deferred to V13s (FA-79)
**Head:** `v2/final`: 313f37e eval code and tests (ponytail 92f6d66), 47553a3 prompt 07 (ponytail 699aa38, amended), 9c11ab5 the per-fixture pins, 11cbcdc the 10x graft (5c9ef45, adapted), then the records commit; draft PR #194. Records: `reviews/2026-11-28-v2-comparator.md` (the comparison, the ruling, the gates, the scan), `reviews/2026-11-28-v2-10x.md`, `reviews/2026-11-28-ponytail-v2.md`. Lanes: `v2/10x` 080f126 (589 / 600, the two flags held back), `v2/ponytail` 7264b02 (591 / 600, `--truth-from-screen` shipped). Base: ponytail (scope within the cap, then the definitions; the record § 3).

**Built** (`src-tauri/src/cli/voxxa-eval/`, row 488 → **594 / 600**: `main.rs` 176 → 188, `score.rs` 259 → 353, `audio.rs` 53):
- **Columns** (plan task 2 as extended by the round-3 block), after the eight names in the table, never in `baseline.json`; `NAMES`, `values`, `check` and the eight names' logic untouched. One per-truth-row helper `score::delays` (9 code lines: the first `goto` to the row's cue between the neighbouring rows' times, minus `t_ms`; `None` when never shown) feeds `early_300`, `early_1000`, `tight_300`, `on_time_1500` and the song-start percentiles; `score::screen_time` walks the screen in 50 ms steps from the first truth row to 10 s after the last for `wrong_slide_s` (by slide id; a blank counts as different) and `hidden_mid_song`; `wrong_per_10_songs` is counted in the action loop. `Metrics` gains `signed`, `starts`, `wrong_moves`, `hidden`, `wrong_ms`; `Metrics::v2()` returns the nine values; `V2` is one space-separated name string; `show` and `table` take `timed` (false prints `n/a` for every timing cell).

| Column | Definition |
|---|---|
| `on_time_1500` | share of non-song-start rows with a signed error in [−1,000, +1,500] ms (`-` with none) |
| `tight_300` | share of non-song-start rows within ±300 ms (the spec's "Tight on time") |
| `early_300`, `early_1000` | rows (song starts included) shown more than 0.3 s / 1.0 s before the truth, from the signed error, not the match window |
| `wrong_per_10_songs` | gotos to a slide neither the row being sung at the goto's time nor the next slide row's (a skip of two, a move back, another song's slide), × 10 / song starts |
| `hidden_mid_song` | blanks begun while the truth shows a slide, longer than 1 s; the truth's own blank ends one; never after the last truth row (no song end until V6) |
| `song_start_median_ms`, `song_start_p95_ms` | nearest-rank median and p95 of the song-start rows' signed error |
| `wrong_slide_s` | seconds the shown slide (by id; blank counts) differs from the truth slide, first truth row to 10 s after the last, 50 ms steps |

- **Song start (the comparator's ruling, record § 2.1):** a slide row whose previous truth row is not a slide of the same song: the first row, the row after a blank, a new song. From spec § 2.2 (song starts set apart because the follower re-enters from silence, "≥ 2 s by construction"; the on-time window's early bound presumes an occurrence leading straight into this one; the song performance is the unit) and ADR-022 § 1 and § 4 (the song-start gate). The 10x reading (first slide of each song only) differed after a mid-song blank: total `on_time_1500` 0.29 against 0.25, start median 2900 against 2800. Song performances = song starts (the divisor of `wrong_per_10_songs`). The shares divide by occurrences, missed ones included (both lanes).
- **`--actions <file.jsonl> <fixture dir>`** (task 3; new): the file's `action` lines replace the `voxxad` run; the start-line mode check is skipped; **exactly one fixture dir** (none or several is a usage error, exit 2: the 10x lane's rule, 3 lines grafted); a bad line is named by the file and its line number; an `error` line by its number only (a saved `--full` run may quote heard words, ADR-019 § 7).
- **`--truth-from-screen <session.jsonl>`** (task 7, FA-66): `score::parse_screen` reads only `t` and `slide` from `trace` lines of `kind: screen`, `slide` as the index in the whole setlist (`global` on action lines), ignores every other field (V8c's list can grow) and needs `setlist.json` beside the log; the log's own action lines are scored; header `truth: operator-timed`; `n/a` in median, p95, blank, unblank, `on_time_1500`, `tight_300`, `early_300`, `early_1000` and the song-start cells; the Correct bar prints. No baseline check in this mode.
- **Deferred: `--service-report`** (task 6), its unit test and `fixtures/service-report.example.json`, `fixtures/trend.example.csv`. Both lanes measured the whole V2 scope over the cap (10x 774 / 600 with `report.rs` 93; ponytail about 641 / 600 with the leanest writer about 50) against the prompt's 105-line share; the cap was not raised. **FA-79** (`specs/2026-11-24-founder-action-items.md`, batch 8) carries the options; (c) defer to V13s is recommended; round-3 § V13s task 7 carries the writer; the 10x lane's full implementation stays on its local branch `v2/10x-full-held` (never pushed) and in `reviews/2026-11-28-v2-10x.md` § 6.
- **Docs:** `fixtures/README.md` (the two flags under "Running the eval"; the column table under "Metrics"; from the ponytail lane). `kit/prompts/07-review.md`: one paragraph, the report deferred to V13s pending FA-79, the review reads the `--actions` table meanwhile.
- **Tests** (`src-tauri/tests/voxxa_eval.rs`, 26 → 41): the QA entry.

**Deviations:** three idioms of `main.rs` rewritten for lines, behaviour kept (`mode`, `stderr`, the error-line message; the replay-mode message now ends with " on its line N"); `fixtures/README.md` documented although the scope list does not name it; `kit/skills/voxxa-wav-intake/SKILL.md` not extended (both lanes; the layout spec names a V2 extension, the brief's scope does not); the shortcut in `screen_time` (a blank after the last truth row is never a hide) until truth v2's `song_end` (V6); `wrong_per_10_songs` has no early-hide clause (needs `last_ms`, V6); the plan's "share of non-song-start hits" read as the share of occurrences.

**Tech debt:** `--service-report` (FA-79, V13s task 7); `parse_screen` prefilters lines by two JSON substrings; `--truth-from-screen` wants `setlist.json` beside the log; the wav-intake skill still describes the pre-V2 table; the lanes' shared target directory race is a process line now (`process.md` § 3).

**SDE position: ready to merge once CI is green.** The eight numbers are identical before and after on all seven rows (pinned, with the nine columns, by `replay_of_the_committed_fixtures_passes_the_baseline`); `baseline.json` untouched; no dependency; no other row moved. Next: V8-lite, then V13a, V10 mock, V18 slice 1; V8c waits on the founder's probe line; FA-78 and FA-79 open.

## 2026-11-28 — V8-lite (comparator, `v8l/final` off 82ddbf0; lanes `v8l/10x` f944d55 and `v8l/ponytail` 5e85903): ADR-025 § 2, the per-key position and `position_uncertain`
**Head:** d2eb6b9 (the 10x lane's code and tests, cherry-picked from 7e127b7), 55ac7bd (graft: the song per key, from the ponytail lane's d2f1a53), 21e2638 (graft: the manual step's confirm, from d2f1a53; the hold as a match arm pays for the line), 35209c6 (ADR-025 and the tickets, from the 10x lane's a56c91e), e911cf7 (the two merged with the ponytail's citations and paths), then the records commit. Records: `reviews/2026-11-28-v8-lite-comparator.md` (the rulings § 2, base § 3, grafts § 4, gates § 5, scans § 7), beside `reviews/2026-11-28-v8-lite-10x.md` and `reviews/2026-11-28-ponytail-v8-lite.md`; `reviews/2026-11-28-v8-lite-tickets.md`.

**Rulings from ADR-025 § 2's text (comparator record § 2):** (1) "part-way" = at least one key went; a first key that fails sent nothing and keeps the position certain (the 10x structural rule; the ponytail's compare on `keystroke::FRONT_MSG` was not taken). (2) "no automatic moves" = conductor Gotos; a Blank or Unblank changes no position (a Blank hides, an Unblank shows the slide the app already shows; § 6's "stay blank if any step fails" is V8b's own trailing unblank) and goes through, which also keeps ADR-019 § 4's no-red-error at a prayer on WorshipTools, where the ponytail's arm order would have raised one. (3) The confirm is the operator's own move: the song chip (`drive`, `operator == true`), the raw key with no song active (`step`) and the manual step's Next or Back with a song active, which `commands::manual_step` dispatches as a conductor Goto (`operator == false`, ADR-019 § 3: it must not vouch for a new song) and so must clear for first; the 10x lane lacked this line and its own named confirm (the Next button, the HTTP API's `/next`) was refused. (4) The song moves per key: `step_from` hands the loop a start counted in the target song's slots, so writing only `sent.global` left the pair inconsistent after a lost key and the next run passed the WorshipTools blank twice (the ponytail lane's reading, confirmed by `a_lost_key_in_a_song_change_keeps_the_blank_count`).

**Base:** the 10x lane (two readings right plus half of the third; the private field makes "nothing else writes it" a compile-time fact; three tests; 20 lines). Grafts from the ponytail lane: the song per key (0 lines: the pair fits the line), the `manual_step` clear (+1 in `commands/`), paid for by the hold as a guarded match arm in `drive` (−1); its lost-raw-step test case; its review file.

**Built** (`src-tauri/src/dispatch.rs` 147 → **166** code lines, `src-tauri/src/commands/mod.rs` 744 → **745**; wiring row 1,288 → **1,308 / 1,438**, +20, the ceiling of ADR-028 amendment 1 § 5 to the line; no other row moved):
- `Sent` gains the **private** field `position_uncertain: bool` (`dispatch.rs:28`) and `impl Sent` (`:31-47`): the one setter `mark_position_uncertain()` (`:35`), the one clearer `confirm_position()` (`:40`), the reader `position_uncertain()` (`:44`). A `Sent { .. }` literal outside the module no longer compiles (two test literals rewritten).
- `UNCERTAIN_MSG` (`:52`): "a key failed part-way: press Next or Back to confirm the slide".
- `drive`: the hold is a guarded arm after the Blank and Unblank arms (`:145`): a conductor Goto while the flag is set returns `Err(Other(UNCERTAIN_MSG))` and sends nothing (the focus guard's shape: `commands::dispatch` emits `presenter-error`, voxxad writes its `error` line; `tell_gui` stays false). An operator Goto clears first (`:162-164`); a key that fails part-way sets the flag again.
- The stepping loop (`:206-214`): after each key that went, `(sent.global, sent.song) = (cur + (i + 1) × sign, song)` (`:214`); a key that fails after at least one went calls the setter and returns the error (`:207-211`); a first key that fails sent nothing, so the position stays certain and unchanged (`tests/worshiptools.rs:321-368` pins `sent == before` after the guard's ask).
- `step` (`:248`): the operator's raw key with no song active clears the flag once the key went.
- `commands::manual_step` (`commands/mod.rs:604`): the operator's Next or Back with a song active clears the flag before its conductor-path Goto is dispatched (one line; untestable without an `AppHandle`, read by eye).

**Tests** (`tests/dispatch.rs` 13 → 16, `Fake::fail_key(n)`; `tests/worshiptools.rs` 10 → 11, `Fake::lose_key(n)`): `partial_key_sequence_updates_sent_per_key_and_flags_uncertain` (`:436`: a first key that fails: certain, nothing moved; the 3rd of 4 fails: `["next", "next"]`, `global = Some(2)` = start + 2, `song = Some(1)`, flag set; the next automatic Goto sends nothing; a conductor Blank goes through), `operator_confirm_clears_position_uncertain_and_the_next_goto_is_sent` (`:480`: the song chip's operator Goto clears with one key; a raw step that is itself lost confirms nothing; a raw step that lands clears; the next automatic Goto is sent), `an_uncertain_position_holds_every_driver_until_the_operator_moves` (`:524`: the setter called directly, as V8b's verify will; a goto driver is held; an operator Blank is not a confirm), `a_lost_key_in_a_song_change_keeps_the_blank_count` (`worshiptools.rs:390`: Song A's last slide → Song B, the second Right lost → `(3, 1)`, B's blank in `step_from`'s encoding; held; the operator's Next → `(4, 1)`; B 1 is then one Right). `cargo test --features cli` 286 → **290 passed, 0 failed, 1 ignored** (31 binaries); fmt and clippy both ways clean; eval identical (comparator record § 5).

**Deviations from the briefs:** the lane brief's literal "on a failed key set `position_uncertain`" read as "after a key went" (ruling 1, ADR-025 § 2's "part-way"); the prompt's "a second test that `position_confirmed` clears it" is the operator-confirm test (no such command: nobody could call one). The manual step and the song chip clear before their keys go (the operator's act is the acknowledgement; a part-way failure re-flags), the raw step after its key lands: a Next whose first key is refused leaves the flag clear with the per-key position standing (open point; V14's Resume card is the stronger confirm).

**Tech debt and hand-offs:** the GUI shows `UNCERTAIN_MSG` red until V14 (the Resume card; `AMBER_ASKS`); `tell_gui` tells the GUI the Goto's target after a partial run (V14 draws the flag); a first-key timeout on a network stepping driver is not told apart from a refusal (V8b's verify); a key the app drops without an error counts as landed (V8L-03); no test reaches `commands/mod.rs:604`; `drive`'s `fwd` binding duplicates `delta > 0` (0 lines either way, left as the base wrote it).

**SDE position: ready to merge once CI is green.** Next: V13a, then V10 mock, V18 slice 1; V8c waits on the founder's probe line; FA-78 and FA-79 open.

## V3e, agent half (2026-11-29): the FreeShow probe and verify helper

**Built (`v3e/build` off 17468f8; no Rust, no cargo; nothing run against a real FreeShow or Presenter):** `scripts/lab/freeshow_probe.py` (149 lines; a fixed sequence of `get_shows`, `get_output`, shape A `index_select_slide` for 1, 2, 3, shape B nested for 2, `index: 0`, `id_select_group` with `chorus` and `verse 1`, `next_slide`, `previous_slide`, `restore_output`, each move followed by `get_output`; the request without the key goes first and the probe stops unless it gets 401, FA-55 (a)) and `scripts/lab/freeshow_out.py` (100 lines; `FreeShowOut.goto(index) -> (ok, how)`, 0-based in, 1-based on the wire, show and layout cached from `get_output`, a 50 ms poll up to `timeout_s`, `verified` / `mismatch` / `timeout` / `no_target`, never a retry; `select_show(show_id, layout_id=None)`). Total 249 of 250; no dependency; the helper imports the probe's `post`, `dig` and id test, so the two stay together. Facts: `reviews/2026-11-26-freeshow-source-notes.md` (17 rows re-read at commit `c84386f3`, the HEAD of a shallow clone on 2026-11-29).
**Decisions:** (1) `select_show` takes an optional layout id and sets the cache without sending anything: `get_show` is a text getter, so the layout id cannot be read and comes from the private service file; `name_select_show` is not used (loose match, source notes fact 12). (2) The verify is a poll, not one read, so the lab measures act-to-`verified` (LR1); V8b's driver keeps the binding's one re-read. (3) CI runs the self-tests with `python3` in the `budgets` job (no uv install step, no new action); locally they run with `uv run --no-project`. (4) `goto_scope` in `freeshow.json` becomes `unique_layout`.
**Tests:** both `--self-test` pass (measured, 2026-11-29). **Deviations:** the prompt's `kit/templates/presenter-test-card.md (FS rows)` became the sibling file `presenter-test-card-fs.md` because the long form already holds FS1–FS20 with different FS13 and FS14 (cross-note added). **Left for the founder:** every FS row and LR1 (`reviews/2026-11-29-v3e-freeshow.md` § 3).

## 2026-11-29 — V3 (`v3/build` off 3ef43e6; one build lane, then the review transaction): recognizer settings behind configuration, per-pass timing, the pass-time p95 line

**Built.** `DecoderSettings` (`reuse_state`, `temperature_inc`, `max_tokens`, `n_threads`, `audio_ctx`; default = `false` and four `None`) in `transcription/mod.rs`; `TranscriptionEngine::set_decoder`; `words` takes `&mut self` and keeps one `WhisperState` only under `reuse_state` (a failed pass drops it, `load_model` clears it). `Rolling.pass_ms` times every decoder pass (wall clock, a failed pass too) and `PassTimes::of` gives the session's median, p95 and max by nearest rank; `voxxad` takes the five settings as flags (refused with `--replay`), logs them as `decoder` on the start line, and writes `passes` and `amber` (p95 over `SLOW_PASS_MS` = 1,000 ms) on the stop line. Written fresh: the private tree's `VOXXA_*` switches were never opened.
**Decisions.** (1) **Defaults are whisper.cpp's own**: no setter is called unless a value is set, so every committed log replays unchanged and no fixture is re-recorded (the eight eval numbers are identical, `21 21 21 0 1.00 1.00 2310 4870 0 0 7280 2490`). (2) **Timings:** whisper-rs 0.13.2 exposes no encode or decode time and no fallback count (`whisper_ctx.rs:427-439` has `print_timings` and `reset_timings` only), so those are "not measured" and the per-pass total wall ms is logged; no whisper-rs bump (ADR-021 § 4). (3) **Configuration is the `voxxad` command line**: the repository has no recognizer configuration file, and the GUI uses the defaults; a settings screen is not part of this step. `audio_ctx` is one value per run, beside `--model`. (4) The amber is on the session-end line as numbers (`amber`, `passes`), not a new line type (ADR-001/003: the `trace` kinds are V3b's); V13s's watchdog `slow` is separate. (5) The decision rule is ADR-021 amendment 1 with three EMPTY cells; the founder deferred paste-backs this week, so V3b's code tasks may start before them (orchestrator decision 2026-11-29). (6) The checklist adds a Small row with `--audio-ctx 300` (ADR-021 § 2's 6 s encoder) beside the prompt's (a) and (b).
**Tests** (6 new; 290 → 296, 0 failed, 1 ignored as before): parsing and defaults of every flag and the start line's JSON; bad values refused by flag name; `--replay` refuses the flags; replay ignores the new start and stop keys; nearest-rank pass times; every pass timed; a Tiny model test (skips without the model) that a reused state hears what a fresh one hears. Replay of every committed log: `voxxa-eval` exit 0 against `baseline.json`.
**Budget** (tokei 15.0.0): recognizer 557 → **617 / 825** (+60, the prompt's share to the line; 208 left; V4 40 and V3b's gate 40 remain); voxxad 552 → **573 / 600** (+21; 27 left). **Over-commit to name:** ADR-028's voxxad share table has no V3 line, and its active shares (V12 20, V8b 10, V13s 8, V3b 4 = 42) now exceed the 27 left by 15. No cap is touched. (Review transaction: FA-74 (b) covers only ADR-028's five earlier rows, not voxxad, so the shortfall is **FA-86**, open for the founder.)
**Deviations:** the settings read from the command line, not a file (above); the phase times and the fallback count are not measured (above); `reviews/2026-11-29-v3-decoder.md` § 3 lists a fifth checklist row. **Left for the founder:** the booth rows and the private follower check (`reviews/2026-11-29-v3-decoder.md` §§ 3-4; ADR-021 amendment 1's three cells). Ticket 5 of `reviews/2026-11-29-v3e-tickets.md` (voxxad prints no pass time) is closed by the stop line.
**SDE position: ready to merge once CI is green and the review transaction has run.** Next: V3b's code tasks (they do not wait for the founder's cells), V13a, V8b on the FreeShow go.

## 2026-11-29 — V13a (10x lane, `v13a/10x` off 17468f8): hotkeys F13/F14/F15/F20, the `holding` and `stopped` flags, routes `/pause /resume /panic /state`
**Head:** see the draft PR; records: `reviews/2026-11-29-v13a-10x.md` (built by `path:line`, tests, numbers, deviations § 4), `reviews/2026-11-29-v13a-tickets.md` (V13A-01 … V13A-04). One build lane; **the review transaction (ponytail-review, code review, security review) runs after it on this branch.**

**Built** (wiring row 1,308 → **1,334 / 1,438**, +26 of the ceiling 40: `dispatch.rs` 166 → 178, `commands/mod.rs` 745 → 762, `http_api/mod.rs` 238 → 235; `presenters/hotkeys.rs` new, 58 lines, presenters row 1,396 → **1,455 / 2,000**; no other row moved; no cap raised; no dependency):
- Two private flags on `Sent` beside `position_uncertain` (`dispatch.rs:31`, `:35`), one writer `Sent::follow(op) -> u8` (`:43`; 1 HOLD on, 2 HOLD off, 0 toggle, 3 STOP FOLLOWING, 4 re-arm; the codes are the trace's `kind_code`) and the reader `following()` (`:50`, 0/1/2). One guarded arm in `drive` (`:161`) is the fire-time re-check: every conductor move, a Blank included, is refused with `HELD_MSG` under either flag; operator actions pass and never move a flag. The follower keeps aligning (the loop and the conductor are untouched).
- `commands::set_following(app, op, source)` (`commands/mod.rs:359`): the writer plus the numbers-only `trace` event of `kind: operator`; the re-arm and the key binding happen at Songs start (`:233-234`), the unbind at the loop's end (`:270`); while a flag is set the operator's manual Next and Back are one raw key from the slide on screen, never a slide or song the follower picked (`:605-626`; review transaction fix, `reviews/2026-11-29-ponytail-v13a.md` § 1 #1).
- Keys (`presenters/hotkeys.rs`): F13 Next, F14 Back, F15 HOLD toggle, F20 STOP FOLLOWING through the loaded plugin, bound while Songs is on and unbound when it ends; a taken key shows one sentence; F13 and F14 wait up to 300 ms for physical modifiers to be up or are refused (ADR-024 § 6).
- Routes (`http_api/mod.rs:83-85`, `:215`) behind the existing `check_token`; `/state` rewritten to six numbers (`:122`; `slide` -1 with no song, review fix); the `docs/INTEGRATIONS.md` change (endpoint table, `/state` block, Companion recipe) was reverted by the review transaction (founder direction; FA-59), its text kept in ticket V13A-05.

**Tests** (290 → **298 passed, 0 failed, 1 ignored**): `hold_cancels_pending_moves`, `stop_following_outranks_hold_and_only_the_re_arm_clears_it`, `panic_stops_dispatch_keeps_listening` (`tests/dispatch.rs`, the last over the real `listen::run` loop), `state_route_is_numbers_only`, `the_new_routes_need_the_token_and_stay_on_loopback` (`tests/http_api.rs`), `hotkey_waits_for_modifier_release`, `escape_is_never_registered`, `no_route_or_hotkey_stops_listening` (`tests/hotkeys.rs`). Replay byte-identical (eval exit 0, total `21 21 21 0 1.00 1.00 2310 4870 0 0 7280 2490` and `0.25 0.00 0 0 0.00 0 2800 3900 74.30`).

**Deviations (record § 4):** the key layer sits in the presenters row (the wiring ceiling of 40 cannot hold it: about 95 lines measured for the whole step; V13A-01 asks for a `hotkeys` row at 3 × 58); the operator trace is a Tauri event until V3b's `Event::Trace` exists, so `--shadow` does not yet log operator lines (V13A-02); `/state`'s old text fields are gone; F13 is registered (ADR-024 § 6 lists it); a stale uncommitted draft of tests from an abandoned attempt was discarded.

**Tech debt and hand-offs:** `HELD_MSG` is one placeholder sentence (FA-62's two need slide numbers, V14); `index.html:350` lists the old endpoints (GUI 0 here); the re-arm clears at every Songs start until V13s adds the health gate; HOLD is not cleared by Off then Songs (ADR-034 § 2); the route handlers cannot be run without an `AppHandle`, so the guard and the body are tested apart and the handlers by source.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** Next: V18 slice 2 and V14 (once the approved words exist), V13s; V8c waits on the founder's probe line; FA-78 and FA-79 answered (batch 9).

## 2026-11-29 — V3b, code tasks (`v3b/build` off 808274b; one build lane, then the review transaction): the input chain, the energy gate, the gate-case script, the port plan

**Built.** `src/input/mod.rs` (`InputConfig { gain_db, band_gate_db }` with the limits as constants, `InputChain::process` in place, `Level`, `Biquad`, `cascade`): a gain (clamped to ±60 dB), a 4th-order 100 Hz high-pass (two Butterworth sections; 60 Hz falls at least 17 dB, measured in a test), per second the peak and RMS dBFS, the floor (lowest 100 ms block, down at once, up at most 2 dB/s), the hum share at 60/180/300/420 Hz (Goertzel on whole bins of the 1 s window) and `degraded` with its reason bits (1 floor over -50, 2 hum share over 0.5, 4 band energy before an onset candidate, set by `note_band_before_onset()`). `vad/mod.rs`: `set_band_gate(Option<f32>)`, a 300–4,000 Hz band-pass whose window energy over the level is OR'd with Silero's answer. `listen::run(…, input: Option<InputConfig>, …)`: `None` at both callers; `Trace`, `Event::Trace`; `Kind::Trace` in `events.rs` (session log only, replay skips it). `scripts/lab/onset_gate_cases.py` (13 cases, a reference detector and rules, `--self-test` in CI). Four kit lines. ADR-030 amendment 1's V3b addendum; the V11 port plan; FA-87.
**Decisions.** (1) **No `ListenConfig` exists**, so the brief's field is a `run` parameter; a struct would cost wiring lines for one field. (2) **Default off, nothing passes a config**: replay of every committed log is untouched by construction and by test; the cost is that the product cannot print a `level` line until FA-87 (a flag in `voxxad`, about 11 lines of a row whose shares already exceed it). (3) **The chain configures the gate it is paired with** (`InputChain::new(config, &mut VadEngine)`): one wiring line instead of four. (4) **Levels are measured after the gain, before the high-pass**, so hum shows. (5) **The limits** are inferred from the booth's two numbers (floor -50 = singing -34 − 10 − 6); the hum limit is an opinion; task 4's takes check both. (6) `on_stdout` needed an arm (ADR-003 amendment 1 says it does not); added with `#[rustfmt::skip]` to stay inside the 4-line voxxad share. (7) The level line is stamped with the audio time of the window's end, so `t` = 1,000, 2,000, and so on.
**Tests** (305 → 315, 0 failed, 1 ignored): the seven named, `a_level_line_reports_the_feed_once_per_second`, `a_wild_gain_cannot_poison_the_numbers_or_the_audio`, `a_trace_line_carries_numbers_only`, and the `trace` sample in the round-trip test. Replay: `voxxa-eval` exit 0, total rows unchanged.
**Budget:** input chain 0 → 158 / 600 (estimate 200); wiring 1,334 → 1,347 (13 of 15); recognizer 617 → 637 (20 of 40); voxxad 573 → 576 (3 of 4); everything else 894 → 895. No cap raised.
**Deviations:** V3's decision is not recorded (founder deferred paste-backs; orchestrator-recorded); the start line does not carry level numbers (no config reaches `voxxad`; the first `level` line is at t = 1,000); one `#[allow(clippy::too_many_arguments)]`. **Left for the founder:** tasks 3, 4, 5, 8 (`reviews/2026-11-29-v3b-onset.md`), FA-87.
**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** Next: V11 reads the port plan; V13s reads FA-87's answer.

## 2026-12-01 — V8b (`v8b/build` off a4e1cb3; one build lane per FA-80, then the review transaction): FreeShow driver v2 (ADR-032)
**Head:** see the draft PR; records: `reviews/2026-12-01-v8b-freeshow.md` (built by `path:line`, tests, gates, deviations § 4, the founder's contract checklist § 6), `reviews/2026-12-01-v8b-tickets.md` (W1 and V3e ticket 2 closed; V8B-WATCH, V8B-TRACE, V8B-SELECT-LAYOUT, V8B-PREREAD, V8B-OUTPUT-ID, V8B-PASSWORD-STORE, the Q13 fixture). ADR-032 Accepted at the Phase 2 check with the founder's answers recorded and the 1.6.7 facts in its status note.

**Built** (presenters 1,397 → **1,547 / 1,942**, +150 of the 150 share: `freeshow.rs` 128 → 269 / 400, `mod.rs` +7, two other drivers +1 each for the new state field; wiring 1,348 → **1,373 / 1,438**, +25 of the ceiling 30: `dispatch.rs` 178 → 199, `commands/mod.rs` 763 → 767; conductor 1,169 → **1,177 / 1,200** (+8, `Conductor::bound`, FA-102; a row the brief did not allocate); voxxad 595 → **597 / 600**; GUI 2,860 → **2,869 / 3,000**; everything else 895 unchanged; no cap moved; no dependency added):
- `src-tauri/src/presenters/freeshow.rs`, rewritten on FreeShow 1.6.7 (tag `v1.6.7`, commit 436d4b6, read in a clean checkout): every body `{"action": …, ...fields}` with the fields at the top level and never a `data` key, from a seven-name send list and never a never-call name (`:50`, `:62`, `:144`); the bearer in `Authorization` only, 401 → `AuthRequired` (`:114`); `get_output` parsed to `(slide.id, slide.layout, slide.index)` and nothing else (`:161`); `goto_slide` reads the output first (V3e ticket 2: another show on the output is an ask, `OTHER_SONG`, never a pull-back), sends `index + 1` naming `showId` and `layoutId`, then one re-read within 750 ms whose mismatch or silence is `CtlError::Unverified("FreeShow shows a different slide.")`, no retry, one numbers-only `[FREESHOW] trace {kind: verify, t_sent, t_ack, result, show_ix, layout_ix, index}` log line (`:180`, `:304`); `select_presentation` maps the setlist title to a show id from `get_shows` at connect (`norm_name` / `title_key`, the same normalisation as `presentation_is`), puts the show's first slide on the output (`index_select_slide {showId, index: 1}`: on 1.6.7 `name_select_show` only opens the editor) and answers `Ok(true)` only when `get_output` returns that id (`:324`); `connect` sends one request without the header and refuses with "FreeShow's API has no password. Set one in Settings → Connections." unless `require_password` is false, then `get_shows` through the id-and-name parser (`:227`); `current_state` is ids and the 0-based index; `Capabilities::FULL`.
- `presenters/mod.rs`: `select_presentation` default `Ok(false)`, `PresenterState.presentation_id`, `PresenterConfig.require_password: Option<bool>` (`None` = true), `CtlError::Unverified`.
- `dispatch.rs`: `norm_name` and `title_key` public; the goto branch calls `select_presentation` on a song change and on the song chip before `presentation_is` (a driver that answers `Ok(false)` keeps the blank-and-ask); an ids-only state trusts the operator as a stateless driver does; a goto's `Unverified` sets `position_uncertain` through V8-lite's one setter and leaves `sent` where it was. `commands/mod.rs`: `require_password` passed through. voxxad: the password from `VOXXA_FS_KEY`, never the command line. GUI: an API password field in the REST panel for FreeShow only, saved with its form so the launch reconnect works, `AMBER_ASKS` extended.
- Stub `tests/common/freeshow_stub.rs` (`std::net`, the 1.6.7 contract cited line by line), fixtures `tests/fixtures/freeshow/`, 15 tests in `tests/freeshow.rs` and 3 in `tests/dispatch.rs` (the old FreeShow pin replaced by `freeshow_select_presentation_then_goto`).

**Tests** (`cargo test --features cli`, 316 → **333 passed, 0 failed, 1 ignored**): the nine named driver tests, `freeshow_select_presentation_then_goto`, `freeshow_show_list_body_never_written`, `freeshow_operator_song_change_is_asked_not_pulled_back`, `the_stub_ignores_a_nested_body_as_freeshow_does`, `an_unverified_goto_holds_until_the_operator_confirms`; `capabilities_match_implementations` still passes; replay byte-identical (no conductor change; the replay and eval tests green).

**Decisions** (record § 4): (1) select by id through `index_select_slide {showId, index: 1}`, because `name_select_show` never touches the output on 1.6.7; (2) the show and layout read fresh before each jump and an other-show ask instead of a pull-back (V3e ticket 2), at one getter per move; (3) the select is the one body without `layoutId`; (4) the verify trace is a log line (no `Event::Trace` channel from a driver); (5) `--watch` deferred (voxxad 4 lines left); (6) `get_show` never called; (7) the select runs on every song chip; (8) the GUI keeps the FreeShow password with its form (the help bundle redacts it).

**Tech debt and hand-offs:** the verify line's session-log route (V8B-TRACE); `--watch` (V8B-WATCH, with V8c's position source); the pre-read's cost against C1 (V8B-PREREAD); `get_output` without an output id (V8B-OUTPUT-ID); the credential store (V8B-PASSWORD-STORE); V17's layout file lifts `get_show` into the parser; the GUI has no `require_password` control (an expert's connect-call field).

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED live until the founder's V8B-1 … V8B-5 rows. Next: the founder's FreeShow test this week (FA-93); V8c reads `current_state()`; V11 reads the Tier A jump interface (`capabilities().can_goto_slide`, `select_presentation`, `Unverified`).

**FA-102 (2026-12-01 evening, added to the acceptance during the build): bounded moves only.** voxxa moves the presentation only to a slide of the pre-selected, defined set (the loaded setlist's song and its slides) and only on the dispatch's decision from the board's audio; the driver has no timer, no auto-advance, no "next" when unsure. Built: `Conductor::bound(&action)` (`aligner/mod.rs`, +8 in the conductor row, 1,169 → 1,177 / 1,200: the song's slide count as the setlist defines it, 0 for a song outside it); `drive(…, song_slides: Option<usize>)` refuses a Goto at or past it before any request with `slide N is past the song's M slides` and marks the position uncertain; `commands::dispatch` and voxxad's sink read the count under the conductor lock and release it before the move; the FreeShow driver counts the show's active layout once per show through `get_show_layout` (layout refs: ids, indices, flags; no text) and refuses a jump past it before sending (`SHORT_SHOW`, the numbers in the log); the select names only a show matching the setlist's title. Tests 15–18 in the record § 3; FA-102 recorded in `reviews/2026-12-01-v8b-tickets.md` as built in V8b.

## 2026-12-02 — V19b slice 1 (`v19b/build` off 052fe20; one build lane per FA-80, then the review transaction): tokens v2, reduced motion, the circle logo and icons (ADR-037)
**Head:** see the draft PR; record `reviews/2026-12-02-v19b-slice1.md`; tickets closed in `reviews/2026-11-30-v19a-tickets.md` (T-01, T-02, T-05, T-06, T-11 the rule, T-13 the tokens, T-14).

**Built** (GUI 2,869 → **2,809 / 3,000** (−60); Simple mode 450 → **450 / 600** (0); no Rust line; no dependency; caps unchanged):
- `src/styles/main.css`: `:root` on spec § 3.1 with the ring teal `#09c2c7` (FA-81), hex shipped with the OKLCH source on each line, `--surface` and `--text-dim` kept as names (§ 3.3 item 1), `--accent-glow` and `--radius` gone (`--r-surface`), `--success` renamed `--ok`; the one reduced-motion rule (`:28`), `font: inherit` on controls (`:29`), `user-select` on `button` (`:30`), the 2 px ring and its `:focus` fallback (`:31-32`); the 13 motion lines and the 3 keyframes of spec § 7 gone (11 lines and 8 keyframe lines here, 2 and 3 in `stage.css`); the toasts and the edit hint on `--dur-*` / `--ease-*`; every `white` → `--on-accent`; the Listening badge and the active Listen button on the accent; fields on `--border-strong`; the meter ok → warn in two stops; secondary text by colour, never opacity (T-06); the modal and the toasts on `--surface-3` over `--scrim`; `.logo` lays the mark beside the name.
- `src/styles/stage.css`: its own `:root` on tokens v2 (`--stage-bg #040607`, `--stage-text #f1f6f7`, surface, dim, accent, ok, warn, `--stage-on`), no danger token; the state chips solid with dark text (singing ok, pause and blank hold amber, listening the accent); the BLANK pill static, `--stage-text` on `--stage-bg`; the blink and the progress transition gone; labels, meta, the chip and the pill at 14 px; `user-select` and `.stage-next`'s opacity gone.
- `src/simple/simple.css` (0 lines): the switch on `--inset` with concentric buttons (`calc(12 − 4 − 1)` = 7 px), `--on-accent` on the selected mode, the lights on `--idle` / `--warn` / `--ok`, Call for help secondary (`--border-strong` on `--surface`), the first-run and help cards on `--surface-3` over `--scrim`, the select on `--border-strong`, radii on the tokens, the "left out" file by colour.
- `index.html:14`, `src/simple/simple.js:17`: the circle mark (`public/voxxa-logo.png`, 128 × 128 cut from the founder's 6,250 px PNG by `tauri icon`) at 20 and 28 px with the name "voxxa" in type beside it (the mark carries no wordmark); `src-tauri/icons/`: 32x32, 128x128, 128x128@2x, icon.icns, icon.ico, icon.png regenerated, `tray.png` = the 32 px file; `tauri.conf.json` untouched.
- Tests: `tests/gui/tokens.test.mjs` (10 cases on the shipped `:root`, the stage's and Simple mode's rules); `tests/gui/e2e.mjs` section 12 and the stage checks (the rows in the record § 3); `run_mock.test.mjs` pinned to V10's values (the V10 mock keeps V10's look); the e2e's token comparison now reads the overhaul mock; `package.json` `test:gui` +1 file.

**Decisions.** (1) Every rule the slice rewrote is one line (the badge, the Listen states, the toasts, the stage chips); that is where the −60 comes from; untouched rules keep their shape, so the diff stays readable. (2) `--success` → `--ok`: the spec's name, which V14 takes; the e2e's colour probe follows. (3) The stage keeps its own `:root` because `stage.html` loads only `stage.css`; same values, `--stage-on` for chip text, no red. (4) The current-slide card lost its accent tint (no `color-mix()` on the 10.15 floor); the accent border marks it. (5) The BLANK pill is `--stage-text` on `--stage-bg`, not amber: the hold chip beside it is amber already and two amber pills read as one. (6) The toast leaves at `--dur-base` (200 ms), inside main.js's 300 ms removal; the entrance is the same token. (7) Call for help went secondary in this slice at 0 lines (T-05's Simple-mode half). (8) The Listen button's hover is `--accent-hover`, its listening state the accent, so the two never look the same.

**Tech debt and hand-offs:** 9 literal radii in `main.css` (slices 3, 4); the small-text scan 41 (slices 3, 4); `icon.icns` 274 KB → 1.67 MB and `icon.png` 52 KB → 287 KB (the contour detail compresses poorly; an installer-size note for V16 if it matters); the badge in Advanced shows the machine state's word while listening (unchanged behaviour, the e2e row reads the class).

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** Next: V14 builds the Run card on these tokens as shipped (`--surface` = the spec's surface-1, `--text-dim` = text-muted, `--ok`); V13s the health page; slices 2–5 after V14.

## 2026-12-03 — W5 (`w5/canva-pull` off 68d9826; one build lane per FA-80, then the review transaction): the Canva to FreeShow weekly pull
**Head:** see the draft PR; records: `specs/2026-12-03-prompts-w5.md` (the step block § 1, built and the ten decisions § 2, the first-run command lines and the config keys § 3), `reviews/2026-12-02-booth-freeshow-session-2.md` (the by-hand run the scripts reproduce, the file shapes with FreeShow `file:line`), `reviews/2026-12-03-w5-tickets.md` (T-FS-VIDEO closed; W5-01 … W5-08), founder batch 15 in `specs/2026-11-24-founder-action-items.md`.

**Built** (no code row touched: `python -I scripts/loc_budget.py` exit 0 before and after with every row unchanged; no dependency; `.github/workflows/ci.yml` +2 lines so the `budgets` job's lab step runs both self-tests):
- `scripts/lab/canva_pull.py` (247 / 250 lines, tokei 208): `authorize` (a PKCE S256 verifier and challenge, a random state, the consent URL handed to `show` and nothing opened, one `HTTPServer.handle_request` on the loopback port 8765 `/callback`, the state checked before the exchange), `token_call` (Basic client credentials on `/rest/v1/oauth/token`; the rotated refresh token rewritten through `os.open(…, 0o600)`), `refresh`, `designs` (the folder listing following `continuation`), `export` (`POST /rest/v1/exports` with `{type: png, lossless, width: 1920}` or `{type: mp4, quality: horizontal_1080p}`, then `GET /rest/v1/exports/{id}` every 1.5 s, 200 polls at most), `pull_slot` (the skip rule, the downloads, the removal of files that left the folder, the manifest `{id: {updated_at, n}}`), `pull` (an https or loopback `api` only; one count line per slot), `call` (one `urllib` request; every error is the label plus `http <code>` or the exception's type name, never a URL or a body), `main` (a `--token-file` under the repository refused; `--sunday` defaults to the next Sunday).
- `scripts/lab/freeshow_place.py` (208 / 250 lines, tokei 177): `freeshow_running` (`tasklist` from Python), `media_files` (filename order; FreeShow's image and video extension lists; anything else skipped), `build` (one layout; pictures `nextTimer`, videos `actions.nextAfterMedia` with `loop: false`, `end: true` on a rotation's last ref; the old show's created and used stamps, category, meta and quickAccess kept; slide and media ids hashed from the show id and the file path), `place` (the refusal, an empty rotation folder refused, the backups of all five files before the first write, the rotation show through the project's section and the Announcements show by name, the refs `{id, type: "show"}` under their sections, the media root in `mediaFolders`, three atomic saves, one count line).
- Both: the PEP 723 header, `--self-test` against built-in fakes in a temp directory, counts only on stdout, Python 3.9 syntax so the booth's PATH interpreter (3.9.7) runs them beside uv's 3.13.

**Tests:** `canva_pull.py --self-test` 14 asserts and `freeshow_place.py --self-test` 22 asserts (what each proves: the QA entry of this date), green under `python -I` (3.9.7) and `uv run --no-project` (3.13.18); `py_compile` clean on both; `npm run test:gui` and `cargo test --features cli` untouched and run once (the numbers in `status.md`).

**Decisions:** the ten in `specs/2026-12-03-prompts-w5.md` § 2 (title slugs and a manifest of ids and numbers; the slot mirrors the folder; a failed export keeps last week's files; the rotated refresh token; the loopback address from an integer; the rotation show found through the project, the Announcements show by name; an empty rotation refused; one duration per picture; the media root registered once; `tasklist` from Python).

**Deviations from the brief, with the reason:** (1) the manifest line carries a page count beside `updated_at` (still ids and numbers), so the skip rule can also check that the files exist and stale files can be removed; (2) the two self-tests join CI's lab step (`ci.yml`, a file the brief did not name) the way V3e's did, so the gate outlives this PC; (3) a pull folder without rotation media is refused before any write (the brief did not say; a rotation that shows nothing is a failed pull); (4) `--token-file` under the repository is refused (the brief said outside the repo, by the argument alone).

**Tech debt and hand-offs:** W5-01 … W5-08 (`reviews/2026-12-03-w5-tickets.md`). V17 takes both scripts into the kit; FA-103's order step reads `place` for the project write.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED against the real Canva API and the real FreeShow data until the orchestrator's first run (`specs/2026-12-03-prompts-w5.md` § 3).

## 2026-12-03 — V13s (`v13s/build` off 002d1cb; one build lane per FA-80, then the review transaction): Sunday readiness (ADR-034)

**Built, by task.** (4) The health page `src/health/` (176 / 450): `logic.js` the pure part (six rows by code and number, the three top lines, the holding, stopped and watchdog sentences V14 imports, the today line; the founder's approved list word for word, four sentences it lacks marked NEW), `health.js` the page (Simple mode opens it when Songs is chosen; Start Songs is the one way on; Not now, Esc and Off go back to Off; the HOLD test from the operator trace 1 then 2; What to do on a red row; the tech lead's rows collapsed; `check_ready` gets the saved device, the profile and the songs; `release_hotkeys` on close), `health.css` on tokens v2. Simple mode 450 → 457 / 600. (6) Three runbooks under 60 lines, `help::RUNBOOKS`, the kit checklist, prompts 06 and 07, the example report files. (7) `voxxa-eval --service-report` (`cli/voxxa-eval/report.rs`, 240; its own row, FA-112). (2) `Sent::follow` codes 5 and 6: the watchdog's hold beside the operator's. (1, 3, 4, 5) `src-tauri/src/readiness/` (1,285 / 1,300; approved at 900, FA-111 amended the same day, V13S-01 answered (a), V13S-13 the slimming pass): the heartbeats as wrappers (`heartbeat.rs`: the relay thread stamps each chunk as captured; the sink and recogniser wrappers; `listen.rs` publishes nothing itself), the watchdog (`watchdog.rs`: config with the block's defaults, five reasons, auto-clear for 1 and 3, the 500 ms thread, one trace line of numbers per change), the system checks (`remote.rs`), the manifest (`manifest.rs`: SHA-256 through `sha2`, FA-113), the pure `evaluate` (`check.rs`), the page's command (`gui.rs`), `voxxad --check-ready` (`cli.rs`), the canary (`canary.rs`). Wiring +8 of the 15 (`dispatch.rs` +2, `listen.rs` +1, `http_api/` +1, `commands/` +4); voxxad 599 → 593 (eleven freed by compaction, five taken); everything else 895 → 901 / 904.

**Decisions.** The heartbeats are wrappers, not publish calls in `listen.rs` (zero wiring there; both front doors feed the same numbers). The audio chunk's stamp is the capture time through a relay thread, so a decoder that blocks the loop cannot hide a live feed (the first design stamped the loop's consumption and would have tripped `audio_gap` on every slow pass). A `feed` that took 5 ms or more is a pass (the trait has no decode hook). The watchdog's own flag sits beside the operator's HOLD so its auto-clear never releases a HOLD a person pressed; Resume releases both and a persisting condition trips again. The re-arm after STOP FOLLOWING needs a check since the stop that allowed Start (the page's rule, only a red Slides-app row blocks), not a green top line. `--check-ready` is parsed by the readiness module before voxxad's own flags. The canary is voxxad running itself (the app ships no voxxad: the page's row reads "not run"). The service report's per-song demotion scores each song's rows (its blanks included) against the actions from its early allowance to the next song.

**Deviations from the block, with the reason.** The sentences are FA-110's list (the brief). No shadow line (FA-109). The GUI's hum is not measured (FA-87 a; the floor-within-30-dB rule stands in). The elevated-target red (code 4) is in the list and never produced (V8 step 4 has not landed). VRAM is injected or "not measured" (no driver-free reader, no crate). The report writer measured 240, not the Phase 2 message's 110 (rustfmt's widths; the demotion list, the hold spans, the stamp, the CSV append). The readiness row measured 1,285, not the 680 estimate (the same factor), reported for the founder (V13S-01) and capped at 1,300 the same day under the founder's "add what lines you need then we can refine later" (FA-111 amended; V13S-13 the slimming pass). The canary test's budget is 90 s against the check's default 30 s (fifteen tests in one binary on the 4-core PC). voxxad's keystroke warning is `eprintln!` (V13S-11).

**Tech debt and hand-offs:** V13S-01 … V13S-13 (`reviews/2026-12-03-v13s-tickets.md`; V13S-13 is the slimming pass on the readiness row). V12 writes the manifest at `--learn`'s stop and applies the demotion list; V14 imports the three post-state sentences from `src/health/logic.js` and reads `/state`'s `health`.

**SDE position: ready for the review transaction (V13S-01 answered (a): the cap line at 1,300 under the founder's words, FA-111 amended the same day, the budget gate exits 0, V13S-13 the slimming pass); not for merge until the review passes and CI is green.** UNVERIFIED on the booth: the 10 s level sample on the real desk feed, the LAN self-probe against the firewall rule, the real FreeShow's answer, the hotkeys bound at check time.

## 2026-12-03 — V14 (`v14/build` off 08425aa; one build lane per FA-80, then the review transaction): the Run screen for the minder (ADR-017 as amended, ADR-034 § 2, FA-21, FA-58, FA-61, FA-110)

**Built, by task.** (1, 1b, 1d, 1e, 2) `src/run/` (0 → 248 / 350, ADR-028 amendment 4): `logic.js` the states and sentences as one pure function beside `statusLight` (`runState`: stopped, watchdog, holding, not sure or uncertain, lost, the manual sentence, first row wins; `runLight`: Simple mode's rows 1–8 keep priority), the badge rule (You move it after STOP or while uncertain, voxxa suggests on a suggest-only song, else voxxa moves it; a manual move keeps it, FA-61), the certainty hysteresis (2 windows), the trace reducer (operator 1–4 and V14's 7–11, watchdog, V11's follow line), the status poll as the authority, the part labels of ADR-024 § 1; `run.js` the card (the song line, the badge and its note, NOW and NEXT with the first line of their slide in this window only (FA-21), the reason line, the four controls with their key hints, the keys-only note, the refused-step line, the Check link; the Resume card in its yes / no form on keys-only apps, the suggestion card, the Off confirm, all with no default button; Space = HOLD while Songs is on, captured before `main.js`'s start / stop); `run.css` on tokens v2, nothing moves. Simple mode +7 (`src/simple/simple.js`: the mount, the light through the card, the lines hidden while Songs is on, the poll handed over, the Off confirm, the page from the Check link closed by Off). Health +4 (`openHealth(list, running)`, `lastHealth`). (1c) The GUI rule and the trace line for a manual move (`commands::manual_step`, codes 7 and 8; every source); the conductor's re-anchor is `Conductor::manual_step` as it was, pinned by `manual_move_reanchors_without_demote`. (1f) The stage strip (`stage.html`, `src/stage.js`, `src/styles/stage.css`, net +14): the heard-words line and its listener gone; the three states from `get_status` and the trace; the words imported from `src/run/logic.js`; instant. The backend (wiring 1,384 → 1,383): `StatusInfo.following` and `position_uncertain`, `operator_trace`, `follow`, `confirm_position`, `step_manual(delta)` in place of the two step commands, `manual_step(…, source)`; `/next` and `/prev` as one closure route; three signatures on `Reply`; `lib.rs` three registrations for two; `main.js` two calls. The mock on the approved words (FA-110) at 24 states (FA-109); `tests/gui/mock-tauri.js` with the three commands and `__mock.follow` / `__mock.watchdog`.

**Decisions.** (1) The card draws from events and the status poll, never from the follower's internals (ADR-017's "existing signals" rule): `get_status` carries the hold and the flag every second, so a watchdog hold during a decoder block shows within a second (V13S-14 closed), and a trace under 1.5 s old wins over a poll that may have left before it. (2) The screen's HOLD / STOP and the Resume card's answer are commands (`follow`, `confirm_position`): `set_following` and `Sent::confirm_position` had no screen caller, and ADR-025 names the card as the clearer's next caller; `confirm_position(delta)` moves the count by the answer and sends no key, so the next conductor move steps from the corrected count. (3) One `step_manual(delta)` command for both directions and one `step` route for both routes, so the source and the trace are written once; the wiring stays net −1 after folding three route signatures onto the `Reply` alias the file already had. (4) The badge says what the shipped build does: "voxxa moves it" on every app until V11's suggest-only tier and V12's per-song status exist; nothing is invented to show "suggests". (5) The no-slide hold forms ("Holding." for "Holding slide n of m.") are derived from the approved sentences by one replace, not a second list. (6) A hold, a stop or the watchdog ends the "Got it" moment (found by the e2e: the stale sentence came back after a watchdog hold cleared). (7) The stage strip changes state instantly: the constant tier (ADR-037) and the stage e2e's "nothing moves" check win over the mock's fade. (8) The Off confirm's 5-minute window counts `slide-advanced` and `machine-state: singing`.

**Deviations from the block and the brief, with the reason:** the record's § 10 (twelve, each with its ticket where one is needed).

**Tech debt and hand-offs:** V14-01 … V14-12 (`reviews/2026-12-03-v14-tickets.md`); task 1g measured, not built (V14-07, the founder's row); the addendum's five items in (the stage header's two words are the lane's reading, V14-08).

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED on the booth: the card in the scratch build, a real pedal, a real decoder block, the Resume card against the real Presenter.

**Task 1g, built last in its own commit after the founder's "Session log: YES" (FA-114, relayed mid-step).** `src-tauri/src/session/` (the row at 570, 284 used): ADR-013's `Line` / `Kind` / `Act`, the recorder and the session file moved from `cli/voxxad/events.rs` and `main.rs` byte for byte (voxxad 593 → 421, `--replay` stays there); `Operator` as one more `trace` kind on disk; `Session` with the app's numbers-only rule (no `hypothesis` or `window` line), `start` and `stop`, and the slot helpers the wiring calls in one line each. The app opens its log when Songs starts (the `start` line with the config, the presenter kind, the path, the version), records every loop event through the heartbeat's sink wrapper, writes the operator line beside every GUI `operator` event, and the `stop` line when the loop ends while current; a log that cannot open costs the session nothing. Decisions: (9) the helpers take a slot (`Mutex<Option<Session>>`) so the wiring stays at +15 and the std mutex is never held across an await; (10) the stop reason is indexed, not branched, because rustfmt spends five lines on a two-word `if`; (11) the app's `start` line carries no setlist fingerprint (the conductor does not expose its songs and the app's log is not for `--replay`); (12) the local offset is read where the process can read it, UTC otherwise (V14-13).

---

## 2026-12-04 — V19b slices 2–4 (`v19b/s234` off d1bc651; one build lane per FA-80, then the review transaction): focus order and names, Simple mode and the first run, Advanced buttons and type tokens (ADR-037)

**What was built** (the record `reviews/2026-12-03-v19b-slices-2-4.md` § 1 by `file:line` at 0c7812a): slice 2, the four glyph buttons named and the guide making Simple mode inert, with the name scan and the Tab walk per screen in the e2e (0 lines); slice 3, the Simple type tokens, the cards scrolling at 200 % with a wrapping actions row, S3 / S4 word for word with the e-mail error on `console.error`, the link hover under `(hover: hover)`, 44 px links and rows with the pressed states, Back and the resume (T-17), the lockup tile (Simple 464 → 461); slice 4, one button base with five looks, every hover in one block, the header wrap and the badge's `nowrap`, 44 px on every Advanced control, the current card's 105 px, the type and radius tokens, the picker as a button, `--shadow-overlay`, "Voice models", the Slides panel scrolling inside the window (GUI 2,825 → 2,781); the bridge per override 15.

**Decisions.** (1) **One button base, the class names kept, one line per rule** (`main.css:53-79`): the base and each look on its own line at column 0 so `tokens.test.mjs`'s `block()` keeps reading them, the section placed before the header so the active tab and chip rules keep beating the hovers by source order, and the hover block between the looks and the state rules so a press always shows and the active Listen and the downloaded model win their hovers. No transition on buttons: the constant tier. (2) **Listen rests as the outline pill** (override 16): the accent fill is its listening state and the test pins that its hover never paints it; spec :170's row is read as the four classes it names. (3) **Resume by stored keys in `maybeFirstRun`, never in `openFirstRun`** (`firstrun.js:41-45`): the first step whose key is `null` (the Default device is `""`), the test when all three are set; the Set-up guide link always opens at step 1 and passes no event. (4) **The lockup tile on the device step with no sentence** (`firstrun.js:23 :54`, `simple.css:29`): a light tile of `var(--text)` (the navy wordmark is 1.016:1 on `--bg`, 16.2:1 on the tile), the first open only, still; the sentence is the founder's cell (W1). (5) **The toast ships nothing** (4j): measured four ways, no fixed `bottom` clears both the status at 210 × 300 and STOP at 420 × 600; the inline route is V19B234-08. (6) **Layouts hold by negative margins where a 44 px box would move them** (`.s-what`, `.s-back`, Export, the song strip): the hit area grows, the text stays; the Simple screen and the Advanced header keep their heights at 420 and 210. (7) **The Slides panel scrolls inside the window** (`.slide-section` `overflow-y: auto`): the loader at 44 px is taller than 600 px and `body` hides overflow, so focus below the fold scrolled the header away. (8) **The current card holds two lines, not three** (105 px): three would push the controls under the fold at 420 × 600 with detection shown; the meter and detection rows shrink first as the ticket says, which leaves them clipped there (V19B234-11). (9) **The lockup asset is a palette PNG** (480 px, 56 KB): the RGBA cut was 172 KB.

**Deviations from the brief, with reasons:** the record § 8 (20 items: the bridge's edits, `#run-check`'s box, the three nested scrollers, FA-83 against FA-110 on S4, override 16, 4j, the negative margins, the wrapping actions row, the e2e's fresh profile, 4d's rows, 4e's number, 4f by role, 4g's values, 4a's placement, slice 4 as two commits, the corner-click reset, the palette asset, 3e's two lines, the guide link's event, two findings ticketed).

**Tech debt and hand-offs:** V19B234-02 … -12 (the record § 9; -01 built in 4h); T-09 open with its count; T-16 open with a longer list; the founder's five questions and W1 … W19.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED on the booth: the built screens in the real 420 × 600 window and on a touch screen; a screen reader; macOS 10.15.
## 2026-12-04 — W6 (`w6/rotation-from-plan` off d1bc651; one build lane per FA-80, then the review transaction): the announcements rotation show from the plan's media
**Head:** see the draft PR; records: `specs/2026-12-04-prompts-w6.md` (the step block § 1; built, the import's shapes with FreeShow `file:line` and the ten decisions § 2; the first-run command lines § 3), `reviews/2026-12-04-booth-session-3.md` (the facts of 2026-12-03/04 behind founder batch 17), `reviews/2026-12-04-w6-tickets.md` (W6-01 … W6-13; W5-17 in the W5 file), founder batch 17 (FA-115 … FA-117) in `specs/2026-11-24-founder-action-items.md`.

**Built** (no code row touched: `python -I scripts/loc_budget.py` exit 0 before and after with every row unchanged; no dependency; `.github/workflows/ci.yml` +1 line so the `budgets` job's lab step runs the self-test):
- `scripts/lab/freeshow_rotation.py` (190 / 250 lines, tokei 168): `pick_project` (by id, else the newest `created` then `used` project whose name contains the text, any case), `media_range` (the items after the anchor section up to the next section or an item named `--until`; a show passed over; the type from the extension against FreeShow's lists, another extension skipped and counted; a file not on disk counted as missing), `rotate` (the refusals: FreeShow running, no anchor, no media, a missing file, an unknown id or name; the show found by name any case in `shows.json`, else a hash of the name; the backups of the three files before the first write; `build` from `freeshow_place` for the show; the ref `{id, type: "show"}` right after the anchor once; the index entry; `modified` on the project; two atomic saves; one count line). The helpers (`IMAGE`, `VIDEO`, `build`, `freeshow_running`, `load`, `save`, `hid`) are imported from `freeshow_place.py`; the script puts its own folder on `sys.path` first because `python -I` leaves it off.
- The PEP 723 header, `--self-test` on a temp data dir in the import's shapes (`request.ts:983-1008`), counts only on stdout, Python 3.9 syntax so the booth's PATH interpreter (3.9.7) runs it beside uv's 3.13.

**Tests:** `freeshow_rotation.py --self-test` 20 assert statements (the refusal helper's two run six times; what each proves: the QA entry of this date), green under `python -I` (3.9.7, 0.3 s) and `uv run --no-project` (3.13.18, 0.8 s); `py_compile` clean; `npm run test:gui` and the cargo gates untouched and run once (the numbers in `status.md`).

**Decisions:** the ten in `specs/2026-12-04-prompts-w6.md` § 2 (the helpers imported by name; "newest" by `created` then `used`; the range's end; the type from the extension; a missing file refuses; the show reused by name any case with its stored name; W5's ids and groups; three files backed up and `settings.json` untouched; the temp dir removed; count-only refusals on stderr).

**Deviations from the brief, with the reason:** (1) a plan media file not on disk refuses the run before any write (the brief did not say; FreeShow queues the download at sync, `src/electron/data/downloadMedia.ts:71`, and a black slide in a rotation is worse than no run; the refusal line carries the count; W6-08); (2) an extension in neither of FreeShow's lists is skipped and counted rather than typed as FreeShow would (image by fall-through, `media.ts:39-46`), because a PDF or presentation file cannot be a slide background; (3) `--until` also ends the range at a media item of that name, not only at a section (a plan may carry Announcements as an item); an empty `--until` turns that off; (4) the self-test removes its temp directory (W5-16's point).

**Tech debt and hand-offs:** W6-01 … W6-13 (`reviews/2026-12-04-w6-tickets.md`); W5-17 (`reviews/2026-12-03-w5-tickets.md`). The script runs after every FreeShow sync of the plan (the sync replaces the project's item list, `responsesMain.ts:509-523`; W6-03). V17 takes the script into the kit beside W5's two.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED against the real FreeShow data until the orchestrator's first run (`specs/2026-12-04-prompts-w6.md` § 3).

## 2026-12-04 — W7 (`w7/song-formatter` off a0565cf; one build lane per FA-80, then the review transaction): the FreeShow song formatter
**Head:** see the draft PR; records: `specs/2026-12-04-prompts-w7.md` (the step block § 1; built, the rules as a table, what FreeShow 1.6.7 does with `file:line` and the fifteen decisions § 2; the first-run command lines, dry run first, § 3), `reviews/2026-12-04-booth-session-4.md` (the raw-import observations behind founder batch 18), `reviews/2026-12-04-w7-tickets.md` (W7-01 … W7-13), founder batch 18 (FA-119 … FA-121) in `specs/2026-11-24-founder-action-items.md`.

**Built** (no code row touched: `python -I scripts/loc_budget.py` exit 0 before and after with every row unchanged; no dependency; no cargo run, no Rust or `src/` change; `.github/workflows/ci.yml` +1 line so the `budgets` job's lab step runs the self-test):
- `scripts/lab/freeshow_format_songs.py` (249 / 250 lines, tokei 214): `clean` (one line → its kept text or None: `LABEL_LINE`, `MARK_LINE`, `TRAIL` up to three passes, filler by letters with doubled letters collapsed, no letter → gone), `sizes` (the most even cut, ceil(n / max) chunks), `digest` (sha256 of every slide's line texts, children after their parent, in layout order), `reformat` (the children's lines folded in after the parent's, cleaned, re-cut; the first chunk on the parent, the rest as children with `group` and `color` null, no `globalGroup`, items copied with only `lines` replaced, id `hid(parent, "child", k)`, `parent.children = [ids]`, a child's layout data kept for a surviving id only; an emptied slide and its children leave the layout; a slide without a text box left as it is), `fmt` (the refusal while FreeShow runs; every `.show` file read, `origin: "pco"` from the file or the index, or one show by name; the stamp rule; `--dry-run`; the index and each formatted show backed up before the first write; atomic saves; the index's timestamps following the show; one JSON line of counts).
- The PEP 723 header, `--self-test` on a temp data dir in the import's shapes (`request.ts:1028-1102`), counts only on stdout, Python 3.9 syntax so the booth's PATH interpreter (3.9.7) runs it beside uv's 3.13.

**Tests:** `freeshow_format_songs.py --self-test` 28 assert statements (the refusal loop's two run twice; what each proves: the QA entry of this date), green under `python -I` (3.9.7, 0.44 s) and `uv run --no-project` (3.13.18, 0.68 s); `py_compile` clean; the cargo gates and `test:gui` not run (no Rust or `src/` change; the brief says no cargo).

**Decisions:** the fifteen in `specs/2026-12-04-prompts-w7.md` § 2 (the helpers imported; every `.show` file read and one of `--all-pco` or `--show-name` required; deterministic child ids; a trailing parenthesized label stripped too; filler on letters with repeats collapsed and `O` kept; a line without a letter gone; children folded in and re-cut, old ones removed; one set of boundaries for every text item; `--force` formats every selected show; the hash over texts and boundaries; `modified` and the index's timestamps set; one backup per touched file per writing run; the active layout only; made-up words plus two public-domain hymn lines in the self-test; count-only refusals on stderr).

**Deviations from the brief, with the reason:** (1) child ids are deterministic (`hid(parent, "child", k)`, 11 hex characters) rather than random like `uid()`: a `--force` re-run keeps the ids and the diff is the text alone; (2) a trailing parenthesized or bracketed label is stripped from a line that keeps words, beyond the brief's bare marks (a label at the end of a lyric line is a label); (3) `--force` formats an unchanged show too (the brief said "skip (nothing to do)" for the equal hash without naming `--force`), so a new `--max-lines` can be applied (W7-01); (4) one of `--all-pco` or `--show-name` is required (the brief lists both as options) so that a bare run never touches every show; (5) the brief's premise that FreeShow's API has no action editing slide text is corrected in the records: `set_plain_text` (`api.ts:231`) rewrites a whole show from plain text and `set_show` (`api.ts:232`) replaces one; neither edits one slide's lines and both lose what the file write keeps, so the design stands (W7-10).

**Tech debt and hand-offs:** W7-01 … W7-13 (`reviews/2026-12-04-w7-tickets.md`). The script runs after every Planning Center sync, before Sunday, FreeShow closed, dry run first (`specs/2026-12-04-prompts-w7.md` § 3); FA-121 (Song origin local) is the founder's. FA-103's order step inherits formatted songs.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED on the booth: FreeShow reading the written children, every child one index under voxxa, the stamp surviving FreeShow's own save (W7-11).

## 2026-12-04 — V17a (`v17a/set-from-freeshow` off fd2fda5; one build lane per FA-80, then the review transaction): the set comes from FreeShow's slides (ADR-038)
**Head:** see the draft PR; records: `specs/2026-12-04-prompts-v17a.md` (the facts with `file:line` § 2, the fourteen decisions § 3, built § 5), ADR-038 (Accepted), ADR-032 amendment 1 (Decisions 11 and 13), ADR-034 amendment 1 (§ 4), founder batch 19 (FA-122 … FA-124), `reviews/2026-12-04-v17a-tickets.md` (V17A-01 … V17A-15; the V13s cleared-output defect and W7-12's setlist half closed).

**Built** (`python -I scripts/loc_budget.py` exit 0 after every commit; no new dependency; lane scan 0 hits on every commit):
- `src-tauri/src/setsource/parse.rs` (the `get_show` parser: `show_slides(show_id, &reply)` flattens the active layout as `ref()` does, `ShowSlide {app_index, group, text, disabled}`, `ShowSlides {show_id, layout_id, slides, fingerprint, formatted}`, `fingerprint` SHA-256, `line_count`) and `setsource/mod.rs` (`rebuild` / `rebuild_into`, `resliced`, `renumbered`, `sections_of` and `kind_of`, `to_json`, `write_set`, `read_set`, `SetCheck` with `worst`, `check` and `check_slot`, `start_info`, `BuiltSet`, `Slot`, `sets_dir`, `MAX_LINES`): the new row at **361 / 660** (estimate 220 × 3; measured over the estimate, V17A-14).
- `presenters/mod.rs` (the trait's `show_slides`, default `Ok(None)`, and `answers`, default `current_state().is_ok()`); `presenters/freeshow.rs` (`find_show` lifted out of `select_presentation`, `show_slides` through `get_show` and the parser with the count into `layout`, `answers` on `get_output`, `SENT` 8 with `get_show`, `NEVER_CALL` 8 without it): driver 306 → 324 / 400, presenters 1,584 → 1,609 / 1,942.
- `commands/mod.rs` (`install`: `check_setlist`, `setsource::rebuild` against the presenter, the `Sessions.set` slot, the conductor, the `sent` reset; `load_setlist` and the new `refresh_set_from_freeshow` through it; the start line's `setlist` and `set_file` from `setsource::start_info`); `lib.rs` (`pub mod setsource`, the handler, the aligner `pub use` lines merged): wiring 1,408 → 1,420 / 1,438, everything else 903 → 904 / 904.
- `aligner/mod.rs`: `PartialEq, Eq` on `Slide` and `Song` (the derive lines only; 1,177 / 1,200 unchanged).
- `readiness/check.rs` (`Inputs.set: Option<SetCheck>`, the Songs row's codes 6 to 8 through `SetCheck::worst` after "no songs loaded", `Row::colour` 6..=8 red), `readiness/gui.rs` (`answers()` for the Slides-app probe, `check_slot` for the set, `Probe.set`), `readiness/cli.rs` (`set: None`): 1,291 → **1,307**, cap 1,300 → **1,307**, the one raise, to the measured number, under the founder's standing word and the brief's "say by how much and why"; `common-rules` says caps only go down, so the orchestrator ratifies it or asks for the trim (V17A-05).
- `cli/voxxad/{cli,main}.rs`: `--set-from-freeshow` (a live flag; needs `--presenter freeshow`; the same `rebuild`, the same file), the start line's `set_file`: 420 → 433 / 600.
- `src/health/logic.js` (codes 6, 7, 8 with the brief's sentences and the singular forms, `REFRESH`, `healthState`'s `refresh`), `src/health/health.js` (the "Refresh from FreeShow" link on those rows, `refreshSet`: the command, the `voxxa-set-refreshed` event, the check again), `src/main.js` (`applySongs` lifted out of `loadSetlist`, the event listener): GUI 2,780 → 2,783 / 3,000, health 191 → 204 / 450.
- The stub (`tests/common/freeshow_stub.rs`: `get_show` from three public-domain hymn tables, parents with children, a disabled entry, a 4-line slide, `STAMP`, `extra_line`), `tests/fixtures/freeshow/get_show.json` and the README, `kit/templates/bindings/freeshow.json` (the two notes), `scripts/loc_budget.py` (the row; the readiness comment).

**Tests:** `cargo test --features cli` 364 → **370 passed, 0 failed, 1 ignored** (38 binaries, 16 min 17 s on the booth PC at `-j 2`); `npm run test:gui` 59 → 60 passed. New: `freeshow_show_slides_flattens_children_after_their_parent`, `freeshow_answers_while_the_output_is_cleared` and the no-body test extended (`tests/freeshow.rs`, 16 → 18); `the_set_is_resliced_from_freeshows_slides`, `the_set_file_round_trips`, `the_set_check_counts_missing_changed_and_long`, `sections_follow_the_groups_first_word` (`tests/setsource.rs`, new, 4); the set rows inside `the_rows_colours_and_the_top_line` (`tests/readiness.rs`); `health_logic.test.mjs` +1 test; e2e section 12 +9 checks.

**Decisions:** the fourteen in `specs/2026-12-04-prompts-v17a.md` § 3 (title-keyed `show_slides`; every `ref()` entry kept, a disabled one flagged; `app` off `Song`; one `install`; the set file and its `fnv1a`; sections by the group's first word; two hashes; the three codes through `Inputs.set`; `answers()`; the Refresh link; one writer; ADR 038).

**Deviations from the brief, with the reason:** (1) `show_slides(title)`, not `show_slides(show_id)`: one matcher, the trait object, a renamed show reads as missing; (2) no `disabled` entry skipped: `ref()` skips none (`shows.ts:393-459`) and a skip would shift every later index, so the flag is carried (V17A-08); (3) `app` is not a `Song` field: the conductor row has 23 lines left and every `Song {}` literal would change (V17A-06); (4) ADR number 038, 037 being the tokens ADR; (5) the readiness cap 1,300 → 1,307 (V17A-05); (6) the set file's optional `freeshow_version` is not written, the app has no source for it (V17A-02); (7) the "Recent setlist" reuse is by content, the GUI does not read `sets/` (V17A-07).

**Tech debt and hand-offs:** V17A-01 … V17A-15 (`reviews/2026-12-04-v17a-tickets.md`); the first booth run (V17A-09) is the orchestrator's: connect, load the Sunday plan, Check, one file in `sets/`.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED on the booth (V17A-09).

## 2026-12-04 — V21 (`v21/watchdog-visible` off main 38d1d2f; one build lane per FA-80, then the review transaction): the watchdog self-clears, names its hold, and logs each move's fate (ADR-034 amendment 2)

Built from booth session 5 (`reviews/2026-12-04-booth-session-5.md`, FA-127): the first green live follow took four
silent fixes, the watchdog among them. Six changes, numbers only in every log.

**Built:**
- **Self-clear every reason** (`readiness/watchdog.rs`): the `AUTO_CLEAR` table is gone; the clear branch runs for any
  active reason after `clear_ms` healthy (`decoder_stall` and `sound_no_words` now included), a persisting cause
  re-trips. The purpose is unchanged: a real freeze still holds.
- **Defaults for this PC**: `stall_ms` 8,000 → 20,000, `slow_p95_ms` 1,500 → 4,000 (4 x the 1,000 ms HOP); the booth's
  `%APPDATA%\voxxa\watchdog.json` override stays (FA-126).
- **The hold is named**: `Sent` gains `watchdog_reason` with `set_watchdog_reason` and `hold_reason` (2 STOP, 1
  operator HOLD, else the watchdog's reason; `follow` zeroes the reason with the flag). The thread sets it each tick
  (first active reason as 3..6, `remote_session` → 0). `get_status` carries `hold_reason` and `heard_voice`. The Run
  card and Simple name the reason (`src/run/logic.js` `WATCHDOG` + `src/health/logic.js`); the stage strip shows
  "‖ voxxa holding" without it (corrected by the V21 review, V21-08).
- **Each move's fate**: `Trace::Dispatch { result, reason_code }` (`listen.rs`), written by `Session::dispatch` /
  `dispatch_into` / `trace_dispatch` and classified by `session::refusal_code`; the app's send closure and `voxxad`'s
  sink write it after the action line.
- **Pass time**: `check_ready` returns `pass_p95` (from the heartbeat, kept until the next `relay()`) and
  `pass_slow_ms`; `src/health/logic.js` `passLine` shows it, red past slow; `session::close` takes the p95 and the
  stop line carries `passes`.
- **Presenter sanity at Songs**: `src/health/health.js` reads the saved form vs `get_presenter_info`; FreeShow
  configured with a keystroke driver active forces the Slides-app row to code 9 and disables Start.

**Budget** (tokei 15.0.0, no cap raised or shrunk): readiness 1,298 → **1,300 / 1,300** (the thread was compacted);
wiring 1,421 → **1,433 / 1,438** (`use tauri::Manager;` hoisted to the module import in `commands/mod.rs`, 7 per-fn
copies removed, to stay under cap — V21-06); session 300 → ~330 / 570; voxxad 433 → 436 / 600; Run card ~253 / 350;
health ~226 / 450; Simple 462 / 600; GUI ~2,784 / 3,000. `loc_budget.py` exit 0.

**Tests:** `cargo test --features cli` 370 → **376 passed, 0 failed, 1 ignored** (38 binaries; new: `watchdog_holds_when_no_window_while_voice_and_self_clears`,
`watchdog_defaults_fit_the_booth_pc`, `hold_reason_names_the_hold`, the sound-no-words self-clear, a dispatch-trace
test in `session_log.rs`, refusal_code checks in `dispatch.rs`); `npm run test:gui` 60 → **62 passed**; e2e 564 →
**578 passed, 0 failed, 0 CSP violations** (+14: the named chip for decoder_stall, audio_gap and sound_no_words from the
trace, the named hold from the poll's `hold_reason`, the pass line green and red with Start still allowed, the
presenter-mismatch row red with Start refused and restored).

**Decisions / deviations (with the reason):** (1) `refusal_code` lives in `session`, not `dispatch`, so the wiring row
did not grow; (2) the health pass p95 is read from the live heartbeat rather than persisted (V21-02); (3) the
presenter-mismatch row is decided in the GUI from the saved form (V21-03); (4) `remote_session` maps to no chip code
(V21-01); (5) the `Manager` hoist is a dedup to fit the budget (V21-06); (6) the thread locks `Sent` every tick to set
the reason (V21-07); (7) the stage-bundle `heard` regex was tightened so `heard_voice` (a VAD flag, no words) is
allowed.

**Tech debt and hand-offs:** V21-01 … V21-07 (`reviews/2026-12-04-v21-tickets.md`); the booth run (V21-05) is the
orchestrator's: a live follow with the override removed, a forced slow pass, a keystroke/FreeShow mismatch.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED on the booth (V21-05).

## 2026-12-05 — V22 (`v22/sunday-small` off main 8f21ab8; one build lane per FA-80, then the review transaction): five small pieces for Sunday (ADR-021 amendment 2, ADR-038 amendment 1; founder batch 21, FA-128 … FA-132)

**Built:**
- **The decoder in the app** (`transcription/mod.rs`): `DecoderSettings::app()` (voxxad's `--temperature-inc 0
  --max-tokens 48 --reuse-state`) and `transcription::arm`, which sets it and then refuses with no model. The start path's
  two lock-and-check blocks became one `arm` call; the app's `start` line carries `decoder`.
- **Off then Songs keeps the slide** (`aligner/mod.rs`): `Conductor::resume(now)` restarts `last_speech` and the unmatched
  clock inside a song; called after `sessions.begin`, before the loop's first tick.
- **Songs re-slices** (`setsource/mod.rs`): `install_app` (the old `commands::install` body, now shared), `at_songs` /
  `at_songs_app`, the `set-refreshed` event; never inside a song, never `plain` over a built set.
- **Today's set at launch**: `today_set` (newest `<day>-*.json` by modified time, through `read_set` and
  `check_setlist`) and `today_app`; `load_setlist(setlist_json: Option<String>)`, None = today's set.
- **`setsource::ARMING`**: a static tokio mutex held by Songs (to the microphone's start), Refresh and the launch load.
- **GUI**: `voxxa.pcoForm` saved on Connect, restored at launch, "Forget these" (`index.html`, `src/main.js`); the
  `set-refreshed` listener; `loadTodaysSet` after `reconnectPresenter()` (`src/simple/firstrun.js`, `simple.js`).

**Budget** (tokei 15.0.0, no cap raised or shrunk): conductor 1,177 → 1,186 / 1,200; wiring 1,433 → **1,428 / 1,438**;
readiness 1,300 / 1,300 and everything else 904 / 904 unchanged; set source 390 → 456 / 660; recognizer 637 → 657 / 825;
GUI 2,784 → 2,803 / 3,000; Simple 462 → 467 / 600. `loc_budget.py` exit 0.

**Decisions / deviations (with the reason):** (1) `resume` after the session claim, not before `begin`: a refused start
must not reset a live session's clocks; (2) no re-slice inside a song (V22-02): a rebuild makes a fresh conductor and
would undo piece 2; (3) no change to `help/mod.rs`: `appid` and `secret` were already redacted, a test proves it, and
`help/` is in the full "everything else" row; (4) the launch loader rides `load_setlist` (no registration line);
(5) the install moved to `setsource/` (its owner, room 204) so wiring went down; (6) "newest" is by modified time
(V22-03).

**Tech debt and hand-offs:** V22-01 … V22-07 (`reviews/2026-12-05-v22-tickets.md`); the rc.10 booth lines are in the
handoff.

**SDE position: ready for the review transaction; not for merge until it passes and CI is green.** UNVERIFIED on the booth (V22-01).
