# 06 · Implementation plan: the order of work, one lane per task

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).**

**Status:** Approved (the Pre-Code Gate passed). **Approved:** 2026-12-05 06:17 UTC by the founder (FD-01).
**Written:** 2026-12-05 (UTC) by the integrator (Opus), read-only on `C:\dev\voxxa-newton` at `main` d73532c (rc.10).
**Cites:** `01-prd.md` (US-10 … US-84), `02-trd.md` (quality attributes, doors D1 … D6, seams), `03-uiux-and-handoff.md` (S-01 … S-10,
D1 … D6), `04-app-flow.md` (F-01 … F-12), `05-backend.md` (E-01 … E-18, API-01 … API-48), `07-founder-decisions.md` (FD-01 … FD-25).
This doc owns the T-xx tasks and the milestones. `00-orchestration.md` says how each task runs as a lane.

## Reading this plan

Each task is one lane: one Phase A spec, one founder approval, one Phase B build, one review transaction, one merge. A fresh lane can run
a task from its block below plus the docs it cites. Read in order:

1. [Choosing Milestone 1](#choosing-milestone-1): which risk to a real Sunday goes first, and why.
2. [Sequencing on one PC](#sequencing-on-one-pc): the rules the calendar follows.
3. [Listing the milestones](#listing-the-milestones): goal, risk retired, exit criteria, what slips.
4. [Defining done for every task](#defining-done-for-every-task): the checks every lane runs.
5. [Running the tasks](#running-the-tasks): T-01 … T-32.
6. [Testing the plan](#testing-the-plan), [Tracing every story to a task](#tracing-every-story-to-a-task),
   [Recording drift](#recording-drift).

## Choosing Milestone 1

Milestone 1 retires the risk most likely to put a wrong slide in front of the room on a real Sunday. Four candidates were named. This
table compares them on the code at d73532c.

| Candidate | What happens on a Sunday | Can code retire it now? |
|---|---|---|
| **A reconnect clears HOLD and STOP** | The operator presses STOP (F20) and drives by hand. FreeShow restarts, and the operator presses Connect in Settings (`main.js:1342`) or in the guide (`firstrun.js:99`). `connect_presenter` replaces the follower's state with `Sent::default()` (`commands/mod.rs:824-825`), which clears `holding`, `stopped` and the watchdog hold (`dispatch.rs:29-39`). The next conductor decision moves FreeShow while the operator believes voxxa is stopped. Nothing on screen says STOP was lifted. | Yes, in a few lines (T-03). |
| **Four ways start without the check** | The Listen button (`main.js:725-733`), the tray (`main.js:911-913`), Space on the rich page (`main.js:1622-1626`) and `POST /api/v1/listen/start` (`http_api/mod.rs:86`) start following with no check. Three guards soften this: the re-arm rule after STOP (`readiness/mod.rs:71-76`), the re-slice at Songs when FreeShow answers (`setsource/mod.rs:409-421`), and FA-102's in-set rule. What is left: following a set the check would refuse when FreeShow does not answer, and Space stopping listening on the rich page when the operator means HOLD. | Yes (T-04, T-05). |
| The rc.10 lag ("it lags a bit more") | Slides arrive later. That costs G2's on-time score, not correctness. 02 lists three hypotheses and no numbers. | No. It needs the shadow Sunday log and the rc.9/rc.10 logs first (T-02). |
| The page swap | The founder's visible ask. Its risk: the swap makes `#app` the page that opens first, and `#app` is where Space stops listening and Listen skips the check. | Not safely before the two rows above. |

**Milestone 1 is the first two rows: nothing moves a slide the operator stopped, and every start passes one check.** The reconnect is
the worse of the two because it defeats the control an operator reaches for when voxxa is wrong (02 quality attribute 1, Safety), and it
fails silently. The bypasses come with it because the page swap the founder asked for would otherwise put Space-stops-listening on the
first page. Milestone 1 also takes the third way voxxa changes the screen against the operator: a manual Next before anyone sings
blanks FreeShow, because a missing `last_speech` reads as 86,400 s of silence (`aligner/mod.rs:378-381`; founder report, tickets file
2026-12-04 19:10). If Milestone 1 must shrink, that task (T-06) moves to Milestone 2 first.

The swap is Milestone 2 and starts its Phase A while Milestone 1 builds, so the founder sees it in the next rc after Milestone 1.

## Sequencing on one PC

The booth PC (4 cores, 16 GB, GTX 960 2 GB) is also the build machine (TELOS C0). The calendar follows these rules:

- **One cargo user at a time.** A Phase B build and a review transaction each hold the shared target `C:\dev\v13a-pony-target` with
  `-j 2`. A GPU build uses `C:\dev\vulkan-target` (cold build 14 min 39 s, V24) and still counts as the one cargo user.
- **The booth PC is open for builds and tests at all hours until this plan is done** (FD-08, founder 2026-12-05 06:17: "always open
  until this is done"). One exception, raised with the founder and pending his answer: no cargo command while a live service runs,
  because FreeShow and voxxa share the 4 cores. Lanes treat it as in force until he answers.
- **Phase A needs no cargo.** Specs are reading and writing, so the next task's Phase A runs while the current task builds.
- **Shadow Sunday 2026-12-06 changes no software** (founder, 2026-12-04: "don't modify the software for this in any way"). Nothing in this
  plan reaches the booth before Monday 2026-12-07. rc.10 is the baseline.
- **Latency work starts after the first shadow data** (founder decision 6, 2026-12-04 21:31; T-02 reads it). Milestone 3 waits on T-01
  and T-02.
- **The founder decides every test and deploy date** (FA-81 … FA-98). Dates below are earliest starts, not commitments.

```mermaid
flowchart LR
    M0["M0 · Shadow Sunday and lag evidence<br/>T-01, T-02 · no software change"] --> M1["M1 · Nothing moves a stopped slide;<br/>one way in · T-03 … T-06 · rc.11"]
    M1 --> M2["M2 · Simple opens first, two-answer check<br/>T-07 … T-12, T-32 · rc.12"]
    M0 --> M3["M3 · Latency toward 1 s<br/>T-13 … T-16 · rc.13"]
    M2 --> M3
    M3 --> M4["M4 · FreeShow is the one source; restart resumes<br/>T-17 … T-23"]
    M2 --> M5["M5 · Install and booth ops<br/>T-24 … T-27"]
    M4 --> M6["M6 · Prep, evidence, later latency<br/>T-28 … T-31"]
```

Milestone 5 touches no Sunday path, so its tasks fill gaps between other lanes once their decisions are in.

## Listing the milestones

| Milestone | Goal | Stories | Risk retired | Exit criteria (measurable) | If it slips |
|---|---|---|---|---|---|
| **M0** · Shadow Sunday and lag evidence (2026-12-05 … 12-08) | Collect the first observed Sunday and explain rc.10's lag, with no software change | US-60, US-61, US-22 | Latency work aimed at a guess | Shadow log, observer record and tapped truth on disk; one numbers-only report; each of the three lag hypotheses marked confirmed or ruled out with numbers | M3 waits; M1 and M2 do not |
| **M1** · Nothing moves a stopped slide; one way in (rc.11) | HOLD, STOP and the watchdog hold survive every reconnect, and a lost FreeShow is said at once; every start passes one rule; Space means HOLD; no blank before speech | US-12, US-14, US-70, US-71, US-73, US-76 | A wrong move after STOP; following past a failed check | Tests prove each of the four T-03 … T-06 breaks red then green; e2e counts 0 `start_listening` calls from Listen, tray and Space until Start Songs; an HTTP start runs the check and starts only on Ready, never on Not ready or a stale Ready; T-04's simulation of every way in against every check state and race passes (FD-07); a lost FreeShow shows on screen within 2 s and logs one `presenter_lost` line (FD-02); rc.11 passes the PE-stamp check; the first Sunday on rc.11 logs 0 `dispatch` lines with `result: sent` while HOLD or STOP is on | M2 cannot ship (the swap needs it) |
| **M2** · Simple opens first with a two-answer check (rc.12) | The founder's 04:58 complaints closed: the rich page first as "Simple", "Advanced" lists the slide keys, the check says Ready or Not ready inline, waits show the working mark, the tray icon shows the live state | US-10, US-11, US-13, US-15, US-16, US-17, US-18, US-74, US-75 | The operator cannot navigate or read the verdict | All seven 03 seam rows green; every S-01, S-02, S-03 state in 03's tables built; the window-close behaviour tested on the booth (04); a cold-user run of "start Songs" passes without help | The booth keeps the one-column page first |
| **M3** · Latency toward 1 s (rc.13) | Every move's lag in the log; the GPU recogniser on the booth with a CPU fallback | US-20, US-21, US-23, US-26, US-83 | The 1 s goal stuck at ~4 s on CPU Tiny | Median heard-to-confirmed lag ≤ 2.0 s and p90 ≤ 2.5 s on one live Sunday (V24 estimate 1.9 s; the PRD's 1.0 s median needs the onset trigger, T-30); V24-01 … V24-05 pass; a missing `vulkan-1.dll` falls back to CPU Tiny | G2 is judged at 1.5 s for longer (FD-10) |
| **M4** · FreeShow is the one source; a restart resumes | The order and the slides come from FreeShow; Start and a restart pick up from FreeShow's slide | US-30 … US-34, US-40 … US-46 | A stale order; a restart that jumps | A FreeShow project with a media item builds a set without it; a restart mid-song resumes on FreeShow's live slide with 0 moves before the Resume card's answer | The tech lead keeps the Planning Center panel |
| **M5** · Install and booth ops | The names Windows shows read as decided; rollback in ≤ 5 min; the first silent install takes | US-80, US-81, US-82, US-83, US-84 | A bad rc stuck on the booth | Rollback timed ≤ 5 min with saved choices intact; the first `/S` run replaces the binary 3 times out of 3 | Each install keeps the 3-run retry |
| **M6** · Prep, evidence, later latency | One weekly checklist; a report per Sunday; the onset trigger and HOP 500 if shadow data supports them | US-24, US-25, US-50 … US-52, US-63 | Manual prep drift; no comparison across Sundays | The checklist run twice by the founder; 4 Sunday reports comparable; onset and HOP each behind a default-off switch with eval numbers | G3's gate takes longer to read |

## Defining done for every task

Every code task (T-03 … T-31 except the booth tasks) is done when all of these hold. A task block lists only what it adds.

1. **Spec approved.** The Phase A spec names its seams and records the founder's approval date (`00-orchestration.md`).
2. **Acceptance criteria pass,** including each failure case, for every story the task names (Ship Audit row 15).
3. **Every screen state is built** for each screen the task touches, per 03's state table, with N/A reasons kept.
4. **Gates pass:** `cargo fmt --all -- --check`; `cargo clippy --all-targets -- -D warnings` and with `--features cli`;
   `cargo test --features cli` with the count before and after (385 at V22); the replay and golden tests unchanged and green;
   `python -I scripts/loc_budget.py` exit 0; the media guard green; `npm run test:gui` (62 at V22) and `npm run test:gui:e2e` (594 checks
   at V22) when `src/` changed, and `npm run build` then.
5. **Lane scan:** 0 hits on every commit's added lines (pattern file in `00-orchestration.md`).
6. **Quick Scan** (no-vibe-tells Phase 3) on the touched files: every hit fixed or justified in the PR (Ship Audit row 13).
7. **Mutation check:** `sh <supermatt tdd skill>/scripts/mutate.sh` on every changed file; each mutation red or listed as a survivor
   with the input tried.
8. **Doc Pack in sync:** any departure from 01 … 06 is edited in the same PR and logged in [Recording drift](#recording-drift)
   (Ship Audit row 16).
9. **Records:** `status.md`, `handoff.md`, the role decision files and a tickets file for anything deferred.
10. **Booth checklist lines** for anything only the booth can prove, for the founder to run.

Ship Audit rows that a Windows desktop app at 420 × 600 cannot meet as written: 2 (no network in a service; read it as "FreeShow slow"),
4 (no on-screen keyboard), 12 (no deep links), 29 (no phone browser). They are N/A for every task.

## Running the tasks

Budgets are tokei code lines from `scripts/loc_budget.py` rows at V22 (`status.md:61`) plus the V22 review (set source 463). Caps only go
down. A lane that cannot fit removes lines first or stops and reports.

### Milestone 0 · Shadow Sunday and lag evidence

#### T-01 · Observe shadow Sunday 2026-12-06

- **Traces:** US-60, US-61 · F-10 · E-01, E-02 · no screen (voxxa stays closed).
- **Who runs it:** the founder at the booth, with the orchestrator. Not a build lane; no code changes.
- **Steps:** follow `tmp\shadow-sunday\runbook-from-w8-review.md` (04 F-10): Saturday, build `voxxad.exe` and `voxxa-eval.exe` from one
  checkout with the V0 release flags, refresh the set to Ready, copy it to `%APPDATA%\voxxa\shadow\2026-12-06\set.json`, close voxxa;
  Sunday, start the read-only observer and `voxxad --shadow`; evening, score with `voxxa-eval`.
- **Done when:** the shadow log, the observer record and the tapped truth exist; one report under `.10x/reviews/` holds numbers only
  (moves, Correct, On time at 1.0 s and 1.5 s, FD-10); the app was not started all day.

#### T-02 · Explain rc.10's extra lag

- **Traces:** US-22, US-20 (evidence only) · E-02 · API none.
- **Who runs it:** a read-only analysis lane, after T-01. No cargo; it may run the built `voxxa-eval`.
- **Steps:** test 02's three hypotheses against numbers-only session logs from rc.9 and rc.10 and the shadow log: (1) a larger model
  picked through `voxxa.lastModel` (`main.js:1047-1050`); (2) CPU load on the 4 cores; (3) the arm-time re-slice (`setsource/mod.rs:409-421`).
- **Done when:** each hypothesis reads confirmed or ruled out with its numbers; the review record says which M3 task the result moves
  first; no heard word, title or lyric appears in it.

### Milestone 1 · Nothing moves a stopped slide; one way in

#### T-03 · Keep HOLD and STOP through a FreeShow reconnect

- **Traces:** US-70, US-71, US-76 · F-04, F-05 · S-01, S-03, S-04, S-05 (the lost-connection sentence and strip), S-09 (Settings
  connect), S-06 (guide connect) · E-02 (`presenter_lost`, `presenter_back`), E-11 · API-14 · FD-02 (answered: "yes with notification
  that connection was lost").
- **Files:** `src-tauri/src/commands/mod.rs` (`connect_presenter`, `:807-833`); `src-tauri/src/dispatch.rs` (`Sent`, `:14-39`);
  the session log writer (`src-tauri/src/session/`); `src/main.js` (`:1338-1356`, show the refusal; `:909`, today's `presenter-error`
  toast); `src/simple/simple.js` (`:124`); the stage strip (`src/stage*`); `src-tauri/tests/dispatch.rs`, `tests/gui/e2e.mjs`.
- **Seams (confirm in Phase A):** `connect_presenter` through the command with a fake presenter; `Sent`'s public methods; the
  listening loop with a presenter stub that stops answering; e2e over the GUI mock for the sentence. Breaks: a reconnect clears
  `stopped`, `holding` or the watchdog hold; a reconnect while following is accepted; a lost FreeShow shows nothing for more than 2 s;
  no `presenter_lost` line is written; a move is sent while FreeShow is lost.
- **Budget:** wiring 1,428 / 1,438 (10 left; `commands/` and `dispatch.rs` are both in it); session 329 / 570; GUI 2,803 / 3,000;
  Simple 467 / 600. Estimate 8 Rust lines for the reconnect, plus the loss notice. Phase A measures the notice: today's
  `presenter-error` event covers a failed move; saying the loss while nothing is sent needs the 2 s probe (04 F-05 step 2). If wiring
  cannot hold it, the lane removes lines first or stops and reports.
- **Done when:** a reconnect while following is refused with "I'm following right now. Press Off, then connect." (05); a reconnect while
  Off keeps HOLD, STOP and the watchdog hold and resets only the sent position; S-09's error state shows the refusal; while Songs runs,
  a lost FreeShow shows "I lost the connection to FreeShow. I'm holding and sending nothing. Open FreeShow; I'll ask before I move again."
  on the page in front and "‖ holding: offline" on the stage within 2 s, and the session log gets one `presenter_lost` line and, when
  FreeShow answers, one `presenter_back` line (US-76); Ship Audit rows 3, 7, 9, 11.

#### T-04 · One start rule for every way in

- **Traces:** US-14, US-13 (the blocking list), US-70 · F-03, F-04 · S-02, S-10 · E-11 · API-04, API-07, API-47 · FD-03, FD-06, FD-07
  (all answered 2026-12-05 06:17 UTC; FD-03 and FD-07 follow the orchestrator's reading, pending the founder's correction).
- **Files:** a new `src-tauri/src/gate/` module and its `scripts/loc_budget.py` row (FD-07); `src-tauri/src/commands/mod.rs`
  (`start_listening_with_state`, `:238-276`); `src-tauri/src/http_api/mod.rs` (`:86`, `:245`); `src-tauri/tests/http_api.rs`,
  `src-tauri/tests/readiness.rs`; ADR-034 amendment for § 4. Keep one blocking list: Phase A picks where it lives, and the gate module
  is the recommendation, so the window and HTTP cannot disagree; API-07's reply then carries "start allowed" for T-08 to read.
- **Seams:** a pure `gate` function (last verdict, its time, changes since: load, Refresh, reconnect) and the router test for
  `POST /api/v1/listen/start`. Breaks: HTTP starts past Not ready; a Ready older than 60 s starts; a load, Refresh or reconnect after the
  Ready still starts; the re-arm after STOP accepts a Not ready; an HTTP start with no fresh Ready starts without running the check.
- **The critical simulation (FD-07: "also take into critical simulation").** The gate is safety-critical, so T-04 proves it with a
  table-driven simulation that runs every way in against every check state and every race, and asserts that exactly zero or one
  session starts and that none starts past a Not ready or a stale Ready:
  - **Ways in:** Start Songs on S-01, Songs on S-03, the tray's "Start Songs", Space, `POST /api/v1/listen/start`, and the re-arm
    after STOP.
  - **Check states:** none yet; running; Ready under 60 s; Ready over 60 s; Ready then a load, a Refresh or a reconnect; Not ready on
    each blocking row; the check failed or timed out at 10 s.
  - **Races:** a double press; HTTP and the window together; a reconnect, a Refresh or a load while the check runs; Off or STOP while
    the check runs; a second HTTP start while the first one's check runs.
  The pure `gate` function takes the full cross product in a Rust test; the races run as Rust tests with threads against the `ARMING`
  lock and a stub presenter; the GUI ways run as e2e over the GUI mock. Every cell names the outcome it expects, so a mutation of the
  gate turns at least one cell red.
- **Budget:** new gate row, estimate 60, cap 180 (FA-54 "× 3", FD-07); wiring 10 left after T-03 (likely fewer); readiness 1,300 / 1,300
  (no line added there).
- **Done when:** the window, the tray and HTTP all use the one rule; an HTTP start with no fresh Ready runs the check in the window and
  starts on Ready, and on Not ready starts nothing and replies with the blocking row's sentence (FD-03); Phase A records which reply
  code means "check running" and which "refused"; every cell of the critical simulation passes; Ship Audit rows 3 (double press and
  HTTP plus GUI together start one session), 7, 15, 20.

#### T-05 · Send the window's ways in through the check; Space means HOLD

- **Traces:** US-12, US-14 · F-03, F-04 · S-01 (today's `#app`), S-03, S-10 · API-04, API-07, API-09 · FD-04, FD-05 (both answered).
  Space while following stays HOLD: the orchestrator's reading, pending the founder's correction. If he means nothing at all, this
  task drops Space-as-HOLD. The tray icon is T-32.
- **Files:** `src/main.js` (Listen `:725-740`, tray handler `:911-913`, keys `:1613-1626`, help text `:1659`);
  `src-tauri/src/tray/mod.rs` (`:14`, `:24-40`, the label "Start Songs"); `src/health/health.js` (opened from `#app`);
  `tests/gui/e2e.mjs`.
- **Seams:** e2e over the GUI mock. Breaks: a path that calls `start_listening` before Start Songs on the check; Space wired to start or
  stop; Space while Off doing anything (FD-04).
- **Budget:** GUI 2,803 / 3,000. `tray/` counts in "everything else" (904 / 904, 0 left), so the tray change must not add a line.
- **Done when:** the check in M1 is today's full-window check page (M2 makes it inline); the `?` list and help text say
  "Space: HOLD while Songs is on"; Ship Audit rows 9, 11, 21, 24.

#### T-06 · No speech yet never blanks

- **Traces:** US-73 · F-02 · E-11 · API-11, API-13.
- **Files:** `src-tauri/src/aligner/mod.rs` (`last_speech`, `:209`, `:247`, `:378-381`); `src-tauri/tests/conductor_scripted.rs`.
- **Seams:** the `Conductor` public API with scripted time. Breaks: a manual Next or a song jump before any speech leads to
  `BlankHold`; the fix suppresses a real blank after real silence.
- **Budget:** conductor 1,186 / 1,200 (14 left). Estimate 6 lines.
- **Done when:** a manual move before any speech starts the silence clock at the move (as `resume` does, `:366-374`); replay and golden
  tests unchanged; Ship Audit row 15.

### Milestone 2 · Simple opens first with a two-answer check

Phase A for T-07 … T-12 runs while M1 builds. The V23 phase A draft (`.10x/specs/2026-12-05-v23-spec.md`, local commit 842b0cc) is
folded into 03 and feeds these specs.

#### T-07 · Open on the rich page as "Simple"; "Advanced" lists the slide keys

- **Traces:** US-10, US-11 · F-01, F-02 · S-01, S-03, S-06, S-07 · E-05, E-18 · 03 D1 (a) · FD-09.
- **Files:** `index.html` (`:11-22`); `src/simple/simple.js` (`:16-38`); `src/main.js` (load); `src/simple/help.js` (reachable from both
  pages); `tests/gui/e2e.mjs`; ADR-017 amendment 2 (amends ADR-010 D4).
- **Seams:** e2e "the launch page" row (03 § 9). Breaks: the rich page hidden again; a remembered page choice.
- **Budget:** GUI 2,803 / 3,000; Simple 467 / 600. Estimate 40 lines (03 D1).
- **Done when:** both pages' header labels read "Simple" and "Advanced" as the founder named them; the guide opens over S-01; Call for
  help shows on both pages; the main window's close button behaviour is tested on the booth and recorded (04: no `CloseRequested`
  handler in `lib.rs`); Ship Audit rows 1, 9, 11, 14, 17, 21.

#### T-08 · Two answers from the check, inline on both pages

- **Traces:** US-13, US-14, US-74 · F-03 · S-02 · API-07 · 03 D2 (a), D3 (a), D4 (a) · FD-06.
- **Files:** `src/health/logic.js` (`healthState`, `:85-107`); `src/health/health.js`; `src/health/*.css`; the two hosts in
  `index.html` and `src/simple/`; `tests/gui/health_logic.test.mjs`; `tests/gui/e2e.mjs`.
- **Seams:** the pure verdict function (six backend rows → Ready or Not ready + fix + five rows + start allowed), and e2e in both hosts.
  Breaks: a third verdict; amber turning the band red or adding "with a note"; a blocking red leaving Start on; a grey row after a result.
- **Budget:** health 226 / 450.
- **Done when:** the band never shows a third answer and the button never reads "anyway" (resolved, README change log); practice rows
  sit under "For the tech lead"; all eight S-02 states built in both hosts; Ship Audit rows 5, 9, 11, 15, 17, 25.

#### T-09 · The Run card and the hold sentence on both pages

- **Traces:** US-17, US-71, US-75 · F-04 · S-01, S-04, S-05 · API-06 · FD-14 (stage words).
- **Files:** `src/run/run.js`, `src/run/run.css`, `src/main.js` (`get_status` poll), `src/stage*`; `tests/gui/run_logic.test.mjs`, e2e.
- **Seams:** e2e over the run mock. Breaks: no HOLD button on S-01 while following; the hold sentence differs between pages; a stale
  "following" after two failed `get_status` polls.
- **Budget:** Run 253 / 350; GUI 2,803 / 3,000.
- **Done when:** the red strip shows on S-01 for STOP and a refused move; Ship Audit rows 9, 10, 11, 24.

#### T-10 · The working animation

- **Traces:** US-15, US-83 (its motion) · S-01, S-02, S-03, S-08 · 03 § 4 (the mark, waits W1 … W7), D5 (a) · FD-15.
- **Files:** the token file (`--dur-loop`, `--ease-calm`, `--stagger`); one shared CSS component for the mark; the wait hooks in
  `src/main.js`, `src/health/health.js`, `src/simple/firstrun.js`; `tests/gui/tokens.test.mjs`, e2e.
- **Seams:** e2e with mocked waits. Breaks: a mark on a 200 ms wait; no mark on a 600 ms wait; motion under Reduce Motion; motion past
  30 s.
- **Budget:** GUI 2,803 / 3,000. Estimate 20 CSS lines plus the hooks (03 D5).
- **Done when:** only `transform` and `opacity` animate; the 10 s line names what is slow and what to do; Ship Audit rows 23, 25, 26, 27.

#### T-11 · Fit at 420 × 600 and at 200 %

- **Traces:** US-16 · S-01, S-02, S-03 · V19B234-11 (clipping), V19B234-05 (`inset` on old WebView, `run.css:36`).
- **Files:** CSS for the three screens; `tests/gui/e2e.mjs`.
- **Seams:** e2e at 420 × 600 and 210 × 300: no text box clipped by an `overflow: hidden` ancestor. Break: V19B234-11 returning.
- **Budget:** GUI 2,803 / 3,000.
- **Done when:** current slide text ≥ 18 px; rows wrap at 150 % Windows scaling; Ship Audit rows 5, 10, 28.

#### T-12 · Name a silent input

- **Traces:** US-74 · F-06 · S-02 (Sound row), S-04 (hold sentence) · E-11 · FD-06 (pure silence blocks).
- **Files:** the input chain (`src-tauri/src/input/`); the Sound row's code path to the GUI; `docs/runbooks/no-audio-device.md`
  (a Voice Clarity step); `src-tauri/tests/input_chain.rs`.
- **Seams:** the input chain's public function over synthetic buffers. Breaks: bit-exact zero buffers read as "quiet"; a quiet real
  signal read as "silent".
- **Budget:** input chain row, cap 600 (measure at Phase A); readiness 1,300 / 1,300 (no line added).
- **Done when:** the Sound row says pure silence and links the runbook; Ship Audit row 7.

#### T-32 · The tray icon shows the live state

- **Traces:** US-18 · F-02, F-03 · S-10 (the four looks and their accessible names) · API-06 (the state it reads) · FD-05 (answered:
  "the tray icon can be initiate to show the status of listening, processing or singing"). The four looks are the orchestrator's
  reading, pending the founder's correction.
- **Files:** `src-tauri/src/tray/mod.rs` (66 code lines at d73532c, tokei); four icon images beside `src-tauri/icons/tray.png`;
  `scripts/loc_budget.py` (a new tray row); an ADR-028 amendment for the row; a Rust test for the state → look function.
- **Seams:** a pure function from the session state (off, listening, decoding, following, holding, stopped) to one of four looks,
  with a scripted clock for the once-a-second limit. The native tray has no e2e mock today, so the booth checklist covers the drawn
  icon. Breaks: the singing look while holding or stopped; more than one change a second; a look that differs only by colour.
- **Budget:** `tray/` counts in "everything else" (904 / 904, 0 left), so the icon cannot fit there. Proposed under FA-54 and the
  founder's "take the lines needed": a new row for `src-tauri/src/tray/`, capped at 66 + 120 = 186 (today's lines plus 3 × an estimate
  of 40), and "everything else" falls by exactly the 66 lines that move, to 838. No cap goes up; Phase A confirms the row with the
  founder.
- **Done when:** each look shows in the state 03 S-10 names; the tooltip names the state; a hold or stop never shows the singing look;
  the icon reads at 100 % and 200 % Windows scaling on the booth (booth checklist line); Ship Audit rows 9, 11, 24.

### Milestone 3 · Latency toward 1 s

Starts after T-01 and T-02. T-02's result may reorder T-13 … T-16.

#### T-13 · Each move carries its lag

- **Traces:** US-20, US-62 · E-02 (dispatch line gains `lag_ms`; schema stays v1, additive) · `voxxa-eval`.
- **Files:** `src-tauri/src/session/`; `src-tauri/src/dispatch.rs`; `src-tauri/src/cli/voxxa-eval/`; `src-tauri/tests/session_log.rs`.
- **Seams:** the session log reader in `voxxa-eval`. Breaks: a refused move carries a lag; lag measured from the decision, not the heard
  words.
- **Budget:** session 329 / 570; wiring (whatever T-03 and T-04 left).
- **Done when:** replay determinism holds on action lines; `eval_numbers_only` stays green.

#### T-14 · The recogniser on the GPU, with a CPU fallback

- **Traces:** US-21, US-83 · S-08, S-01 (startup line) · E-08 · API-22 … API-24 · 02 D1 · FD-11.
- **Files:** `src-tauri/Cargo.toml` (whisper-rs `vulkan`); `src-tauri/src/transcription/`; `.github/workflows/build.yml`;
  `src-tauri/tests/recognizer.rs`; ADR-021 amendment 3.
- **Seams:** model load with a fake missing loader and a fake out-of-memory. Breaks: a missing `vulkan-1.dll` aborts instead of falling
  back to CPU Tiny; an OOM leaves no usable recogniser.
- **Budget:** recognizer 657 / 825.
- **Done when:** V24-01 … V24-05 pass on the booth (delay-load, clean OOM, first-run warm-up line, backend on the start line, FreeShow
  stutter check); every release build sets the V0 flags first (ticket 2026-12-05 03:45).

#### T-15 · Pass time visible while Songs runs

- **Traces:** US-23 · S-01, S-04 · API-06.
- **Files:** `src-tauri/src/commands/mod.rs` (`StatusInfo`, `:25-48`); `src/run/`.
- **Seams:** `get_status` through the command. Break: the live p95 differs from the stop line's p95 for the same passes.
- **Budget:** wiring; Run 253 / 350.

#### T-16 · A slow FreeShow does not cost heard words

- **Traces:** US-26 · F-05 · E-11.
- **Files:** `src-tauri/src/commands/mod.rs` (`:286-295`); `src-tauri/src/listen.rs`.
- **Seams:** the listening loop with a presenter stub that sleeps 3 s. Break: a slow move delays the next decode.
- **Budget:** wiring. If it does not fit, the lane proposes a row through an ADR and stops.

### Milestone 4 · FreeShow is the one source; a restart resumes

#### T-17 · Take the order from FreeShow's project

- **Traces:** US-30, US-31, US-32 · F-02, F-08 · S-01 (loader) · E-01 (adds project id and each show's `timestamps.modified`) · API-01,
  API-02 · 02 D2 · ADR-038 amendment 2.
- **Files:** `src-tauri/src/setsource/`; the FreeShow driver; `src-tauri/tests/setsource.rs`.
- **Seams:** `setsource` against a stub presenter with recorded FreeShow 1.6.7 reply shapes. Breaks: a media item becomes a set song; a
  song missing in FreeShow becomes a target.
- **Budget:** set source 463 / 660.
- **Done when:** US-31 and US-32 verified by tests (V17a and V22 shipped most of them); the set file write is atomic (04 F-08).

#### T-18 · Start picks up from FreeShow's slide

- **Traces:** US-43, US-42 (verify) · F-05, F-07 · S-04 (Resume card) · E-11 · API-17 · ADR-036 · FD-17.
- **Files:** `src-tauri/src/position/` (row cap 900); `src-tauri/src/commands/mod.rs` (arming); `src-tauri/tests/conductor_scripted.rs`.
- **Seams:** the `Conductor` public API with a FreeShow `current_state()` stub. Breaks: a show not in the set places the follower; a
  re-anchor moves FreeShow.
- **Done when:** when FreeShow comes back mid-service, voxxa holds until the Resume card is answered (FD-17).

#### T-19 · Ask about a change during the service

- **Traces:** US-34 · F-08 · S-04 (suggestion card) · E-01.
- **Files:** `src-tauri/src/setsource/`; `src/run/`.
- **Seams:** `setsource`'s change check against the stub. Break: a change mid-song re-slices under the singer.

#### T-20 · Resume after a restart; HOLD and STOP survive it

- **Traces:** US-44, US-41 (verify) · F-07 · S-01, S-03 (status sentence), S-04 · E-02 (v2 `resumes`), E-17 · FD-12, FD-13.
- **Files:** `src-tauri/src/session/`; `src-tauri/src/readiness/` (only by removing lines first); `src/simple/`, `src/main.js`.
- **Seams:** session start with an abandoned log on disk; launch with E-17 present. Breaks: the old log is rewritten; the position comes
  from the old log, not FreeShow; a held service reopens following.

#### T-21 · One record per service day

- **Traces:** US-45 · E-16 · 02 D5 (ADR-013 amendment 3) · FD-13.
- **Files:** `src-tauri/src/session/`; a read-only "Past services" list.
- **Seams:** the session module's stop path. Break: writing the day record changes or deletes a session file.

#### T-22 · Saved choices survive an update

- **Traces:** US-46 · E-03 … E-06, E-18 (`voxxa.storageVersion`) · S-09 · Ship Audit row 8.
- **Files:** `src/main.js` (`readJsonStorage`, `:1440-1456`).
- **Seams:** a Node test over a storage stub. Break: a broken value reads as "never set" and reopens the guide.

#### T-23 · Retire the Planning Center panel

- **Traces:** US-33, US-40 · F-12 · S-01 (loader) · E-04 · API-28 … API-31 · 02 D2 · FD-18.
- **Runs:** one rc after T-17 passes a shadow Sunday (01 Q4).
- **Files:** `src-tauri/src/planning_center/` (280 lines); `src-tauri/src/commands/mod.rs` (`:940-979`); `index.html` (`:67-94`);
  `src/main.js` (`:129-268`). Lines go down in importers, wiring and GUI.
- **Done when:** `voxxa.pcoForm` is deleted on first launch; file import still works.

### Milestone 5 · Install and booth ops

#### T-24 · The names Windows shows

- **Traces:** US-82 · F-11 · E-15 · 02 D3 (ADR-039) · 05 "Renaming the executable" · FD-20, FD-21.
- **Files:** `src-tauri/tauri.conf.json` (`productName`, `:3`; titles `:21`, `:31`); `src-tauri/Cargo.toml`
  (`[package.metadata.tauri-winres]` for OriginalFilename and InternalName); the NSIS pre-install hook (`bundle.windows.nsis.installerHooks`);
  `scripts/release/updater_manifest.py` and `test_release_scripts.py`; `tmp\rc_install_verified.py:4`; `src-tauri/tests/packaging.rs`.
- **Seams:** `tests/packaging.rs` reading `tauri.conf.json`; the release-script tests. Breaks: `identifier` changed (every saved choice
  lost); the asset names and `latest.json` disagree.
- **Done when:** the booth read of the installed version resource, shortcuts and Apps entry runs with the founder present (05: the
  permission layer refused it to an agent); 05's seven upgrade checks pass on the booth.

#### T-25 · Roll back to the previous rc in 5 minutes

- **Traces:** US-81, US-80 · F-11 · E-15 · FD-19.
- **Steps:** prove on a copy that the uninstaller leaves `%APPDATA%\voxxa` and the WebView profile alone (02: unverified); try a lower
  version under `/S`; keep the last two installers in `%LOCALAPPDATA%\voxxa-rc\`.
- **Done when:** a timed rollback ≤ 5 min with saved choices intact; Ship Audit row 8.

#### T-26 · Make the first silent install take

- **Traces:** US-80 · F-11 · E-15 · W6-12 (tickets 2026-12-04 02:18).
- **Steps:** find the cause in Tauri's NSIS template (uninstall-previous order or `SetOverwrite`).
- **Done when:** 3 of 3 first `/S` runs replace the binary, read by the PE stamp.

#### T-27 · A quiet updater and a short, visible startup

- **Traces:** US-83, US-84 · S-01, S-08 · API-36.
- **Files:** `src-tauri/src/updater/` (row cap 150); `src-tauri/src/listen.rs` (`:143`, the WARN on a normal stop, tickets 2026-12-03).
- **Done when:** no line above INFO at start while releases are drafts; ready to start within 20 s of launch on the GPU build.

### Milestone 6 · Prep, evidence, later latency

#### T-28 · One weekly checklist, and the rotation show in the check

- **Traces:** US-50, US-51 (verify: code 8 shipped in V17a), US-52 · F-09 · E-12 … E-14 · FD-22 (Song origin).
- **Files:** `kit/` checklist; the Songs row's rotation check.

#### T-29 · A report after each Sunday

- **Traces:** US-61, US-63 · E-02 · `voxxa-eval --service-report` (row cap 720).

#### T-30 · Fire on the next line's first sound

- **Traces:** US-24 · ADR-030 · onset row (cap 750) · FD-10. Default off; turns on only with eval numbers from shadow Sundays.

#### T-31 · Halve the hop to 500 ms

- **Traces:** US-25 · recognizer row. Default off; needs T-14's pass times.

## Testing the plan

Tests run at public seams, test-first (supermatt `tdd`): each names its break, goes red for that break, then green.

| Level | What gets it | How it runs |
|---|---|---|
| Unit (Rust) | the start rule, `Sent` across a reconnect, the conductor's clocks, the input chain's silence test, `setsource` against recorded shapes, the tray's state → look function | `cargo test --features cli` |
| Simulation (Rust and e2e, T-04, FD-07) | the start gate: every way in × every check state × every race, each cell with its expected outcome (zero or one session, never past Not ready or a stale Ready) | `cargo test --features cli` for the gate and the races; `npm run test:gui:e2e` for the GUI ways |
| Unit (Node) | the verdict function, the run logic, tokens | `npm run test:gui` |
| Integration (Rust) | the HTTP router, the command layer with a fake presenter, the listening loop with a presenter that stops answering (US-76), the session log, replay determinism | `cargo test --features cli` (`src-tauri/tests/*.rs`) |
| End to end (GUI) | the launch page, every way in, Space, the working mark, fit at 420 × 600 | `npm run test:gui:e2e` over the GUI mock |
| Booth (founder) | install, rollback, window close, GPU warm-up, Voice Clarity off | checklist lines in each PR |
| Sunday evidence | Correct and On time per move against tapped truth | `voxxa-eval`, after each shadow or live Sunday |

**Fixtures** are public recordings only (`src-tauri/tests/fixtures/voxxad/`); the media guard fails a PR that adds anything else.

**Shipped stories that still need a proof:** US-40 (T-23), US-41 (T-20), US-42 (T-18), US-51 (T-28), US-72 (the first live Sunday on
rc.11 runs on the watchdog defaults; after one green Sunday the founder removes the booth override, FA-126).

## Tracing every story to a task

| Story | Task | Story | Task | Story | Task |
|---|---|---|---|---|---|
| US-10, US-11 | T-07 | US-30 … US-32 | T-17 | US-60 | T-01 |
| US-12 | T-05 | US-33 | T-23 | US-61 | T-01, T-29 |
| US-13 | T-04, T-08 | US-34 | T-19 | US-62 | T-13 |
| US-14 | T-04, T-05, T-08 | US-40 | T-23 | US-63 | T-29 |
| US-15 | T-10 | US-41 | T-20 | US-64 | not tasked (Could) |
| US-16 | T-11 | US-42, US-43 | T-18 | US-70 | T-03, T-04 |
| US-17 | T-09 | US-44 | T-20 | US-71 | T-03, T-09 |
| US-18 | T-32 | US-45 | T-21 | US-72 | verify, rc.11 Sunday |
| US-20 | T-13 | US-46 | T-22 | US-73 | T-06 |
| US-21 | T-14 | US-50 … US-52 | T-28 | US-74 | T-12 |
| US-22 | T-02 | US-53 | not tasked (Could) | US-75 | T-09 |
| US-23 | T-15 | US-54 | booth setting (FD-22) | US-76 | T-03 |
| US-24 | T-30 | | | US-80 | T-25, T-26 |
| US-25 | T-31 | | | US-81 | T-25 |
| US-26 | T-16 | | | US-82 | T-24 |
| | | | | US-83 | T-10, T-14, T-27 |
| | | | | US-84 | T-27 |

## Recording drift

When a build departs from 01 … 06, the lane edits the doc in the same PR and adds one row here. The review transaction checks that
every departure has a row (Ship Audit row 16).

Rows dated 2026-12-05 record the founder's answers to FD-01 … FD-08 (06:17 UTC), folded in before any build. Their "Built" column
reads "doc only". The integrator's first-round edits to 01 … 05 are in `00-README.md`'s change log.

| Date | Task | Doc and section | Planned | Built | Why |
|---|---|---|---|---|---|
| 2026-12-05 | all | 00 … 07, header | "Draft for the founder's approval" | doc only: "Approved by the founder 2026-12-05 06:17 UTC (FD-01)" | FD-01 "approved" |
| 2026-12-05 | T-03 | 01 US-76 (new); 02 logging; 03 S-01, S-03, S-04, S-05, S-09; 04 F-05; 05 E-02, API-14; 06 T-03, M1 | a reconnect keeps HOLD and STOP | doc only: plus a lost FreeShow said within 2 s on screen and the stage strip, and logged as `presenter_lost` / `presenter_back` | FD-02 "yes with notification that connection was lost" |
| 2026-12-05 | T-04 | 01 US-14; 03 D6, S-09, seams; 04 F-03, map, states; 05 API-47; 06 T-04, M1 | HTTP gets 409 unless a fresh Ready | doc only: HTTP runs the check and starts on Ready; reply codes left to Phase A | FD-03 "that and tell voxxa to start listening" (orchestrator's reading) |
| 2026-12-05 | T-05 | 01 US-12; 03 S-01 keys; 04 keys; 06 T-05 | Space does nothing while Off, HOLD while following | doc only: unchanged, with the reading marked and the fallback named | FD-04 "space bar should do nothing" (orchestrator's reading) |
| 2026-12-05 | T-32 (new) | 01 US-18 (new); 03 S-10, seams; 04 rule 5; 05 HTTP note; 06 M2, T-32, trace | the tray keeps "Start Songs" | doc only: plus a tray icon in four looks, a new task with its own proposed row | FD-05 "the tray icon can be initiate to show the status of listening, processing or singing" (orchestrator's reading) |
| 2026-12-05 | T-04, T-08 | 01 Q2; 03 Q-03-1 | the blocking list as recommended | doc only: unchanged, marked answered | FD-06 "yes that all sounds right" |
| 2026-12-05 | T-04 | 06 T-04, M1, test plan | a gate row capped at 180 | doc only: the row confirmed, plus the critical simulation of every way in, check state and race | FD-07 "Yes please give it its own ... also take into critical simulation" (orchestrator's reading) |
| 2026-12-05 | all | 00-orchestration cargo and install rules; 01 constraints; 06 sequencing | closed hours set by FD-08 | doc only: open at all hours; no cargo during a live service, pending the founder | FD-08 "always open until this is done" |

## Open questions

The three questions 06 raised were answered on 2026-12-05 06:17 UTC (07 holds the founder's words):

- **FD-01:** "approved". The pack and Milestone 1's choice of risk stand.
- **FD-07:** the start gate gets its own row, capped at 180, and T-04 runs the critical simulation.
- **FD-08:** the booth PC is open at all hours until the plan is done.

Two items wait on the founder:

- **No cargo during a live service:** the orchestrator raised it as the one exception to FD-08. Lanes treat it as in force until he
  answers.
- **The tray row for T-32:** a new row capped at 186, with "everything else" falling to 838; T-32's Phase A confirms it.
