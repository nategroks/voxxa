# voxxa refinement Doc Pack: start here

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).**

This folder is the plan for refining voxxa rc.10 into one Sunday tool the booth operator trusts. It is a no-vibe-tells Doc Pack in the
medium form (six docs), plus the orchestration that runs it and one list of your decisions. You approved it on 2026-12-05 at 06:17 UTC
(FD-01) and answered the eight decisions before Milestone 1, so the Phase A specs for T-03 … T-06 can start. Each task's own spec still
needs your approval before its code starts.

Written 2026-12-05 (UTC), read-only against `C:\dev\voxxa-newton` at `main` d73532c (rc.10). In the repo the pack lives at
`.10x/specs/2026-12-05-refine/`, landed on the branch `docs/refine-pack`.

## Reading the pack

Read in this order. Each doc cites the IDs of the one before it: US-xx → F-xx → S-xx → E-xx and API-xx → T-xx, with FD-xx for your
decisions.

| Order | File | What it holds | Owns |
|---|---|---|---|
| 1 | `07-founder-decisions.md` | Every open question, once, with a recommended answer and, for FD-01 … FD-08, your answer | FD-01 … FD-25 |
| 2 | `06-implementation-plan.md` | Milestones, tasks, the Milestone 1 argument, the test plan, the drift log | T-01 … T-32, M0 … M6 |
| 3 | `01-prd.md` | The problem in your words, personas, metrics, stories with Given/When/Then | US-10 … US-84 |
| 4 | `02-trd.md` | Stack, ranked quality attributes, latency budget, storage, install and rollback, one-way doors | doors D1 … D6 |
| 5 | `03-uiux-and-handoff.md` | Every screen in every state, tokens, the working animation, copy, the six design decisions | S-01 … S-10 |
| 6 | `04-app-flow.md` | Journeys from launch to Off, failure paths, keys, state machines | F-01 … F-12 |
| 7 | `05-backend.md` | Stored data, commands and HTTP routes, guards, versions, the rename facts | E-01 … E-18, API-01 … API-48 |
| 8 | `00-orchestration.md` | How each task runs as a lane; the safety rules; build and review prompt templates | the lane lifecycle |

`BRIEF.md` (outside the repo) is the brief the planning agents worked from.

## Summarizing the plan

1. Milestone 0 changes no software: shadow Sunday 2026-12-06 is observed, then T-02 explains rc.10's extra lag from numbers.
2. Milestone 1 makes sure nothing moves a slide you stopped: today one Connect press clears STOP and HOLD (`commands/mod.rs:824-825`).
3. A lost FreeShow is said at once, on screen, on the stage strip and in the log (FD-02), and a reconnect keeps HOLD and STOP.
4. Every start goes through one check. A Stream Deck start runs the check and starts by itself on Ready (FD-03), proven by a simulation.
5. Space means HOLD while Songs runs and does nothing while it is off; a manual Next before anyone sings no longer blanks the screen.
6. Milestone 2 is the swap you asked for: the rich page opens first as "Simple"; "Advanced" lists the slide keys.
7. The check gives two answers, Ready or Not ready, inline on the page; the tray icon shows off, listening, processing or singing.
8. Milestone 3 starts after the shadow data: each move's lag in the log, then the GPU recogniser (~1.9 s est.) with a CPU fallback.
9. Milestones 4 to 6: the order from FreeShow, resume after a restart, the "voxxa" name in Windows, rollback, prep and reports.
10. One build lane plus one review per task, one cargo user at a time, any hour but never during a live service (pending your answer).

## Listing the milestones

| Milestone | Goal | Tasks |
|---|---|---|
| M0 | Shadow Sunday and the lag evidence; no software change | T-01, T-02 |
| **M1** | **Nothing moves a slide you stopped, and every start passes one check** (rc.11) | T-03 … T-06 |
| M2 | "Simple" opens first; a two-answer check inline; the working animation; the tray icon (rc.12) | T-07 … T-12, T-32 |
| M3 | Latency toward 1 s, after the shadow data (rc.13) | T-13 … T-16 |
| M4 | FreeShow is the one source; a restart resumes | T-17 … T-23 |
| M5 | Install and booth ops, the executable's name included | T-24 … T-27 |
| M6 | Prep, evidence, later latency | T-28 … T-31 |

32 tasks in all. Milestone 1's risk argument is in 06 § Choosing Milestone 1.

## Counting the decisions

25 decisions in `07-founder-decisions.md`. **The 8 before Milestone 1 (FD-01 … FD-08) are answered**; 07's Answer column holds your
words and, where they leave room, the orchestrator's reading. **17 can wait** (FD-09 … FD-25). Four more items were already settled by
your own words. Two items wait on you: no cargo during a live service (the one exception to FD-08), and T-32's new tray budget row.

## Logging the edits to 01 … 07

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
- The only repo change is this pack, added under `.10x/specs/2026-12-05-refine/` on the branch `docs/refine-pack`.
- The permission layer refused two actions during integration: a Python byte count of line endings on a backup copy (round 1, not
  retried; `file` showed the same fact), and in round 2 a Python heredoc that patched a scratch script (the same patch was then made
  with the file editor).
- 02 and 05 each record an earlier refusal: a read-only query of the installed `voxxa.exe` version resource, shortcuts and Apps entry.
  T-24 makes that read on the booth with you present.
