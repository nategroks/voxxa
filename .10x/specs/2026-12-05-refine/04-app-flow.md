# 04 · App flow: how the operator moves through voxxa

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the founder 2026-12-05 20:35 UTC ("Yes to all", `07-founder-decisions.md`).

| | |
|---|---|
| Status | Approved (Pre-Code Gate passed). Approval date: 2026-12-05 06:17 UTC (FD-01) |
| Written | 2026-12-05 by refine-flow-data (Opus), read-only against `C:\dev\voxxa-newton` at main `d73532c` (rc.10) |
| Owns | `F-xx` journeys and the four state machines |
| Cites | `US-xx` (01-prd), `S-xx` (03-uiux), `E-xx` and `API-xx` (05-backend), `FD-xx` (07-founder-decisions) |

This doc tells you how an operator moves from launch to a finished service and back out, including every failure path the booth has shown. For each journey it gives the path as the code runs today, with file and line, and then the path after the refinement. Where the two differ, the planned path is the one to build.

Two names change in this refinement (founder, 2026-12-04 21:31 and 2026-12-05 04:58). Read every "today" line with the old names and every "planned" line with the new ones:

| Page | Today's name and element | Planned name |
|---|---|---|
| The rich page: tabs Slides, Models, Settings; song chips; current and next; meter; heard text | "Advanced", `#app` (`index.html:19-22`) | **Simple**, the main interface. It opens first, every launch (FD-39). |
| The one-column page: Off / Songs switch, status sentence, Now showing, Call for help | "Simple mode", `#simple` (`src/simple/simple.js:20-29`) | Retires (FD-41 reading). |
| (none today) | | **Advanced mode**: the main interface with the hotkeys laid out and a command console, one link away (FD-41). |
| The first-run guide, reached later by the "Set-up guide" link | `#firstrun` | **Set-up**: the first menu, with the detected app and input (FD-40). |

Amendment 1 (2026-12-05) follows the founder's answers FD-26 … FD-45 (`07-founder-decisions.md`). Where this doc says "per T-xx
spec", the lane spec for that task settles the detail.

## Before you read

- **Screen IDs are 03's.** 03-uiux owns `S-xx`; the integrator renumbered this doc to match on 2026-12-05.

  | ID | Screen | Today |
  |---|---|---|
  | S-01 | Simple (the rich page) | `#app`, hidden at launch |
  | S-02 | Check page | `#health` (`src/health/health.js:12-28`) |
  | S-03 | Advanced mode (planned: S-01 plus the key list and the console; today's one-column page retires) | `#simple`, shown at launch |
  | S-04 | STOP, Manual and the remaining cards (Resume, suggestion, Off confirm); today the Run card | mounted in `#simple` (`simple.js:31`); cards inside it (`src/run/run.js:48`, `:136-144`) |
  | S-05 | Stage window | second Tauri window, title "Voxxa — Stage Display" (`src-tauri/tauri.conf.json:31`) |
  | S-06 | Set-up (today the first-run guide) | `#firstrun` (`src/simple/firstrun.js:21-28`) |
  | S-07 | Call for help (planned: opened from Settings, FD-34) | `#help` (`src/simple/help.js:8-12`) |
  | S-08 | Models tab | inside `#app` (`index.html:21`) |
  | S-09 | Settings tab | inside `#app` (`index.html:22`) |
  | S-10 | Tray menu | `src-tauri/src/tray/mod.rs:13-60` |
  | S-11 | Top-right flags (planned, FD-26) | none |

- **Story IDs are 01's.** 01-prd owns `US-xx`; the integrator checked every story cited here against it. The ranges from the brief: US-10..19 interface, US-20..29 latency, US-30..39 FreeShow as the one source, US-40..49 persistence, US-50..59 FreeShow prep, US-60..69 evidence, US-70..79 safety, US-80..89 install and booth ops.
- **"Following" means** the follower is armed and sends slide moves. It is the `following = 0` state of `/api/v1/state` (`src-tauri/src/dispatch.rs:64-66`).
- **No step here was run.** The rules of this lane forbid starting voxxa, opening an audio device, or calling FreeShow. Every "today" claim comes from reading code. Claims I could not check in code say so in the sentence.

## Mapping the screens

### Today (main `d73532c`)

```mermaid
flowchart TD
    L(["voxxa.exe starts"]) --> FL{"voxxa.firstLaunchDone is 1?"}
    FL -- no --> FR["S-06 First-run guide<br/>4 steps, opens at the first unset step"]
    FL -- yes --> SM["S-03 today 'Simple mode' #simple<br/>Off / Songs, status, Now showing"]
    FR -- "Skip setup or finish" --> SM
    SM -- "Advanced link" --> ADV["S-01 today 'Advanced' #app<br/>Slides / Models / Settings tabs"]
    ADV -- "Simple mode link" --> SM
    ADV -- "Set-up guide link" --> FR
    SM -- "Songs" --> CK["S-02 Check page"]
    CK -- "Start Songs" --> RUN["S-04 Run card inside #simple<br/>following"]
    CK -- "Not now or Esc" --> SM
    RUN -- "Check link" --> CK
    RUN -- "Off (asks first if singing in the last 5 min)" --> SM
    SM -- "Call for help" --> HELP["S-07 Call for help"]
    HELP -- "Cancel or Esc" --> SM
    ADV -- "Listen button or Space<br/>(no check)" --> LIVE["Following, no Run card on #app"]
    ADV -- "S key or Stage button" --> STAGE["S-05 Stage window"]
    TRAY["S-10 Tray menu"] -- "Start / Stop listening<br/>(no check)" --> LIVE
    TRAY -- "Show Voxxa window" --> SM
    TRAY -- "Quit Voxxa" --> EXIT(["app exits"])
```

Sources: launch view and links `simple.js:29-38`; first run `firstrun.js:44-46`; Songs through the check `simple.js:107-110`; Off confirm `simple.js:118`, `run.js:76-81`; Listen button `main.js:725-740`; Space `main.js:1622-1626`; tray toggle `main.js:911-913` and `tray/mod.rs:14`, `:36-40`; tray quit `tray/mod.rs:26`, `:54-56`.

Three ways start following without the check page today: the Listen button on `#app`, Space on `#app`, and the tray's "Start / Stop listening". A fourth is the HTTP route `POST /api/v1/listen/start` (`src-tauri/src/http_api/mod.rs:86`), which calls `start_listening_with_state` directly. That function refuses only a STOP with no check since (`commands/mod.rs:249` through `readiness/mod.rs:71-76`).

### Planned

```mermaid
flowchart TD
    L(["voxxa.exe starts"]) --> SIM["S-01 Simple, the main interface<br/>opens every launch"]
    SIM -. "first launch only" .-> SU["S-06 Set-up over S-01"]
    SIM -- "Set-up link" --> SU
    SU -- "confirm, or Esc (not on a first run)" --> SIM
    SIM -- "Advanced mode link" --> ADV["S-03 Advanced mode<br/>S-01 + key list + console"]
    ADV -- "Simple mode link" --> SIM
    SIM -- "Start Listening" --> CK["S-02 Check, inline"]
    ADV -- "Start Listening" --> CK
    TRAY["S-10 Tray: start item"] -- "shows the window, opens the check" --> CK
    HTTP["Stream Deck start listening<br/>POST /api/v1/listen/start"] -- "a Ready under 60 s old, or the check runs now" --> GATE{"Ready?"}
    CK -- "Ready" --> ARM["Arming"]
    CK -- "Back or Esc" --> PREV["the view that opened it"]
    GATE -- yes --> ARM
    GATE -- "no: nothing starts; the window shows S-02" --> HTTPERR(["caller gets the reason"])
    ARM --> RUN["Listening / Following<br/>status word on S-01 or S-03"]
    RUN -- "STOP, a hand move, a refused move,<br/>a lost connection" --> MAN["Manual<br/>flag S-11; ◀ Start Listening ▶"]
    MAN -- "Start Listening" --> CK
    SIM -- "Models tab / Settings tab" --> TABS["S-08 / S-09"]
    TABS -- "Settings: Call for help" --> HELP["S-07 Call for help"]
    HELP -- "Cancel or Esc" --> TABS
    SIM -- "S key or Stage button" --> STAGE["S-05 Stage window"]
```

What changes, and why:

1. **S-01 opens every launch.** The app does not remember the last view across launches (V23 brief item 1; FD-09 open). Within one run it stays on the view the operator chose (founder, 2026-12-05 04:58: "It just needs to stay on advanced interface unless we want to move to simple"). S-01 is the founder's screen (FD-39).
2. **One way in.** Every start, from either view, the tray, the Stream Deck or HTTP, and from Manual, passes the check (US-14; FD-31). The GUI ways open S-02. An HTTP start runs the check in the window and starts listening by itself on Ready; on Not ready nothing starts and the reply carries the blocking row's sentence. A Ready under 60 s old with nothing changed since starts at once (FD-03, confirmed by FD-31 and FD-43). See [Starting through the check](#f-03-starting-through-the-check-every-way-in).
3. **STOP is the one operator control** (FD-33). HOLD goes from every surface. STOP, any hand move, a refused move and a lost connection all lead to **Manual**, where the status and a flag say the user is driving and Start Listening sits between ◀ and ▶ (FD-27, FD-44). See F-04.
4. **Call for help moves into Settings** (FD-34). Today only `#simple` has it (`simple.js:28`).
5. **The tray never starts following directly.** Its start item shows the window and opens S-02; the menu keeps plain labels for now (FD-32; text per T-05 spec). The tray icon shows Off, listening, processing or singing (US-18, FD-05, 03 S-10, T-32).
6. **A lost connection is a flag, not a hold.** voxxa goes to Manual and says why at the top right; it never starts again by itself (FD-42). See F-05.
7. **Set-up and Advanced mode** replace the first-run guide link and the one-column page (FD-40, FD-41). See F-13 and F-14.

## Tracing each journey

Every journey names its trigger, the path today, the path planned, its failure paths, its **peak moment** (the moment the operator judges the whole flow by), and its **last screen**.

### F-01 Running the first launch

- **Stories:** US-10.
- **Who:** a new operator, or the founder after a clean install.
- **Today:** with no `voxxa.firstLaunchDone` in storage, the guide opens over `#simple` at the first step whose key was never written (`firstrun.js:40-45`). The four steps are microphone, presentation app, voice model, and a 20-second test (`firstrun.js:10-15`). Back goes one step back (`firstrun.js:49`). Skip setup writes the done key and closes (`firstrun.js:46-47`). While the guide is open, the page behind it is inert and the window shortcuts never fire (`firstrun.js:30`, `:44`).
- **Planned:**
  1. voxxa opens on S-01 Simple. Set-up opens over it (S-06, FD-40). What a first run shows is per T-36 spec; steps 2 to 5 are today's guide, kept until that spec says otherwise.
  2. The operator picks the microphone. The guide saves `voxxa.audioDevice` (E-05).
  3. The operator picks FreeShow from the found apps and types the FreeShow API password once. The guide saves it with the form in `voxxa.presenterForm` (E-03).
  4. The guide downloads the tiny model, or loads it when present (`firstrun.js:152-174`; API-23, API-24).
  5. The 20-second test listens and shows that it heard a voice and that FreeShow answers.
  6. Finish closes the guide on S-01. Esc closes it without marking it done, so the next launch reopens it at the first unset step (planned; today Esc does nothing in the guide).
- **Failure paths:** no microphone listed: the step says so and offers Try again (`firstrun.js:242`). FreeShow not found: the step offers to type the address. Model download fails: the step names the error and offers Try again.
- **Peak moment:** the test step shows that voxxa heard the operator and that FreeShow answered.
- **Last screen:** S-01 Simple, Off, with today's set loaded if one exists.

### F-02 Running a Sunday from launch to Off

- **Stories:** US-10, US-12, US-20, US-30, US-70.
- **Who:** the booth operator, about 9:00 before a 9:30 service, FreeShow already open.
- **Today:**
  1. voxxa starts on `#simple`. It applies the saved microphone (`simple.js:131`), reconnects FreeShow from the saved form, then loads the newest set built today without asking FreeShow (`simple.js:132`, `firstrun.js:79-95`; `commands/mod.rs:163-173` → `setsource/mod.rs:471-481`).
  2. The operator presses Songs. The check page opens and runs `check_ready` (`simple.js:107-110`, `health.js:92-100`).
  3. Start Songs is enabled unless the Slides-app row is red (`src/health/logic.js:107`). The operator presses it.
  4. The backend takes the `ARMING` lock, checks a set is loaded, sets the app decoder, checks the re-arm rule, re-slices the set from FreeShow unless a song is under way, opens a new session log, re-arms the follower, binds F13, F14, F15 and F20, and starts the watchdog (`commands/mod.rs:242-276`).
  5. Following. The Run card replaces Now showing (`simple.js:31`). Slide moves go to FreeShow (`commands/mod.rs:359-399`).
  6. After the last song the operator presses Off. With singing in the last 5 minutes, the Off-confirm card asks first (`simple.js:118`, `run.js:76-81`). The session closes with a stop line (`commands/mod.rs:329-338`).
- **Planned:** voxxa opens on S-01, "Start Listening" opens S-02, and S-02 shows two states only: **Ready**, or **Not ready: \<the one thing to do\>** (V23 brief item 3). Listening starts only on Ready. The status reads "Listening", then "Following" once voxxa places itself in the set, which it matches as one song (FD-36). The service ends with STOP. STOP does not close the session log, because voxxa keeps listening and logging in Manual (settled 2026-12-05); a later Off or quit closes it (per T-06 spec).
- **Failure paths:** see F-03 (check not Ready), F-04 (STOP and Manual), F-05 (FreeShow closes), F-06 (mic silent), F-08 (set changed in FreeShow).
- **Peak moment:** the first slide moves on time as the band starts the first song. The milestone service (session `session-20261204-1341.jsonl`) moved 26 slides with 0 holds (tickets file, 2026-12-04 19:50).
- **Last screen:** S-01 Simple, Off, status sentence saying the session is saved.

### F-03 Starting through the check, every way in

- **Stories:** US-12, US-13, US-14, US-70.
- **Today:** only the Songs switch on `#simple` passes the check (`simple.js:107-110`). The other four ways start without it:

  | Way in | Today | Planned |
  |---|---|---|
  | Songs on the one-column page | check page first (`simple.js:109`) | the page retires (FD-41) |
  | Listen button on the rich page | `start_listening` directly (`main.js:725-733`) | **Start Listening** (FD-44), opens S-02; the same in Advanced mode |
  | Start Listening in Manual | (no Manual today) | S-02 first (FD-33) |
  | Space on the rich page | toggles listening (`main.js:1622-1626`) | nothing, ever (FD-04, FD-33) |
  | Tray "Start / Stop listening" | toggles listening (`main.js:911-913`) | the start item opens S-02; plain labels, text per T-05 spec (FD-32) |
  | `POST /api/v1/listen/start`, and the Stream Deck's start listening button | starts, refused only after a STOP with no check (`http_api/mod.rs:86`, `commands/mod.rs:249`) | a Ready under 60 s old with nothing changed since starts at once; otherwise the window runs S-02 and voxxa starts on Ready, or replies with the blocking row's sentence on Not ready (FD-03, FD-30, FD-43) |
  | F-keys F13/F14/F15/F20 | bound only while Songs is on (`commands/mod.rs:273`, `src-tauri/src/presenters/hotkeys.rs:21-33`); never start | never start; F15 does nothing (FD-33) |

- **Planned path:**
  1. The operator asks to start by any GUI way. S-02 opens inline on the current page (03 D4) and runs the check (API-07).
  2. S-02 shows Ready or Not ready with the one thing to do.
  3. On Ready, listening starts and the follower arms (F-02 step 4).
  4. On Not ready, the operator fixes the named thing and presses Check again. Start Listening stays disabled; from Manual, voxxa stays in Manual and the flag shows the blocking sentence.
  5. Back or Esc closes S-02 and returns to the view that opened it. Nothing starts and the F-keys bound for the key test are released (`health.js:105-111`; API-08). The key test replaces the HOLD test, per T-04 spec.
- **The start rule (planned, FD-03, FD-06):** `start_listening_with_state` refuses unless the last check said Ready (no blocking row red), less than 60 s ago, with no load, Refresh or reconnect since. Today it refuses only after a STOP with no check since, and accepts green or amber then (`readiness/mod.rs:71-76`). An HTTP start with no fresh Ready asks the window to run S-02 and starts on Ready (FD-03). On Not ready nothing starts and the reply carries the blocking row's sentence. Which code answers "check running" and which "refused" (for example 202 and 409, or a wait of up to the check's 10 s then 204 or 409) is T-04's Phase A to settle. This rule also covers the GUI ways, so a GUI bug that skips S-02 still cannot start.
- **Failure paths:** the check itself fails to run: S-02 shows "I couldn't run the check. Press Check again." (`logic.js:85`) and Start Listening stays disabled (`health.js:59`, `:93`). The operator presses Start twice: the second press waits on `ARMING` (`setsource/mod.rs:383`) and then fails with "Already running" (`commands/mod.rs:484`); planned, the button disables while arming so the second press never reaches the backend.
- **Peak moment:** S-02 turns Ready and names nothing left to do.
- **Last screen:** the view the operator started from, status "Listening" or "Following".

### F-04 Stopping, Manual and handing back

- **Stories:** US-70, US-71, US-72, US-77, US-78.
- **Who:** the operator, mid-song, when voxxa is about to move wrongly or the band goes off-plan.
- **Today:**
  - **HOLD** comes from Space while Songs is on (`run.js:127-133`), F15 (`hotkeys.rs:38`), the Run card's HOLD button (`run.js:121`), or `POST /api/v1/pause` (`http_api/mod.rs:83`). A second HOLD, or `/resume`, resumes (`dispatch.rs:52-58`).
  - **STOP FOLLOWING** comes from F20 (`hotkeys.rs:39`), the Run card's Stop button (`run.js:122`), or `/panic` (`http_api/mod.rs:85`). It holds for the rest of the session: Resume does not clear it (`dispatch.rs:32-35`, `:55`).
  - **Re-arm after STOP** needs Off, then a check with no red since the stop, then Songs. Without it the start fails with "I'm still stopped until a check shows no red. Choose Songs to run it." (`readiness/mod.rs:28`, `:71-76`).
  - **Manual moves** come from Next and Back on the Run card (`run.js:123-124`), F13 and F14, the rich page's arrows, or `/next` and `/prev`. They go through the conductor so its count stays right (`commands/mod.rs:677-700`).
  - **Position unknown:** when a move does not land, the follower stops sending moves until the operator confirms where the slide is (`dispatch.rs:77-91`). The Resume card asks; its three answers call `confirm_position` with 0, -1 or +1 (`run.js:135-138`).
- **Planned (FD-27, FD-33, FD-44):**
  1. HOLD goes as an operator control: no button, and F15 and Space do nothing. T-04 removes `/pause`, `/resume`, `/panic` and `/listen/stop`; each answers 404 and changes no state, and `GET /api/v1/state` stays read-only (05 API-40, API-44 … API-46, API-48). T-05 deletes the operator-HOLD machine and keeps the watchdog hold, which the re-arm (code 4) clears on Ready.
  2. STOP (its button, F20) takes effect within 100 ms: no automatic move after it, the status reads "Manual", and a flag says the user is driving (S-11). STOP has no HTTP route after T-04.
  3. A hand move also means Manual: ◀, ▶ or Blank in voxxa, F13 or F14, a song chip, or a Stream Deck button (API-41, API-42, API-43; FD-30, FD-43). A move made in FreeShow itself is a hand move too (FD-27, settled by the orchestrator 2026-12-05): a slide change, a show change or a clear there puts voxxa in Manual with the `manual` flag, cause Moved. T-06 catches it within about 1 s through T-03's probe, and a check at send time is the backstop, so voxxa never jumps over the operator. Specced: T-06 (84b95ee) holds the probe and the backstop, both comparing what FreeShow shows with `Baseline`, its one record of what voxxa last put on the output; T-05 (cb31b5a) § 3.8 re-anchors through that record on Start Listening. **Known risk of today's build (a90d1dc):** voxxa does not notice a move made in FreeShow. Its next move in the same song puts its own slide back; after a move to another song, every later move fails with `OTHER_SONG`.
  4. In Manual, Start Listening sits between ◀ and ▶. One press runs the check; on **Ready** (FD-06) listening resumes from FreeShow's current slide (US-43): T-05's re-arm (code 4) reads FreeShow's current slide and re-anchors there before voxxa's first move. Today any check with no red re-arms, "Good to go, with a note" included (`readiness/mod.rs:71-73`).
  5. The automatic holds stay, shown as "Holding (no signal)" or "Holding (interpreting signal)" on S-01 and S-03, and as "Holding" on the stage strip (FD-35; mapping per T-09 spec).
  6. In Manual voxxa keeps listening, aligning and logging: the mic and the session log stay open, so Start Listening hands back within the 1 s goal (settled 2026-12-05). T-04 spec § 3.7 relies on this: Start Listening in Manual re-arms in place, with no second mic capture and no new session log.
- **Failure paths:** Start Listening in Manual with a Not ready check: voxxa stays in Manual and the flag shows the blocking row's sentence. STOP while the check runs: the check closes and nothing starts. A watchdog hold during Manual changes nothing on screen beyond the status, because voxxa sends no moves in Manual.
- **Peak moment:** the operator fixes a slide with ▶, sees "Manual", and one press on Start Listening hands the slides back.
- **Last screen:** the same view, status "Manual", or "Following" after handing back.

### F-05 Recovering when FreeShow closes or restarts mid-service

- **Stories:** US-32, US-43, US-70, US-76.
- **Who:** the operator, when FreeShow crashes or someone closes it during the service.
- **Today (from code, not run):**
  - Each FreeShow request has a 3-second timeout (`presenters/freeshow.rs:42`, `:109`) and the read-back of a move has 750 ms (`freeshow.rs:45`). Moves are sent from the listening loop's blocking thread (`commands/mod.rs:286-295`), so while FreeShow is gone each attempted move can hold that thread for up to 3 s. I did not measure what this does to the watchdog's `decoder_stall` or `slow` timers.
  - A failed move emits `presenter-error`. The one-column page shows it in the status line (`simple.js:124`); the rich page shows a toast (`main.js:909`).
  - When FreeShow comes back, the driver keeps its old address and token (`freeshow.rs:296-298`), so the next move goes through. Show ids live in FreeShow's files, so the ids voxxa read at connect still match (inference; FreeShow's storage was not read, by rule).
  - The check page's Slides-app row says "FreeShow isn't answering. Open it, then press Check again." (`logic.js:53`).
- **Planned (FD-02, FD-26, FD-27, FD-42):**
  1. voxxa says the loss at once (US-76). The probe in step 2 decides it, not a failed move (T-03 spec § 3, What counts toward the loss rule). A refusal, a 401 or another status is the loss at once. A timeout is a loss only twice in a row: the first sets a short automatic hold, so no conductor move goes out, and the second ask goes at once (Amendment 2 A1; FA-102). On the loss voxxa goes to Manual (STOP, source 3): within 2 s when FreeShow refuses or rejects the ask, and within 2.5 s when it stops answering with no voxxa send in flight. A top-right flag (S-11; event API-37) reads "Lost connection to FreeShow" and explains, as fully as it can while staying easy to read: what happened, the likely cause (closed, frozen or not answering, password refused, port changed), what voxxa did ("I stopped moving slides; you're driving."), and what to do next. The flag and the session log's `status` line `presenter_lost` with its reason code (05 E-02) go out at the decision; STOP lands when any voxxa send in flight returns. The stage strip shows Manual (03 S-05). No hold and no Resume card.
  2. While FreeShow is away, voxxa sends nothing from the listening thread. A probe off that thread reads `get_output` every 1 s with a 750 ms timeout (T-03 spec, d087110).
  3. When FreeShow answers, the flag says so and offers Start Listening, and the session log gets one `status` line `presenter_back`. voxxa never starts again by itself, because FreeShow may have come back on a different slide (FD-42). Automatic recovery is a later ticket (T-37).
  4. Start Listening runs the check, then reads what FreeShow shows now and re-anchors to it (ADR-036, position sources; US-43). Whether the Resume card still asks "Is slide n of m live?" first is per T-20 spec. Start Listening on the flag re-arms once T-04 (re-arm in place) and T-05 (flag routing) merge; at T-03's own merge the way back after a loss is Off, then Songs (T03-R0).
- **Failure paths:** FreeShow comes back without the API enabled or with a new password: the probe gets 401 and the flag changes to say the password was refused and where to fix it ("check the API password in Settings"; copy per T-33 spec). FreeShow never comes back: the operator drives in FreeShow by hand. The operator presses Connect while voxxa follows: refused with "Stop following first, then connect." (T-03 spec); in Manual, Connect works and voxxa stays in Manual. FreeShow is found again without a Connect, because the driver keeps its address (`freeshow.rs:296-298`).
- **Peak moment:** the flag tells the operator in plain words what happened and that they are driving, before they have to ask.
- **Last screen:** the same view, status "Manual", or "Following" after Start Listening.

### F-06 Getting sound back when the mic goes silent

- **Stories:** US-72, US-74.
- **Who:** the operator, before or during the service, when the Scarlett input is muted, unplugged, or processed by Windows Voice Clarity (FA-125: the root cause of the silent-feed Sundays).
- **Today:**
  - Before the service, the check's Sound row says "I can't hear the mic. Check the cable, then press Check again." (red) or "The mic is quiet. Ask the sound desk to turn up my feed." (amber) (`logic.js:43-48`).
  - During the service, the watchdog holds on `audio_gap` after 2,000 ms with no audio chunk, or `sound_no_words` after 30,000 ms of sound 10 dB over the floor with no words (`readiness/watchdog.rs:38-47`). The hold sentences: "I've lost the sound feed. Holding slide n of m until it's back." and "I'm hearing sound but no singing. Holding slide n of m until a song starts." (`logic.js:20-25`).
  - Every reason clears by itself after `clear_ms` healthy: 10,000 ms by default, 5,000 ms on the booth's `watchdog.json` (`watchdog.rs:47`, `:64-66`, `:181`; E-07).
  - A lost device ends the session with `reason: device_lost` (the session stop line, E-02) and the page shows the mic as lost (`simple.js:123`).
- **Planned:** the same mechanics. One addition: the Sound row and the `audio_gap` hold sentence link to the runbook `no-audio-device` (`docs/runbooks/no-audio-device.md`), which gets a Voice Clarity step (turn off audio enhancements on the input device) so the operator can fix it without calling the founder.
- **Failure paths:** Voice Clarity passes some sound through, so the feed is never silent but never clear. The `sound_no_words` hold fires after 30 s. The pass-time line on S-02 does not catch this; only the Sound row and the hold do.
- **Peak moment:** sound comes back and the hold clears by itself within `clear_ms`.
- **Last screen:** the same page, following.

### F-07 Resuming after voxxa restarts mid-service

- **Stories:** US-41, US-43, US-44.
- **Who:** the operator, after voxxa crashed, was closed by mistake, or the PC restarted mid-service.
- **Today:**
  1. voxxa starts and loads the newest set built today from disk, without asking FreeShow (`setsource/mod.rs:454-481`).
  2. Songs runs the check, then arms. Arming re-slices the set from FreeShow unless a song is under way (`commands/mod.rs:251-253`, `setsource/mod.rs:409-421`).
  3. A new session log starts (`session/mod.rs:257-296`, `create_new` at `:279`). Nothing links it to the log the crash cut short.
  4. The follower's sent position starts unknown (`Sent::default()`, `commands/mod.rs:825-826` on connect). "Off then Songs keeps the slide" (V22) holds only within one app run, because `Sent` lives in memory.
- **Planned (the founder's "save previous sessions ... it should only be looking to exactly what FreeShow has"):**
  1. voxxa starts on S-01 and loads today's set as today.
  2. The status on S-01 says what it found: "I found this morning's session. Press Start Listening to pick up where FreeShow is." when today's newest session log has no stop line (E-02 state Abandoned). If voxxa was in Manual before the restart, it opens in Manual (FD-12, US-44; per T-20 spec).
  3. Start Listening runs the check. Arming reads FreeShow's live output (API-17, `get_presenter_state` → `current_state`, `freeshow.rs:438-447`) and anchors the follower to that slide when it is in the set. The position comes from FreeShow, never from the old log.
  4. Whether the Resume card asks "Is slide n of m live?" before the first move is per T-20 spec.
  5. The new log's start line names the log it continues (`"resumes": "session-20261206-0931.jsonl"`, E-02 v2 field).
- **Failure paths:** FreeShow shows a slide that is not in the set (announcements, a blank): voxxa arms with the position unknown and waits for the operator's first Next or a song chip. No set built today: S-02's Songs row says "No songs loaded yet." and names the one thing to do.
- **Peak moment:** voxxa comes back on the slide the room is already seeing, with no jump.
- **Last screen:** the page the operator started from, following.

### F-08 Refreshing the set after a tag or lyric edit in FreeShow

- **Stories:** US-30, US-31.
- **Who:** the operator or the worship leader, after adding a tag, splitting a slide, or fixing a lyric in FreeShow on Saturday or Sunday morning.
- **Today:**
  1. The edit changes the show's slides. voxxa's set still holds the old slicing, with a SHA-256 fingerprint per song (`setsource/mod.rs:210-220`, E-01).
  2. The check compares the set to FreeShow now (`setsource/mod.rs:341-367`). A changed song makes the Songs row red: "FreeShow changed N songs since I built the set. What to do: Refresh from FreeShow." (`logic.js:65`). A missing song is code 6, a slide over 3 lines is code 8 (`logic.js:64`, `:66`).
  3. The row's "Refresh from FreeShow" link calls `refresh_set_from_freeshow` (API-02), hands the new songs to the page, and runs the check again (`health.js:83-90`).
  4. Arming also re-slices the set from FreeShow when no song is under way (V22; `setsource/mod.rs:409-421`), and says "Songs armed: the set re-sliced from FreeShow" (rc10 checklist v22).
  5. While Songs is on, a refresh is refused: "Songs is running, so I kept the set as it was." FreeShow not answering: "FreeShow isn't answering, so I kept the set as it was." (`setsource/mod.rs:308-316`).
- **Planned:** the same mechanics. Two changes:
  1. S-01 gets a visible "Refresh from FreeShow" action in the set area. While following it is disabled and its label says why ("Off first, then refresh"), so the operator never meets the refusal as an error.
  2. The refresh writes the set file atomically (write to a temp name, then rename; E-01), so a crash mid-write never leaves a half file that today's-set-at-launch would then fail to read.
- **Failure paths:** the edit removed a song's show or renamed it: code 6 "I can't find N of your songs in FreeShow. What to do: check the title in FreeShow matches the plan." (`logic.js:64`). The operator edits during the service: the refusal stands; the change takes effect at the next Off then Start Songs between songs.
- **Peak moment:** the Songs row turns green after one click.
- **Last screen:** S-02 Ready.

### F-09 Running the Wednesday and Saturday prep routine

- **Stories:** US-50 … US-54.
- **Who:** the founder at the booth PC. voxxa is not part of this routine until the last step.
- **Steps (founder decision 2026-12-04 21:31 item 2; tickets file 2026-12-04 22:40):**
  1. **Wednesday 08:45:** the booth's `LighthouseSync` task runs (Canva → Planning Center plan media; tickets file 2026-12-03 21:40). It never touches FreeShow or voxxa.
  2. **After LighthouseSync:** open FreeShow and press **Sync now** in its Planning Center connection. Automatic sync on startup is off on the booth (`planningcenter.autoSync false`, tickets file 2026-12-04 22:40), so FreeShow changes only when you sync.
  3. **Close FreeShow.** Both scripts refuse while `FreeShow.exe` runs, because FreeShow's save on quit would overwrite their files (`scripts/lab/freeshow_format_songs.py:21-22`; `scripts/lab/freeshow_rotation.py:19-20`).
  4. **Format the songs** to at most 3 lines per slide, dry run first:

     ```powershell
     uv run --no-project scripts\lab\freeshow_format_songs.py --data "$env:USERPROFILE\Documents\FreeShow" --appdata "$env:APPDATA\FreeShow" --all-pco --dry-run
     uv run --no-project scripts\lab\freeshow_format_songs.py --data "$env:USERPROFILE\Documents\FreeShow" --appdata "$env:APPDATA\FreeShow" --all-pco
     ```

     It prints counts only, for example `{"shows": 3, "formatted": 3, ..., "backups": 4}` (`freeshow_format_songs.py:199`). A show edited by hand since the last run is skipped and counted as `skipped_hand_edited` unless you pass `--force`.
  5. **Refresh the rotation show** from this week's plan media:

     ```powershell
     uv run --no-project scripts\lab\freeshow_rotation.py --data "$env:USERPROFILE\Documents\FreeShow" --appdata "$env:APPDATA\FreeShow" --project-name "<this Sunday's plan>"
     ```

     The project template "Sunday" holds the rotation show, so its place in the order survives the sync (tickets file 2026-12-04 10:55 and 22:40).
  6. **Saturday:** repeat steps 2 to 5 if the plan changed. Then open FreeShow, open voxxa, load the order, and run the check until it is Ready (F-08 if a song changed).
- **Planned:** no script change in this refinement. The check gains nothing new for this routine. 06 may schedule a later task to run steps 3 to 5 from one command.
- **Failure paths:** FreeShow still running: each script refuses and writes nothing. A plan media file still downloading: the rotation script refuses ("a file is not on disk yet", `freeshow_rotation.py:20-21`). A mistake in either script: every touched file has a copy in `Documents\FreeShow-backup-YYYY-MM-DD\` (E-14).
- **Peak moment:** the Saturday check turns Ready with every song found and no slide over 3 lines.
- **Last screen:** S-02 Ready, then Off.

### F-10 Observing a shadow Sunday

- **Stories:** US-60, US-61.
- **The founder's rule:** "collect data and watch how presenter slides are moved, but don't modify the software for this in any way." (2026-12-04). This flow changes nothing in voxxa. It is here so every other flow can say what voxxa does on that day: nothing. The app stays closed, tray included, all service.
- **Steps:** follow `tmp\shadow-sunday\runbook-from-w8-review.md`. In short:
  1. Saturday: build `voxxad.exe` and `voxxa-eval.exe` from the same checkout; in voxxa, refresh the set until the check is Ready; copy the newest set file to `%APPDATA%\voxxa\shadow\2026-12-06\set.json`; close voxxa.
  2. Sunday before 9:30: start the read-only FreeShow observer (window 1) and `voxxad --shadow` with the Scarlett input (window 2).
  3. After the last song: Ctrl-C window 2, then window 1.
  4. Evening: score the shadow log against the observer's record and the tapped truth with `voxxa-eval`.
- **Failure paths:** the runbook covers them (W8 review: drop `--presenter`; Voice Clarity off; dedicated log folder).
- **Peak moment:** the evening report shows each slide move FreeShow made and when voxxa would have moved.
- **Last screen:** not a voxxa screen. The report file under `reviews/`.

### F-11 Installing a release candidate on the booth

- **Stories:** US-80, US-81, US-82.
- **Who:** the founder, between services.
- **Steps (today and planned; the rename changes paths, see 05-backend [Renaming the executable](05-backend.md#renaming-the-executable)):**
  1. Quit voxxa from the tray (**Quit Voxxa**, `tray/mod.rs:26`, `:54-56`), so no `voxxa.exe` runs.
  2. Run the installer silently: `voxxa_<version>_x64-setup.exe /S`. It installs per user (`tauri.conf.json:76-77`).
  3. Check the installed binary's PE link stamp postdates the build. The booth's `rc_install_verified.py` reads `%LOCALAPPDATA%\Voxxa\voxxa.exe`, compares the stamp at PE header + 8, and reruns the installer up to 3 times, because the NSIS installer's first silent run over an existing install can leave the old `voxxa.exe` in place (W6-12, tickets file 2026-12-04 02:18).
  4. Start voxxa from the Start menu. It opens on S-01 (planned) and loads today's set.
- **Failure paths:** voxxa still running during install: the installer cannot replace the file; quit from the tray and run again. Stamp never changes after 3 runs: stop, keep the old build, and report the installer log.
- **Peak moment:** the stamp check prints a match on the first or second run.
- **Last screen:** S-01 Simple, Off.

### F-12 Connecting Planning Center once

- **Stories:** US-40, US-33.
- **The founder's words:** "I don't want to have to plug in the planning center API and secret over and over again."
- **Today (V22):** after `pco_verify` accepts the pair, the page saves `{appId, secret}` under `voxxa.pcoForm` (`main.js:131-180`; E-04). The next launch fills the form from it. "Forget these" removes the key. The help bundle redacts both fields (`src-tauri/src/help/mod.rs:41-65`: names containing `secret` or `appid`).
- **Planned (FD-18, answered 2026-12-05 20:35 UTC):** the one-time pairing moves into the Settings tab (S-09) with T-23, and the import stays in Set-up (F-13). The pair stays in `voxxa.pcoForm` (E-04); moving it to Windows' per-user encryption is FD-23.
- **Failure paths:** the pair stops working (revoked in Planning Center): `pco_verify` fails, the page names the error and keeps the saved pair until the operator presses Forget these or saves a new one.
- **Peak moment:** next Sunday's plan list loads with no typing.
- **Last screen:** today, S-01 Simple, the loader's Planning Center import, plan imported. After T-23, S-09 Settings with the pair verified; the next import from Set-up (S-06, F-13) needs no typing.

### F-13 Checking the basics in Set-up

- **Stories:** US-10, US-40, US-47.
- **Who:** the tech lead on a Wednesday or Saturday, or the operator when voxxa picked the wrong mic or app.
- **Today:** the "Set-up guide" link reopens the four-step first-run guide (`firstrun.js:10-15`).
- **Planned (FD-40):**
  1. The operator presses "Set-up" on S-01. S-06 opens over it.
  2. Set-up shows the first menu (Songs; Songs + Scripture disabled), the import from Planning Center, and two lines: the presentation software voxxa detected and the audio input it detected, each asking "Is that right?" with a way to change it.
  3. The import reads Planning Center with the saved pair (`voxxa.pcoForm`, E-04) and never asks for it again. The one-time pairing lives in Settings (S-09), not here (FD-18, answered 2026-12-05 20:35 UTC).
  4. A change of input or app voids Ready; the next Start Listening runs the full check (FD-31). An input change raises the flag "Audio input source changed" (FD-29).
  5. The operator confirms and returns to S-01. Order, copy, and what Set-up allows while listening are per T-36 spec.
- **Failure paths:** no app or no input found: the line says so and offers Change. The import fails: the line names what failed; the saved pair stays. While listening, nothing changes for FreeShow or the follower until the operator confirms a change (per T-36 spec).
- **Peak moment:** voxxa shows "FreeShow on this computer" and the right mic, and the operator only has to say yes.
- **Last screen:** S-01, with Ready void if anything changed.

### F-14 Using Advanced mode and its console

- **Stories:** US-11, US-12, US-77.
- **Who:** the operator who drives by keyboard or pedal, and the tech lead who fixes things mid-week.
- **Today:** the "Advanced" link shows the rich page; there is no console.
- **Planned (FD-41):**
  1. The operator presses "Advanced mode" on S-01. S-03 shows the same interface, the same song and slide, plus the key list and the console. Listening, the log and FreeShow are untouched.
  2. In the console the tech lead types one of voxxa's own commands, such as reset or detect a different audio source, and presses Enter. voxxa runs it, answers in one line, and writes the command to the session log.
  3. "Simple mode" returns to S-01 with the same song and slide.
  The command list, its words and answers, and what a command may do while listening are per T-35 spec.
- **Failure paths:** a line not on the list: voxxa runs nothing, says it doesn't know that command and how to see the list, and never hands the text to a system shell (FD-41, orchestrator call). Keys typed in the console never move a slide (US-12).
- **Peak moment:** "detect a different audio source" finds the right mic in one line, with no trip to Settings.
- **Last screen:** S-03 or S-01, the view the operator chose.

## Handling Back and Esc on each screen

voxxa has no browser history and no OS back gesture. "Back" here means a Back or Not now button inside the screen.

| Screen | Esc today | Back today | Esc planned | Back planned |
|---|---|---|---|---|
| S-01 Simple (rich page) | cancels an inline slide-text edit only (`main.js:701`) | none (top level) | same | none |
| S-02 Check page | closes, nothing starts, hotkeys released (`health.js:141`, `:105-111`) | "Not now" or "Back" from the Run card (`health.js:123`) | closes to the page that opened it | **Back**, to the page that opened it (V23 brief item 3) |
| S-03 Advanced mode | none | "Simple mode" link on `#app` returns here (`simple.js:37`) | in the console, leaves the console; otherwise none. Esc never switches views mid-service. | "Simple mode" link to S-01 |
| S-04 STOP and Manual | none | none | none | none |
| S-06 Set-up | none; all keys swallowed (`firstrun.js:30`) | Back, steps 2 to 4 (`firstrun.js:49`) | returns to S-01, except on a first run (per T-36 spec) | per T-36 spec |
| S-07 Call for help | closes (`help.js:17`) | Cancel (`help.js:18`) | closes to Settings | Cancel, to Settings |
| S-11 Flags | (none today) | (none today) | never closes a flag by itself; focus stays where it was (per T-33 spec) | the flag's own close, per T-33 spec |
| S-08 Models, S-09 Settings tabs | none | Slides tab | same | same |
| S-05 Stage window | not checked in code | none | none; it is an audience-side display | none |
| S-10 Tray menu | OS closes the menu | none | same | same |
| S-04 Resume, suggestion, Off-confirm cards | closes the card (`run.js:144`); for Off-confirm that means Keep following | Not now / Keep following (`run.js:142-143`) | same | same |

Window close button: `lib.rs` registers no close handler (no `CloseRequested` in `src-tauri/src/lib.rs`), so the window follows Tauri's default. I did not verify whether closing the main window exits the app or leaves it in the tray while the hidden stage window exists. T-07 tests it on the booth before the rc ships.

## Using the keyboard

Window keys fire only when the main window has focus, no text field has focus, and no Ctrl, Alt or Meta is held (`main.js:1613-1620`). F-keys are global and work with voxxa in the background, but only while Songs is on (`hotkeys.rs:1-15`, `commands/mod.rs:273`).

| Key | Today | Planned |
|---|---|---|
| Space | `#app`: start or stop listening (`main.js:1622-1626`). `#simple` while Songs is on: HOLD (`run.js:127-133`). On a focused button: presses the button (`simple.js:43`). | Nothing, in every state (FD-04: "space bar should do nothing"; FD-33). On a focused button it still presses the button. |
| → or N | Next slide (`main.js:1627-1632`) | same; while listening, then Manual (FD-27) |
| ← or P | Previous slide (`main.js:1633-1638`) | same; while listening, then Manual |
| B or . | Blank output (`main.js:1639-1644`) | same; while listening, then Manual |
| S | Show or hide the stage window (`main.js:1645-1649`) | same |
| ? | Shortcut help toast, 10 s (`main.js:1650-1653`, `:1657-1670`) | the key list as a card; the same list shows in Advanced mode (S-03) |
| Esc | see the table above | see the table above |
| F13 | Next (global, Songs on) (`hotkeys.rs:2`, `:42`) | same, then Manual; listed in Advanced mode |
| F14 | Back (global, Songs on) (`hotkeys.rs:2-3`) | same, then Manual; listed in Advanced mode |
| F15 | HOLD toggle (global, Songs on) (`hotkeys.rs:38`) | nothing (FD-33); not listed |
| F20 | STOP FOLLOWING (global, Songs on) (`hotkeys.rs:39`) | STOP, then Manual (FD-33); listed in Advanced mode |

Today's shortcut help still says "Space — Start / stop listening" (`main.js:1659`). Planned: the key list (03 S-03) does not list Space or F15, because both do nothing.

While S-06 or S-07 is open, no window key fires (`firstrun.js:30`, `help.js:17`).

## Modeling the lifecycles

### The follower

The follower is not one enum in code. It is three independent flags on `Sent` (`dispatch.rs:28-43`) plus whether a session runs. `following()` folds them: 0 following, 1 holding, 2 stopped, and stop outranks hold (`dispatch.rs:64-66`). `hold_reason()` says why: 2 STOP, 1 the operator's HOLD, else the watchdog's reason (`dispatch.rs:74-76`).

**Today (rc.10):**

```mermaid
stateDiagram-v2
    [*] --> Off
    Off --> Arming: Start Songs after a Ready check
    Arming --> Following: set loaded, model loaded, re-arm allowed, log opened (follow 4)
    Arming --> Off: refused (no set / no model / Already running / still stopped)
    Following --> Hold: HOLD (follow 1 or 0) via Space, F15, button, /pause
    Hold --> Following: HOLD again or Resume (follow 2) via Space, F15, button, /resume
    Following --> WatchdogHold: watchdog trips (follow 5)
    WatchdogHold --> Following: healthy for clear_ms (follow 6) or Resume (follow 2)
    Following --> Stopped: STOP (follow 3) via F20, button, /panic
    Hold --> Stopped: STOP (follow 3)
    WatchdogHold --> Stopped: STOP (follow 3)
    Following --> Off: Off, or the mic is lost
    Hold --> Off: Off
    WatchdogHold --> Off: Off
    Stopped --> StoppedOff: Off
    StoppedOff --> Arming: a Ready check since the stop, then Start Songs
```

**Planned (amendment 1; FD-27, FD-33, FD-42, FD-44).** HOLD goes as an operator control, and STOP no longer lasts the
service. The follower's planned states:

```mermaid
stateDiagram-v2
    [*] --> Off
    Off --> Checking: Start Listening (any way in)
    Manual --> Checking: Start Listening
    Checking --> Following: Ready (status Listening, then Following)
    Checking --> Off: Not ready, from Off
    Checking --> Manual: Not ready, from Manual
    Following --> WatchdogHold: watchdog trips (Holding words)
    WatchdogHold --> Following: healthy for clear_ms
    Following --> Manual: STOP, a hand move, a refused move, a lost connection
    WatchdogHold --> Manual: STOP, a hand move, a lost connection
    Manual --> Off: quit or Off (per T-06 spec)
```

In Manual the mic, the aligner and the session log keep running; only moves stop (settled 2026-12-05). How these states
map onto `Sent`'s flags (the `stopped` flag, code 3, becoming Manual) is per T-03 and T-06 specs.

`Hold` and `WatchdogHold` can be true together. The drawing shows them apart for clarity. `StoppedOff` is Off with the `stopped` flag still set: `stop_listening` does not clear it, only the re-arm code 4 does (`dispatch.rs:32-35`), and the re-arm runs only when `rearm` passes (`readiness/mod.rs:71-76`).

**Illegal transitions** (each must be refused, and a test must prove it):

| From → to | How it could happen | Today | Planned |
|---|---|---|---|
| Off → Arming with no check | Listen button, Space, tray, HTTP | **allowed** (`main.js:725-733`, `:1622-1626`, `:911-913`; `http_api/mod.rs:86`) | refused; GUI ways open S-02; HTTP runs the check and starts only on Ready (FD-03) |
| StoppedOff → Arming with no check since STOP, or a red check | Off then Songs right after STOP | refused with `REARM_MSG` (`readiness/mod.rs:71-76`) | refused unless the check is **Ready** (FD-06) |
| Stopped → Following by HOLD or Resume | operator presses HOLD or `/resume` after STOP | refused: code 2 does not clear `stopped` (`dispatch.rs:55`) | Manual → Following without Start Listening and a Ready check: refused (FD-33) |
| Manual → Following by itself | FreeShow comes back, or the watchdog clears | (no Manual today) | refused; only Start Listening hands back (FD-42) |
| Any automatic move in Manual | the follower decides to move after a hand move | (no Manual today) | refused (FD-27) |
| WatchdogHold clears an operator HOLD | watchdog recovers while the operator holds | impossible: separate flags (`dispatch.rs:36-39`, `:56`) | N/A: no operator HOLD (FD-33) |
| Arming → Arming (second start) | double click, Space twice, HTTP and GUI together | serialized by `ARMING` (`setsource/mod.rs:383`), second gets "Already running" (`commands/mod.rs:484`) | same, and the GUI disables Start while arming |
| Following → set replaced | Refresh during the service | refused: "Songs is running, so I kept the set as it was." (`setsource/mod.rs:308-316`) | same, and the S-01 action is disabled with its reason |
| Any move while the position is unknown | the follower decides to move | refused: no conductor move until `confirm_position` (`dispatch.rs:77-91`) | same; F-05 and F-07 put the follower here on purpose |

### The watchdog hold

The watchdog runs only during a session (`readiness/mod.rs:78-84`). It ticks every `tick_ms` and trips on the first threshold crossed. Thresholds come from `watchdog.json` (E-07), else the defaults (`watchdog.rs:36-50`):

| Reason (`reason_code`) | Trips when | Default | Booth file | `get_status` code | Hold sentence |
|---|---|---|---|---|---|
| `audio_gap` (1) | no audio chunk for `gap_ms` | 2,000 ms | default | 3 | "I've lost the sound feed. Holding slide n of m until it's back." |
| `decoder_stall` (2) | voice heard, no decoded window for `stall_ms` | 20,000 ms | 30,000 ms | 4 | "I can't make out the singing. Holding slide n of m until I hear it clearly." |
| `slow` (3) | pass-time p95 over `p95_window_ms` above `slow_p95_ms` | 4,000 ms over 30,000 ms | 30,000 ms | 5 | "I'm running slow. Holding slide n of m until I catch up." |
| `sound_no_words` (4) | sound `sound_over_floor_db` over the floor for `sound_no_words_ms` with no words | 10 dB, 30,000 ms | default | 6 | "I'm hearing sound but no singing. Holding slide n of m until a song starts." |
| `remote_session` (5) | a remote desktop session | — | — | 0, no hold sentence (`watchdog.rs:232`) | — |

Hold sentences: `src/health/logic.js:13-25`. Booth values: tickets file (watchdog widening FA-126).

```mermaid
stateDiagram-v2
    [*] --> Healthy
    Healthy --> Tripped: a threshold crossed (follow 5, reason r)
    Tripped --> Tripped: another reason crosses (reason updates)
    Tripped --> Healthy: healthy for clear_ms (follow 6)
    Tripped --> Healthy: operator Resume (follow 2), drops all reasons next tick
    Healthy --> [*]: session ends
    Tripped --> [*]: session ends
```

Self-clear: every reason clears after `clear_ms` healthy (`watchdog.rs:64-66`, `:181`). A cause that persists trips again on the next tick. Resume drops all reasons through `take_resume` (`readiness/mod.rs:64-66`).

**Illegal transitions:** the watchdog's clear releases an operator HOLD or a STOP: impossible by the flag rules above. The watchdog trips while Off: impossible, it exists only inside a session.

### The set's freshness against FreeShow

The set (E-01) is a snapshot of FreeShow's slides for the plan's songs. Its freshness is known only when voxxa asks FreeShow.

```mermaid
stateDiagram-v2
    [*] --> None
    None --> LoadedFromDisk: launch finds a set built today (no FreeShow call)
    None --> Built: plan loaded and sliced from FreeShow
    LoadedFromDisk --> Checked: check or arming compares it to FreeShow
    Built --> Checked: check or arming compares it to FreeShow
    Checked --> Fresh: every song matches
    Checked --> Changed: code 7, a song's fingerprint differs
    Checked --> Missing: code 6, a title names no FreeShow show
    Checked --> Long: code 8, a slide over 3 lines
    Checked --> Unknown: FreeShow not answering
    Changed --> Built: Refresh from FreeShow (Off only)
    Missing --> Built: fix the title in FreeShow, then Refresh
    Long --> Built: run the formatter, then Refresh
    Unknown --> Checked: FreeShow answers, Check again
    Fresh --> InUse: Start Listening (arming re-slices unless mid-song)
    InUse --> Fresh: Off
```

Sources: launch load `setsource/mod.rs:454-481`; check codes `setsource/mod.rs:266-285`, `:341-367`; refresh guard `:308-316`; re-slice at arming `:409-421`, `:434-450`.

**Illegal transitions:** InUse → Built (refresh while following): refused, see the follower table. LoadedFromDisk → InUse with no comparison: impossible today, because arming re-slices from FreeShow (`commands/mod.rs:251-253`), and planned, because the check always compares first.

### The session record

One session log (E-02) per start (today Start Songs; planned Start Listening). The log stays open in Manual, so Start
Listening from Manual continues the same log (settled 2026-12-05).

```mermaid
stateDiagram-v2
    [*] --> Opening: Start Songs arms
    Opening --> Open: file created with create_new, start line written
    Opening --> [*]: name taken or folder not writable (start refused)
    Open --> Open: status, action, trace, tick lines appended
    Open --> Closed: Off (stop line, reason stopped)
    Open --> Closed: mic lost (stop line, reason device_lost)
    Open --> Abandoned: app or PC dies, no stop line
    Abandoned --> Continued: planned, next Start Listening today writes resumes
    Closed --> Swept: older than 14 days, deleted when a session opens
    Abandoned --> Swept: older than 14 days
```

Sources: name, `create_new` and suffix `session/mod.rs:257-296`; 14-day sweep `session/mod.rs:22-23`, `:217-226`; stop line `commands/mod.rs:329-333`.

**Illegal transitions:** two Open logs at once: refused by `Sessions.begin` ("Already running", `commands/mod.rs:478-485`). Appending to a Closed log: no code path reopens a file (each start makes a new name). Overwriting an existing log: refused by `create_new` (`session/mod.rs:279`). Planned: rewriting an Abandoned log to add a stop line is illegal too; the continuation is a new file that names the old one, so the evidence stays as it was written.

## Open questions

Owner: the founder. Each has my recommended answer. Answer them in `07-founder-decisions.md`: 1 is FD-03 (07 recommends
a Ready under 60 s old rather than one since the last stop), 2 is FD-04 (07 recommends that Space does nothing while Off,
as 01 and 03 say), 3 is FD-17, 4 is FD-05, 5 is FD-13. Questions 1, 2 and 4 were answered on 2026-12-05 06:17 UTC; 07's Answer
column holds the founder's words and the reading this doc follows. Amendment 1: FD-33 makes Space do nothing at all (2), FD-42
settles 3 (no resume by itself), and FD-32 keeps plain tray labels (4).

1. **Does the HTTP start obey the check?** Today `POST /api/v1/listen/start` starts with no check. **Recommend:** yes. Refuse with 409 unless a Ready check ran since the last stop. A Stream Deck button that starts following without the check is the same hole as the Listen button.
2. **What does Space do while Off?** The V23 brief says Space never starts or stops, and also that it starts through the check. **Recommend:** Space opens the check page while Off and Stopped, and toggles HOLD while following. It never stops listening. Start still needs the Start Songs press on the check page.
3. **When FreeShow comes back mid-service, may voxxa resume by itself?** **Recommend:** no. Hold until the operator answers the Resume card, because FreeShow may reopen on a different slide.
4. **Does the tray's Start survive?** **Recommend:** rename it "Start Songs" and make it show the window with the check page. A tray start with no check is a fifth way in.
5. **After a crash, should voxxa offer to resume without being asked?** **Recommend:** yes, as one status sentence on launch ("I found this morning's session. Start Songs to pick up where FreeShow is."), with no auto-start. The position comes from FreeShow's live output, never the old log.
