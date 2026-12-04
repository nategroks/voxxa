# Current Handoff

## Round 3 strategy adopted (2026-11-27): read this before any V-step

- **Read first:** root `CLAUDE.md` (safety lines, budget rows, plugins, records), then `specs/2026-11-26-skills-and-context-layout.md`
  (where files go, the lane scan § 4.4, what each step reads § 5), then the step's block in `specs/2026-11-26-prompts-round-3.md`
  over `specs/2026-11-24-church-autoadvance-plan.md`. Founder decisions FA-01 … FA-77 and their effects: `specs/2026-11-24-founder-action-items.md`
  (batches of 2026-11-26/27 at the top). Every FA is answered; FA-76 is parked.
- **Order:** V7 (full scope) → V8c (ADR-036 position sources; task 0 = booth capture probe before any build) → F5 (founder) → V3e → V8b → … as the
  prompt pack's sequencing table. V7 adds the `position` row (estimate 300, cap 900) with the FA-54 rows.
  **V7 merged** (2026-11-27): `scripts/loc_budget.py` has the wiring row (1,288 / 1,438), `vad/` in the recognizer row (557 / 825), "everything else" 900 / 904, and `onset` 750, `input chain` 600, `position` 900, `health check` 450 at 0; ADR-028 is Accepted with amendment 1 (every row, estimate, cap, owner, step and the shares); ADR-001/003 amendment 1 records the `trace` line (FA-65); ADR-005 amendment 1 the licence inventory (FA-50). The row table below is current. Next: V8c (its Phase 2 check reads the wiring row's "left" and its ≤ 20 ceiling from ADR-028 amendment 1 § 5).
  **V7 PR #188 merged at 1ebfa69.** V8c task 0 artefacts (`scripts/lab/capture_probe.py`, `scripts/lab/capture_probe-RUN.md`) landed on `v8c/probe`; the founder's task 0 numbers (pasted as one JSON line) gate V8c's tasks 1–6. Nothing else in V8c starts before that; the lab's dry-run baseline for V3b task 8 is in the private lab (`reviews/2026-11-27-lab-r14-reanchor-lag.md`).
- **Staging → repo file map** (the records cite their staging names): `out/spec.md` → `specs/2026-11-24-church-autoadvance-spec.md`;
  `out/plan.md` → `specs/2026-11-24-church-autoadvance-plan.md`; `out/process.md` → `specs/2026-11-24-process.md`;
  `out/founder-action-items.md` → `specs/2026-11-24-founder-action-items.md`; `plan-round3.md` = `round2/52` → `specs/2026-11-26-prompts-round-3.md`;
  `round2/51` → `specs/2026-11-26-strategy-and-build-plan.md`; `round2/53` → `specs/2026-11-26-skills-and-context-layout.md`;
  `round2/40 … 47, 50` → `reviews/2026-11-26-r2-<nn>-<role>.md`; `out/adjudication.md` (round 1) → `reviews/2026-11-24-r1-adjudication.md`;
  the research report → `specs/2026-11-26-research-autonomous-following.md`, its notes → `specs/research-notes-2026-11-26/`;
  `out/adrs/022 … 036` → `adrs/` (033 is reserved for an aligner row, written only on an R5 pass); `out/kit/` stays in staging until V5 (kit-v0.1.0).
- **ADR status:** 022–036 are Proposed; their dated amendment sections are drafts that the named step accepts with its numbers.
  ADR-036 is at revision 1 (the lab's hash probe: 64-bit whole-frame hashes collide on lyric slides; 256-bit text-region hashes separate).
- **Lab (private, never committed), done 2026-11-27:** the V3d break-gate arm (gate alone loses at the live lag; on by default only with `head_min_words` = 2: ADR-031 amendment 4, `reviews/2026-11-27-lab-v3d-break-gate.md`); the R14 must-fixes, the `reanchor(slide, t)` hook with 18 pytests (ADR-031 amendment 3)
  and the capture probe for V8c task 0 (`reviews/2026-11-27-lab-r14-reanchor-lag.md`); lanes receive edit lists and numbers only. **Measured:** the
  live read lag is 2,148 ms median against the 1,000 ms replays assume; V3b task 8 breaks it down; offline follower numbers are optimistic by ≈ 1.15 s. **V3d port plan recorded** (`reviews/2026-11-27-v3d-port-plan.md` + addendum; PR #191 at 79388b6 and PR #192 at 3ff5302:
  `dr_show` reproduces the plan-order follower on P1, 33 of 33 lab tests, 13 of 13 mutants caught, reference move lists in the lab);
  **FA-78 open** (the follower row's cap).
- **Pre-existing names in this file and `status.md`** (the pilot church and the test song in older sections) stay per FA-12 (c); new text uses
  "the pilot church" and "P1". The lane scan runs on staged files only.
- **V3e, agent half (2026-11-29; `v3e/build` off 17468f8, draft PR): V8b, V3b task 5, V3d task 5 and V17 read `reviews/2026-11-29-v3e-freeshow.md`.** It holds the
  body shape, the index base and the key paths as (cited) source facts (`reviews/2026-11-26-freeshow-source-notes.md`, commit `c84386f3`), the founder checklist,
  the lab edit list, and the FS1–FS14 and LR1 rows, **all "not run"**: the verdict is **pending the founder's rows**, so the "V3e go / no-go" line and the verify latency
  V8b needs are not yet in. Scripts: `scripts/lab/freeshow_probe.py` and `freeshow_out.py` (250 of 250 lines after the review, self-tests in CI); sheet `kit/templates/presenter-test-card-fs.md`.
- **V3e review transaction (2026-11-29): `reviews/2026-11-29-ponytail-v3e.md`; PR #198 merged to main when its six CI jobs were green.** V8b reads its ticket 2 row (an operator's song change: compare the show on the output before each jump) and keeps `get_show` parsed-only pending the founder (deviation 5).
- **Security scan (2026-12-01): `reviews/2026-12-01-security-scan.md`.** Seven verified findings, none critical or high; SEC-01 (pin every workflow action to a SHA, no cross-workflow build cache in release jobs) goes with FA-88/FA-89; SEC-02 (model hash) before the next rc; the rest ride with V13s and V14. FA-98 open.
- **Look-back review (2026-11-29): `reviews/2026-11-29-build-process-review.md`.** Until its § 5 edits land, lanes run the lane scan from a script file (typed inline it loses the path and IP checks, § 2 P7) and start review sessions inside the worktree (§ 2 P6); FA-88 … FA-97 are open for the founder (renumbered at merge: V3b took FA-87).

- **Founder batch 13 (2026-12-01): FA-81 … FA-98 answered** (`specs/2026-11-24-founder-action-items.md`, top). Direction: one presentation
  suite at a time, FreeShow first (F5 → V3e, mirroring the Presenter service), then ProPresenter, Proclaim, OpenSong; everything builds and
  tests on this machine; the founder alone decides test and deploy dates. Still open: FA-85's approval date, S5 / S6 / S9, the rc.2 run record is closed: run 46700649311 proved V0 (`-O2` on both flag lines).
  `w2/housekeeping` carries SEC-01, FA-87 (a) and FA-89's `environment: release` with these records.
- **V19b slice 1 (2026-12-02; `v19b/build` off 052fe20, draft PR): what V14, V13s and slices 2–5 now have.** The shipped `:root`
  (`src/styles/main.css:1-25`) is tokens v2 with the ring teal: take the names as shipped (`--surface` = the spec's surface-1, `--text-dim` =
  text-muted, `--ok` = ok, `--accent` / `--accent-hover` / `--on-accent`, `--border-strong` for fields, `--r-control` / `--r-surface` / `--r-pill`
  / `--inset`, `--dur-*` / `--ease-*`, `--fs-*`, `--scrim`, `--surface-3` for overlay cards) and never V10's `--accent-strong` or `--field-border`;
  the e2e asserts the 34 tokens the overhaul mock shares equal the shipped ones, so V14's Run card CSS can be lifted from
  `tests/gui/overhaul-mock/overhaul.css` between the `@run-card` markers unchanged. The stage keeps its own `:root` (`stage.css:5-14`, no danger
  token); V14 task 1f's strip goes on `--stage-bg` / `--stage-text` with instant state changes. The constant tier has no motion and the one
  reduced-motion rule exists: add no transition to Simple mode, the Run card or the stage. Red is reserved: the unit test pins the rules that may
  paint `--danger`, so a new red rule must be added to that list on purpose. Rows: GUI 2,809 / 3,000 (191 left; V14's +15 and the slices' net ≤ 0
  fit), Simple 450 / 600. Records: `reviews/2026-12-02-v19b-slice1.md` (§ 9 the drafted tickets, V19B1-01 … 05 from the lane and 06 … 09 from the review), the closing table in
  `reviews/2026-11-30-v19a-tickets.md`. Slices 2–5 run after V14 (FA-84); slice 5 only if V14 has not taken the strip.
- **V19b slice 1 review transaction (2026-12-02): `reviews/2026-12-02-review-v19b-slice1.md`; PR #213, merge when CI is green.** Later lanes read: the Advanced badge has a `hold` class (amber with dark text, `main.css:67`, toggled at `main.js:871`) beside `listening` and `ready`, and `setListeningState` sets the badge's whole class (`main.js:720`), so a new badge state goes through those lines; Listen's hover is `--surface-2`, never the accent (pinned in `tokens.test.mjs`); the name keeps 12 px from the pill (`main.css:55`, an e2e row); GUI 2,810 / 3,000. The lane record's § 9 holds V19B1-01 … 09; the booth look checklist is the review record's § 6 (L1 … L11).

- **FreeShow project builder (2026-12-01, founder direction: mirror the Presenter service in FreeShow before anything else):** `scripts/lab/freeshow_project.py` (stdlib, `--self-test`) turns a plain-text order file (header / media / blank / song / text lines) plus the private `songs\*.txt` into one FreeShow `.project` (sections, media items, one show per song with a unique layout per FA-56, notes as slides). The founder runs it; the order file and the output stay in the private church folder; the script prints counts only. V17 moves it into the kit.
- **V8b (2026-12-01; `v8b/build` off a4e1cb3, one build lane, draft PR): the FreeShow driver v2 (ADR-032 Accepted); what V8c, V11, V17, V2, V15, Q12, Q13 and the founder now have is in the "V8b" section below.** Records: `reviews/2026-12-01-v8b-freeshow.md`, `reviews/2026-12-01-v8b-tickets.md`.
- **V8b review transaction (2026-12-02): `reviews/2026-12-02-ponytail-v8b.md`; PR #212, merge when CI is green.** Every later lane that touches the FreeShow driver reads its § 1 #1–#2: `clear_slide` empties the output's slide layer and `restore_output` undoes a Clear All only (`output/clear.ts:122`, `:24`, `:59-60`), so `unblank` is the one jump back to the slide `blank` hid, verified, and a jump while cleared lands in the hidden show (`freeshow.rs` `shown`, `on_output`, `jump`); the song select is exact-or-unique by name; the founder's checklist is the record's § 6 (V8B-1 … V8B-7, the two outputs and the lower third).
- **FreeShow displays guide (2026-12-01, founder-facing): `specs/2026-12-01-founder-freeshow-displays.md`.** Click-by-click setup of FreeShow's outputs on the booth PC against 1.6.7, written from the FreeShow source and the records and verified by three adversarial lenses (menus, records, booth logic). Screens from the founder's own Display settings: Display 2 (Vizio) = operator, the only screen with an enabled output (`Booth test`, a quarter-screen window); Display 3 (BMD HDMI) = the lower-third cable into the ATEM, no FreeShow output stored on it until switch day (Appendix A); Display 1 (Crestron) = room feed, nothing. The `Lower third` style (black, fade 500 ms kept, FA-57, Lower Third template), API password plus loopback firewall (FS2), the It Is Well test show via `freeshow_project.py --max-lines 0` (FA-56), the paste-back rows, an undo table. No calendar step (FA-91/FA-92). 18 open founder questions at its end; the Crestron feed's Sunday content and the installed version come first.
- **Booth session (2026-12-01 evening): `reviews/2026-12-01-booth-freeshow-session.md`; FA-99 … FA-101.** All three screens live in FreeShow (PROJECTOR on the Crestron, LOWER THIRDS on the BMD HDMI, locked); the lower third is Helvetica Neue bold caps, 64 px, 3 lines, bottom band; the Constellation keys input 4 on DSK 1 (luma, clip 25, gain 40, on air). FreeShow 1.6.7 reads styles/templates/projects from `Documents\FreeShow\Config\`, not `%APPDATA%\FreeShow\` (V17); a legacy `styles` key in `settings.json` is still applied; quit hangs with outputs showing (End task). Open: the background layer on LOWER THIRDS (armed), the ".240" box, FS2/API, the Sunday order.
- **FA-85 approved 2026-12-01 (with conditions) and FA-102 (bounded moves only, on the board's audio): `specs/2026-11-24-founder-action-items.md` batches 13–14.** V19b slice 1 is queued behind V8b; V8b builds FA-102's bounds checks and hold-on-mismatch (sent to the lane while building).
- **FA-103 / FA-104 (2026-12-02 interview): Planning Center Services order → FreeShow with the lower-third look (upper-case Helvetica Neue, ≤ 3 lines), no date, needs its own V-step after V8b; slide change ≤ 1 s from the segment's first word, lower preferred (last measured 2.15 s). Open: T-FS-VIDEO (a graphic's video not playing; founder tests tomorrow). `specs/2026-11-24-founder-action-items.md` batch 14.**
- **W5 (2026-12-03; `w5/canva-pull` off 68d9826, one build lane, draft PR): what the first real run, V17 and FA-103's order step now have.** `scripts/lab/canva_pull.py` and `scripts/lab/freeshow_place.py`; the exact first-run command lines (auth once, pull, FreeShow quit, place, relaunch), the per-install config keys with placeholders and the ten design decisions in `specs/2026-12-03-prompts-w5.md` §§ 2–3; the by-hand run's file shapes with FreeShow `file:line` in `reviews/2026-12-02-booth-freeshow-session-2.md` § 2 (what the placer writes); the placer's project write (`projects[id].shows`, section and show refs) is the model for FA-103's order step; V17 takes both scripts into the kit. Deferred: W5-01 … W5-08 (`reviews/2026-12-03-w5-tickets.md`); the Canva API shapes are from the documentation until the first run (W5-01). Founder batch 15: FA-105 … FA-110, T-FS-VIDEO closed (FA-109 and FA-110 go to V14).
- **W5 review transaction (2026-12-03; PR #214, merge when CI is green): `reviews/2026-12-03-review-w5.md`; what the first real run and V17 now have.** The first-run lines in `specs/2026-12-03-prompts-w5.md` § 3 changed: step 0 stores `CANVA_CLIENT_ID` and `CANVA_CLIENT_SECRET` with `Secrets.ts set` (neither was stored on 2026-12-03) and creates `%LOCALAPPDATA%\voxxa-canva\`, which holds the config and the token (never `%LOCALAPPDATA%\voxxa\`, the app's install folder); the first place replaces the rotation's 8 slides and the Announcements show's video, so every graphic must sit in its Canva folder first. File names now end in a 6-hex hash of the design id; `canva_pull.py` is at 250 / 250 lines (W5-15: the next change deletes first). On 1.6.7 FreeShow types media by the static list `src/frontend/values/extensions.ts:2-3`, not by `settings.json`, so V17 needs no check on the two settings lists. Deferred: W5-09 … W5-16 (`reviews/2026-12-03-w5-tickets.md`).

## V19b slices 2–4 (2026-12-04; `v19b/s234` off d1bc651 (rc.7), one build lane per FA-80; draft PR #217 (https://github.com/nategroks/voxxa/pull/217), the review transaction runs on it): what the review transaction, the Run row's owner, V16 and the founder now have

- **Records:** `reviews/2026-12-03-v19b-slices-2-4.md` (what landed by `file:line` at the head 0c7812a, the rows before → after per series and after the bridge, the tests and the pins changed with reasons, the screenshots by state at 420 px and 200 %, the gates and the Ship Audit rows 5 / 6 / 9 / 10 / 13 / 14 / 17 / 23 / 27 / 28 with evidence, the Quick Scan per slice, the Motion Pass, 20 deviations with reasons, the ticket rows V19B234-01 … -12, the sentences for the founder W1 … W19, the five open questions, slice 5's orphans), `reviews/2026-11-30-v19a-tickets.md` (closed: T-03, T-04, T-07, T-10, T-11's order half, T-13, T-15, T-17; updated, open: T-09 with its count, T-16 with the longer list), `reviews/2026-12-02-v19b-slice1.md` § 9 (V19B1-01, -05, -06's badge half, -08 closed; -02 the founder's cell; -04 and -06's stage half covered by V14's strip; -09 measured, open), "V19b 2–4" entries in `decisions/sde` and `decisions/qa`.
- **The review transaction has:** three series it can read on their own (slice 2 d9d6e42; slice 3 651c0a0 → 85d4889, each item its own commit, the tile last; slice 4 c8e9d1d → 32d678a with the fix 6f2da89, the bridge c1e66d0, then 0c7812a) and override 15's consequence stated once; the Tab order ruling (DOM order is the reading order; the walks start from a corner click because Chrome keeps its Tab starting point at the last focused element); the e2e exceptions and why (`#run-card *`; a slider or a checkbox by its label row; the diagnostic modal's and the health page's wraps asserted as they are, V19B234-09 / -07); the one asset (the founder's lockup file cut to 480 px, 56 KB, a palette PNG); every pin that changed (`tokens.test.mjs:58 :168`) with its reason.
- **The Run row's owner has:** V19B234-02 (`run.css:28`: Check's 24 px beats the 44 by source order, its box 77 × 24 after the link change), -03 (two button bases for one role), -04 (the unscoped `kbd`), -06 (`.run-overlay .card` without `--shadow-overlay`), -08 (the toast's inline route while Simple mode shows: no fixed `bottom` clears the status at 210 × 300 and STOP at 420 × 600 at once; the four rects in the record § 8).
- **A later Simple or Advanced slice has:** V19B234-09 (the diagnostic modal traps no focus, Escape does not close it), -10 (the guide from Advanced leaves `#app` reachable), -11 (the meter and detection rows clip at 420 × 600 while detection shows: the brief's shrink, a craft tell), -12 (the badge's longest state 1 px over the header at 210 CSS px).
- **V16 has:** C-11's 25 capital "Voxxa" lines (unchanged here) and the lockup asset to reuse (`public/voxxa-lockup.png`).
- **The founder has:** questions 1–5 (the zoom hotkeys; the badge's three words; FA-110's reach over S3 / S4, S5, S6, S9 and the ten raw-error lines; the welcome sentence under the tile or a welcome step; nothing to approve on the budget, both T-17 and the tile fit) and the drafts W1 … W19 in the record § 10; FA-83's S3, S4, S7 shipped word for word, S5, S6, S9 untouched.
- **Budget after the step** (tokei 15.0.0): GUI **2,781 / 3,000** (−44), Simple **461 / 600** (−3), health 191 / 450, Run 249 / 350; every Rust row unchanged; no cap moved; no dependency.
- **Tests:** `test:gui` 57 → 59; e2e 433 → **549 passed, 0 failed**, 0 CSP violations; cargo 364 passed, 0 failed, 1 ignored; the media guard 5 passed.
- **Next:** the review transaction on the draft PR; the founder's five answers; the Run row's owner on V19B234-02 and -08; V16 (C-11); the stage's two word swaps (S1 / S2, T-12) once the cells apply (slice 5's orphan, the record § 12).
- **V19b 2–4 review transaction (2026-12-04; PR #217, merge when CI is green): `reviews/2026-12-04-review-v19b-slices-2-4.md`.** Later lanes read: `.song-strip` never shrinks (`flex-shrink: 0`) and the Slides column fits 420 × 600 with detection shown to the pixel (Blank's bottom 584), so any Slides change that adds height must take it from elsewhere (V19B234-11 is the next Advanced slice's first item); `.tabs` and `.controls` wrap at 200 %; `.fr-actions .primary-btn` sits at the right edge in both cards; `.s-link` reaches the health page's inline links (`.h-link` resets `min-height`) and `#run-check` (V19B234-02); the pressed line sets `--text`; webview `console.error` reaches no saved log (V19B234-13); tickets V19B234-13 … -17.

## V14 (2026-12-03; `v14/build` off 08425aa, one build lane per FA-80; draft PR #216 (https://github.com/nategroks/voxxa/pull/216), the review transaction runs on it): what V11, V12, V8c, V15, V18 and the founder now have

- **Records:** `reviews/2026-12-03-v14-minder-ui.md` (every row and test by file:line, the screenshots by state at 420 px and 200 %, the contrast numbers, the latency cost on the move path (0), the Quick Scan, the deviations with reasons, the NEW sentences for the founder), `reviews/2026-12-03-v14-tickets.md` (V14-01 … V14-12; V13S-14 closed), ADR-017 amendment 1 (FA-21: the first line of the current and next slide, operator window only), ADR-028 amendment 4 (the Run row at 350, 248 used), ADR-003's `operator` row (codes 7–11), "V14" entries in `decisions/sde`, `qa`, `security`, `architect`.
- **V11 has:** the card's contract for its line: a `trace` GUI event `kind: follow` with `why` (1 heard the words, 2 kept pace, 3 you pressed Next, 4 you pressed Back), `certainty` (0 lost, 1 not sure, 2 sure; the card settles it over 2 windows) and `next` (a setlist-global slide index: NEXT then says "likely" on a rehearsed song voxxa moves); a `suggestion` event `{song}` that opens the card between items; `suggests` on the card's state for the suggest-only tier (`src/run/logic.js:49`); the re-anchor's follower side (`FollowerConfig.manual_grace_ms`, the evidence drop, `no_send_within_manual_grace`) is V11's port (V14-01); the conductor side and the GUI rule are built and tested.
- **V12 has:** the `rehearsed` input of the card (the "Not rehearsed, so I may be a little late." note) and the badge's suggest-only input wait for the per-song status to reach `check_ready`'s report (V14-02).
- **V8c has:** `confirm_position(delta)` (`src-tauri/src/commands/mod.rs:424`, through `Sent::resume` since the review: only while uncertain, only by one), the one clearer the Resume card calls: the count moves by the answer, no key is sent; a read-back that clears the flag itself replaces the card on API apps (V14-10).
- **Every screen has:** `get_status.following` (0 following, 1 holding, 2 stopped) and `position_uncertain`, polled every second; the `operator` trace now also announces a manual move (7 Next, 8 Back one) and the Resume card's answer (9, 10, 11); HOLD and STOP FOLLOWING from the screen through `follow(op)`; `step_manual(delta)` in place of `next_slide_manual` / `prev_slide_manual` (the Advanced panel's two buttons and the mock follow).
- **The founder has:** the NEW sentences of the record's § 12 (the no-slide hold forms, the Off confirm, Back, the stage header's two words, Check); his "Session log: YES" (FA-114) built as task 1g, last and in its own commit: every Sunday in Simple mode now leaves `session-YYYYMMDD-HHMM.jsonl` in the sessions folder with every HOLD and STOP in it and no heard word (`voxxa-eval --service-report` reads it); FA-21 built as answered (the first line in this window only; the stage shows none of it); one deliberate change from the mock: the stage strip changes state instantly (the constant tier) instead of fading.
- **Budget after V14** (tokei 15.0.0): Run 248 / 350 (new); session log 284 / 570 (new, FA-114); Simple 464 / 600; health 191 / 450; GUI 2,824 / 3,000; wiring **1,398 / 1,438** (40 left against the open ceilings V8c 20, V11 20, V9 10: 10 over their sum, under the cap); everything else **903 / 904**; voxxad 593 → 421 / 600; hotkeys 59 / 174; readiness 1,291 / 1,300; every other row unchanged. No cap raised; no new dependency.
- **Tests:** `cargo test --features cli` 355 → **359 passed, 0 failed, 1 ignored**; `test:gui` 43 → 57; e2e 351 → **426 passed, 0 failed**, 0 CSP violations; replay byte-identical.
- **Next:** the review transaction on the draft PR; the founder's read of the NEW sentences and the 1g row; V11 (the follow line, the suggest tier, the re-anchor's follower side); V18 slice 2 (card v1 on the shipped words, V14-12).
- **V14 review transaction (2026-12-03; PR #216, merge when CI is green): `reviews/2026-12-03-review-v14.md`.** Later lanes read: the Resume card asks about `get_status.sent_slide` (voxxa's count, `Sent::global`) and answers through `Sent::resume` (only while uncertain, −1, 0 or 1); the screen's `follow` takes `stop: bool`; a step is one slide (`dispatch::step` refuses 0); the app holds an event's log lines through its dispatch and writes them after it, or before an operator line that lands meanwhile (`session::hold_into`, `flush_into`: `t` never goes back); the stage window polls `get_status` every second and shows "You're driving" while Off; wiring 1,408 / 1,438, 30 left against V8c 20, V11 20, V9 10 (V14-25); V11 owns V14-19 and V14-24; the founder's word on titles in the app's log (V14-17) and the booth checklist for rc.7 (the record's § 5).

## V13s (2026-12-03; `v13s/build` off 002d1cb, one build lane per FA-80; draft PR #215, the review transaction runs on it): what V14, V12, V11, V15, F7 and the founder now have

- **Records:** `reviews/2026-12-03-v13s-readiness.md` (every row and test by file:line, the contrast numbers, the screenshots by colour, the latency cost of each threshold, the deviations, the NEW sentences), `reviews/2026-12-03-v13s-tickets.md` (V13S-01 … V13S-13; V13S-01 answered (a), V13S-13 the slimming pass), ADR-034 Accepted, ADR-028 amendment 3 (the readiness cap amended to 1,300 the same day), founder batch 16 (FA-111 … FA-113; FA-17 and FA-21 answered), "V13s" entries in `decisions/sde`, `security`, `sre`, `qa`.
- **V14 has:** the three post-state sentences as one pure function in `src/health/logic.js` (`HOLD.holding(n, m)`, `HOLD.watchdog(n, m)`, `HOLD.stopped()`: colour, sentence, runbook; no second copy), `RUNBOOKS` with the three new names, `/state`'s `health` (1 green, 2 amber, 3 red; 0 before any check) and the watchdog's `trace` GUI event `{kind: "watchdog", t, reason_code, value, action}`; the page it opens is `openHealth(songs)` from `src/health/health.js` (a promise: true on Start Songs). The approved words (FA-110) are pinned in `tests/gui/health_logic.test.mjs`; six NEW sentences await the founder (the record § 11).
- **V12 has:** `readiness::manifest::Manifest::{now, write, read, diff}` for the `--learn` stop (a known song keeps its `practice_fp` and `status`; `promoted` lets voxxa move it), and the report's `demote` list (song positions) to apply with `--confirm … --status demoted` (V13S-05).
- **V11 has:** `WatchdogConfig` (five thresholds, `<data dir>/voxxa/watchdog.json`); the follow line's `lost` count is the one demotion trigger the report still owes.
- **The founder has:** `voxxad --check-ready --setlist … --presenter freeshow --device <name> --manifest <json> --write-manifest <json> --canary <recording>` printing 11 lines of `name code number colour`; the three runbooks; the checklist's "run the check, read the colour"; V13S-06 (one run on the booth with FreeShow open to verify the LAN self-probe against the firewall rule).
- **Budget after V13s** (tokei 15.0.0): health 182 / 450; Simple 457 / 600; wiring **1,384 / 1,438** (54 left; the open ceilings V8c 20, V11 20, V9 10); voxxad **593 / 600**; everything else **901 / 904**; voxxa-eval 599 / 600; service report 240 / 720; **readiness 1,285 / 1,300** (approved at 900 on the 300 estimate; measured 1,285 built; FA-111 amended the same day under the founder's "add what lines you need then we can refine later": the cap at the measured number plus the V12 write it owes, never higher; the slimming pass is V13S-13; 15 left, so any later line in the row needs that pass first). No cap raised at any step. `sha2` is the one new direct dependency (already in the lock).
- **Tests:** `cargo test --features cli` 334 → **351 passed, 0 failed, 1 ignored**; `test:gui` 42; e2e 350 (0 CSP violations); replay byte-identical.
- **Next:** the review transaction on the draft PR; V14 (the Run screen draws the post-states and opens the page), V12 (the manifest at `--learn`), the founder's `--check-ready` run on the booth.
- **V13s review transaction (2026-12-03; PR #215, merge when CI is green): `reviews/2026-12-03-review-v13s.md`; what V14, V12 and the founder now have.** STOP FOLLOWING re-arms only after a check without red (`Shared::rearm`, health 1 or 2; `checked(health)` takes no `can_start`), refused before the microphone opens with "I'm still stopped until a check shows no red. Choose Songs to run it." (new for the founder); the heartbeat starts fresh per session; a Resume re-holds within a tick when the cause persists; the check has a fifth tech-lead row `manifest` (mask 1 build, 2 model, 4 backend, 8 FreeShow; `--check-ready` prints 12 lines) and the page hashes the loaded model (+2.6 s per check with Small, V13S-23); the page's top line counts the tech lead's rows (`healthState(rows, hidden)`, `techColour`, `TECH` labels incl. "Rehearsal match"); the check page leaves a running session's HOLD and keys alone, and F13/F14 move nothing with no session; V14 reads a watchdog hold from `/state` (its `trace` line is late during a block, V13S-14); `--service-report` refuses `--truth-from-screen` (two checklist steps); the founder's booth checklist for rc.6 is the record's § 5 (`voxxad` comes from the checkout: the installers carry voxxa only). Deferred: V13S-14 … V13S-25 (V13S-25: the GUI keeps no session log, so a Simple-mode Sunday has no service report; Q9-02 is the founder's).

## V8b (2026-12-01; `v8b/build` off a4e1cb3, one build lane per FA-80, draft PR; the review transaction runs on it): what V8c, V11, V17, V2, V15, Q12, Q13 and the founder now have

- **The driver** (`src-tauri/src/presenters/freeshow.rs`, 249 / 400; built and re-read on FreeShow 1.6.7, tag `v1.6.7`, commit 436d4b6): `goto_slide(i)` reads `get_output` (show, layout), refuses with `OTHER_SONG` if the output holds another show than the one voxxa selected, sends `index_select_slide {showId, layoutId, index: i + 1}`, reads back once within 750 ms and returns `CtlError::Unverified("FreeShow shows a different slide.")` on a mismatch or no reply (no retry; one `[FREESHOW] trace {"kind":"verify",…}` log line, numbers only). `select_presentation(title)` maps the title to a show id (`get_shows` at connect, `dispatch::title_key`/`norm_name`), sends `index_select_slide {showId, index: 1}` (on 1.6.7 `name_select_show` only opens the editor, `apiHelper.ts:45-57`), reads back and answers `Ok(true)` only on an id match. `current_state()` is `{slide_index (0-based), presentation_id}`; `Capabilities::FULL`. `connect` probes once without the bearer and refuses an open API ("FreeShow's API has no password. Set one in Settings → Connections.") unless `PresenterConfig.require_password == Some(false)`; the bearer goes only in `Authorization`; the send list is seven names, the never-call list (Decision 10 + `get_show`) is refused in code.
- **Dispatch** (`dispatch.rs`): on `new_song || operator` the goto branch calls `p.select_presentation(title)` before `presentation_is`; `Ok(false)` keeps the blank-and-ask; an ids-only state (`presentation_id` set, no name) trusts the operator's chip; a goto's `Unverified` calls `sent.mark_position_uncertain()` and leaves `sent` where it was. `norm_name` and `title_key` are `pub`. **`drive` has a sixth parameter, `song_slides: Option<usize>` (FA-102):** the song's slide count as the loaded setlist defines it, from `Conductor::bound(&action)` (0 for a song outside the order); a Goto at or past it is refused before any request with `slide N is past the song's M slides` and marks the position uncertain; `commands::dispatch` and voxxad's sink read it under the conductor lock and release the lock before the move; tests pass `None` (unchecked) or a count. The FreeShow driver adds the show side: `get_show_layout` once per show, a jump past the show's last slide refused before sending (`FreeShow's show has no such slide.`, the numbers in the log).
- **V8c has:** `current_state()` as its FreeShow position source (ids and index, one `get_output`; the lower-third output is the first active output on the booth, `output.ts:675-684`); the pre-read per jump can become its cached read (−1 line, ticket V8B-PREREAD) once it polls.
- **V11 has:** the Tier A jump interface: `capabilities().can_goto_slide`, `select_presentation`, `goto_slide`, `CtlError::Unverified`; the Tier B rule is unchanged (ADR-031 § 7; ADR-006 amendment 1).
- **V17 has:** `get_shows` through `show_list` (`freeshow.rs:206`); `get_show` is on the never-call list until V17's layout file lifts it into the parser (keep `settings.activeLayout`; ticket V8B-SELECT-LAYOUT).
- **V2 / V15 have:** the `verify` log line (`result` 0/1/2, `index` read back, `t_sent`, `t_ack`); the session-log `screen` line is not written (no `--watch`, V8B-WATCH; no `Event::Trace` channel from a driver, V8B-TRACE).
- **Q12 / Q13 have:** the stub `tests/common/freeshow_stub.rs` and `tests/fixtures/freeshow/` as the FreeShow fixture; `State { password, locked, delay, delay_from_move, out, land_on }`; every request captured (`target, headers, body, raw`).
- **The founder has:** the contract checklist V8B-1 … V8B-5 on the test card and in the record § 6 (connect with the password; slide 1 then 2 with two `verify` lines; a song change under `--presenter freeshow` with `VOXXA_FS_KEY`; three hand clicks read back; a request without the password → 401). The GUI panel takes the password (Advanced → FreeShow); voxxad takes it from `VOXXA_FS_KEY`.
- **Budget after V8b** (tokei 15.0.0): presenters 1,397 → **1,547 / 1,942** (+150 of 150; 395 left, V8c 30 still fits); wiring 1,348 → **1,373 / 1,438** (+25 of 30; 65 left); conductor 1,169 → **1,177 / 1,200** (+8, `Conductor::bound`, FA-102; not in the brief's rows); voxxad 595 → **597 / 600** (3 left); GUI 2,860 → **2,869 / 3,000**; everything else 895 / 904 unchanged. No cap moved. The row table below is updated and V8b's wiring ceiling row is spent.
- **Tests:** `cargo test --features cli` 316 → **333 passed, 0 failed, 1 ignored** (`tests/freeshow.rs` 15, `tests/dispatch.rs` +3 −1). Replay byte-identical.

## V3b, code tasks (2026-11-29; `v3b/build` off 808274b, draft PR): what V11, V13s and the founder now have

- **V11 reads ADR-030 (with its amendment 1 and the V3b addendum) and `reviews/2026-11-29-v3b-port-plan.md`:** the onset module goes in the `onset` row (`aligner/onset/`, cap 750, est. 230), reads `InputChain::degraded()` and calls `note_band_before_onset()`; the detector emits `break(gap_ms)` to the follower; the 13 cases of `scripts/lab/onset_gate_cases.py` become Rust tests with the same names; the Python reference is the oracle.
- **V13s has:** `Trace::Level` lines (peak, RMS, floor, hum share at 60/180/300/420, `degraded`, `why`) once a second in the session log when a caller passes an `InputConfig` to `listen::run`; nobody does yet (**FA-87**). Its Sound row decides where the config lives if the founder answers (b).
- **The founder has** the empty checklists for tasks 3, 4, 5 and the task 8 plan in `reviews/2026-11-29-v3b-onset.md` §§ 5 to 8. V3's booth cells are still empty (deviation recorded there).
- **Rows after V3b (with its review):** input chain 161 / 600; wiring 1,348 / 1,438 (90 left); recognizer 637 / 825 (188 left); voxxad 576 / 600 (24 left); everything else 895 / 904 (9 left).
- **V3b review transaction (2026-11-29): `reviews/2026-11-29-ponytail-v3b.md`; PR #203 merged to main when its six CI jobs were green.** V11 reads its § 7 ticket V3B-R3 and the reference rules' fix (dead reckoning restarts at an onset, pinned in `onset_move_keeps_word_search_width`); the step that answers FA-87 reads V3B-R2; `InputChain::start` is the one call that sets the VAD's band gate (and clears it with `None`).

## V5a (2026-11-27/28; lanes `v5a/10x` and `v5a/ponytail` off 54d841e; final `v5a/final` off 3ff5302): what V3d, V11, V17 and V18 slice 1 now have

- **Records:** `reviews/2026-11-28-v5a-comparator.md` (the choice, the grafts, the gates, the scan counts per commit), `reviews/2026-11-27-v5a-10x.md`
  (the base lane; kit fix list F1–F14) and `reviews/2026-11-27-ponytail-v5a.md`. Commits on `v5a/final`: eb1d5a6 kit; 4a1fae9 guards; 893fb9e
  importer; 9f260d5 kit text and 85677b7 test pins from the ponytail lane; 397f207 the ponytail record; the records commit. Draft PR #193; the
  `kit-v0.1.0` tag goes on its merge commit (layout § 4).
- **`kit/` exists** (42 files): `README.md` with the FA-47 tier table, `private-folder.md`, 27 templates (6 binding profiles, `lab/pyproject.template.toml`),
  prompts 01–08, 5 skills. No congregation notice (FA-70). `.github/CODEOWNERS`: the founder owns `kit/prompts/**`, `kit/skills/**`,
  `kit/templates/bindings/**`. `.gitignore` refuses `church-profile.json`, `layout.json`, `*.service.json`, `songs.csv`, `practice/`, `sessions/`,
  `session-*.jsonl`, `truth.jsonl`, `*.sqlite3*`, `manifests/`, `reports/`; the kit templates carry other names and stay tracked;
  `fixtures/recordings/*/truth.jsonl` and `src-tauri/tests/fixtures/voxxad/session-*.jsonl` are re-included by path (a public `truth.jsonl` or
  `session-*.jsonl` anywhere else needs its own negation line).
- **V3d and V11 have:** `Song.sections` filled by the `.txt` importer (`src-tauri/src/importers/txt.rs`): a label line (`Verse 1`, `Chorus`, `Refrain`,
  `Bridge`, `Tag`, `Pre-Chorus`, `Intro`, `Outro`, `Ending`, `Interlude`, with or without a trailing number and colon) starts a `Section` covering the
  slides up to the next label; `refrain` reads as Chorus; pre-chorus, intro, outro, ending and interlude read as `Other`; a label with no slide is
  dropped; slides before the first label are in no section. `Slide.kind: Option<String>` (`src-tauri/src/aligner/mod.rs`) is `Some("credit")` for a
  slide whose first line starts with `Credit:` (exact case; that slide is in no section) and is never written otherwise; `Slide::new(id, text)` is the
  plain constructor every importer uses. Nothing reads `kind` yet: V11's credit gate and jump edges are the first readers (a `SlideKind` enum may come
  then). Tests: `src-tauri/tests/txt_sections.rs` (3). Every committed setlist and session log serialises and replays unchanged (replay refuses a
  setlist whose fingerprint changed, so a passing replay is the byte-for-byte proof).
- **V17 has:** the README tier table; `church-profile.template.json` (`presentation_app_tier`, `freeshow_version`, `stage_display`, `stream_capture`,
  `scripture_source`, `announcement_items_per_service`); `templates/bindings/*.json` (`freeshow.json` carries FA-57's 500 ms default and
  `require_password`; V8b finalises); `templates/repertoire-inventory.template.csv` (draft); `templates/presenter-test-card.md` FS1–FS20 (FS10 skipped
  per FA-53; FS12 and FS19 per FA-57).
- **V18 slice 1 has:** `templates/minder-role-card.md` v0 (FA-61 wording: a manual move re-anchors, no demotion; no "AI" on any card, FA-70),
  `templates/rota.template.csv` (columns only), `templates/incident.template.md` (a V13s draft); the README's step table and skill list to extend
  (steps 11–12, prompts 09/10, the sixth skill); no notice template.
- **V5b (deferred behind the first autonomous Sunday, R17) still owes:** `kit/tools/songcheck.py`, `kit/tools/kit_check.py`, the kit tools row (300),
  the media-guard test and CI job for the church file names (a forced add still gets through `.gitignore`), `licensing.rs`'s
  `fixtures_carry_an_allowed_licence`, the `budgets` job's `kit_check` line, the fake second church. Until then the kit's checks are the media guard,
  the lyric-key grep `git grep -nE '"(text|lyrics|slides|words|run)"' -- 'kit/**/*.json'` and the lane scan. The other importers still write
  `sections: Vec::new()` (ADR-016 names them as a later step).
- **Budget after V5a** (tokei 15.0.0, 2026-11-28, `v5a/final`): conductor 1,169 / 1,200 (31 left), importers 1,373 / 1,600 (227 left), everything
  else 894 / 904 (10 left); no other row moved; the row table below is updated (the "as of V7" sentence above it keeps V7's figures; the table is
  current). **ADRs:** 026, 027, 029 Accepted 2026-11-27 with amendment 1 each; 022 stays Proposed (its § 7 is built).
- **Next after V5a: V2** (eval columns), then V8-lite, V13a, V10 mock, V18 slice 1; V8c still waits on the founder's probe line (task 0).
  **FA-78 is open** (the follower row's cap, from the V3d port plan).

## V2 (2026-11-28; `v2/final` off 8df5893, base the ponytail lane; PR #194): what V3b scoring, V3d, V6, V13s and V15 now have

- **Records:** `reviews/2026-11-28-v2-comparator.md` (the comparison column by column, the song-start ruling, the gates, the budget rows, the scan
  counts), beside `reviews/2026-11-28-v2-10x.md` and `reviews/2026-11-28-ponytail-v2.md`; `decisions/sde/church-autoadvance.md` and
  `decisions/qa/church-autoadvance.md` ("V2"). Commits: 313f37e eval code and tests (ponytail 92f6d66), 47553a3 prompt 07, 9c11ab5 the per-fixture
  pins, 11cbcdc the 10x graft, then the records commit.
- **V3b scoring and V3d have:** nine columns after the eight names in `voxxa-eval`'s table (`src-tauri/src/cli/voxxa-eval/score.rs`, `V2`,
  `Metrics::v2`): `on_time_1500 tight_300 early_300 early_1000 wrong_per_10_songs hidden_mid_song song_start_median_ms song_start_p95_ms wrong_slide_s`; the per-row signed error (`score::delays`, `Metrics.signed` for the other rows and `.starts` for the song starts); the
  50 ms screen walk (`score::screen_time`); `--actions <file.jsonl> <fixture dir>` to score a saved action list (the lab follower, a
  `voxxad … > actions.jsonl` run) against one fixture's truth with the same scorer, errors naming the file and line only. The eight names,
  `baseline.json` and the 1 s match window are unchanged; the early counts use the signed error (a 0.9 s early move is a hit and an `early_300`; a
  1.2 s early move is a false advance and an `early_1000`). **Ruling:** a song start is a slide row whose previous truth row is not a slide of the same
  song (the first row, the row after a blank, a new song); `on_time_1500` and `tight_300` are shares of the other rows, missed ones included, `-`
  with none; "current" in the wrong-move rule is the row being sung at the goto's time. Total row on the committed fixtures `0.25 0.00 0 0 0.00 0 2800 3900 74.30`.
- **V6 has:** truth v2 is still its own (`last_ms`, `talk_start`, `talk_end`, `song_end`): `screen_time` cannot tell a song's end, so a blank after
  the last truth row is never a hide until `song_end` lands; the spec's early-hide clause of "wrong moves" needs `last_ms`.
- **V13s has:** the **`--service-report` writer as its task 7** (from V2 task 6 as written; deferred 2026-11-28, **FA-79** open on the row: cap 750,
  a `report.rs` row at 150, or the proposal beside the readiness row; (c) recommended). The design, measured at about 50 lines in its leanest form
  and 93 + about 50 in the 10x lane's, is in `reviews/2026-11-28-v2-10x.md` § 6 (the field set, `trend.csv` header, FNV-1a config hash, the
  numbers-only walk test) and on the 10x lane's local branch `v2/10x-full-held` (never pushed). S1–S4's inputs are already the eval columns
  (`false_advances`, `early_1000`, `wrong_slide_s`, `recall`, `on_time_1500`). `kit/prompts/07-review.md` reads the `--actions` table until then.
- **V15 (and V8b/V8c) have:** `--truth-from-screen <session.jsonl>` (FA-66): truth from `trace` lines of `kind: screen`, reading only `t` and
  `slide` (the slide's index in the whole setlist, as `global` on action lines; `score::parse_screen`), every other field ignored so V8c's list can
  grow; `setlist.json` beside the log; header `truth: operator-timed`; `n/a` in every timing cell (median, p95, blank, unblank, `on_time_1500`,
  `tight_300`, `early_300`, `early_1000`, the song-start cells); the Correct bar prints. When V8c writes the `screen` field list into ADR-003's table,
  check the index meaning against `parse_screen` and keep `t` and `slide` stable.
- **Budget after V2** (tokei 15.0.0, `v2/final`): voxxa-eval 488 → **594 / 600** (6 left); no other row moved; the row table below is updated. ADR-015's
  review trigger ("more than 600 lines") is marked reached; FA-79 answers it.
- **Process:** lanes build in separate target directories from V8-lite on (`specs/2026-11-24-process.md` § 3 item 3, dated line): cargo's lock covers
  compiling, not running, and identically named test binaries collide; `-j 2`, one cargo command at a time.
- **Next after V2: V8-lite**, then V13a, V10 mock, V18 slice 1; V8c still waits on the founder's probe line (task 0). **FA-78 and FA-79 are open.**

## V8-lite (2026-11-28; `v8l/final`, the comparator's merge of `v8l/10x` and `v8l/ponytail` off 82ddbf0): what V8b, V11, V13a, V13s and V14 now have

- **Records:** `reviews/2026-11-28-v8-lite-comparator.md` (the three rulings, base and grafts, gates, the scan counts), beside the lane
  records `reviews/2026-11-28-v8-lite-10x.md` and `reviews/2026-11-28-ponytail-v8-lite.md`; `reviews/2026-11-28-v8-lite-tickets.md`
  (plan V8 steps 2–4 as V8L-01 … V8L-03 for the FA-02 batch, not filed); `decisions/sde/church-autoadvance.md` and
  `decisions/security/church-autoadvance.md` ("V8-lite"); ADR-025 Accepted for §§ 1–4 and § 6 with a dated status note (§ 5 deferred
  per FA-33 (a); § 7 Proposed). Commits: d2eb6b9 (the 10x lane's code and tests), 55ac7bd (the song per key, from the ponytail lane),
  21e2638 (the manual step's confirm, from the ponytail lane; the hold as a match arm), 35209c6 (ADR-025 and the tickets), e911cf7 (the
  two merged with the ponytail lane's citations and paths), then the records commit.
- **The flag (ADR-025 § 2):** `Sent::position_uncertain` is a **private** field (`src-tauri/src/dispatch.rs:28`), read with
  `sent.position_uncertain()` (`:44`). **One setter:** `Sent::mark_position_uncertain()` (`:35`), called at `:209` (a key that fails
  after one went). **One clearer:** `Sent::confirm_position()` (`:40`), called at `:163` (an operator Goto: the song chip), `:248` (the
  raw key with no song active) and `src-tauri/src/commands/mod.rs:604` (`manual_step`: the operator's Next or Back with a song active,
  which the buttons and the HTTP API reach, before its conductor-path Goto is dispatched). Nothing else can write it: a `Sent { .. }`
  literal outside `dispatch.rs` no longer compiles; build one with `Sent::default()` and the public fields.
- **While set:** `drive` holds a conductor Goto (`dispatch.rs:145`, a guarded match arm after the Blank and Unblank arms) with
  `CtlError::Other(UNCERTAIN_MSG)` (`:52`): the GUI shows it as the red "didn't take the last slide change: …" sentence
  (`src/simple/logic.js:23-27`), voxxad logs an `error` line; `sent` does not move; nothing is sent. A conductor Blank or Unblank moves
  no slide and goes through; operator actions pass (an operator Goto clears, an operator Blank does not).
- **Per key:** `(sent.global, sent.song)` follow each key that went (`:214`): the song in the target song's slots, so `step_from`'s
  WorshipTools blank count holds after a lost key (`tests/worshiptools.rs`, `a_lost_key_in_a_song_change_keeps_the_blank_count`). A
  first key that fails sent nothing (the guard's pre-send refusal) and keeps the position certain: Q9W's amber flow is unchanged.
- **V8b has:** call `sent.mark_position_uncertain()` after a verify mismatch or timeout (ADR-032 Decision 7) from `drive`'s goto
  branch; the hold and the refusal exist, before any driver path, so a goto driver is held like a stepping one
  (`an_uncertain_position_holds_every_driver_until_the_operator_moves`). ADR-025 § 6's "stay blank if any step fails" is V8b's own
  trailing unblank, not built here.
- **V13a has:** `holding` and `following_stopped` go beside it with the same shape (a private field, one setter, one clearer, a
  reader); `/state`'s `position_uncertain` is `sent.position_uncertain()`; hotkeys whose Next and Back route through
  `commands::manual_step` (as the buttons and the HTTP API do) already confirm.
- **V13s has:** the watchdog's hold calls the setter or its own flag beside it (ADR-034 §§ 2–3).
- **V14 has:** the badge and "Not sure. Holding slide n of m." (FA-62) read `sent.position_uncertain()`; the Resume card (ADR-025 § 2)
  becomes the clearer's next caller; it may list `UNCERTAIN_MSG` in `AMBER_ASKS` (`logic.js:11`). `tell_gui` (`dispatch.rs:120-122`)
  still tells the GUI the Goto's target after a partial run.
- **V11 has:** Tier B steps run through the same loop; nothing to add.
- **Budget after V8-lite** (tokei 15.0.0): wiring 1,288 → **1,308 / 1,438** (+20, the ceiling to the line: `dispatch.rs` 147 → 166,
  `commands/mod.rs` 744 → 745; 130 left); no other row moved; no cap raised; no dependency. The row table below is updated and
  V8-lite's ceiling row is spent.
- **Tests:** `cargo test --features cli` 286 → **290 passed, 0 failed, 1 ignored** (`tests/dispatch.rs` 13 → 16: the two named tests
  and the goto-driver hold; `tests/worshiptools.rs` + 1). Replay byte-identical (the eval step exit 0, the eight numbers and the nine
  columns identical).
- **Next after V8-lite: V13a** (hotkeys and routes; its flags `holding` and `following_stopped` sit beside this flag with the same
  one-setter-one-clearer shape), then V10 mock, V18 slice 1; V8c still waits on the founder's probe line (task 0). **FA-78 and FA-79
  are open.**

## V18 slice 1 (2026-11-28; `v18/final` off 155180e, the comparator's merge of `v18/10x` 72b1405 and `v18/ponytail` 0d7602f off 82ddbf0; kit and docs only): what V10, V14, V18 slice 2, V13s, V5b and F6 now have

- **Records:** `reviews/2026-11-28-v18-slice1-comparator.md` (the six rulings, base and grafts with hashes, word counts, gates, the scan counts per
  file per commit, open points), beside the lane records `reviews/2026-11-28-v18-slice1-10x.md` and `reviews/2026-11-28-ponytail-v18-slice1.md`;
  "V18 slice 1" entries in `decisions/product-manager`, `decisions/qa` and `decisions/security` (+ their indexes). Commits: d7c5f24 (the ponytail
  kit commit 2aeb3ad cherry-picked), 64a1bc2 (the grafts and rulings), then the records commit. The V5a line above ("V18 slice 1 has … columns
  only") is superseded by this section.
- **The kit has:** `kit/templates/minder-role-card.md` card v0 (45 lines, 350 words on the prose lines; WorshipTools Presenter; today's product:
  Simple mode's light, Presenter in front, no controls before V13a); `kit/templates/rota.template.csv` (6 columns, 8 placeholder Sundays from
  2026-12-06) and `kit/templates/rota.README.md` (5 lines); `kit/templates/service-day-checklist.md:5-7` the Minder / Tapper / Manual song line
  and its note; `kit/README.md:105` and `:108` the two tree entries; `kit/private-folder.md:34` the private `rota.csv`.
- **V10 (the mock, the approved words) has:** card v0's light lines (`minder-role-card.md:16-19`) as the volunteer-facing baseline for the four
  colours on Presenter, written from `docs/quick-start.md` § 3 and the runbook's two amber asks; the card quotes no app sentence, so V10 may change
  the app's sentences without a card edit. When V10 approves the health-check and badge words (FA-62), card v1 takes them word for word; v0 is
  retired with V14, never edited to match.
- **V14 (card v1, FreeShow, the Run screen) has:** the card's shape to keep (the print comment, the two blanks, Before / During / After, the pitch,
  the rule of the room, the notes table, the tech-lead blank, the foot note) and the lines to replace: `:10-11` become the health check's top line
  and HOLD's test press; `:23-25` become HOLD, Back one, STOP FOLLOWING and the badge's three phrases (44 § 2.5, FA-58, FA-61); `:45` (the foot
  note) goes. v0 stays in the kit beside v1 for Presenter churches until the FreeShow switch. The checklist line stays.
- **V18 slice 2 has:** the rota README's rules to carry into prompts 05/06/07 (who presses record: that Sunday's minder on rota, `pressed_record`;
  the guest rule as `pressed_record` = no; the consented tapper one Sunday in four; the manual song of the month as a plan position). **Prompt
  06's morning-change rule must match card rule 3 (`minder-role-card.md:25`):** a song added on the morning is left **out** of voxxa's list and run by
  hand; when it ends the minder clicks the next song in Presenter on its blank and voxxa carries on (43 § 3 row 13 is the double press if it stays
  in). Also slice 2's: the README's "founder's week" section (task 9; FA-69, FA-71: 90 min per scored Sunday, 4 h per week), the tree lines for the
  new templates (session, drill, leader card, prompt 10, the sixth skill), `kit/README.md:4`'s "AI agent" wording (tech-lead text; FA-70 is about
  volunteer-facing text), card v1, the founder checklist (two volunteers pass v0). No congregation notice (FA-70).
- **V13s (and V13a) have:** `service-day-checklist.md:26` (a pedal or Stream Deck with F13, F14, F15) and `:46-48` (Pause, Resume, Off mid-song)
  describe controls that do not exist before V13a and contradict card v0's "hands off the keys"; V13s's checklist rewrite (layout § 3.3) settles
  them; until then the tech lead strikes those lines on the printed copy. Both lanes flagged it.
- **V5b has:** `rota.csv` as a church file name for `.gitignore`, the media-guard list and `kit_check` (not added here: kit and docs only; both
  lanes flagged it).
- **F6 has:** the rota's `manual_song` column (a plan position, one Sunday a month: rows 3 and 7 of the template) and the checklist's "Manual song"
  blank as the place the manual song of the month is noted; the `notes` column's `song n slide m` form for the drill paragraph; the card's
  blameless line (`:39`).
- **Process:** the two lanes shared one session scratchpad and one lane's scratch file was overwritten from outside (10x record § 6.11); the
  comparator used its own subfolder. Give each lane its own scratch folder, as `process.md` § 3 does for target directories.
- **Next after V18 slice 1: V13a** (hotkeys and routes), then V10 mock; **V18 slice 2 after V10's approved words**; V8c still waits on the founder's
  probe line (task 0). **FA-78 and FA-79 are open.**

## V10 (2026-11-29; `v10/final` off 17468f8, the comparator's merge of `v10/10x` 55f6c7e and `v10/ponytail` 3ff9111 off 155180e; `tests/gui/` only): what V13s, V14 and V18 slice 2 now have

- **Records:** `reviews/2026-11-29-v10-comparator.md` (base, grafts, rulings, numbers) and `reviews/2026-11-29-v10-run-mock.md` (the 57-row sentence table, contrast, the Run card's line count, the walkthrough), beside the lane records `reviews/2026-11-28-v10-10x.md`, `reviews/2026-11-28-ponytail-v10.md` and `reviews/2026-11-28-ponytail-v10-run-mock.md`; "V10" entries in `decisions/product-manager` and `decisions/qa` (+ their indexes). Commits: 11e4a78 and fd4ce6e (the 10x mock commits), the graft commit, then the records commit.
- **Waiting for the founder (nothing approved yet).** The approved-sentence list is **empty**: every Founder cell of the table (R1–R57) is blank, his walkthrough (`run-mock.md` § 5.1) and his FA-17, FA-21, FA-58, FA-60, FA-61 and FA-62 answers are pending, and the one-volunteer run (§ 5.2, FA-07 b) is scripted, not run. V13s's health words (R26–R52), V14's Run words (R1–R25, R53) and V18 slice 2 (card v1, the ten-minute session) take **only the approved rows**; until he answers they wait.
- **The mock:** `tests/gui/run-mock/` (`index.html`, `run-mock.css`, `run-mock.js`); open it with `start tests\gui\run-mock\index.html` or run `npm run test:gui:e2e -- <scratch>` (Windows; it walks all 26 states under the CSP and writes 26 screenshots). `tests/gui/run_mock.test.mjs` (in `npm run test:gui`, runs on all three OSes) pins the copied tokens and the contrast numbers.
- **V14 has:** the Run card at **206 code lines** (the `@run-card` parts of the three files; the Run row's cap is 350, 144 left), the pure `runState` beside `statusLight`, the contrast values (`--accent-strong`, `--field-border`, chips) with the ponytail pair beside them, the strip at net +5 GUI lines (the heard-words line goes), and the e2e pattern (walk every state, one screenshot each, computed-colour checks). The shipped CSS is unchanged; V14 decides the token values.
- **V13s has:** the health rows R26–R52 and the Start-Songs rule (only a red Slides-app row disables it); the page measures 71 lines in the mock against its 150 estimate.
- **Process (FA-80, answered 2026-11-29):** from here each step runs as one 10x build lane plus one review transaction (ponytail-review, the built-in code review, a security review, the QA gates) before merge, not two lanes and a comparator; documentation beyond a prompt's exit criteria is deferred until the product is finalised (`process.md` § 2, dated line).
- **Founder answers recorded 2026-11-29 (batch 9):** **FA-78 answered (c)** (the follower row at 1.3 × the measured port, about 1,120; the `evidence/` row retires when the follower's default becomes `Some`); **FA-79 answered (c)** (`--service-report` deferred to V13s; its row is proposed with the `readiness` row at V13s's Phase 2 check). FA-78 and FA-79 are no longer open.
- **Budget after V10:** no row touched; `loc_budget.py` exit 0 (GUI 2,860 / 3,000, Simple mode 450 / 600, health check 0 / 450).
- **Next after V10: V13a** (hotkeys and routes), then V18 slice 2 and V14 when the approved words exist; V8c still waits on the founder's probe line (task 0).

## V3 (2026-11-29; `v3/build` off 3ef43e6, one build lane, draft PR; review transaction to follow): what V3b, V3c, V4, V6, V13s and V15 now have

- **Records:** `reviews/2026-11-29-v3-decoder.md` (what was built, the whisper-rs timing finding, the founder checklist § 3, the EMPTY booth cells § 4, tests, budget, deviations), ADR-021 amendment 1 (the decision rule with three EMPTY cells), `decisions/sde/church-autoadvance.md` ("V3").
- **The settings:** `DecoderSettings` (`src-tauri/src/transcription/mod.rs`): `reuse_state`, `temperature_inc`, `max_tokens`, `n_threads`, `audio_ctx`; default = whisper.cpp's own (no setter is called), so no fixture log is re-recorded. `voxxad --reuse-state --temperature-inc <f> --max-tokens <n> --n-threads <n> --audio-ctx <n>`; refused with `--replay`. The configuration is the command line: the GUI runs the defaults and has no settings screen. `audio_ctx` is one value per run, beside `--model` (V2's passthrough).
- **The numbers it logs** (V6, V13s and V3b read these): the start line has `decoder` (five values, `null` = default); the stop line has `passes` `{n, median, p95, max}` in ms (nearest rank, wall clock, failed passes included) and `amber` (p95 over `SLOW_PASS_MS` = 1,000, `transcription/recognizer.rs`). `Rolling.pass_ms` is public for a later watchdog; every pass also logs `Pass {ms} ms`. Encode ms, decode ms and the fallback count are "not measured": whisper-rs 0.13.2 has no getter (`print_timings` writes to stderr), and ADR-021 § 4 keeps the version. Replay skips the new keys; `config` on the start line is unchanged.
- **Waiting for the founder (deferred this week):** the booth rows (Tiny and Small, defaults and tuned, at the 6 s encoder `--audio-ctx 300`, on a release build with the V0 flags) and the private follower check on windows cached with the tuned setting; ADR-021 amendment 1's three cells and V3c's go or no-go wait on them. V3b's code tasks may start first (orchestrator decision 2026-11-29).
- **Budget after V3** (tokei 15.0.0): recognizer 557 → **617 / 825** (208 left: V4 40 · V3b gate 40); voxxad 552 → **573 / 600** (27 left). ADR-028's voxxad share table had no V3 line: its active shares (V12 20 · V8b 10 · V13s 8 · V3b `Kind::Trace` 4 = 42) exceed the 27 left by 15, **FA-86**, open for the founder (FA-74 (b) covers only ADR-028's five earlier rows; review transaction). No cap moved; the table below is updated.
- **Tests:** `cargo test --features cli` 290 → 296 (6 new, one of them skips without the Tiny model); the CI eval step's total row is the same eight numbers as before.
- **V3 review transaction (2026-11-29): `reviews/2026-11-29-ponytail-v3.md`; PR #200 merged to main when its six CI jobs were green.** `voxxad` now refuses `--temperature-inc` other than 0 or 0.01–1, `--n-threads` over 64 and `--audio-ctx` over 1,500 (whisper.cpp hangs, starts a thread storm, or fails every pass beyond them); the booth checklist's four prompt rows run at the 6 s encoder; ADR-021 amendment 1's rule reads Small's median s/pass at the 6 s encoder (p95 is not a branch) and also decides V3c; the voxxad shortfall is FA-86 (open). Tickets V3-01 (the GUI has no path for `DecoderSettings`, before V6's live configuration) and V3-02 (the per-pass Info line in the GUI's diagnostics ring). Rows unchanged by the review: recognizer 617 / 825, voxxad 573 / 600. Tests 305 passed, 0 failed, 1 ignored before and after (Windows, the tree with main merged); replay byte-identical.

## V13a (2026-11-29; `v13a/10x` off 17468f8, one 10x build lane; the review transaction runs after it): what V3b, V10, V13s, V14, V18 slice 2 and the Companion recipe now have

- **Records:** `reviews/2026-11-29-v13a-10x.md` (built by `path:line`, tests, numbers, deviations § 4, security § 5), `reviews/2026-11-29-v13a-tickets.md`
  (V13A-01 the `hotkeys` row, V13A-02 the operator trace in the session log, V13A-03 the GUI sentences, V13A-04 the re-arm gate and the health code);
  `decisions/sde/church-autoadvance.md` and `decisions/security/church-autoadvance.md` ("V13a"). Draft PR; **not merged until the review
  transaction (ponytail-review, code review, security review) has run and CI is green.**
- **The flags (ADR-034 §§ 1–2):** `Sent::holding` and `Sent::stopped` are private (`src-tauri/src/dispatch.rs:31`, `:35`); the one writer is
  `Sent::follow(op) -> u8` (`:43`: 1 HOLD on, 2 HOLD off, 0 toggle, 3 STOP FOLLOWING, 4 re-arm); the reader is `following()` (`:50`: 0
  following, 1 holding, 2 stopped). `drive` refuses every conductor move, a Blank and an Unblank included, while either is set (`:161`,
  `HELD_MSG` `:75`); operator actions pass and move no flag. Stop is cleared only by the re-arm (`commands/mod.rs:233`, every Songs start),
  never by Resume.
- **One entry for keys and routes:** `commands::set_following(app, op, source)` (`commands/mod.rs:359`; source 0 key, 1 http, 2 screen)
  calls the writer and emits the numbers-only `trace` event `{kind: "operator", t, kind_code, source}`. **V3b** moves that emit to its
  `Event::Trace` / `Trace` enum (one call site); **V13s** gates the re-arm on a green health check at `commands/mod.rs:233` and fills `/state`'s
  `health` (`http_api/mod.rs:122`, a constant 0 now) and may call `Sent::follow` for the watchdog's hold with a new code.
- **Keys** (`src-tauri/src/presenters/hotkeys.rs`, in the presenters row; see V13A-01): `HOTKEYS` = F13 Next, F14 Back, F15 HOLD toggle, F20 STOP
  FOLLOWING, bound at Songs start (`commands/mod.rs:234`) and unbound when the loop ends (`:270`). F13 and F14 wait up to 300 ms for
  Shift, Ctrl, Alt and Win to be up (ADR-024 § 6) or are refused with a sentence. No Escape, no F6 to F12, no chord. **V3e/V8b's FS14 check
  (FreeShow's and Presenter's shortcut lists against these four keys) is still owed**; today the four keys are only known not to be F6 to F12.
- **Routes** (`src-tauri/src/http_api/mod.rs:83-85`, `:215`): `POST /api/v1/pause`, `/resume`, `/panic` behind the existing `check_token`;
  `GET /api/v1/state` is now six numbers `{following, song, slide, position_uncertain, health, t}` (`:122`; the old text fields are gone). The
  binding is `127.0.0.1` only (`:91`). The Companion / Stream Deck recipe was reverted from `docs/INTEGRATIONS.md` by the review transaction
  (founder direction 2026-11-29, FA-59 "not now"); its text, the endpoint rows and the `/state` block wait in ticket V13A-05.
- **V14 has:** `following()` and `position_uncertain()` through `/state` and the `trace` event; FA-62's two sentences need slide numbers (V13A-03);
  `index.html:350` lists the old endpoints.
- **Budget after V13a** (tokei 15.0.0): wiring 1,308 → **1,334 / 1,438** (+26 of the ceiling 40; `dispatch.rs` 166 → 178, `commands/mod.rs`
  745 → 762, `http_api/mod.rs` 238 → 235; 104 left); presenters 1,396 → **1,455 / 2,000** (`hotkeys.rs` 58 + 1; 545 left); no other row moved; no
  cap raised; no dependency. The wiring ceilings still open: V8b 30, V8c 20, V11 20, V3b task 6 15, V13s 15, V9 10 (110) against 104 left.
- **Tests:** `cargo test --features cli` 290 → **298 passed, 0 failed, 1 ignored** (`tests/dispatch.rs` + 3, `tests/http_api.rs` + 2, new
  `tests/hotkeys.rs` 3). Replay byte-identical (the eval step exit 0, total `21 21 21 0 1.00 1.00 2310 4870 0 0 7280 2490` and
  `0.25 0.00 0 0 0.00 0 2800 3900 74.30`). `--shadow` does not log the operator lines yet (V13A-02).
- **Next after V13a:** V18 slice 2 and V14 (once the approved words exist), V13s; V8c still waits on the founder's probe line (task 0); FA-78 and FA-79 are answered (batch 9).
- **V13a review transaction (2026-11-29): `reviews/2026-11-29-ponytail-v13a.md`; PR #199 NOT merged (draft): blocked: wiring row (ruling 1).** V13a is not on
  main, so V13s and V14 cannot build on its flags and routes until the founder answers **V13A-01** ((a) accept the 58 lines in the presenters row,
  (b) a `hotkeys` row at 174 by an ADR-028 amendment, (c) ADR-028's `layout` row early); then mark #199 ready and merge. Review fixes on the branch:
  a held Next or Back is one raw key from the slide on screen (`commands/mod.rs:605-626`), `/state` `slide` -1 with no song, the docs change
  reverted (V13A-05); V13A-06 records the held step's follower re-anchor (V8c) and `/state`'s follower-vs-screen question (V14).
- **V13A-01 answered (b), 2026-11-30 (batch 10): the `hotkeys` row (ADR-028 amendment 2); PR #199 merged.** `presenters/hotkeys.rs` counts in its
  own row, 58 / 174 (estimate 58 × 3); presenters 1,397 / 1,942 (the cap down by 58); wiring 1,334 / 1,438. V13s and V14 build on main's flags
  and routes; V14's per-key sentence lands in the `hotkeys` row and reports past its 58 estimate.

## V19a (2026-11-30; `v19a/build` off 3ef43e6, brought to 9ef2401, one 10x build lane; the review transaction runs after it; `tests/gui/` and records only): what V19b, V14, V13s and V16 now have

- **Records:** `reviews/2026-11-30-v19a-interface-audit.md` (verdicts per screen, Cat-A 0 / B 12 / C 11 with `file:line`, the Quick Scan and
  the 29 Ship Audit rows, the sentence table S1–S9 with the founder's cells empty, the N/A list, the `ui-consistency` reading, line counts,
  what was not tested); `reviews/2026-11-30-v19a-tickets.md` (T-01 … T-17, drafted, not filed); `specs/2026-11-30-interface-overhaul.md` (the
  gap map, tokens v2, states, Law Pass, motion, flows, storage); `specs/2026-11-30-prompts-v19.md` (V19a word for word with the FA-80 lane note,
  and the V19b block); ADR-037 (Proposed); "V19a" entries in `decisions/product-manager`, `decisions/qa`, `decisions/security`.
- **Waiting for the founder:** FA-81 (accent: A, B or C, all from the circle logo; B recommended), FA-82 (light theme; no recommended),
  FA-83 (rows S1–S9), FA-84 (V19b slice 1 before V14, the rest after; recommended), FA-85 (approve the spec and ADR-037). V19b does not start
  before all five. He compares the looks by opening `tests/gui/overhaul-mock/index.html` (accent picker on the right) beside
  `tests/gui/run-mock/index.html`.
- **V14 has (read before it starts):** the token names and values of the spec § 3.1 in place of V10's `--accent-strong` (→ `--accent` +
  `--on-accent`) and `--field-border` (→ `--border-strong`); the Run card CSS between the `@run-card` markers of
  `tests/gui/overhaul-mock/overhaul.css` (29 lines against V10's 31: the Run card estimate becomes 204); HOLD 48 px, STOP 56 px full width in a
  fixed place; `tabular-nums` on "slide n of m"; **no fade on the stage strip** (constant tier, instant: this replaces r2-44 § 2.4's 300 ms);
  Call for help not red. T-08 (the tray's "Start / Stop listening", a second Off, `src-tauri/src/tray/mod.rs:14`) is V14's or V13s's (Rust).
- **V13s has:** the same tokens for the health page (19 lines in the mock against V10's 20); text never dimmed by opacity (T-06).
- **V16 has:** the accent derives from the circle logo (`Downloads\voxxa_logo_circle.png`); V16 ships the logo as the icon; 25 GUI lines still
  write "Voxxa" (C-11, the lower-case rename is V16's).
- **Tests:** `npm run test:gui` 20 → **25 passed** (`tests/gui/overhaul_tokens.test.mjs`: hex matches its OKLCH source, every contrast pair,
  the accents not red and apart from `--danger` in normal vision, their protanopia and deuteranopia distances pinned (C 0.098), alpha borders, the concentric switch, no motion in the constant
  tier); `npm run test:gui:e2e` 247 → **280 passed, 0 failed**, 0 CSP violations (section 11: the overhaul mock's 26 states, tabular numbers,
  three accents, reduced motion, controls ≥ 44 px). The scratch build was not run (no build slot).
- **Budget:** no row touched; GUI 2,860 / 3,000, Simple mode 450 / 600; the mock and the test are in `tests/gui/` (uncounted, 425 lines).
- **Next after V19a:** the founder's FA-81 … FA-85; then V19b slice 1 (tokens and reduced motion, GUI about −7, Simple 0) before V14 if FA-84 is (a).
- **Review transaction (2026-11-29): `reviews/2026-11-29-ponytail-v19a.md`; PR #201 marked ready and merged once its six CI jobs were green.** Three lenses (ponytail-review 10 findings, 6 fixed; code review 8, 3 fixed; security agent 3 notes; `/security-review` refused: the session's directory is not a repository). Fixed: the mock's key labels 12 px with opacity → 14 px (the token test's size check now reads the `font:` shorthand too); the test header's colour-blind claim (C's 0.098 under protanopia is pinned, not bounded); 13 motion lines go, not 12; Linux floor WebKitGTK 2.38, not 2.36 (cited, wry 0.57.2); Tauri's zoom hotkeys off by default and `oklch()` from Safari 15.4 (cited); `inset` added to C-07 / T-16; FA-81 … FA-85 are batch 11; every V19b slice sized in both rows. Every contrast number recomputed independently: none off. The logo sampled: the lane's eye readings hold within 0.021 L. Screenshots: `C:\dev\v19a-screenshots` (local only). `test:gui` 25 → 25; e2e 280 on Windows CI (locally 279 / 1 twice after the fixes: the pre-existing race at `e2e.mjs:408` on a byte-identical app), 0 CSP violations; GUI 2,860 / 3,000 and Simple mode 450 / 600 unchanged.

## User decisions for Q10 (2026-11-23)
- **Stop at a DRAFT release.** Tag builds create drafts only; the founder publishes the real release by hand, soon after. Agents never publish a draft.
- **Signing secrets:** the founder is still working on them. Build so that everything works without them and lights up when they are added; list exactly which secrets and variables to add (`docs/RELEASING.md` § 1; `status.md`, founder items).
- **Windows signing:** keep the May branch's Azure Trusted Signing scaffold (runs only when the `AZURE_*` secrets exist); add SignPath Foundation as the **preferred** path, running only when its secrets exist and skipping cleanly otherwise. NSIS per-user, the WebView2 bootstrapper (pick and justify), `timestampUrl` over https if supported. A winget manifest template filled by a release step as an artifact, submitted to winget-pkgs only when a token exists. Pre-release for tags with a `-`. Fix the retired `macos-13` runner and the dead `*.nsis` glob. `createUpdaterArtifacts` only when `TAURI_SIGNING_PRIVATE_KEY` exists; the build succeeds without it.
- **The updater: "act in the best interest" → option B, operator-initiated only.** A "Check for updates" control in Advanced → Settings (not Simple mode's main screen). Never automatic, never at startup; refused while listening with a clear sentence and no network call. The GUI calls Voxxa's own Rust commands; the webview gets **no** updater plugin permission (`capabilities/default.json` stays least-privilege). A small pure, unit-tested comparator: update only when the remote version is strictly greater under semver (equal → no update; lower → refused; pre-release ordering per semver; malformed → refused). Installing asks first and says Voxxa will restart. Signatures are verified with the existing pubkey; **the founder confirms he holds the matching private key or generates a new pair himself** (agents never generate or handle keys). The privacy promise names the update check as a network use.
- **Strict CSP** in `tauri.conf.json` (no longer null), zero violations shown in the guarded real app, e2e green; prefer removing inline styles to allowing `'unsafe-inline'`.
- **Budget:** no cost cap. Never raise a line cap. The updater's Rust goes in **one** new row "updater (src/updater/)" in `scripts/loc_budget.py`, recorded in a new ADR-020 (the D5 precedent, ADR-019 § 10). Wire-up lines elsewhere fit the 2 spare lines of "everything else" or are offset.
- **Keep the ci.yml `media` job intact** (key, `run: |` block, no `continue-on-error`, no `if:`); Q9V-03 may be fixed if cheap.
- **Pre-approved, for the orchestrator only:** push, PR, CI fixes, merge, **one rc tag that creates a draft release**, tickets.
- **Safety (unchanged and added):** no microphone; never press keys in or touch WorshipTools Presenter; never start the GUI with `com.voxxa.app`; never touch the installed Voxxa (`%LOCALAPPDATA%\Voxxa\voxxa.exe`) or its data; never install a built installer; never generate, read or print signing keys or secrets; no network calls from tests; **never click "Check for updates" in a real app**; stop every process you start, by PID.

## User decisions for Q9W/Q9V (2026-11-20)
- **Spec:** `specs/2026-11-20-prompts-worshiptools-revision.md`, with its two founder addenda. **ADR-019** is Accepted. R0 (planning only) added Q9W and Q9V to the pack after Q9 and applied M1–M8.
- **D1 Order:** Q9W, then Q9V, then Q10. The "From: Q9 → To: Q10" section below still applies to Q10.
- **D2:** keys only when WorshipTools Presenter is in front (amber "Bring WorshipTools Presenter to the front."). MIDI is deferred and is the named next step.
- **T2 (end-of-song risk):** Right on a song's last slide moves Presenter to the next service item. Voxxa never sends Right past a song's last slide for this profile. A cross-song Goto presses nothing and asks "Put "<song>" live in Presenter." A test proves it (ADR-019 § 3).
- **D4/T3/T4:** `.` is removed (it does nothing). F10 clears the lyrics, but the unblank was not tested, so the profile reports `can_blank: false` and F10 is only the candidate.
- **D3 dropped:** A1 was wrong; no video plays during services. Q9V is the private fixture and the media guard only.
- **D5 Budget:** detection in the presenters row. The discovery call site and the dispatch change use the 6 lines left in "everything else", or **one** new budget row recorded in ADR-019 and `scripts/loc_budget.py`. Never raise an existing cap.
- **D6 Pre-approved:** R0: push `plan/worshiptools` and open a draft PR. Q9W and Q9V: push, draft PR, CI fixes, merge when green (R0's planning PR too), file tickets, stop processes the agents started (by PID).
- **Licensed test audio (addendum 1):**
  - The "See a Victory" .mp4 stays in Presenter's media folder. Agents never copy, upload, move or open it. The founder converts it to `fixtures/private/see-a-victory/audio.wav` with ffmpeg (path supplied in Q9V). Nothing made from it leaves LHMEZPC01, Google Drive included.
  - `fixtures/LICENSED_RUNS.md` holds the licence record and the numbers only. See a Victory is CCLI Song # 7129060 (read-only lookup in Presenter's local data). The church's CCLI License # is pending (founder).
  - The repo refuses media: root `.gitignore` (R0). In Q9V, a `git ls-files` test and a `ci.yml` step. They allow exactly the 15 public-domain recordings already tracked in `src-tauri/tests/fixtures/voxxad/`, by name; history is not rewritten.
- **#73** closes as "local eval only": a CCLI song in `fixtures/private/` can't run in CI.
- **R0 ponytail audit adopted** (`reviews/2026-11-20-ponytail-r0.md`): the profile must survive a restart; `can_blank` false must not raise a red error at every prayer; the song-change rule lives in dispatch and records the new song's first slide; the amber sentences are shown word for word; Q9V's eval prints numbers only and needs a `truth.jsonl` route; the media guard uses `git ls-files -z`. Discovery takes D5's new row.
- **Pilot facts:** the booth PC is LHMEZPC01 (this machine). Presenter's process is `Presenter` (`C:\Program Files\Presenter\Presenter.exe`). Test card T is in `reviews/2026-11-20-worshiptools-founder-test.md`.
- **Content:** never write, echo, commit or upload the lyrics of any CCLI song, its .mp4, or audio made from either. Agents never press keys in Presenter.

## User decisions for Q9 (2026-11-19, before the unattended run)
- **Privacy first:** fix #102 (Q7-08) before anything else, in its own commit with a test, so that no transcript text reaches the diagnostics buffer or `generate_diagnostic_report`.
  - The help bundle carries the last 2 minutes of recognised words **only** as a separate file in the zip.
  - A review screen is shown before anything is written. It lists every file and shows the words file. A checkbox, **on by default**, "Include the last 2 minutes of words the app heard", controls that file; unchecked means the file is not written at all.
  - Secrets (presenter passwords, the HTTP API token, Planning Center credentials, anything named like token/secret/password/key) are redacted from the operator-state export, with a test.
  - Nothing is written before the user confirms. No network call of any kind.
- **Support e-mail:** the draft has **no recipient yet**; the address is one named constant left empty (a Q9 ticket). A `mailto:` link cannot attach files, so after writing, open the draft (subject plus a body saying which file to attach and where it is) and open the zip's folder.
- **Line budget:** fit the existing rows: backend in "everything else in src-tauri/src", GUI in "Simple mode (src/simple/*)" (or the GUI row, without growing existing panels). No cap is raised and no row is added; if it cannot fit, stop and report the shortfall.
- **GUI testing:** as in Q8 (mocked browser plus a guarded scratch build of the real app with its own identifier). In the real app, a test bundle may be written only to a scratch folder, **never the user's Desktop**, and the e-mail draft and open-folder step are **never** triggered there.
- **Backend:** new commands for the bundle are allowed. Existing command signatures and behaviour stay unchanged, apart from the #102 fix. Reuse `zip` and `dirs`. The ADR is **ADR-018**.
- **Pre-approved:** push `q9/base`, open a draft PR against `main`, fix CI forward; merge once Q9's exit criteria are met and every CI job is green; file Q9 tickets as GitHub issues (label `q9`) and close the earlier issues Q9 fixes (e.g. #102); agents may stop processes they started, by PID.
- **Content:** public-domain text only; agents never write or echo hymn text or real recognised words (fixtures use placeholder words).
- The decisions for Q8 are in git history (a3967e8).

---

## V0 (#59), 2026-11-25: Windows release builds compile whisper.cpp with -O2
Plan step V0 of the 2026-11-24 strategy draft (not yet committed), with the orchestrator's rulings: V0 never runs `build.yml` (tag only, always a draft, a new rc needs the founder), so the check is a script with a test on every PR; the env goes only where whisper-rs-sys is built with `--release` on Windows. ADR-021 § 1 is Accepted (founder, FA-01, 2026-11-25); §§ 2-3 are Proposed. Two lanes ran off 866b51e (`v0/10x`, `v0/ponytail`). The final branch `fix/59-msvc-release-flags` takes the ponytail lane as its base and grafts parts of the 10x lane; `reviews/2026-11-25-ponytail-v0.md` has the ponytail lane's record and the adjudication.
- **Built:** `build.yml`'s Windows job sets `CMAKE_C_FLAGS_RELEASE` and `CMAKE_CXX_FLAGS_RELEASE` to `-MD -O2 -Ob2 -DNDEBUG` (that job only: `-Ob2` breaks gcc and clang); its rust-cache key is `release-portable-ggml-o2`; "Check that whisper.cpp was built with -O2" runs `scripts/ci/check-msvc-release-flags.sh` right after "Build the installers" and fails with `::error::` when no whisper-rs-sys `CMakeCache.txt` exists or a flag line lacks `-O2`. `ci.yml` tests the script on every PR, in the `budgets` job and in the `check` job's Windows leg (the same CRLF checkout and Git Bash as the release job): 12 cases, from fixed, broken and half-broken caches to stale, foreign and missing ones. `release_config.rs` pins the lines, the key and the step, and refuses the two variables in every other workflow and in a `.cargo/config(.toml)`.
- **Not changed, on purpose:** `ci.yml` and `full-eval.yml` build debug only, and a debug build already compiles whisper.cpp with `/O2` (the crate's override lands on the RelWithDebInfo line, which the Visual Studio generator does not use). The macOS/Linux cache key `build.yml:165` stays: rust-cache keys by job id and OS, so it never holds an MSVC build. Reasons in `decisions/devops/church-autoadvance.md` ("V0").
- **Open:** (1) `build.yml` runs only for a tag, so the check has not run on GitHub. The next founder-approved rc draft's Windows job must pass it and print two flag lines with `-O2`; record the run ID (`status.md`, Pending). (2) The founder's booth timing, ≤ 150 s (`status.md`, Pending).
- **Local release builds** (founder): in Windows PowerShell, `Set-ExecutionPolicy -Scope Process Bypass`, then dot-source `scripts/dev/msvc-release-flags.ps1` in the window you build from, and run `cargo clean --manifest-path src-tauri/Cargo.toml -p whisper-rs-sys --release` once (`docs/RELEASING.md` § 7). `powershell -File` would lose the variables.
- **Later steps must know:** the `v0.1.0-rc.1` draft predates V0, so its Windows installers carry the unoptimised whisper.cpp; a volunteer test with an installed build (Q11) needs a new rc built after the V0 merge, and a new rc needs the founder. A workflow that adds a Windows `--release` build of whisper-rs-sys needs the two variables in a Windows-only step and a new cache key, with `release_config.rs` changed in the same commit (`the_msvc_release_flags_are_set_nowhere_else` fails until then).
- **PR body:** "Fixes #59", with the cause section from `reviews/2026-11-25-v0-tickets.md`. Ticket candidates V0-01 to V0-03 are in the same file.

## From: Q10 → To: Q11 (close Increment 2′)
**Date:** 2026-11-23
**Phase:** Q10 (Phase 4 + 6: Windows signing, winget, updater hardening, per ADR-008; new ADR-020) is done on `q10/base`: head **f424c74**, plus the state commit "state(implementation): Q10 signing paths, draft releases, operator-initiated updater, strict CSP". Both verifiers passed in round 2 at f424c74. Every exit criterion that can be proved on this PC is met; the tag build itself is proved by the orchestrator's rc tag run below. Next: the orchestrator's close-out (CI, PR, merge, tickets, then **one** rc tag, `v0.1.0-rc.1`, which must produce a **draft** release), then Q11. **Start Q11 from `main` after the Q10 merge and the tag run.**

### What Q10 did
- **Process:** two lanes from 68adf2d. `q10/10x` (9 commits, ADR-020 before any code) was merged as the comparator's base (b5d8df0). `q10/ponytail` (3 commits, 810c203) stays local for reference. Then three grafts and a tickets graft from the ponytail lane and its review, the 10x review's three should-fixes (one corrected) and one nit, and four fixes from verifier round 1, one commit each. Record: `reviews/2026-11-23-ponytail-q10.md`.
- **Built:**
  - **Updater, option B** (`src-tauri/src/updater/mod.rs`, its own budget row): **Check for updates** in Advanced → Settings only; refused while listening before any request and again after the download; a pure semver comparator (strictly greater) set as the plugin's default and on the instance; install only the version the operator confirmed, with "Voxxa will close, install the update and start again."; no webview updater permission; endpoint `releases/latest`, so drafts and pre-releases are never offered. Tests check the rules where they are enforced (`tests/updater.rs`, `tests/capabilities.rs`).
  - **Strict CSP** (`tauri.conf.json:49`), no `unsafe-*`; the three inline styles removed; a Vite-only `devCsp`; the e2e serves the same header.
  - **Release pipeline:** `build.yml` makes a **draft** for every tag (pre-release for a `-` tag) after checking the tag, its version, its commit and `main`; Windows NSIS per-user (`currentUser`) and MSI, WebView2 `embedBootstrapper`; signing SignPath (all four values) → else Azure (all six) → else unsigned with a warning; Authenticode checked; updater signatures over the final bytes; `latest.json` written once, only with the key; macOS on `macos-latest` and `macos-15-intel`, each `APPLE_*` exported only when set; the portable ggml build (#142); every action pinned by SHA. `winget.yml` submits a **published** full release only when `WINGET_TOKEN` exists. Runbook: `docs/RELEASING.md`.
- **Records:** ADR-020 and an ADR-008 amendment; `decisions/{sde,qa,security,devops}/church-autoadvance.md` ("Q10 final") and `decisions/architect/_index.md`; `reviews/2026-11-23-q10-tickets.md`: 10 open (2 medium, 8 low). Q10 fixes #8, #10, #142, #148 and #160.

### The orchestrator's Q10 close-out (before Q11)
1. Push `q10/base` with the `gh` credential helper and the `workflow` scope (`git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push`; it edits `build.yml` and `ci.yml` and adds `winget.yml`). Open a PR against `main` and get every CI job green. Q10 has not run in CI: the `budgets` job's new "Release script tests" step, `release_config.rs`, `updater.rs` and the new e2e checks run on GitHub for the first time.
2. Merge.
3. Create the label `q10`, file the 10 tickets, close #8, #10, #142, #148 and #160 with the commits named in the tickets file, and add the comments to #159, #59, #100 and #134 (tickets file, last sections).
4. **The tag run (pre-approved: one rc tag that creates a draft).** Tag **`v0.1.0-rc.1`** on `main`'s merge commit and push the tag. `tauri.conf.json` is 0.1.0; the release job refuses any other version, a tag on another commit, or a commit not on `main`. Check, and record the run ID in the DevOps record and `status.md`:
   - the release job prints "Draft release v0.1.0-rc.1 of version 0.1.0 (pre-release: true) from <sha>", and the release is a **draft pre-release**;
   - Windows: "::warning::No Windows signing path is fully configured: the installers are unsigned and SmartScreen will warn." and "TAURI_SIGNING_PRIVATE_KEY not set: no updater signatures."; Authenticode `NotSigned` for both installers; exactly one `*-setup.exe` and one `.msi` collected; `gh release upload` works;
   - macOS, both runners: four "… not set: left out of the build." lines in "Apple signing values" and "APPLE_CERTIFICATE not set: the macOS build is not signed."; both build ad-hoc signed and not notarized and upload a `.dmg`; `macos-15-intel` is accepted and the portable ggml build works on both;
   - Linux: "GPG_PRIVATE_KEY not set — Linux artifacts will not be signed."; `.AppImage` and `.deb` uploaded;
   - assets: `Voxxa_0.1.0_x64-setup.exe`, `Voxxa_0.1.0_x64_en-US.msi`, two `.dmg`, an `.AppImage`, a `.deb`; **no** `.sig`, `.asc` or `latest.json` (the names say 0.1.0, not rc.1: the MSI needs a numeric version);
   - the updater-manifest job runs only its "No updater key" step;
   - the `voxxa-winget-manifest` artifact holds three filled files with no `{{` placeholder left;
   - the pinned action SHAs resolve, and tauri-action uploads into our draft by `releaseId`;
   - per-user NSIS: read the generated `installer.nsi` (a clean local `npm run tauri build -- --bundles nsis` in its own target folder, nothing installed), or try the draft's installer on a test PC, **never LHMEZPC01**; and only `voxxa.exe` is inside (#100).
   **Do not publish the draft.** If the run fails, fix forward on a branch (CI fixes are pre-approved) and re-run the workflow for the same tag; if the tag itself must move, delete the draft and the tag (`RELEASING.md` § 5). A second rc tag needs the founder's approval.
5. Still unproven after the tag run, until the founder's secrets exist: SignPath (the `@v3` inputs, the artifact configuration's wildcards, the approval within 3600 s), Azure, notarization, the updater signatures and `latest.json` (including tauri-action's macOS updater asset names, which `updater_manifest.py` requires). `winget.yml` waits for a published full release, and the in-app update needs two published releases.
6. Housekeeping: after the merge, the worktrees `C:/dev/q10-10x`, `C:/dev/q10-pony` and `C:/dev/q10-base` can go (keep the branches local for reference). `C:/dev/q3-10x-target` and `C:/dev/q3-pony-target` hold Q10 QA builds with scratch identifiers (`qa10x`, `qa10f`, `qa10a`, `qa10p`): never ship or sign them.

### Q11's task (prompt pack, `specs/2026-11-11-prompts-10x-team.md:101-103`, with R0's M2)
**Q11 — Close Increment 2′ (S), Phase 5 + 6.** QA: run the five-volunteer first-run test from `specs/2026-10-24-user-research-plan.md` §2 on LHMEZPC01 with WorshipTools Presenter, including recovery from "Bring WorshipTools Presenter to the front" and "Put "<song>" live in Presenter" (ADR-019; R0's M2 removed "one video song"). Security: review the support bundle for over-collection. DevOps: first signed pre-release. SRE: on-call runbook for the Sunday window. Reviews and decision files as in Q7. Q11 is a verification and close step, so the process rule asks for `ponytail` + `ponytail-audit` beside it, not two build lanes.

### What Q11 must know
**Ask the founder for Q11's decisions before the run, in one batch:**
- **Which build the volunteers use, and where.** `docs/RELEASING.md` § 4 says an rc never goes on a booth PC, and LHMEZPC01 is the booth PC. Installing any build there replaces the installed Voxxa (`%LOCALAPPDATA%\Voxxa\voxxa.exe`, real identifier `com.voxxa.app`), which agents may not touch. Options: the founder publishes v0.1.0 first and installs it himself; or he accepts the rc on LHMEZPC01 for the test and installs the final by hand afterwards (the updater will not move an rc to the same X.Y.Z); or the test runs on another PC. Agents never install.
- **"First signed pre-release" needs secrets.** If no SignPath or Azure secrets exist by Q11, a new tag can only give another unsigned draft. Ask whether the founder has the secrets, and whether Q11 may make one more rc tag (only one was pre-approved in Q10).
- **The updater key:** whether the founder holds the private key for pubkey 84F2CD98C608E9C9 or will replace it, before anything is published.
- **The volunteers are people.** The founder runs the sessions; agents prepare the script, the observation sheet and the record, and never press keys in Presenter or start the app with `com.voxxa.app`.
- Pre-approvals (push, PR, CI fixes, merge, tags, tickets), in one batch, up front.

**Before the volunteer test:**
- **Q10-02 (medium):** in the ponytail lane's real-app run, the first-run flow advanced to step 2 by itself, chose an audio device and ran discovery. A first run that advances on its own would spoil a first-run test. Reproduce it (clean scratch identifier, CDP attached before the window shows, every click and key logged) or rule it out before volunteers sit down.
- **Q10-01 (medium):** Settings logs `ReferenceError: settings is not defined`, and the threshold and margin labels never follow their sliders. Fix it if volunteers will open Advanced.
- **#59 (Q4-01, medium):** the Windows installers built by `build.yml` compile whisper.cpp unoptimised (about 6.5 s per 1 s hop on the reference PC). A volunteer test that listens with an installed release build will feel slow. Fix it first, or test with a build that has the fix. **V0 fixes it** (section above); an installer has the fix only once built from a commit with V0 merged, and the next rc proves it.

**Security (support bundle):** the bundle is Q9's Call for help (ADR-018: the diagnostic report, the redacted `voxxa.*` settings, the last 2 minutes of words behind a checkbox that is on by default). Q10 added update checks and downloads to the outbound counter (`net_stats`); check whether the report names them and whether anything there is more than support needs. The redaction rules are in ADR-018.

**SRE (Sunday window):** the runbook should say that Voxxa never checks for updates by itself and refuses while listening, so a service cannot be interrupted by an update; that updates are installed between services by pressing **Check for updates**; and how to roll back a bad release (`RELEASING.md` §§ 5-6: unpublish, fix forward with a higher version; there are no downgrades). Link the existing runbooks in `docs/runbooks/`.

**Things to keep from Q10:**
- `tests/release_config.rs` pins `build.yml` and `winget.yml`: the draft rule, the signing order, the skip conditions, the matrix, the SHA pins and the macOS env rule (since V0 also the #59 flags, the Windows cache key and the flag check, and no copy of the flags in another workflow or a cargo config). A workflow change updates the test in the same commit. A new action needs a full SHA and a `# version` comment.
- The updater's source-text tests (`tests/updater.rs`) read the guard as rustfmt lays it out; a deliberate reformat must update the constant there.
- `capabilities/` must hold only `default.json` (`core:event:default`); `tests/capabilities.rs` refuses anything else.
- Budget (as of V7, 2026-11-27; the row table below): "everything else in `src-tauri/src`" is 900 / 904, **4 left**, and those 4 are the `lib.rs` `mod` lines for `input`, `position`, `readiness` and `practice`; any other change to `lib.rs`, `audio/`, `diagnostics/`, `help/`, `hymnary/`, `net_stats/` or `tray/` needs lines removed first. The wiring row (`dispatch.rs`, `listen.rs`, `http_api/`, `commands/`) has **150 left**, spent only through the ceilings in ADR-028 amendment 1 § 5 (they sum to 170, so a step's Phase 2 check reads what is left first). The updater row has 52 left.
- Never click **Check for updates** in a real app; the guarded real app (scratch identifier, CDP port, `--no-bundle`, `VOXXA_HELP_DIR` a scratch folder) is the only way agents run the GUI. `scripts/qa/csp-real-app.mjs` re-checks the CSP.
- Keep the ci.yml `media` job intact; `media_guard.rs` now also refuses an `if:` on it. "Media guard" is a required check since 2026-11-24 (ruleset `main`, id 27988429; #159 closed).

### Numbers at the finish (Q10)
Replay, exit 0: 21 of 21 hits, precision and recall 1.00, 0 false and 0 double advances, median 2,310 ms, p95 4,870 ms (#84), unchanged since Q6. `baseline.json` unchanged. Tests: `cargo test --features cli` 266 passed, 1 ignored; `scripts/release` 11/11; GUI `test:gui` 18/18, e2e 209/209 with zero CSP violations.

**Budget rows after V7 and V5a** (V7 measured 2026-11-27; V5a's three changed rows measured 2026-11-28 on `v5a/final`; tokei 15.0.0, `python scripts/loc_budget.py` at 0190515 + the V7 change; ADR-028 Accepted with amendment 1, which has every row's estimate, owner, step and the reason for its headroom). Caps only go down; a new module gets a new row through an ADR; stop and report at 95 %, and a tripled row reports when it passes its estimate.

| Row | Used / cap | Left |
|---|---|---|
| everything else in src-tauri/src (`lib.rs`, `main.rs`, `audio/`, `diagnostics/`, `help/`, `hymnary/`, `net_stats/`, `tray/`) | 895 / 904 | **9** (V5a's `Slide::new` in `hymnary/` gave 6 back; 4 are still the `lib.rs` `mod` lines for `input`, `position`, `readiness`, `practice`) |
| wiring (`dispatch.rs`, `listen.rs`, `http_api/`, `commands/`; new in V7, FA-10: measured 1,288 + 150) | 1,348 / 1,438 | **90** (V8-lite done at +20, V13a done at +26, V3b done at +14, 2026-11-29; ceilings below) |
| updater (`src/updater/`) | 98 / 150 | 52 |
| discovery (`src/discovery/`) | 223 / 250 | 27 |
| conductor (`aligner/`, without `evidence/` and `onset/`) | 1,169 / 1,200 | 31 (V5a done at −4: `Slide.kind` 2, `Slide::new` 9, its test literals −15 · V11 20 + `pub mod onset;` 1) |
| conductor evidence (`aligner/evidence/`) | 215 / 500 | 285 |
| onset (`aligner/onset/`; new in V7, estimate 250 × 3, FA-54; V11) | 0 / 750 | 750 |
| recognizer (`transcription/` + `vad/`; `vad/` 125 moved in V7, headroom unchanged) | 637 / 825 | 188 (V3 done at +60 · V3b gate done at +20, 2026-11-29 · V4 40) |
| input chain (`src-tauri/src/input/`; new in V7, estimate 200 × 3, FA-54; V3b task 6) | 161 / 600 | 439 (V3b task 6 done, 2026-11-29; +3 in its review for `InputChain::start`) |
| position (`src-tauri/src/position/`; new in V7, estimate 300 × 3, ADR-036 Decision 10, FA-77; V8c) | 0 / 900 | 900 |
| voxxad (`src/cli/voxxad/`) | 597 / 600 (595 on a4e1cb3 as `loc_budget.py` counts it; V8b +1 for the `VOXXA_FS_KEY` password line, +1 for the FA-102 bound) | 3 (V8b's `--watch` deferred, V8B-WATCH; FA-87 asks for 11 more; shares V12 20 · V13s 8 open: FA-86, open for the founder) |
| voxxa-eval (`src/cli/voxxa-eval/`) | 594 / 600 | 6 (V2 done: columns, `--actions`, `--truth-from-screen`; `--service-report` about 50 measured, FA-79 → V13s task 7) |
| presenters (`keystroke.rs` 396 / 400, `freeshow.rs` 269 / 400; cap 2,000 → 1,942 when `hotkeys.rs` left for its own row, ADR-028 amendment 2) | 1,547 / 1,942 | 395 (V8b done at +150 of 150, 2026-12-01 · V8c 30) |
| hotkeys (`src-tauri/src/presenters/hotkeys.rs`; new 2026-11-30, estimate 58 × 3, V13A-01 (b), ADR-028 amendment 2; V13a, then V14) | 58 / 174 | 116 |
| importers + planning_center | 1,373 / 1,600 | 227 (V5a done at −13: `txt.rs` +11, `Slide::new` at 8 sites −24) |
| GUI (without `src/simple/` and `src/health/`) | 2,869 / 3,000 | 131 (V8b +9, the FreeShow password field · V14 net +15) |
| Simple mode (`src/simple/*`) | 450 / 600 | 150 (V9 5 · V14 60 · V13s 10) |
| health check (`src/health/`; new in V7, estimate 150 × 3, FA-54; V13s) | 0 / 450 | 450 |

Wiring-row ceilings (the prompt pack's "How to use" table plus the two steps it predates; ADR-028 amendment 1 § 5). They summed to 170 against 150 left; after V8-lite (spent at 20, 2026-11-28) the seven open ceilings (V13a 40, V8b 30, V8c 20, V11 20, V3b task 6 15, V13s 15, V9 10) sum to 150 against 130 left (after V13a, spent at 26 on 2026-11-29, the six open ceilings sum to 110 against 104 left), so they are ceilings, not allocations: the row is spent in merge order, and a step starts only if its ceiling fits what `loc_budget.py` shows left, or records a smaller share with the logic moved into its own row behind one call line.

| Step | Wiring lines | Ceiling |
|---|---|---|
| V8-lite | `position_uncertain` flag, setter, per-key clear | ≤ 20 · **done at 20** (2026-11-28; `dispatch.rs` +19, `commands/mod.rs` +1) |
| V8c | `PositionSource` polled by dispatch, `reanchor` call, config field | ≤ 20 |
| V8b | `select_presentation` first; consume the verify result | ≤ 30 · **done at 18** (2026-12-01; `dispatch.rs` +15, `commands/mod.rs` +3) |
| V3b task 6 | input config field, the chain call, the `level` emission, `Event::Trace` + `Trace` enum | ≤ 15 · **done at 14** (2026-11-29; 13 in the build lane, +1 in its review: the level line after the chunk's speech) |
| V9 | session-folder helper and the one-time move | ≤ 10 |
| V13a | `holding` / `following_stopped` flags, four routes, hotkey call sites, `operator` trace | ≤ 40 · **done at 26** (2026-11-29; `dispatch.rs` +12, `commands/mod.rs` +17, `http_api/` −3; the key layer, 58 lines, sits in the presenters row) |
| V13s | heartbeat publish calls | ≤ 15 |
| V11 | Tier A/B dispatch of `Action::Goto`, follower hand-off | ≤ 20 |

Named, not added: `align` 1,200 (400 × 3) only on an R5 pass (ADR-033 then); `readiness` 900 (300 × 3) only on the founder's yes at V13s (ADR-034 § 11); no row for `scripts/lab/` (EM, V7: lab tooling, uncounted like `scripts/qa/`). Tests in `src-tauri/tests/`, `tests/gui/`, `scripts/qa/`, `scripts/release/` and `scripts/lab/` are not counted.

**Other things to keep.**
- Safety rules for unattended runs: no microphone, no keystroke dispatch, never the real identifier `com.voxxa.app`, `--shadow`/`--replay`/`--presenter none` only for `voxxad`, never the real Desktop, never the mail program or Explorer, never install a built installer, never handle a key or secret, and stop every process you start, by PID. `test:gui:e2e` can leave headless Edge processes behind; check after each run.
- Build and test the tools with `--features cli`. Give each lane its own `CARGO_TARGET_DIR`; on this PC a full `cargo test` link once failed with Windows error 1455 (paging file) and passed with `-j 2`. Builds rewrite the line endings of `src-tauri/gen/schemas/*.json` and `src-tauri/Cargo.toml`; restore them with `git checkout` (#91).
- Write files with the Edit or Write tools, not Bash heredocs (#56). Check `git grep -lIP '[\x00\x0b]'` before every commit.
- CI: keep Linux on `ubuntu-22.04` (the `unshare -rn` comment in `ci.yml`), and keep the Windows socket test's per-child time window.

### Still open from earlier steps
- **Founder checklist** before any pilot leaves shadow mode: QA report Q2 §10 (M1–M14), the security checklist, Q3-07 (#51), the usability script on the founder's machine (Q8-01, #109), now with Call for help and "What to do" (Q9-07, Q9-12), and **setting the support e-mail address (Q9-01)**. **M15 Keystroke with WorshipTools Presenter** on LHMEZPC01 (R0's M8): with Presenter open, step 2 names it; keys are held while Presenter is not in front; F10 once the unblank is confirmed; Presenter not run as administrator (Windows drops Voxxa's keys silently). **M16 Song change:** Voxxa asks to put the next song live and presses nothing across songs. If the light goes green but Presenter shows the wrong item, Voxxa did not see you put the song live: put it live, then click the slide being sung in Presenter (not the song chip: for the song Voxxa already asked for, the chip presses Left back to slide 1, and Left on Presenter's first slide is untested). Also check what Left on a song's first slide does in Presenter. M17 is the next bullet. Test card T is done (`reviews/2026-11-20-worshiptools-founder-test.md`).
- **M17 New Life, local eval only** (Q9V; ADR-019 §§ 7-9; R0's record, `reviews/2026-11-20-ponytail-r0.md:219`, calls this check "M16": it is M17). On LHMEZPC01, in Windows PowerShell, from the repository root. The full text is `fixtures/README.md` "Making the New Life fixture", steps 1-9. A report, not a merge gate. **Steps 2-4 are done** (2026-11-23, at your request; ADR-019 amendment of that date) in the local worktree `C:\dev\voxxa-private` (branch `local/private-eval`, never pushed): `audio.wav` from your New Life lyric video (2:00), `setlist.json` from the song's 18 slides in Presenter. **Left for you:** step 5 (tap the truth while the 2-minute WAV plays), then steps 6-8, from that folder. New Life is the church's own song (Lighthouse Worship): CCLI Song # "none"; the church's CCLI number 2919521 is already in row 1.
  1. **Once.** `winget install Gyan.FFmpeg`, then open a new PowerShell window. Download Whisper Tiny in Voxxa (Advanced, then Models, then Tiny). Build the tools: `cargo build --manifest-path src-tauri/Cargo.toml --features cli --bin voxxad --bin voxxa-eval`
  2. **The folder:** `New-Item -ItemType Directory -Force fixtures\private\new-life`
  3. **The audio** (replace `<path>` with the full path of your .mp4, keep the quotes): `ffmpeg -i "<path>" -vn -ar 16000 -ac 1 -c:a pcm_s16le fixtures\private\new-life\audio.wav`
  4. **The setlist.** In Notepad, write the slides as Presenter shows them in this recording, in order, one empty line between slides, from the church's own licensed text; save as `fixtures\private\new-life\slides.txt` (UTF-8). Then paste the snippet from README step 4 into PowerShell. It prints only "setlist.json: N slides" and writes `setlist.json` without a byte-order mark (`Set-Content -Encoding utf8` would add one, and the eval then stops with "not a setlist (Syntax error at line 1, column 1)").
  5. **The truth:** `powershell -ExecutionPolicy Bypass -File fixtures\tools\tap-truth.ps1 -Wav fixtures\private\new-life\audio.wav`. Press Enter when the first slide's words begin (slide 0) and at each next slide; a number + Enter marks that slide (also after a blank, to show the same slide again); `b` + Enter a blank; `q` + Enter stops. It refuses to overwrite an existing `truth.jsonl`. Or write it by hand (README step 5).
  6. **Check the setup** on a public fixture: `cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxa-eval -- --full fixtures/recordings/prayer-then-reprise`. A table means the model and the tools work; a `FAIL total` line after it is normal. "voxxad failed with exit code: 1" here means the model is missing or the tools are not built.
  7. **Run the eval:** `cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxa-eval -- --full fixtures/private/new-life`. It prints numbers only. `FAIL` lines and exit code 1 are expected (no baseline row for a private fixture). If step 6 worked but this stops with "voxxad failed with exit code: 1", `audio.wav` is missing or not 16 kHz mono 16-bit: redo step 3. Never add `--record`, and never run `voxxad` on this audio by hand.
  8. **Record it:** `git rev-parse --short HEAD` for the commit. Fill the pending cells of row 1 of `fixtures/LICENSED_RUNS.md`: the date, the commit and the `new-life` row's numbers only (slides, gotos, hits, missed, precision, recall, median, p95, false, double, blank and unblank ms). No words, no paths under AppData, no hashes.
  9. **Before you commit:** `git status --short` must list nothing under `fixtures/private/` and no audio or video file; `cargo test --manifest-path src-tauri/Cargo.toml --test media_guard` must pass. Then `git add fixtures/LICENSED_RUNS.md` and commit only that file, through a PR like any other change. Never `git add -f` anything in `fixtures/private/`. `Remove-Item -Recurse fixtures\private\new-life` deletes the fixture when you no longer need it (the .mp4 is not in it).
- **Founder:** apply to SignPath; open Partner Center. #73 is closed as "local eval only" (ADR-019 § 9). Tap the New Life truth and run its eval (M17 above; the audio and setlist are made). Confirm the F10 unblank key (T3; ticket Q9W-02).
- **Done since (2026-11-24):** the founder made "media guard" a required check on `main` through the ruleset `main` (id 27988429); #159 is closed.
- **Founder (Q10):** add the release secrets and variables when ready (SignPath: secrets `SIGNPATH_API_TOKEN`, `SIGNPATH_ORGANIZATION_ID`, variables `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG`, and the artifact configuration and a manual-approval policy in SignPath; Azure fallback: the six `AZURE_*` secrets; updater: `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`; winget: `WINGET_TOKEN`); confirm you hold the private key for pubkey 84F2CD98C608E9C9 or generate a new pair yourself and replace the pubkey; confirm the winget identity `nategroks.Voxxa`; publish the draft when ready (`docs/RELEASING.md` §§ 3-4; #59 first). The full list is in `status.md` and `RELEASING.md` § 1.
- **User decisions:** the cut-list ADR-012; Q6-01 (#83) and Q6-10 (#89); Q10-06 (keep or drop ADR-008's "stable" channel).
- **Q1 A15 follow-ups:** Q7-12 (#106); re-run the Windows verification on the merged head (`handoff-local-windows.md`); `docs/signing-policy.md` and `SIGNING.md` now describe the same pipeline (Q10); read them through once more when SignPath answers.

**Process rule (user, 2026-11-11):** every prompt (Q2…Q27) also runs independently through ponytail. Run code steps as two lanes plus cross-review, and verification and close steps (Q11 is one) as `ponytail` + `ponytail-audit`. Record the result in `reviews/YYYY-MM-DD-ponytail-<Q>.md`.

---

## Handoff History
- 2026-11-21 Q9V → Q10 and 2026-11-19 Q9 → Q10: Q9V added the media guard and a numbers-only `voxxa-eval --full` (ADR-019 §§ 7-9); merged into `main` as 5bbac72 (PR #157); 10 tickets filed as #158-#167; #105 closed. The two sections that briefed Q10 (Q10's task; tags and releases, signing secrets, the updater, the budget, the CSP, the installers, the docs that change with a download) are in this file's git history (f424c74).
- 2026-11-20 Q9W → Q9V: Q9W found WorshipTools Presenter by its process, guarded its keys and stopped stepping across songs (ADR-019 §§ 1-4 and 10); merged into `main` as 84a3966 (PR #144); 12 tickets filed as #145-#156; #117 closed; the full section, with Q9V's task and what Q9V had to know, is in this file's git history (be4819b).
- 2026-11-19 Q8 → Q9: Q8 built Simple mode in front of the existing panels (ADR-017: the mode switch, the status light with one sentence, the first-run flow, and a Call for help placeholder); the merge blocker Q8-10 was fixed in 88aa63b and fce3e58 and verified; merged into `main` as a3967e8 (PR #108); 15 tickets filed as #109–#123; the full section, with the GUI testing method, the Call for help notes for Q9 and the budget table, is in this file's git history (89f4ccb).
- 2026-11-19 Q7 → Q8: Q7 closed Increment 1′ (a determinism test on 3 OSes, a zero-sockets test for `--replay`, the report-only full eval, the tools out of the installers, the CLI release notes, the Companion guide and the runbook); merged into `main` as c448139 (PR #95); 12 tickets filed as #96–#107; #47 and #75 closed; the full section, with the eval commands, the budget table and the CI notes, is in this file's git history (ee431ce).
- 2026-11-19 Q6 → Q7: Q6 built ADR-009's minimum (the evidence tracker, ADR-016) on six synthetic fixtures (false advances 1 → 0, p95 11.23 → 4.87 s), with the user's one-time baseline exception for the jump row; merged into `main` as a60d1ce (PR #82); 12 tickets filed as #83–#94; #76 and #62 closed; the full section, with the eval commands, the determinism trap and the re-recording rules, is in this file's git history (6386f6b).
- 2026-11-13 Q5 → Q6: Q5 added `voxxa-eval` (replay in CI, `--full` with Whisper Tiny locally), two stand-in fixtures, `fixtures/baseline.json` and a CI eval step (ADR-015); merged into `main` as 69f7d27 (PR #72) after the orchestrator closed Q5-08, Q5-09 and Q5-10's M52/M55 with tests (5858872) and proved the gate in real CI (run 43469439549); 9 tickets filed as issues #73–#81; the full section, with the eval commands, the first numbers and the Q5-04 reproduction, is in this file's git history (4edd7f6).
- 2026-11-13 Q4 → Q5: Q4 put Whisper behind ADR-004's `Recognizer` trait as a 5 s window decoded every 1 s, with a stitcher and a session-log `window` line (ADR-014); code head a4bae0e, merged into `main` as 571cf0d (PR #58); 13 tickets filed as issues #59–#71; #46 and #52 closed; the full section, with the schema, cadence, replay and alignment notes for the eval, is in this file's git history (c10e963).
- 2026-11-12 Q3 → Q4: Q3 added the headless `voxxad` CLI and moved the listening loop into `voxxa_lib::listen::run` (ADR-013; schema v1, byte-identical replay); code head 912b978, merged into `main` as ec6d85e (PR #45); 12 tickets filed as issues #46–#57; Q3-02 (#46) handed to Q4; the full section is in this file's git history (a4bae0e).
- 2026-11-12 Q2 → Q3 (handed to the user for ADR-012, then Q3): Q2 verified the merged base in simulate mode and fixed every crash, data-loss, freeze and wrong-slide defect found, with tests (code head 713f40f after the ponytail-audit re-run, merged into `main` as 7bd84a1); 43 tickets filed as issues #2–#44; the full section, with the unattended-run needs and the cut-list evidence, is in this file's git history (f2bcea1).
- 2026-11-11 Q2: QA + security verification in simulate mode; 18 fix-now items + verifier finding Q2-44 fixed with tests; two fix lanes (10x, ponytail) → 10x base with ponytail grafts; 34 tickets; ADR-011 stage window compliant by default; cut-list evidence for ADR-012.
- 2026-11-11 Q1: May branch merged per ADR-010 + A1–A15; two lanes (10x, ponytail) → 10x base with ponytail grafts; all local gates green; build.yml YAML fixed.
- 2026-11-11 Q0 gate: the user accepted ADR-010 as amended; ADR-011; cuts deferred until after Q2; Q2 widened to cover wrong-slide defects.
- 2026-11-11 Q0: claims verified, ADR-010 path table + amendments A1–A15, ponytail lane; stopped at the user gate.
- 2026-11-11 re-planning: May branch discovered; ADR-010 Proposed; prompt pack regenerated for /10x-Team:10x-team.
- 2026-10-24 init → Discovery: `.10x/` created.
- 2026-10-24 Discovery → Strategy: codebase scanned; critical finding: model never loaded, VAD never initialized.
- 2026-10-24 Strategy → Design → Planning: specs + ADR-001…009 + prompt plan written in one pass after five-angle research.
