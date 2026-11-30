# V19a — interface audit with `no-vibe-tells` (2026-11-30)

Lane record of the V19a build lane (`v19a/build` off main 3ef43e6, brought to 9ef2401 before the commits: V13a merged, no GUI file changed between them). **Process (FA-80):** this wave runs one 10x build
lane and one review transaction, not two lanes and a comparator; where the prompt says "the comparator rules", the
review transaction rules (§ 10). Skill: `anthropic-skills:no-vibe-tells` (681 lines; sections K Motion and L Craft
present; Phase 3 Quick Scan and Phase 4 Ship Audit run), with the prompt's overrides 1–10; `writing-skills:plain-language`
for the sentence table. Spec: `specs/2026-11-30-interface-overhaul.md`. Tickets: `reviews/2026-11-30-v19a-tickets.md`.
Every number is (measured) by this lane on 2026-11-30 unless marked (cited), (inferred) or (opinion). No shipped GUI
file changed: `git diff --stat origin/main -- index.html stage.html src/` is empty.

## 0. Verdict per screen

| Screen | Verdict | Why, in one line (findings in § 6) |
|---|---|---|
| S-01 Simple mode | **Ship with fixes** | works and is calm; selected mode fails AA (4.467), links 16 px tall, red Call for help, no resize (B-01, B-03, B-04, B-05) |
| S-02 First run | **Ship with fixes** | every state designed; at 200 % Next, Skip and the 20-second test are out of reach; 13.33 px UA-font buttons (B-03, C-02) |
| S-03 Call for help | **Ship with fixes** | review-before-write holds; raw error text in two sentences; Cancel out of reach at 200 % (B-09, B-03) |
| S-04 Advanced · Slides | **Ship with fixes** | the current-slide card collapses to its label at 420 × 600; two infinite pulses; red means Listening (B-07, B-02, B-05) |
| S-05 Advanced · Models | **Ship with fixes** | 12 px download buttons, `transition: all` (B-04, § 7) |
| S-06 Advanced · Settings | **Ship with fixes** | helper text 3.12:1 by opacity; 16 px sliders and checkboxes; "Failed: <err>" (B-06, B-04, B-09) |
| S-07 Updater card | **Ship with fixes** | all eight states designed (Q10); helper text 3.12:1; 34 px buttons (B-06, B-04) |
| S-08 Stage window | **Ship with fixes** | "Holding" collides with HOLD; BLANK blinks for the whole blank; NEXT 3.84:1; the heard-words line (V14 1f) (B-12, B-02, B-06) |
| S-09 Tray (code reading only) | **Ship with fixes** | "Start / Stop listening" is a second Off with no confirm (B-08) |
| S-10 Run card, S-11 Health page (mock) | not shipped; the overhaul mock passes every check this audit applies (§ 5) | |

**Cat-A: 0** (measured on the mocked GUI; the real app was not run, § 12). Cat-B: 12. Cat-C: 11. Every finding has a
ticket or "accepted, reason".

## 1. Method

- Mocked GUI only: `npm run build`, then the e2e harness (`tests/gui/e2e.mjs`: built `dist/` with
  `tests/gui/mock-tauri.js`, the app's CSP from `tauri.conf.json`, headless Edge over CDP). Windows 11, Node 24.22.1,
  npm 11.19.1, Edge headless.
- The audit walk is a scratch copy of the e2e (never committed) that adds, after each of its screenshots, an in-page
  metric pass (every visible text's size and composited contrast, every control's box, horizontal overflow), a Tab
  probe on two views and four stage states. Run twice: 420 × 600 CSS px, and "200 % text" as 210 × 300 CSS px at
  device scale 2 (WCAG 1.4.4 by zoom; same 420 × 600 px images). At 200 % a click on an unreachable control is recorded
  and forced so the walk can go on.
- The guarded scratch build: **not tested: no build slot this run** (another lane holds the one cargo slot); every
  real-app row in § 5 says so.
- Colour math: WCAG 2.2 relative luminance; OKLab/OKLCH (Ottosson); colour-vision simulation Machado 2009 at severity
  1.0 in linear sRGB. The same functions are in `tests/gui/overhaul_tokens.test.mjs`.

## 2. The five claims from the prompt (grep counts on `main` 3ef43e6): confirmed, with corrections

| Claim | Result |
|---|---|
| `--accent: #6366f1` with `--accent-glow` (`main.css:8-9`), the stock indigo of the `purple` scan | **Confirmed**, and wider: 7 indigo values in 2 files: `main.css:8`, `:9`, `:118` (`#818cf8` hover), `:145`, `:885`; `stage.css:10` (`--stage-accent #818cf8`), `:61`. The logo is a red waveform (`public/voxxa-logo.png` as drawn in Simple mode); red is also STOP, the red rows, Listening and Call for help (B-05). |
| No `prefers-reduced-motion` in the three stylesheets; 14 transition or animation lines in `main.css`, 2 in `stage.css` | **Confirmed**: 0 hits; `main.css` 14 (`:60 :81 :116 :185 :228 :239 :255 :293 :580 :697 :706 :842 :876 :888`), `stage.css` 2 (`:73 :156`); plus 5 `@keyframes` (`main.css:349 :353 :890 :894`, `stage.css:75`). `simple.css` has none. |
| Dark only (no `prefers-color-scheme`) | **Confirmed**: 0 hits; no `color-scheme` meta either. |
| `user-select: none` on `body` | **Confirmed** (`main.css:22-23`) and on the stage body (`stage.css:26`). |
| `height: 100vh` on `#app` | **Confirmed** (`main.css:29`), and on `#simple` (`simple.css:6`). Justified (§ 4): a desktop webview has no browser bars. |
| raw hex tokens with an opaque `--border`; one `--radius` token | **Confirmed**: `--border #2a2a3a` (`main.css:5`) on 29 rules, 1.222–1.402:1 against the surfaces; one `--radius` (`main.css:12`) beside 13 literal radii (2, 3, 4, 6, 8, 9, 10, 12, 14, 20, 30 px, 50 %, 999 px). |

## 3. Screenshots by state (PNG; not committed: `tests/gui/` keeps no screenshots, so they stay in the lane's scratch folder)

screenshots: C:\dev\v19a-screenshots (local only). The review transaction copied the four sets there (`shots-420` 46,
`shots-200` 46, `shots-e2e-base` 66, `shots-e2e-final` 101 PNG) and opened 12 of them, at least one from each set:
placeholder words and public-domain hymn titles only, no lyric, slide text or heard word.

Every screenshot was checked for words: the mock's slide lines are placeholder words ("alpha bravo …"), the titles are
public-domain hymn titles or "Alpha/Bravo/Charlie Hymn"; no lyric, slide text or heard word (ADR-011).

| Set | Count, pixel size | Names (state) |
|---|---|---|
| `shots-420` (shipped GUI, 420 px) | 46, 420 × 600 | `01-first-run-device` … `10-first-run-test-pass` (S-02, 10 states); `02`, `03`, `11`–`17`, `26`, `28`–`30` (S-01: no songs, refused, off, listening, following, talking, presenter error, mic lost, model missing, reload mid-song, three WorshipTools asks); `18`–`21` (S-03: review, words unchecked, saved, no words); `22`, `25`, `31` (S-04: slides, loader, asks as info); `23` (S-05); `24`, `32` (S-06); `33`–`39` (S-07: idle, checking, up to date, refused while listening, error, available, confirm); `40`–`44` (S-08: under CSP, following, between verses, blank, heard line); `11-…-focus3`, `22-…-focus3` (Tab focus) |
| `shots-200` (shipped GUI, 200 %) | 46, 420 × 600 (210 CSS px at scale 2) | the same 44 states and two focus shots |
| `shots-e2e-final` (the committed e2e, overhaul mock) | 35, 1120 × 900 | `overhaul-01-following` … `overhaul-26-strip-driving` (the 26 V10 states on tokens v2); `overhaul-accent-{a,b,c}-01-following` and `-22-health-ready` (FA-81); `overhaul-200pct-01`, `-15`, `-22` (560 CSS px at scale 2) |

## 4. Quick Scan (Phase 3; scope `index.html stage.html src/`)

| Scan | Hits | Fixed by (V19b slice) or justified |
|---|---|---|
| purple | 4 (`main.css:8 :9 :145 :885`) +3 lighter indigo (§ 2) | slice 1 (tokens v2, FA-81) |
| emoji | 0 | — (the chip symbols are approved signals, override 3) |
| placeholder | 0 | — (the field hint "e.g. Amazing Grace", `index.html:57`, is a public-domain title as an example) |
| small-text | 47 (44 in `main.css`/`stage.css`, 3 in `simple.css`) | slice 3 (Simple, first run: 3) and slice 4 (Advanced: 41); stage labels slice 1 |
| spinners | 0 | — |
| raw-errors | 5 (`help.js:81`, `firstrun.js:126`, `main.js:312`; `:1333` and `:1627` are comments) + 4 the regex misses (string concatenation): `main.js:1316`, `:1505` ("Failed: " + err), `firstrun.js:136` ("Couldn't connect: " + err), `:162` ("That didn't work: " + err) | sentence rows S4–S6 and S9 (§ 7), founder cells |
| prefs-wipe | 0 | — |
| hardcoded-colors | 1 (`simple.css:9` `#fff`) + `white` ×5 in `main.css` | slice 1 (`--on-accent`) |
| focus killed | 1 (`main.css:317`, replaced by a border colour at `:320`) | slice 1 (the ring) |
| div buttons | 0 | — |
| transition: all / layout properties | 10 (`main.css:81 :116 :185 :228 :255 :293 :697 :706 :842`; `stage.css:156`) | slice 1 (removed, spec § 7) |
| slow or linear | 6 (`stage.css:73`; `main.css:60 :239 :697 :876 :888`) | slice 1: infinite pulses and blink removed; toasts tokenised |
| scale(0) | 0 | — |
| reduced-motion | **0** | slice 1 (B-02) |
| 100vh | 2 (`main.css:29`, `simple.css:6`) | **justified**: a desktop webview has no sliding browser bars; `dvh` is a phone item (override 7) |
| gradients | 1 (`main.css:696`, the mic meter green → accent → red) | slice 1: the meter carries meaning; it keeps two stops (ok → warn) in sRGB, never behind text (C-08) |
| opaque borders | 33 (`var(--border)` on 29 `main.css` rules and 4 in `simple.css`) | slice 1 (alpha `--border`, `--border-strong` on fields) |
| debug leftovers | 0 | — |

## 5. Ship Audit (Phase 4), shipped GUI on the mock; the overhaul mock where it answers the row

| # | Row | Result and evidence |
|---|---|---|
| 1 | Fresh account | **Pass**: first run on a fresh profile; row 2 "Off. Load this week's songs in Advanced first."; the loader (e2e states 01–07) |
| 2 | Slow 3G | **N/A**: no network data on any screen (local app); downloads and Hymnary are tech-lead actions with toasts |
| 3 | Triple-tap | **Pass** for the mode switch (one toggle at a time: two clicks start once, e2e) and the help Save (a second Save writes nothing, ADR-018 § 3); other buttons not tested |
| 4 | Keyboard covers input | **N/A**: desktop window (override 7) |
| 5 | 200 % text | **Fail** (B-03): 8 controls unreachable, horizontal overflow on 21 of 44 states |
| 6 | Light/dark contrast | **Fail**: dark only (C-04); 21 distinct elements under AA in dark (B-01, B-06); the overhaul mock passes every pair (token test) |
| 7 | Offline mid-action | **Partial**: presenter refusal (row 5) and mic lost (row 1) tested; the first run's failed model download shows "That didn't work: <err>" (`firstrun.js:162`, row S9) |
| 8 | Prefs survive an update | **Pass by code reading**: no `clear()`; eight plain keys (spec § 9); not run against a real update |
| 9 | Focus within 100 ms, keyboard reach | **Partial**: Tab order Simple = Off → Songs → Call for help → Advanced (measured); Advanced = Set-up guide → Simple mode → tabs → Export → chips; the ring is the UA's `outline: auto 1px` (no designed ring, B-11); the mock passes with a 2 px token ring |
| 10 | Targets ≥ 44 | **Fail** (B-04): 18 distinct controls under 24 px, 26 under 44 px at 420; the mock: 0 under 44 in all 26 states (e2e) |
| 11 | Screen reader | **Not tested** (no screen reader run); the status is `role="status" aria-live="polite"` and written only on change (`simple.js:23`, `:51`); B-10 names |
| 12 | Back / refresh | **Partial**: a reload mid-song restores "Following the song." (e2e 26); the first run has no Back (C-09); deep links N/A |
| 13 | Quick Scan | every hit fixed by a slice or justified (§ 4) |
| 14 | Squint test | **Fail** (opinion): indigo, a glow, pill badges and a red logo read as a starter kit beside a teal brand mark; Simple mode's layout itself passes (one switch, one light, one sentence) |
| 15 | Must stories | US-UI-01 partial (the light has no symbol); 02 the mock passes; 03, 04, 05 fail today, pass on the mock |
| 16 | Doc Pack vs build | the gap map (spec § 0); no drift found in the states, the gaps are listed in spec § 4 |
| 17 | Law Pass | spec § 6 |
| 18 | Time the top tasks | **Pass**: the switch shows the asked mode at once (`pending`), the light within one 1 s poll (ADR-017; e2e); network N/A |
| 19 | Messy input | **Not tested** (Settings host and port fields only) |
| 20 | Quit mid-flow | **Partial**: first run done or skipped is remembered (e2e); a first run quit at step 3 restarts at step 1 (C-09) |
| 21 | Cold user | **Not run**: the one-volunteer session waits on the founder (V10 § 5.2, FA-07 b) |
| 22 | Dark patterns | **Pass**, one accepted item: the help words checkbox is on by default (ADR-018 § 3, the founder's Q9 decision; the review screen shows the words first) — accepted, reason: founder decision, review before write |
| 23 | Motion Pass | **Fail**: 12 of 15 motions have no job or animate layout (spec § 7) |
| 24 | Frequent action × 20 | **Pass** in Simple mode (no motion); Advanced tabs carry `transition: all 0.2s` (removed in slice 1) |
| 25 | Interrupt transitions | **Pass** for the CSS transitions; the infinite keyframes cannot be interrupted (B-02) |
| 26 | 4× CPU recording | **Not run**; by code, 5 animations move `width` or `left` (layout), removed in slice 1 |
| 27 | Reduce Motion walk | **Fail** today (B-02); the mock passes under emulated `prefers-reduced-motion: reduce` (e2e) |
| 28 | Craft at 200 % | **Fail** (C-01 radii, C-03 borders); the mock passes (concentric switch, alpha borders: token test) |
| 29 | Phone browser chrome | **N/A**: desktop webview (override 7) |

## 6. Findings

### Cat-A (broken): none

### Cat-B (degraded)

| ID | Finding | Evidence (`file:line`, number) | Ticket |
|---|---|---|---|
| B-01 | Stock indigo accent; white on it fails AA for normal text on six controls | `main.css:8`; `simple.css:9` (selected mode), `main.css:84` (active tab), `:108` (file button), `:390` (`.primary-btn`), `:748` (`.song-chip.active`): white on `#6366f1` 4.467 | T-01 |
| B-02 | No reduced-motion rule; three animations run as long as the state lasts | `main.css:60` (badge pulse), `:239` (Listen ring), `stage.css:73` (BLANK blink, at its low 2.065:1) | T-02 |
| B-03 | Text cannot be resized in the app (px units; Tauri zoom hotkeys are off by default: (cited) `tauri-utils` 2.10.2 `src/config.rs:2196-2197` `#[serde(default)]` and `:2450` `false`, wry 0.57.2 `src/webview2/mod.rs:650`, and `tauri.conf.json` sets no zoom); at 200 % 8 controls cannot be reached | unreachable: `#s-simple`, `#s-guide` (Advanced header under `body{overflow:hidden}`), `#fr-next`, `#fr-skip`, the 20-second test, `#help-cancel`, `#next-btn`, a song chip; overflow on 21 of 44 states | T-03 |
| B-04 | Targets under 24 px and under 44 px | links 16 px tall (`simple.css:21`; `#s-advanced` 56 × 16, `#fr-skip` 62 × 16), Export 34 × 15, help summaries 20 px, checkboxes 13–16 px, sliders 16 px, song chips 19 px; tabs 32, primary buttons 32–34, selects 36 | T-04 |
| B-05 | Red means four things | Simple rows 1, 5, 6 (`simple.css:15`); Listening (`main.css:56-61` badge, `:235` Listen button); Call for help's outline (`simple.css:19`); the stage's `blank_hold` (`stage.css:56`) | T-05 |
| B-06 | Text under 4.5:1 by opacity | `.helper-sub` op 0.7: 3.12–3.32 (`main.css:107`); `.slide-card.next` op 0.6: 2.71 (`:150`); stage NEXT op 0.7: 3.84 at 18 px/600 (`stage.css:110`, `:133`) and its 11 px labels (`:112`) | T-06 |
| B-07 | The current-slide card collapses to its label at the shipped 420 × 600 | `main.css:143-149` (`flex: 1; min-height: 0`), screenshot `22-advanced-slides` | T-07 |
| B-08 | The tray's "Start / Stop listening" is a second Off, without a confirm or a state | `src-tauri/src/tray/mod.rs:14`; ADR-034 § 1 "Off only in the mode switch" | T-08 |
| B-09 | Raw error text in sentences | `help.js:81`, `firstrun.js:126`, `:136`, `:162`, `main.js:312`, `:1316`, `:1505` | T-09 (rows S4–S6, S9) |
| B-10 | Icon-only buttons named by their glyph | `index.html:148` ◀, `:156` ▶, `:161` ?, `:373` × (a `title` only) | T-10 |
| B-11 | No designed focus ring | 0 `:focus-visible` rules; buttons show the UA ring `outline: auto 1px` (measured); fields `outline: none` with a border change (`main.css:317`, `:320`) | T-11 |
| B-12 | The stage says "Holding" for the pause between verses; HOLD is now the minder's control | `src/stage.js:25` (FA-58) | T-12 (row S1) |

### Cat-C (polish)

| ID | Finding | Evidence | Ticket or "accepted" |
|---|---|---|---|
| C-01 | One radius token, 13 literal radii; the switch is not concentric (9 px in 12 px with a 5 px inset) | `main.css:12`, `simple.css:7-8` | T-13 |
| C-02 | Controls render in the UA font (no `font: inherit`): primary buttons at 13.33 px beside Segoe UI; up to 9 font sizes on one Advanced screen | screenshots 01, 22; measured sizes | T-14 |
| C-03 | Opaque `--border` on 33 rules, 1.222–1.402:1; fields need 3:1 | `main.css:5` | T-01 |
| C-04 | Dark only, no `color-scheme` | — | FA-82 |
| C-05 | 47 font sizes at 10–13 px | § 4 small-text | T-15 |
| C-06 | `user-select: none` on the body: an error sentence cannot be copied | `main.css:22-23`, `stage.css:26` | T-01 (slice 1) |
| C-07 | flex `gap` and `inset` need Safari 14.1 (`inset` (cited): esbuild 0.25.12 lowers it for `safari14`, keeps it for `safari14.1`; `gap` unverified); macOS floor is 10.15; Vite's target is `esnext`, so nothing is lowered | `simple.css:6` (`gap`), `simple.css:25` and `main.css:594` (`inset`; the mock's `.card-overlay` and `.health` too); not tested (no Mac) | T-16 |
| C-08 | The mic meter's gradient runs green → indigo → red in sRGB | `main.css:696` | T-01 (slice 1) |
| C-09 | The first run has no Back and restarts at step 1 after a quit | `src/simple/firstrun.js` | T-17 |
| C-10 | `100vh` | `main.css:29`, `simple.css:6` | **accepted**: desktop webview, no browser bars (override 7) |
| C-11 | "Voxxa" capitalised in 25 GUI lines | `src/simple/*.js`, `main.js`, `index.html` | **accepted here**: V16 owns the lower-case rename |

## 7. Sentence table (override 2: proposals only; nothing changes without the founder's cell)

Checked with `writing-skills:plain-language` (≤ 25 words, one idea, active, plain words, no raw error) and the skill's
rules 13 and 15. V10's table (R1–R57) is not repeated; its notes on R29, R32, R36 and R47 stand.

| # | Where | Old (shipped) | Proposed | Reason | Founder |
|---|---|---|---|---|---|
| S1 | stage state, `stage.js:25` | Holding | Between verses | HOLD is the minder's control now (FA-58); the leader would read "voxxa is on HOLD" | |
| S2 | stage state, `stage.js:26` | Blank — no match | Blank: talking, not a song | "no match" is engine language; Simple mode row 7 says "Hearing talking, not a song." for the same state | |
| S3 | help saved, `help.js:77` | Saved <path>. Your e-mail program opens now: type your tech lead's address, drag that file into the message (its folder opens too) and send it. | Saved <path>. Your e-mail program opens now. Type your tech lead's address, drag the file in, and send it. | 27 words in one sentence with a bracket; three short ones | |
| S4 | help mail or folder failed, `help.js:81` | … couldn't open your e-mail program (<err>). / Voxxa couldn't open its folder (<err>). | … couldn't open your e-mail program. / Voxxa couldn't open its folder. (the error goes to the log) | raw error text (rule 15); the bundle already carries the log | |
| S5 | first run, `firstrun.js:126` | Found <app>, but couldn't connect: <err> | Found <app>, but couldn't connect. Check that it is open, then press Search again. | raw error, no next step | |
| S6 | Settings, `main.js:1316`, `:1505`; import, `:312` | Failed: <err> · <file>: <err> | Couldn't connect. Check the host and the port. · Couldn't read <file>. Check that it is a setlist. | raw error, no next step (tech-lead panels) | |
| S7 | Models heading, `index.html:168` | Whisper Models | Voice models | the first run calls it "voice model"; one name per thing (L10) | |
| S8 | tray, `tray/mod.rs:14` | Start / Stop listening | Show voxxa (and the listening item removed) | a second Off outside the mode switch (ADR-034 § 1); a behaviour change, Rust, so T-08 decides | |
| S9 | first run, `firstrun.js:136`, `:162` | Couldn't connect: <err> · That didn't work: <err> | Couldn't connect. Check that it is open, then pick it again. · The download didn't finish. Check the internet connection, then press Download again. | raw error, no next step; the second is the first run's only offline sentence (spec § 4, S-02) | |

## 8. Contrast: today's failing pairs and the v2 numbers

Today (measured, composited with opacity): white on accent 4.467 (6 controls); `.helper-sub` 3.12–3.32; next-slide
label 2.71; stage NEXT 3.84 (18 px/600); stage labels 3.84 (11 px); the BLANK pill at its blink low 2.065; field
borders 1.222–1.402 against 3.0. Tokens v2 (the spec § 3.1 and § 3.2 tables, pinned by
`tests/gui/overhaul_tokens.test.mjs`): text ≥ 12.88, muted ≥ 6.701, field border ≥ 3.655 on every surface; chips 8.579
and 9.102 (dark on ok and warn), 3.763 (white 20 px bold on danger), 4.834 (white on idle); accent candidates B 8.893,
A 11.68, C 4.837 with their text; the stage 18.63.

## 9. N/A list (the skill's items that do not apply, with the reason)

| Skill item | Why N/A here |
|---|---|
| Doc Pack in `docs/`, six files | override 1: `.10x/` is the home; the spec is a gap map |
| Rewriting sentences in place | override 2: the table in § 7 only |
| Emoji scan on ▶ ? ✋ ‖ ■ | override 3: approved signals (FA-60, FA-61); each has its words beside it |
| Analytics and error reporting (rule 24), Sentry | override 4: none by design; ADR-018's help bundle is the answer |
| Remote fonts, CDN, npm runtime dependency, a framework | override 4 |
| Keyboard covers input (rule 10), `dvh`/`svh` (P9), safe areas, `hitSlop`, React Native, haptics | override 7: a desktop window |
| Slow 3G, caching, stale-while-revalidate (rule 19) | the screens show local state only |
| Idempotency keys, schema, RLS, API contract | no endpoint or table in this step's scope (spec § 11) |
| OKLCH and `color-mix()` in shipped CSS, `text-wrap` | override 8: macOS 10.15 WebKit (spec § 3.5); hex ships |
| Multiply blending (P10), masked scroll edges (P6), blurred icon swaps (P7) | no product images; scroll areas are tech-lead panels; icon swaps are constant-tier |
| Decorative motion anywhere in the constant tier | override 5 |

## 10. Where `no-vibe-tells` and `ui-consistency` disagree (override 10; the review transaction rules)

The `ui-consistency` reading is written from V10's recorded `ui-consistency:verifying` run (`reviews/2026-11-29-v10-run-mock.md`
§ 9) and the skill's documented rule (a page follows what the project's other pages do); it was not re-run here (its
hooks are off on this lane, root `CLAUDE.md` § Plugins).

| Point | `ui-consistency` reading | `no-vibe-tells` reading | This lane proposes |
|---|---|---|---|
| Type sizes | the family is {11, 12, 13, 14, 15, 17, 20} px; 16 px is off-family | nothing a user reads below 14 px; body 16 | 14 / 16 / 17 / 20 (spec § 2); the family changes with the tokens, once |
| Accent | follow the project's token (`#6366f1`, V10's `--accent-strong`) | stock indigo is the `purple` tell | the logo's teal (FA-81) |
| Button radius | the family's 9 px | concentric: 12 − 4 − 1 = 7 px (P1) | 7 px in the switch, 8 px elsewhere |
| Call for help | the shipped red outline is the convention | red is stop and problems only (L17, US-UI-04) | the secondary look |
| Stage strip state change | V10 mock and r2-44 § 2.4: a 300 ms fade | constant tier: instant (section K; override 5) | instant (no fade) |

## 11. Line counts per row

| Row | Before | After this step | Note |
|---|---|---|---|
| GUI (without `src/simple/`, `src/health/`) | 2,860 / 3,000 | **2,860 / 3,000** | no shipped file changed |
| Simple mode (`src/simple/*`) | 450 / 600 | **450 / 600** | unchanged |
| health check, Run | 0 / 450, not yet a row | unchanged | |
| `tests/gui/` (uncounted) | — | +425 raw lines: `overhaul-mock/index.html` 146, `overhaul.css` 161, `overhaul.js` 11, `overhaul_tokens.test.mjs` 107 (tokei code 362); `e2e.mjs` +42 −4 | the mock reuses `run-mock/run-mock.js` (320 lines not copied) |
| Run card CSS in the mock (V14's estimate) | 31 (V10) | 29 | the v2 rules are 2 lines shorter; the token block is 35 tokens against 17 |

V19b slice estimates (inferred, counted line by line against `main` 3ef43e6): slice 1 GUI about −7 (tokens +13,
reduced motion +1, focus +2, `font: inherit` +1, user-select −1; 13 motion lines (spec § 7) and 11 keyframe lines go, the glow
−1), Simple mode 0. Review transaction recount (inferred): the parts listed sum to −9, so "about −7" is a conservative
hand count; either way slice 1 is net ≤ 0. The prompt pack addendum carries the full sizing.

## 12. Not tested, and why

- **The guarded scratch build:** not tested: no build slot this run (no cargo in this lane). So: the real WebView2's
  zoom, Windows text scaling, the tray (read from code only), the native title bar, the stage window on a second
  display, and the CSP in the real app are not measured here.
- **macOS and Linux webviews:** not run (no machines); the floor table in spec § 3.5 is cited, not measured.
- **A screen reader, a 4× CPU recording, messy input, a volunteer:** not run.
- **The logo's palette:** read by eye from the image by this lane (opinion; the pixel sampler was refused by the
  permission layer); sampled by the review transaction (spec § 3.2, measured): the eye readings hold within 0.021 L.

## 13. Gates (measured, this branch)

`npm run build` ok; `npm run test:gui` 20 → **25 passed, 0 failed** (+5, `overhaul_tokens.test.mjs`); `npm run
test:gui:e2e` 247 → **280 passed, 0 failed**, 0 CSP violations (+33: the overhaul mock's 26 states, load, tabular
numbers, Call for help, three accents, reduced motion); `python scripts/loc_budget.py` exit 0, no row moved; lane scan
and media guard per commit in the final message; no Rust, no cargo.
