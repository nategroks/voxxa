# rc.11 Set-up wizard spec: six steps, the topographic look, an optional AI helper (settings and test only), secrets in the credential store

**Status:** **Approved 2026-12-07 18:09 UTC.** The founder's words, verbatim: "1. yes 2. release it together. 3. yes
that is fine 4. increase to whatever you need". They answer, in order: (1) this wizard replaces T-36's approved
check-page design (open point 1, § 0, no longer blocking); (2) the wizard, T-07 and T-35 release together in rc.11
(open points 2 and 15); (3) the AI helper in rc.11 is settings, key store and test only, and its first job waits for the
next rc (open point 7); (4) the budget rows and the `keyring` dependency, at whatever caps the work needs (open points 5
and 16). The other open points take their recommendations unless the founder says otherwise. Grok Build read it as its
front-end builder (G-0023, G-0024); both findings are applied.
**Branch:** `rc11/setup-wizard` (spec only). Builds: PR-A on a Rust branch (Francis), PR-B and PR-C's screens on Grok
Build's branches off its T-07 work, PR-C's Rust on a Francis branch. Code read on main 618f9d9 (T-33 merged, PR #226) in `C:\dev\voxxa-newton`, plus the T-03, T-04 and T-36 specs on their branches.
**Written:** 2026-12-07 by a spec lane (Opus). Skills: design-handoff (§ 7), ui-consistency finding-patterns (§ 8),
claude-api (the Anthropic request shape in § 3.3).
**Pack:** `06-implementation-plan.md` § T-36 (:417-427) and § M1 (:86, :102); `03-uiux-and-handoff.md` S-06 (:488-519), the
role table (:92-109); T-36 spec (`v23/rich-page-first`, 86debb9) §§ 3, 4, 7, 10; T-03 spec (`t03/hold-through-reconnect`)
open point 5 (the shared budget table); T-04 spec (`t04/start-gate`) § 3 (the gate). Founder decisions: FD-18, FD-21,
FD-29, FD-31, FD-40, FD-44, FA-54, FA-110; the AI decisions of 2026-12-06/07 (not yet numbered in the Doc Pack); the
message of 2026-12-07 15:21 UTC.

**IDs used here.** S-06 is 03's Set-up screen. Seams are TS-W-0 … TS-W-14. Open points are numbered at the end.
New ADRs proposed: ADR-039 (secrets in the OS credential store) and ADR-040 (the optional AI helper). Amendments
proposed: ADR-028 amendment 7 (rows), ADR-037 amendment (Set-up's motion).

## 0. Blocking: the approved T-36 design

The founder approved T-36 on 2026-12-05 20:35 UTC ("Yes to all"). T-36 § 3 chose (a): Set-up is a variant of the
check page (`section#health`), and its Change buttons open the guide's own step in single-step mode. It rejected (b),
"a stepped card like the guide … a second wizard beside the guide", sized at about 120 lines. This spec is (b), as the
request asks.

Two things changed since. The founder wrote on 2026-12-07 15:21 UTC (verbatim): "AI can be in the initial wizard at
setup (with responsive, nice CSS, moving graphic, progress bar animations, all of which should be in pictures folder
now". And the AI decisions of 2026-12-06/07 add a step T-36 never had. The reading this spec takes: the founder now
wants a stepped wizard. That reading is not confirmed.

What this spec keeps from T-36, so the reasons for (a) still hold:

- **One wizard, not two.** Set-up replaces the guide. `src/simple/firstrun.js` retires (§ 3.7), so there is no second
  stepped flow beside it.
- **The check is the check's own.** Step 6 runs the same `check_ready` call the check page runs, through one exported
  function in `src/health/health.js`, and shows the rows through `src/health/logic.js` (§ 3.1). Set-up's end screen
  reads only the rows Set-up configures (`setupVerdict`, § 3.1); the check page still gates every start. Step 6 also
  lists the confirmed app and input above the verdict, so what voxxa detected and the verdict share one screen.
- **The import is shared, never copied** (T-36 § 10 point 3, with TS-36-0 first).
- **No pairing in Set-up** (FD-18, T-36 § 10 point 2). The one-time Planning Center pairing stays in Settings.

If the founder keeps (a), §§ 3.2 and 3.3 still apply as written. The AI step becomes a row of the check page's set-up
variant, and § 7's visual system applies to that page.

Also outside the plan: 06 puts nothing in rc.11 but M1 (T-33, T-03, T-06, T-04, T-05; "no rc until all five are in").
The founder's 15:21 message puts the wizard and the AI panel in rc.11 too. This spec's three PRs merge after T-05
(open point 2).

## 1. The task

FD-40: "Set-up" replaces "Set-up guide". It returns to the first menu, offers the Planning Center import without a
second pairing, shows the presentation software and the audio input voxxa detected, asks whether each is right and
offers to change either. Every start after Set-up runs the same check (FD-31).

After this task, Set-up is a six-step wizard on a full-window topographic background:

1. **Welcome.** The emblem, "voxxa Set-up", one sentence on what voxxa does, and one line: Songs only for now,
   Scripture in a later update. (The old step 2, "What are you running?", is folded in here; open point 14.)
2. **Presentation software.** What voxxa found, "Is that right?", Yes or Change; several found apps show as choice
   cards. The FreeShow API password goes into the OS credential store with the host and port it was typed for, never
   into webview storage.
3. **Audio input.** The input voxxa is set to, by name, "Is that right?", Yes or Change. No live meter: step 6's Sound
   row is the proof that voxxa hears the desk (§ 3.5, open point 18).
4. **Planning Center (optional).** Import with the saved pair; no pairing fields; an Open Settings link when there is
   no pair. The pair lives in the credential store.
5. **AI helper (optional, off by default; PR-C).** Off, Local (Ollama on this PC) or Hosted (Claude, ChatGPT, Grok) with
   the user's own key. A plain statement that nothing uses it yet, what it will see, and that it never moves a slide.
   The key lives in the credential store, stored only after a test passes. A Test connection button that lists models
   and loads none. No fees. Until PR-C lands, the step list has no AI step and the wizard has five steps.
6. **Check and finish.** The voice model if missing, then the same start check (FD-31) with the animated progress bar,
   then the completion screen: "voxxa is ready", Launch voxxa or Close. The completion follows Set-up's own verdict,
   which reads only what Set-up configures (§ 3.1).

Yes moves on from steps 2 and 3; Next moves on from the others; Back goes back. The animated topographic progress bar
shows where the user is. Set-up's steps open only while voxxa is off (§ 4). Its entry is the main interface's header
link "Set-up" (T-07 item 2); T-07 never shows `#simple`, and T-07, T-35 and T-36 ship in the same rc (T-07 § 4).

Backend pieces:

- **Secrets in the OS credential store** (ADR-039). Today the FreeShow password (`main.js:1344-1353`) and the Planning
  Center pair (`main.js:178-179`) sit in `localStorage` in plain text. That is a confirmed bug. A one-time migration
  moves both into the store and deletes them from `localStorage`. The stored FreeShow password goes only to FreeShow at
  the host it was typed for (§ 3.2).
- **A provider client module** (ADR-040, PR-C). In rc.11 it only lists models to test a connection: an
  OpenAI-compatible client (Ollama, OpenAI, xAI) and an Anthropic client. Nothing in rc.11 sends text or set structure
  to any model. The projection, the ask paths, the text wall, the idle rule and the gate guard are written into ADR-040
  as rules the first AI job must meet, and are built with that job (§§ 3.3, 3.4).

**What this task does not do.** It starts no listening from Set-up. It adds no pairing screen. It ships no AI job and no
code that sends the set to a model in rc.11 (open point 7). It adds no live level meter. It does not touch readiness.
It does not integrate ZeroClaw. It does not touch the stage window. Scripture stays disabled.

## 2. The code read

| Where | What it does today |
|---|---|
| `src/simple/firstrun.js:10-15` | the guide's four steps: device, presenter, model, test |
| `firstrun.js:21-28` | the holder: `div#firstrun.fr` built once in JS, `.fr-card` with `role=dialog`, `aria-modal`, `aria-labelledby=fr-title`; lockup, step line, `h2`, message, extra box, action row |
| `firstrun.js:30` | a capture-phase `keydown` handler on `window` calls `stopPropagation()` on every key while the card shows (Space = Listen); nothing inside the dialog can listen for a key, only default actions survive |
| `firstrun.js:40-46` | resume at the first step whose key was never written; `openFirstRun` makes only `#simple` inert (open finding V19B234-10) |
| `firstrun.js:63` | `still(i)`: after every `await`, a step writes only if it is still showing |
| `firstrun.js:79-84` | the launch reconnect sends every saved form except the universal keystroke profile, a `_ws` kind and a form with a username |
| `firstrun.js:97-101` | `use(svc)` saves `voxxa.presenterForm` without a password |
| `firstrun.js:152-173` | the model step: `get_model_status`, `download_model` / `load_model`, a native `<progress>` fed by `download-progress` |
| `firstrun.js:199-244` | the 20-second test clicks the real Listen button, so the guide starts a real session |
| `src/simple/simple.js:1-2`, `:6`, `:21-24`, `:33-39`, `:134` | Simple mode is the default view; imports six names from `firstrun.js`; the mode switch reads Off, Songs, Songs + Scripture (disabled); inserts the "Set-up guide" link (`#s-guide`) into `#app`'s header only, so Simple mode has no way into it; `maybeFirstRun()` at launch |
| `src/simple/logic.js:58` | `testVerdict`, used only by the 20-second test (`firstrun.js:4`, `:236`) |
| `src/health/health.js:12-27`, `:92-101`, `:122-136` | the check page; `run()` calls `check_ready` with `device`, `profile`, `songs` read from `localStorage`; `openHealth(list)` |
| `src/health/health.js:24`, `:41` | the check page's start button reads "Start Songs"; `render()` puts the page's own HOLD state in row 4 (grey until HOLD is pressed) |
| `src/health/logic.js:6`, `:47`, `:61`, `:71`, `:77` | `TOP.red` "Not ready yet"; Sound code 3 "I can't hear the mic…"; Songs code 3 "No songs loaded yet. Load today's plan in Advanced."; Practice code 2 (amber); HOLD code 5 "Press HOLD once now." (grey) |
| `src/health/logic.js:91-107` | `healthState(rows, hidden)`: the worst colour wins, but only a red Slides-app row blocks a start (`canStart`) |
| `src-tauri/src/readiness/check.rs:18-24`, `:141-142`, `:207-208`, `:225`, `:239` | five hidden tech-lead rows; Sound is red only without a named device or a sample, amber when quiet (below −26 dBFS) or humming; `can_start` reads only the Slides-app row |
| `src-tauri/src/readiness/gui.rs:22-27`, `:208-227` | `check_ready(device, profile, songs)`; `sample_level` (20 code lines) opens the device for 10 s and returns peak and floor |
| `src-tauri/src/commands/mod.rs:96` | `mic-level` is emitted only by the listening loop's sink, so there is no level while voxxa is off |
| `commands/mod.rs:242` | `start_listening_with_state` holds `setsource::ARMING` through the start |
| `commands/mod.rs:807-833` | `connect_presenter` passes `args.password` straight to the driver, for every kind and every host |
| `presenters/openlp_v2.rs:146-151`, `opensong.rs:95`, `:104-106`, `freeshow.rs:300-330` | OpenLP and OpenSong send any password they get as HTTP Basic to their host in clear; FreeShow sends it as the bearer and, for a host off this PC, only logs a warning (`:310-315`) |
| `presenters/hotkeys.rs:3` | F13 Next, F14 Back, F15 HOLD, F20 STOP FOLLOWING; none stops listening |
| `commands/mod.rs:940-980` | the four `pco_*` commands take `app_id` and `secret` from the webview on every call |
| `src/main.js:129-261` | the Planning Center panel: verify, then `writeJsonStorage("voxxa.pcoForm", {appId, secret})`; restored into the fields at launch (`:145-149`); Forget removes only `voxxa.pcoForm` and says "Forgotten." (`:150-156`); a failure shows "Failed: " + err (`:197`); nothing exported |
| `src/main.js:1169-1176`, `:1344-1353` | Settings saves `voxxa.presenterForm` with `password` when the kind is FreeShow (ADR-032 Decision 8) |
| `src/main.js:1321-1332` | the OpenLP and OpenSong forms set `args.password` only when the user typed one |
| `src/run/run.js:33`, `:127-133` | the stop button reads "■ STOP FOLLOWING (rest of service)"; Space toggles HOLD while Songs is on (document capture) |
| `src/flags/flags.js:11`, `:28`, `:39-41` | a `role=alert` region announces `presenter_lost`; a pending action uses `aria-disabled`, since a disabled button drops its focus |
| `setsource/mod.rs:472-473` | `today_app` takes `ARMING` first, then reads `is_running()` |
| `planning_center/mod.rs:63-64`; `diagnostics/mod.rs:54-72`, `lib.rs:74-76` | a failed PCO call puts the raw response body into the error; the ring logger keeps every crate's log lines and Call for help embeds them |
| `src-tauri/src/help/mod.rs:41-52` | Call for help redacts by property name; the stored secrets survive only because their names match |
| `src-tauri/src/lib.rs:127-181` | `generate_handler!` lists one command per line; each new command costs one line in "everything else" |
| `src-tauri/tauri.conf.json` `app.security.csp` | `img-src 'self'` (no `data:`), `style-src 'self'` (no inline style attributes), `connect-src ipc: http://ipc.localhost` (the webview reaches nothing else) |
| `src-tauri/Cargo.toml:73` | `reqwest` with `system-proxy`: a plain client follows the system proxy |
| `vite.config.js` | no `assetsInlineLimit`, so Vite's default (4,096 bytes) turns a small imported SVG into a `data:` URI, which the CSP blocks |
| `src/styles/main.css:1-26`, `:29` | tokens v2 (ADR-037); one reduced-motion rule |
| `src/simple/simple.css:27-35` | the `.fr` family: z 1000 on `--scrim`, `.fr` centres the card (`align-items: center`), card `--surface-3`, max 380, padding 20, gap 12, `--shadow-overlay`; the card scrolls as a whole (`overflow-y: auto; scrollbar-gutter: stable`, `:28`); `.fr-lockup`, `.fr-step` and `.fr-extra` (`:29-33`) are the guide's only |
| `src/styles/main.css:325` | the scrollbar is 6 px wide |
| `tests/gui/tokens.test.mjs:47`, `:179`, `:182` | 12 OKLCH-commented tokens in `main.css`; no motion in `simple.css`; exactly 3 motion declarations in `main.css` |
| `public/voxxa-logo.png` (27,033 bytes) | the circle emblem, a teal topographic texture in its own teal ring (FA-81), but 128 × 128 px (PNG header): the same file as `src-tauri/icons/128x128.png` |
| `src-tauri/icons/128x128@2x.png` (89,598 bytes) | the same emblem at 256 × 256 px |
| `docs/brand/voxxa-logo.png` (56,704 bytes) | 1,024 × 556: the old red waveform over a wordmark; not the emblem, not square |
| `public/voxxa-lockup.png` | used only by the guide (`firstrun.js:23`) |
| `scripts/loc_budget.py:14-15` | counts JavaScript, HTML and CSS only; an SVG or PNG file counts in no row |
| `scripts/loc_budget.py:57-66`, `:78-87`, `:93-96`, `:102-108`, `:120-130`, `:183-188` | the move precedents (hotkeys, `vad/`, the wiring split: the receiving cap rises and the source cap falls by exactly the moved lines, "both headrooms are unchanged to the line"); the Simple row made for "Simple mode and its first-run flow"; Run capped at 350 "as the block set it"; flags capped at 130 and 200 "as the approved spec set them" |

The founder's references, viewed: `image.jpg` (the dialog), `image (1).jpg` (the completion screen) and four stills of
`6bnNp.mp4` (`f01`-`f04`). The stills show a fixed texture revealed left to right behind a straight leading edge, in a
rounded rectangle with a glowing teal outline. The mp4 itself was not opened.

## 3. Approaches and the design

| | How | Cost | Risk |
|---|---|---|---|
| (a) T-36 as approved | the check page in a set-up variant; Change opens the guide's step | about 70 health lines | the founder's 15:21 message asks for "the initial wizard" |
| **(b) recommended, pending open point 1** | a six-step wizard that replaces the guide; step 6 calls the check's own code | about 480 GUI and 135 Rust lines in two new rows (§ 6) | two new rows; a motion tier the app has not had |
| (b′) T-36's rejected form | a wizard beside the guide | about 120 lines, no AI | two stepped flows |

### 3.1 The holder and the steps (`src/setup/`)

- **Holder.** `div#setup.fr.sx`, built once in JS as the guide's holder is (`firstrun.js:21-28`), appended to `body`.
  It reuses `.fr` (fixed, z 1000) and `.fr-card` (`role=dialog`, `aria-modal=true`, `aria-labelledby=sx-title`).
  `setup.css` overrides only what the references change (§ 7). Inside the card: the header band `.sx-head` (the step
  line `span.fr-step#sx-step`, the progress bar, the motion toggle and the close button), then `div.sx-mid`, the one
  part that scrolls: the emblem, `h2#sx-title`, `p#sx-msg` (`role=status`), the step's controls in `div.fr-extra` (the
  guide's class, reused, § 3.7) and `div.fr-actions`.
- **Steps.** One array of `[key, title]`, as `STEPS` today: `welcome`, `app`, `input`, `pco`, `ai`, `check`. The array
  is data: until PR-C lands it has no `ai` entry, so the step line reads "Step n of 5" and nothing else changes (step
  numbers in this spec are the six-step array's; before PR-C the check shows as step 5). `go(i)` resets the title, the
  message, the controls and the action row, then runs the step. Every step re-checks `still(i)` after each `await`
  before writing.
- **Opening.** Set-up's steps open only while voxxa is off (§ 4). On a fresh profile, Set-up opens at launch in place of
  `maybeFirstRun()`, at step 1. A profile that wrote some keys resumes at the first unwritten one of `app`
  (`voxxa.presenterForm`), `input` (`voxxa.audioDevice`) and `ai` (`voxxa.ai`, only when the step is in the array),
  else `check`. One link opens it: the main interface's (`#app`) header link "Set-up", which T-07 renames from "Set-up
  guide" (T-07 item 2, FD-40). T-07 opens `#app` at every launch and never shows `#simple`, so Set-up adds no button
  to Simple mode (open point 15, settled by T-07). The first open of a launch starts at step 1; within one launch,
  reopening resumes at the step Set-up was closed on, so step 4's Open Settings comes back to step 4.
  `openSetup({ songs, firstRun })` takes the loaded songs from the main interface, as `openHealth(list)` does.
- **Inert.** While a step shows, every child of `body` except `#setup` is inert: `#app`, `#simple`, the flags layer and
  the report modal (fixes V19B234-10).
- **Keys.** One window capture handler both guards and dispatches. `firstrun.js:30`'s guard cannot move here unchanged:
  its `stopPropagation()` runs before any listener on the dialog or its children, so an Esc or arrow-key handler there
  would never fire, and the guide only worked because it had no key handlers of its own.

  ```js
  window.addEventListener("keydown", (e) => {
    if (box.hidden || (box.dataset.mode === "following" && e.key !== "Escape")) return;
    e.stopPropagation(); setupKey(e);
  }, true);
  ```

  `setupKey` handles Esc (closes, except on a first run) and the arrow keys on `[role=radio]` (they move `aria-checked`
  and focus inside the group). Space, Enter and Tab keep their default actions on the focused control. On the
  following screen (§ 4) the handler returns before `stopPropagation()` for every key but Esc, so F20 (STOP) and the
  move keys keep working. There is no HOLD: FD-33 removed it and T-05 makes Space do nothing. About +6 lines.
- **Closing.** Close (the × button) keeps what each step saved and nothing else. On a first run the × reads "Skip
  set-up" and writes `voxxa.firstLaunchDone = 1`, as Skip does today. Every exit from step 6 writes it too: Launch
  voxxa, Close on the completion screen, and Finish anyway. Otherwise Set-up would open by itself at every launch and
  cover the booth window on Sunday morning.
- **Question steps.** On steps 2 and 3, Yes is the primary pill: it saves the found item (`voxxa.presenterForm` after a
  connect, `voxxa.audioDevice`) and moves to the next step. Change is secondary and shows the picker; Use saves and
  returns to the question. These steps have no separate Next (three buttons for one decision put the accent on Next,
  not on the answer the step asks for); Back stays. This takes lines out of `steps.js`.
- **Pending presses.** While a step's call runs, Next, Yes, Test connection, Import, Download and Check again get
  `aria-disabled="true"` and ignore presses. They never get `disabled`, which drops keyboard focus to `body`, so the
  next Tab would start again at the ×; that is why `flags.js:39-41` uses `aria-disabled`. A second press runs nothing:
  a double press on Import makes one import (rule 12).
- **Step 6 runs the same check.** `health.js` exports `checkNow(songs)`: the body of today's `run()`, returning
  `{ result, failed, state }`. The check page calls it too, so there is one path (FD-31). The Ready that this check
  records counts for a start within 60 s (T-04 D-12).
- **Set-up's own verdict.** The check is the Sunday check. On a fresh install set up midweek it gives Songs red ("No
  songs loaded yet. Load today's plan in Advanced.", `logic.js:61`), Practice amber (`:71`) and HOLD grey ("Press HOLD
  once now.", `:77`; `health.js:41` puts the page's own HOLD state in row 4). By the check's colour, "Not ready yet"
  (`logic.js:6`) would be the normal end of a first run; by `canStart`, the completion would say "voxxa is ready" over
  red rows; and two of those sentences point at controls Set-up hides or blocks (Advanced is inert, Space is guarded).
  So `setupVerdict(state)` in `src/setup/logic.js` reads only what Set-up configures: Sound, Slides app and the voice
  model (and the AI row once ADR-040's idle rule ships with the first job, § 3.4). It is green when none of them is red;
  an amber one (a quiet input, a hum) shows as a note on the completion screen, as "Good to go, with a note" may start
  on the check page. Songs, Practice and HOLD show under one "For Sunday" line, never as failures; the Songs check still
  gates every start on the check page. The completion shows only when `setupVerdict` is green. Otherwise step 6 shows
  the red rows it reads, with Check again, Back and Finish anyway, and Finish anyway has its own end screen (§ 7 Copy).
  About +6 lines in the setup GUI row; "health check (src/health/)" (450) and "GUI (src/, index.html, stage.html)"
  (3,000) do not change for it.
- **Launch voxxa** closes Set-up and shows the main interface (`#app`, T-07). It never starts listening: the start stays the
  operator's own press (FD-44 is untouched, since "Launch" is not a start). **Close** returns to the page that opened
  Set-up.
- **The voice model** moves into step 6: if `get_model_status` shows none loaded, step 6 offers the download first, with
  the progress bar fed by `download-progress`. The 20-second test leaves (open point 6).

### 3.2 Secrets in the credential store (ADR-039)

**The store.** `src-tauri/src/setup/secrets.rs`, on the `keyring` crate (new dependency, open point 5) with the native
store per OS: Windows Credential Manager, the macOS Keychain, the Secret Service on Linux. Service `voxxa`; one entry
per secret: `freeshow` (JSON `{host, port, password}`), `planning-center` (JSON `{app_id, secret}`), `ai-anthropic`,
`ai-openai`, `ai-xai`. All five names are in `secrets.rs` from PR-A on. They show in Windows Credential Manager under
Generic Credentials. The exact target-name format is the crate's; not checked here.

- `get`, `set`, `forget`, `has`. A value over 1,024 characters is refused (Windows caps a credential blob at 2,560
  bytes; the crate stores UTF-16). No error text ever carries the value. Nothing logs a value.
- **Backends.** `keyring` 3.x has no default platform store: built without the right features it uses its in-memory
  mock (not verified here). The set-then-status migration would then keep the plaintext, so nothing is lost, but
  nothing is fixed, and the FreeShow fill finds nothing. Features: `windows-native`, `apple-native`, and
  `sync-secret-service` or `linux-native-sync-persistent` on Linux, never bare `linux-native` (the kernel keyutils
  store, which forgets entries at reboot). A startup check refuses the store when the default credential builder is the
  mock, for example by its persistence value (the API name is not verified here). keyring's Windows backend is reported
  to write with `CRED_PERSIST_ENTERPRISE` (not verified here), so the credential roams with a domain roaming profile:
  ADR-039 records that scope, or the direct `windows-sys` alternative (open point 5) sets `CRED_PERSIST_LOCAL_MACHINE`.
  0 to 2 lines in the setup Rust row.
- **One command, `setup_secret(op)`.** `status` returns booleans only: `{freeshow, planning_center, ai: {anthropic,
  openai, xai}}`. `set {name, value}` and `forget {name}` return nothing. There is no `get` op: no secret ever goes back
  to the webview.
- **FreeShow.** The stored password is bound to the host and port it was typed for. `connect_presenter` fills it from
  the store only when `args.kind == PresenterKind::FreeShow`, the webview sent no password, and `host:port` equals the
  saved pair (127.0.0.1 and `localhost` count as one host). Otherwise it passes `None`, so FreeShow answers 401 and the
  page asks for the password (§ 7 Copy). The fill is one helper call in place of `password: args.password,` (about +3
  in the wiring row; the helper about +5 in `secrets.rs`). Without the binding the fill would run for every kind and
  every host. OpenLP and OpenSong set `args.password` only when the user typed one (`main.js:1327`, `:1332`), so a
  connect with that field empty would get the FreeShow password and send it as HTTP Basic in clear to that app's host
  (`openlp_v2.rs:146-151`, `opensong.rs:104-106`); the launch reconnect would do it on every start for an OpenLP form
  with no username (`firstrun.js:82-83`); a newly typed or mistyped FreeShow host would get the bearer with only a log
  warning (`freeshow.rs:310-315`); and any webview call to `connect_presenter` naming a host of its choice would have
  the secret delivered there, which undoes the "no `get` op" rule. § 3.3 applies the same rule to AI keys (fixed
  hosted bases). A FreeShow found by discovery at the saved host, the launch reconnect and Settings all connect without
  the webview ever holding the stored password. After a connect that succeeds with a typed password, the page stores it
  with its host and port through `setup_secret set` and clears the field.
- **Planning Center.** `pco_verify(app_id, secret)` stays: Settings verifies typed values, then stores the pair with
  `setup_secret set`. `pco_list_service_types`, `pco_list_plans` and `pco_import_plan` drop their `app_id` and `secret`
  parameters and build the client with `crate::setup::secrets::pco_client()?` (wiring −10, § 6). `voxxa.pcoForm` keeps
  only `{ paired: true, serviceTypeId }`, the last service type (T-36 § 4). Settings' Forget button (`main.js:150-156`,
  which today removes only `voxxa.pcoForm`) also calls `setup_secret forget planning-center`, and says "Forgotten."
  only after that succeeds. Otherwise the pair would stay in the store and step 4 would keep importing with it while
  the volunteer believes it is gone (+1 in the GUI row).
- **No fallback.** If the store refuses a write, the secret is not saved anywhere. The page says so in one sentence.

**The migration** (`src/setup/migrate.js`, first thing at launch, before the reconnect):

1. If `voxxa.presenterForm.kind === "free_show"` and its `password` is a non-empty string: `setup_secret set freeshow`
   with that form's host, port and password, then `setup_secret status`. Only when `status.freeshow` is true, rewrite
   `voxxa.presenterForm` without `password`. A `password` in a form of any other kind is stripped without being stored.
2. If `voxxa.pcoForm` has `appId` and `secret`: the same, for `planning-center`, then rewrite `voxxa.pcoForm` as
   `{ paired: true }`.
3. A failed write leaves the key as it was; the next launch tries again. The console gets one numbers-only line,
   `[setup] migrate freeshow=<0|1> pco=<0|1>`.
4. Idempotent: with nothing secret in `localStorage`, it calls nothing.

`removeItem` deletes the key, but WebView2 keeps `localStorage` in LevelDB files, and the old bytes can stay on disk
until LevelDB compacts. voxxa cannot force that. Booth line 6 asks the founder to change both secrets once after rc.11
(open point 11).

### 3.3 The AI helper backend (ADR-040, `src-tauri/src/setup/assist/`, PR-C)

**rc.11 scope.** No AI job ships in rc.11 (open point 7), so the only AI op that runs is Test connection, which lists
models and loads none. rc.11 builds the config, the key store (§ 3.2) and `setup_assist test`, one client per auth
shape. Everything that would carry the set to a model is written into ADR-040 as rules the first-job ticket must meet,
and is built with that job (the rules below). Building it now would cost about 150 Rust lines, five of the fifteen
seams, part of the mutation check, a variant in T-04's `Change` enum and room in readiness, which is full, for code
nothing calls.

**Config.** `voxxa.ai` in `localStorage`: `{ mode: "off" | "local" | "hosted", provider: "anthropic" | "openai" |
"xai", endpoint: "http://127.0.0.1:11434", model }`. No key. Off is the default and the value step 5 writes on Next
when nothing was picked.

**One command, `setup_assist(op)`.** One op in rc.11: `test {provider, endpoint?, key?}` lists models and returns
`{ok, count, models}` or a fixed code. A typed key is tested in memory and never stored by this op: the page stores it
with `setup_secret set`, and clears the field, only after the test passes (§ 7 States). Without a typed key the op
reads the stored one. The op is refused while `sessions.is_running()` (1-2 lines): "The AI helper works only while I'm
off. Turn Songs off first." It takes no gate guard: listing models loads nothing, so nothing it does competes with the
speech model. The command wrapper passes only `&state.sessions` to the module. The module never sees `AppState`, the
presenter, `Sent` or the conductor, so the AI has no way to move a slide.

**Clients** (`clients.rs`), list models only:

| Provider | Base (fixed in code) | Auth | Test (no tokens billed) |
|---|---|---|---|
| Ollama (local) | the loopback endpoint only | none | `GET /api/tags` |
| OpenAI | `https://api.openai.com` | `Authorization: Bearer` | `GET /v1/models` |
| xAI (Grok) | `https://api.x.ai` | `Authorization: Bearer` | `GET /v1/models` |
| Anthropic (Claude) | `https://api.anthropic.com` | `x-api-key`, `anthropic-version: 2026-10-21` | `GET /v1/models` |

The Anthropic headers are checked against the claude-api skill (2026-12-07). The OpenAI, xAI and Ollama paths come from
the providers' public docs and were not checked live here. No model id is written in code: the user picks from the
list the test returns. Hosted bases are fixed, so a key can only go to its own provider. A test times out at 10 s.
"Transparent pass-through" means voxxa calls the provider directly with the user's own key; there is no voxxa server
and no fee.

- **Errors carry no body.** A client turns a status into a fixed code (401 and 403 key refused, 429 busy, anything else
  unavailable) and never reads or forwards a response body on error. The code a builder would copy does the opposite:
  `planning_center/mod.rs:63-64` puts the raw body into the error and `main.js:197` shows it as "Failed: " + err.
  OpenAI's 401 body is reported to quote a masked part of the key (not checked here). The ring logger records every
  crate's log lines and Call for help puts them in the report (`diagnostics/mod.rs:54-72`, `lib.rs:74-76`), and
  property-name redaction never sees inside a log string. The `Authorization` and `x-api-key` header values are marked
  `set_sensitive(true)`. About 2 lines.
- **No redirect, no proxy.** The hosted clients use `redirect::Policy::none()`: on a cross-host redirect reqwest strips
  `Authorization` but not a custom header such as `x-api-key`. The Local client goes only through `Loopback::parse`:
  `http` with host `127.0.0.1`, `[::1]` or `localhost` (mapped to 127.0.0.1 without DNS), any port, no user info, and a
  client built with `.no_proxy()` and `redirect::Policy::none()` (`reqwest` follows the system proxy otherwise,
  `Cargo.toml:73`).
- **Cloud models hidden.** Ollama lists cloud-run models (the `-cloud` and `:cloud` tags) in the same `/api/tags` reply,
  and they answer through the same loopback API. The Local test drops them from its list: it matches the name suffix,
  plus the remote-host fields in `/api/tags` if Ollama returns them (the field names are not verified here). About +3
  lines.

**Rules for the first AI job** (ADR-040; built and tested with that ticket, not in rc.11):

1. **The projection**: hosted models get structure only (written out after this list).
2. **The text wall**: text goes only to loopback, with cloud models refused in `ask_local` as the test hides them
   (written out after this list).
3. **The asks.** Anthropic: `POST /v1/messages` with only `model`, `max_tokens`, `system` and `messages` (on that API
   version a request with `temperature`, `top_p` or `top_k` is refused), and `stop_reason` (including `refusal`)
   checked before any text is read. OpenAI-compatible: `POST /v1/chat/completions`. 20 s per ask. After every local
   ask, `POST /api/generate {model, keep_alive: 0}` unloads the model.
4. **The idle rule in the check** (§ 3.4).
5. **The guard, then admit.** Every ask and unload runs under `state.readiness.gate.changing(Change::Assist)` (T-04's
   guard; `setsource::ARMING` until T-04 merges), taken first, then `admit(running)`, as `setsource::today_app` does
   (`setsource/mod.rs:472-473`), and held through the unload. `start_listening_with_state` holds `ARMING` through the
   start (`commands/mod.rs:242`, and T-04's `gate.changing()` takes it), so an op that read `is_running()` first and
   then waited behind a start would run its request after the session began. The order lives inside the assist
   module, not the command wrapper, so a test can hold the guard, set running, release, and see the op refused.
   `Change::Assist` adds a variant to T-04's `Change` enum, about +1 in T-04's gate row.

**Rule 1, the projection** (`project.rs`): `pub fn project(set: &[Song], holds: &[usize]) -> Structure`. `Structure`
holds items, and each item holds an index (`u16`), a kind (`Song` or `Other`), its sections and its holds. A section is
a label and a slide count. A label is a closed enum: `V(n)`, `C`, `PC`, `B`, `T`, `I`, `O`, `Tag`, `X`. A group name
that is not one of these becomes `X`, because a FreeShow group name is free text and can hold a lyric. `Structure`
has no `String` field, so titles, slide text and group names cannot reach it. The hosted request body is built only
from a fixed task id, a fixed instruction written in code, and `Structure`.

**Rule 2, the text wall.** Text (slide text, for example the spoken forms of a designed slide's headline) goes only
through `ask_local(endpoint: Loopback, …)`, on the rc.11 loopback client (no proxy, no redirect). `Loopback::parse`
proves where voxxa sends text, not where the local server sends it next: Ollama's cloud models answer through the same
loopback API, and a local proxy on 127.0.0.1 (LiteLLM and similar) passes the guard too. So `ask_local` refuses cloud
models as the test hides them, and the copy promises only what the code can prove: text goes only to Ollama on this
PC, with its cloud models hidden (§ 7 Copy, C2: licensed lyrics stay on this PC).

### 3.4 The idle rule in the check (ADR-040 rule 4, with the first AI job)

rc.11 does not touch readiness: no `ai_endpoint` argument, no probe, no `sample_level` move. Nothing in rc.11 loads a
model (the test only lists), so there is nothing for the rule to catch. The rule the first-job ticket builds:

- `check_ready` gains `ai_endpoint: Option<String>`, passed only when `voxxa.ai.mode` is `local`; with Off or Hosted no
  request goes to Ollama. The endpoint comes from the webview, so it goes through `Loopback::parse` and the no-proxy,
  no-redirect client before any request; a non-loopback endpoint makes 0 requests.
- The probe is `GET /api/ps`, 750 ms. Connection refused (Ollama not running) counts as 0 loaded models. More than 0
  makes the answer Not ready, with a JSON field `ai_loaded: n`. Any other failure (a timeout, a non-200 reply, a body
  that does not parse) also makes the check Not ready and shows the AI row: if it counted as 0, a busy or wedged Ollama
  would pass. The row offers "Unload it" (calls `setup_assist unload`, then checks again) and "Turn the AI helper off",
  so the booth always has one press out. Any model in that Ollama counts, because all of them share this PC's 4 cores
  and 16 GB (C0).
- After T-04, `can_start` is `gate::allows(&rows)` and nothing else decides (T-04 :177, :324). So the AI verdict is a
  row plus an arm in `gate::allows`, costed in T-04's gate row (171-173 / 180), never a bypass of T-04's single rule.
  Every way in passes that gate (FD-31, T-04), so the HTTP and Stream Deck starts are covered too.
- On the page, `healthState` adds the AI row when `ai_loaded > 0` ("The AI model is still loaded in Ollama. I won't
  start listening until it's unloaded.").

**Cost, for that ticket.** "readiness (src-tauri/src/readiness/)" measures 1,300 / 1,300 on main; T-04 § 6 leaves it at
1,299 at best and at 1,300 in its T04-N0 form. The probe is an `.await` inside a `match` or `if let`, which rustfmt lays
out over about 4 lines, so the earlier "+3" was low. The earlier plan paid for it by moving `sample_level`
(`gui.rs:208-227`, 20 code lines) out of readiness and called that "a move, not an increase (the `vad/` precedent)".
The precedent says the opposite: `loc_budget.py:83-85` raises the receiving cap and lowers the source cap by exactly
the moved lines, so "both headrooms are unchanged to the line"; the hotkeys move (`:57-66`) and the wiring split
(`:120-130`) work the same way. A move frees no readiness room. If that ticket moves code, it records the move that way
(readiness cap 1,300 → about 1,280) and still has to find the probe's lines; that is its budget question (open point
4). Health: the AI row, +2 or +3.

### 3.5 The audio input (step 3): no live meter

Step 3 shows the input voxxa is set to, by name, with Yes and Change. That is what 03 S-06 asks ("Audio input:
<device>. Is that right?", `03-uiux-and-handoff.md:500-501`), and FD-40 and the 15:21 message ask for nothing more. The
Default-input sentence stays, since the check's Sound row is red without a named device (`check.rs:137-146`). Step 6's
check opens the named device for 10 s, and its Sound row reports no sample, a quiet input or a hum; FD-31 makes that
check the authority, so it is the proof that voxxa hears the desk. `mic-level` comes only from the listening loop
(`commands/mod.rs:96`), so a meter would need its own source. This spec builds none: no `setup_level` command, no
`level.rs`, no `sample_level` move, no 10 Hz event, no 60 s, `visibilitychange` or close shut-offs. If the founder
wants a meter, it is a later ticket with its own budget line (open point 18).

### 3.6 Planning Center in step 4

The import is the extracted `importFromPlanningCenter({ serviceTypeId })` (T-36 § 10 point 3), with TS-36-0's
characterization tests written and green first. It lists service types, picks the plan dated today, else the next one,
imports it and loads it as `main.js:249-253` does, with one status sentence per stage. Where it lives is open point 3.
Without a pair, step 4 shows the pointer sentence, an Open Settings link and Skip, and calls no `pco_*` command. Settings
sits behind the inert Set-up, so without the link the volunteer would close Set-up, pair, reopen, and walk steps 1-3
again to reach the import. Open Settings closes Set-up and opens Settings on the Planning Center panel; reopening
Set-up in the same launch resumes at step 4 (§ 3.1). About +3 lines.

### 3.7 What retires and what moves

- `src/simple/firstrun.js` retires (204 code lines on main, by the review's count). `applySavedDevice`,
  `reconnectPresenter`, `loadTodaysSet` and `savedPresenter` move to `src/setup/launch.js` unchanged. `simple.js:6`
  imports them from there.
- Dead once the 20-second test goes, and deleted with it: `testVerdict` (`src/simple/logic.js:58`) and its test
  (`tests/gui/simple_logic.test.mjs:121-139`, plus its name in the import on `:6`), `.fr-lockup` (`simple.css:29`), the
  `.fr-extra progress` selector (`:32`; Set-up has no native `<progress>`), and `public/voxxa-lockup.png` (used only at
  `firstrun.js:23`).
- Reused, not copied: `.fr-step` (the step line) and `.fr-extra` (flex column, gap 8: the step's controls) stay in
  `simple.css` and Set-up uses them, so `setup.css` repeats neither. `.fr`, `.fr-card` and `.fr-actions` stay: Call for
  help uses them.
- The guide's third-person copy, its unlabelled `select`, its second accent fill on the test step (V19B234-14) and its
  toast-watching start detection are not carried over.
- Every guide check is rewritten for `#setup`, not only `tests/gui/e2e.mjs:196-319`: every match of `firstrun`,
  `fr-next`, `fr-skip`, `s-guide`, `openFirstRun` or `firstLaunchDone` in that file, at `:196-331`, `:456`, `:594-606`,
  `:820-822`, `:1356-1442`, `:1509-1600` and `:1658-1670`. So are three QA scripts:
  `scripts/qa/call-for-help-real-app.mjs:56` (it throws on a null `#firstrun`), `csp-real-app.mjs:75` and `:101`, and
  `simple-mode-real-app.mjs:50`, `:61-89` and `:116-124`.

## 4. Edge cases and failure paths

- **Set-up opened while a session runs.** The steps open only while voxxa is off. While `get_status().is_running`,
  the Set-up link opens one screen on the `--scrim` look (the `.fr` default): "I'm listening right now. To change
  anything, close Set-up, open Advanced mode and press Off." and a Close button, with no steps, no bar and no motion.
  The main interface has no Off (T-07 § 1); Off is Advanced mode's (T-35), which ships in the same rc. "■ STOP" on the
  main interface ends following, not listening, so the copy does not name it as the way in. This replaces a
  "while following" variant on every step (Change, Import and Test disabled, a new input held for the next start, the
  check in its Run-card form, `motionOn` reading `get_status` and three events), which T-36 § 4 approved for a single
  check page and which here would cost about seven times as much while allowing nothing Settings does not. Under the
  opaque full-window steps, a `presenter_lost` alert (`flags.js:11`, `:28`) would be neither seen nor announced, the
  old copy pointed at controls Set-up hides and at labels that do not exist (the button reads "■ STOP FOLLOWING (rest
  of service)", `run.js:33`, and does not stop listening, `hotkeys.rs:3`; Simple's switch reads "Off", `simple.js:22`),
  and the guard swallowed every key, F20 (STOP) included. So the following screen makes only `#app` and `#simple`
  inert, leaves the flags layer live, and lets every key but Esc through, so F20 and the move keys keep working
  (§ 3.1). If the founder wants read-only steps instead, every step needs the same pass-through while running (open
  point 17).
- **A start while the steps show.** The keyboard cannot start one (T-05: Space does nothing). A Stream Deck or HTTP start
  goes through the gate as usual, and one `machine-state` listener closes Set-up; each step keeps what it saved.
- **No presentation app found.** "I found no presentation app on this computer or network." with Search again and Pick
  from the list (the `list_presenters` kinds, as Settings).
- **Several apps found.** One choice card per app under "Which one do you use on Sunday?"; Yes saves the checked one.
- **WorshipTools Presenter only.** Used at once, as today (`firstrun.js:136-140`), in first person.
- **FreeShow on another computer.** "I found FreeShow at <host>." The existing warning applies: the password crosses the
  network unencrypted (ADR-025 § 6). The stored password goes only to the host it was typed for (§ 3.2).
- **FreeShow answers 401.** With no password typed in this step (none stored for that host, or the stored one
  refused): "FreeShow asks for its API password. Type it below." After a typed password: "FreeShow refused the
  password. Type it again." The stored entry stays until a new one replaces it or the user presses Forget password.
- **The credential store refuses a write** (a locked-down Windows profile, a denied Keychain, no Secret Service). "I
  couldn't save it in Windows Credential Manager, so I saved nothing." The error's detail goes to `console.error`,
  never on screen. Nothing falls back to `localStorage`.
- **The migration fails.** The keys stay; the next launch retries (§ 3.2).
- **The Default input.** "I'm on the Default input. Pick the sound desk's input by name, so the check knows which one to
  test." The check's Sound row is red without a named device (`check.rs:137-146`).
- **The saved input is gone** (not in `list_audio_devices`). "I can't find <device> any more. Plug it back in, or press
  Change."
- **Planning Center:** no pair (Open Settings, § 3.6); a refused pair ("Planning Center refused the saved pair. Pair it
  again in Settings." with Open Settings); more than one service type and no last choice (a labelled `select` first);
  no plan from today on; slow (a line at 10 s, the failure at 30 s); a double press on Import (one import,
  `aria-disabled`).
- **AI, Local:** Ollama not running; an address that is not this PC ("Only an address on this PC works for a local
  model."); no models pulled; only cloud models (hidden, so "Ollama has no models yet"); a redirect (not followed).
- **AI, Hosted:** a refused key (401, 403); rate limited (429); offline; the provider down; a key over 1,024
  characters. A refused test stores nothing and the field keeps the typed key. Switching provider keeps the other key
  until Forget key.
- **The voice model download fails.** "The download didn't finish. Check the internet connection, then press Download
  again." The detail goes to `console.error`.
- **The check itself fails.** `CHECK_FAILED`, Check again.
- **Not ready.** The red rows `setupVerdict` reads (Sound, Slides app, the voice model), Check again, Back, and Finish
  anyway. Finish anyway shows its own end screen and writes `voxxa.firstLaunchDone`. The check page still gates every
  start, Songs included.
- **Set-up closed mid-request.** The result is dropped by `still(i)`. The request is not cancelled; it ends by its cap.
- **Flags.** They sit under Set-up's steps (z 950 < 1000), as under every `.fr` card. Closing Set-up shows them. The
  following screen leaves them live.
- **The window resized, or 200 % text.** Only `.sx-mid` scrolls; the header band and the bar stay, and so does the
  action row above 420 px tall (§ 7).
- **Focus.** Set-up never raises or focuses the OS window. Opening it at launch is the only time it appears by itself.

## 5. Seams under test

Test-first, behaviour, not wording. No test reads source text or asserts a sentence; tests assert sentence ids,
codes, calls and storage.

| Seam | Test (one red case each) | The break it catches |
|---|---|---|
| TS-W-0 the import, pinned before it moves | TS-36-0 as T-36 wrote it: characterization e2e on today's Slides-tab panel, green before the extraction and after | a step dropped or reordered in the extraction |
| TS-W-1 the store (`tests/setup_secrets.rs`, the crate's mock store) | set, has, forget per name; `status` serialised contains no stored value; a value over 1,024 characters is refused; a refused write's error text holds no part of the value; the startup check refuses a mock default builder | a secret returned to the webview; a secret in an error; a build that silently keeps secrets in memory |
| TS-W-2 the FreeShow fill (`setup::secrets::freeshow_for` with the mock) | FreeShow, no typed password, one stored for the same host and port: the driver config carries it, with 127.0.0.1 and `localhost` as one host; a typed one wins; FreeShow at a host other than the saved one: `None`; OpenLP or OpenSong with no password: `None` | a reconnect that fails every launch after the migration; the stored password sent to another app or host |
| TS-W-3 the Planning Center client (`pco_client` with the mock and the PCO stub) | with a stored pair the stub sees Basic auth from the store; with none, the error "not paired" and 0 requests | the webview still holding the pair |
| TS-W-4 the migration (node, `migrationPlan(storage)` pure) | a profile with a FreeShow form holding a password and a PCO pair yields two moves, the FreeShow one with its form's host and port; an OpenLP form with a password yields a strip and no move; the plan holds key names, never values; a profile without them yields none | a secret left behind; a secret stored for the wrong app; a secret in a log |
| TS-W-5 the migration end to end (e2e over the GUI mock) | plant a password and a pair: after launch, no key or value in `localStorage` or `sessionStorage` (every key, not only `voxxa.*`) contains either string, and the mock saw one `setup_secret set` each; with the mock store failing, both keys stay; Settings' Forget makes one `setup_secret forget planning-center` and shows "Forgotten." only after it succeeds | the bug this task fixes; a pair left in the store after Forget |
| TS-W-6 the projection | deferred to the first AI job (ADR-040 rule 1): a set whose titles, slide text and group names hold marker strings gives a `project()` JSON with none of them | text sent to a hosted model |
| TS-W-7 the hosted body | deferred to the first AI job (ADR-040 rules 1 and 3): every string value is a fixed task id, a fixed instruction, a role or a label; no sampling field; a `refusal` stop reason is reported as a refusal | a field that lets text through; a refusal read as an answer |
| TS-W-8 the loopback guard (the rc.11 Local test uses it) | accepts `127.0.0.1`, `[::1]`, `localhost`; refuses a LAN address, `0.0.0.0`, `ollama.local`, `localhost.example.com`, `127.0.0.1.nip.io`, `http://127.0.0.1@example.com`, `https`; a stub that answers 302 to another host is not followed. With the first job (ADR-040 rule 2): `ask_local` refuses a `-cloud` or `:cloud` model before any request | a request leaving the PC; text sent to a cloud model through loopback |
| TS-W-9 the clients, list models only (a loopback stub, base injectable in tests only) | Bearer to OpenAI-compatible hosts and none to Ollama; Anthropic gets `x-api-key` and `anthropic-version: 2026-10-21`; 401 maps to the key-refused code, 429 to busy; the stub answers 400, 401 and 500 with a body that holds the key, and the returned error, the webview and `diagnostics::recent_log()` hold none of it; a hosted stub's cross-host redirect is not followed; `-cloud` and `:cloud` models are not in the Local list | a key sent the wrong way; a key echoed into an error or the log; a cloud model offered as local |
| TS-W-10 the op's admission (`setup::assist::admit(running)`) | `test` refused while running. With the first job: hold the guard, set running, release, and the op is refused; a local ask ends with one `/api/generate` carrying `keep_alive: 0` (ADR-040 rules 3 and 5) | AI work during a service |
| TS-W-11 the check verdict | deferred to the first AI job (ADR-040 rule 4): a non-loopback endpoint makes 0 requests; refused counts as 0; a timeout gives Not ready with the AI row; `ai_loaded` 1 gives a red row that `gate::allows` refuses | a start with a model loaded; a wedged Ollama that passes |
| TS-W-12 the wizard logic (node, `tests/gui/setup_logic.test.mjs`) | `resumeAt(storage)`, with and without the `ai` step; Back hidden on step 1; `motionOn({reduced, visible, paused})` true only when all allow, false when paused; `barValue(step, phase)`: entering step i gives (i−1)/N, the timed check ends at (N−1)/N + 0.95/N, Ready at 1, Not ready back at (N−1)/N; `setupVerdict(state)` green with Songs red, Practice amber and HOLD grey, red with Sound or the Slides app red or no voice model; `aiStatement(mode)` returns the ids for that mode; the plural helper | motion that cannot be paused; a bar that says done too early, or goes back between the download and the check; a midweek first run that ends Not ready; the wrong statement |
| TS-W-13 the wizard (e2e) | fresh profile: `#setup` at step 1; Space on Next makes 0 `start_listening` calls; the main interface's "Set-up" link reopens it; Esc closes except on a first run; ArrowDown in step 5's radiogroup moves `aria-checked` and focus; step 2 Yes connects and moves on, Change shows the picker; step 3 Yes saves and moves on, Change then Use makes one `select_audio_device`; step 4 with a pair makes the three `pco_*` calls and shows no pairing field, without one 0 calls, and Open Settings closes Set-up on the Planning Center panel and a reopen lands on step 4; a double press on Import makes exactly one `pco_import_plan` call and focus stays on the button; step 5 (PR-C): a refused Test makes 0 `setup_secret set` calls and the field keeps its value, a passing one makes 1 call and leaves it empty, and Model stays `aria-disabled` until a test passes; after each passing Test, Connect and Use, and after the migration, every `type=password` input in `#setup` and in Settings has `.value === ""` (the live property: `outerHTML` serialises only the `value` attribute, so it cannot fail); step 6 calls `check_ready` with the check page's arguments; a fresh profile with no songs and mock Sound green shows the completion; Launch voxxa makes 0 `start_listening` calls, and after a reload `#setup` is hidden; with the mock running, no step renders (the following screen shows); a mock `machine-state` closes the steps; the bar's pixel probe with `--sx-p` at 3/7: the left 43 % lit, the right `--bg`; at 210 × 300 `.sx-mid` has `clientHeight` ≥ 120 on every step; at 420 × 600 the top of Next or Yes is the same on every step; 0 CSP violations; at 420 × 600 and at 200 % no horizontal scroll and every button ≥ 44 px; 0 window-focus calls | the founder's rules, each |
| TS-W-14 motion (e2e, plus `tests/gui/setup_tokens.test.mjs`) | with `prefers-reduced-motion` emulated, or the pause pressed, `#setup` has `data-motion="off"` and `#setup.getAnimations({subtree: true})` is empty after a step change and after a `--sx-p` change; the token test: every animation and every transition in `setup.css` sits under `#setup[data-motion="on"]`, animates only `transform` or `opacity` (the check mark's draw excepted), no `transition: width`, no font under 14 px, the texture flow ends by 5 s, the reduced-motion block sets `animation: none` | motion that cannot be stopped; layout-thrashing motion |

**Listed survivors** (no test builds a Tauri `State`; the review reads them; booth lines check them): the
`freeshow_for` fill in `connect_presenter`; the three `pco_client()?` lines; the `setup_assist` wrapper passing only
`sessions`; the three new `lib.rs` lines (`mod setup;` and two `generate_handler!` lines). The mutation check runs on
`src/setup/logic.js`, `secrets.rs` and the loopback guard.

## 6. Budget

Tokei code lines as `scripts/loc_budget.py` counts them. **Not measured here** (tokei, cargo and npm were not run). The
"after T-05" column is T-03 open point 5's recorded table; this lane merges after T-05.

Rows are named by their `loc_budget.py` labels (`:212-238`).

| Row (cap) | After T-05 | This lane | After | If the row is full |
|---|---|---|---|---|
| "GUI (src/, index.html, stage.html)" (3,000) | 2,845 | `main.js`: three `pco_*` calls drop their pair (−4), the panel stores through `setup_secret` (+1), its restore block (−1), Forget also forgets the stored pair (+1), FreeShow's saved-password line, now with its host and port (+2), the import export (+8, if it stays in `main.js`) | 2,852, or about 2,791 if the import moves to `src/setup/` | 2,850 is the 95 % stop line: open point 3 |
| "setup GUI (src/setup/)" (new) | — | `setup.js` 125 (holder, open, close, the key handler, inert, the following screen, the motion toggle), `steps.js` 85 (steps 1-4 and 6), `ai.js` 60 (step 5, PR-C), `logic.js` 70 (copy, `resumeAt`, `setupVerdict`, `barValue`, `motionOn`, the plural and date helpers, `aiStatement`), `migrate.js` 20, `launch.js` 25 (moved), `setup.css` 95 | about 480 (about 420 before PR-C; +60 with the import) | new row: ADR-028 amendment 7 |
| "Simple mode (src/simple/*)" (600) | 477 | `firstrun.js` retires (−204 by the review's count; this spec first had −190), `testVerdict` leaves `logic.js` (about −15); no Set-up button (T-07 never shows `#simple`) | about 259 | — |
| "health check (src/health/)" (450) | 248 | `checkNow` export +3 | 251 | — |
| "wiring (dispatch.rs, listen.rs, http_api/, commands/)" (1,438) | 1,430 | the three `pco_*` commands read the pair from the store (−10); the FreeShow fill with its kind and host check (+3) | about 1,423 | — |
| "readiness (src-tauri/src/readiness/)" (1,300) | 1,299 | 0: no argument, no probe, no move (§ 3.4) | 1,299 | — |
| T-04's gate row (180) | as T-04 leaves it | 0: no `Change::Assist` in rc.11 | — | — |
| "setup Rust (src-tauri/src/setup/)" (new) | — | `secrets.rs` 65 (with the FreeShow host binding and the mock check), `assist/mod.rs` 25 (`test` only, refused while running), `clients.rs` 45 (two auth shapes, list models only, the loopback guard, the cloud filter, sensitive headers, no redirect) | about 135 (about 65 before PR-C) | new row: ADR-028 amendment 7 |
| "everything else in src-tauri/src" (904) | 899 | `mod setup;` +1; `setup_secret` (PR-A) and `setup_assist` (PR-C) in `generate_handler!` +2 | 902 | at 904 the lane stops. The review reads this row at 903 / 904 on main, so PR-A needs T-03…T-05 to leave it at 901 or less, as the T-03 table records; not measured |
| "importers/ + planning_center/", "presenters/ total", the two flags rows, "Run card (src/run/)" | — | 0 | — | — |

**ADR-028 amendment 7 (proposed, needs the founder):** two new rows, capped near the trimmed estimates plus a small
margin, as the latest rows were: T-33's flags rows are 130 and 200 "as the approved spec set them" and sit at 128 and
168 (`loc_budget.py:183-188`), the Run row is 350 "as the block set it" (`:102-108`), and T-04's gate row is 180 for an
estimate of 171. **Set by the team lead under the founder's "increase to whatever you need" (2026-12-07 18:09 UTC):**
setup GUI, cap 680 (about 540 estimated with the import in `src/setup/pco.js`, plus about 25 % room); setup Rust, cap
170 (about 135 estimated, plus about 25 % room). Not FA-54's × 3: a × 3 cap lets the wizard double before the cap stops
it. If T-07 or T-35 needs the GUI row raised, that PR states the new cap and cites the same answer (open point 16). The review trigger fires when a row passes its estimate. `loc_budget.py` subtracts
`src/setup/` from the GUI row and `setup/` from "everything else", as it does for `setsource/`. Why not ADR-017's Simple
row, made for "Simple mode and its first-run flow" (`:93-96`): once `firstrun.js` retires it has about 330 free lines
(not measured), so Set-up fits there only if its GUI part stays under about 320, and the estimate is 480. No cap is
raised, and nothing moves into or out of readiness. The SVGs and the emblem PNG in `public/` count in no row; TS-W-14
caps each SVG at 8 KB.

Tests added: about 20 cargo tests (TS-W-1, 2, 3, 8, 9, 10), two node test files (about 30 cases) added to `test:gui`
(`package.json:12`), about 55 e2e checks; every guide check and the three QA scripts rewritten (§ 3.7).

**Order inside the lane.** Three transactions, so a late AI step never holds up the FD-40 wizard. PR-A: the store
(`secrets.rs`, with the `ai-*` names from the start), the migration, the Settings changes (Forget included),
`connect_presenter` with its host binding and the `pco_*` commands (the confirmed bug). PR-B: steps 1-4 and 6, the
visuals, the check hook and the retirement of `firstrun.js`; its step array has no `ai` entry, so the wizard ships with
five steps. PR-C: step 5 and `setup_assist test`; it adds `ai` to the array. All three land in rc.11 after T-05 (open
point 2).

## 7. Design handoff: S-06 Set-up

### Overview

Set-up walks a church volunteer through six steps (five until PR-C) the first time voxxa runs, and again whenever they
press "Set-up". It confirms what voxxa found, so nobody has to know a device name (recognition over recall). It looks
like the founder's references: a dark card over black with teal contour lines, the circle emblem, glowing teal pills
and a topographic progress bar. It runs on the booth PC, which also runs the speech model, so every motion is cheap, a
button pauses it, and the steps never show while voxxa listens.

### Layout

Window 420 × 600 CSS px by default (`tauri.conf.json`). One centred card of fixed height on a full-window background.

| Part | What it holds | Size |
|---|---|---|
| Background `#setup` | `--bg` with the contour layer (`::before`) | full window; padding 16 (8 at ≤ 300 px) |
| Card `.fr-card` | flex column; the card itself does not scroll (`overflow: hidden; scrollbar-gutter: auto`) | width 100 %, max 380; height `min(100%, 560px)`; padding 20 (12 at ≤ 300 px); gap 12 |
| Header band `.sx-head` | first line: "Step 2 of 6" (`.fr-step`) left, the motion toggle and × right; second line: the progress bar | min-height 44; bleeds to the card edge (`margin: -20px -20px 0`); at ≤ 420 px tall the bar joins the first line |
| Progress bar `.sx-bar` | the step's progress; on step 6 the download's and the check's, inside the last step's share | full band width less the padding; 24 tall (16 at ≤ 300 px) |
| Middle `.sx-mid` | the emblem, the title, the message, the controls and the action row | `flex: 1 1 auto; min-height: 0; overflow-y: auto; scrollbar-gutter: stable` |
| Emblem `.sx-emblem` | step 1 and the completion only | 96 (64 at ≤ 300 px or ≤ 420 px tall); centred above the title |
| Title `h2#sx-title` | step title | `--sx-fs-display` on steps 1 and done, `--fs-title` otherwise |
| Message `p#sx-msg` | one status sentence | `--fs-body` |
| Controls `.fr-extra` | the step's controls | flex column, gap 8 (the guide's rule, reused) |
| Actions `.fr-actions` | Back (link) left; the pill buttons right | gap 8 16; wraps; `margin-top: auto` and `position: sticky; bottom: 0`, so it stays visible and at one y on every step; at ≤ 420 px tall it scrolls with the middle |

Why the card is built this way. `.fr-card` scrolls as a whole today (`simple.css:28`), and `setup.css` would override
neither property, so the band, the bar and the action row would scroll away, and the band's right bleed would stop
6 px short of the card edge, the width of the scrollbar gutter (`main.css:325`). Making only a body scroll is not enough
at 200 % (210 × 300): the fixed parts take about 110 px (borders 2, band 44, three gaps of 12, bar 16, bottom padding
12) plus the actions, and on step 6 Not ready "Back · Check again · Finish anyway" wraps to three rows at 168 px wide
(about 148 px), which would leave about 26 px for the title, the message and the rows. So at ≤ 420 px tall only the band
stays fixed and the actions scroll. `.fr` centres the card (`simple.css:27`) and the card's height followed its
content, so the action row jumped between a one-choice step and a long one; the fixed height keeps Next in one spot
(L7).

At 560 px wide or more (a widened window), the welcome step puts the emblem left of the title, as `image.jpg` does.

### Design tokens used

Existing (`main.css:1-26`): `--bg`, `--surface`, `--surface-2`, `--text`, `--text-dim`, `--border`, `--border-strong`,
`--accent`, `--accent-hover`, `--on-accent`, `--focus`, `--ok`, `--warn`, `--danger` (the check rows, through
`health.css`'s dots), `--r-control`, `--r-surface`, `--r-pill`, `--dur-slow`, `--ease-out`, `--fs-small`,
`--fs-body`, `--fs-title`, `--shadow-overlay`.

New, scoped to `#setup` in `src/setup/setup.css` (so `tokens.test.mjs:47`'s count of 12 stays true):

| Token | Value | Use |
|---|---|---|
| `--sx-glow` | `rgba(9, 194, 199, 0.45)` (`--accent` #09c2c7 at 45 %) | the emblem's glow, the bar outline, the primary pill |
| `--sx-topo-alpha` | `0.16` | the contour layer's strength |
| `--sx-ease-in-out` | `cubic-bezier(0.65, 0, 0.35, 1)` | the background drift |
| `--sx-dur-drift` | `40s` | the background drift, one way |
| `--sx-dur-flow` | `8s` | the texture loop inside the bar during a wait (the mp4's length); 5 s of it play, then it holds |
| `--sx-wave` | `48px` | the wave mask's tile width, and the distance one loop moves |
| `--sx-dur-draw` | `600ms` | the completion check mark |
| `--sx-fs-display` | `28px` (`--fs-title` at ≤ 300 px) | "voxxa Set-up", "Set-up complete." |
| `--sx-emblem` | `96px` (`64px` small) | emblem size |
| `--sx-bar-h` | `24px` (`16px` small) | bar height |

Contrast: `--accent` text on `--bg` is about 8.9:1 and on `--surface` about 8.3:1 (computed by hand from the hex;
`tokens.test.mjs` pins the ring at ≥ 3:1); `--on-accent` on `--accent` is 8.893:1 (pinned).

### Components

| Component | Variant | Props / attributes | Notes |
|---|---|---|---|
| Holder | `div#setup.fr.sx` | `data-motion="on|off"`, `data-first-run`, `data-mode="steps|following"` | for the steps, the `.fr` look is overridden: opaque `--bg` plus contours (recorded deviation, open point 9); the following screen keeps `--scrim` |
| Card | `.fr-card` | `role=dialog`, `aria-modal=true`, `aria-labelledby=sx-title`, `aria-describedby=sx-step` | `--surface` body, `--surface-2` header band (the references' darker card) |
| Close | `button.sx-close` | `aria-label="Close Set-up"` (first run: "Skip set-up") | 44 × 44, an inline SVG ×, `--text-dim`, `--text` on hover |
| Motion toggle | `button.sx-motion` | `aria-label="Pause the moving background"`, `aria-pressed` | 44 × 44, an inline SVG pause mark, beside the ×; the choice is saved as `voxxa.setupMotion` |
| Progress bar | `div.sx-bar > .sx-bar-track > .sx-bar-fill > .sx-bar-tex` | `role=progressbar`, `aria-label`, `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, `aria-valuetext`, `data-busy="timed|live"` | the fill is driven by `--sx-p` (0 to 1, `barValue`) set through `el.style.setProperty`, never a `style` attribute (CSP); during a timed wait with motion off, no `aria-valuenow` and `aria-valuetext="Checking…"` |
| Emblem | `div.sx-emblem > img` | `src="/voxxa-emblem.png"`, `width=96`, `height=96`, `alt=""` (decorative; the title names the screen) | the 256 × 256 emblem that already exists (`src-tauri/icons/128x128@2x.png`, 89,598 bytes), shipped as `public/voxxa-emblem.png`: `public/voxxa-logo.png` is 128 × 128 and blurs at 96 CSS px at any display scaling over 133 %. The emblem has its own teal ring at its edge, so CSS adds only the glow |
| Pill buttons | `.primary-btn.sx-pill`, `.secondary-btn.sx-pill`, `.sx-pill.sx-outline` | `aria-disabled` while their call runs | the shared button base (`main.css:53`), plus `--r-pill` and padding 24; only the primary glows |
| Choice cards | `button[role=radio].sx-choice` in `div[role=radiogroup]` | `aria-checked`, `aria-describedby` for the line under each | step 2 when several apps are found, and step 5; 48 tall; selected `--accent` border and a 4 px inset ring; arrow keys through `setupKey` |
| Question row | `.sx-question` | Yes is `.primary-btn.sx-pill` (saves and moves on), Change is `.secondary-btn.sx-pill`; both carry `aria-describedby` on the found-item sentence | steps 2 and 3 |
| Fields | `label` above `input` or `select` | `for`; secrets `type=password autocomplete=off`; Model `aria-disabled` until a test passes | the Field row (03:108-109): `--surface-2`, `--border-strong`, 44 tall, `--r-control` |
| Check rows | `ul.h-rows` | — | `health.css`'s rows and dots, reused; Songs, Practice and HOLD as one "For Sunday" line |
| Done mark | inline SVG `circle` and `path` with `pathLength=1` | `aria-hidden=true` | stroke `--accent`, 3 px |

### CSS for the visual system

The topographic background is a mask, not a video and not a raster: `public/setup-topo.svg` (viewBox 0 0 1200 800, 12 to
20 closed contour paths, stroke only, `vector-effect: non-scaling-stroke`, at most 8 KB), painted in `--accent`, so the
colour stays a token. It sits in `public/`, served as is from `'self'`, because Vite would inline a small imported SVG
as a `data:` URI that `img-src 'self'` blocks. The bar's texture is `public/setup-waves.svg`, wave bands as filled paths,
used the same way. The mp4 is the founder's motion reference only: it is not committed (the media guard) and not
shipped. Its stills are Phase B's look reference.

```css
#setup { --sx-glow: rgba(9, 194, 199, 0.45); --sx-topo-alpha: 0.16; --sx-ease-in-out: cubic-bezier(0.65, 0, 0.35, 1);
  --sx-dur-drift: 40s; --sx-dur-flow: 8s; --sx-dur-draw: 600ms; --sx-fs-display: 28px; --sx-emblem: 96px; --sx-bar-h: 24px;
  --sx-wave: 48px; background: var(--bg); overflow: hidden; }
#setup::before { content: ""; position: absolute; inset: -6%; pointer-events: none; background: var(--accent);
  opacity: var(--sx-topo-alpha); -webkit-mask: url(/setup-topo.svg) center / cover no-repeat;
  mask: url(/setup-topo.svg) center / cover no-repeat; }
#setup[data-motion="on"]::before { will-change: transform;
  animation: sx-drift var(--sx-dur-drift) var(--sx-ease-in-out) infinite alternate; }
@keyframes sx-drift { from { transform: translate3d(0, 0, 0); } to { transform: translate3d(-4%, -3%, 0); } }

#setup .fr-card { position: relative; z-index: 1; height: min(100%, 560px); padding: 20px; background: var(--surface);
  overflow: hidden; scrollbar-gutter: auto; }                            /* the card never scrolls; .sx-mid does */
.sx-head { display: flex; flex-wrap: wrap; align-items: center; gap: 0 8px; min-height: 44px; margin: -20px -20px 0;
  padding: 0 4px 0 20px; background: var(--surface-2); border-bottom: 1px solid var(--border);
  border-radius: calc(var(--r-surface) - 1px) calc(var(--r-surface) - 1px) 0 0; font-size: var(--fs-small); color: var(--text-dim); }
.sx-head .fr-step { margin-right: auto; }
.sx-head .sx-bar { flex: 1 0 100%; order: 1; margin: 0 16px 12px 0; }   /* the band's second line */
.sx-mid { flex: 1 1 auto; min-height: 0; display: flex; flex-direction: column; gap: 12px; overflow-y: auto;
  scrollbar-gutter: stable; }
.sx-mid .fr-actions { margin-top: auto; position: sticky; bottom: 0; background: var(--surface); }
#setup [aria-disabled="true"] { opacity: 0.5; cursor: not-allowed; }

.sx-emblem { align-self: center; flex: none; width: var(--sx-emblem); height: var(--sx-emblem); border-radius: 50%;
  box-shadow: 0 0 24px var(--sx-glow); }                                 /* the emblem draws its own ring */
.sx-emblem img { display: block; width: 100%; height: 100%; border-radius: 50%; }

.sx-pill { border-radius: var(--r-pill); padding-inline: 24px; }
.primary-btn.sx-pill { box-shadow: 0 0 16px var(--sx-glow); }
.sx-pill.sx-outline { background: transparent; color: var(--accent); border-color: var(--accent); }

.sx-bar { position: relative; height: var(--sx-bar-h); border: 1px solid var(--accent); border-radius: var(--r-control);
  background: var(--bg); box-shadow: 0 0 12px var(--sx-glow); }
.sx-bar-track { position: absolute; inset: 2px; overflow: hidden; border-radius: calc(var(--r-control) - 3px); }
.sx-bar-fill { position: absolute; inset: 0; overflow: hidden;           /* clips the texture at the leading edge */
  transform: translateX(calc((var(--sx-p, 0) - 1) * 100%)); }
.sx-bar-tex { position: absolute; inset: 0; transform: translateX(calc((1 - var(--sx-p, 0)) * 100%)); /* inside the fill, counter-moved: it stays put */
  background: linear-gradient(var(--accent), var(--accent-hover)); }
.sx-bar-tex::after { content: ""; position: absolute; inset: 0 calc(-1 * var(--sx-wave)) 0 0; background: var(--bg); opacity: 0.35;
  -webkit-mask: url(/setup-waves.svg) left center / var(--sx-wave) 100% repeat-x;
  mask: url(/setup-waves.svg) left center / var(--sx-wave) 100% repeat-x; }
#setup[data-motion="on"] .sx-bar-fill, #setup[data-motion="on"] .sx-bar-tex { transition: transform var(--dur-slow) var(--ease-out); }
#setup[data-motion="on"] .sx-bar[data-busy="timed"] .sx-bar-fill, #setup[data-motion="on"] .sx-bar[data-busy="timed"] .sx-bar-tex {
  transition-duration: var(--sx-wait, 10s); transition-timing-function: linear; }
#setup[data-motion="on"] .sx-bar[data-busy] .sx-bar-tex::after {
  animation: sx-flow var(--sx-dur-flow) linear 0.625 forwards; }        /* 5 s of the 8 s loop, then it holds */
@keyframes sx-flow { to { transform: translateX(calc(-1 * var(--sx-wave))); } }

.sx-done path { stroke-dasharray: 1; stroke-dashoffset: 0; }
#setup[data-motion="on"] .sx-done path { animation: sx-draw var(--sx-dur-draw) var(--ease-out) both; }
@keyframes sx-draw { from { stroke-dashoffset: 1; } }

@media (max-width: 300px) { #setup { padding: 8px; --sx-fs-display: var(--fs-title); --sx-emblem: 64px; --sx-bar-h: 16px; }
  #setup .fr-card { padding: 12px; } .sx-head { margin: -12px -12px 0; padding-left: 12px; } .sx-head .sx-bar { margin-right: 8px; } }
@media (max-height: 420px) { #setup { --sx-emblem: 64px; }
  .sx-head .sx-bar { flex: 1 1 0; order: 0; margin: 0; }                /* one band row: step line, bar, toggle, × */
  .sx-mid .fr-actions { position: static; } }                           /* the actions scroll with the middle */
@media (prefers-reduced-motion: reduce) { #setup::before, #setup .sx-bar-tex::after, #setup .sx-done path {
  animation: none !important; } #setup .sx-bar-fill, #setup .sx-bar-tex { transition: none !important; } }
```

The bar's markup is `.sx-bar > .sx-bar-track > .sx-bar-fill > .sx-bar-tex`. As first written, the fill and the texture
were siblings in the track: the texture, moved right by (1 − p) · 100 %, showed at the right end of the bar, grew
leftward and slid as p changed, the opposite of the references (a fixed texture revealed left to right behind a
straight leading edge). Nested without `overflow: hidden` on the fill, the texture was never clipped and the bar looked
full on every step. The wave mask now has a fixed 48 px tile and the flow moves by exactly one tile, so the waves keep
their shape at any bar width and a loop would be seamless; the old −33.333 % of a layer 150 % wide was not tied to the
tile, so the 8 s loop jumped every cycle. The flow plays 5 s, then holds. There is no step fade: the body was built once
and only its children were reset, so a fade would play once per open, not per step, and replay as a stray fade whenever
`data-motion` flipped on, while the title beside it changed at once. Every transition sits under
`[data-motion="on"]`. TS-W-13's pixel probe pins the reveal.

Every hover sits in one `@media (hover: hover)` block, as in `main.css`. Hover and press stay instant colour changes:
buttons do not transition (the constant tier).

### States and interactions

N is the number of steps in the array (6, or 5 before PR-C); `barValue(step, phase)` in `src/setup/logic.js` computes
every bar value below.

| Element | State | Behaviour |
|---|---|---|
| Set-up | opening (first run) | at launch on a fresh profile; focus to the title only if the window already has focus |
| Set-up | opening (the main interface's Set-up link) | step 1, or within one launch the step it was closed on; focus to the title |
| Set-up | while a session runs | the following screen only (§ 4): no steps, no bar, no motion |
| Set-up | a start from the Stream Deck or HTTP | one `machine-state` listener closes it |
| Progress bar | entering step i | `--sx-p` = (i − 1) / N; the fill reveals in 300 ms; step 6 opens at (N − 1) / N, so the bar never says done before the check has run |
| Progress bar | download | `data-busy="live"`; `download-progress` fills the first half of the last step's share, (N − 1) / N to (N − 0.5) / N |
| Progress bar | check running | `data-busy="timed"`, `--sx-wait: 10s`: from where it stands to (N − 1) / N + 0.95 / N, linearly over the sample; the status line announces the start |
| Progress bar | Ready | to 1 in 300 ms; the completion shows |
| Progress bar | Not ready | back to (N − 1) / N; the status line carries the verdict, never a full bar beside "Not ready yet" |
| Progress bar | timed wait, motion off | the fill does not move (a 10 s wait that jumps to 0.95 at once is fake progress); `aria-valuenow` removed; `aria-valuetext` "Checking…" |
| Yes (steps 2, 3) | press | saves the found item and moves to the next step |
| Change | press | the step shows its picker; Use saves and returns to the question |
| Next (steps 1, 4, 5) | press | goes to the next step; step 5 writes `voxxa.ai` (Off when nothing was picked) |
| Next, Yes, Test connection, Import, Download, Check again | while its call runs | `aria-disabled="true"`, presses ignored, focus stays on it; opacity 0.5, `cursor: not-allowed` |
| Back | step 1 | hidden |
| Test connection | press | `setup_assist test {provider, endpoint, key}` tests the typed key in memory; a pass stores it with `setup_secret set` and clears the field; a failure stores nothing and the field keeps the key (never clear input on a failed submit) |
| Model select | before a passing test | `aria-disabled`, with "Test the connection first to list the models." |
| Open Settings (step 4) | press | closes Set-up and opens Settings on the Planning Center panel |
| Motion toggle | press | flips `aria-pressed`, saves `voxxa.setupMotion`, sets `data-motion` |
| Launch voxxa | press | writes `voxxa.firstLaunchDone = 1`, closes Set-up, shows the main interface (`#app`, T-07); starts nothing |
| Close on the completion, Finish anyway | press | writes `voxxa.firstLaunchDone = 1`; Finish anyway shows its end screen first |
| Close / × / Esc | press | closes; on a first run the × is Skip set-up and writes `voxxa.firstLaunchDone = 1`; Esc does nothing on a first run |
| Primary pill | hover | `--accent-hover` (instant) |
| Primary pill | pressed | `--accent-hover` (instant) |
| Any button | disabled | opacity 0.5, `cursor: not-allowed` (the shared base); Set-up itself uses `aria-disabled` |

Per-step states (03 S-06's table, extended):

| State | What shows |
|---|---|
| Default | the step's question with what voxxa found |
| Loading | step 2: the search sentence (W5), up to 2.5 s; step 4: the import line; step 5: "Testing…"; step 6: the bar |
| Empty | step 2: no app; step 3: no input; step 5: no models |
| No results | step 4: no plan from today on |
| Error | one sentence: what failed and what to do; nothing cleared |
| Offline | step 4 and Hosted: the 30 s line |
| Not ready | step 6: the red rows `setupVerdict` reads; Finish anyway leads to its end screen |
| Success | step 6: the completion screen, with any amber row as a note and the For Sunday line |
| Following | the following screen (§ 4) |

With one item per step, 03's "Partial" state (one of two items confirmed) has no screen here and is dropped.

### Copy (real copy, first person, lowercase voxxa; FD-21, FA-110; proposals for the founder)

| Where | Words |
|---|---|
| Step line | Step 2 of 6 (of 5 until PR-C) |
| Motion toggle | Pause the moving background (its `aria-label`; pressed, it reads "Play the moving background") |
| 1 Title | voxxa Set-up |
| 1 Body | I listen to your sound desk and move the worship slides in your presentation software as the band plays. |
| 1 Second line | Songs only for now; Scripture comes in a later update. Six short steps, and you can change every answer later in Set-up. ("Five" until PR-C: the word follows the step array.) |
| 1 Buttons | Cancel (first run: Skip set-up) · Next |
| 2 Title | Presentation software |
| 2 Found | I found FreeShow on this computer. Is that right? · Yes · Change |
| 2 Found, other computer | I found FreeShow at <host>. Is that right? · Yes · Change |
| 2 Found, several | I found more than one presentation app. Which one do you use on Sunday? · one choice card per app · Yes (saves the checked one) · Change |
| 2 Found, keys | I found WorshipTools Presenter. It has no remote control, so I press its keys for you. Keep it in front during the service. Is that right? |
| 2 Searching | Looking for ProPresenter, FreeShow, OpenLP, OpenSong and WorshipTools Presenter on this computer and network… |
| 2 None | I found no presentation app on this computer or network. · Search again · Pick from the list |
| 2 Password label | FreeShow API password |
| 2 Password help | I keep it in Windows Credential Manager, never in my own files. |
| 2 Password asked (a 401 with nothing typed here) | FreeShow asks for its API password. Type it below. |
| 2 Password saved | Password saved in Windows Credential Manager. · Change password · Forget password |
| 2 Refused (a 401 after a typed password) | FreeShow refused the password. Type it again. |
| 3 Title | Audio input |
| 3 Found | I'm set to listen to <device>. Is that right? · Yes · Change |
| 3 Default | I'm on the Default input. Pick the sound desk's input by name, so the check knows which one to test. |
| 3 Gone | I can't find <device> any more. Plug it back in, or press Change. |
| 3 None | I found no audio input. Plug one in, then press Search again. |
| 4 Title | Planning Center (optional) |
| 4 Paired | Import this Sunday's songs from Planning Center. I use the pair saved in Windows Credential Manager. · Import from Planning Center |
| 4 Done | Imported 1 song from <service type>, <plan date>. · Imported <n> songs from <service type>, <plan date>. (one plural helper; the date through `Intl.DateTimeFormat`) |
| 4 Not paired | Planning Center isn't paired yet. Pair it once in Settings, then come back here. You can skip this step. · Open Settings · Skip |
| 4 Refused | Planning Center refused the saved pair. Pair it again in Settings. · Open Settings |
| 4 Offline | Still waiting for Planning Center… (10 s) · I couldn't reach Planning Center. Check the internet connection, then press Import again. (30 s) |
| 5 Title | AI helper (optional) |
| 5 Intro (rc.11) | An AI helper can prepare things for me before the service. Nothing uses it yet: the first job comes in a later update. It stays off unless you turn it on. |
| 5 Choices | Off: "Nothing leaves this PC." · Local: "Ollama on this PC." · Hosted: "Claude, ChatGPT or Grok, with your own key." |
| 5 Local | The model runs in Ollama on this PC. When a job uses it, I send your slide text only to Ollama on this PC, and I hide its cloud models. |
| 5 Hosted | The model runs at Claude, ChatGPT or Grok. When a job uses it, it sees only the shape of your service: items, sections, slide numbers and holds. It never sees lyrics, slide text or song titles. |
| 5 Always (Local, Hosted) | The AI never moves a slide. It works only while I'm off, never during the service. |
| 5 Fees (Hosted only) | voxxa charges no fees for this. Your provider may bill your own account for what the helper uses. |
| 5 Fields | Ollama address · Provider · API key · Model |
| 5 Model, before a test | Test the connection first to list the models. |
| 5 Results | Connected. I found 1 model. · Connected. I found <n> models. · Ollama isn't answering at that address. Is it running? · Only an address on this PC works for a local model. · Ollama has no models yet. Pull one in Ollama, then test again. · The provider refused the key. · The provider is busy. Try again in a minute. · I couldn't reach the provider. Check the internet connection, then test again. · Key saved in Windows Credential Manager. |
| 5 Refused while running | The AI helper works only while I'm off. Turn Songs off first. |
| 6 Title | Start check |
| 6 Model | I need a voice model, Tiny. It downloads once and stays on this computer. · Download |
| 6 Model failed | The download didn't finish. Check the internet connection, then press Download again. |
| 6 Running | Checking the sound and the slides app. Play music or talk into the desk's input while I check. This takes about 10 seconds. |
| 6 For Sunday | For Sunday: today's songs, the rehearsal and the HOLD test are checked when you choose Songs. |
| 6 Not ready | Not ready yet · Check again · Back · Finish anyway |
| Finish anyway screen | Set-up saved. I'm not ready yet: <red row name>. I check again when you choose Songs. · Close |
| Done headline | Set-up complete. |
| Done sub | voxxa is ready. |
| Done tagline | When the band begins, press Start Listening, and I'll follow. |
| Done buttons | Launch voxxa · Close |
| Following (the only screen while a session runs) | I'm listening right now. To change anything, close Set-up, open Advanced mode and press Off. · Close |
| Store refused | I couldn't save it in Windows Credential Manager, so I saved nothing. |

On macOS and Linux "Windows Credential Manager" reads "the Keychain" and "the system keyring". The check sentences come
from `src/health/logic.js`; none is copied. 03 S-06 writes "Is that right?"; T-36 and the request wrote "Is this right?"
(open point 10). No sentence carries a raw error (rule 15): each crate or IPC error maps to one sentence above, and its
detail goes to `console.error`. Counts go through one plural helper and dates through `Intl.DateTimeFormat`. The done
tagline names the control the volunteer sees: Launch voxxa lands on the main interface (`#app`, T-07), where the start
is `#listen-btn` "Start Listening" (T-07 (A), `index.html:153`). The step 3 sentence says what
voxxa is set to, not what it heard, since nothing has been heard yet. The 5 Fees line shows under Hosted only: no
provider bills anything for Local.

### Responsive behaviour

| Width | Changes |
|---|---|
| ≥ 560 px (window widened) | welcome: emblem left of the title, as `image.jpg` |
| 301-559 px (the 420 px default) | the card at 380 max, centred; emblem above the title; actions on one row (Back left, pills right) |
| ≤ 300 px (200 % text: 210 CSS px wide, 300 tall) | padding 8 and 12; emblem 64; display title at `--fs-title`; bar 16; the pills wrap, the primary on its own row at the right; only `.sx-mid` scrolls |
| ≤ 420 px tall (200 % text included) | emblem 64; the bar joins the band's first line (step line, bar, toggle, ×); the action row scrolls with the middle, so only the band stays fixed |

Long device names, service types and plan names wrap (`overflow-wrap: anywhere`); nothing truncates.

### Edge cases (screen)

- **Minimum content:** step 1 (no controls). **Maximum:** step 2 with many found apps lists them all as choice cards,
  scrolling inside `.sx-mid`.
- **Long strings:** a device name of 100 characters wraps in the question sentence.
- **Slow connections:** steps 4 and 5 show their working line at once and their failure at 30 s and 10 s.
- **Missing data:** no songs at step 6 is not a failure: Songs shows under the For Sunday line, and the completion
  follows `setupVerdict` (§ 3.1). The check page's Songs row still gates every start.

### Motion

| Element | Trigger | Animation | Duration | Easing |
|---|---|---|---|---|
| Background contours | steps open, motion on | translate (0, 0) to (−4 %, −3 %), alternating | 40 s each way | `--sx-ease-in-out` |
| Progress fill | entering a step | reveal to (i − 1) / N | 300 ms (`--dur-slow`) | `--ease-out` |
| Progress fill | the download | follows each `download-progress` inside the first half of the last step's share | 300 ms | `--ease-out` |
| Progress fill | the check | reveal to (N − 0.05) / N over the sample, then 1 on Ready | 10 s, then 300 ms | linear, then `--ease-out` |
| Texture in the fill | a wait runs | slides left by at most one wave tile, then holds | 5 s (0.625 of the 8 s loop) | linear |
| Done check mark | completion shown | stroke draws | 600 ms | `--ease-out` |

Only `transform` and `opacity` animate, except the one-off check mark. `will-change: transform` sits only on the
background layer while motion is on. There is no step fade (§ 7 CSS).

**Motion runs only when all of these hold** (`motionOn({reduced, visible, paused})`, TS-W-12): `prefers-reduced-motion`
is not `reduce`; the document is visible; the motion toggle is not pressed. Else `data-motion="off"`. No session can run
while the steps show (§ 4: a start closes them), so `motionOn` reads no session state, no `get_status`, and no
`machine-state`, `mic-level` or `listening-stopped` event. The toggle is there because the background moves by itself,
beside the content, for longer than 5 s: WCAG 2.2.2 (Level A) and the no-vibe-tells motion rule ("anything that moves on
its own for more than 5 seconds needs a pause control") ask for a way to pause, stop or hide it, and
`prefers-reduced-motion` is an OS setting a volunteer will not know about. The texture flow stops on its own at 5 s,
however long the wait (a model download can take minutes); after that the fill alone shows the progress. The other
choice, if the founder prefers no toggle: the drift runs for at most 5 s on open and on each step change, then stops
(open point 19).

**Reduced motion, or the toggle pressed:** no drift, no texture flow; every transition is off, so the fill jumps to each
value; during a timed wait the fill does not move at all, `aria-valuenow` is removed and `aria-valuetext` reads
"Checking…"; the check mark shows drawn. `main.css:29`'s global rule stays as the backstop.

**Cost.** Phase B measures WebView2's CPU on the booth PC with Set-up open on step 1 for 60 s, motion on and off
(booth line 7). The target, an opinion: under 2 % of one core above motion off.

### Accessibility

- **Focus order:** on open and on every step change, focus goes to the title (`tabindex=-1`), only if the window already
  has focus. Then Tab from the title: the step's controls in reading order → Back → the pills, then wrapping to the
  band's motion toggle → × (Tab wraps inside the dialog, since the rest of the page is inert).
- **Labels:** the dialog is named by the title and described by the step line ("Step 2 of 6"). Every field has a visible
  `label for` above it, never a placeholder alone. Yes and Change carry `aria-describedby` pointing at the found-item
  sentence, so they read "Yes, I found FreeShow on this computer". The × and the motion toggle have their own labels;
  the toggle carries `aria-pressed`. The emblem and the done mark are hidden from screen readers.
- **What a screen reader announces:** opening: "voxxa Set-up, dialog", then the title as a heading with "Step 1 of 6".
  A step change: the new title and its step line. Results: the message line is the only live region (`role=status`,
  polite), written only when its text changes, so "Connected. I found 4 models." is read once. The progress bar is
  not a live region: the status line announces the check's start and its answer, never each percent.
- **Keyboard:** Space and Enter press the focused button only; voxxa's shortcuts never fire while a step shows (the one
  capture handler guards and dispatches, § 3.1). Arrow keys move inside each radiogroup through that handler. Esc
  closes, except on a first run. On the following screen every key but Esc passes through, so F20 (STOP) and the
  move keys keep working.
- **Pending:** a busy button is `aria-disabled`, never `disabled`, so keyboard focus stays on it (`flags.js:39-41`).
- **Targets:** every control 44 px or taller. **Colour:** no meaning by colour alone; the check rows keep their words.
- **Focus from FreeShow:** Set-up never calls a window-focus API, and opens by itself only at launch on a first run.

## 8. The UI checklist (ui-consistency)

Read 2026-12-07 at main 618f9d9; a snapshot for Phase B, where the code wins. **Set-up against "overlay card"** (a
dialog frame on the scrim with a title, a body and an action row), from `src/simple/firstrun.js:21-27`; 6 members of
8 candidates in the main window. The multi-step part is a family of one (`#firstrun`), so nothing in it is a convention.

- [ ] BLOCKING: § 0 and open point 1, answered before any code.
- [ ] holder: the shared `.fr` overlay and `.fr-card` with `role=dialog`, `aria-modal`, `aria-labelledby`, built once in
      JS — the shared piece. Recorded deviations, from the founder's references: an opaque `--bg` with contours in place
      of `--scrim` (the following screen keeps `--scrim`); a `--surface` card with a `--surface-2` header band in place
      of `--surface-3`; a fixed card height and one scrolling middle in place of a card that scrolls as a whole.
- [ ] title: `h2` with the id the dialog names, sized `--fs-title` (or `--sx-fs-display`), weight 700.
- [ ] step model: one `STEPS` array (the `ai` entry from PR-C); `go(i)` resets title, actions, controls and message;
      Back hidden on step 1; Yes saves and moves on (steps 2, 3); `still(i)` after every `await`; the guide's `.fr-step`
      and `.fr-extra`, reused.
- [ ] fields: a visible `label for` above each; `--surface-2`, `--border-strong`, 44 px, `--r-control`; secrets
      `type=password autocomplete=off`.
- [ ] action row: `.fr-actions`, links first, one accent fill per step; buttons from the shared base. Recorded
      deviation: pills (`--r-pill`) and the glow, Set-up only.
- [ ] pending: `aria-disabled="true"` while a call runs, never `disabled` (`flags.js:39-41`).
- [ ] failures: one plain sentence through `say()` (`textContent`); no raw error text (detail to `console.error`); no
      `alert()`, no toast, no red text.
- [ ] keyboard, inert, Esc, focus: one window capture handler that guards and dispatches (Esc, arrow keys); every other
      `body` child inert while a step shows; Esc except on a first run; focus to the heading.
- [ ] storage: `voxxa.*` keys through one try/catch helper; no secret in any key or value (§ 3.2).
- [ ] values: every colour, radius, size and duration a token; new ones only as `--sx-*` on `#setup` (§ 7).
- [ ] copy: first person, lowercase voxxa, in `src/setup/logic.js`; one plural helper; every new sentence goes to the
      founder.
- [ ] not copied from `firstrun.js`: third-person copy, the unlabelled `select`, the lockup tile, the second accent
      fill, `#simple`-only inert, the toast-watching start detection, the native `<progress>`, the 20-second test.

**Page tasks, in order:** 0. calibrate `ui-consistency:verifying` once on a scratch copy of `firstrun.js:21-27` with
one literal colour planted, outside the repository; if it is not reported, stop. 1. PR-A's Settings changes (the Field
row). 2. Set-up, step by step against this list. The writer never checks its own page; the dispatcher sends each one to
the checker.

## 9. Done check

1. **Founder answers** to open points 1-5 and 14-19 recorded with their dates; ADR-039, ADR-040, ADR-028 amendment 7 and the
   ADR-037 amendment accepted.
2. **Acceptance.** Set-up opens on a fresh profile and from either "Set-up" button; six steps (five until PR-C) with
   Back, Yes and Next and the animated bar; step 1 says Songs only for now; steps 2 and 3 show what voxxa found with
   "Is that right?", Yes and Change; step 4 imports with the saved pair, never shows pairing fields, and offers Open
   Settings without one; step 5 is off by default, says nothing uses it yet, saves a key only in the credential store
   and only after a passing test; step 6 runs the check page's own check and shows the completion when `setupVerdict` is
   green, midweek and with no songs included; Launch voxxa starts nothing, and Set-up does not open by itself at the
   next launch (TS-W-13).
3. **Secrets.** After the first launch on rc.11, no key or value in `localStorage` or `sessionStorage` holds the
   FreeShow password, the Planning Center app id or secret, or an AI key, and no password field holds one (TS-W-5,
   TS-W-13); `setup_secret` never returns a value (TS-W-1); the stored FreeShow password goes only to FreeShow at its
   saved host (TS-W-2); Forget removes the stored pair (TS-W-5).
4. **AI.** rc.11 sends no text and no set structure to any model: the only op lists models (TS-W-9) and is refused
   during a session (TS-W-10); the Local test reaches only loopback (TS-W-8); no response body or key reaches an error,
   the webview or the log (TS-W-9). The projection, the text wall, the asks, the idle rule and the guard order are
   ADR-040 rules for the first job (TS-W-6, TS-W-7, TS-W-11 deferred with it).
5. **Motion.** None under reduced motion or with the toggle pressed; the texture stops by 5 s; no step shows while a
   session runs (TS-W-13, TS-W-14).
6. **Every state** in § 7 built at 420 × 600 and at 200 %; 0 CSP violations.
7. **Gates:** fmt, clippy both ways, `cargo test --features cli`, `test:gui`, `test:gui:e2e`, `loc_budget.py` exit 0,
   `cargo deny`, the lane scan with 0 hits on every commit; the mutation check on § 5's files; the three QA scripts of
   § 3.7 run clean.
8. **Doc Pack in sync:** 03 S-06 takes § 7; 04 F-01 and F-13 name the wizard; 05 gains `setup_secret`, `setup_assist`
   and the `pco_*` signatures; 06's T-36 block points here; the AI decisions get FD numbers in 09's style; ADR-040
   carries the first-job rules. User docs (Set-up, the AI helper, where secrets live) ship with rc.11 (FD-45).
9. **Records:** `status.md`, `handoff.md`, the tickets file.

## Open points for the founder (each with a recommendation)

1. **The wizard against the approved T-36 design (BLOCKING).** Does the 2026-12-07 15:21 message replace T-36 § 10 point 1
   (Set-up as a variant of the check page)? Recommended: yes. Set-up becomes this wizard, the guide retires so there is
   one stepped flow, and step 6 uses the check's own code (§ 0). **Founder, 2026-12-07 18:09 UTC: "yes".**
2. **rc.11 scope.** **Founder, 2026-12-07 18:09 UTC: "release it together"** (the wizard with T-07 and T-35, in rc.11). 06 says no rc until M1's five tasks are in; this adds three PRs after T-05. Recommended: merge PR-A
   (secrets), PR-B (the wizard without the AI step) and PR-C (the AI step and its test op) last in rc.11. If PR-C is
   late, ship PR-A and PR-B: the step array simply has no `ai` entry. If PR-B is late too, ship rc.11 with PR-A alone:
   it fixes the confirmed secrets bug, and the founder's rule that secrets live in the credential store should not wait
   for the visuals. The other choice for PR-C: hold it until the first AI job ships, so rc.11 never shows a helper
   nothing uses (about −100 lines in the setup GUI row for rc.11).
3. **Where the import lives.** In `main.js` (T-36's answer) the GUI row reaches about 2,852 / 3,000 with Forget's line,
   past its 95 % stop line (2,850). In `src/setup/pco.js`, shared by the Settings panel and Set-up, the GUI row drops to
   about 2,791 and the setup row takes about 60. Recommended: `src/setup/pco.js`. It is still one shared function,
   never a copy.
4. **Readiness is full.** rc.11 no longer touches it: the idle rule waits for the first AI job (§ 3.4), so there is no
   argument, no probe and no `sample_level` move. Recommended: the first-job ticket answers its own budget question.
   A move frees no room under `loc_budget.py:83-85`'s rule (both caps change by the moved lines), so that ticket needs
   real room in readiness or a decision from the founder, and it costs its verdict as a row and an arm in T-04's
   `gate::allows`, in T-04's gate row.
5. **A new dependency, `keyring`.** **Founder, 2026-12-07 18:09 UTC: approved with the budget ("increase to whatever you
   need"); vetted before it is added.** It talks to Windows Credential Manager, the Keychain and the Secret Service.
   Recommended: yes, vetted before it is added (dependency-vetting, `cargo deny`), with the features named:
   `windows-native`, `apple-native`, and `sync-secret-service` or `linux-native-sync-persistent`, never bare
   `linux-native`; a startup check that the default builder is not the mock; the Windows persistence scope recorded
   (§ 3.2). The other choice is `windows-sys`'s `CredWriteW` / `CredReadW` / `CredDeleteW` directly, with
   `CRED_PERSIST_LOCAL_MACHINE`: no new crate on Windows, but no store on macOS or Linux. Linux packaging with the
   Secret Service is not checked here.
6. **The 20-second test.** It starts a real session from the guide (`firstrun.js:219`). Recommended: drop it. Step 6's
   check covers the sound and the app, and Set-up never starts listening.
7. **The first AI job.** **Founder, 2026-12-07 18:09 UTC: "yes that is fine".** Recommended: none in rc.11. rc.11 ships the panel, the key store and the list-models test. The
   first job, spoken forms for a designed slide's headline (local only, since it needs text), is a ticket for the next
   rc, and it must meet ADR-040's rules (§ 3.3): the projection, the text wall with cloud models refused, the asks, the
   idle rule in the check with its probe-failure rule, and the guard taken before `admit`. Nothing new acts on the set
   before a shadow Sunday has run on rc.11.
8. **What blocks a start (with the first job).** Recommended: only with the AI helper on Local, and then any model
   loaded in that Ollama, since all of them compete with the speech model for this PC; a probe that fails other than by
   a refused connection blocks too, with "Turn the AI helper off" as the way out. With Off or Hosted, voxxa never asks
   Ollama anything.
9. **The look beyond one look per role.** The opaque topographic background, the darker card, the pills, the glow and
   the motion are Set-up's only. Recommended: yes, scoped to `#setup`, recorded as an ADR-037 amendment (Set-up gets an
   "occasional" motion tier with a pause button; Simple mode, the Run card and the stage stay constant).
10. **Copy.** "Is that right?" (03 S-06) or "Is this right?" (T-36 and the request)? Recommended: "Is that right?", as
    the Doc Pack has it. "Launch voxxa" shows the main interface (`#app`, T-07) and starts nothing. Recommended: keep
    it; it is the founder's own word, and the start stays the operator's press of Start Listening (FD-44).
11. **Old secrets on disk.** WebView2 can keep deleted `localStorage` bytes until LevelDB compacts. Recommended: change the
    FreeShow API password and the Planning Center secret once after rc.11 is installed (booth line 6).
12. **Keys when the helper is turned Off.** Recommended: keep them until Forget key, so turning the helper off and on
    again does not ask for the key again. Off sends nothing either way.
13. **A start during an AI request.** Moot in rc.11: the only op lists models, loads nothing and takes no guard. With
    the first job, an ask holds the gate's guard (taken before `admit`), so a start waits for it, at most 20 s.
    Recommended then: accept, since AI requests run only while voxxa is off and from Set-up. The other choice (no
    guard) lets Ollama load a model during the first seconds of a service.
14. **"What are you running?" folded into step 1.** The 15:21 message does not list this step. It had one live choice,
    wrote nothing, was not in the resume list, and reused Simple mode's switch labels ("Songs", "Songs + Scripture",
    `simple.js:22-24`) where, on that switch, Songs opens the check and starts a session: the same label with a
    different effect, and one more click on every first run. Recommended: fold it into step 1's second line (about −15
    lines). If the founder keeps the step, Songs is pre-selected so Next works without a pick, and the line says it
    starts nothing.
15. **FD-40's "first menu".** Settled by the approved T-07 (Grok Build, G-0023): the main interface (`#app`) opens at
    every launch, `#simple` never shows, and Set-up's entry is `#app`'s header link "Set-up". No new button. T-07,
    T-35 and T-36 ship in the same rc (T-07 § 4), so a wizard in rc.11 brings T-07 and T-35 into rc.11 too.
16. **The caps of the two new rows.** **Founder, 2026-12-07 18:09 UTC: "increase to whatever you need".** Set at setup
    GUI 680 and setup Rust 170 (the estimates plus about 25 % room, § 6), not FA-54's × 3.
17. **Set-up while voxxa follows.** Recommended: the one "I'm following right now" screen, no steps (§ 4). The other
    choice, read-only steps, puts a second state on every step and needs the key guard to pass every key but Esc
    through on every step while running.
18. **A live level meter on step 3.** Recommended: none in rc.11; step 6's Sound row is the proof (§ 3.5). If the
    founder wants one, a later ticket with its own budget line (it needs its own audio source, since `mic-level` runs
    only while listening).
19. **The moving background.** Recommended: the pause button (WCAG 2.2.2, § 7 Motion), saved per profile. The other
    choice: no button, and the drift runs for at most 5 s on open and on each step change, then stops.
20. **Review notes this spec disagrees with.** The step 7 finding says a quiet room makes the Sound row red ("I can't
    hear the mic", `logic.js:47`); it does not: `check.rs:141-142` gives red only without a named device or a sample,
    and a quiet input is amber (code 1, below −26 dBFS). The rest of that finding holds and its fix is applied.

## Booth checklist lines (Phase B, for the founder)

1. Install rc.11 over rc.10 on the booth: open Windows Credential Manager, Generic Credentials. There are entries for
   voxxa's FreeShow password and Planning Center pair. In voxxa, Call for help's review screen shows no password and no
   secret anywhere. FreeShow reconnects at launch.
2. Press Set-up in the main interface's header: six steps (five before PR-C); the background lines drift, and the pause button stops
   them; the bar fills at each Yes or Next, and step 6 opens with the last part still empty.
3. Step 2 shows FreeShow, step 3 the desk's input by name. Press Change, pick another input, Use, then Yes: step 6's
   Sound row checks the new input.
4. Step 4: Import from Planning Center loads this Sunday's songs without asking for the app id or the secret. In
   Settings, Forget, then back in Set-up: step 4 says Planning Center isn't paired.
5. Step 5: Hosted, paste a wrong key, Test connection: "The provider refused the key." and the key stays in the field.
   Paste the right key: "Connected." The key field is empty afterwards. Switch to Off.
6. Change the FreeShow API password in FreeShow and in voxxa's Settings, and the Planning Center secret, once.
7. With Set-up open on step 1 for 60 s, read WebView2's CPU in Task Manager: motion on, then with the pause pressed,
   then with Windows' "Show animations" off. Press Start Listening, then press Set-up: only the "I'm listening right
   now" screen shows, and F20 still stops following.
8. Step 6, midweek with no songs loaded and music playing: Ready, then "Set-up complete." Press Launch voxxa: the main
   interface shows, voxxa is not listening, and Set-up does not open by itself at the next launch.

## Records

Drift entries in PR-B and PR-C: 03 S-06 (the wizard and § 7, replacing the check-page variant), 06 T-36 (spec pointer,
budget, done line), 04 F-01 and F-13, 05 (two new commands, the `pco_*` signatures), ADR-032 Decision 8 (the FreeShow
password moves to the credential store, bound to its host), ADR-018 § 4 (redaction stays as a second line of defence),
ADR-040 (the first-job rules of § 3.3). The emblem: `public/voxxa-logo.png` is 128 × 128 px (read from the PNG header),
so Set-up ships `src-tauri/icons/128x128@2x.png` (256 × 256) as `public/voxxa-emblem.png`; `docs/brand/voxxa-logo.png`
is not the emblem and is not used. Unverified here: the Ollama, OpenAI and xAI endpoints (public docs, not called);
Ollama's cloud-model tags and its remote-host fields; the `keyring` crate's target names, its featureless default, its
Windows persistence and its Linux behaviour; every line count (tokei not run), including the review's 204 for
`firstrun.js` and its 903 / 904 for "everything else" on main.
