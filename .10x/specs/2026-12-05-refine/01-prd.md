# 01 · Product requirements: refining voxxa into one Sunday tool

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).**

**Status:** Approved (the Pre-Code Gate passed). **Approved:** 2026-12-05 06:17 UTC by the founder (FD-01).
**Written:** 2026-12-05 by refine-prd-trd (Opus), read-only on the repo mirror `C:\dev\voxxa-newton` at `main` d73532c (rc.10).
**Doc pack:** this file → `02-trd.md` → `03-uiux-and-handoff.md` (S-xx) → `04-app-flow.md` (F-xx) → `05-backend.md` (E-xx, API-xx) →
`06-implementation-plan.md` (T-xx). This doc owns the US-xx text. IDs owned by other docs are final as of the integration (2026-12-05, `00-README.md`).

## Reading this document

This PRD says what the refinement must deliver and why. It does not say how. Read it in order:

1. [Understanding the problem](#understanding-the-problem): the founder's words and what is wrong today.
2. [Knowing who uses voxxa](#knowing-who-uses-voxxa): three personas.
3. [Measuring success](#measuring-success): the numbers the work is judged by.
4. [Scoping the work](#scoping-the-work): Must, Should, Could, and the non-goals.
5. [Reading the user stories](#reading-the-user-stories): US-10 … US-89 by area, each with Given/When/Then and a failure case.
6. [Answering the open questions](#answering-the-open-questions): each with a recommended answer.

Two page names change in this refinement, and the old names collide with the new ones. This doc uses two neutral names:

| This doc says | Label in the app after the refinement | What it is today |
|---|---|---|
| **the full page** | "Simple" | the old operator window, `#app` in `index.html:11`, labelled "Advanced" |
| **the one-line page** | "Advanced" | the one-column page in `src/simple/` (`simple.js:16-30`), labelled "Simple" |

The swap is the founder's decision 4 of 2026-12-04 21:31 ("Advanced needs to open first, but call it Simple and call simple advanced.").
This doc does not reopen it.

## Understanding the problem

### What the founder said

On 2026-12-04, voxxa followed a live song on the booth for the first time: 480 s, 245 speech events, 26 slide moves in FreeShow, 0 wrong
moves, 0 holds once the watchdog limits were widened (FA-127). The founder: "it works." This refinement makes it one tool a
volunteer can trust without the founder at the PC.

The founder's words, verbatim, that set the scope:

- 2026-12-05 04:58, after testing rc.10 on the booth: "the Advanced GUI is not the default one like I asked you to do ... this menu is not
  meaningful at all and not really helpful. There is no way for the user to navigate this. It just needs to stay on advanced interface
  unless we want to move to simple and have hotkeys listed for slide changes ... it lags a bit more actually than it did before ... what
  does good to go with a note mean? That is not good software design at all."
- 2026-12-04: "Advanced needs to open first, but call it Simple and call simple advanced." "Do what you can now to get it to 1 second."
- 2026-12-04, on shadow Sunday 2026-12-06: "collect data and watch how presenter slides are moved, but don't modify the software for this
  in any way."
- 2026-12-04: "I don't want to have to plug in the planning center API and secret over and over again." "Is it possible for voxxa to save
  previous sessions ... it should only be looking to exactly what FreeShow has ... in the event that we add a tag or customize the lyrics."
- 2026-12-05 05:05: "it would be great to change original name of executable from Voxxa to voxxa. Also, let's develop a clean animation
  style similar to the loading for Discord but in our own css animation."

### What is wrong today, with evidence

| # | Problem | Evidence |
|---|---|---|
| P1 | The app opens on the one-line page. The founder wants the full page. | `index.html:11` ships `#app` hidden; `simple.js:16-30` inserts the one-line page in front of it. ADR-017 § 3 says "The app always opens in Simple mode; it does not remember Advanced." |
| P2 | The check page shows a verdict before it has a result. | The screenshot `seris1.png` shows "Good to go, with a note" over six grey rows with no sentences. Cause: before the first answer, `health.js:41` passes `[]`, every row becomes grey with an empty sentence (`logic.js:101`), and grey ranks as amber (`logic.js:106`). The page names a note that does not exist. |
| P3 | The check page is a separate overlay with one way out ("Not now"). | `health.js:27`, `health.js:129`; the founder: "There is no way for the user to navigate this." |
| P4 | The full page has no check gate. Its Listen button and the Space key start listening directly. | `main.js:725-727` (`toggleListening`), `main.js:1623-1626`; ADR-034 § 4 says "Start Songs on the page is the one way on". |
| P5 | Space means two things. | On the one-line page Space is HOLD while Songs runs (`run.js:125-133`); on the full page Space starts and stops listening (`main.js:1623-1626`), and the full page's help still lists that (`main.js:1659`). |
| P6 | Slides change about 2 to 4 s after the singer, against a 1 s requirement (FA-104). | rc.10's check page reads "My passes take 7.9 s on this PC" (`seris.png`); CPU Tiny passes measure 2.25 s median, 2.46 s p95 after the decoder settings (V22 review, `status.md:62`). The estimated lag on CPU Tiny is about 4.3 s (V24 bake-off, inferred). The founder says rc.10 lags more than rc.9; the cause is not yet known. |
| P7 | The service order still needs the Planning Center client and its credentials in voxxa. | The pair is saved since V22 (`main.js:129-131`, key `voxxa.pcoForm`), but FA-131 says the panel "goes away when the order comes from FreeShow". FreeShow already holds the order (FA-115). |
| P8 | A change made in FreeShow during the service (a tag, a custom lyric) is not seen until someone presses Check. | Songs re-slices only at arm time (V22, `setsource::at_songs_app`); between songs nothing compares (strategy reader, "Mid-service tag: nothing detects it"). |
| P9 | A restart or an Off/Songs pair does not put the follower on the slide FreeShow is showing. | No re-anchor exists in Rust (`grep reanchor src-tauri/src` finds nothing, ADR-031 amendment 3 unbuilt). V22 keeps the conductor's own position across Off/Songs (`Conductor::resume`), which is wrong if the operator moved slides during Off. |
| P10 | Every Songs press opens a new log file; one Sunday is scattered across several. | `session/mod.rs` opens `session-YYYYMMDD-HHMM[-N].jsonl` with `create_new(true)` per Songs press (strategy reader Q1b). |
| P11 | Waits show nothing that says "working". | The model load at launch, Refresh from FreeShow and the check run show no progress mark (the founder's 05:05 ask). |
| P12 | The executable's display name reads "Voxxa"; the founder wants "voxxa". | `tauri.conf.json` `productName` is "Voxxa". tauri-build 2.7.4 copies it into the PE `ProductName` and `FileDescription` (`tauri-build-2.7.4/src/lib.rs:833-853`). The file on the booth is already `voxxa.exe` (directory listing of `%LOCALAPPDATA%\Voxxa`, 2026-12-05). |

## Knowing who uses voxxa

### The booth operator (Sunday)

- **Context:** sits at the booth PC (4 cores, 16 GB, GTX 960 with 2 GB) during the service. The voxxa window is 420 × 600 px beside
  FreeShow. Looks at it for one or two seconds at a time from about one metre. Has a pedal or Stream Deck sending F13, F14, F15 and F20.
  Runs slides twice a month; may be a teenager or a retiree.
- **Job:** keep the lyrics on screen in time with the singers, with voxxa doing the moves and the operator stepping in only when voxxa is
  wrong or unsure.
- **Fears:** a wrong slide on the big screen, a blank screen mid-song, a control that does something unexpected.

### The tech lead (Wednesday and Saturday)

- **Context:** at the same PC on a weekday. Runs the weekly routine: LighthouseSync pulls the plan media into Planning Center (Wednesday
  08:45), FreeShow's "Sync now" is pressed by hand (auto sync is off since 2026-12-04 22:40), FreeShow is closed, the formatter cuts songs
  to 3-line slides, FreeShow reopens. On Saturday opens voxxa, loads the set from FreeShow, and runs the check.
- **Job:** make sure Sunday's set in FreeShow is the set voxxa follows, and that the check says Ready.
- **Fears:** a Saturday-night plan change nobody synced; a song that grew a tag after the check.

### The founder (builder)

- **Context:** builds on the same PC that runs the booth (FA-92: "This machine; no second machine"). Reads session logs and service
  reports. Decides when an rc goes on the booth.
- **Job:** see, per Sunday, how many moves were right and on time, and what to fix next. Install an rc and roll it back if it misbehaves.
- **Fears:** a build that passes CI and lags at the booth; numbers that look good because nobody checked them.

## Measuring success

Each goal has a number, a source of truth, and a measurement. "Scored against tapped truth" means a person taps the moment each slide
should change while replaying the recording; `voxxa-eval` compares voxxa's moves to the taps (shadow runbook, evening steps).

| ID | Goal | Measure | Target | Source |
|---|---|---|---|---|
| M1 | Slides change fast (FA-104) | Median and p90 delay from the first sung word of a segment to the slide visible, non-song-start occurrences, scored against tapped truth | Median ≤ 1.0 s, p90 ≤ 1.5 s. Interim after the GPU build: median ≤ 2.0 s | FA-104; TELOS C1 |
| M2 | Slides are right (G2, "Correct") | Recall, wrong moves, lyrics hidden mid-song, lyrics shown during talk, per Sunday | Recall ≥ 0.95; ≤ 1 wrong move per 10 songs; 0 hidden mid-song; 0 shown during talk | ADR-022 § 1 |
| M3 | Slides are on time (G2, "On time") | Share of non-song-start occurrences shown within the bar after the first sung word | ≥ 95 %. Bar: 1.0 s (see open question Q3) | ADR-022 § 1; TELOS G2 |
| M4 | voxxa runs without a minder (G3) | Green Sundays, occurrences, volunteers who passed the minder card | 4 green Sundays, 300 occurrences, 2 volunteers, by 2027-03-28 | TELOS G3; ADR-034 (gate 2) |
| M5 | First step toward G3 (gate 1) | Scored shadow Sundays meeting M2 | 2, then Songs runs with a minder | ADR-022 § 3; ADR-034:53 |
| M6 | The operator starts a service fast | Time and presses from launch to "following" with FreeShow open and today's set built | ≤ 60 s and ≤ 2 presses (Start, then nothing else) | new |
| M7 | The check answers clearly | Time to a Ready or Not ready verdict; share of verdicts a cold user explains correctly | ≤ 5 s on the booth; 2 of 2 volunteers explain it in the cold-user test | new; Ship Audit row 21 |
| M8 | Override is instant | Press of HOLD, STOP, Next or Back to a visible change | ≤ 100 ms acknowledged in the window; FreeShow moves within the FreeShow call budget (`02-trd.md` § Latency) | ADR-022 strategy fail-safe rule |
| M9 | The prep is short | Tech lead's weekly routine, Wednesday plus Saturday | ≤ 15 min total, no step that needs the founder | new |

## Scoping the work

### Must (this refinement does not ship without these)

| Area | Must |
|---|---|
| A1 interface | US-10 full page first, US-11 page switch with the hotkey list, US-12 one key map, US-13 two-state check, US-14 the check folded into Start on both pages, US-15 loading and working motion |
| A2 latency | US-20 lag measured per move, US-21 the GPU recogniser with a CPU fallback, US-22 the rc.10 lag explained |
| A3 FreeShow as the source | US-30 order from FreeShow, US-31 FreeShow edits followed, US-32 a missing song never targeted |
| A4 persistence | US-40 Planning Center pair entered once (shipped, verify), US-41 restart reopens today's set (shipped, verify), US-42 Off/Songs keeps the slide (shipped, verify), US-43 re-anchor from FreeShow at Start |
| A5 FreeShow prep | US-50 the weekly routine as one checklist, US-51 3-line slides checked |
| A6 evidence | US-60 shadow Sunday observed read-only, US-61 scored against tapped truth, US-62 numbers-only logs with each move's fate |
| A7 safety | US-70 FA-102 bounds, US-71 HOLD and STOP, US-72 holds name their reason and clear themselves, US-74 a silent input is named, US-76 a lost FreeShow said at once and a reconnect that keeps HOLD and STOP (FD-02) |
| A8 install and booth ops | US-80 rc install verified, US-81 rollback, US-82 the lower-case executable name |

### Should

US-16 full page readable at 420 × 600, US-17 hold reason on the full page, US-18 the tray icon shows the live state (FD-05), US-23 live pass time, US-33 Planning Center panel retired,
US-34 mid-service change asked about, US-44 restart mid-service resumes, US-45 one record per service day, US-46 saved choices survive
updates, US-52 rotation show checked, US-63 service report, US-73 "no speech yet" never blanks, US-75 red strip on the full page, US-83
startup within 20 s, US-84 quiet updater.

### Could

US-24 phrase-onset trigger, US-25 half-second hop, US-26 FreeShow stalls do not cost heard words, US-53 Saturday check reminder,
US-54 song origin local, US-64 gate progress shown.

### Non-goals

- **No change for shadow Sunday 2026-12-06.** The founder: "don't modify the software for this in any way." The observer and `voxxad
  --shadow` run from the corrected runbook; the app does not drive.
- **No presentation app other than FreeShow** in this refinement. ProPresenter, Proclaim and OpenSong follow in the suite order (FA-92);
  the keystroke presenter stays as it is.
- **No Scripture mode.** "Songs + Scripture" stays disabled.
- **No voxxa call to Planning Center or Canva.** LighthouseSync is the only Canva path (FA-115); FreeShow syncs Planning Center.
- **No time-based prediction.** ADR-022 § 5 keeps it off. The onset trigger (US-24) reacts to heard sound and is a Could.
- **No lowering of the 4-word floor or the 1,500 ms dwell** before shadow data shows it is safe (FA-102).
- **No second machine** (FA-92), no cloud service, no account.
- **No new page.** The refinement works inside the two existing pages and the check.
- **No copied Discord asset, shape or timing.** The motion is original (US-15).

## Reading the user stories

Each story is "As a [user], I want [action] so that [outcome]", then acceptance criteria in Given/When/Then. Every story has at least one
failure case marked **Fails safe**. A story marked **shipped, verify** is in rc.10 and needs a booth run, not code. App copy in quotes is
proposed in the founder-approved first-person voice (FA-110); `03-uiux-and-handoff.md` owns the final copy deck.

### A1 · Interface (US-10 … US-19)

**US-10 · Open on the full page.** As the operator, I want voxxa to open on the full page, labelled "Simple", so that I see the song chips,
the current and next slide, and what voxxa hears without looking for them.

- Given voxxa starts and the first-run guide is done, when the window appears, then the full page shows and its tab reads "Simple".
- Given the operator switched to the one-line page before closing, when voxxa starts again, then the full page shows (open question Q1).
- **Fails safe:** given the first-run guide is not done (`voxxa.firstLaunchDone` is not 1), when voxxa starts, then the guide opens over
  the full page, and when the guide finishes or is skipped, the full page is in front.

**US-11 · Switch pages, with the slide keys listed.** As the operator, I want one control to move between the full page and the one-line
page, and the one-line page to list the keys that change slides, so that I can drive by keyboard or pedal without the full page.

- Given the full page, when I press the "Advanced" control, then the one-line page shows, and it lists: "F13 or → Next · F14 or ← Back ·
  F15 or Space HOLD · F20 Stop following".
- Given the one-line page, when I press the "Simple" control, then the full page shows with the same song and slide.
- Given Songs is running, when I switch pages, then listening, following and the log continue; nothing on FreeShow changes.
- **Fails safe:** given a card or the check is open on the one-line page, when I press the switch, then the card closes first, focus moves
  to the page I chose, and no key press is lost or sent twice.

**US-12 · One key map on both pages.** As the operator, I want each key to do the same thing on both pages so that a habit from one page is
never wrong on the other.

- Given Songs is running, when I press Space on either page with focus outside a text field, then HOLD toggles (today's one-line rule,
  `run.js:125-133`), and Space never starts or stops listening.
- Given Songs is off, when I press Space on either page, then nothing happens (FD-04: "space bar should do nothing"; HOLD while
  Songs runs is the orchestrator's reading, pending the founder's correction).
- Given either page, when I press → or N, then voxxa steps one slide forward through the same path as F13.
- Given either page, when I press ?, then the key list shows, and it matches US-11's list.
- **Fails safe:** given focus is in a text, number or select field, when I press Space or an arrow, then the field gets the key and voxxa
  does nothing (`main.js:1615-1618` rule kept).

**US-13 · A check with two answers.** As the operator, I want the check to say Ready or Not ready, and nothing in between, so that I know
whether to press Start.

- Given I press Start, when the check is still running, then the headline reads "Checking…" with the working motion (US-15), every row
  reads "Checking", and Start cannot be pressed twice.
- Given every row that can stop a correct move passes, when the check finishes, then the headline reads "Ready" and Start follows.
- Given a row cannot stop a correct move but is worth knowing (the mic is quiet, songs not rehearsed), when the check finishes, then the
  headline still reads "Ready" and the row shows its sentence below, without amber on the headline.
- Given a blocking row fails (FreeShow not answering, no songs, a set song missing or changed in FreeShow, a slide over 3 lines), when the
  check finishes, then the headline reads "Not ready", the blocking row shows first with its one fix ("FreeShow isn't answering. Open it,
  then press Check again."), and Start stays off.
- **Fails safe:** given the check itself cannot run, when it times out after 10 s, then the headline reads "Not ready" with "I couldn't run
  the check. Press Check again." (`logic.js:85`), and nothing starts.

**US-14 · Start always goes through the check.** As the tech lead, I want both pages' start controls to run the same check so that no path
starts following past a failed check (ADR-034 § 4, P4).

- Given the full page, when I press its start control or the Start key, then the check runs inline on the full page (no overlay to leave)
  and Songs starts only on Ready.
- Given the one-line page, when I press Songs, then the same check runs with the same rows and copy.
- Given the check said Ready less than 60 s ago and nothing changed since (no load, no Refresh, no reconnect), when I press Start, then
  Songs starts without re-running the check.
- Given a Stream Deck or a script calls `POST /api/v1/listen/start` (`http_api/mod.rs:86`), when no Ready under 60 s old exists, then
  voxxa runs the check, shows it in the window, and starts listening by itself if the check answers Ready. A Ready under 60 s old
  with no load, Refresh or reconnect since starts at once (FD-03: "that and tell voxxa to start listening"; the orchestrator's reading, pending the founder's correction).
- **Fails safe:** given the check answers Not ready, when the HTTP start asked for it, then nothing starts, the reply carries the
  blocking row's sentence, and the window shows the check with the same sentence.

**US-15 · Waits show calm motion.** As the operator, I want a waiting state to look alive and calm so that I know voxxa is working and not
frozen.

- Given the model loads at launch, a Refresh from FreeShow runs, or the check runs, when the wait passes 300 ms, then voxxa's own working
  animation shows beside one line naming the wait ("Loading my ears…" is a placeholder; `03` owns the copy).
- Given a wait ends in under 300 ms, when it ends, then no animation ever appeared.
- Given Windows "Show animations" is off or the system asks for reduced motion, when a wait runs, then a static mark and the same line
  show, with no movement.
- **Fails safe:** given a wait passes 10 s, when it continues, then the line changes to say what is slow and what to do ("FreeShow is slow
  to answer. I'll keep trying for 20 s."), and a wait never animates for more than 30 s without a result.

**US-16 · The full page is readable at 420 × 600.** (Should) As the operator, I want the current slide, the next slide, the song chips and
the hold state to fit the window without clipping so that I can read them from one metre.

- Given the window at 420 × 600 with a 5-song set and Songs running, when I look at the full page, then no row is clipped (the V19b review
  found the meter and detection rows clipping by 52 px), and the current slide text is at least 18 px.
- **Fails safe:** given Windows text scaling at 150 %, when the page lays out, then rows wrap and the page scrolls vertically; no text is
  cut off or overlaps.

**US-17 · The full page names a hold.** (Should) As the operator, I want the full page to say why voxxa is holding so that I do not need to
switch pages to find out.

- Given a watchdog hold (codes 3 to 6, `logic.js:20-25`), when it starts, then the full page shows the same sentence the one-line page
  shows, within 200 ms of `get_status`.
- **Fails safe:** given `get_status` fails, when the poll fails twice, then the full page shows "I can't read my own status. Press HOLD if
  slides go wrong." and never shows a stale "following".

**US-18 · The tray icon shows what voxxa is doing.** (Should; FD-05) As the operator, I want the tray icon to show whether voxxa is
off, listening, working on what it heard, or following a song, so that I can read its state with the window hidden.

- Given Songs is off, when I look at the tray, then the icon shows its Off look and its name reads "voxxa: off".
- Given Songs runs, when voxxa waits for singing, works on what it heard, or follows a song, then the icon shows the listening,
  processing or singing look, and its name says which.
- Given the tray menu, when I choose "Start Songs", then the window shows and the check runs (US-14).
- **Fails safe:** given voxxa holds or is stopped, when I look at the tray, then the icon never shows the singing look, and its name
  says "holding" or "stopped".

### A2 · Latency toward 1 s (US-20 … US-29)

**US-20 · Every move carries its lag.** As the founder, I want each move's delay from the heard words to FreeShow's confirmed slide in the
session log so that I can see lag per Sunday without a replay.

- Given Songs is running, when voxxa moves FreeShow, then the session log's dispatch line carries, in ms, the time from the audio of the
  window that decided the move to FreeShow's verified read-back.
- **Fails safe:** given the read-back fails, when the move is refused (FA-102), then the dispatch line carries the refusal code and no lag
  value.

**US-21 · The recogniser uses the GPU, and falls back.** As the operator, I want voxxa to run its recogniser on the PC's graphics card so
that slides move in about 2 s now and 1 s later.

- Given the booth PC with its GTX 960 and Vulkan driver, when voxxa loads the Base model, then the pass p95 on the check page reads
  ≤ 0.35 s (V24: 314 ms worst p95).
- Given the Vulkan runtime (`vulkan-1.dll`) is missing, when voxxa starts, then it runs on the CPU with Tiny and the check shows "I'm
  running on the processor, so I'll be about 4 s late. Tell the tech lead." as a Ready-with-note row.
- **Fails safe:** given the GPU runs out of memory while loading (V24: Medium crashed on 2 GB), when the load fails, then voxxa loads the
  next smaller model on the GPU, then Tiny on the CPU, and FreeShow keeps running. voxxa never offers a model that does not fit.

**US-22 · Explain rc.10's extra lag.** As the founder, I want the cause of "it lags a bit more than before" named with numbers before more
speed work so that the speed work starts from the right place.

- Given the rc.10 session logs on the booth, when the founder or a lane reads the start and stop lines (numbers only), then the record
  states the model, the decoder settings, the pass median and p95, and the arm-to-listening time, against rc.9's session 5.
- **Fails safe:** given the logs do not hold the answer, when the read ends, then the record says "unexplained" and lists the measurement
  that would explain it; no fix ships on a guess.

**US-23 · Pass time is visible live.** (Should) As the tech lead, I want the pass time while Songs runs, not only after, so that I see the
PC falling behind before slides do.

- Given Songs is running, when the pass p95 of the last 30 s exceeds the hop (1 s) for 10 s, then the full page shows "I'm falling behind
  the singers on this PC." in the hold-reason place, amber.
- **Fails safe:** given the pass time cannot be read, when the line would show, then nothing shows (no invented number).

**US-24 · Fire on the next line's first sound.** (Could; after shadow data) As the operator, I want the slide to change when the singer
starts the next line so that it is on screen within 1 s.

- Given words placed the singer near the end of a slide, when a vocal onset follows a breath, then voxxa moves within 300 ms of the onset
  (ADR-030 lab: 0.18 s median on T1).
- **Fails safe:** given an onset that is a band hit or a breath, when the early-fire rate on shadow data exceeds ADR-030's 0.4 % per
  prediction, then the trigger stays off by default and words alone move the slide.

**US-25 · Halve the hop.** (Could) As the founder, I want the recogniser to decode every 500 ms once passes allow it so that the wait for
the next decode halves.

- Given pass p95 ≤ 0.4 s on the booth, when the hop is 500 ms, then the measured median lag drops by ≥ 0.2 s on the replay fixtures.
- **Fails safe:** given the pass p95 exceeds the hop, when Songs runs, then the hop returns to 1 s for the session and the log says so.

**US-26 · A slow FreeShow does not cost heard words.** (Could) As the operator, I want a slow FreeShow call not to make voxxa miss what the
singer sings next.

- Given FreeShow takes 3 s to answer a move, when the singer keeps singing, then the next decode still runs on time (today dispatch blocks
  the listening thread, `commands/mod.rs:295`).
- **Fails safe:** given two moves are pending, when the first has not been verified, then the second waits; voxxa never sends two moves
  out of order.

### A3 · FreeShow as the one source (US-30 … US-39)

**US-30 · The order comes from FreeShow.** As the tech lead, I want voxxa to take Sunday's order from FreeShow's Planning Center project so
that I never give voxxa Planning Center credentials.

- Given FreeShow is open with one or more projects imported from Planning Center, when I open voxxa's set picker, then it lists those
  projects newest-used first, preselects the first, and one press builds the set from that project's shows in order.
- Given the project holds non-song items (the rotation show, media, announcements), when the set is built, then those items are left out
  of the set and voxxa never targets them.
- **Fails safe:** given FreeShow does not answer the project request within 2 s, when I open the picker, then it reads "FreeShow didn't
  send its projects. Open FreeShow, then press Refresh." and the last set stays.

**US-31 · A FreeShow edit is what voxxa follows.** As the tech lead, I want a tag or a custom lyric added in FreeShow to be what voxxa
follows so that I edit one place only.

- Given I add a slide or change a lyric in FreeShow before the service, when the operator presses Start, then the set is re-sliced from
  FreeShow (shipped in V22 as `at_songs_app`) and voxxa moves by the new slides.
- **Fails safe:** given FreeShow is closed at Start, when the set cannot be re-sliced, then voxxa keeps the day's set file and the check
  shows "FreeShow isn't answering. Open it, then press Check again." as blocking.

**US-32 · A song not in FreeShow is never a target.** As the operator, I want a song that voxxa cannot find in FreeShow to be skipped, not
guessed, so that the wrong lyrics never show (FA-102).

- Given a set song has no matching FreeShow show, when the check runs, then it is Not ready with "I can't find 1 of your songs in FreeShow.
  What to do: check the title in FreeShow matches the plan." (`logic.js:64`).
- **Fails safe:** given the operator starts anyway after fixing other rows (open question Q2), when the singer sings that song, then voxxa
  holds on it and says "I don't have this song in FreeShow. You're driving until the next song."

**US-33 · Retire the Planning Center panel.** (Should) As the tech lead, I want the Planning Center fields gone once the order comes from
FreeShow so that there is one way to load Sunday's set.

- Given US-30 passed one shadow Sunday, when the next rc installs, then the Planning Center section is gone from the full page and the
  saved pair `voxxa.pcoForm` is deleted at launch.
- **Fails safe:** given an install without FreeShow (keystroke presenter), when its operator opens the set loader, then file import still
  works and the page says where to get a plan file.

**US-34 · A change during the service is asked about.** (Should) As the operator, I want voxxa to notice a song changed in FreeShow while
Songs runs, and ask, so that it never moves to a slide index that shifted.

- Given Songs is running and a set song's show changes in FreeShow between songs, when voxxa next checks (one request between songs), then
  that song is marked changed and the full page says "FreeShow changed the next song. I'll suggest on it; you move it."
- **Fails safe:** given the change lands while that song is being sung, when voxxa detects it, then voxxa holds that song and never moves by
  the old indices.

### A4 · Persistence (US-40 … US-49)

**US-40 · Planning Center pair entered once.** (shipped in V22, verify; retires with US-33) As the tech lead, I want the Planning Center
application id and secret kept on this PC so that I type them once.

- Given I connected once, when voxxa restarts, then both fields are filled (`voxxa.pcoForm`, `main.js:131`).
- Given Call for help, when the bundle is previewed, then both values read `[redacted]` (`help/mod.rs:42-61`).
- **Fails safe:** given I press "Forget these", when voxxa restarts, then both fields are empty.

**US-41 · A restart reopens today's set.** (shipped in V22, verify) As the operator, I want voxxa to reopen today's set after a restart so
that a crash does not cost me a file dialog.

- Given today's set file exists and FreeShow is saved as the presenter, when voxxa starts, then today's songs show and nothing moves on
  FreeShow (`setsource::today_app`, `setsource/mod.rs:471`).
- **Fails safe:** given the newest set file is from another day, when voxxa starts, then no set loads and the page reads "No set for today
  yet. Load today's order from FreeShow."

**US-42 · Off then Start keeps the slide.** (shipped in V22, verify) As the operator, I want turning following off and on inside a song not
to blank FreeShow.

- Given voxxa is in a song, when I press Off, wait 10 s, and press Start, then FreeShow keeps its slide for at least 3 s and the next sung
  line moves it (rc.10 checklist line 2).
- **Fails safe:** given no speech is heard for 8 s after Start, when the silence timer would blank, then voxxa blanks only by the configured
  silence rules counted from Start, never from before Off.

**US-43 · Start picks up from FreeShow's slide.** As the operator, I want voxxa to start following from the slide FreeShow is showing so
that a slide I moved by hand during Off is where voxxa continues.

- Given Songs is off and I moved FreeShow to slide 6 of song 3, when I press Start, then voxxa reads FreeShow's output, places itself on
  song 3 slide 6, and sends nothing for 2 s (ADR-031 amendment 3's `manual_grace_ms`).
- **Fails safe:** given FreeShow shows a show that is not in the set, or nothing, when I press Start, then voxxa starts in "listening for a
  song" and moves nothing until a song is recognised.

**US-44 · A restart mid-service resumes.** (Should) As the operator, I want a restart during the service to come back following from
FreeShow's slide so that a crash costs seconds.

- Given voxxa restarts during the service, when it reopens today's set (US-41) and I press Start, then US-43 places it on FreeShow's slide.
- **Fails safe:** given HOLD or STOP was on before the restart, when voxxa reopens, then it opens held and says "I was holding before the
  restart. Press HOLD when you want me to move." (open question Q6).

**US-45 · One record per service day.** (Should) As the founder, I want one Sunday's sessions grouped into one service record so that "save
previous sessions" means I can find and reopen any past Sunday.

- Given several Off/Start pairs on one day, when the day ends, then one service record lists every session file, the set file, and the
  totals (moves, holds, refusals).
- Given the full page's set loader, when I open "Past services", then the last 8 service days show by date, and one press loads that day's
  set file read-only for practice.
- **Fails safe:** given a session file is missing or unreadable, when the record builds, then it lists the file as missing and keeps the
  rest; it never deletes a file.

**US-46 · Saved choices survive an update.** (Should) As the tech lead, I want the device, presenter, model and saved forms to survive an rc
install so that an update needs no setup.

- Given the nine saved keys (the eight in the strategy reader plus `voxxa.pcoForm`), when a new rc installs and starts, then every value is
  still there and a new key gets its default.
- **Fails safe:** given a saved value is unreadable JSON, when voxxa starts, then that one key falls back to its default and the rest load;
  nothing clears storage.

### A5 · FreeShow prep (US-50 … US-59)

**US-50 · The weekly routine is one checklist.** As the tech lead, I want one printed checklist for Wednesday and Saturday so that Sunday's
FreeShow is ready without the founder.

- Given Wednesday after LighthouseSync (08:45), when I follow the checklist, then I press "Sync now" in FreeShow, close FreeShow, run the
  formatter, reopen FreeShow, and open voxxa's check, in that order, and the check reads Ready.
- Given Saturday, when I open voxxa and press Refresh from FreeShow, then the check reads Ready or names the one fix.
- **Fails safe:** given the formatter is run while FreeShow is open, when it starts, then it refuses with exit 2 and the sentence "Close
  FreeShow first." (W7 behaviour).

**US-51 · No slide longer than 3 lines reaches Sunday.** As the operator, I want voxxa to refuse a set with a slide over 3 lines so that no
line is hidden by FreeShow's paging while voxxa drives.

- Given a set song with a slide over 3 lines, when the check runs, then it is Not ready with "1 slide is longer than 3 lines, so I'd fall
  behind on it. What to do: run the formatter, then Refresh." (`logic.js:66`).
- **Fails safe:** given the formatter skips a hand-edited song (W7, `--force` absent), when the check runs, then the same row names it.

**US-52 · The rotation show is in place.** (Should) As the tech lead, I want the check to confirm the announcements rotation show is in the
Sunday project so that pre-service slides loop.

- Given FreeShow's project template "Sunday" holds "Announcements rotation" (booth change 2026-12-04 22:40), when the set builds from the
  project, then voxxa notes the rotation show is present and leaves it out of the set.
- **Fails safe:** given it is missing, when the check runs, then a non-blocking row says "The announcements rotation isn't in today's
  project. Add it in FreeShow before the service."

**US-53 · A Saturday reminder.** (Could) As the tech lead, I want voxxa to tell me on Saturday if today's project has not been checked.

- Given it is Saturday and no check ran today, when voxxa opens, then the full page shows "Sunday's set hasn't been checked yet." with a
  Check control.
- **Fails safe:** given the PC clock is wrong, when the date reads oddly, then no reminder shows.

**US-54 · FreeShow keeps local edits.** (Could; founder decision FA-121 pending) As the tech lead, I want FreeShow's Song origin set to
local so that a sync never overwrites formatted songs.

- Given Song origin is local, when I press Sync now, then formatted songs keep their 3-line slides.
- **Fails safe:** given Song origin is unset, when a sync asks per song, then the checklist says to choose "local".

### A6 · Evidence (US-60 … US-69)

**US-60 · Shadow Sunday is observed only.** As the founder, I want shadow Sunday to record how the operator moves slides and what
voxxa would have done, with no change to the software, so that I have real data before tuning.

- Given the corrected runbook (`tmp/shadow-sunday/runbook-from-w8-review.md`), when the service runs, then the observer reads FreeShow's
  output only (`get_output`), `voxxad --shadow` runs with no presenter, and the voxxa app stays closed.
- **Fails safe:** given the observer or `voxxad` stops, when the operator keeps going, then nothing on FreeShow changes, and the record notes
  the gap with its start and end time.

**US-61 · Moves are scored against tapped truth.** As the founder, I want each shadow or live Sunday scored for Correct and On time so that
M1 to M5 are measured numbers.

- Given a session log and a truth file tapped on replay, when `voxxa-eval --service-report` runs, then it prints recall, wrong moves, hidden
  mid-song, shown during talk, and the delay distribution, numbers only.
- **Fails safe:** given clock jumps in the observer (W8 review: wall-clock `t_ms` can go back), when the scorer reads them, then it refuses
  the file and says which line, instead of scoring wrong.

**US-62 · Logs hold numbers, and each move's fate.** As the founder, I want session logs with no lyric, title or heard word, and one line
per move saying sent or refused and why.

- Given Songs runs, when voxxa decides a move, then the log carries `{"kind":"dispatch","result","reason_code"}` (V21) beside the action
  line.
- **Fails safe:** given the log cannot open, when Songs starts, then following runs and the check's Log row reads "I can't save my log
  (disk full?). I'll still follow. Tell the tech lead."

**US-63 · A service report after each Sunday.** (Should) As the founder, I want one numbers-only report per Sunday so that I can compare
Sundays.

- Given a service day (US-45), when the report builds, then it lists M1, M2, M3 and the holds by reason.
- **Fails safe:** given no truth file, when the report builds, then Correct and On time read "not scored" and only counts show.

**US-64 · Gate progress shown.** (Could) As the founder, I want to see how far G3 is (green Sundays, occurrences, volunteers).

- Given scored Sundays, when I open the report, then it shows "2 of 4 green Sundays, 140 of 300 occurrences".
- **Fails safe:** given a Sunday without truth, when it counts, then it does not count as green.

### A7 · Safety (US-70 … US-79)

**US-70 · voxxa moves only inside the set (FA-102).** As the operator, I want voxxa to move only to slides of the loaded set and only after
FreeShow confirms, so that a wrong slide never shows.

- Given a move target, when voxxa sends it, then the target is bounds-checked against the set and FreeShow's read-back must match.
- **Fails safe:** given the read-back does not match or the target is out of range, when the move ends, then voxxa holds, shows red, and
  logs the numbers; it does not retry.

**US-71 · HOLD and STOP answer at once.** As the operator, I want HOLD (F15 or Space) and STOP FOLLOWING (F20) to take effect immediately
on either page.

- Given Songs runs, when I press F15, then the window shows "Holding slide n of m. Press HOLD again when you want me to move." within
  100 ms, and no move is sent after the press.
- **Fails safe:** given the window is not focused, when I press F15 or F20 on the pedal, then the global hotkey still works
  (`presenters/hotkeys.rs:2-3`).

**US-72 · A hold says why and clears itself.** (shipped in V21, verify) As the operator, I want a watchdog hold to name its reason and clear
when the cause clears.

- Given a `slow` or `decoder_stall` hold, when the PC catches up for `clear_ms`, then following resumes and the sentence clears.
- Given the booth override `watchdog.json` (FA-126), when a Sunday runs green on the shipped defaults, then the founder removes the
  override.
- **Fails safe:** given the cause persists, when the clear time passes, then the hold re-trips and stays named.

**US-73 · "No speech yet" never blanks.** (Should) As the operator, I want a fresh Start or a manual move before any speech not to count as
endless silence.

- Given Start or a manual move with no speech heard yet, when 3 s pass, then FreeShow keeps its slide and the page says "Hearing nothing
  yet".
- **Fails safe:** given a real silence after singing, when the silence rules apply, then voxxa blanks as configured.

**US-74 · A silent input is named.** As the operator, I want voxxa to say when the mic delivers pure silence, so that Voice Clarity (FA-125)
never again looks like "nobody is singing".

- Given Songs runs and the stream delivers bit-exact zeros for 10 s, when the check or the run reads it, then voxxa says "I hear nothing
  from Microphone (Scarlett Solo USB). Check Windows Sound: turn off Voice Clarity and audio enhancements."
- **Fails safe:** given a quiet but non-zero input, when it is read, then the "The mic is quiet" row shows, not the Voice Clarity row.

**US-75 · The red strip shows on the full page.** (Should) As the operator, I want STOP and a refused move to show as a red strip at the
top of the full page so that I see it from one metre.

- Given STOP FOLLOWING, when it is pressed, then a red strip reads "Stopped. You're driving for the rest of the service. I'll keep listening
  and logging." (`logic.js:16`).
- **Fails safe:** given the strip would cover the current slide card, when it shows, then the card moves down; nothing is hidden.

**US-76 · A lost FreeShow is said at once, and a reconnect keeps HOLD and STOP.** As the operator, I want voxxa to tell me the moment
it loses FreeShow, and I want a reconnect never to lift a HOLD or a STOP, so that no move surprises me (FD-02: "yes with
notification that connection was lost").

- Given Songs runs, when FreeShow stops answering, then within 2 s the page in front shows red "I lost the connection to FreeShow. I'm holding and sending nothing. Open FreeShow; I'll ask before I move again.",
  the stage strip reads "‖ holding: offline", and the session log records the loss with a reason code.
- Given Songs is off and HOLD or STOP is on, when I press Connect, then FreeShow reconnects and HOLD and STOP stay on; only the sent
  position resets.
- **Fails safe:** given Songs runs, when I press Connect, then it is refused with "I'm following right now. Press Off, then
  connect.", and HOLD and STOP do not change.

### A8 · Install and booth ops (US-80 … US-89)

**US-80 · An rc installs and proves it.** As the founder, I want each rc install on the booth to verify the installed binary is the new one.

- Given a downloaded rc installer, when the install script runs, then it reads the PE link stamp after each run and reruns up to 3 times
  until the stamp postdates the tag (`tmp/rc_install_verified.py`).
- **Fails safe:** given voxxa is running, when the script starts, then it stops with "voxxa is running; not installing" and changes nothing.

**US-81 · Roll back to the previous rc.** As the founder, I want to put the previous rc back in under 5 minutes if a new one misbehaves on a
Sunday morning.

- Given the previous rc's installer is kept on the booth, when I run the rollback, then the previous binary is installed, its stamp
  verified, and the saved choices (US-46) are intact.
- **Fails safe:** given the downgrade is refused by the installer, when the rollback runs, then it uninstalls and installs the previous rc,
  keeping `%APPDATA%\voxxa` untouched.

**US-82 · The executable is named "voxxa".** As the founder, I want the executable and its Windows details to read "voxxa" in lower case so
that the name matches the brand.

- Given a fresh install or an upgrade over an installed "Voxxa.exe" or "voxxa.exe", when the installer finishes, then the file on disk is
  `voxxa.exe` (lower case), and the Start-menu shortcut, the autostart entry and the uninstall entry still launch it.
- Given the window title and the installer's product name, when a person reads them, then they still read "Voxxa" (the brief's display
  rule; open question Q8).
- **Fails safe:** given NTFS keeps an old file name's case on overwrite, when the upgrade runs, then the installer removes the old file
  before writing the new one, and the PE-stamp check (US-80) confirms the new binary.

**US-83 · Startup is short and visible.** (Should) As the operator, I want voxxa ready to start within 20 s of launch, with the working
motion while it loads.

- Given the booth PC and the GPU build, when voxxa launches, then the model, FreeShow and today's set are ready within 20 s, with US-15's
  motion after 300 ms.
- **Fails safe:** given the first Vulkan start compiles its shaders (V24: 23.6 s warm-up), when that happens, then the line reads "Getting
  my ears ready on this graphics card. This takes about 30 s once." and Start is off until it ends.

**US-84 · The updater is quiet.** (Should) As the founder, I want no ERROR line at each start while releases are drafts.

- Given no published release, when voxxa starts, then the updater logs nothing above INFO (rc.6 ticket).
- **Fails safe:** given the operator asks for an update and the endpoint fails, when it fails, then the window says "I couldn't reach the
  update server. Try again later." and nothing installs.

## Constraints

- **One PC** is the booth and the build machine (TELOS C0, FA-92). It is open for builds and tests at all hours until this plan is
  done (FD-08); the one exception, pending the founder's answer, is no cargo during a live service.
- **Lyrics and recordings stay on this PC** (TELOS C2, ADR-007, ADR-026). No lyric, heard word or title reaches a log, a test fixture, a
  commit or a cloud service.
- **Line budgets** cap each module (`scripts/loc_budget.py`; rows in `status.md:61`). Caps only go down; a new module gets a new row
  through an ADR. Readiness is at 1,300 / 1,300 and wiring at 1,428 / 1,438, so any change there must remove lines first.
- **Process:** one build lane plus one review transaction per step (FA-80, TELOS S0). Every rc is installed by the founder's decision.
- **Accessibility:** WCAG 2.2 AA on both pages at 420 × 600, keyboard-only operable, screen-reader names on every control.
- **Window:** 420 × 600 px default (`tauri.conf.json` main window), resizable.

## Answering the open questions

Owner of every question: the founder. Each has a recommended answer; a blank answer means the recommendation stands.
Answer them in `07-founder-decisions.md`: Q1 is FD-09, Q2 FD-06 (07 adds a mic that delivers pure silence to the
blocking list), Q3 FD-10, Q4 FD-18, Q5 FD-22, Q6 FD-12, Q7 FD-13, Q8 FD-20 (07 recommends changing the product name,
because the file is already `voxxa.exe`). Q2 was answered on 2026-12-05 06:17 UTC: FD-06, "yes that all sounds right".

| # | Question | Recommended answer |
|---|---|---|
| Q1 | Should voxxa remember which page was open last? | No. Open the full page every launch, as you said: "It just needs to stay on advanced interface". The one-line page is one press away. |
| Q2 | Which check rows block Start? Today only a red Slides-app row blocks (`logic.js:107`, `canStart`). | Block on anything that can make a move wrong: FreeShow not answering, no songs, a set song missing, changed since the build, or over 3 lines. Everything else is a line under "Ready". This changes FA-62 as answered through FA-110. |
| Q3 | The on-time bar for G2: 1.0 s (FA-104) or 1.5 s (ADR-022)? | Report both on every Sunday. Judge G2 at 1.5 s until the GPU build is on the booth, then at 1.0 s. |
| Q4 | Keep a Planning Center client for installs without FreeShow? | No. Remove the panel one rc after the order comes from FreeShow and passes one shadow Sunday (US-33); keep file import for other installs. |
| Q5 | Set FreeShow's Song origin to "local" (FA-121)? | Yes. Formatted songs then survive every Sync now. |
| Q6 | Should HOLD and STOP survive a restart? | Yes for this refinement: a restart in a held service reopens held (US-44). It costs one small file beside the sets. |
| Q7 | "Save previous sessions": resume today, or reopen past Sundays? | Both. Today resumes on its own (US-41, US-43, US-44); past Sundays are a read-only list of 8 for practice and reports (US-45). |
| Q8 | Where did you see "Voxxa" as the executable's name? The file on the booth is already `voxxa.exe`; Windows shows "Voxxa" from the product name in Task Manager and in the file's Properties. | Rename the file name for good (`mainBinaryName`), and keep "Voxxa" in the window title, the Start menu and the uninstall entry. If you also want Task Manager to read "voxxa", say so; it changes the product name, and `02-trd.md` explains the cost. |
