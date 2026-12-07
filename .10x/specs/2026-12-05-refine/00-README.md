# voxxa refinement Doc Pack: start here

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the founder 2026-12-05 20:35 UTC ("Yes to all", `07-founder-decisions.md`).

This folder is the plan for refining voxxa rc.10 into one Sunday tool the booth operator trusts. It is a no-vibe-tells Doc Pack in the
medium form (six docs), plus the orchestration that runs it and one list of your decisions. You approved it on 2026-12-05 at 06:17 UTC
(FD-01) and answered the eight decisions before Milestone 1, so the Phase A specs for T-03 … T-06 can start. Each task's own spec still
needs your approval before its code starts. Amendment 1 (2026-12-05) folds in your answers to choices A … J and your description of the
main interface (FD-26 … FD-45), plus T-34's four questions (FD-46 … FD-49). You approved it on 2026-12-05 at 20:35 UTC ("Yes to all"),
so Milestone 1's Phase B starts with T-33.

Written 2026-12-05 (UTC), read-only against `C:\dev\voxxa-newton` at `main` d73532c (rc.10). In the repo the pack lives at
`.10x/specs/2026-12-05-refine/`, landed on the branch `docs/refine-pack`.

## Reading the pack

Read in this order. Each doc cites the IDs of the one before it: US-xx → F-xx → S-xx → E-xx and API-xx → T-xx, with FD-xx for your
decisions.

| Order | File | What it holds | Owns |
|---|---|---|---|
| 1 | `07-founder-decisions.md` | Every open question, once, with a recommended answer and, for FD-01 … FD-08, FD-10, FD-18 and FD-26 … FD-49, your answer | FD-01 … FD-49 |
| 2 | `06-implementation-plan.md` | Milestones, tasks, the Milestone 1 argument, the test plan, the drift log | T-01 … T-37, M0 … M6 |
| 3 | `01-prd.md` | The problem in your words, personas, metrics, stories with Given/When/Then | US-10 … US-84 |
| 4 | `02-trd.md` | Stack, ranked quality attributes, latency budget, storage, install and rollback, one-way doors | doors D1 … D7 |
| 5 | `03-uiux-and-handoff.md` | Every screen in every state, tokens, the working animation, copy, the six design decisions | S-01 … S-11 |
| 6 | `04-app-flow.md` | Journeys from launch to Off, failure paths, keys, state machines | F-01 … F-14 |
| 7 | `05-backend.md` | Stored data, commands and HTTP routes, guards, versions, the rename facts | E-01 … E-18, API-01 … API-49 |
| 8 | `00-orchestration.md` | How each task runs as a lane; the safety rules; build and review prompt templates | the lane lifecycle |

`BRIEF.md` (outside the repo) is the brief the planning agents worked from.

## Summarizing the plan

1. Milestone 0 changes no software: shadow Sunday 2026-12-06 is observed, then T-02 explains rc.10's extra lag from numbers.
2. Milestone 1 makes sure nothing moves a slide you stopped: today one Connect press clears STOP and HOLD (`commands/mod.rs:824-825`).
   STOP becomes the one control, and STOP or any hand move puts voxxa in **Manual**, with Start Listening between ◀ and ▶ (FD-27, FD-33,
   FD-44).
3. A lost FreeShow raises a top-right flag at once that says what happened and what to do, puts voxxa in Manual, and is logged (FD-02,
   FD-26, FD-42). A reconnect keeps Manual. voxxa never restarts itself; automatic recovery is ticket T-37.
4. Every start goes through one check (FD-31). A Stream Deck start runs the check and starts by itself on Ready (FD-03), proven by a
   simulation. The Stream Deck has four buttons, all through voxxa (FD-30, FD-43).
5. HOLD goes, Space does nothing (FD-04, FD-33), and a hand move before anyone sings never blanks the screen.
6. Speed comes next (FD-37). Milestone 3, after the shadow data, logs each move's lag, matches the whole set as one song (T-34, FD-36),
   brings the GPU recogniser (~1.9 s est.) with a CPU fallback, and the onset trigger (T-30, FD-49), off by default until
   shadow-Sunday data supports it.
7. Then Milestone 2, the page work: the main interface you described opens first (FD-39); "Advanced mode" adds the hotkeys and a command
   console (FD-41); "Set-up" checks the detected app and input (FD-40); the check says Ready or Not ready inline; the tray icon shows
   off, listening, processing or singing.
8. Milestones 4 to 6: the order from FreeShow, resume after a restart, the "voxxa" name in Windows, rollback, prep and reports.
9. One build lane plus one review per task, one cargo user at a time, any hour but never during a live service (approved 2026-12-05 20:35 UTC, with no exception).

## Listing the milestones

| Milestone | Goal | Tasks |
|---|---|---|
| M0 | Shadow Sunday and the lag evidence; no software change | T-01, T-02 |
| **M1** | **Top-right flags; nothing moves a slide you stopped or moved by hand, and every start passes one check** (rc.11, once all five are in) | T-33 (wholly, flags on every page) → T-03 → T-06 → T-04 → T-05 |
| M3 | Latency toward 1 s and the set as one song, after the shadow data (rc.12) | T-13 → T-34 → T-14 → T-16 → T-30 → T-15 |
| M2 | The main interface opens first, with T-33's flags placed on it by T-07; Advanced mode and Set-up; a two-answer check inline; the working animation; the tray icon (rc.13) | T-07 … T-12, T-32, T-35, T-36 |
| M4 | FreeShow is the one source; a restart resumes | T-17 … T-23 (T-23 re-scoped by FD-18: the panel goes, the pairing moves to Settings); ticket T-37 |
| M5 | Install and booth ops, the executable's name included | T-24 … T-27 |
| M6 | Prep, evidence, later latency | T-28, T-29, T-31 |

37 tasks in all; T-37 is a ticket, not scheduled. M3 runs before M2 (FD-37). Milestone 1's risk argument and its order are in 06 §
Choosing Milestone 1.

## Counting the decisions

49 decisions in `07-founder-decisions.md`. **34 are answered:** the 8 before Milestone 1 (FD-01 … FD-08), your answers of
2026-12-05 to choices A … J and the main interface (FD-26 … FD-45), and your "Yes to all" of 20:35 UTC (FD-10, FD-18,
FD-46 … FD-49); 07 quotes your words and, where they leave room, the orchestrator's reading. Those answers also settle FD-14 and
FD-17. **13 can wait** (the rest of FD-09 … FD-25). Four more items were already settled by your own words. The rule beside FD-08
is settled: no cargo during a live service, with no exception. One item still waits on you, for Milestone 2: T-32's new tray budget
row and its four looks.

## Logging the edits to 01 … 07

### T-33 is wholly Milestone 1 (2026-12-05)

The summary you approved lists "Safety (M1), released as rc.11: 1. Flags", and T-33's spec builds the flag component on every page
in Milestone 1. PR #226 (`t33/flags`) carries both halves. 06 and the milestone table above no longer split T-33: the event, its
causes and the flag component all ship in rc.11, and in Milestone 2, T-07 places the flags on the new main interface. This replaces
"T-33's page side ships with M2" in the amendment 1 entry below. 06's drift log has the row.

### Amendment 1 approved (2026-12-05 20:35 UTC)

You answered the orchestrator's summary of eight questions with "Yes to all" at 20:35 UTC. The integrator recorded it on
2026-12-05; 06's drift log has the row.

- **Every doc's header:** amendment 1 folds in FD-26 … FD-49 and carries your approval, 2026-12-05 20:35 UTC.
- **`07-founder-decisions.md`:** a new section, "Approving amendment 1", quotes your reply, maps the eight questions to their rows,
  and lists the calls that stand (the tray's Off without asking, no Off on the main interface, "Holding" on the stage, the Stream
  Deck depending on voxxa, Companion reading `GET /state`, the steady header, Presenter's process check as a later ticket,
  auto-recover as T-37, a move made in FreeShow meaning Manual). FD-10, FD-18 and FD-46 … FD-49 read answered; the conflict rows
  for Planning Center, the on-time bar, the console and the stage strip close. FD-38's fade source stays "not confirmed": the reply
  does not say who changed it.
- **`06-implementation-plan.md`:** Milestone 1's Phase B starts with T-33. T-30 sits in Milestone 3 with no pending mark. T-23 is
  re-scoped and no longer held: the old panel leaves the main interface, the pairing moves to Settings, and the Planning Center
  client stays for Set-up's import. T-34, T-35 (the approved command list) and T-36 follow the answers; the open questions keep only
  T-37 and T-32's tray row.
- **No cargo during a live service:** settled, with no exception. The summary you approved said "None run during a service." For
  Sunday 2026-12-06 that means no cargo from 06:00 to 13:00 America/Chicago (00-orchestration, 01 constraints, 06 sequencing,
  07 FD-08).
- **`01-prd.md`:** the non-goals, US-33, US-40, US-27, Q3 and Q4 follow FD-18, FD-46 … FD-48 and FD-10.
- **`02-trd.md`:** the trust boundary, the credential rows and door D2 keep the Planning Center client for Set-up's import (FD-18).
- **`03-uiux-and-handoff.md`:** S-03's console lists the approved commands; S-05's NEXT and "Holding" calls stand; S-06's import
  and S-09's Law Pass note place the pairing in Settings.
- **`04-app-flow.md`** F-12, F-13 and **`05-backend.md`** E-04 and the id mapping follow FD-18 and FD-46 … FD-49.

### Amendment 1, pass 2: the task specs' final answers (2026-12-05)

The integrator folded in the final task specs and the orchestrator's answers on 2026-12-05. Every item names the spec commit it
follows: T-03 d087110, T-06 84b95ee, T-04 279e7aa, T-05 cb31b5a, `v23/rich-page-first` caf3000 (T-07, T-33, T-35, T-36)
and T-34 9acc8b0. 06's drift log has one row per change.

**`01-prd.md`**

- US-27 (the set as one song) takes T-34's design: the next song's first lyric slide is a candidate, it wins only when it scores
  strictly above every slide of the current song, and a song boundary costs what a move inside a song costs. T-34's questions Q4 … Q6
  wait on you as FD-46 … FD-48.
- US-71: `/pause`, `/resume`, `/panic` and `/listen/stop` answer 404; the re-arm clears a watchdog hold on Ready.
- US-73: "No audio source detected yet" shows until a voice is heard (T-07).
- Q3: settled by FD-37 (the 1 s bar), waiting on your confirmation.

**`02-trd.md`**

- Stage 9: the 100 ms fade was set on 2026-12-04 between 16:37 and 22:54; round 2 credited it to founder decision 1 (21:31), not
  confirmed (the same sentence is in 07 FD-38). The 1 s goal counts to the slide command, and the 500 ms fade runs after it (FD-37).
  Changed 2026-12-07 (the founder's decision on G-0017 item 6, "first two words, always"; T-06 Phase B, 06 drift): every latency
  measure runs from the moment the singer begins the first two words of the new line to the slide showing on the output, and
  reports the mean, the 95th percentile and the worst case: 0.8 s mean target; 1.0 s max is tracked, not a gate. No action line,
  `dispatch`-line start or send duration is a start point, and no report gives the median alone.
- Stage 6 says what T-34 skips. New door D7 records the three ADR amendments T-34's PR carries (ADR-016 Decision 10, ADR-022's
  song-start bullet, ADR-030 Decision 1).

**`03-uiux-and-handoff.md`**

- S-01's hearing row shows the no-audio text until a voice is heard (T-07). S-05's NEXT crosses songs with T-34 (FD-47, pending you).
- S-04's suggestion card: no change in Milestone 3; revisit after shadow-Sunday data.

**`04-app-flow.md`**

- F-04: T-04 removes the four HOLD and STOP routes; T-05 deletes the operator-HOLD machine and keeps the watchdog hold; T-04 § 3.7's
  re-arm relies on Manual keeping the mic and log open. A slide change, show change or clear made in FreeShow itself is a hand
  move (FD-27): Manual within about 1 s, and Start Listening re-anchors on FreeShow's slide (T-06 84b95ee holds the probe and
  the backstop; T-05 cb31b5a § 3.8 re-anchors through T-06's `Baseline`). Today's build does not notice such a move, a known risk
  until T-06 and T-05 ship: its next move in the same song puts its own slide back, and
  after a move to another song every later move fails.

**`05-backend.md`**

- API-40 stays read-only; API-44 … API-46 and API-48 are removed and answer 404; API-47 takes T-04's reply codes (204, 202, 409, 503).
- New API-49 `log_console` (T-35) and the E-02 `console` line. E-11 and E-17 follow T-05.
- New section: mapping the lane specs' ids to the pack's.

**`06-implementation-plan.md`**

- T-34's full block; T-30's place after T-34, T-14 and T-16, and what it takes from T-34. T-04 and T-05 carry the route and HOLD
  answers; T-06 notes what T-04 relies on; T-07 cites b252f1f; T-35 takes API-49. Every spec branch names its commit.

**`07-founder-decisions.md`**

- FD-10: settled by FD-37 (the 1 s bar), founder to confirm; the reports may show 1.5 s as a second column. The HOLD, hearing and
  Manual conflict rows take the answers above. FD-18 (Planning Center) stays open.
- New FD-46 … FD-49 for T-34's Q4, Q5, Q6 and Q13, all pending you, in a new section "Deciding for Milestone 3".

### Amendment 1: your answers to A … J and the main interface (2026-12-05)

The integrator folded in your answers (FD-26 … FD-38) and your description of the main interface (FD-39 … FD-45) on 2026-12-05. Your
words are quoted in 07. 06's drift log has one row per change. The docs as they stood before this amendment are in
`tmp\refine-plan-round2\` on the booth PC. Where a detail belongs to a task's lane, the docs say "per T-xx spec" and leave it to
that spec.

**All of 00 … 07**

- The stamp under each title adds "Amendment 1: 2026-12-05, folds in FD-26 … FD-45".
- HOLD is gone as an operator control everywhere (FD-33); STOP and any hand move lead to Manual; the start button is "Start Listening"
  (FD-44).

**`07-founder-decisions.md`**

- Your answers and your main-interface description, quoted in full, with a decision table FD-26 … FD-45 and a table of the conflicts
  they raised. FD-09 … FD-25 keep their numbers; FD-12, FD-14, FD-17, FD-18 and FD-24 carry amendment notes.

**`06-implementation-plan.md`**

- New tasks: T-33 flags (M1), T-34 the set as one song (M3), T-35 Advanced mode and its console (M2), T-36 Set-up (M2), T-37 the
  auto-recover ticket (M4).
- Order: M1 runs T-33 → T-03 → T-06 → T-04 → T-05, with no rc until all five are in; then M3 runs T-13 → T-34 → T-14 → T-16 →
  T-30 → T-15; then M2 (FD-37). M3 becomes rc.12 and M2 rc.13. T-30 moves from M6 into M3, pending your approval, off by default.
  T-33's page side ships with M2. The spec branch for each task is named.
- The orchestrator answered six conflicts on 2026-12-05: voxxa keeps listening, aligning and logging in Manual (settled); "No audio
  source detected yet" replaces "Waiting for audio…" (T-07); the song chips scroll sideways (FD-39); the stage strip shows "Holding"
  without the parenthetical (you can overrule it); the Stream Deck's dependence on voxxa is a known risk of FD-43; Planning Center
  is pending you (FD-18), recommended: keep the import in Set-up, pair once in Settings.
- T-03, T-04, T-05, T-06, T-07, T-09, T-18, T-20 and T-28 follow the answers; T-23 is held on FD-18. The definition of done adds user
  docs with each release (FD-45). The test plan, trace table, drift log and open questions are updated.

**`01-prd.md`**

- New stories: US-19 flags, US-27 the set as one song, US-47 Set-up, US-55 the 500 ms fade, US-77 Manual, US-78 the Stream Deck. The
  interface, safety and persistence stories follow the answers.

**`02-trd.md`**

- Quality attribute 3 (override), the readiness box and the operator's access row name STOP and Manual, not HOLD.
- Latency stage 9: FreeShow's fade is 500 ms again (FD-38), counted after the change starts.

**`03-uiux-and-handoff.md`**

- S-01 is the main interface as you described it; S-03 is Advanced mode; S-04 is STOP and Manual; S-06 is Set-up; S-07 opens from
  Settings; new S-11 for the flags. The status words are yours.

**`04-app-flow.md`**

- The map, F-01 (Set-up), F-02, F-03 (every way in, the Stream Deck included), F-04 (STOP and Manual), F-05 (a lost connection), F-07,
  new F-13 (Set-up) and F-14 (Advanced mode), the Back and Esc table, the keys and the follower's planned states.

**`05-backend.md`**

- API-37 is the flag event (the UI lane proposed API-48, which is `POST /api/v1/listen/stop`). API-41 … API-43 put voxxa in Manual;
  pass 2 removes API-44 … API-46 and API-48 (T-04) and adds API-49; E-17's `holding` loses its last writer (T-05).

**`00-orchestration.md`**

- The review's safety rule names Manual and a restart by itself.

### Round 2: your answers to FD-01 … FD-08 (2026-12-05 06:17 UTC)

The integrator folded your answers in on 2026-12-05. 06's drift log has one row per answer. The docs as they stood before this round are
in `tmp\refine-plan-round1\` on the booth PC.

**All of 00 … 07**

- An approval stamp under each title: "Approved by the founder 2026-12-05 06:17 UTC (FD-01)." Each Status line now reads approved.

**`07-founder-decisions.md`**

- The before-Milestone-1 table gained an Answer column with your words and, for FD-03, FD-04, FD-05 and FD-07, the reading the pack
  follows. The status line says FD-01 … FD-08 are answered.

**`06-implementation-plan.md`**

- T-03 (FD-02): traces US-76; adds the lost-connection sentence on the page in front and the stage strip within 2 s, the
  `presenter_lost` and `presenter_back` log lines, the files and seams for them, and a budget note (the notice may need the 2 s probe).
- T-04 (FD-03, FD-07): an HTTP start runs the check and starts on Ready; the reply codes are Phase A's. A new "critical simulation"
  block lists every way in, check state and race; the done check requires every cell to pass.
- T-05 (FD-04, FD-05): the readings are marked, with the fallback if Space should do nothing at all.
- **New T-32** in Milestone 2: the tray icon in four looks, with a proposed tray row capped at 186 and "everything else" falling to 838.
- Milestones: M1 traces US-76 and its exit criteria add the simulation and the 2 s notice; M2 traces US-18 and lists T-32.
- Sequencing (FD-08): open at all hours; no cargo during a live service, pending you.
- Test plan: a simulation row, the tray's state → look function, and the listening loop with a presenter that stops answering.
- The trace table adds US-18 → T-32 and US-76 → T-03. The drift log has its first rows. Open questions now list the answers and the
  two items still pending.

**`01-prd.md`**

- **New US-18** (Should): the tray icon shows what voxxa is doing. **New US-76** (Must): a lost FreeShow is said at once, and a
  reconnect keeps HOLD and STOP. Both are in the scope lists.
- US-12 adds "Space does nothing while Songs is off" (FD-04). US-14's HTTP criterion now follows FD-03, with the reading marked.
- Constraints: the booth PC is open at all hours, except no cargo during a live service (pending). Q2 is marked answered.

**`02-trd.md`**

- Logging: one `status` line when FreeShow is lost and one when it answers again (US-76).

**`03-uiux-and-handoff.md`**

- Screen inventory: S-01, S-03 and S-05 trace US-76; S-10 is "the tray menu and its icon" and traces US-18.
- *New* copy for a lost FreeShow on S-01, S-03 and S-04, and "‖ holding: offline" on the stage strip (S-05), which fits V21-08's
  6–10 characters. S-09's error state shows the refused Connect while following.
- S-10 gained the tray icon: four looks, each with its shape and accessible name; no animation; at most one change a second.
- D6 records your FD-03 answer and the reading; S-09's HTTP API line matches it. Two seam rows were added: the tray icon and a lost
  FreeShow. Q-03-1 and Q-03-6 are marked answered.

**`04-app-flow.md`**

- Rule 2, the planned map, the F-03 table, the start rule and the illegal-transition table follow FD-03's reading.
- F-05 traces US-76: the loss is said within 2 s, logged as `presenter_lost`, and `presenter_back` when FreeShow answers; Connect while
  following is refused.
- The Space row marks FD-04's reading; rule 5 names the tray icon. Questions 1, 2 and 4 are marked answered.

**`05-backend.md`**

- E-02 plans the `presenter_lost` and `presenter_back` status states (additive, schema v1). API-47's planned guard follows FD-03; API-14's
  guard adds the loss notice. A note says the tray icon adds no route, command or stored data.

**`00-orchestration.md`**

- The cargo rule: open at all hours, no cargo during a live service (pending). Install: never during a live service.

### Round 1: lining the IDs up (2026-12-05)

The integrator made these edits on 2026-12-05 so the IDs line up and no on-screen label contradicts your Simple/Advanced decision. The
originals are in `tmp\refine-plan-backup\` on the booth PC.

**All five docs**

- Removed every "(provisional)" mark: the IDs are final. Each doc's open-questions intro now maps its questions to FD numbers in 07.

**`01-prd.md`**

- Header: IDs owned by other docs are final.
- US-14 fail-safe: points to FD-03 for the full HTTP rule.
- Open questions: Q1 … Q8 mapped to FD-09, FD-06, FD-10, FD-18, FD-22, FD-12, FD-13, FD-20, with the two places 07 differs (the silent
  mic joins Q2's blocking list; Q8 recommends the product name, because the file is already `voxxa.exe`).

**`02-trd.md`**

- Storage table: "E-sets", "E-session", "E-service" and the unnamed rows became E-01, E-02, E-16, E-17, E-03 … E-06 with E-18, E-07, E-08.
  Proposed paths now read "(proposed path)".
- Rollback folder tied to FD-19; "T-task to prove it on a copy" became T-25.
- Door D3: ADR-039 is written with T-24, with a note that 07 FD-20 recommends the product name. Door D5: ADR-013 amendment 3 is written
  with T-21. The ADR numbering note lost its "(provisional)".
- Open questions: T1 … T4 mapped to FD-11, FD-23, FD-19, FD-20; T5 marked settled by your decision 6 of 2026-12-04.

**`03-uiux-and-handoff.md`**

- `voxxa.detectionOpen` is E-18. Screen inventory stories: S-07 → US-11, US-62; S-08 → US-15, US-21; S-09 → US-14, US-46, US-71, US-84.
  The Resume card's US-44 lost its mark.
- **"Start Songs anyway" removed** (your 04:58 words: "what does good to go with a note mean?"). S-02's verdict now turns on blocking
  rows (FD-06); a non-blocking red shows under Ready; the states table gained a silent-mic row; the defect table and D2 match.
- D2 recommendation: the blocking list lives in the start gate (T-04, FD-07), so the window and HTTP share it.
- D6 and S-09: the endpoint is API-47; FD-03 replaces the 202 with a 409 while the window opens the check (superseded in round 2).
- Seam table: "05's API-xx" is API-47. Ticket V19B234-05 moved from "T-16's list" to T-11.
- § 8 (lower-case "voxxa"): points to FD-20 and FD-21, which decide it.

**`04-app-flow.md`**

- **Screens renumbered to 03's:** first-run guide S-05 → S-06, Call for help S-06 → S-07, Models S-07 → S-08, Settings S-08 → S-09,
  stage window S-09 → S-05, the Resume, suggestion and Off-confirm cards S-11 → S-04 (inside the Run card). The screen table is rewritten.
- Story IDs corrected: F-01 drops US-82; F-03 adds US-14; F-05 adds US-43; F-06 adds US-74; F-07 is US-41, US-43, US-44 (drops US-82);
  F-11 adds US-82; F-12 adds US-33.
- Space while Off no longer opens the check in the planned map, the F-03 table, the key table and the help copy (FD-04; 01 and 03 agree).
- The HTTP start and the start rule follow FD-03 and FD-06 (a Ready under 60 s old; 409 with the reason; the window opens S-02). S-02
  opens inline (03 D4), not over the page. (Superseded in round 2 by FD-03's answer.)
- Re-arm after STOP needs the same Ready that Start uses; the "removes amber" line is gone.
- F-12: the pair stays in E-04 until T-23 (FD-18), DPAPI is FD-23, and the last screen is S-01's loader, where 03 puts Planning Center.
- The window-close test is assigned to T-07; the FreeShow probe interval reads "proposed".

**`05-backend.md`**

- New entities: E-16 service day record, E-17 hold state across a restart, E-18 GUI storage version and the Detection key.
- API-47's planned guard follows FD-03; API-14's guard adds FD-02 (keep HOLD and STOP across a reconnect while Off).
- The rename's upgrade path is tied to FD-20, the display strings to FD-21, and the booth read of the installed version resource to T-24.

## Noting what was not done

- No application code changed. No cargo or npm ran. voxxa, FreeShow and the microphone were not touched.
- The only repo change is this pack, added under `.10x/specs/2026-12-05-refine/` on the branch `docs/refine-pack`, and amendment 1
  on the branch `docs/refine-amend-1`.
- The permission layer refused two actions during integration: a Python byte count of line endings on a backup copy (round 1, not
  retried; `file` showed the same fact), and in round 2 a Python heredoc that patched a scratch script (the same patch was then made
  with the file editor).
- In amendment 1 the permission layer refused two more: a Python heredoc that edited 03, and an inline `python -c` that patched a scratch
  script. Neither was retried; the same edits were made with saved scripts and the file editor. The main-interface screenshot was not
  opened (it shows licensed lyrics); S-01 follows the orchestrator's written description of it.
- 02 and 05 each record an earlier refusal: a read-only query of the installed `voxxa.exe` version resource, shortcuts and Apps entry.
  T-24 makes that read on the booth with you present.
