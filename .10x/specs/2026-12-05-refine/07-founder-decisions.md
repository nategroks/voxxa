# 07 · Founder decisions: every open question in the pack, once

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).**

**Status:** FD-01 … FD-08 answered by the founder 2026-12-05 06:17 UTC; FD-09 … FD-25 wait for the milestone that needs them.
**Written:** 2026-12-05 (UTC) by the integrator (Opus).
**Sources:** the open questions of `01-prd.md` (Q1 … Q8), `02-trd.md` (T1 … T5), `03-uiux-and-handoff.md` (Q-03-1 … Q-03-6),
`04-app-flow.md` (1 … 5), `05-backend.md` (1 … 5) and `06-implementation-plan.md`, plus the conflicts between those docs.

## Answering these

Each decision has an ID (FD-xx), the docs it came from, a recommended answer and one line on what it changes. To answer, write
"yes", "no" or your own answer beside the ID. **A blank answer means the recommendation stands.** When you answer, the next lane that
touches the named docs edits them to match and logs the change in 06's drift log.

There are **25 decisions: 8 to decide before Milestone 1, 17 that can wait.** Four more items are already settled by your own words
and need no answer; they are listed last so you can check the reading.

## Deciding before Milestone 1

Milestone 1's lanes (T-03 … T-06) cannot write their specs without these. **All eight were answered on 2026-12-05 at 06:17 UTC.**
The Answer column holds your words. Where they leave room, "Reading:" gives the orchestrator's reading, which the pack follows until
you correct it.

| ID | Question | From | Recommended answer | Answer (founder, 2026-12-05 06:17 UTC) | What it changes |
|---|---|---|---|---|---|
| FD-01 | Approve the Doc Pack (01 … 07), and Milestone 1's risk: "nothing moves a slide you stopped, and every start passes one check" before the page swap? | 06 | Yes. A reconnect silently clears STOP today (`commands/mod.rs:824-825`), and the swap would make the page where Space stops listening open first. The swap follows in the next rc. | "approved" | Every doc carries the approval stamp; Phase A specs for T-03 … T-06 start; T-07's spec starts beside them. |
| FD-02 | May the operator reconnect FreeShow while voxxa follows, and does a reconnect keep HOLD and STOP? | 05 Q2 | Refuse a reconnect while following ("I'm following right now. Press Off, then connect."). When Off, a reconnect keeps HOLD, STOP and the watchdog hold and forgets only the sent slide. | "yes with notification that connection was lost". As recommended, and when the FreeShow connection drops, voxxa says so at once: a sentence on S-01 and S-03, "‖ holding: offline" on the stage strip, and a `presenter_lost` line in the session log. | T-03's acceptance; new story US-76; 03 S-01, S-03, S-04, S-05, S-09; 04 F-05; 05 E-02 and API-14. |
| FD-03 | What does a Stream Deck or script start (`POST /api/v1/listen/start`) do? 01 says refuse on Not ready; 03 says start on a recent Ready, else open the check (202); 04 and 05 say 409 unless a Ready since the last stop. | 01 US-14, 03 D6 and Q-03-6, 04 Q1, 05 API-47 | One rule for every way in: start only on a Ready less than 60 s old with no load, Refresh or reconnect since. Otherwise return 409 with the blocking row's sentence, and the window opens the check so the booth sees why. | "that and tell voxxa to start listening". Reading: an HTTP start runs the check; on Ready voxxa starts listening by itself; on Not ready nothing starts, the reply carries the blocking row's sentence and the window shows the check. A Ready under 60 s old with no load, Refresh or reconnect since starts at once. T-04's Phase A settles the reply codes for "check running" and "refused". | T-04; 01 US-14; 03 D6; 04 F-03; 05 API-47. |
| FD-04 | What does Space do while Songs is Off? 03 says nothing; 04 says it opens the check. | 03 S-01 keys, 04 Q2 | Nothing while Off or Stopped. Space means HOLD while Songs runs, on both pages, and the key list says so. One key keeps one meaning. | "space bar should do nothing". Reading: nothing while Songs is off; HOLD while following, as recommended. If you mean nothing at all, T-05 drops Space-as-HOLD. | T-05; 01 US-12; 04's key table. |
| FD-05 | Does the tray keep a start item? | 04 Q4 (03 S-10 agrees) | Yes, labelled "Start Songs": it shows the window and opens the check. | "the tray icon can be initiate to show the status of listening, processing or singing". Reading: the tray icon itself shows the live state in four looks (off, listening, processing, singing), and the menu keeps "Start Songs", which opens the check. | T-05 (the menu); new task T-32 and story US-18 (the icon); 03 S-10 owns the four looks. |
| FD-06 | Which check rows make it say Not ready? Do amber rows stay under a green Ready? | 01 Q2, 03 Q-03-1 | Not ready on anything that can make a move wrong or makes following impossible: FreeShow not answering, no songs, a set song missing, changed since the build, or over 3 lines, and a mic that delivers pure silence (US-74). Everything else, amber included, is a line under Ready. | "yes that all sounds right" | As recommended: T-04's blocking list; T-08's verdict; T-12; amends FA-62 as answered through FA-110. |
| FD-07 | The one start rule needs about 60 lines, but readiness is at 1,300 / 1,300 and wiring has 10 left. May it get its own row? | 06 | Yes: a "start gate" row for `src-tauri/src/gate/`, capped at 180 (FA-54's "× 3" on 60), through an ADR-028 amendment. No existing cap goes up. | "Yes please give it its own, Remember to give it its own row, also take into critical simulation". Reading: the gate is safety-critical, so T-04 proves it with a simulation of every way in (button, tray, Space, HTTP, re-arm after STOP) against every check state and race (double press, HTTP and window together, a reconnect or Refresh while the check runs, a stale Ready). | T-04's files, budget, seams and done check; 06's test plan; `scripts/loc_budget.py`. |
| FD-08 | Which hours is the booth PC closed to builds and tests? | 06 | Saturday from your prep start, and Sunday 07:00 to 13:00. Lanes check the clock before a cargo command and wait. | "always open until this is done". The booth PC has no closed hours. One exception is raised with you and pending: no cargo during a live service, because FreeShow runs on the same 4-core PC. Lanes treat it as in force until you answer. | 06's sequencing; `00-orchestration.md`'s cargo and install rules; 01's constraints. |

## Deciding later

Each row names the milestone that needs the answer.

| ID | Question | From | Needed by | Recommended answer | What it changes |
|---|---|---|---|---|---|
| FD-09 | Should voxxa remember which page was open last? | 01 Q1 | M2 (T-07) | No. Open "Simple" every launch, as you asked. | T-07's launch test. |
| FD-10 | The on-time bar for G2: 1.0 s or 1.5 s? | 01 Q3 | M0 report (T-01) | Report both every Sunday. Judge at 1.5 s until the GPU build is on the booth, then at 1.0 s. | T-01, T-29 report columns; when T-30 starts. |
| FD-11 | Ship the GPU recogniser in the installer? | 02 T1, door D1 | M3 (T-14) | Yes, once V24-01 … V24-05 pass on the booth, with CPU Tiny as the automatic fallback. | T-14; ADR-021 amendment 3. |
| FD-12 | Should HOLD and STOP survive a restart? | 01 Q6 | M4 (T-20) | Yes. A restart in a held service reopens held. One small file (E-17). | T-20; E-17. |
| FD-13 | Resume today, reopen past Sundays, and offer to resume after a crash? | 01 Q7, 04 Q5 | M4 (T-20, T-21) | Both. Today resumes from FreeShow's live slide, offered as one status sentence with no auto-start; past Sundays are a read-only list of 8. | T-20, T-21; E-16. |
| FD-14 | The stage reason words: "slow", "no sound", "unclear", "no singing"? | 03 Q-03-3 | M2 (T-09) | Approve. Each fits the strip at 200 %. | T-09; ticket V21-08. |
| FD-15 | The working mark: four rising pills in the logo teal? | 03 Q-03-4, D5 | M2 (T-10) | Approve. Original shape, transform and opacity only, still under Reduce Motion. | T-10. |
| FD-16 | Approve the new and reworded sentences in 03 (marked *new* or *reworded*)? | 03 Q-03-2 | M2 | Approve. Each keeps the FA-110 voice and names the fix. | T-07 … T-12 copy. |
| FD-17 | When FreeShow comes back mid-service, may voxxa resume by itself? | 04 Q3 | M4 (T-18) | No. Hold until you answer the Resume card; FreeShow may reopen on another slide. | T-18. |
| FD-18 | Keep a Planning Center client for installs without FreeShow? | 01 Q4, 02 door D2 | M4 (T-23) | No. Remove the panel one rc after the order comes from FreeShow and passes a shadow Sunday; keep file import. | T-23; ADR-038 amendment 2, ADR-007 note. |
| FD-19 | Keep the last two installers on the booth for rollback? | 02 T3 | M5 (T-25) | Yes, in `%LOCALAPPDATA%\voxxa-rc\`. | T-25. |
| FD-20 | Which names should Windows show as "voxxa"? The file on the booth is already `voxxa.exe` (05). What reads "Voxxa" is the product name: Task Manager, the file's Properties, the Start menu, Apps & features. | 01 Q8, 02 T4 and D3, 05 Q4 | M5 (T-24) | Set `productName` to "voxxa" so every name Windows shows matches the file. Keep the identifier `com.voxxa.app` (saved choices live under it), the winget id and the program folder. 02 recommended the file name only; that change is invisible, because the file is already lower case. | T-24; 01 US-82, 02 D3 and ADR-039 follow the answer. |
| FD-21 | Should the app's own copy and window titles write "voxxa" in lower case? | 03 Q-03-5 and § 8 | M2 copy, M5 titles | Yes, with FD-20: the app says "I" when it speaks about itself (FA-110), and "voxxa" where a name stays, window titles and tray included. If you keep "Voxxa" in FD-20, keep it in the titles and tray too. | 03 § 8 rows; T-24's title lines. |
| FD-22 | Set FreeShow's Song origin to "local" (FA-121)? | 01 Q5 | M6 (T-28) | Yes. Formatted songs then survive every sync. | The weekly checklist; US-54. |
| FD-23 | Move the FreeShow API password and the Planning Center pair from WebView storage to Windows' per-user encryption (DPAPI)? | 02 T2, 05 Q1 | after M4 | Yes, after the Sunday-critical work. About 60 lines; closes "a profile copy carries the password". | A new task after T-23. |
| FD-24 | Should `/next` and `/prev` over HTTP take an optional idempotency key? | 05 Q3 | after M4 | Yes, remembered for 10 s, so a retrying Stream Deck never moves two slides. | A new small task; 05 API-41, API-42. |
| FD-25 | Sweep old set files? | 05 Q5 | after M4 | Yes, on the logs' 14-day rule, never today's newest set. | A new small task; E-01. |

## Checking what is already settled

These came up as conflicts or questions, but your own words settle them. The integrator edited the docs to match (see `00-README.md`).

| Item | Settled by | Reading |
|---|---|---|
| Page names | 2026-12-04 21:31, decision 4: "Advanced needs to open first, but call it Simple and call simple advanced." | Every on-screen label uses "Simple" for the rich page and "Advanced" for the one-column page. 01's internal "full page" and "one-line page" stay as working names only. |
| "Start Songs anyway" on a Not ready check (03 D2) | 2026-12-05 04:58: "what does good to go with a note mean? That is not good software design at all." | The check gives two answers and the button two states. A problem that does not block shows under Ready (01 US-13), so you can still start; the button never reads "anyway". Which rows block is FD-06. |
| Latency work after the GPU build waits for shadow data (02 T5) | 2026-12-04 21:31, decision 6, and the shadow Sunday rule | Milestone 3 starts after T-01 and T-02; the onset trigger and HOP 500 wait for eval numbers. |
| Re-arm after STOP needs "green" (04 F-04) | Follows the two-answer check | Re-arm needs a Ready, the same verdict Start uses; amber rows under Ready do not block it. |
