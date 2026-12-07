# 02 · Technical requirements: how the refined voxxa works

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the founder 2026-12-05 20:35 UTC ("Yes to all", `07-founder-decisions.md`).

**Status:** Approved (the Pre-Code Gate passed). **Approved:** 2026-12-05 06:17 UTC by the founder (FD-01).
**Written:** 2026-12-05 by refine-prd-trd (Opus), read-only on `C:\dev\voxxa-newton` at `main` d73532c (rc.10).
**Cites:** `01-prd.md` (US-10 … US-84, M1 … M9). Screens S-xx, flows F-xx, entities E-xx, endpoints API-xx and tasks T-xx belong to docs
03 to 06; the IDs used here were made final when the pack was integrated (2026-12-05, `00-README.md`).

## Reading this document

This TRD says how the refinement works and what it costs. Every claim about the code carries `file:line` at d73532c unless it names
another source. A claim marked **(inferred)** was reasoned, not measured. A claim marked **(unverified)** could not be checked from this
seat; § [Sources and limits](#sources-and-limits) says why.

| Section | Answers |
|---|---|
| [Choosing the stack](#choosing-the-stack) | What exists, why it stays, what it costs |
| [Ranking the quality attributes](#ranking-the-quality-attributes) | What wins when two goals collide, with numbers |
| [Budgeting the latency from singer to slide](#budgeting-the-latency-from-singer-to-slide) | Every stage, its cost now, its target for 1 s, and what needs shadow data |
| [Drawing the architecture](#drawing-the-architecture) | C4 levels 1 and 2 with trust boundaries |
| [Authorizing actions](#authorizing-actions) | Who can make voxxa do what |
| [Storing data](#storing-data) | Set files, sessions, saved choices, credentials, the watchdog override |
| [Handling errors](#handling-errors) | FA-102 holds, human messages, logs |
| [Running the environments](#running-the-environments) | One PC, rc tags, the installer, rollback |
| [Observing the system](#observing-the-system) | Logs, reports, and the one thing a human sees |
| [Securing secrets and lyrics](#securing-secrets-and-lyrics) | Secrets, the FreeShow password, lyrics on the PC |
| [Recording the one-way doors](#recording-the-one-way-doors) | ADR candidates, citing the ADRs that exist |
| [Testing at agreed seams](#testing-at-agreed-seams) | The seams each slice tests through |
| [Answering the open questions](#answering-the-open-questions) | Founder's calls, each with a recommendation |

## Choosing the stack

The refinement adds no framework and no runtime dependency. It keeps the stack that produced the first green follow and changes one build
feature (the GPU recogniser).

| Layer | What exists | Why it stays | What it costs |
|---|---|---|---|
| Shell | Tauri 2.12 (`src-tauri/Cargo.toml:50`), WebView2, per-user NSIS and MSI (`tauri.conf.json` `bundle.windows`) | Small installer, Rust core, one window API on three OSes | WebView2 is a second process tree with its own memory; the UI talks to Rust over IPC only |
| Core | Rust, tokio 1 (`Cargo.toml:61`); one blocking listening thread (`listen.rs`) | Deterministic loop, replayable logs (ADR-013, ADR-014) | Dispatch runs on the listening thread (`commands/mod.rs:295`), so a slow FreeShow call delays the next decode (US-26) |
| Audio in | cpal 0.15 WASAPI shared mode (`Cargo.toml:68`), resample to 16 kHz mono, Silero VAD via `voice_activity_detector` 0.2 (`Cargo.toml:72`) | Works with the booth's Scarlett Solo at 48 kHz × 2 | cpal 0.15 ignores the silent-buffer flag, so Windows "Voice Clarity" silence is indistinguishable from signal (ticket 2026-12-04 19:37) |
| Recogniser | whisper-rs 0.13 → whisper.cpp 1.7.1, no GPU feature today (`Cargo.toml:75`; strategy reader (2)); decoder set per Songs start (`transcription/mod.rs:72-84`) | Offline, on the PC, lyrics never leave (ADR-007) | CPU Tiny passes 2.25 s median on 4 cores; the 1 s goal needs the GPU (§ Latency) |
| Follower | Conductor + evidence tracker (`aligner/mod.rs`, `aligner/evidence/mod.rs:53-56`: threshold 0.35, decay 0.3, `min_dwell_ms` 1500) | 26 of 26 moves right on 2026-12-04 (FA-127) | Words-only placement floors at about 2 s (§ Latency) |
| Presenter | FreeShow driver v2 over REST on port 5506 (`presenters/freeshow.rs:1`, `:41`), reqwest 0.12 rustls (`Cargo.toml:79`) | The booth's presentation app; read-back verify per move (FA-102) | FreeShow answers getters on a 50 ms poll (strategy reader (1a), FreeShow `electron/utils/api.ts:267`) |
| GUI | Vite 6 vanilla JS, no framework (`package.json:17`); one token block in `main.css:1-26` (ADR-037) | Fits the line budgets; no npm runtime dependency | Two pages share one DOM; the e2e harness keys on `#simple` (`e2e.mjs:127`) |
| Updates | tauri-plugin-updater 2.14, operator-initiated, minisign-signed artifacts (ADR-020) | No network call at startup; monotonic versions | Logs an ERROR at each start while releases are drafts (US-84) |
| Lab and prep | Python stdlib scripts under `scripts/lab/` run with `python -I` or `uv` (ADR-027): formatter (W7), rotation (W6), observer (W8) | Touch FreeShow's files only with FreeShow closed | Each script is capped at 250 lines |
| Tests | `cargo test --features cli` (385 passed at V22, `status.md:61`), `npm run test:gui` (Node test runner, `package.json:12`), `test:gui:e2e` headless Edge (594 checks), `voxxa-eval` replay gate (ADR-015) | The gates every lane already runs | The e2e harness leaks headless Edge processes on interrupt (ticket 2026-12-04 07:45) |

**The one stack change:** the recogniser gains a Vulkan build (whisper-rs feature `vulkan`). ADR-021 § 3 proposed it as a dev-only build;
this TRD proposes it ships in the installer with a CPU fallback (§ [One-way doors](#recording-the-one-way-doors), door D1). It needs only
`vulkan-1.dll` from the GPU driver at run time (strategy reader (2); V24 start test with no `VULKAN_SDK` and `PATH` cut to Windows: runs on
the GPU).

## Ranking the quality attributes

When two attributes conflict, the higher rank wins. Each has a number and a measurement.

| Rank | Attribute | Number | Measured by |
|---|---|---|---|
| 1 | **Safety of moves** (FA-102) | 0 moves outside the loaded set; 0 moves without a matching read-back; wrong moves ≤ 1 per 10 songs; 0 lyrics hidden mid-song; 0 shown during talk | `voxxa-eval --service-report` against tapped truth (US-61); dispatch lines (US-62) |
| 2 | **Latency** (FA-104) | First sung word to slide visible: median ≤ 1.0 s, p90 ≤ 1.5 s; interim median ≤ 2.0 s with the GPU build; decision to command p95 ≤ 100 ms (ADR-022 § 1) | Per-move lag on the dispatch line (US-20); shadow and live Sundays scored |
| 3 | **Override** | STOP, Next, Back, Blank acknowledged in the window ≤ 100 ms; no automatic move sent after STOP or a hand move (Manual; FD-27, FD-33) | e2e timing on the window; session-log `trace` lines |
| 4 | **Availability in the service** | 0 crashes per service; restart to following ≤ 30 s (US-44); a watchdog hold clears ≤ `clear_ms` (10 s default, `readiness/watchdog.rs:47`) after its cause | Session logs; booth runs |
| 5 | **Resource fit on the booth PC** | GPU memory ≤ 1,400 MiB of 2,048 with FreeShow running (V24: Base 1,335); FreeShow's output shows no visible stutter on a move; pass p95 ≤ 0.35 s on GPU Base | V24 bench rows; the V24-05 FreeShow stutter check |
| 6 | **Operability** | Launch to following ≤ 60 s and ≤ 2 presses (M6); a check verdict ≤ 5 s (M7) | Timed booth runs |
| 7 | **Privacy** | 0 lyrics, titles or heard words in logs, fixtures, commits or the help bundle | Lane scan per commit (0 hits); `help/mod.rs:70-76` leaves setlists out |
| 8 | **Maintainability** | Every module inside its line cap (`scripts/loc_budget.py`); CI gates green | Budget exit 0 per PR |

Two conflicts are already settled by this ranking. A faster move that skips the read-back loses to rank 1, so the read-back stays even
when the pre-read goes (§ Latency, stage 8). A lower word floor that saves 0.4 to 0.6 s loses to rank 1 until shadow data shows music and
applause do not score as lyrics (strategy reader, option "Lower the word floor").

## Budgeting the latency from singer to slide

### Reading the budget

The clock starts when the singer sings the first word of a new segment (T = 0) and stops when the new slide is fully on FreeShow's
output. Each row names its mechanism with `file:line`, what it costs now on the booth's rc.10 build (CPU Tiny, booth decoder flags), what
it costs with the GPU build (Vulkan Base, booth flags), the target that reaches 1 s, and whether the target needs shadow Sunday data first.

Sources for the numbers: the V22 review on the booth CPU (`status.md:62`; tickets 2026-12-05 00:45); the V24 GPU bake-off on public WAVs
(`tmp/v24-gpu/table.md`, `eval.md`; tickets 2026-12-05 03:40); the strategy reader's trace of one move (`tmp/strategy-readers.txt`,
"Trace one slide change end to end"); ADR-030's onset lab.

### The stages

| # | Stage | Mechanism | Cost now (CPU Tiny) | Cost with GPU Base | Target for 1 s | Shadow data first? |
|---|---|---|---|---|---|---|
| 1 | Capture to the loop | cpal callback, resample to 16 kHz, mpsc to the loop | ~10 ms per chunk (strategy reader, inferred) | same | ~10 ms | No |
| 2 | Voice latch | Silero VAD, `MIN_SPEECH_MS` 250 (`vad/mod.rs:28`); applies only after silence, mid-song the latch is already on | 0 mid-song; up to 250 ms on a song start | same | Unchanged (the onset detector in stage 5b has its own, faster trigger) | No |
| 3 | Wait for the next decode | `HOP` 1 s (`listen.rs:74`); the gate skips a hop when the loop is more than one hop behind (`listen.rs:194`) | 0–3 s, mean ~1.5 s: a 2.3 s pass skips two boundaries, so decodes start about every 3 s (inferred) | 0–1 s, mean ~0.5 s | 0–0.5 s, mean ~0.25 s with `HOP` 500 ms (US-25), only once pass p95 ≤ 0.4 s | No (replay fixtures re-recorded; ADR-014) |
| 4 | Decode one window | `WINDOW` 5 s (`listen.rs:77`), whisper.cpp greedy, `DecoderSettings::app()` = `temperature_inc` 0, `max_tokens` 48, `reuse_state` (`transcription/mod.rs:72-79`) | Median 2,254 ms, p95 2,459 ms (V22 review); V24 worst p95 5,082 ms over 3 takes | Median 253–274 ms, worst p95 314 ms (V24) | p95 ≤ 300 ms | No |
| 5a | Hold for 4 new words | Stitcher `MIN_WORDS` 4 (`transcription/recognizer.rs:91`, `:116`); the conductor drops transcripts under 4 words | ~0 extra: a 3 s cadence carries ≥ 4 new words | Binds: 4 new words take ~1.5–2 s of singing at ~2 words/s (inferred) | Keep 4 (rank 1). Bypass it with 5b | Yes, before any change to 4 |
| 5b | Fire on the next line's onset (not built) | ADR-030: arm on heard words, fire on the vocal onset after a breath | n/a | n/a | ≤ 300 ms from the onset; lab median 0.18 s (T1) and 0.04 s (T2) at 1 s passes | **Yes**: the detector found 2 of 11 slide starts over a full band (P1); the early-fire rate on the booth feed is unknown |
| 6 | Score and decide | `score_all_songs` partial ratio over a 40-word buffer, then the tracker (threshold 0.35, margin 0.05, `evidence/mod.rs:53-56`); a section start needs two transcripts (strategy reader) | ~0.3–0.4 s for a 5-song set (inferred from 70 ms per song on the dev PC); +1 cadence on a section start | same scoring cost; the extra cadence is ~1 s | ≤ 50 ms: inside a song, score only the current and next song (measure first); a section start on one transcript only if shadow data shows 0 wrong starts. T-34 goes further: while the current song and the next song's first lyric slide explain the newest words, the all-songs score is skipped (target ≤ 10 ms, inferred), and a song boundary costs what a move inside a song costs instead of 1–2 extra cadences or the 5 s blank (T-34 spec § 4.4, § 5) | Yes, for the one-transcript section start |
| 7 | Dwell guard | `min_dwell_ms` 1500 (`evidence/mod.rs:56`) since the last move | ~0 at a 3 s cadence | Binds on lines shorter than ~3 words (strategy reader (4)) | Keep 1,500 ms until shadow data; then 800 ms if 0 double moves | Yes |
| 8 | Send to FreeShow and verify | `rt_handle.block_on(dispatch)` on the listening thread (`commands/mod.rs:295`); `get_output` pre-read, `index_select_slide`, `get_output` verify; send timeout 3 s, verify 750 ms (`freeshow.rs:42-45`) | ~150–200 ms (FreeShow's 50 ms getter poll, inferred) | same | Send ≤ 100 ms p95 after the decision (ADR-022 § 1); verify after the send, off the listening thread, holding on a mismatch as today | No (measured on the booth with FreeShow running) |
| 9 | FreeShow's transition | FreeShow text fade, 500 ms sine, restored on 2026-12-05 (FD-38). Set to 100 ms on 2026-12-04 between 16:37 and 22:54. Round 2 credited it to founder decision 1 (21:31); not confirmed. | 500 ms | 500 ms | 500 ms, kept (FD-38). The 1 s goal counts to the slide command, where the change starts; the fade runs after it (FD-37: "responding within a second at longest upon hearing and interpreting input") | No |

### Adding it up

| Path | Model total, first word to slide visible | Evidence |
|---|---|---|
| Now: CPU Tiny, words only | ~3.5–4.5 s; V24 estimates ~4.3 s | Strategy reader (1b), inferred; the lab measured 3.28 s and 3.84 s median at 2.6 s passes |
| Now on rc.10, as the check page reads | Passes of 7.9 s ("My passes take 7.9 s on this PC", `seris.png`) put moves 8 s or more late | The cause is not known; see § [The rc.10 regression](#the-rc10-regression) |
| GPU Base, words only | ~1.9 s estimated | V24 (eval audio time + median pass, inferred) |
| GPU Base, words only, with targets 3, 6 and 8 met | ~1.6–1.8 s (inferred) | The 4-word floor (stage 5a) dominates; lab words-only floor 1.90 s (T1) and 2.12 s (T2) at 1 s passes (ADR-030 Context) |
| GPU Base, onset-fired move (5b) | ~0.2–0.5 s from the onset to the change starting: detect ≤ 50 ms + send ≤ 100 ms, the words having armed the move during the previous line (inferred); FreeShow's 500 ms fade then runs (FD-38) | ADR-030 lab: 0.18 s and 0.04 s medians |

**The 1 s goal needs both the GPU build and the onset trigger.** The GPU build alone brings the median to about 1.9 s. The 4-word floor
then binds, and lowering it trades rank 1 for rank 2. Only an onset-fired move, armed by words, gets under 1 s; words-only moves remain the
fallback at about 2 s.

### Ordering the latency work

1. **Explain rc.10's lag (US-22)** from the session start and stop lines: model, decoder, pass median and p95, arm-to-listening time.
2. **Ship the GPU build with a CPU fallback (US-21)**: the largest measured gain, 2.25 s → 0.26 s per pass. Clears V24-01 … V24-05
   (delay-load `vulkan-1.dll` with CPU fallback; a clean out-of-memory failure; the 23.6 s first-run warm-up; the backend on the log's
   start line; the FreeShow stutter check).
3. **Move the send off the listening thread and measure stage 6** (US-26): no shadow data needed.
4. **Score shadow Sunday 2026-12-06** to get the operator's own lag (the bar voxxa must beat) and the first real-feed onset data.
5. **Onset trigger, default off (US-24)**, then **`HOP` 500 ms (US-25)**, each gated on its shadow numbers.

### The rc.10 regression

The founder reports rc.10 "lags a bit more actually than it did before". Three hypotheses, ranked; none is measured.

1. **A bigger model was loaded** (inferred): 7.9 s on the check page is inside CPU Base's range (5.2 s median, 6.6 s worst p95 in V24) and
   far above CPU Tiny's 2.5 s. `voxxa.lastModel` reloads at launch (`main.js:1047-1050`).
2. **Load on the 4 cores**: FreeShow took ~67 % of a core and the agent session's hooks ~40 % on 2026-12-04 19:40 (tickets, session 1333).
3. **The arm-time re-slice** (V22 piece 3) adds one `get_show` per song before listening starts (~50 ms each, V22-05). This delays the
   start of listening; each move is unaffected.

The session log's `start` line carries the decoder (rc.10 checklist line 1) and the `stop` line carries `passes {n, median, p95, max}`
(V21 review). Reading those lines, numbers only, settles it.

## Drawing the architecture

### Level 1: context

```mermaid
flowchart LR
  subgraph booth["Trust boundary: the booth PC, one Windows user"]
    op(["Operator<br/>pedal F13 F14 F15 F20, keyboard"])
    tl(["Tech lead<br/>Wednesday, Saturday"])
    voxxa["voxxa app<br/>listens, follows, moves slides"]
    fs["FreeShow 1.6.7<br/>the set, the slides, the output"]
    lab["Prep scripts<br/>formatter, rotation, observer"]
    mic["Scarlett Solo USB<br/>the singers' mix"]
    gpu["GTX 960, 2 GB<br/>Vulkan driver"]
  end
  pco[("Planning Center Services<br/>the plan")]
  lhs["LighthouseSync<br/>Canva to Planning Center"]
  gh[("GitHub Releases<br/>installers, latest.json")]
  hf[("Hugging Face<br/>Whisper models")]

  mic -->|"48 kHz audio, WASAPI shared"| voxxa
  op --> voxxa
  tl --> fs
  tl --> lab
  voxxa -->|"REST :5506, API password<br/>read show, move slide, read back"| fs
  lab -->|"files, FreeShow closed"| fs
  voxxa --- gpu
  fs -->|"Sync now, by hand"| pco
  lhs --> pco
  voxxa -.->|"operator asks for an update<br/>minisign-checked"| gh
  voxxa -.->|"model download, SHA-256 checked"| hf
```

Trust boundaries:

- **The booth PC** is one trust zone run by one Windows user. voxxa, FreeShow and the prep scripts trust each other's files only as far
  as each file's schema check goes; FreeShow's REST API still needs its API password (`freeshow.rs`, Bearer only).
- **The internet** is untrusted. voxxa reaches it only when a person asks: an update (signature checked, ADR-020) or a model download
  (SHA-256 checked, FA-113). FreeShow carries the order from Planning Center (A3). voxxa keeps one Planning Center path, Set-up's
  import with the saved pair, started by a person (FD-18, answered 2026-12-05 20:35 UTC).
- **voxxa's own HTTP API** binds `127.0.0.1` only and needs a bearer token on every route (`http_api/mod.rs:4-8`).

### Level 2: containers inside voxxa

```mermaid
flowchart TB
  subgraph app["voxxa.exe, one process; trust boundary: Rust owns every write and every network call"]
    subgraph ui["WebView2 GUI: full page, one-line page, check, Run card"]
      gui["main.js, src/simple, src/health, src/run"]
      ls[("WebView localStorage<br/>9 voxxa.* keys")]
    end
    cmd["Tauri commands<br/>commands/mod.rs"]
    loop["Listening loop<br/>listen.rs: VAD, hop, window"]
    rec["Recogniser<br/>whisper.cpp, CPU or Vulkan"]
    cond["Conductor and tracker<br/>aligner/"]
    disp["Dispatch, FA-102 bounds and read-back<br/>dispatch.rs"]
    drv["FreeShow driver v2<br/>presenters/freeshow.rs"]
    set["Set source<br/>setsource/"]
    rdy["Readiness: check, watchdog, STOP, Manual<br/>readiness/"]
    ses["Session log<br/>session/"]
    hk["Global hotkeys<br/>presenters/hotkeys.rs"]
    api["Local HTTP API :7575<br/>127.0.0.1, bearer token"]
  end
  files[("%APPDATA%\\voxxa<br/>sets, sessions, watchdog.json, models")]
  fs["FreeShow REST :5506"]

  gui <-->|"IPC: invoke, events"| cmd
  gui --- ls
  cmd --> set & rdy & loop
  loop --> rec --> cond --> disp --> drv --> fs
  set --> drv
  rdy --> disp
  hk --> rdy
  api --> cmd
  ses --> files
  set --> files
  rdy --> files
```

The boundary inside the process: the GUI holds no secret beyond what the operator typed, makes no network call (the CSP allows
`connect-src ipc:` only, `tauri.conf.json` `security.csp`), and reaches Rust through commands. Rust validates every command's input at
the boundary.

## Authorizing actions

voxxa has no accounts. Authority comes from where an action starts.

| Actor | Can | Cannot |
|---|---|---|
| Operator at the window, pedal or Stream Deck | Start Listening, STOP, Next, Back, Blank, switch between Simple and Advanced mode, run the check | Change a FreeShow show; start following past a blocking check (US-14) |
| Tech lead at the window | Everything above, plus load or refresh the set, pick a FreeShow project (US-30), change settings, Call for help | Refresh while a session runs (refused, ADR-038 D8) |
| Local HTTP client with the token | The routes in `http_api/mod.rs`, including `POST /api/v1/listen/start` (`:86`) | Start past a blocking check (US-14 failure case); reach voxxa from another machine (`127.0.0.1` only) |
| voxxa toward FreeShow | Read shows, projects and the output; select a slide by index; clear the slide | Write a show (the formatter does that with FreeShow closed); move outside the set (FA-102) |
| Prep scripts | Write FreeShow's files with FreeShow closed, with a backup first (W6, W7) | Run while `FreeShow.exe` runs (exit 2) |

## Storing data

voxxa keeps everything on the booth PC, under the roaming profile `%APPDATA%\voxxa` (`dirs::data_dir()`), plus the WebView's
localStorage. `05-backend.md` owns the entity definitions (E-01 … E-18, named in the first column).

| Data | Where | Shape and lifetime | Who writes, who reads | Refinement change |
|---|---|---|---|---|
| Set file (E-01) | `%APPDATA%\voxxa\sets\<YYYY-MM-DD>-<fnv1a>.json` (`setsource/mod.rs:96-97`) | `{v, built_at, presenter, songs: [{title, app, slides: [{app_index, text}], sections}]}` (ADR-038 § 4); holds slide text, so it stays on the PC; never overwritten with `app: null` (ADR-038 D8) | `setsource` writes at build; `today_app` reads at launch (`setsource/mod.rs:471`) | Gains the FreeShow project id and the show `timestamps.modified` per song (US-30, US-34) |
| Session log (E-02) | `%APPDATA%\voxxa\sessions\session-YYYYMMDD-HHMM[-N].jsonl`, 14-day sweep (`session/mod.rs:23`, `:244-245`) | Schema v1 (ADR-013); numbers only; one file per Start | `session` writes; `voxxa-eval` reads | Dispatch lines gain lag ms (US-20); a day record groups the files (US-45) |
| Service day record (E-16, new) | `%APPDATA%\voxxa\services\<YYYY-MM-DD>.json` (proposed path) | Index of the day's session files, the set file, totals; no text | Written at each Stop; read by "Past services" (US-45) | New; never deletes a session file |
| Saved choices (E-03 … E-06, E-18) | WebView localStorage, 9 keys: `voxxa.firstLaunchDone`, `audioDevice`, `presenterForm`, `lastModel`, `smartConfig`, `language`, `httpApi`, `recentSetlists`, `pcoForm` (strategy reader Q1d; `main.js:131`) | JSON per key, no version field today | GUI | One version key and per-key fallback (US-46); `pcoForm` deleted after US-33 |
| Hold state across restart (E-17, new, FD-12) | `%APPDATA%\voxxa\hold.json` (proposed path) | `{holding, stopped, at}` | `readiness` on each change; read at launch | New, if the founder answers PRD Q6 yes |
| Watchdog override (E-07) | `%APPDATA%\voxxa\watchdog.json`, any subset of `{slow_p95_ms, stall_ms, clear_ms}`, read at each session's start (`readiness/watchdog.rs:55-56`); defaults 4,000 / 20,000 / 10,000 (`:42-47`) | Hand-written; the app never writes it | Founder writes; watchdog reads | None. The booth override (30,000 / 30,000 / 5,000, FA-126) comes off after one green Sunday on the defaults (US-72) |
| Models (E-08) | `%APPDATA%\voxxa\models` (strategy reader), downloaded from Hugging Face (`transcription/mod.rs:39`), SHA-256 checked | Tiny, Base, Small, Medium on the booth | Downloader; recogniser | GPU build picks the largest model that fits (US-21) |

**Caching.** voxxa caches FreeShow's show list at connect (`freeshow.rs:320-329`) and each show's layout length per show. The set file is
the cache of what FreeShow held at build time. Staleness rules: re-slice at Start (V22), one `get_shows` between songs to compare
`timestamps.modified` (US-34; whether a layout edit bumps `modified` is **unverified**, strategy reader O5), Refresh refused while a session
runs.

**Backups.** The set and session files are evidence; losing them costs reports and never a service. The prep scripts back up
FreeShow's files before each write (W6, W7). No other backup is added.

**Migrations.** localStorage keys gain a version key; a reader keeps unknown keys and fills new ones with defaults; nothing clears storage
(US-46). Set files carry `v`; a reader refuses a newer `v` with a sentence and loads nothing.

## Handling errors

### The FA-102 rule decides what an error does

voxxa moves only to slides of the loaded set, only on the audio chain's decision, only after bounds checks against its map and a
matching read-back. Out of range or a read-back mismatch means: no move, hold, red, logged with the numbers, no timer, no blind retry
(FA-102). Every new code path in this refinement inherits it:

| Failure | What voxxa does | What the human sees (first person, FA-110) |
|---|---|---|
| FreeShow does not answer a move within 3 s (`freeshow.rs:42`) | Holds; the next decision waits for a successful read | "FreeShow isn't answering. Holding slide n of m." |
| Read-back does not match | Holds; logs `result: refused`, `reason_code` (V21) | "FreeShow didn't land where I sent it. Holding. Move it by hand." |
| Song in the order not in FreeShow | Check blocks (PRD Q2); in a run, holds that song | "I don't have this song in FreeShow. You're driving until the next song." |
| FreeShow changed a song mid-service | Holds that song; suggests only | "FreeShow changed the next song. I'll suggest on it; you move it." |
| Re-anchor finds a show not in the set | Starts in "listening for a song"; sends nothing | "FreeShow is showing something not in today's set. I'll wait for a song." |
| GPU load fails or runs out of memory | Falls back: smaller model on the GPU, then Tiny on the CPU | "I'm running on the processor, so I'll be about 4 s late. Tell the tech lead." |
| Input delivers bit-exact zeros for 10 s | Red row; watchdog `audio_gap` | "I hear nothing from Microphone (Scarlett Solo USB). Check Windows Sound: turn off Voice Clarity and audio enhancements." |
| Project list request times out (2 s) | Keeps the last set | "FreeShow didn't send its projects. Open FreeShow, then press Refresh." |
| The check cannot run | Not ready | "I couldn't run the check. Press Check again." (`logic.js:85`) |

Every sentence says what went wrong and the one thing to do. `03-uiux-and-handoff.md` owns the final copy deck.

### Mapping errors to messages

- Rust returns typed errors with a numeric code; the GUI maps the code to a sentence from one table (`src/health/logic.js` style: pure,
  tested in Node). No Rust error string reaches the window.
- A request a client must not wait on gets a client timeout shorter than FreeShow's 10 s poll answer (strategy reader: an unknown project
  id gets no reply, REST waits 10 s then answers 204). Project reads use 2 s.
- The listening loop never panics on a presenter error; it logs and holds.

### Logging errors

- Technical detail goes to the app log; numbers only to the session log (ADR-013 amendment 1, 2).
- One `dispatch` line per move: sent or refused, the reason code, and lag ms (US-20).
- One `status` line when FreeShow is lost and one when it answers again, each with a numeric reason code (US-76, FD-02).
- WARN only for something a person should act on: the normal stop race in `listen.rs` logs at INFO (rc.6 ticket), and the updater logs
  nothing above INFO on draft releases (US-84).

## Running the environments

### One PC is the booth and the build machine

FA-92 and TELOS C0: there is no second machine. The rules that follow from it:

| Rule | Why |
|---|---|
| No cargo, npm or e2e run during a service or a shadow Sunday | Builds take the 4 cores; the V24 cold Vulkan build took 14 min 39 s |
| Every local release build sets the V0 whisper.cpp flags first (`CMAKE_C_FLAGS_RELEASE`, `CMAKE_CXX_FLAGS_RELEASE` = `-MD -O2 -Ob2 -DNDEBUG`, ADR-021 § 1) and runs `check-msvc-release-flags.sh` | The 2026-12-04 19:09 release build had no `-O2` (tickets 2026-12-05 03:45) |
| The GPU build uses its own target folder (`C:\dev\vulkan-target` in V24) | A feature change does not rebuild `whisper-rs-sys` in a shared target |
| Every lane checks for leftover headless Edge before a run, and the e2e harness kills its browser on exit, error and signal | 120 to 132 leftover `msedge` processes (~5.9 GB) drove low-memory stops (tickets 2026-12-04 07:45, 18:40) |
| FreeShow stays closed while a prep script writes its files | The scripts refuse otherwise (exit 2) |

### Environments

| Environment | What | Secrets |
|---|---|---|
| Dev | `npm run dev` + `tauri dev` in a worktree; voxxad and voxxa-eval with `--features cli` | none; `VOXXA_FS_KEY` from the shell when a lab run talks to FreeShow |
| CI | GitHub Actions `ci.yml` (three OSes) and `build.yml` (portable AVX/AVX2/FMA, `GGML_NATIVE` off, `-O2`) | Signing secrets when the founder adds them (ADR-020) |
| rc | A tag `v0.1.0-rc.N` builds a draft pre-release with NSIS and MSI (`build.yml:5-6`, `:24`) | updater key offline (ADR-008) |
| Booth | The installed rc under `%LOCALAPPDATA%\Voxxa\voxxa.exe` (directory listing 2026-12-05) | FreeShow API password; Planning Center pair (kept for Set-up's import, FD-18) |

### Installing and rolling back

1. **Install:** run `tmp/rc_install_verified.py <setup.exe> <tag epoch>`. It refuses while voxxa runs, runs the installer with `/S`, and
   reruns up to 3 times until the binary's PE link stamp postdates the tag (`rc_install_verified.py:1-16`). The first silent run over an
   existing install has twice left the old binary (rc.6, rc.7; tickets 2026-12-04 02:18). **Ticket:** find the cause in Tauri's NSIS
   template (uninstall-previous order or `SetOverwrite`) before any install that is not the founder's.
2. **Keep the previous rc:** the booth keeps the last two installers in one folder (proposed: `%LOCALAPPDATA%\voxxa-rc\`, FD-19), so a
   rollback needs no download.
3. **Roll back (US-81):** run the previous rc's installer through the same script. If the installer refuses a lower version
   (**unverified**: a Tauri NSIS downgrade under `/S` has not been tried), uninstall, then install the previous rc. `%APPDATA%\voxxa` and
   the WebView profile are not touched by either path (**unverified** for the uninstaller; T-25 proves it on a copy).
4. **Target:** rollback in ≤ 5 min, saved choices intact.

### The executable name

`01-prd.md` US-82 asks for a lower-case executable. The facts:

| Where the name comes from | Today | Source |
|---|---|---|
| Cargo binary | `voxxa` | `src-tauri/Cargo.toml:17-19` |
| `productName` | `Voxxa` | `tauri.conf.json:3` |
| `mainBinaryName` | not set | `tauri.conf.json`; the option exists in tauri-utils 2.10.2 (`config.rs:4105`) |
| PE `ProductName`, `FileDescription` | copied from `productName` → "Voxxa" | `tauri-build-2.7.4/src/lib.rs:833-853` |
| PE `CompanyName` | the identifier's second part → "voxxa" | same, `:836-845` |
| PE `OriginalFilename`, `InternalName` | not written by tauri-build | no `set` call in `tauri-build-2.7.4/src/lib.rs`; the fields exist in tauri-winres 0.3.5 (`lib.rs:19`, `:125`, `:218`) |
| Window titles | "Voxxa", "Voxxa — Stage Display" | `tauri.conf.json` `app.windows` |
| File on the booth | `voxxa.exe` in `%LOCALAPPDATA%\Voxxa\` | directory listing, 2026-12-05 |
| Uninstall entry | key `HKCU\…\Uninstall\Voxxa` | read-only listing, 2026-12-05 |
| Autostart entry | **not read** | no read-only check ran; `05-backend.md` owns it |
| Start-menu shortcut, uninstall display values, the PE resource as Windows shows it | **not read** | the PowerShell read was refused (§ [Sources and limits](#sources-and-limits)) |
| Booth install check | `…\Voxxa\voxxa.exe` | `tmp/rc_install_verified.py:4` |

**Decision (door D3):** set `"mainBinaryName": "voxxa"` in `tauri.conf.json` so the file name is lower case by configuration, keep
`productName` "Voxxa" so the window title, the installer, the Start menu, the uninstall entry and Task Manager's description keep the
name people read (the brief's display rule), and add an NSIS pre-install hook that deletes the old binary before copying, so NTFS cannot
keep an old "Voxxa.exe" case on overwrite. A packaging test pins `mainBinaryName`. The install check's path stays valid. `05-backend.md`
owns the file and registry facts; `06` owns the task. If the founder wants Task Manager and the file's Properties to read "voxxa" too
(PRD Q8), the cost is a `productName` change; § [One-way doors](#recording-the-one-way-doors) door D3 lists it.

## Observing the system

| Signal | Where | Who reads it | When |
|---|---|---|---|
| **The one thing a human sees:** the status sentence and the red strip | Full page top (US-75) and the one-line page's card | The operator | Every second of the service |
| Hold reason | `get_status` `hold_reason` 0–6 (V21); the sentence from `logic.js:20-25` | The operator | While held |
| Live pass time | Full page, amber when p95 over 30 s > the hop (US-23) | Operator, tech lead | While Songs runs |
| Check verdict | Ready / Not ready with rows (US-13) | Operator, tech lead | At Start, Saturday |
| Session log | `%APPDATA%\voxxa\sessions`, numbers only | Founder, `voxxa-eval` | After each session |
| Service report | `voxxa-eval --service-report` (US-61, US-63) | Founder | After each Sunday |
| Call for help bundle | ADR-018; secrets redacted, setlists left out (`help/mod.rs:42-76`) | Tech lead, founder | When something is wrong |
| App log | Tauri log; WARN only for action items | Founder | When debugging |

There is no remote telemetry and no alert outside the PC. The alert a human actually sees is the red strip or the hold sentence on the
window, so it must be on whichever page is open (US-17, US-75), readable from one metre.

## Securing secrets and lyrics

### Secrets

| Secret | Today | After the refinement | Who sees it |
|---|---|---|---|
| FreeShow API password | WebView localStorage `voxxa.presenterForm`, in the clear, kept so the booth reconnects at launch (ADR-032 D8; `main.js:1439`); Rust holds it in memory and sends it only as `Authorization: Bearer` (strategy reader (4)); redacted in Call for help (`help/mod.rs:42-61`) | Same store, same redaction. voxxa never writes it to a file it owns, a log, a set file, a session file or the help bundle. Moving it to Windows DPAPI is open question T2 | The Windows user |
| Planning Center pair | `voxxa.pcoForm`, in the clear (V22, `main.js:129-131`), redacted | Kept for Set-up's import; the pairing moves to Settings with US-33 (FD-18); no new Planning Center credential | The Windows user |
| Local HTTP API token | Not persisted (strategy reader Q1d) | Same | The client the operator gives it to |
| Updater private key | Offline, two holders (ADR-008) | Same | Founder |
| Signing secrets | Not yet added (ADR-020) | Same | CI only |

`VOXXA_FS_KEY` reaches lab tools through the environment and is removed after the run (shadow runbook U3).

### Lyrics and recordings stay on the PC

- Slide text exists in FreeShow's files, in voxxa's memory and in the set files under `%APPDATA%\voxxa\sets`. Nothing else holds it.
- Session logs and reports are numbers only (ADR-013 amendment 1). The help bundle leaves whole setlists out (`help/mod.rs:70-76`).
- Tests and fixtures use public-domain or text-to-speech audio only (ADR-007, ADR-026, TELOS C2); private audio and lyrics never enter the
  repo; the lane scan runs on every commit.
- Planning Center is reached by FreeShow, LighthouseSync and voxxa's Set-up import (FD-18). voxxa's network calls are the update
  check, model downloads and that import, each started by a person.

### Threat notes

| Threat | Mitigation |
|---|---|
| A profile backup or support copy carries the FreeShow password | Redaction in Call for help; DPAPI (T2) if the founder wants it |
| Another process on the PC calls voxxa's HTTP API | Bearer token, `127.0.0.1` only, Origin and Host checks (`http_api/mod.rs:4-8`) |
| A tampered model file | SHA-256 check before load (FA-113) |
| A downgraded update | Version monotonicity and minisign (ADR-020) |
| A FreeShow show changed under voxxa | FA-102 read-back; re-slice at Start; US-34 between songs |

## Recording the one-way doors

voxxa records decisions in `.10x/adrs/` (38 files, 001 … 038; 012 and 033 unused). Existing ADRs that already settle part of this
refinement are cited here. New ADRs are numbered from 039.

| Door | Decision | Reversibility | Record |
|---|---|---|---|
| **D1 · The GPU recogniser ships** | Build the installer with whisper-rs `vulkan`; delay-load `vulkan-1.dll`; fall back to CPU Tiny on a missing runtime or a failed load; pick the largest model that fits in the GPU memory left beside FreeShow (Base on the booth: 1,335 of 2,048 MiB) | Costly once churches depend on the speed: every installer then carries GPU code, and the CPU-only path becomes the fallback that must stay tested | **ADR-021 amendment 3** (§§ 2-3 are Proposed; § 3 kept Vulkan dev-only "never in installers until the no-loader start test passes"; V24 passed that start test). Blockers V24-01 … V24-05 are its acceptance |
| **D2 · FreeShow is the one source; the Planning Center client goes** | The order comes from FreeShow's project (`get_projects` origin `pco`, most recently used, one confirm; `get_project` for its shows); the set is FreeShow's slides (already ADR-038); voxxa's Planning Center client (`planning_center/mod.rs`, 280 lines; commands `commands/mod.rs:940-979`; GUI `index.html:67-94`, `main.js:129-268`) is deleted one rc after US-30 passes a shadow Sunday. **Amendment 1 (FD-18, answered 2026-12-05 20:35 UTC):** the client stays for Set-up's import with the saved pair; only the old panel leaves the main interface, and the one-time pairing moves to Settings (T-23) | One-way: deleting the client removes a path for installs without FreeShow; churches on other apps then load files | **ADR-038 amendment 2** (order from the project; extends D1 "the set comes from FreeShow") and an **ADR-007** note (ADR-007 names Planning Center as a source). Founder records already point this way: FA-115, FA-117, FA-131 ("This panel goes away when the order comes from FreeShow") |
| **D3 · The executable name** | `mainBinaryName` "voxxa"; `productName` stays "Voxxa"; pre-install hook removes the old binary | Two-way as decided (one config line). Becomes costly if `productName` changes too: the installer file name, the Start-menu and uninstall display names and the winget manifest change, and every booth needs a verified upgrade over the old names | **ADR-039 (written with T-24): the executable and display names**. 07 FD-20 recommends `productName` "voxxa", because the file is already `voxxa.exe` (05) |
| D4 · The full page opens first, names swapped (two-way, recorded because it reverses an Accepted ADR) | The full page opens at launch labelled "Simple"; the one-line page is labelled "Advanced"; the check runs inline on both; one key map | Easy (a `hidden` attribute and labels), but ADR-017's "Reversibility: Easy" is stale (strategy reader: the health page, first run and Run card now mount inside `#simple`) | **ADR-017 amendment 2**, which also amends **ADR-010 Decision 4** ("default view with the three controls") and **ADR-034 § 4** (two-state check; blocking rows per PRD Q2) |
| D5 · One record per service day (two-way) | A service record indexes the day's session files; session files stay one per Start | Easy: an index beside the logs; the replay contract is untouched | **ADR-013 amendment 3** (written with T-21). The alternative, one appended log per day, touches the `t` base the replay gates score on (strategy reader option E) and is not taken |
| D6 · Onset trigger (later) | Arm on words, fire on the onset, default off | Easy while off | **ADR-030** (Proposed) stays the record; its acceptance waits on shadow data. Amendment 1: T-34's PR amends Decision 1 so FIRE may reach the next song's first lyric slide (D7) |
| D7 · The set is matched as one song (two-way; recorded because it amends three ADRs) | The tracker's candidates are the current song's slides plus the next song's first lyric slide; a crossing needs that slide to score strictly above every slide of the current song; the all-songs score is skipped while those slides explain the words (T-34, FD-36) | Easy: `SmartConfig.one_song`, default on, reads off when absent, so old session logs replay as recorded | T-34's PR carries three amendments. **ADR-016 Decision 10:** the next song's first lyric slide becomes a candidate, reversing "Out of scope: the next song as a candidate" (ADR-009 proposed it). **ADR-022 (Proposed):** the song-start bullet allows one clean, guarded transcript to cross, in place of two agreeing windows (T-34 Q1). **ADR-030 Decision 1:** FIRE goes one step to the next slide in the span, which at a song's last slide is the next song's lead; never two songs ahead; ARM still needs the last 2 words of the slide on screen and ADR-022's margin gate; the fire-time re-check is unchanged (T-34 Q8; T-30 carries the code) |

## Testing at agreed seams

Tests run test-first at public seams (supermatt `tdd`): a test names the break it catches, goes red, then green. These are the seams
proposed for each slice; `06-implementation-plan.md` confirms them per task before any test is written.

| Slice | Seam under test | Example break the test catches |
|---|---|---|
| Two-state check (US-13) | `healthState(rows, hidden)` in `src/health/logic.js` (Node test) | Empty rows before a result read as a verdict (today's bug, `logic.js:101-106`) |
| Page swap and key map (US-10 … US-12) | The e2e harness on the built page | Space starts listening on the full page while Songs runs |
| Start through the check (US-14) | `start_listening_with_state` command and `POST /api/v1/listen/start` | The HTTP route starts past a Not ready check |
| GPU fallback (US-21) | `transcription::arm` / model load with a missing loader (fake) | A missing `vulkan-1.dll` aborts instead of falling back |
| Order from FreeShow (US-30) | `setsource` against a stub presenter with recorded 1.6.7 reply shapes | A media item in the project becomes a set song |
| Re-anchor (US-43) | `Conductor` public API with a FreeShow `current_state()` stub | A show not in the set places the follower |
| Lag on the dispatch line (US-20) | Session log reader in `voxxa-eval` | A refused move carries a lag value |
| Executable name (US-82) | `tests/packaging.rs` reading `tauri.conf.json` | `mainBinaryName` removed |

Every slice ends with the mutation check: break each changed file in small ways and see a test go red.

## Sources and limits

- Read: the mirror at d73532c (`src-tauri/src`, `src`, `index.html`, `tauri.conf.json`, `Cargo.toml`, `.10x/status.md`,
  `.10x/adrs/*`, the founder action items), `tmp/w5-build/tickets-for-next-records.md`, `tmp/strategy-readers.txt`, `tmp/v24-gpu/`,
  `tmp/rc10/checklist-v22.md`, `tmp/shadow-sunday/runbook-from-w8-review.md`, the two screenshots, and tauri-build 2.7.4, tauri-utils
  2.10.2 and tauri-winres 0.3.5 sources in the local cargo registry.
- **Refused by the permission layer:** a read-only PowerShell query of the installed `voxxa.exe` version resource, the Start-menu
  shortcuts and the uninstall entry's values (2026-12-05, "Undermining Oversight"). Not retried by another route. The facts it would have
  given are marked "not read" above; `05-backend.md` or a booth step can supply them.
- Not read on purpose: session logs, FreeShow's data folder, any audio, the private repos (the brief's rules). So the rc.10 regression
  stays three hypotheses.
- The 10x role skills ask each role to write `.10x/decisions/` and `.10x/status.md`; the brief forbids repo writes, so those writes are left
  to the integrator after the founder approves.
- The strategy reader file truncates some answers ("…[990 more]"); numbers taken from it are the visible parts only.

## Answering the open questions

Owner: the founder. Each has a recommended answer. Answer them in `07-founder-decisions.md`: T1 is FD-11, T2 FD-23,
T3 FD-19, T4 FD-20 (07 recommends the product name too, because the file is already lower case), and T5 is settled by
the founder's decision 6 of 2026-12-04.

| # | Question | Recommended answer |
|---|---|---|
| T1 | Ship the GPU build in the installer (door D1), or keep it booth-only for now? | Ship it, once V24-01 … V24-05 pass on the booth, with CPU Tiny as the automatic fallback. It is the only measured route from ~4 s to ~2 s. |
| T2 | Move the FreeShow API password from WebView storage to Windows' per-user encryption (DPAPI)? | Yes, but after Sunday-critical work: it uses crates already in the lock (strategy reader O3c), about 60 lines, and closes the "profile copy carries the password" threat. |
| T3 | Keep the previous rc's installer on the booth for rollback? | Yes, the last two, in one folder. |
| T4 | Executable name: file name only (`mainBinaryName`), or the product name too (PRD Q8)? | File name only now. Change `productName` only if you want Task Manager to read "voxxa", and then in its own rc with a verified upgrade. |
| T5 | May the latency work after the GPU build wait for shadow Sunday numbers (onset trigger, word floor, dwell, one-transcript section start)? | Yes. Each trades safety for speed, and shadow data is the only evidence of how often it would move wrong. |
