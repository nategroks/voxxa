# Review transaction — V19b slice 1, tokens v2, reduced motion, the circle logo and icons (2026-12-02)

The single review transaction for V19b slice 1 (FA-80, 2026-12-02): the build lane's branch `v19b/build` (draft PR #213, HEAD
`1fff554`, three commits cf1223d → 16906b1 → 1fff554, off main `052fe20`) reviewed once with three lenses and the gates, fixed on
the same branch, then handed back. Spec: `specs/2026-11-30-interface-overhaul.md` § 3.3 items 1–7; ADR-037; founder rules FA-81 (the
ring teal `#09c2c7`), FA-82 (dark only), FA-83, FA-85 (the still constant tier must look tasteful and designed), FA-102 (a hold reads
plainly, amber; red only for stop and problems); ADR-011. **Verdict: merge when CI is green** (§ 7). Safety: no microphone, no audio
device, no installed app, no request to FreeShow, the Presenter, the ATEM or any LAN device; the private folders and every media
file untouched; the GUI driven only as the built `dist/` against `tests/gui/mock-tauri.js` in headless Edge on a loopback port the
test opened; cargo in `C:\dev\v13a-pony-target`, `-j 2`, one command at a time. No lyric, slide text or heard word in any
screenshot or in this file: the screenshots carry the mock's placeholder title and state words only, and the stage's slide text is
empty in every shot.

Commits added by this review (`git log 1fff554..HEAD`): **9c08657** (12 px between the name and the status pill), **f4ce091** (the
Listen button's hover no longer paints the listening look), **90f0881** (the Advanced badge reads a hold in amber), **ed46d80** (the
lane's records: citations corrected, § 9 rows V19B1-06 … 09), **ff64a84** (the stage e2e waits for `stage.js` before its first
event: the lane's head was red on windows-latest), then the records commit (this file, status, handoff).

## 1. Lens 1: design (no-vibe-tells Law Pass, Quick Scan, Motion Pass) on the shipped GUI, then ponytail-review (level full)

What this change does: the three stylesheets move to tokens v2 (hex shipped, each with its OKLCH source), the accent becomes the
circle logo's ring teal with dark text, red is kept for stop and problems, secondary text is a colour instead of opacity, every
animation but the toast and the edit hint goes, one reduced-motion rule covers the rest, a 2 px teal focus ring replaces the
browser's, and the circle mark with the name "voxxa" in type replaces the old indigo lockup and every app icon. Load assumed: one
operator and one GUI on the booth PC; nothing here is load-sensitive.

Screens judged at 420 × 600 and at 200 % (210 × 300 CSS px at scale 2), every state: Simple mode grey (ready), amber (listening),
green (following), red (mic lost); Advanced Slides, Models and Settings while listening, singing, holding, in a blank hold, and
after Stop; Call for help; the first run; the stage singing, in a pause, in a blank hold (also at its own 520 × 480 and at 200 % of
it). Shots regenerated from this branch by `tests/gui/e2e.mjs` and a review probe (scratch, not committed).

**FA-85, the still constant tier.** Simple mode and the stage read designed: one accent fill per view (the selected mode), solid
status chips with dark text, a 24 px light beside a 15 px sentence, alpha borders on graded surfaces, nothing moving. The one
tell that read unfinished was the Advanced header, where the name touched the status pill (#1, fixed). The chips that wrap at 200 %
(#5) are the next weakest point; Simple mode's empty middle at 420 × 600 is the Run card's place (V14), not a defect of this slice.

**Law Pass, built screens.** S-01: one primary action (the switch), the only accent fill; the groups survive a blur; nothing to recall.
S-04: Listen is the largest control; after #2 its hover no longer looks like the listening state. S-08: chip and pill read at 14 px
bold with dark text at 1×; they wrap at 200 % (#5). **Motion Pass:** exactly the reduced-motion rule (`main.css:28`) and the three
kept items (`:554`, `:847`, `:851`) remain; 0 `transition` or `animation` in `simple.css` and `stage.css`; no JS animation
(`.animate`, `requestAnimationFrame`, inline transitions: 0 hits in `src/`); under emulated reduce nothing on the main page or the
stage moves (e2e). **The ring:** every Tab stop of Simple mode and the three Advanced tabs at 420 px (39 stops) shows `2px solid
rgb(9, 194, 199)` at 2 px offset, none clipped by an overflow ancestor. **The mark** at 20 and 28 px reads as the teal ring disc; the
contour lines inside become texture, not a smudge. **Quick Scan** (scope `index.html stage.html src/`): the lane's § 6 numbers
reproduce exactly (purple 0, small-text 41, raw-errors 5, hardcoded 1 on the token line, focus-killed 1 the fallback, transition-all
0, slow or linear 0, reduced-motion 1, 100vh 2, gradient 1 the meter, opaque borders 0, console.log 0).

Ponytail-review findings (`file:line` at `1fff554` unless marked; severity: high breaks something real, medium bites a user or a
later lane, low is worth a ticket):

| # | Finding | Severity | Verdict |
|---|---|---|---|
| 1 | **The name touched the status pill.** The slice removed `.logo img { margin-right: 10px }` with the old lockup (main `main.css`, the `.logo img` rule); `.s-back`'s `margin-left: auto` takes all the free space, so "voxxa" and the pill sat 0 px apart at 420 px and at 200 % on every Advanced screen (`main.css:55`). Case: the header reads "voxxa[Ready]". | medium | **fixed** (9c08657): `margin-right: 12px` on the `.logo` line (0 lines); e2e row measures the gap: 0 px without the fix, 12 px with it |
| 2 | **Hovering Listen painted the listening look.** `.listen-btn:hover` filled the idle button with `--accent-hover` and dark text (`main.css:227`), 1.252:1 from the listening fill `--accent` (`:228`); a click then changed only the label. Main kept the two apart (hover indigo glow, active red). Case: pointer over "Start Listening" shows a filled teal button; after the click it is still filled teal. | medium | **fixed** (f4ce091): hover lifts to `--surface-2` (the secondary buttons' hover), accent text and border kept; the listening state keeps the accent fill (0 lines). `tokens.test.mjs` pins it (fails without the fix) |
| 3 | **A hold read in the "selected" teal in Advanced.** The badge kept the class `listening` for every machine state (`main.js:719-722`), so "Holding" and "Blank (no match) · BLANK" (`:859-871`) showed on `--accent` while the stage showed the same words amber (`stage.css:48`). FA-102 and the brief: hold amber, plainly. | medium | **fixed** (90f0881): a `hold` class for `inter_verse_silence` and `blank_hold` (`main.js:871` after the fix), `.status-badge.hold` on `--warn` with `--on-status` (`main.css:67`); a start or a stop resets the class in one line (`main.js:720`), so a stop during a hold shows Ready on ok. +1 GUI line. e2e: 4 rows; the two hold rows fail without the fix |
| 4 | **Records cited lines that point at other code** (lens 3). See § 3. | medium | **fixed** (ed46d80) |
| 5 | **The chips wrap at 200 %.** The stage's state chip (`stage.css:36-45`) takes two lines at 200 % of the stage window (260 CSS px: 27 → 46 px tall); the Advanced badge's "Blank (no match) · BLANK" (`main.css:57-64`) takes four at 210 CSS px. The same words wrapped on main. `white-space: nowrap` alone would clip the header instead, so it waits for the header wrap (T-03) and the settled words. | low | ticket **V19B1-06** (V19b 4, 5) |
| 6 | **At 200 % a 6-second error toast covers Simple mode's light and sentence** (`main.css:823-858`; shot `v19b-200pct-06`). Pre-existing: main's error toast was a 12 % translucent tint, so the status showed through; now it is opaque `--surface-3`. | low | ticket **V19B1-09** (V19b 3, with T-03) |
| 10 | **CI was red on the lane's head: the stage e2e raced `stage.js`.** CI run 46991793178 on `1fff554`: windows-latest failed one row, "stage: titles only on the page" (308 passed, 1 failed); macOS and Ubuntu passed. The test waited for the stage markup and the mock only (`tests/gui/e2e.mjs:786` at `1fff554`), but `stage.js` is a module script and can run later, so the first `slide-advanced` event went out before its listener existed; the chip events sent later all landed (every chip row passed in that run). | medium | **fixed** (ff64a84): the wait also needs `stage.js`'s `get_status` call, which the mock records after the first `listen()`; the check prints the texts it compares. Reproduced off CI with the stage module served 400 ms late: the old wait lost the first event 6 of 6 times, the new one 0 of 6 |
| 7 | Note. `--danger` as text on `--surface-3` is 4.064 (< 4.5); no red text sits on an overlay card (the error toast keeps `--text` with a red border; checked `firstrun.js`, `help.js`, `index.html`). The test pins the number and says so (`tokens.test.mjs:71-75`). | note | no change |
| 8 | Note (lean). Five tokens have no user yet: `--on-danger`, `--dur-slow`, `--fs-small`, `--fs-body`, `--fs-status` (`main.css:17`, `:22`, `:24`). They are the spec's contract that V14 and slices 3–5 build on, on shared lines (0 extra lines); nothing to delete. | note | no change |
| 9 | Note. At 200 % the Advanced header's right link ends 45 px past the window (`.s-back`). Main's lockup was wider (112 px plus 10 against 81 plus 12 now), so main overflowed by about 74 px (inferred from the widths). T-03 (V19b 4) owns the header wrap. | note | no change |

Lean: none possible beyond the notes. Verdict after the fixes: Ship.

## 2. Lens 2: regression

| Check | Result |
|---|---|
| No selector lost a visual state it had on main (hover, active, disabled, focus, error) | one loss found and fixed: Listen's active state had become indistinguishable from its hover (§ 1 #2). The removed `.setting-group select:focus` border is replaced by the global ring (every field, not only that group). Disabled opacity kept on `.primary-btn`, `.secondary-btn`, the switch. Error states keep `--danger` (the five rules the unit test pins) |
| No raw colour outside `:root` (hex and named colours in the three stylesheets) | one: the toast's `box-shadow` black `rgba(0, 0, 0, 0.4)` (`main.css:843`), unchanged from main. Ticket **V19B1-08** (a shadow token with the overlay cards' shadow, V19b 3) |
| The toast's exit fits main.js's removal | `toast-out` 200 ms `--dur-base` (`main.css:851`) inside the 300 ms `setTimeout` (`main.js:1373`); under reduce 0 s |
| The stage's own `:root` carries everything `stage.css` uses | 8 tokens used, 8 defined (`stage.css:5-14`); `stage.html` loads only `stage.css` |
| Simple mode's switch and lights at 200 % | both read (shots `v19b-200pct-01` … `-03`, `-06`); the light 24 px, the selected mode teal with dark text |
| Icons decode with alpha; the `.ico` is 32-bit; `tauri.conf.json` and the tray's `iconAsTemplate` unchanged | every PNG colour type 6 (RGBA): 32, 128, 256, 512 px, the tray 32 px, the in-app mark 128 px; `icon.ico` 6 entries (16, 24, 32, 48, 64, 256), each 32-bit; `icon.icns` magic `icns`; `git diff` of `tauri.conf.json` and `src-tauri/src` empty; `iconAsTemplate: true` (`tauri.conf.json:17`) |
| The macOS tray under `iconAsTemplate` | **low, ticket V19B1-07**: macOS draws a template icon from its alpha only; main's tray was a transparent waveform (a waveform silhouette), the new `tray.png` is an opaque disc (a plain dot). Inferred from the alpha channel; not seen on a Mac. Windows (the booth) shows the coloured mark |
| The token test is pinned to the shipped root and would fail if a token moved | yes for every colour pair (exact ratios), the accent, status, stage, radius, type and motion values; `--border`'s alpha is matched by pattern in the unit test and exactly by the e2e's overhaul-mock comparison (CI runs both, `ci.yml:80`, `:88`) |
| The `run_mock.test.mjs` re-pin | justified: the V10 run mock keeps V10's look by design and its numbers are the comparator record's; the shipped root is pinned by `tokens.test.mjs` and compared to the overhaul mock (the look V14 lifts) in the e2e. Not a test bent to pass |
| No lyric or heard word in any screenshot, fixture or record | none: the shots carry the mock's placeholder title, file names and state words; the stage's slide text is empty; the lane scan finds 0 hits on 699 added lines |

## 3. Lens 3: budget and records

| Check | Result |
|---|---|
| GUI and Simple rows (tokei 15.0.0, `python -I scripts/loc_budget.py`) | main `052fe20` counted from an exported tree: GUI **2,869**, Simple **450**; the lane **2,809**, **450**; after the review **2,810 / 3,000** (+1, § 1 #3), **450 / 600**; net against main −59 and 0; exit 0 |
| Every Rust row unchanged | no file under `src-tauri/src` changed (empty `git diff`); the rows print as before |
| T-01, T-02, T-05, T-06, T-11, T-13, T-14 closed with proof in `reviews/2026-11-30-v19a-tickets.md` | closed, each with a passing test; T-05's proof now includes the amber hold badge (§ 1 #3); T-11's adds the review's 39-stop ring walk |
| The record, `status.md`, `handoff.md`, the decisions files say what the branch does | yes in substance; **medium, fixed (ed46d80):** the lane record's § 1, § 7 and § 9 and the closing table cited lines that pointed at other code, e.g. the listening badge `main.css:60` (now `:66`), the active Listen `:214` (`:229`), the fields `:287 :355 :470 :605` (`:300 :359 :472 :609`), the stage chips `stage.css:51-53` (`:47-49`), the pill `:57-64` (`:52-60`), the radii `main.css:20` (`:21`), the meter `:669` (`:670`), the stage type `:38 :58 :114 :152` (`:37 :53 :96 :143`). Every citation now names the line on the branch after the fixes; the original ticket rows keep main's lines from the V19a audit. **Low, fixed:** the handoff said "the four drafted tickets"; § 9 had five, now nine |
| The § 9 rows are real deferrals with reasons | yes: V19B1-01 … 05 (the lane's) each name a defect, a fix and an owner; V19B1-06 … 09 added by this review |

## 4. Contrast (WCAG 2.2, computed from the shipped `:root` values, four significant figures)

| Foreground (role) | on `--bg` | on `--surface` | on `--surface-2` | on `--surface-3` | Need | Result |
|---|---|---|---|---|---|---|
| `--text` body | 16.46 | 15.52 | 14.42 | 12.88 | 4.5 | pass |
| `--text-dim` secondary | 8.565 | 8.077 | 7.502 | 6.701 | 4.5 | pass |
| `--accent` as text and as the ring | 8.893 | 8.386 | 7.790 | 6.957 | 4.5 (3 for the ring) | pass |
| `--ok` as text (In use, Connected) | 8.579 | 8.090 | 7.515 | 6.712 | 4.5 | pass |
| `--danger` as text (12 px errors) | 5.195 | 4.899 | 4.550 | 4.064 | 4.5 | pass where it sits (bg, surface, surface-2); none on surface-3 (§ 1 #7) |
| `--warn` light | 9.102 | 8.584 | 7.973 | 7.121 | 3 | pass |
| `--idle` light | 4.044 | 3.813 | 3.542 | 3.164 | 3 | pass |
| `--border-strong` field edge (alpha over the surface) | 3.790 | 3.826 | 3.794 | 3.674 | 3 | pass |
| `--border` separation (decorative) | 1.348 | 1.398 | 1.434 | 1.458 | none | as specified |

| Text on a fill | Ratio | Need | Result |
|---|---|---|---|
| `--on-accent` on `--accent` (selected tab and mode, buttons, the listening badge) | 8.893 | 4.5 | pass |
| `--on-accent` on `--accent-hover` (file button hover) | 7.101 | 4.5 | pass |
| `--on-status` on `--ok` (Ready badge) | 8.579 | 4.5 | pass |
| `--on-status` on `--warn` (the hold badge, § 1 #3) | 9.102 | 4.5 | pass |
| `--on-danger` on `--danger` (20 px bold only; no chip ships it yet) | 3.763 | 3 | pass |
| stage `--stage-text` on `--stage-bg` / on `--stage-surface` | 18.63 / 16.91 | 4.5 | pass |
| stage `--stage-dim` on `--stage-bg` / on `--stage-surface` | 8.896 / 8.077 | 4.5 | pass |
| stage chips: `--stage-on` on ok (SINGING) / warn (HOLDING, BLANK — NO MATCH) / accent (LISTENING) | 8.911 / 9.454 / 9.236 | 4.5 | pass |
| stage BLANK pill, `--stage-bg` on `--stage-text` | 18.63 | 4.5 | pass |

## 5. Gates (final tree, Windows 11, the booth PC)

| Gate | Result |
|---|---|
| `npm run build` | green (vite 6) |
| `npm run test:gui` | **35 passed, 0 failed** (lane 35; one assertion added inside an existing case) |
| `node tests/gui/e2e.mjs` (headless Edge, 420 × 600 and 210 × 300 at scale 2) | **314 passed, 0 failed** (lane 309, re-run by this review at `1fff554`: 309; +5 rows: the pill gap, the two holds, back to the accent, a stop during a hold); **0 CSP violations** on every page, the planted inline style still refused and counted |
| `python -I scripts/loc_budget.py` | exit 0; GUI 2,810 / 3,000, Simple 450 / 600, every other row unchanged |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo clippy --all-targets --features cli -- -D warnings` | exit 0 |
| `cargo test --features cli` | **334 passed, 0 failed, 1 ignored** (34 suites, 835 s; main and the lane 334); no Rust line changed |
| Replay / golden tests (`replay_determinism`, `replay_no_sockets`, `eval_numbers_only`) | green inside that run, unchanged |
| Media guard (`tests/media_guard.rs`) | **5 passed**, inside that run |
| Lane scan (`lane-scan-regex.txt` from the file, every added line) | **9c08657** 0 hits / 4 added lines; **f4ce091** 0 / 2; **90f0881** 0 / 13; **ed46d80** 0 / 20; **ff64a84** 0 / 5; the records commit 0; the whole branch `origin/main...HEAD` 0 |
| CI on PR #213 | the lane's head `1fff554`: windows-latest red at the stage row (§ 1 #10); macOS, Ubuntu, cargo deny, line budgets and the media guard green. The push runs every job on the final head; the orchestrator merges only when all are green |

## 6. The founder's look checklist for the booth (after rc.5 installs)

Booth PC, a weekday, no service; voxxa as installed by rc.5; FreeShow or Presenter as set up. Yes / no only.

| # | State, by name | What to look at |
|---|---|---|
| L1 | **Simple mode, Off** (start-up) | The circle mark with "voxxa" beside it, top left; the selected "Off" is teal with dark text; a grey light and one sentence; nothing moves |
| L2 | **Listening** (choose Songs, no song yet) | "Songs" teal; the light amber; no red anywhere |
| L3 | **Following** (a song going) | the light green with "Following …"; nothing pulses or blinks |
| L4 | **Hold** (a pause between verses, then talking over a blank) | the stage chip amber, "HOLDING", then "BLANK — NO MATCH" with a still white BLANK pill; in Advanced the badge amber with dark text in both; Simple mode's light amber in the blank hold |
| L5 | **Stop** (choose Off) | the light grey; in Advanced the badge "Ready" in green |
| L6 | **Problem** (unplug the audio input for a moment, then plug it back) | the light red with "Can't hear the mic …" and "What to do"; the only red on screen; the error toast has a red edge, not a red fill |
| L7 | **Advanced** | a 12 px gap between "voxxa" and the badge; the Listen button an outlined teal pill; the mouse over it only lifts it slightly; clicked, it fills teal and says "Stop" |
| L8 | **Keyboard** (press Tab through Simple mode) | every stop shows a teal ring 2 px outside the control |
| L9 | **Reduce motion** (Windows Settings → Accessibility → Visual effects → Animation effects off) | a toast appears in place instead of sliding up; nothing else changed |
| L10 | **The stage window** in each state | chips solid with dark text; no blinking; the slide text white on near-black |
| L11 | **The icons** | the taskbar, the tray and the installer show the circle mark, not the old red waveform |

## 7. Verdict and tickets

**Verdict: merge when CI is green.** No high finding; the five medium findings are fixed on the branch, each with a test that fails
without its fix (the records fix by inspection, the CI race by a reproduction off CI); five low findings: one fixed, four ticketed as § 9 rows V19B1-06 … 09 of `reviews/2026-12-02-v19b-slice1.md`.

Deviation from the brief: the review's commits carry `Co-Authored-By: Claude Opus 5.5` (the model that ran this review) where
common-rules names Fable 5.1; identity and session trailer as given.

Not checked: the real Tauri webview (headless Edge against the mock; WebView2 is the same engine family), macOS and Linux webviews,
the macOS menu bar (no Mac; V19B1-07 is inferred), the icons in a built installer (`npx tauri build` not run), a screen reader pass.

Merge: the orchestrator, after CI is green on the final head (`gh pr ready 213`, `gh pr merge 213 --merge`); this review does not
merge.
