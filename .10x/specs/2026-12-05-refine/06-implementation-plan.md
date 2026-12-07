# 06 · Implementation plan: the order of work, one lane per task

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the founder 2026-12-05 20:35 UTC ("Yes to all", `07-founder-decisions.md`).

**Status:** Approved (the Pre-Code Gate passed). **Approved:** 2026-12-05 06:17 UTC by the founder (FD-01); amendment 1
approved 2026-12-05 20:35 UTC.
**Written:** 2026-12-05 (UTC) by the integrator (Opus), read-only on `C:\dev\voxxa-newton` at `main` d73532c (rc.10).
**Cites:** `01-prd.md` (US-10 … US-84), `02-trd.md` (quality attributes, doors D1 … D7, seams), `03-uiux-and-handoff.md` (S-01 … S-11,
D1 … D6), `04-app-flow.md` (F-01 … F-14), `05-backend.md` (E-01 … E-18, API-01 … API-49), `07-founder-decisions.md` (FD-01 … FD-49).
This doc owns the T-xx tasks and the milestones. `00-orchestration.md` says how each task runs as a lane.

## Reading this plan

Each task is one lane: one Phase A spec, one founder approval, one Phase B build, one review transaction, one merge. A fresh lane can run
a task from its block below plus the docs it cites. Read in order:

1. [Choosing Milestone 1](#choosing-milestone-1): which risk to a real Sunday goes first, and why.
2. [Sequencing on one PC](#sequencing-on-one-pc): the rules the calendar follows.
3. [Listing the milestones](#listing-the-milestones): goal, risk retired, exit criteria, what slips.
4. [Defining done for every task](#defining-done-for-every-task): the checks every lane runs.
5. [Running the tasks](#running-the-tasks): T-01 … T-37.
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

**Amendment 1 (FD-26 … FD-45).** Milestone 1 keeps its risk and gains the flags: STOP, a hand move and a lost connection all put
voxxa in **Manual**, and a top-right flag says so (FD-27, FD-33, FD-42). Its order is T-33 → T-03 → T-06 → T-04 → T-05 (set by the
orchestrator, 2026-12-05). T-33 builds the flag that T-03, T-06 and T-04 raise. T-06 builds Manual, which T-04's start rule and
T-05's Start Listening start from, so T-06 no longer moves out of Milestone 1 if it must shrink. No rc ships until all five are
in. T-33 is wholly in Milestone 1: the event (API-37), the causes that raise it, and the flag component on every page of the main
window (PR #226). In Milestone 2, T-07 places the flags on the new main interface. The founder
approved starting Milestone 1 on 2026-12-05 at 20:35 UTC ("Yes to all"), so **Milestone 1's Phase B starts with T-33.**

Speed comes next (FD-37: "Focus on make the transitions as fast as possible"). Milestone 3 runs T-13 → T-34 → T-14 → T-16 → T-30
→ T-15. T-30, the onset trigger, moves from Milestone 6 into Milestone 3 (FD-49, approved 20:35 UTC), because the 1 s goal needs
it; it ships off by default until shadow-Sunday data supports it. The page work (Milestone 2: T-07, T-35, T-36, T-32, with
T-08 … T-12) follows Milestone 3. Phase A for the page work can still run while Milestones 1 and 3 build, because Phase A needs no
cargo.

The task specs are final at these commits: `t03/hold-through-reconnect` (T-03, d087110; amended through 6b92a08, built
and reviewed on the branch, 2026-12-07), `t06/no-speech-no-blank` (T-06,
84b95ee; amended through e88549e, built on the branch over T-03's build, 2026-12-07), `t04/start-gate` (T-04, 279e7aa), `t05/ways-in-through-check` (T-05, cb31b5a), `v23/rich-page-first` (T-07, T-33,
T-35, T-36; caf3000) and `refine/t34-one-song` (T-34, 9acc8b0). A spec there settles every "per T-xx spec" in this pack.

The wiring row (cap 1,438) in Milestone 1's merge order, as the lanes reconciled it (Amendment 2 close-out, the four specs'
shared table): main 1,428 → T-03 1,433 (measured) → T-06 1,437 (measured) → T-04 1,433 → T-05 1,432. T-33 adds no wiring line. The row never passes the cap. Where a lane spec and this pack give an item different ids, the pack's id stands; 05 § Mapping
the lane specs' ids lists each one.

## Sequencing on one PC

The booth PC (4 cores, 16 GB, GTX 960 2 GB) is also the build machine (TELOS C0). The calendar follows these rules:

- **One cargo user at a time.** A Phase B build and a review transaction each hold the shared target `C:\dev\v13a-pony-target` with
  `-j 2`. A GPU build uses `C:\dev\vulkan-target` (cold build 14 min 39 s, V24) and still counts as the one cargo user.
- **The booth PC is open for builds and tests at all hours until this plan is done** (FD-08, founder 2026-12-05 06:17: "always open
  until this is done"). One rule, with no exception: no cargo command while a live service runs, because FreeShow and voxxa share
  the 4 cores. The founder approved it on 2026-12-05 at 20:35 UTC, with the summary that said "The builds run one at a time on the
  booth PC. None run during a service." For Sunday 2026-12-06 that means no cargo from 06:00 to 13:00 America/Chicago.
- **Phase A needs no cargo.** Specs are reading and writing, so the next task's Phase A runs while the current task builds.
- **Shadow Sunday 2026-12-06 changes no software** (founder, 2026-12-04: "don't modify the software for this in any way"). Nothing in this
  plan reaches the booth before Monday 2026-12-07. rc.10 is the baseline.
- **Latency work starts after the first shadow data** (founder decision 6, 2026-12-04 21:31; T-02 reads it). Milestone 3 waits on T-01
  and T-02.
- **Speed before the page work** (FD-37). Milestone 3 runs after Milestone 1 and before Milestone 2.
- **The founder decides every test and deploy date** (FA-81 … FA-98). Dates below are earliest starts, not commitments.

```mermaid
flowchart LR
    M0["M0 · Shadow Sunday and lag evidence<br/>T-01, T-02 · no software change"] --> M1["M1 · Nothing moves a stopped slide;<br/>one way in · T-33, T-03, T-06, T-04, T-05 · rc.11"]
    M1 --> M3["M3 · Latency toward 1 s, the set as one song<br/>T-13, T-34, T-14, T-16, T-30, T-15 · rc.12"]
    M0 --> M3
    M3 --> M2["M2 · The main interface, Advanced mode, Set-up<br/>T-07 … T-12, T-32, T-35, T-36 · rc.13"]
    M2 --> M4["M4 · FreeShow is the one source; restart resumes<br/>T-17 … T-23, ticket T-37"]
    M2 --> M5["M5 · Install and booth ops<br/>T-24 … T-27"]
    M4 --> M6["M6 · Prep, evidence, later latency<br/>T-28, T-29, T-31"]
```

Milestone 5 touches no Sunday path, so its tasks fill gaps between other lanes once their decisions are in.

## Listing the milestones

| Milestone | Goal | Stories | Risk retired | Exit criteria (measurable) | If it slips |
|---|---|---|---|---|---|
| **M0** · Shadow Sunday and lag evidence (2026-12-05 … 12-08) | Collect the first observed Sunday and explain rc.10's lag, with no software change | US-60, US-61, US-22 | Latency work aimed at a guess | Shadow log, observer record and tapped truth on disk; one numbers-only report; each of the three lag hypotheses marked confirmed or ruled out with numbers | M3 waits; M1 and M2 do not |
| **M1** · Nothing moves a stopped slide; one way in (rc.11, once all five tasks are in) | Top-right flags; STOP, a hand move and a lost connection put voxxa in Manual, and Manual and the watchdog hold survive every reconnect; a lost FreeShow raises a flag at once; every start passes one rule; HOLD goes and Space does nothing; no blank before speech | US-12, US-14, US-19, US-70, US-71, US-73, US-76, US-77, US-78 | A wrong move after STOP or a hand move; following past a failed check | Tests prove each break of T-33, T-03, T-06, T-04 and T-05 red then green; e2e counts 0 `start_listening` calls from Start Listening, the tray, Space and the Stream Deck until the check reads Ready; an HTTP start runs the check and starts only on Ready, never on Not ready or a stale Ready; T-04's simulation of every way in against every check state and race passes (FD-07); a lost FreeShow raises the flag within 2 s, puts voxxa in Manual and logs one `presenter_lost` line (FD-02, FD-42); rc.11 passes the PE-stamp check; the first Sunday on rc.11 logs 0 `dispatch` lines with `result: sent` while voxxa is in Manual | M3 and M2 wait |
| **M2** · Simple opens first with a two-answer check (rc.13) | The main interface as the founder described it opens first (FD-39); "Advanced mode" adds the hotkeys and a command console (FD-41); "Set-up" checks the detected app and input (FD-40); T-07 places T-33's flags (built in M1) on the new main interface; the check says Ready or Not ready inline; waits show the working mark; the tray icon shows the live state | US-10, US-11, US-13, US-15, US-16, US-17, US-18, US-19, US-47, US-74, US-75 | The operator cannot navigate or read the verdict | All 03 seam rows green; every S-01, S-02, S-03, S-06 state in 03's tables built; the window-close behaviour tested on the booth (04); a cold-user run of "start listening" passes without help | The booth keeps today's one-column page first |
| **M3** · Latency toward 1 s (rc.12) | Every move's lag in the log; the GPU recogniser on the booth with a CPU fallback; the whole set matched as one song (T-34) | US-20, US-21, US-23, US-24, US-26, US-27, US-83 | The 1 s goal stuck at ~4 s on CPU Tiny | Median heard-to-confirmed lag ≤ 2.0 s and p90 ≤ 2.5 s on one live Sunday (V24 estimate 1.9 s; the PRD's 1.0 s median needs the onset trigger, T-30, which ships off by default); V24-01 … V24-05 pass; a missing `vulkan-1.dll` falls back to CPU Tiny; T-34's replay checks pass (per T-34 spec); T-30 is behind a default-off switch with eval numbers (FD-49) | G2 stays below its 1 s bar for longer (FD-37; FD-10 settled by FD-37, confirmed 20:35 UTC); the reports keep a 1.5 s column; M2 waits (FD-37) |
| **M4** · FreeShow is the one source; a restart resumes | The order and the slides come from FreeShow; Start and a restart pick up from FreeShow's slide | US-30 … US-34, US-40 … US-46 | A stale order; a restart that jumps | A FreeShow project with a media item builds a set without it; a restart mid-song opens on FreeShow's live slide with 0 moves before Start Listening (the Resume card per T-20 spec) | The tech lead keeps the Planning Center panel |
| **M5** · Install and booth ops | The names Windows shows read as decided; rollback in ≤ 5 min; the first silent install takes | US-80, US-81, US-82, US-83, US-84 | A bad rc stuck on the booth | Rollback timed ≤ 5 min with saved choices intact; the first `/S` run replaces the binary 3 times out of 3 | Each install keeps the 3-run retry |
| **M6** · Prep, evidence, later latency | One weekly checklist; a report per Sunday; HOP 500 if shadow data supports it (the onset trigger moved to M3, FD-49) | US-25, US-50 … US-52, US-55, US-63 | Manual prep drift; no comparison across Sundays | The checklist run twice by the founder; 4 Sunday reports comparable; HOP behind a default-off switch with eval numbers | G3's gate takes longer to read |

## Defining done for every task

Every code task (T-03 … T-36 except the booth tasks) is done when all of these hold. A task block lists only what it adds.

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
11. **User docs ship with the change** (FD-45): a task that changes Call for help, Set-up or Advanced mode updates the user-facing
    docs in the same release, so they never describe something not yet installed.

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

Run in this order: T-33 → T-03 → T-06 → T-04 → T-05 (see [Choosing Milestone 1](#choosing-milestone-1)). No rc ships until all
five are in. Final specs: `t03/hold-through-reconnect` (d087110, amended through 6b92a08), `t06/no-speech-no-blank` (84b95ee, amended through e88549e), `t04/start-gate`
(279e7aa), `t05/ways-in-through-check` (cb31b5a); T-33's spec is on `v23/rich-page-first` (caf3000). Wiring in merge order: 1,428 →
T-03 1,433 (measured) → T-06 1,437 (measured) → T-04 1,433 → T-05 1,432 (cap 1,438; the four specs' shared table).

#### T-33 · Flags at the top right

- **Traces:** US-19, US-76, US-77 · F-04, F-05, F-13 · S-11, S-01, S-03 · E-02 · API-37 · FD-26, FD-29, FD-42, FD-44.
- **Source of truth:** the T-33 lane's spec (`v23-build`, branch `v23/rich-page-first`, caf3000). It owns the flag kinds,
  the copy, how flags stack, close, time out and dedupe, and the event: `voxxa://flag` with the payload
  `{kind, cause?, text, detail?, action?}` (05 API-37). The UI lane proposed API-48 for the event; 05 assigns API-37, because API-48
  is `POST /api/v1/listen/stop`.
- **Flags named so far** (03 S-11): lost connection to the presentation app, with the cause and what to do (FD-26, FD-42); the app is
  back; audio input source changed (FD-29); Manual (FD-27, FD-44); the mic is lost.
- **Wholly in Milestone 1:** the event, the causes that raise it, and the S-11 component on every page of the main window ship
  together in rc.11, so the flags T-03, T-06 and T-04 raise reach the operator (the approved summary: "Safety (M1), released as
  rc.11: 1. Flags"). PR #226 (`t33/flags`) carries both halves. In Milestone 2, T-07 places the flags on the new main interface.
- **Files, seams, budget:** per T-33 spec.
- **Done when:** each flag in 03 S-11 shows for its cause; a flag never covers the current slide card or ◀ Start Listening ▶ and never
  takes the keys (F13, F14 and F20 keep working); text, not colour alone, carries the meaning; every state in 03 S-11's table is built.

#### T-03 · Keep Manual through a FreeShow reconnect; flag a lost connection

- **Traces:** US-70, US-71, US-76 · F-04, F-05 · S-01, S-03, S-04, S-05 (the strip), S-09 (Settings connect), S-06 (Set-up connect),
  S-11 (the flag) · E-02 (`presenter_lost`, `presenter_back`), E-11 · API-14, API-37 · FD-02 (answered: "yes with notification that
  connection was lost"), FD-27, FD-33, FD-42.
- **Spec:** `t03/hold-through-reconnect`, final at d087110, amended through 6b92a08 (Amendment 2, rounds 1 to 6 and the
  close-out, with the founder's decisions on G-0017 items 1, 2 and 6); built and reviewed on the same branch, 2026-12-07 (the
  spec's § Phase B record). Its probe asks FreeShow every 1 s with a 750 ms timeout, and T-06 uses the same probe to catch a
  move made in FreeShow.
- **Files:** `src-tauri/src/commands/mod.rs` (`connect_presenter`, `:807-833`); `src-tauri/src/dispatch.rs` (`Sent`, `:14-39`);
  the session log writer (`src-tauri/src/session/`); `src/main.js` (`:1338-1356`, show the refusal; `:909`, today's `presenter-error`
  toast); `src/simple/simple.js` (`:124`); the stage strip (`src/stage*`); `src-tauri/tests/dispatch.rs`, `tests/gui/e2e.mjs`.
- **Seams (confirm in Phase A):** `connect_presenter` through the command with a fake presenter; `Sent`'s public methods; the
  listening loop with a presenter stub that stops answering; e2e over the GUI mock for the flag. Breaks: a reconnect clears Manual
  (`stopped`) or the watchdog hold; a reconnect while listening is accepted; a lost FreeShow raises no flag for more than 2 s or leaves
  voxxa out of Manual; no `presenter_lost` line is written; a move is sent while FreeShow is lost; voxxa starts again by itself when
  FreeShow answers.
- **Budget:** measured after the review (2026-12-07; T-03 spec § Phase B record): wiring 1,428 → 1,433 / 1,438 (`commands/`
  and `dispatch.rs` are both in it); position 0 → 188 / 900 (the probe and the `impl Sent` block, ADR-036 amendment 1);
  presenters 1,609 → 1,679 / 1,942, of which `freeshow.rs` 324 → 334 / 400; session 329 → 339 / 570; GUI 2,803 → 2,804 / 3,000;
  Simple 468 / 600 and flags 168 / 200, unchanged; everything else 903 → 904 / 904. No cap raised.
- **Done when:** a reconnect while voxxa follows is refused with "Stop following first, then connect." before anything
  connects; a reconnect in Manual or Off keeps STOP and the automatic holds and resets only the sent position, in the shared
  order (`ARMING` first, the refusal before the connect, the reset after the swap); S-09's error state shows the refusal as it
  is; while Songs runs, a lost presentation app puts voxxa in Manual within 2 s when it refuses or rejects the ask, and within
  2.5 s when it stops answering with no voxxa send in flight, since a timeout is a loss only twice in a row (`frozen` on this
  PC, `unreachable` on another computer); one timeout followed by an answer puts nothing in Manual and raises no flag; a first
  timeout sets the short automatic hold, so no conductor move goes out until the probe's next clean ask decides, and an answer
  or the probe's exit lifts it; the hold changes neither `following()` nor `get_status`; the `presenter_lost` flag, built by
  `flags::presenter_lost` with a cause the probe can tell (`closed`, `frozen`, `password`, `moved` or `unreachable`; a FreeShow
  closed and reopened reads `closed` until it answers), and its session line with the cause's `reason_code` go out at the
  moment the probe decides, before STOP, and STOP lands when any voxxa send in flight returns, never cancelling it; when the
  app answers, the `presenter_back` flag (built by `flags::presenter_back`, action "Start Listening") goes out first, then its
  session line, then the hold's lift, and voxxa stays in Manual; the stage strip shows Manual; the session log gets one
  `presenter_lost` line per loss plus one per change of cause, and one `presenter_back` line (US-76); a session start clears
  `presenter_lost` before the new session's probe can raise it again; T-03's code holds no flag words; voxxa never reconnects
  or resumes by itself (FD-42; T-37 owns automatic recovery); after T-06, a listening-loop send that times out counts as one
  timeout and sets the short hold, and a refused send marks nothing; Ship Audit rows 3, 7, 9, 11.

#### T-04 · One start rule for every way in

- **Traces:** US-14, US-13 (the blocking list), US-70, US-78 · F-03, F-04, F-13 · S-02, S-10, S-11 · E-11 · API-04, API-07, API-37,
  API-47 · FD-03, FD-06, FD-07 (answered 2026-12-05 06:17 UTC), FD-29, FD-30, FD-31, FD-43 (FD-31 and FD-43 confirm the FD-03
  reading).
- **Spec:** `t04/start-gate`, final at 279e7aa.
- **Files:** a new `src-tauri/src/gate/` module and its `scripts/loc_budget.py` row (FD-07); `src-tauri/src/commands/mod.rs`
  (`start_listening_with_state`, `:238-276`); `src-tauri/src/http_api/mod.rs` (`:86`, `:245`; the routes `:83`, `:84`, `:85`, `:87`
  go); `src-tauri/tests/http_api.rs`,
  `src-tauri/tests/readiness.rs`; ADR-034 amendment for § 4. Keep one blocking list: Phase A picks where it lives, and the gate module
  is the recommendation, so the window and HTTP cannot disagree; API-07's reply then carries "start allowed" for T-08 to read.
- **Seams:** a pure `gate` function (last verdict, its time, changes since: load, Refresh, reconnect) and the router test for
  `POST /api/v1/listen/start`. Breaks: HTTP starts past Not ready; a Ready older than 60 s starts; a load, Refresh or reconnect after the
  Ready still starts; Start Listening in Manual accepts a Not ready; an HTTP start with no fresh Ready starts without running the check;
  an input change in Set-up leaves Ready standing.
- **The critical simulation (FD-07: "also take into critical simulation").** The gate is safety-critical, so T-04 proves it with a
  table-driven simulation that runs every way in against every check state and every race, and asserts that exactly zero or one
  session starts and that none starts past a Not ready or a stale Ready:
  - **Ways in:** Start Listening on S-01 and in Advanced mode (S-03), Start Listening in Manual, the tray's start item, Space (it must
    start nothing), the Stream Deck's start listening button (`POST /api/v1/listen/start`, FD-30, FD-43), and HTTP from any other
    caller.
  - **Check states:** none yet; running; Ready under 60 s; Ready over 60 s; Ready then a load, a Refresh, a reconnect, or an app or
    input change in Set-up (FD-29, FD-40); Not ready on each blocking row; the check failed or timed out at 10 s.
  - **Races:** a double press; HTTP and the window together; a reconnect, a Refresh or a load while the check runs; Off or STOP while
    the check runs; a second HTTP start while the first one's check runs.
  The pure `gate` function takes the full cross product in a Rust test; the races run as Rust tests with threads against the `ARMING`
  lock and a stub presenter; the GUI ways run as e2e over the GUI mock. Every cell names the outcome it expects, so a mutation of the
  gate turns at least one cell red.
- **Budget:** new gate row, estimate 60, cap 180 (FA-54 "× 3", FD-07); wiring 1,435 → 1,423 (−12); readiness 1,300 / 1,300
  (no line added there).
- **The HTTP routes (settled 2026-12-05):** T-04 removes `/pause`, `/resume`, `/panic` and `/listen/stop` (API-44 … API-46,
  API-48); each answers 404 and changes no state. `GET /api/v1/state` (API-40) stays read-only for Companion's button feedback. The
  four Stream Deck actions are next, previous, blank and start listening (FD-30).
- **The re-arm in Manual (T-04 spec § 3.7):** Start Listening in Manual runs the same check and, on Ready, re-arms in place with no
  second mic capture and no new session log. It relies on Manual keeping the mic, the aligner and the session log running (T-06,
  settled 2026-12-05) to hand back within 1 s; booth line 8 times it.
- **Done when:** the window, the tray and HTTP all use the one rule; an HTTP start with no fresh Ready runs the check in the window and
  starts on Ready, and on Not ready starts nothing and replies with the blocking row's sentence (FD-03); the reply codes are T-04
  spec § 3.6's (204 started, 202 check running, 409 refused, 503 the check did not begin; 05 API-47); each removed route answers 404
  and changes no state; an input change raises the flag "Audio input source changed" (API-37) and voids
  Ready (FD-29); every cell of the critical simulation passes; Ship Audit rows 3 (double press and
  HTTP plus GUI together start one session), 7, 15, 20.

#### T-05 · Send the window's ways in through the check; HOLD goes; Space does nothing

- **Traces:** US-12, US-14, US-71 · F-03, F-04 · S-01 (today's `#app`), S-03, S-04, S-10 · API-04, API-07, API-09 ·
  FD-04, FD-05, FD-30, FD-32, FD-33, FD-43, FD-44. HOLD goes from every surface (FD-33): the button, F15 and Space here; the HTTP
  routes in T-04. The tray icon is T-32.
- **Spec:** `t05/ways-in-through-check`, final at cb31b5a.
- **The HOLD machine (settled 2026-12-05):** T-05 deletes the operator-HOLD machine, which no surface reaches once HOLD goes, in its
  own commit with an ADR-034 amendment (T-05 spec § 3.4, D-7). The watchdog hold stays, and the re-arm (code 4) clears it on Ready,
  as Resume (code 2) did; the way past a watchdog hold is STOP, then Start Listening.
- **Re-anchoring on Start Listening (settled 2026-12-05):** the re-arm (code 4) reads FreeShow's current slide and re-anchors there
  before voxxa's first move, so a move made in FreeShow while in Manual (T-06) is where voxxa picks up. Done in T-05 spec § 3.8: the
  re-anchor adopts FreeShow's slide through T-06's `Baseline` (one record of what voxxa last put on the output). Added break: a first move computed from voxxa's own last slide instead of FreeShow's.
- **Files:** `src/main.js` (Listen `:725-740`, tray handler `:911-913`, keys `:1613-1626`, help text `:1659`);
  `src-tauri/src/tray/mod.rs` (`:14`, `:24-40`, plain labels, FD-32); `src-tauri/src/presenters/hotkeys.rs` (F15, `:38`);
  `src-tauri/src/dispatch.rs` (the HOLD state; the watchdog clear on op 4, `:56`); `src/run/run.js` (the HOLD button `:121`, Space
  `:127-133`); `src/run/logic.js` (`:101`, `:123`); `src/health/health.js` (opened from `#app`); `tests/gui/e2e.mjs`.
- **Seams:** e2e over the GUI mock; `Sent` through T-04's re-arm harness. Breaks: a path that calls `start_listening` before the check
  reads Ready; Space or F15 doing anything (FD-04, FD-33); a HOLD control left on any surface; a watchdog hold that survives a re-arm
  on Ready, or one a re-arm clears on Not ready.
- **Budget:** GUI 2,803 / 3,000. `tray/` counts in "everything else" (904 / 904, 0 left), so the tray change must not add a line.
  Wiring 1,423 → 1,422.
- **Done when:** the check in M1 is today's full-window check page (M2 makes it inline); the start button reads "Start Listening"
  (FD-44; its place between ◀ and ▶ is T-07); the `?` list and help text list neither Space nor F15; Ship Audit rows 9, 11, 21, 24.

#### T-06 · A hand move means Manual; no speech yet never blanks

- **Traces:** US-73, US-77, US-78 · F-02, F-04 · S-01, S-04, S-11 · E-11 · API-11, API-13, API-41 … API-43 · FD-27, FD-28, FD-35,
  FD-44.
- **Spec:** `t06/no-speech-no-blank`, final at 84b95ee, amended through e88549e (Amendment 2, rounds 1 to 6 and the close-out, with
  the founder's decisions on G-0017 items 1, 2 and 6); built on the same branch over T-03's build (PR #228), 2026-12-07 (the spec's
  § Phase B record).
- **Files (as built):** `src-tauri/src/aligner/mod.rs` (`tick`'s missing clock, `Conductor::blank_refused`);
  `src-tauri/src/dispatch.rs` (`Sent::follow`'s `MANUAL` store, the `marks` count, `drive`'s check and its confirm after the move);
  `src-tauri/src/commands/mod.rs` (`set_following`, `manual_step`, `jump_to_song`, the listening loop's `after_send`); the new
  `src-tauri/src/position/manual.rs` and `position/{mod,probe}.rs`; `src-tauri/src/presenters/{mod,freeshow}.rs` (`Baseline`, the
  check, the backstop, the probe line's `Answer`, `TIMEOUT_MSG`); `src-tauri/src/session/mod.rs` (`reason_code` 4 and 5);
  `src/simple/logic.js` (the no-audio row), `src/stage.js` (the state label); tests in `src-tauri/tests/` (`conductor_scripted`,
  `manual`, `manual_flag`, `dispatch`, `freeshow`, `probe`, `session_log`) and `tests/gui/`.
- **Seams:** the `Conductor` public API with scripted time; a hand move through each way in (◀, ▶, Blank, F13, F14, a song chip,
  API-41 … API-43) followed by a decision the follower would act on. Breaks: an automatic move after a hand move; the status not
  reading "Manual"; a manual Next or a song jump before any speech leads to `BlankHold`; the fix suppresses a real blank after real
  silence.
- **Budget:** measured at the build (2026-12-07; T-06 spec § Phase B record), the review fixes included: conductor 1,186 → 1,190 /
  1,200; wiring 1,433 → 1,437 / 1,438 (1 line of room, as the shared table planned; the review fixes add none); position 188 → 325 /
  900; presenters 1,679 → 1,832 / 1,942 (13 under the 95 % mark, 1,845), of which `freeshow.rs` 334 → 366 / 400 (14 under its 95 %
  mark, 380); session 339 → 345 / 570; GUI 2,804 → 2,805 / 3,000; Simple 468 / 600, everything else 904 / 904 and readiness
  1,300 / 1,300, unchanged. No cap raised.
- **Settled (2026-12-05):** in Manual voxxa keeps listening, aligning and logging; the mic and the session log stay open, so Start
  Listening hands back within the 1 s goal. T-04 spec § 3.7 relies on it for that return. The no-audio text change on the main
  interface is T-07's (b252f1f).
- **A move made in FreeShow itself (settled 2026-12-05, FD-27):** a slide change, a show change or a clear there is a hand move.
  voxxa goes to Manual with the `manual` flag, cause Moved. T-06 catches it within about 1 s through T-03's probe, with a check at
  send time as the backstop, so voxxa never jumps over the operator. Done in T-06's spec (84b95ee): the probe compares its
  `get_output` reading with `Baseline`, and `goto_slide` refuses to jump on a mismatch. Known risk of today's
  build (a90d1dc): voxxa does not notice such a move; its next move in the same song puts its own slide back, and after a move to
  another song every later move fails with `OTHER_SONG`. Added breaks: a FreeShow-side move leaves voxxa following for more than
  ~1 s; a move sent after FreeShow's slide changed under voxxa. Built on the branch (2026-12-07): the probe's record, the backstop
  and the check before a conductor song change, blank or unblank; the known risk ends when rc.11 ships.
- **Done when** (the T-06 spec's § 8 checks, consolidated; amended by 08, 09, the team lead's decision under FD-27 and Amendment
  2's rounds): a hand move while following (Next, Back one or a song jump, from the screen, the keys or the HTTP API) puts voxxa
  in Manual and emits the `manual` flag with cause `moved`, and a STOP press emits it with cause `stop`, both built by
  `flags::manual`, both with the action "Start Listening"; the flag goes out at the moment voxxa decides, before the wait for a
  send in flight, and Manual follows when that send returns, with nothing cancelled; `Sent::follow` stores Manual in the
  lock-free `MANUAL` mirror on every code, so after any re-arm the next STOP or hand move raises the flag at the decision too;
  the probe's STOP, the re-arm and a move while Off raise none, and a hand move while Off changes no follow flag; T-06's code
  holds no flag words; while a session runs, a different slide, a different show or a clear made in FreeShow itself puts voxxa in
  Manual (source 4) within about 1 s, and no conductor move lands on the operator's slide meanwhile: a conductor Goto, song
  change, blank or unblank after such a move sends nothing (`reason_code` 4), also when it takes the `Sent` lock before the
  probe's report; voxxa's own jumps, selections and blanks never count, also one that got no reply in time and that FreeShow
  applied late; a move made in FreeShow while no session ran never counts at the next start; the operator's own Blank still clears; a probe ask that
  fails during a voxxa send raises neither a loss nor a hand move; when the read before a conductor song change, blank or
  unblank fails, voxxa sends nothing, holds (`position_uncertain`) and logs `reason_code` 5, and a person's move or the
  probe's next clean read (while no later mark came) ends that hold; a song chip ends it only once its Goto lands; a conductor
  Blank refused with 5 is taken back and comes again by the conductor's own silence rule, never on the next tick, and one
  refused with 4 is not retried; a listening-loop send that times out counts as one timeout and sets the short hold, and a
  refused send marks nothing; a conductor that has heard nothing never blanks off the missing clock, the page reads "No audio
  source detected yet" (FD-28) and the stage "Holding (no signal)" (FD-35); after real singing and silence voxxa blanks as
  configured; replay and golden tests unchanged; the wiring row is 1,437 / 1,438; booth line 3 times each conductor slide
  change from the singer's first two words to the slide on the output (mean, 95th percentile, worst case; 0.8 s mean target,
  1.0 s max tracked, not a gate); Ship Audit row 15.

### Milestone 2 · Simple opens first with a two-answer check

Milestone 2 follows Milestone 3 (FD-37). It carries T-07, T-35, T-36 and T-32, with T-08 … T-12; T-07 places T-33's flags,
built in Milestone 1, on the new main interface. T-07, T-33,
T-35 and T-36 are specced on `v23/rich-page-first`. Phase A for this page work can run while M1 and M3 build. The V23
phase A draft (`.10x/specs/2026-12-05-v23-spec.md`, local commit 842b0cc) is
folded into 03 and feeds these specs.

#### T-07 · Open on the main interface; links to Set-up and Advanced mode; Call for help in Settings

- **Traces:** US-10, US-11, US-19, US-77 · F-01, F-02, F-13, F-14 · S-01, S-03, S-06, S-07, S-09, S-11 · E-05, E-18 · 03 D1 (a) · FD-09, FD-34,
  FD-39, FD-40, FD-41, FD-44.
- **Spec:** `v23/rich-page-first`, final at caf3000 (the hearing row since b252f1f).
- **Files:** `index.html` (`:11-22`); `src/simple/simple.js` (`:16-38`); `src/main.js` (load); `src/simple/help.js` (reachable from both
  pages); `tests/gui/e2e.mjs`; ADR-017 amendment 2 (amends ADR-010 D4).
- **Seams:** e2e "the launch page" row (03 § 9). Breaks: the rich page hidden again; a remembered page choice; Call for help on the
  main interface.
- **Budget:** GUI 2,803 / 3,000; Simple 467 / 600. Estimate 40 lines (03 D1).
- **Done when:** the main interface matches 03 S-01 (FD-39), with ◀ Start Listening ▶ beside the slide controls (FD-44); its links
  read "Set-up" (S-06, T-36) and "Advanced mode" (S-03, T-35), and Advanced mode links back with "Simple mode"; today's one-column
  page retires (FD-41 reading); Call for help opens from Settings only (FD-34); the hearing row on the main interface reads "No audio
  source detected yet" until a voice is heard, replacing today's "Waiting for audio…" (FD-28; T-07 spec, b252f1f); the song chips sit
  in one row that scrolls sideways (FD-39); T-33's flags (built in Milestone 1) show at the top right of the new main interface and
  meet S-11's done check there;
  the main window's close button behaviour is tested on
  the booth and recorded (04: no `CloseRequested` handler in `lib.rs`); Ship Audit rows 1, 9, 11, 14, 17, 21.

#### T-08 · Two answers from the check, inline on both pages

- **Traces:** US-13, US-14, US-74 · F-03 · S-02 · API-07 · 03 D2 (a), D3 (a), D4 (a) · FD-06.
- **Files:** `src/health/logic.js` (`healthState`, `:85-107`); `src/health/health.js`; `src/health/*.css`; the two hosts in
  `index.html` and `src/simple/`; `tests/gui/health_logic.test.mjs`; `tests/gui/e2e.mjs`.
- **Seams:** the pure verdict function (six backend rows → Ready or Not ready + fix + five rows + start allowed), and e2e in both hosts.
  Breaks: a third verdict; amber turning the band red or adding "with a note"; a blocking red leaving Start on; a grey row after a result.
- **Budget:** health 226 / 450.
- **Done when:** the band never shows a third answer and the button never reads "anyway" (resolved, README change log); practice rows
  sit under "For the tech lead"; all eight S-02 states built in both hosts; Ship Audit rows 5, 9, 11, 15, 17, 25.

#### T-09 · The status words and Manual on the main interface and the stage

- **Traces:** US-17, US-71, US-75, US-77 · F-04 · S-01, S-03, S-04, S-05 · API-06 · FD-14 (settled by FD-35), FD-33, FD-35, FD-44.
- **Files:** `src/run/run.js`, `src/run/run.css`, `src/main.js` (`get_status` poll), `src/stage*`; `tests/gui/run_logic.test.mjs`, e2e.
- **Seams:** e2e over the run mock. Breaks: a HOLD button anywhere (FD-33); the status word differs between S-01, S-03 and the
  stage; a stale "Following" after two failed `get_status` polls.
- **Budget:** Run 253 / 350; GUI 2,803 / 3,000.
- **Done when:** the status reads "Following", "Listening", "Holding (no signal)", "Holding (interpreting signal)" or "Manual"
  (FD-35) on S-01 and S-03, with the watchdog reasons mapped to the two "Holding" words in Phase A; the stage strip shows "Holding"
  with no parenthetical, to keep V21-08's length limit (orchestrator call; it stands, 20:35 UTC); Manual shows on S-01, S-03
  and the stage strip for
  STOP, a hand move, a refused move and a lost connection; Ship Audit rows 9, 10, 11, 24.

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

#### T-35 · Advanced mode and its command console

- **Traces:** US-11, US-12, US-77 · F-14 · S-03 · E-02 (one `console` line per command) · API-49 (`log_console`) · FD-41.
- **Spec:** on `v23/rich-page-first`, caf3000. Its proposed ids map to the pack's: S-11 "Advanced mode" is 03 S-03, and
  API-49 `log_console` keeps API-49 (05 § Mapping the lane specs' ids).
- **Rules (FD-41 and the orchestrator's call):** Advanced mode is the main interface with the hotkeys laid out and a small console.
  The console runs only a fixed list of voxxa's own commands (the founder named reset and detect a different audio source), never a
  system shell, and writes every command it runs to the session log. Keys typed in the console never move a slide (US-12). The
  founder approved the list on 2026-12-05 at 20:35 UTC: help, status, audio (list the inputs, or pick one), reconnect, reset,
  clear, off. `reset` stops listening and reloads the set from FreeShow, and is refused while voxxa is following.
- **Files, seams, budget:** per T-35 spec. Today's one-column page (`src/simple/`, Simple 467 / 600) retires, so the lane removes
  those lines first.
- **Done when:** a line not on the list runs nothing and says how to see the list; every command run appears in the session log;
  Advanced mode shows the same song and slide as S-01, and switching views changes nothing in listening, the log or FreeShow; user docs
  ship with the release (FD-45).

#### T-36 · Set-up

- **Traces:** US-47, US-40, US-10 · F-01, F-13 · S-06 · E-04 · FD-18, FD-29, FD-31, FD-40.
- **Spec:** on `v23/rich-page-first`, caf3000. Its proposed S-12 "Set-up" is 03 S-06.
- **What it shows (FD-40):** the first menu (Songs; Songs + Scripture), the import from Planning Center with the saved pair, and the
  presentation software and audio input voxxa detected, each with "Is that right?" and a way to change it. The one-time Planning
  Center pairing lives in Settings, not in Set-up (FD-18, answered 2026-12-05 20:35 UTC).
- **Files, seams, budget:** per T-36 spec. Today's guide (`src/simple/firstrun.js`) is the starting point; what stays of it is per
  T-36 spec.
- **Done when:** Set-up never asks for the Planning Center pair again (US-40); an app or input change voids Ready, and an input change
  raises "Audio input source changed" (FD-29); the next start runs the full check (FD-31); user docs ship with the release (FD-45).

### Milestone 3 · Latency toward 1 s

Follows Milestone 1 (FD-37). Starts after T-01 and T-02. Order: T-13 → T-34 → T-14 → T-16 → T-30 → T-15. T-30 joins from
Milestone 6 (FD-49, approved 2026-12-05 20:35 UTC). T-02's result may still reorder the latency tasks.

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

#### T-34 · Match the whole set as one song

- **Traces:** US-27, US-20 · F-02 · S-05 (NEXT crosses songs), S-01 (the song chips stay the display order; unchanged) · E-02 (the
  start line's `config`, read by replay) · FD-36, FD-37, FD-46 … FD-49 · ADR-009, ADR-016 Decision 10, ADR-022, ADR-030 · 02 stage 6,
  D7.
- **Spec:** `.10x/specs/2026-12-05-T-34-spec.md` on `refine/t34-one-song`, final at 9acc8b0. Phase A; the orchestrator accepted
  Q1 … Q3 and Q7 … Q12 on 2026-12-05. Q4 … Q6 are FD-46 … FD-48 and Q13 (T-30 into this milestone) is FD-49; the founder answered
  yes to all four on 2026-12-05 at 20:35 UTC. No code is written until the spec records that approval date.
- **The design (the spec's approach B):**
  - A new `SmartConfig.one_song` switch: `#[serde(default)]` on the field reads `false` for any log or stored setting without it, and
    `SmartConfig::default()` sets `true`. No GUI switch (Q7).
  - The span: while lyrics show in song A, the tracker's candidates are A's slides plus the lead, song A+1's first slide that has
    words and is not a credit slide. The lead's weight is the next-slide prior (0.9) at A's last lyric slide and the section-start
    prior (0.6) otherwise, so a song cut short usually crosses on the second transcript (Q2). The last song has no lead.
  - The guard: the tracker crosses to the lead only when the lead's word score on this transcript is strictly above every slide of A,
    on top of today's threshold, margin and dwell. A tie keeps the slide on screen.
  - The order in `on_transcript`: the tracker decides once over the span. When it moves, or when the span explains the newest words
    (best word score ≥ 0.5), the all-songs score is skipped. Otherwise today's path runs, and a non-adjacent song still needs today's
    strict gates and the 8 s song dwell (Q3). While lyrics are blanked, and for the first song of the service, today's path runs
    unchanged (Q9).
  - A crossing resets the tracker's position and evidence and keeps its 12-word window; `start_song` restarts the 1,500 ms dwell.
  - The Goto's next text reads across songs, so the stage window's NEXT shows B's first line at A's last slide (Q5, FD-47).
  - FA-102 holds: the crossing's Goto is bounded by B's slide count, B's show is one the set was built from, and STOP, the automatic
    holds and an uncertain position refuse it in `drive` as they refuse any move.
- **Files:** `src-tauri/src/aligner/mod.rs` (`on_transcript` `:416-547`, `goto_action_for_current` `:664-681`, `SmartConfig`
  `:69-116`); `src-tauri/src/aligner/evidence/mod.rs` (`decide`, the reset); a new `src-tauri/src/aligner/evidence/songs.rs` that
  takes the all-songs score and the string-ratio helpers (Q12); `src-tauri/tests/conductor_one_song.rs` (new),
  `src-tauri/tests/dispatch.rs`, `src-tauri/tests/replay_determinism.rs` (unchanged). No `src/` change; the stage window's
  `stage.js` is unchanged.
- **Seams:** the public `Conductor` API (`new`, `apply` with `Input::Heard` and `Input::Tick`, `manual_step`, `last_scores`) on a
  scripted clock with made-up words; `dispatch::drive` with its presenter stub; serde and replay. Thirteen tests (T-34 spec § 8).
  Breaks: the crossing still needs song detection; the all-songs score still runs inside a song; the guard compares with `>=`; the
  lead comes from song+2; a stale tracker after a crossing; the next text stops at a song's end; out-of-order songs can no longer
  switch; a crossing bypasses STOP or a hold; old logs replay differently.
- **Existing tests (Q11, with the orchestrator's condition):** Phase B pins to `one_song: false` only a test that goes red under the
  new default, plus `conductor_unchanged.rs`; it lists every pinned test by file and name in the PR body and the spec's drift note;
  it changes no expected value without the founder's approval, and a test that would need one stops the lane. Known red before any
  run: `goto_action_next_text_none_at_song_end`, and `manual_step_clamped_at_song_end` if Q6 (FD-48) is yes.
- **Budget:** conductor 1,186 / 1,200: −70 moved into `evidence/songs.rs`, +20, +6 if Q6, about 1,136 … 1,142 after. Conductor
  evidence 215 / 500, about 325 after. No new row and no cap raised. If the move into `songs.rs` is refused, the lane stops and
  reports. T-06 (M1) needs about 6 of the conductor's room and merges first.
- **Latency (inferred from the code, not measured):** a song boundary on CPU Tiny costs ~6.5 … 10.5 s today and ~3.2 … 4.2 s with
  T-34; with T-14 ~1.6 … 1.9 s; with T-14 and T-30 ~0.2 … 0.5 s from the onset. T-34 alone does not reach 1 s. Every figure stays
  inferred until T-13's `lag_ms` lines exist.
- **ADR amendments in T-34's PR (02 D7):** ADR-016 Decision 10 (the next song's first lyric slide becomes a candidate); ADR-022's
  song-start bullet (one clean, guarded transcript crosses; Q1); ADR-030 Decision 1 (FIRE may reach the next song's lead, never two
  songs ahead; Q8). T-30 carries the ADR-030 code.
- **Handed to T-16 (Q10):** trimming the boundary's redundant FreeShow requests (the second jump after a select, the one-show layout
  cache), after T-16 lands.
- **Done when:** tests 1 … 13 green and every mutation in T-34 spec § 8 red or a listed survivor; the existing-test rule above held;
  a move into the next song costs what a move inside a song costs; FA-102's bounds, the 4-word floor and the 1,500 ms dwell stay; the
  three ADR amendments merged with the PR; a booth checklist line compares boundary `lag_ms` with inside-song `lag_ms` on the first
  shadow Sunday after T-34 (needs T-13).

#### T-30 · Fire on the next line's first sound (moved from M6, FD-49)

- **Traces:** US-24 · ADR-030 (Decision 1 amended by T-34) · onset row (cap 750) · FD-10, FD-37, FD-49 (T-34 Q13).
- **Why here:** the 1 s goal (FD-37) needs the onset trigger; the GPU recogniser alone is estimated at ~1.9 s (V24). The founder
  approved the move into Milestone 3 on 2026-12-05 at 20:35 UTC (FD-49).
- **Why after T-34, T-14 and T-16 (T-34 spec § 6.1):** T-34 gives it a next slide at every song's end; ADR-030's lab shows the trigger
  pays off only near 1 s passes (T-14); the detector runs in the listening loop, which a blocking send would stall (T-16). If T-16
  slips, T-30 can follow T-14, with its fire-time send measured by T-13's lag lines.
- **What it takes from T-34:** a fired crossing goes through the conductor's crossing (`start_song` and the tracker reset), so a
  word-driven and an onset-driven crossing leave the same state. T-30's spec names this seam.
- **Done when:** it ships off by default and turns on only with eval numbers from shadow Sundays.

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

- **Traces:** US-43, US-42 (verify) · F-05, F-07 · S-04 (Resume card) · E-11 · API-17 · ADR-036 · FD-17 (settled by FD-42).
- **Files:** `src-tauri/src/position/` (row cap 900); `src-tauri/src/commands/mod.rs` (arming); `src-tauri/tests/conductor_scripted.rs`.
- **Seams:** the `Conductor` public API with a FreeShow `current_state()` stub. Breaks: a show not in the set places the follower; a
  re-anchor moves FreeShow.
- **Done when:** when FreeShow comes back mid-service, voxxa stays in Manual until the operator presses Start Listening, then places
  itself on FreeShow's live slide (FD-42); whether the Resume card still asks first is per T-20 spec.

#### T-19 · Ask about a change during the service

- **Traces:** US-34 · F-08 · S-04 (suggestion card) · E-01.
- **Files:** `src-tauri/src/setsource/`; `src/run/`.
- **Seams:** `setsource`'s change check against the stub. Break: a change mid-song re-slices under the singer.

#### T-20 · Resume after a restart; Manual survives it

- **Traces:** US-44, US-41 (verify) · F-07 · S-01, S-03 (status sentence), S-04 · E-02 (v2 `resumes`), E-17 · FD-12, FD-13, FD-42.
- **Files:** `src-tauri/src/session/`; `src-tauri/src/readiness/` (only by removing lines first); `src/simple/`, `src/main.js`.
- **Seams:** session start with an abandoned log on disk; launch with E-17 present. Breaks: the old log is rewritten; the position comes
  from the old log, not FreeShow; a service in Manual reopens following.

#### T-21 · One record per service day

- **Traces:** US-45 · E-16 · 02 D5 (ADR-013 amendment 3) · FD-13.
- **Files:** `src-tauri/src/session/`; a read-only "Past services" list.
- **Seams:** the session module's stop path. Break: writing the day record changes or deletes a session file.

#### T-22 · Saved choices survive an update

- **Traces:** US-46 · E-03 … E-06, E-18 (`voxxa.storageVersion`) · S-09 · Ship Audit row 8.
- **Files:** `src/main.js` (`readJsonStorage`, `:1440-1456`).
- **Seams:** a Node test over a storage stub. Break: a broken value reads as "never set" and reopens the guide.

#### T-23 · Retire the Planning Center panel; pair once in Settings

- **Traces:** US-33, US-40, US-47 · F-12, F-13 · S-01 (loader), S-06, S-09 · E-04 · API-28 … API-31 · 02 D2 · FD-18, FD-40.
- **Scope (re-scoped by FD-18, answered 2026-12-05 20:35 UTC; no longer held):** the old Planning Center panel leaves the main
  interface, and the one-time pairing (app id and secret) moves into the Settings tab (S-09). Set-up's "Import from Planning Center"
  (T-36, S-06) keeps reading the saved pair and never asks for it again, so the Planning Center client and its four calls
  (API-28 … API-31) stay.
- **Runs:** one rc after T-17 passes a shadow Sunday (01 Q4).
- **Files:** `index.html` (`:67-94`) and `src/main.js` (`:129-268`) lose the panel, and the pairing form moves to the Settings tab;
  `src-tauri/src/planning_center/` (280 lines) and `src-tauri/src/commands/mod.rs` (`:940-979`) stay for the import. The exact lines
  are per T-23 spec. Lines go down in the GUI.
- **Seams:** per T-23 spec. Breaks it must catch: a Planning Center field on S-01; Set-up or the import asks for the pair when one
  is saved; a pair saved in Settings is lost on update.
- **Done when:** S-01 shows no Planning Center field; a pair saved once in Settings serves every later import with no second prompt
  (US-40); `voxxa.pcoForm` survives an update (E-04, T-22); file import still works.

#### T-37 · Recover a lost connection by itself (ticket)

- **Traces:** US-76 · F-05 · S-11 · FD-42.
- **Status:** a ticket, not scheduled. For now voxxa never starts again by itself after a lost connection; automatic recovery is a
  later ticket (FD-42). The founder says when it moves.
- **Before Phase A:** the spec must show how voxxa knows FreeShow came back on the slide it left, because a wrong slide after an
  automatic restart is the risk FD-42 avoids.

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

- **Traces:** US-50, US-51 (verify: code 8 shipped in V17a), US-52, US-55 (FreeShow's 500 ms fade, FD-38) · F-09 · E-12 … E-14 ·
  FD-22 (Song origin).
- **Files:** `kit/` checklist; the Songs row's rotation check.

#### T-29 · A report after each Sunday

- **Traces:** US-61, US-63 · E-02 · `voxxa-eval --service-report` (row cap 720).

T-30, the onset trigger, moved to [Milestone 3](#milestone-3--latency-toward-1-s) (FD-49, approved 2026-12-05 20:35 UTC).

#### T-31 · Halve the hop to 500 ms

- **Traces:** US-25 · recognizer row. Default off; needs T-14's pass times.

## Testing the plan

Tests run at public seams, test-first (supermatt `tdd`): each names its break, goes red for that break, then green.

| Level | What gets it | How it runs |
|---|---|---|
| Unit (Rust) | the start rule, `Sent` and Manual across a reconnect, the conductor's clocks, the flag's dedupe (per T-33 spec), the console's command list (T-35), the input chain's silence test, `setsource` against recorded shapes, the tray's state → look function | `cargo test --features cli` |
| Simulation (Rust and e2e, T-04, FD-07) | the start gate: every way in × every check state × every race, each cell with its expected outcome (zero or one session, never past Not ready or a stale Ready) | `cargo test --features cli` for the gate and the races; `npm run test:gui:e2e` for the GUI ways |
| Unit (Node) | the verdict function, the run logic, tokens | `npm run test:gui` |
| Integration (Rust) | the HTTP router, the command layer with a fake presenter, the listening loop with a presenter that stops answering (US-76), the session log, replay determinism | `cargo test --features cli` (`src-tauri/tests/*.rs`) |
| End to end (GUI) | the launch page, every way in, Space, Manual, the flags, Advanced mode and its console, Set-up, the working mark, fit at 420 × 600 | `npm run test:gui:e2e` over the GUI mock |
| Booth (founder) | install, rollback, window close, GPU warm-up, Voice Clarity off, the Stream Deck's four buttons, FreeShow's 500 ms fade | checklist lines in each PR |
| Sunday evidence | Correct and On time per move against tapped truth | `voxxa-eval`, after each shadow or live Sunday |

**Fixtures** are public recordings only (`src-tauri/tests/fixtures/voxxad/`); the media guard fails a PR that adds anything else.

**Shipped stories that still need a proof:** US-40 (T-36, T-23), US-55 (T-28's checklist), US-41 (T-20), US-42 (T-18), US-51 (T-28), US-72 (the first live Sunday on
rc.11 runs on the watchdog defaults; after one green Sunday the founder removes the booth override, FA-126).

## Tracing every story to a task

| Story | Task | Story | Task | Story | Task |
|---|---|---|---|---|---|
| US-10 | T-07, T-36 | US-30 … US-32 | T-17 | US-60 | T-01 |
| US-11 | T-07, T-35 | US-33 | T-23 (FD-18) | US-61 | T-01, T-29 |
| US-12 | T-05, T-35 | US-34 | T-19 | US-62 | T-13 |
| US-13 | T-04, T-08 | US-40 | T-36, T-23 | US-63 | T-29 |
| US-14 | T-04, T-05, T-08 | US-41 | T-20 | US-64 | not tasked (Could) |
| US-15 | T-10 | US-42, US-43 | T-18 | US-70 | T-03, T-04 |
| US-16 | T-11 | US-44 | T-20 | US-71 | T-03, T-05, T-09 |
| US-17 | T-09 | US-45 | T-21 | US-72 | verify, rc.11 Sunday |
| US-18 | T-32 | US-46 | T-22 | US-73 | T-06 |
| US-19 | T-33 | US-47 | T-36 | US-74 | T-12 |
| US-20 | T-13 | US-50 … US-52 | T-28 | US-75 | T-09 |
| US-21 | T-14 | US-53 | not tasked (Could) | US-76 | T-03, T-33; T-37 later |
| US-22 | T-02 | US-54 | booth setting (FD-22) | US-77 | T-06, T-09, T-33 |
| US-23 | T-15 | US-55 | done on the booth; T-28 checks it | US-78 | T-04, T-06 |
| US-24 | T-30 | | | US-80 | T-25, T-26 |
| US-25 | T-31 | | | US-81 | T-25 |
| US-26 | T-16 | | | US-82 | T-24 |
| US-27 | T-34 | | | US-83 | T-10, T-14, T-27 |
| | | | | US-84 | T-27 |

## Recording drift

When a build departs from 01 … 06, the lane edits the doc in the same PR and adds one row here. The review transaction checks that
every departure has a row (Ship Audit row 16).

Rows dated 2026-12-05 record the founder's answers to FD-01 … FD-08 (06:17 UTC), folded in before any build. Their "Built" column
reads "doc only". The integrator's first-round edits to 01 … 05 are in `00-README.md`'s change log. The rows after FD-08 record
amendment 1 (the founder's answers FD-26 … FD-45, 2026-12-05, and the approval of FD-26 … FD-49 at 20:35 UTC), also doc only.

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
| 2026-12-05 | T-33 (new) | 01 US-19; 03 S-11; 04 F-04, F-05, F-13; 05 API-37; 06 M1, T-33 | a red sentence on the page in front | doc only: top-right flags through one event, API-37 (the UI lane proposed API-48, which is `POST /api/v1/listen/stop`) | FD-26, FD-29, FD-42 |
| 2026-12-05 | T-03, T-05, T-06, T-09 | 01 US-12, US-71, US-77; 02 attribute 3, readiness, access; 03 S-01, S-03, S-04; 04 F-04, keys, follower states; 05 E-17, API-44 … API-46; 06 T-03, T-05, T-06, T-09 | HOLD on Space, F15, the button and HTTP; STOP lasts the service | doc only: STOP is the one control; STOP and any hand move lead to Manual; Start Listening hands back through the check | FD-27, FD-33, FD-35, FD-44 |
| 2026-12-05 | T-03, T-37 (new) | 01 US-76; 03 S-11; 04 F-05; 06 T-03, T-18, T-37 | a hold, then the Resume card before any move | doc only: Manual and a verbose flag; voxxa never starts again by itself; auto-recover is ticket T-37 | FD-42 |
| 2026-12-05 | T-04, T-05, T-06 | 01 US-78; 04 F-03; 05 API-41 … API-43, API-47 | no Stream Deck page (FA-59 "not now") | doc only: four buttons through voxxa's HTTP API; a button press is a hand move | FD-30, FD-43 |
| 2026-12-05 | T-04 | 01 US-14, US-19; 04 F-03, F-13; 06 T-04 | the check gates the window and HTTP | doc only: every way in, Manual and the Stream Deck included, runs the same check; an input change raises a flag and voids Ready | FD-29, FD-31 |
| 2026-12-05 | T-07, T-35 (new), T-36 (new) | 01 US-10, US-11, US-47; 03 S-01, S-03, S-06, S-07; 04 map, F-01, F-13, F-14; 06 M2 | the rich page as "Simple", the one-column page as "Advanced", the first-run guide link, Call for help on both pages | doc only: the main interface as described; Advanced mode with the hotkeys and a console of fixed commands; Set-up; Call for help in Settings | FD-34, FD-39, FD-40, FD-41 |
| 2026-12-05 | T-34 (new) | 01 US-27; 03 S-04; 06 M3, T-34 | (no task) | doc only: the whole set matched as one song; the song chips stay the display order | FD-36 |
| 2026-12-05 | all | 06 Choosing Milestone 1, sequencing, milestones | M1 → M2 → M3; M1 runs T-03 … T-06 | doc only: M1 → M3 → M2 (rc.12 and rc.13 swap); M1 runs T-33 → T-03 → T-06 → T-04 → T-05 with no rc until all five are in; M3 runs T-13 → T-34 → T-14 → T-16 → T-30 → T-15; T-33's page side moves to M2 | FD-37; the orchestrator's order |
| 2026-12-05 | T-30 | 06 M3, M6, T-30 | onset trigger in M6 | doc only: moved to M3, off by default until shadow-Sunday data; pending founder | FD-37 (the 1 s goal needs it) |
| 2026-12-05 | T-06, T-07, T-09 | 01 US-77, US-78; 03 S-01, S-04, S-05; 04 F-04, states, session record; 06 T-06, T-07, T-09 | open: listening in Manual, the hearing text, the stage form | doc only: voxxa keeps listening, aligning and logging in Manual; "No audio source detected yet" replaces "Waiting for audio…" (T-07); the stage strip shows "Holding" (orchestrator call, the founder can overrule) | the orchestrator's answers, 2026-12-05 |
| 2026-12-05 | T-28 | 01 US-55; 06 T-28 | (not tracked) | doc only: FreeShow's 500 ms fade restored on the booth; T-28's checklist checks it | FD-38 |
| 2026-12-05 | T-23 | 01 non-goals; 06 T-23 | retire the Planning Center panel | doc only: held; Set-up keeps the import until the founder answers FD-18 | FD-40 |
| 2026-12-05 | T-34 | 01 US-27; 02 stage 6, D6, D7; 03 S-05; 06 T-34, T-30 | the rule for a shared line "per T-34 spec" | doc only: the span, the strict guard, the skipped all-songs score, the crossing reset, NEXT across songs; three ADR amendments in T-34's PR; Q4 … Q6 and Q13 to the founder | T-34 spec 9acc8b0; FD-36, FD-37 |
| 2026-12-05 | T-04, T-05 | 01 US-71; 04 F-04; 05 API-40, API-44 … API-46, API-48, E-11, E-17; 06 T-04, T-05; 07 HOLD and FD-33 rows | HOLD over HTTP "per T-05 spec" | doc only: T-04 removes four routes (404, no state change); `GET /state` stays read-only; T-05 deletes the operator-HOLD machine, keeps the watchdog hold, and the re-arm (code 4) clears it on Ready | the orchestrator's answers; T-04 27c9562, T-05 9402f4b |
| 2026-12-05 | T-04 | 05 API-47; 06 T-04 | reply codes left to Phase A | doc only: 204, 202, 409, 503 (T-04 spec § 3.6) | T-04 27c9562 |
| 2026-12-05 | T-04, T-06 | 04 F-04; 06 T-04, T-06; 07 Manual row | Manual keeps listening (settled) | doc only: T-04 § 3.7's re-arm in place relies on it; a move made in FreeShow itself stays open, because T-06's spec does not decide it | the orchestrator's answers; T-06 49c213e |
| 2026-12-05 | T-07 | 01 US-73; 03 S-01; 06 T-07; 07 hearing row | the no-audio text "when no audio is heard" | doc only: on the main interface, until a voice is heard, and again for each new session | T-07 b252f1f |
| 2026-12-05 | T-35 | 05 API-49, E-02; 06 T-35 | the console's log line per T-35 spec | doc only: API-49 `log_console` and the `console` line; `console-YYYYMMDD.jsonl` while no session is open | T-35 caf3000 |
| 2026-12-05 | T-28 | 02 stage 9; 07 FD-38 | "who changed it is not known"; "Reading:" on the 1 s goal | doc only: set to 100 ms on 2026-12-04 between 16:37 and 22:54, round 2 credited it to founder decision 1 (21:31), not confirmed; the 1 s counts to the slide command and the fade runs after it (confirmed) | the orchestrator's answers; FD-37, FD-38 |
| 2026-12-05 | T-34, T-30 | 01 US-27; 03 S-04, S-05; 04 F-04; 05 mapping; 06 T-34, T-30, T-06, open questions; 07 numbering, new FD-46 … FD-49 | T-34's Q4 … Q6 and Q13 with no FD number; the suggestion card and a FreeShow-side move open | doc only: FD-46 … FD-49, pending founder; the suggestion card unchanged in M3, revisit after shadow-Sunday data; a FreeShow-side move open, orchestrator checking | the orchestrator's answers |
| 2026-12-05 | T-01, T-29 | 01 Q3; 06 M3; 07 FD-10, FD-37, the on-time row | FD-10 open: judge at 1.5 s until the GPU build | doc only: settled by FD-37 (the 1 s bar), founder to confirm; the reports may show 1.5 s as a second column | the orchestrator's answer; FD-37 |
| 2026-12-05 | all | 05 § Mapping the lane specs' ids; 06 Choosing Milestone 1, M1, T-33, T-35, T-36 | lane ids as proposed | doc only: the pack's ids stand; one mapping table; every spec branch names its commit | the orchestrator's answer |
| 2026-12-05 | T-06, T-05 | 01 US-77; 04 F-04 items 3, 4; 06 T-06, T-05, open questions; 07 FD-27 | a move made in FreeShow: open, orchestrator checking | doc only: a slide change, show change or clear in FreeShow is a hand move; Manual with `manual(Moved)` within ~1 s via T-03's probe, send-time check as backstop; op 4 re-anchors on FreeShow's slide; today's build named as a known risk | the orchestrator's answer after reading the code; FD-27 |
| 2026-12-05 | T-03, T-04, T-05, T-06, T-07 | 00 change log; 01 US-73; 04 F-04, F-05; 05 E-17, API-47, mapping; 06 Choosing Milestone 1, M1, T-03 … T-07, open questions; 07 FD-27 | lane specs at 7a50308, 49c213e, 27c9562, 9402f4b; the FreeShow-side specs pending; wiring "whatever T-03 left"; a 2 s probe | doc only: final specs T-03 d087110, T-06 84b95ee, T-04 279e7aa, T-05 cb31b5a, v23 caf3000, T-34 9acc8b0; T-06 holds the probe and the send-time backstop, T-05 § 3.8 re-anchors through T-06's `Baseline`; wiring 1,428 → 1,435 → 1,435 → 1,423 → 1,422 (cap 1,438); the probe runs every 1 s | the final lane specs |
| 2026-12-05 | all; T-23, T-30, T-33, T-34, T-35, T-36 | 00 … 07 headers; 00 counts and change log; 01 non-goals, US-27, US-33, US-40, Q3, Q4; 02 trust boundary, credential rows, D2; 03 S-03, S-05, S-06, S-09; 04 F-12, F-13; 05 E-04, mapping; 06 Choosing Milestone 1, M3, M6, T-09, T-23, T-30, T-34, T-35, T-36, trace, open questions; 07 status, counts, conflicts, FD-10, FD-18, FD-46 … FD-49, new "Approving amendment 1" | amendment 1 waiting on the founder: FD-10, FD-18 (T-23 held), FD-46 … FD-49, the console's commands, the flag wording, the overridable calls | doc only: approved; T-23 re-scoped (the panel leaves the main interface, the pairing moves to Settings, the client stays for Set-up's import); T-30 in M3, off by default; Milestone 1's Phase B starts with T-33; FD-38's fade source stays not confirmed | the founder's "Yes to all", 2026-12-05 20:35 UTC |
| 2026-12-05 | all | 00-orchestration cargo rule; 00 summary and counts; 01 constraints; 06 sequencing, open questions; 07 FD-08 | no cargo during a live service, pending the founder | doc only: settled, with no exception; for Sunday 2026-12-06, no cargo from 06:00 to 13:00 America/Chicago | the summary the founder approved at 20:35 UTC: "None run during a service." |
| 2026-12-05 | T-33, T-07 | 00 milestone table and change log; 06 Choosing Milestone 1, the flowchart, M2 row, T-33, Milestone 2, T-07 | T-33 split: the event in M1, the page side in M2 | doc only: T-33 is wholly M1 (the event, its causes and the flag component on every page of the main window, in rc.11); in M2, T-07 places the flags on the new main interface | the approved summary ("Safety (M1), released as rc.11: 1. Flags"); T-33 spec; PR #226 (`t33/flags`) carries both halves |
| 2026-12-07 | T-03 | 06 T-03 Done when | refused with "I'm following right now. Press STOP, then connect."; Manual within 2 s | built: the T-03 spec's § 8 check, consolidated: "Stop following first, then connect."; 2 s on a refusal, 2.5 s when the app stops answering; the short hold; flag and line before STOP; the `presenter_back` order; a reopened FreeShow reads `closed`; a session start clears `presenter_lost` before the new probe can raise it | Amendment 2 and its rounds; the founder's decisions on G-0017 items 1, 2, 6; the review's findings 1 and 2 |
| 2026-12-07 | T-03 | 06 T-03 budget line and spec pointer; 06 Choosing Milestone 1 and Milestone 1, the wiring path | spec final at d087110; wiring 1,428 → 1,435 after T-03; path 1,435 → 1,435 → 1,423 → 1,422 | built: spec amended through 6b92a08; rows as measured (wiring 1,433, position 188, presenters 1,679, `freeshow.rs` 334, session 339, GUI 2,804); path 1,433 → 1,437 → 1,433 → 1,432, the four specs' shared table | T03-R4; T-03 spec § Phase B record, deviation 2 (the rows over § 6's estimates, every row under its cap) |
| 2026-12-07 | T-03 | 01 US-76, US-19 | within 2 s when FreeShow stops answering; Connect while listening refused with "I'm following right now. Press STOP, then connect." | built: within 2 s when the app refuses or rejects the ask; within 2.5 s when it stops answering, with no voxxa send in flight (a timeout is a loss only twice in a row); Connect refused only while voxxa follows, with "Stop following first, then connect.", and allowed in Manual | Amendment 2 (the founder, 2026-12-06, "fix the specs"; 2.5 s accepted); 08's refusal copy |
| 2026-12-07 | T-03 | 04 F-05 steps 1 to 4, failure paths | the first failed FreeShow call or the probe puts voxxa in Manual within 2 s; Start Listening runs the check and re-anchors | built: only the probe decides a loss (a refusal, 401 or other status at once; a timeout twice in a row, the first under a short automatic hold); Manual, no hold, no Resume card; at T-03's merge the way back is Off, then Songs; the refusal copy "Stop following first, then connect." | Amendment 2 A1; round 6 (FA-102); T03-R0 |
| 2026-12-07 | T-03 | 05 API-14 and the Reconnect FreeShow row | refuse while a session runs: "I'm following right now. Press STOP, then connect." | built: refused while a session runs and voxxa follows, with "Stop following first, then connect."; allowed in Manual and Off, keeping STOP and the automatic holds; `ARMING` first, the refusal before the connect, the reset after the swap | the T-03 spec (08 and Amendment 2's shared reconnect order) |
| 2026-12-07 | T-03 | 05 E-02 (`status`, `trace`); ADR-003 `operator` row | `presenter_lost` and `presenter_back`, each with a `reason_code`; `source` 0 key, 1 HTTP, 2 screen | built: `presenter_lost` with `reason_code` 1 closed, 2 password, 3 frozen, 4 moved, 5 unreachable; `presenter_back` with no info; `operator` `source` 3, the presenter probe's STOP (`commands/mod.rs:419` at 618f9d9 lists 0 to 2) | T-03 spec § 3 (L1, the cause table) |
| 2026-12-07 | T-03 | ADR-036 Decision 10 (amendment 1) | the `position` row holds the position sources | built: the row also holds T-03's presenter probe and its `impl Sent` block (188 / 900) | T-03 spec, open point 2 |
| 2026-12-07 | T-03 | ADR-034 § 3 (amendment 3) | the watchdog's hold is the one automatic hold | built: a second automatic hold, the probe's short hold (`Sent`'s `unsure`), outside `following()`, read through `Sent::held()` | round 6, the founder's decision on G-0017 item 1 (FA-102) |
| 2026-12-07 | T-03 | T-03 spec § 3, Why its own HTTP client (deviation 1) | FreeShow's `pinger()` hands the probe its client, address and token | built: a prebuilt request on the probe's own client; on this PC a 250 ms connect cap and no kept connection (Windows' 2,010 ms closed-port refusal); on another computer a default client, the ask's 750 ms covering the connect | measured on the booth PC; review finding 3 |
| 2026-12-07 | T-03 | T-03 spec § 3 (the cause table, the process check), § 4, booth line 3 | `moved` when a FreeShow process is running at a refusal | built: `moved` needs FreeShow at the loss's first refusal and still at the next (within 2 s); `closed` stays until an answer | review finding 1 |
| 2026-12-07 | T-03, T-33 | 05 API-37; T-03 spec § 3 Flag events, § 4; T-33's session clear | the session clear fires when Simple mode's status poll sees the session start | built: the presenter probe sends a `session-started` event before its first ask, and the flags layer clears on it; the poll no longer clears | review finding 2 |
| 2026-12-07 | T-06 | 06 T-06 Done when | a manual move before any speech starts the silence clock at the move (as `resume` does); Manual within 100 ms | built: the T-06 spec's § 8 checks, consolidated: option B (no sound yet is not silence; no clock is started); Manual and the `manual` flag (`moved`, `stop`) at the decision; a move made in FreeShow is a hand move within about 1 s; the check before a conductor song change, blank or unblank fails closed; a song chip confirms once it lands; a refused conductor Blank is taken back; a timed-out send counts as one timeout | 08 (FD-27, FD-28, FD-35), 09 (FD-39, FD-43, FD-44), the team lead's decision under FD-27, Amendment 2 and its rounds, the founder's decisions on G-0017 items 1, 2, 6 |
| 2026-12-07 | T-06 | 06 T-06 spec pointer and budget line; 06 Choosing Milestone 1 and Milestone 1, the wiring path | spec final at 84b95ee; wiring 1,435 → 1,435 (net 0); conductor +6 | built: spec amended through e88549e; rows as measured with the review fixes (wiring 1,437, conductor 1,190, position 325, presenters 1,832, `freeshow.rs` 366, session 345, GUI 2,805); path 1,433 → 1,437 (measured) → 1,433 → 1,432 | T-06 spec § Phase B record (the rows against § 6's estimates, every row under its cap) |
| 2026-12-07 | T-06 | 01 US-73; FA-61 | no audio named, never blanks; FA-61: "tracking resumes from the operator's slide" | built: a conductor that has heard nothing never blanks (option B); the one-column page's row in every following state while nothing is heard; a hand move, also one made in FreeShow, puts voxxa in Manual, so tracking resumes from the operator's slide only through Start Listening (T-05's re-anchor) | FD-27, FD-28; the team lead's decision under FD-27 |
| 2026-12-07 | T-06 | 03 S-03 (the one-column page's row), S-05 (the state label) | S-05 shows "Holding" for both automatic holds; the stage label reads Singing, "Waiting for the next verse", "Hearing talking, not a song", "Hearing nothing yet" | built: the label shows FD-35's full words as T-06 § 7 maps them ("Following", "Listening", "Holding (no signal)", "Holding (interpreting signal)"; `singing` with nothing heard reads "Holding (no signal)"); it wraps inside its chip at 200 % (e2e); the strip keeps "Holding" | FD-35; T-06 § 7, round 4 |
| 2026-12-07 | T-06 | ADR-025 § 2 (amendment 1) | the operator's move is the one clearer's only caller; an operator Goto confirms before it sends | built: the probe's clean read also calls the clearer, for the check's own hold only and only while `Sent`'s mark count matches; an operator Goto confirms only once it landed (Next and Back keep their confirm before the send) | Amendment 2 round 2 (open point 8), round 4, round 5 (G-0017 item 3) |
| 2026-12-07 | T-06 | ADR-003 `operator` row; ADR-034 amendment 2 § 3 (amendment 4); ADR-036 (amendment 2) | `source` 0 to 3; `reason_code` 0 to 3; the `position` row holds the probe | built: `source` 4, the presentation app; `reason_code` 4 moved in the app and 5 the check could not read it; the `position` row also holds Manual (`position/manual.rs`) | T-06 spec § 3 Trace rows, § 6 |
| 2026-12-07 | T-06 | 07 FD-37; 00-README (02-trd stage 9 note) | the 1 s goal counts to the slide command | built (doc): every latency measure runs from the singer's first two words of the new line to the slide on the output, with the mean, the 95th percentile and the worst case; 0.8 s mean target, 1.0 s max tracked, not a gate | the founder's decision on G-0017 item 6, "first two words, always" |
| 2026-12-07 | T-06 | T-06 spec § 3 (the probe line, the timed-out send), § 5 (the closed-port row) | the probe line is T-03's `HttpPinger`; a request with no reply in time reads `TIMEOUT_MSG` through `post`'s `map_err` | built: `HttpPinger<T>` carries the driver's record and parser and answers `Answer { moved, reread }`, with `PingError::Skipped` for an ask a voxxa send overlapped; the FreeShow driver's own client caps its connect at 250 ms when its host is a loopback address, so a closed port on this PC reads as a refusal (a name such as "localhost" keeps the default client); `after_send` hands the mark count to the record through `PresentationController::unread` | T-06 spec § Phase B record, deviations |
| 2026-12-07 | T-06, T-05 | T-06 spec § 3 (the record's states), open points 6 and 7 | the record is reset only at `connect`; "T-06 keeps that record current"; a move request that fails leaves the record as it was | built: a move request (`index_select_slide`, `clear_slide`) with no reply in time leaves no baseline (`Baseline::forget`; the latch stays, `lost` is not set, so the probe's next clean ask decides, G-0017 item 1); every session's start leaves no baseline and no latch (`PresentationController::new_session` from `position::spawn`), since no probe watched while Off; T-05 removes that call once its re-anchor adopts on every start, or re-anchors after the spawn | the T-06 review's adversarial findings 1 and 2; T-06 spec § Phase B record, review fixes |

## Open questions

The three questions 06 raised were answered on 2026-12-05 06:17 UTC (07 holds the founder's words):

- **FD-01:** "approved". The pack and Milestone 1's choice of risk stand.
- **FD-07:** the start gate gets its own row, capped at 180, and T-04 runs the critical simulation.
- **FD-08:** the booth PC is open at all hours until the plan is done.

The orchestrator's rule beside FD-08 is settled: no cargo during a live service, with no exception (approved with the summary,
2026-12-05 20:35 UTC; see [Sequencing on one PC](#sequencing-on-one-pc)).

One item waits on the founder, for Milestone 2:

- **The tray row for T-32:** a new row capped at 186, with "everything else" falling to 838; T-32's Phase A confirms it, along with
  the four looks.

Amendment 1 and its second pass raised eight more. The founder answered seven on 2026-12-05 at 20:35 UTC ("Yes to all"; 07 §
Approving amendment 1):

- **FD-18:** keep the import from Planning Center in Set-up, and move the one-time pairing to Settings. T-23 is re-scoped and no
  longer held.
- **FD-49:** T-30 moves into Milestone 3 and ships off by default until shadow-Sunday data.
- **FD-10:** the Sunday reports judge On time at 1 s (FD-37), with 1.5 s as a second column.
- **FD-46 … FD-48 (T-34's Q4 … Q6):** keep the 5 s blank between songs; the stage's NEXT crosses songs; ◀ and ▶ cross songs.
- **The stage strip's "Holding":** the orchestrator's call stands.
- **T-35's command list:** approved: help, status, audio, reconnect, reset, clear, off.
- **A move made in FreeShow itself:** a hand move that puts voxxa in Manual, as T-06 (84b95ee) and T-05 (cb31b5a) § 3.8 specify.

One stays open:

- **T-37:** the founder says when automatic recovery moves from ticket to task.

The suggestion card ("<song> is next. Put it live?") is not an open question: no change in Milestone 3, revisit after shadow-Sunday
data (03 S-04).
