# 07 · Founder decisions: every open question in the pack, once

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the
founder 2026-12-05 20:35 UTC ("Yes to all").

**Status:** 34 answered on 2026-12-05: FD-01 … FD-08 at 06:17 UTC, FD-26 … FD-38 in the founder's answers to choices A … J,
FD-39 … FD-45 at 16:07 UTC, and FD-10, FD-18 and FD-46 … FD-49 at 20:35 UTC. Those answers also settle FD-14 and FD-17.
FD-09 … FD-25 otherwise wait for the milestone that needs them.
**Written:** 2026-12-05 (UTC) by the integrator (Opus).
**Sources:** the open questions of `01-prd.md` (Q1 … Q8), `02-trd.md` (T1 … T5), `03-uiux-and-handoff.md` (Q-03-1 … Q-03-6),
`04-app-flow.md` (1 … 5), `05-backend.md` (1 … 5) and `06-implementation-plan.md`, the conflicts between those docs, and the
founder's two answer sets of 2026-12-05 afternoon (quoted in full below).

**Numbering (amendment 1).** The rows FD-01 … FD-25 keep their numbers. The founder's answers continue from FD-26: choices
A … J are FD-26 … FD-38, the main interface FD-39 … FD-45. An earlier draft of those answers used FD-09 … FD-28, which collided
with this file; read any "FD-09 … FD-21 (08)" in a lane spec as that number plus 17, and "FD-22 … FD-28 (09)" likewise.
Pass 2 numbers T-34's four questions for you: FD-46 = Q4, FD-47 = Q5, FD-48 = Q6, FD-49 = Q13.

## Answering these

Each decision has an ID (FD-xx), the docs it came from, a recommended answer and one line on what it changes. To answer, write
"yes", "no" or your own answer beside the ID. **A blank answer means the recommendation stands.** When you answer, the next lane that
touches the named docs edits them to match and logs the change in 06's drift log.

There are **49 decisions: 34 answered, 2 more settled by those answers, and 13 still open for later milestones.** Four more
items were settled by your own words before the pack was written; they are listed last. Your reply of 20:35 UTC, which approves
amendment 1, is in [Approving amendment 1](#approving-amendment-1).

## Deciding before Milestone 1

Milestone 1's lanes (T-03 … T-06) cannot write their specs without these. **All eight were answered on 2026-12-05 at 06:17 UTC.**
The Answer column holds your words. Where they leave room, "Reading:" gives the orchestrator's reading, which the pack follows until
you correct it.

| ID | Question | From | Recommended answer | Answer (founder, 2026-12-05 06:17 UTC) | What it changes |
|---|---|---|---|---|---|
| FD-01 | Approve the Doc Pack (01 … 07), and Milestone 1's risk: "nothing moves a slide you stopped, and every start passes one check" before the page swap? | 06 | Yes. A reconnect silently clears STOP today (`commands/mod.rs:824-825`), and the swap would make the page where Space stops listening open first. The swap follows in the next rc. | "approved" | Every doc carries the approval stamp; Phase A specs for T-03 … T-06 start; T-07's spec starts beside them. |
| FD-02 | May the operator reconnect FreeShow while voxxa follows, and does a reconnect keep HOLD and STOP? | 05 Q2 | Refuse a reconnect while following ("I'm following right now. Press Off, then connect."). When Off, a reconnect keeps HOLD, STOP and the watchdog hold and forgets only the sent slide. | "yes with notification that connection was lost". As recommended, and when the FreeShow connection drops, voxxa says so at once. **Amendment 1:** the notice is a top-right flag (FD-26, FD-42), and the loss puts voxxa in Manual (FD-27). HOLD is no longer an operator control (FD-33); a reconnect keeps STOP and Manual. | T-03's acceptance; US-76; 03 S-01, S-05, S-09, the flag; 04 F-05; 05 E-02 and API-14. |
| FD-03 | What does a Stream Deck or script start (`POST /api/v1/listen/start`) do? 01 says refuse on Not ready; 03 says start on a recent Ready, else open the check (202); 04 and 05 say 409 unless a Ready since the last stop. | 01 US-14, 03 D6 and Q-03-6, 04 Q1, 05 API-47 | One rule for every way in: start only on a Ready less than 60 s old with no load, Refresh or reconnect since. Otherwise return 409 with the blocking row's sentence, and the window opens the check so the booth sees why. | "that and tell voxxa to start listening". Reading: an HTTP start runs the check; on Ready voxxa starts listening by itself; on Not ready nothing starts, the reply carries the blocking row's sentence and the window shows the check. A Ready under 60 s old with no load, Refresh or reconnect since starts at once. T-04's Phase A settles the reply codes for "check running" and "refused". **Amendment 1:** confirmed by FD-31 and FD-43; the Stream Deck's "start listening" button is this route (FD-30). | T-04; 01 US-14, US-78; 03 D6; 04 F-03; 05 API-47. |
| FD-04 | What does Space do while Songs is Off? 03 says nothing; 04 says it opens the check. | 03 S-01 keys, 04 Q2 | Nothing while Off or Stopped. Space means HOLD while Songs runs, on both pages, and the key list says so. One key keeps one meaning. | "space bar should do nothing". Reading: nothing while Songs is off; HOLD while following, as recommended. If you mean nothing at all, T-05 drops Space-as-HOLD. **Amendment 1:** FD-33 removes HOLD from every surface, so Space does nothing at all. | T-05; 01 US-12; 04's key table. |
| FD-05 | Does the tray keep a start item? | 04 Q4 (03 S-10 agrees) | Yes, labelled "Start Songs": it shows the window and opens the check. | "the tray icon can be initiate to show the status of listening, processing or singing". Reading: the tray icon itself shows the live state in four looks (off, listening, processing, singing), and the menu keeps "Start Songs", which opens the check. **Amendment 1:** the menu keeps plain labels for now and the icon must ship (FD-32). | T-05 (the menu); T-32 and US-18 (the icon); 03 S-10 owns the four looks. |
| FD-06 | Which check rows make it say Not ready? Do amber rows stay under a green Ready? | 01 Q2, 03 Q-03-1 | Not ready on anything that can make a move wrong or makes following impossible: FreeShow not answering, no songs, a set song missing, changed since the build, or over 3 lines, and a mic that delivers pure silence (US-74). Everything else, amber included, is a line under Ready. | "yes that all sounds right" | As recommended: T-04's blocking list; T-08's verdict; T-12; amends FA-62 as answered through FA-110. |
| FD-07 | The one start rule needs about 60 lines, but readiness is at 1,300 / 1,300 and wiring has 10 left. May it get its own row? | 06 | Yes: a "start gate" row for `src-tauri/src/gate/`, capped at 180 (FA-54's "× 3" on 60), through an ADR-028 amendment. No existing cap goes up. | "Yes please give it its own, Remember to give it its own row, also take into critical simulation". Reading: the gate is safety-critical, so T-04 proves it with a simulation of every way in (button, tray, Space, HTTP, re-arm after STOP) against every check state and race (double press, HTTP and window together, a reconnect or Refresh while the check runs, a stale Ready). **Amendment 1:** the ways in are now the "Start Listening" button, the tray, the Stream Deck's "start listening" (HTTP), Advanced mode's console if it offers a start (per T-35 spec), and Start Listening after STOP or Manual; Space is no longer one. | T-04's files, budget, seams and done check; 06's test plan; `scripts/loc_budget.py`. |
| FD-08 | Which hours is the booth PC closed to builds and tests? | 06 | Saturday from your prep start, and Sunday 07:00 to 13:00. Lanes check the clock before a cargo command and wait. | "always open until this is done". The booth PC has no closed hours, with one rule and no exception: no cargo during a live service, because FreeShow runs on the same 4-core PC. You approved it on 2026-12-05 at 20:35 UTC with the summary that said "The builds run one at a time on the booth PC. None run during a service." For Sunday 2026-12-06 that means no cargo from 06:00 to 13:00 America/Chicago. | 06's sequencing; `00-orchestration.md`'s cargo and install rules; 01's constraints. |

## Answering choices A … J and the main interface: FD-26 … FD-45

You gave these answers on the afternoon of 2026-12-05. The first set answers choices A … J from the M1 and M2 Phase A specs; the
second confirms the orchestrator's readings of the first, with changes, and describes the main interface. Where the second set
changes a reading of the first, the second wins.

### Your words, verbatim: choices A … J

> A - there should be notification flags at the top right corner for things like this, say something like lost connection to FreeShow, or Presenter, or ProPresenter or whatever they are using
> B - voxxa just transitions to manual mode with flag notification at top right, with an option to start listening again on current Advanced interface
> C - Make it a little more official like, no audio source detected yet
> D - There should be a notification flag at top right saying 'audio input source changed'
> E - The stream deck at this point should only have buttons in Companion created for manually toggle to next slide, manually toggle to previously slide, manually toggle to blank slide, or start listening mode again.
> F - I am not sure what you mean by guide, but yes all technical checks are the same
> G - fair enough but make sure to add those in
> H - We don't need 2, either HOLD or STOP, which I think STOP is more straightforward, and the user will need to engage the Listen button again for voxxa to pick back up
> I - This seems to be a diagnostic capture tool for vooxa which is great, but it doesn't need to be at the bottom of the main interface. Add it into settings, and we will update documentation to show where to collect this for support team.
> J - replace with simply 'Following' or 'Listening' or 'Holding (no signal)', or 'Holding (interpreting signal)'
> - I want to emphasize that voxxa needs to treat the entire set of slides as one song, even though it is organized meaningfully to the user up top. Focus on make the transitions as fast as possible. Also, we need to go back to the original transition fade between slides, it is a little offputting when they change that fast on animation... but that shouldn't matter at all if voxxa gets to the next slide on time, responding within a second at longest upon hearing and interpreting input.

### Your words, verbatim: the main interface (2026-12-05 16:07 UTC)

> MAIN_INT.png - that is what the main interface needs to look like as soon as I open voxxa. Instead of set-up guide, it should show set-up, which will take you back to original menu to select Songs or Songs + Scripture, and import from Planning Center, it should ask if Presentation software and audio input detected is the correct one and give them an option to change it. The link labeled 'Simple Mode' in the picture will be advanced mode, which is basically this interface but hotkeys laid out, and a small terminal space to send cli commands to voxxa in order to reset, detect a different audio source, etc. Update all of this in documentation as well please . 2. We really should have it try to auto-recover eventually, but at a minimum please send the top right notification that voxxa lost connection and explain why. be as verbose as possible while still being human readable. 3. That's right, that is basically the point of the stream deck.4. Yes, that is good, just make it very clear that the user is driving now, and keep the listen button close by in the interface so that they are able to get back to voxxa listening as quickly as possible if they need to.

The screenshot you named shows licensed lyrics on its slide cards, so the pack never reproduces it. 03 S-01 works from a description
in words that carries no lyric and no song title.

### What each answer decides

"Reading:" marks the orchestrator's reading where your words leave room. FD-39 … FD-44 confirm or replace the readings of FD-27,
FD-30, FD-33 and FD-42 as noted.

| ID | Your answer | Decision the pack follows | What it changes |
|---|---|---|---|
| FD-26 | A | Notification flags sit at the top right of the window. A lost presentation app raises a flag that names the app in use, for example "Lost connection to FreeShow" (or Presenter, or ProPresenter). | New T-33 (flags); T-03; 03 S-11; US-19. |
| FD-27 | B | A hand move, or a lost connection, puts voxxa in **Manual**: it stops moving slides, raises a top-right flag, and offers "Start Listening" to pick back up. Reading, confirmed by FD-39: "current Advanced interface" is the main interface, the page voxxa opens on. Note (orchestrator, 2026-12-05): a slide change, a show change or a clear made in FreeShow itself is a hand move too; voxxa goes to Manual with the `manual` flag, cause Moved, within about 1 s (T-06, through T-03's probe; a check at send time is the backstop), and Start Listening re-anchors on FreeShow's current slide before the first move (T-05). Specced in T-06 (84b95ee: the probe and the backstop) and T-05 (cb31b5a § 3.8: the re-anchor through T-06's `Baseline`). Today's build (a90d1dc) does not notice such a move: its next move in the same song puts its own slide back, and after a move to another song every later move fails with `OTHER_SONG`. | US-77; T-06, T-33, T-07, T-05; 04 F-04, F-05. |
| FD-28 | C | The no-audio text reads "No audio source detected yet". | US-73; T-06. |
| FD-29 | D | Changing the mic raises the flag "Audio input source changed". The change still voids Ready, so the next start runs the full check. | US-19; T-04, T-33. |
| FD-30 | E | The Stream Deck (Companion) page has four buttons only: next slide, previous slide, blank slide, start listening. This reverses FA-59 ("not now"). Reading, confirmed by FD-43: the buttons call voxxa's local HTTP API, so voxxa sees a hand move and goes to Manual, and "start listening" runs the same check as the window. | US-78; T-04, T-05. |
| FD-31 | F | Every way to start runs the same technical checks. | US-14; T-04, T-05. |
| FD-32 | G | The tray keeps plain labels for now, and the listening / processing / singing status icon (FD-05, T-32) must ship. | US-18; T-05, T-32. |
| FD-33 | H | One operator control: STOP. HOLD goes from every surface (the button, F15, Space, and the HTTP routes, which T-04 removes). STOP keeps its button and F20, and puts voxxa in Manual. After STOP, "Start Listening" picks voxxa back up, through the same check. The automatic holds stay as statuses (FD-35). The 08 reading "the button keeps the name Listen" is replaced by FD-44. | US-71, US-12, US-75; T-03, T-05, T-06, T-07, T-09. |
| FD-34 | I | Call for help (the diagnostic capture) moves into Settings, off the main interface. Support documentation will say where to find it. | US-10; 03 S-07, S-09; T-07. |
| FD-35 | J | Status words: "Following", "Listening", "Holding (no signal)", "Holding (interpreting signal)". Reading, confirmed by FD-44: after STOP, a hand move or a lost connection the status reads "Manual". Which watchdog reasons map to which "Holding" word is per T-09 spec. | US-17; T-03, T-05, T-06, T-07, T-09, T-33. |
| FD-36 | (closing note) | voxxa matches the whole set of slides as one song; the song grouping stays as the display order the user sees at the top. | US-27; new T-34 in M3. |
| FD-37 | (closing note) | Speed comes first: the slide changes within one second of voxxa hearing and interpreting the input (FA-104). Milestone 3 moves ahead of Milestone 2, after Milestone 1. | 06 sequencing; settles FD-10 at 1.0 s (confirmed 20:35 UTC). Measured from 2026-12-07 (G-0017 item 6, "first two words, always"; T-06 Phase B): from the moment the singer begins the first two words of the new line to the slide on the output, reporting the mean, the 95th percentile and the worst case; 0.8 s mean target, 1.0 s max tracked, not a gate. |
| FD-38 | (closing note) | FreeShow's original 500 ms text fade is back. Done on the booth 2026-12-05 by the orchestrator: text fade 100 ms → 500 ms sine (FA-57), with FreeShow closed and a backup of its settings kept. Set to 100 ms on 2026-12-04 between 16:37 and 22:54. Round 2 credited it to founder decision 1 (21:31); not confirmed. | US-55; the weekly checklist (T-28). No voxxa code. |
| FD-39 | 1 | The described main interface is the page voxxa opens on (03 S-01). | US-10; T-07. |
| FD-40 | 1 | The "Set-up guide" link becomes "Set-up". Set-up returns to the first menu (Songs, or Songs + Scripture), offers the import from Planning Center, shows the presentation software and the audio input voxxa detected, asks whether each is correct, and offers to change either. It never makes the user pair Planning Center again. Every start after Set-up still runs the same check (FD-31). | US-47; new T-36; T-07; 03 S-06. |
| FD-41 | 1 | The "Simple mode" link becomes "Advanced mode". **Advanced mode** is the main interface with the hotkeys laid out and a small console for typing voxxa commands, such as reset and detect a different audio source. Orchestrator call: the console takes only a fixed list of voxxa's own commands, never a system shell, and logs every command it runs. Reading, confirmed 20:35 UTC: today's one-column page retires; the main interface keeps the name "Simple", so Advanced mode links back with "Simple mode". | US-11; new T-35; T-07; 03 S-03. |
| FD-42 | 2 | For now voxxa never restarts itself after a lost connection; automatic recovery is a later ticket. At minimum the top-right flag says voxxa lost the connection and explains why, as fully as it can while staying easy to read: what happened, the likely cause (closed, frozen or not answering, password refused, port changed), what voxxa did ("stopped moving slides; you're driving"), and what to do next. | US-76; T-03, T-33; new T-37 (auto-recover ticket). |
| FD-43 | 3 | The four Stream Deck buttons go through voxxa. | US-78; T-04, T-05. |
| FD-44 | 4 | In Manual it is unmistakable that the user is driving: the status line and the flag both say so. The start button stays right beside the slide controls (◀ Start Listening ▶), so one press gets voxxa listening again. Orchestrator call: the button reads "Start Listening", as in the screenshot; "the Listen button" is your name for it. | US-77; T-05, T-06, T-07, T-33. |
| FD-45 | 1 | Update the documentation. The Doc Pack is updated now (this amendment). User-facing docs (Call for help in Settings, Set-up, Advanced mode) are written with the release that ships each change, so they never describe something not yet installed. | This amendment; each task's done check. |

### Conflicts amendment 1 found, and how the pack resolves them

| Conflict | Before | Now | Still open? |
|---|---|---|---|
| The FD IDs | the first drafts of your answers used FD-09 … FD-28, the numbers of this file's open rows | your answers are FD-26 … FD-45; FD-09 … FD-25 keep their rows | no |
| HOLD | an operator control on Space, F15, the Run card and HTTP (US-71, FD-04 reading) | gone as a control (FD-33); STOP is the one control; holds stay as automatic statuses. T-04 removes `/pause`, `/resume`, `/panic` and `/listen/stop` (each answers 404); `GET /state` stays read-only. T-05 deletes the operator-HOLD machine, keeps the watchdog hold, and lets the re-arm (code 4) clear it on Ready | no (settled 2026-12-05) |
| What STOP does | holds for the rest of the service; re-arm needs Off, a check, then Songs | puts voxxa in Manual; "Start Listening" picks back up through the check | no |
| The start button's name | "Start Songs" (03, 04), "Listen" (08 reading) | "Start Listening" (FD-44) | no |
| Advanced | the one-column page with the slide keys | the main interface plus the hotkeys and a command console; the one-column page retires (FD-41 reading, confirmed 20:35 UTC) | no: the console's commands were approved 20:35 UTC (help, status, audio, reconnect, reset, clear, off; per T-35 spec) |
| "Set-up guide" | the four-step first-run guide | "Set-up", the first menu with the detected app and input (FD-40) | what stays of the old guide: per T-36 spec |
| Call for help | on both pages (T-07) | in Settings only (FD-34) | no |
| A lost FreeShow | hold, a red sentence, the Resume card before any move (US-76, F-05) | Manual with a verbose top-right flag; voxxa never restarts itself (FD-27, FD-42) | auto-recover: T-37 |
| The tray menu | "Start Songs" (FD-05 reading) | plain labels for now (FD-32); the exact text per T-05 spec | the label text |
| Planning Center | FD-18 recommends retiring the panel (T-23, US-33): the order comes from FreeShow's project, so voxxa drops its own Planning Center call | Set-up offers "import from Planning Center" (FD-40). **Answered 20:35 UTC (FD-18):** keep the import in Set-up and move the one-time pairing (the app id and secret) to Settings, so nobody pairs again; T-23 retires only the old panel | no |
| The stage strip's words | FD-14's "slow", "no sound", "unclear", "no singing" | FD-35's status words; the stage strip shortens the two "Holding" words (see the length row) | no (FD-14 settled) |
| Resuming by itself | FD-17 asked it | FD-42: no, for now | no (FD-17 settled) |
| A manual move before speech | US-73: no blank, "Hearing nothing yet" | a hand move means Manual (FD-27); the no-audio text is "No audio source detected yet" (FD-28) | no |
| The on-time bar | FD-10: judge at 1.5 s until the GPU build | FD-37 sets one second as the goal. FD-10 is settled by FD-37 (the 1 s bar): the reports judge at 1.0 s and show 1.5 s as a second column | no (confirmed 20:35 UTC) |
| Which page opens | "Simple" (the rich page) every launch | the same page, now described in full (FD-39) | FD-09 stays open (remembering the last page) |
| Planning Center in 01's non-goals | "No voxxa call to Planning Center" | Set-up keeps the import (FD-40); 01 now says "no new call" and points at FD-18 | no (FD-18 answered 20:35 UTC) |
| The song chips | 03: the strip wraps and never scrolls sideways | your screen shows one row that scrolls sideways (FD-39); 03 follows the screen, and the "never scrolls sideways" line is gone | no |
| The hearing line | 01 US-73: "Hearing nothing yet" | "No audio source detected yet" (FD-28) is the no-audio text, shown on the main interface until a voice is heard. "Hearing: Waiting for audio…" in your screen is today's text; T-07 carries the change (b252f1f) | no |
| The stage strip's length | V21-08: each word 6–10 characters, so it fits the stage strip at 200 % | "Holding (interpreting signal)" is 29 characters. The main interface and Advanced mode use your full words; the stage strip shows "Holding" with no parenthetical, so it keeps V21-08's limit (orchestrator call; it stands, 20:35 UTC) | no |
| The Stream Deck if voxxa stops | the buttons sent keys (FA-59 "not now") | the four buttons go through voxxa (FD-43), so they do nothing if voxxa is down. A known risk of FD-43: the operator then drives in FreeShow directly. A "FreeShow direct" Companion fallback page is a later option, not planned | no (known risk; the call stands, 20:35 UTC) |
| Listening in Manual | STOP kept listening and logging ("I'll keep listening and logging") | voxxa keeps listening, aligning and logging in Manual: the mic and the session log stay open, which is what lets Start Listening hand back within the 1 s goal (orchestrator, 2026-12-05). T-04 spec § 3.7 relies on it: the re-arm in Manual takes no second mic capture and opens no new log | no (settled) |
| The flag event's API id | the UI lane proposed API-48 | API-48 is already `POST /api/v1/listen/stop` in 05; the flag event takes API-37 (05) | no |

## Deciding for Milestone 3 (T-34's questions)

T-34's spec (`refine/t34-one-song`, 9acc8b0, § 11) asked thirteen questions. The orchestrator accepted nine as recommended; these
four were in your summary, and you answered yes to each at 20:35 UTC.

| ID | T-34 | Question | Answer (founder, 2026-12-05 20:35 UTC: yes, as recommended) | What it changes |
|---|---|---|---|---|
| FD-46 | Q4 | Keep the 5 s silence blank between songs? | Keep. T-34 changes matching only; what the room sees during talk and prayer changes only with shadow data. | US-27; T-34. |
| FD-47 | Q5 | Does the stage window's NEXT show the next song's first line at a song's last slide, with "(End of song)" only at the set's end? | Yes. It then matches the main window's NEXT card; no copy changes. | US-27; 03 S-05; T-34. |
| FD-48 | Q6 | Do ◀ and ▶ cross songs too (▶ at a song's last slide goes to the next song; ◀ at its first slide goes back)? | Yes, in T-34. Today ▶ at a song's end sends a raw key, so voxxa and FreeShow disagree. If the conductor row has no room, T-34 stops and reports. | US-27; T-34's budget and tests. |
| FD-49 | Q13 | Move T-30, the onset trigger, from Milestone 6 into Milestone 3, after T-14 and T-16? | Yes. Words alone stop at ~1.6 … 1.9 s; one second needs an onset-fired move. T-30 ships off by default until shadow-Sunday data. | 06 M3, M6, T-30. |

## Approving amendment 1

On 2026-12-05 the orchestrator sent you a one-page summary of where the specs landed: eight questions, each with a
recommendation, and a list of calls you could overrule. It asked you to reply "yes to all" or to name the numbers to change. Your
reply, verbatim, at 20:35 UTC:

> Yes to all

The reply approves amendment 1 (FD-26 … FD-49) and settles each question as recommended.

| Summary question | Decision | Rows it settles | What it changes |
|---|---|---|---|
| 1. Start building the safety work (Milestone 1) now? | Yes. Milestone 1's Phase B starts with T-33. | Milestone 1's start | 06 M1 |
| 2. Planning Center | Keep the import from Planning Center in Set-up, and move the one-time pairing (app id and secret) into Settings, so nobody pairs again. | FD-18, against FD-40 | T-23 re-scoped, no longer held; US-33; 01 non-goals and Q4; 03 S-06; 04 F-12, F-13; 05 E-04 |
| 3. Retire the one-column page | Yes. Advanced mode replaces it. | FD-41's reading | T-07, T-35; 03 S-03 |
| 4. The onset trigger | T-30 moves into Milestone 3, after T-14 and T-16, off by default until shadow-Sunday data. | FD-49 | 06 M3, M6, T-30 |
| 5. One-song details | Keep the 5 s blank between songs; at a song's end the NEXT preview shows the next song's first slide; ◀ and ▶ move across songs. | FD-46, FD-47, FD-48 | T-34; US-27; 03 S-05 |
| 6. Advanced mode's console commands | Approved: help, status, audio (list the inputs, or pick one), reconnect, reset, clear, off. `reset` stops listening and reloads the set from FreeShow, and is refused while voxxa is following. | the console row in the conflicts table | T-35 |
| 7. "On time" in the Sunday reports | Within 1 s, replacing 1.5 s; 1.5 s stays as a second column. | FD-10, through FD-37 | T-01, T-29 report columns; 01 Q3 |
| 8. The flag wording | Approved as written in T-33 spec § 5 (caf3000). | the flag text of FD-26, FD-29, FD-42 and FD-44 | T-33 |

The reply also leaves standing each call the summary said you could overrule:

- The tray's "Turn off voxxa" works without asking, because a question box cannot appear from the tray. The Off button in
  Advanced mode and the console's `off` still ask "Keep voxxa on?" first.
- The main interface has no Off. Off lives in Advanced mode, the console and the tray.
- The stage window shows "Holding", with no parenthetical.
- The four Stream Deck buttons go through voxxa, so they stop working if voxxa is down; the operator then drives in FreeShow.
- Companion reads voxxa's status (`GET /state`, API-40) to light its buttons. It gets no extra buttons.
- The header keeps a steady two-line height whenever voxxa is on, so the long status words never push Start Listening down.
- "Lost connection to Presenter" needs a separate process check, because Presenter has no API. It is a later ticket.
- Automatic recovery after a lost connection is T-37.
- A slide, show or blank change made in FreeShow is a hand move and puts voxxa in Manual (FD-27's note).

The summary also said "The builds run one at a time on the booth PC. None run during a service." Your approval settles the rule
beside FD-08: no cargo during a live service, with no exception. For Sunday 2026-12-06 that means no cargo from 06:00 to 13:00
America/Chicago.

It also asked whether you remember who set FreeShow's text fade to 100 ms. The reply does not say, so FD-38's source
stays "not confirmed".

## Deciding later

Each row names the milestone that needs the answer. Amendment 1 marks the four that your answers settled (FD-14 and FD-17 in the
afternoon, FD-10 and FD-18 at 20:35 UTC) and updates the rows they touch.

| ID | Question | From | Needed by | Recommended answer | What it changes |
|---|---|---|---|---|---|
| FD-09 | Should voxxa remember which page was open last? | 01 Q1 | M2 (T-07) | No. Open "Simple" (the main interface, FD-39) every launch, as you asked. | T-07's launch test. |
| FD-10 | The on-time bar for G2: 1.0 s or 1.5 s? | 01 Q3 | M0 report (T-01) | **Settled by FD-37 (the 1 s bar), confirmed 2026-12-05 20:35 UTC.** The Sunday reports judge G2 at 1.0 s and show 1.5 s as a second column. | T-01, T-29 report columns; when T-30 starts. |
| FD-11 | Ship the GPU recogniser in the installer? | 02 T1, door D1 | M3 (T-14) | Yes, once V24-01 … V24-05 pass on the booth, with CPU Tiny as the automatic fallback. | T-14; ADR-021 amendment 3. |
| FD-12 | Should STOP and Manual survive a restart? (Amendment 1: HOLD is no longer an operator control, FD-33.) | 01 Q6 | M4 (T-20) | Yes. A restart during Manual reopens in Manual. One small file (E-17). | T-20; E-17. |
| FD-13 | Resume today, reopen past Sundays, and offer to resume after a crash? | 01 Q7, 04 Q5 | M4 (T-20, T-21) | Both. Today resumes from FreeShow's live slide, offered as one status sentence with no auto-start; past Sundays are a read-only list of 8. | T-20, T-21; E-16. |
| FD-14 | The stage reason words: "slow", "no sound", "unclear", "no singing"? | 03 Q-03-3 | M2 (T-09) | **Settled by FD-35:** the stage strip uses the status words "Following", "Listening", "Holding (no signal)", "Holding (interpreting signal)", "Manual", per T-09 spec. | T-09; ticket V21-08. |
| FD-15 | The working mark: four rising pills in the logo teal? | 03 Q-03-4, D5 | M2 (T-10) | Approve. Original shape, transform and opacity only, still under Reduce Motion. | T-10. |
| FD-16 | Approve the new and reworded sentences in 03 (marked *new* or *reworded*)? | 03 Q-03-2 | M2 | Approve. Each keeps the FA-110 voice and names the fix. | T-07 … T-12, T-33 copy. |
| FD-17 | When FreeShow comes back mid-service, may voxxa resume by itself? | 04 Q3 | M4 (T-18) | **Settled by FD-42:** no, for now; voxxa stays in Manual until "Start Listening". Automatic recovery is T-37. | T-18, T-37. |
| FD-18 | Keep a Planning Center client for installs without FreeShow? | 01 Q4, 02 door D2 | M4 (T-23) | **Answered 2026-12-05 20:35 UTC: keep the import in Set-up.** It uses the saved pair; the one-time pairing (app id and secret) moves into Settings, so nobody pairs again; the Planning Center fields leave the main interface. The original recommendation (retire the panel, because the order comes from FreeShow's project, T-17) gives way to FD-40. | T-23 re-scoped, no longer held; US-33; ADR-038 amendment 2, ADR-007 note. |
| FD-19 | Keep the last two installers on the booth for rollback? | 02 T3 | M5 (T-25) | Yes, in `%LOCALAPPDATA%\voxxa-rc\`. | T-25. |
| FD-20 | Which names should Windows show as "voxxa"? The file on the booth is already `voxxa.exe` (05). What reads "Voxxa" is the product name: Task Manager, the file's Properties, the Start menu, Apps & features. | 01 Q8, 02 T4 and D3, 05 Q4 | M5 (T-24) | Set `productName` to "voxxa" so every name Windows shows matches the file. Keep the identifier `com.voxxa.app` (saved choices live under it), the winget id and the program folder. 02 recommended the file name only; that change is invisible, because the file is already lower case. | T-24; 01 US-82, 02 D3 and ADR-039 follow the answer. |
| FD-21 | Should the app's own copy and window titles write "voxxa" in lower case? | 03 Q-03-5 and § 8 | M2 copy, M5 titles | Yes, with FD-20: the app says "I" when it speaks about itself (FA-110), and "voxxa" where a name stays, window titles and tray included. If you keep "Voxxa" in FD-20, keep it in the titles and tray too. Your own labels ("Set-up", "Advanced mode", "Simple mode", "Start Listening") stay exactly as you wrote them. | 03 § 8 rows; T-24's title lines. |
| FD-22 | Set FreeShow's Song origin to "local" (FA-121)? | 01 Q5 | M6 (T-28) | Yes. Formatted songs then survive every sync. | The weekly checklist; US-54. |
| FD-23 | Move the FreeShow API password and the Planning Center pair from WebView storage to Windows' per-user encryption (DPAPI)? | 02 T2, 05 Q1 | after M4 | Yes, after the Sunday-critical work. About 60 lines; closes "a profile copy carries the password". | A new task after T-23. |
| FD-24 | Should `/next` and `/prev` over HTTP take an optional idempotency key? | 05 Q3 | after M4 | Yes, remembered for 10 s, so a retrying Stream Deck never moves two slides. Amendment 1: the Stream Deck now sends these (FD-30), so this matters sooner; consider it with T-05. | A new small task; 05 API-41, API-42. |
| FD-25 | Sweep old set files? | 05 Q5 | after M4 | Yes, on the logs' 14-day rule, never today's newest set. | A new small task; E-01. |

## Checking what is already settled

These came up as conflicts or questions, but your own words settle them. The integrator edited the docs to match (see `00-README.md`).

| Item | Settled by | Reading |
|---|---|---|
| Page names | 2026-12-04 21:31, decision 4: "Advanced needs to open first, but call it Simple and call simple advanced." | The main interface is "Simple"; its link to the other page reads "Advanced mode", and Advanced mode links back with "Simple mode" (FD-41). 01's internal "full page" stays as a working name only. |
| "Start Songs anyway" on a Not ready check (03 D2) | 2026-12-05 04:58: "what does good to go with a note mean? That is not good software design at all." | The check gives two answers and the button two states. A problem that does not block shows under Ready (01 US-13), so you can still start; the button never reads "anyway". Which rows block is FD-06. |
| Latency work after the GPU build waits for shadow data (02 T5) | 2026-12-04 21:31, decision 6, and the shadow Sunday rule | Milestone 3 starts after T-01 and T-02; the onset trigger and HOP 500 wait for eval numbers. FD-37 moves Milestone 3 ahead of Milestone 2, not ahead of the shadow data. |
| Re-arm after STOP needs "green" (04 F-04) | Follows the two-answer check | "Start Listening" after STOP needs a Ready, the same verdict every start uses (FD-31). |
