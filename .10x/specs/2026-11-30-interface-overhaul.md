# Interface overhaul: gap map, tokens v2, motion and flows (V19a, 2026-11-30)

**Status: Proposed. Founder approval pending (FA-85).** V19b does not start until the founder answers FA-81 … FA-85
and signs the approval line in § 11. Author: the V19a build lane (one 10x build lane, FA-80), skill `no-vibe-tells`
with the project's overrides 1–10 (`specs/2026-11-30-prompts-v19.md` § V19a). Evidence: the audit record
`reviews/2026-11-30-v19a-interface-audit.md` (findings A-/B-/C-nn, numbers, screenshots). Decisions: ADR-037
(Proposed). Tickets: `reviews/2026-11-30-v19a-tickets.md`.

**Outcome this spec serves.** A minder at the booth PC, in a dim room, mid-service, reads voxxa's state in under a
second and can hold or stop it without hunting for the control. Nothing on screen reads as generated. Nothing shipped
changes in V19a; V19b builds this spec in thin slices that are net zero or negative in the GUI and Simple-mode rows.

## 0. The gap map: where the skill's six documents already live (override 1)

The project keeps its doc pack in `.10x/`, not `docs/`. Five of the six documents exist in other records; this spec
writes only what the interface lacks (the right-hand column).

| Skill document | Already held by | What this spec adds for the interface |
|---|---|---|
| 1 PRD | `specs/2026-11-24-church-autoadvance-spec.md` (stories, § 4.7 Run, § 6 sentences); `decisions/product-manager/`; `reviews/2026-11-26-r2-44-ui.md` § 1 (F1–F10) | § 1: five interface stories US-UI-01 … 05 with a failure case each |
| 2 TRD | ADR-001, ADR-017 (Simple mode), ADR-018 (help bundle; no analytics, override 4), ADR-020 (strict CSP, updater) | § 3.5: the oldest webview each installer allows, and what that rules out (override 8) |
| 3 UI/UX Design | `reviews/2026-11-29-v10-run-mock.md` (26 states, sentences R1–R57, contrast); r2-44 § 2 wireframes | § 2 decisions block; § 3 tokens v2; § 4 screen inventory with all eight states; § 5 components; § 6 Law Pass; § 7 motion spec |
| 4 App Flow | ADR-017 §§ 1, 3, 4 (mode switch, Advanced move, first run); ADR-034 § 2 (hold and stop post-states) | § 8: the navigation map, Back on every screen, the recovery paths |
| 5 Backend Schema | ADR-003 (JSONL), ADR-018 § 2 (bundle files), the command list in `src-tauri/src/commands/` | § 9: client-side storage, the eight `voxxa.*` keys and their version rule |
| 6 Implementation Plan | `specs/2026-11-26-prompts-round-3.md` (V14), this round's addendum | `specs/2026-11-30-prompts-v19.md` § V19b: five thin slices, sized against the rows |

## 1. Interface stories (Must)

| ID | Story | Given / When / Then (and the failure case) |
|---|---|---|
| US-UI-01 | As a minder, I read voxxa's state in under a second. | Given Songs is on, when I glance at the window from 1 m in a dim room, then the light, its symbol and one sentence say following / holding / not sure / stopped. **Failure:** with colour vision lost (protanopia, deuteranopia), the state still reads from the symbol and the sentence alone. |
| US-UI-02 | As a minder, I hold or stop following without hunting. | Given a wrong move, when I reach for the window, then HOLD and STOP FOLLOWING are the largest controls, in the same place on every state, ≥ 48 and ≥ 56 px tall. **Failure:** with Presenter in front (keys only), the card says to use the pedal; the on-screen buttons still work. |
| US-UI-03 | As a minder at 200 % text, I can still reach every control. | Given 200 % zoom on a 420 px window, when I scroll, then every control of Simple mode, the first run and Call for help can be reached and pressed. **Failure today:** 8 controls unreachable (audit B-03). |
| US-UI-04 | As a tech lead, I can tell voxxa's own controls from its warnings. | Given any screen, red means stop or a problem and nothing else; the accent means "selected" or "the next step" and is never red. **Failure today:** red is also Listening (Advanced) and Call for help (audit B-05). |
| US-UI-05 | As a minder who turned on Reduce Motion, nothing moves on its own. | Given `prefers-reduced-motion: reduce`, nothing on any screen animates; every state change is still shown. **Failure today:** no rule exists; 3 infinite animations run all service (audit B-02). |

## 2. Decisions block (Phase 1, filled in for this project)

```
Brand colour:   the accent derives from the circle logo (Downloads\voxxa_logo_circle.png): candidate B "ring teal"
                oklch(0.74 0.13 198) proposed; A and C in § 3.2. The founder picks (FA-81). Never red.
Neutral ramp:   hue 205 (the logo's teal) at chroma 0.008–0.014; bg and three surfaces, steps of about 0.035 L.
Type:           the system UI stack, one family for text and controls; 14 / 16 / 17 / 20 px; nothing a volunteer
                reads below 14 px; the status sentence 17 px (from 15).
Spacing:        4-point steps; most used 8 (inside a group), 16 (between groups), 4 (the switch inset).
Radius:         8 px controls, 12 px surfaces, pill for chips; a nested corner = outer − gap (P1).
Icon set:       none; the approved chip symbols ▶ ? ✋ ‖ ■ and arrows ◀ ▶ (override 3), each with its words beside it.
Density:        comfortable (a volunteer, a dim room, maybe a touch screen): every live control ≥ 44 px, HOLD 48, STOP 56.
Themes:         dark only until FA-82; a light theme is costed in § 3.4, not built.
Motion:         crisp; 120 / 200 / 300 ms; constant tier (status, Run card, stage) has none; reduced motion = none.
Data:           nothing new is stored; the eight `voxxa.*` keys stay (§ 9).
```

## 3. Tokens v2

### 3.1 The token set (dark). Each colour ships as hex; its OKLCH source is the spec (override 8)

Live copy: `tests/gui/overhaul-mock/overhaul.css`; pinned by `tests/gui/overhaul_tokens.test.mjs` (hex = its OKLCH
source within 1/255 per channel; every number below). Contrast is WCAG 2.2, four significant figures (measured).

| Token | OKLCH (source) | Ships as | Role | Text or UI pairs on it (ratio) |
|---|---|---|---|---|
| `--bg` | 0.155 0.008 205 | `#080d0e` | the window | `--text` 16.46 · `--text-muted` 8.565 · field border 3.799 |
| `--surface-1` | 0.19 0.010 205 | `#0f1516` | in-flow boxes: status, switch track, NOW | `--text` 15.52 · muted 8.077 · field border 3.841 |
| `--surface-2` | 0.225 0.012 205 | `#151d1e` | controls, the grey chip | `--text` 14.42 · muted 7.502 · field border 3.783 |
| `--surface-3` | 0.265 0.014 205 | `#1d2728` | overlay cards, pressed | `--text` 12.88 · muted 6.701 · field border 3.655 |
| `--text` | 0.94 0.008 205 | `#e5edee` | body text | (off-white, P16) |
| `--text-muted` | 0.74 0.020 205 | `#9dafb1` | secondary text, labels | ≥ 6.701 on every surface |
| `--border` | 1 0 0 / 0.12 | `rgba(255,255,255,0.12)` | separation only | 1.348–1.459 (decorative, not a component boundary) |
| `--border-strong` | 1 0 0 / 0.40 | `rgba(255,255,255,0.40)` | fields, live buttons (1.4.11) | 3.655–3.841 on every surface |
| `--ok` · `--warn` · `--danger` · `--idle` | V10's values, unchanged | `#22c55e` `#f59e0b` `#ef4444` `#6b7280` | status only | lights ≥ 3.164 on every surface |
| `--on-status` | = `--bg` | `#080d0e` | text on ok and warn chips | on ok 8.579 · on warn 9.102 |
| `--on-danger` | white | `#ffffff` | text on danger, only at ≥ 20 px bold | on danger 3.763 (large text) · on idle 4.834 |
| `--accent` · `--accent-hover` · `--on-accent` | § 3.2 | | selected, next step, focus ring | § 3.2 |
| `--stage-bg` · `--stage-text` | 0.12 0.006 205 · 0.97 0.006 205 | `#040607` · `#f1f6f7` | the stage window | 18.63 |
| `--r-control` · `--r-surface` · `--r-pill` · `--inset` | | 8 · 12 · 999 · 4 px | radii; the switch's buttons are `calc(12 − 4 − 1)` = 7 px (P1) | |
| `--dur-fast` · `--dur-base` · `--dur-slow` | | 120 · 200 · 300 ms | occasional tier only | |
| `--ease-out` · `--ease-in` | | (0.22,1,0.36,1) · (0.32,0,0.67,0) | entering · leaving | |
| `--fs-small` · `--fs-body` · `--fs-status` · `--fs-title` | | 14 · 16 · 17 · 20 px | | |

Elevation is lightness (P8): `--bg` → surface 1 → 2 → 3, each about +0.035 L; overlay cards add one soft shadow and a
1 px top highlight. Numbers that change in place ("slide n of m", the reason line's seconds, the stage position) are
`tabular-nums` (P12). Tokens replace V10's `--accent-strong` (→ `--accent` + `--on-accent`) and `--field-border`
(→ `--border-strong`).

### 3.2 Accent candidates (FA-81). All from the circle logo; none red

The logo's teals, read by eye from the image (opinion; the pixel sampler was refused by the permission layer): ring
top ≈ `#13c9cf` oklch(0.76 0.127 199), ring bottom ≈ `#0b9ea6` (0.64 0.107 201), contour light ≈ `#55d4de`
(0.80 0.111 203), contour shadow ≈ `#3a9fbf` (0.66 0.103 223). Sampled by the review transaction (measured, 13-pixel
patches of the 6,250 px PNG; contour as the 10th and 90th lightness percentiles of 772 points in the disc): ring top
`#04d1d6` (0.781 0.133 198), ring bottom `#019faa` (0.640 0.109 204), contour light `#58d7df` (0.812 0.111 201), contour
shadow `#3c9ab2` (0.641 0.094 218): the eye readings hold within 0.021 L and 0.009 C. **The accent derives from the
circle logo; V16 ships the logo as the icon.**

| | A "contour cyan" | **B "ring teal" (proposed)** | C "deep teal" | today's indigo |
|---|---|---|---|---|
| OKLCH / hex | 0.82 0.12 200 · `#4cdbe3` | 0.74 0.13 198 · `#09c2c7` | 0.54 0.092 205 · `#017e88` | 0.585 0.204 277 · `#6366f1` |
| text on it | dark 11.68 | dark 8.893 | white 4.837 | white 4.467 (fails) |
| text on hover | dark 9.577 (`#30c8cf`) | dark 7.101 (`#06adb2`) | white 5.999 (`#036e77`) | — |
| as focus ring on bg / s1 / s2 / s3 | 11.68 / 11.02 / 10.23 / 9.139 | 8.893 / 8.386 / 7.79 / 6.957 | 4.041 / 3.811 / 3.54 / 3.162 | — |
| OKLab distance to `--danger`: normal / protanopia / deuteranopia | 0.375 / 0.345 / 0.223 | 0.347 / 0.267 / 0.173 | 0.315 / **0.098** / 0.189 | 0.338 / 0.271 / 0.318 |
| OKLab distance to `--ok` (green): normal / protan / deutan | 0.178 / 0.174 / 0.163 | 0.145 / 0.141 / 0.135 | 0.241 / 0.239 / 0.230 | 0.381 / 0.353 / 0.329 |

Distinguishability (numbers only; Machado 2009 at severity 1.0, measured): every candidate is at least as far from
red as `--ok` is from red under deuteranopia (0.075); C is the weakest against red under protanopia (0.098, lightness
0.574 against red's 0.530), so C relies on shape and text. B and A sit nearer green than today's indigo does; the
accent never marks status, and every status chip carries a symbol and words (US-UI-01). Recommendation (opinion): B,
the ring's own teal, with dark text; A is louder than the status colours in a dim room.

### 3.3 What changes, rule by rule (the slice-1 list for V19b)

1. `:root` takes § 3.1 (keeping the names `--surface` = surface 1 and `--text-dim` = text muted, so no rule is touched
   for a rename); `--accent-glow` goes. 2. One reduced-motion rule (§ 7). 3. `:focus` / `:focus:not(:focus-visible)`
   ring of 2 px `--focus` with 2 px offset (the fallback keeps a ring on WebKit before `:focus-visible`, § 3.5).
4. `button, input, select, textarea { font: inherit; }` (controls render in the UA font at 13.33 px today, audit C-02).
5. `user-select: none` moves from `body` to `button`. 6. The raw colours become tokens: `#fff`/`white` on accent →
   `--on-accent`; `#818cf8`, `rgba(99,102,241,…)` → accent tokens; `#f59e0b`, `#6b7280` in `simple.css` → `--warn`,
   `--idle`; red tints → `--danger`. 7. The 13 motion lines and 3 keyframes of § 7 go.

### 3.4 A light theme, costed and not built (FA-82)

A `@media (prefers-color-scheme: light)` block re-states the 24 colour tokens (+26 lines with its wrapper), a
`color-scheme` line and a theme choice in Settings saved as a versioned key (+10 to +15 in `main.js`): about **40 GUI
lines** (inferred, counted against § 3.1), 0 in Simple mode, after slice 1 has made every colour a token. The GUI row
has 140 left, V14 has a +15 share; a light theme would spend about a third of the rest. The stage window stays dark in
any case. Recommendation (opinion): no light theme now; the booth is dim and the stage is dark by design.

### 3.5 The oldest webviews the installers allow (override 8)

| Platform | Floor (cited from the config) | oklch() | color-mix() | :focus-visible | text-wrap: balance | prefers-reduced-motion |
|---|---|---|---|---|---|---|
| Windows | WebView2 evergreen, `webviewInstallMode` embedBootstrapper (`tauri.conf.json:72`) | yes | yes | yes | yes | yes |
| macOS | `minimumSystemVersion` 10.15 (`tauri.conf.json:64`): WKWebView of Safari 13 (first Catalina) to 15.6 (last) | **no** before Safari 15.4 | **no** (Safari 16.2) | **no** before 15.4 | **no** (17.5) | yes (10.1) |
| Linux | `libwebkit2gtk-4.1` (`ci.yml:65`, `build.yml:178`); WebKitGTK 2.38 or later (cited: wry 0.57.2 builds `webkit2gtk` with feature `v2_38`, whose `system-deps` floor is 2.38) | not on every 4.1 build (inferred) | not before 2.40 (inferred) | yes | no | yes |

Engine versions per feature are cited from the agent's knowledge of the engines' release notes, not re-checked online
this run; V19b slice 1 re-checks them. Review transaction (offline): `oklch()` from Safari 15.4 is (cited) by esbuild
0.25.12's compat table (it lowers `oklch()` to hex for `safari15.3` and keeps it for `safari15.4`); the other engine
versions stay (unverified). **Consequence:** every colour ships as hex (the OKLCH value stays in this spec),
no `color-mix()`, no `text-wrap` (a no-op on two engines; not worth its line), `:focus-visible` with a `:focus`
fallback. Also found: flex `gap` (used by `#simple`) needs Safari 14.1; on a Catalina machine that never updated, the
Simple column loses its spacing (audit C-07, not tested: no Mac).

## 4. Screen inventory, every state (eight per screen, or N/A with a reason)

Screenshots by state are listed in the audit record § 3 (`shots-420`, `shots-200`, the overhaul mock's). "Designed"
means the state exists in the shipped code with its own words; the gap column is what V19b or another step adds.

| Screen | Default | Loading | Empty | No results | Error | Offline | Partial | Success | Gap |
|---|---|---|---|---|---|---|---|---|---|
| S-01 Simple mode | row 4 grey | the switch's `pending` (≤ 3 polls) | row 2 grey + "No song on screen yet" | N/A: no search | rows 1, 5, 6 red + "What to do" | N/A: no network use; an unreachable app is row 6 | row 9 "Following the song." after a reload | row 9 green | none in states; the look (§ 3) |
| S-02 First run | step 1 device list | discovery 2.5 s; download progress; the 20 s count | no device → Default; no app → "arrow keys" | = empty (no app found) | verdict fail rows; "didn't start" | the download fails: "That didn't work: <err>" (`firstrun.js:162`, raw) | model downloaded, not loaded → "Use it" | "You're ready" | S5, S9 sentences; B-03 reach at 200 %; T-17 Back |
| S-03 Call for help | file list | "Getting the files ready…" | no words file → "found no record" | N/A | save or mail failed (raw `err`, S4) | N/A: no network | words left out | "Saved …" | S3, S4 sentences |
| S-04 Advanced · Slides | loader | Planning Center and Hymnary fetches | loader (no setlist) | Hymnary search with no hit | import toast "file: err" (S6 class) | Hymnary / Planning Center fail as a toast | reload mid-song | listening | B-07 the current-slide card collapses at 420 × 600 |
| S-05 Advanced · Models | list | download progress | none downloaded | N/A | download failed toast | download fails (toast) | downloaded, not loaded ("Use") | "In use" | C-05 12 px buttons |
| S-06 Advanced · Settings | groups | "Scanning..." / "Connecting..." | device list = Default | auto-detect finds nothing | "Failed: <err>" (S6) | N/A: LAN only | password forms not reconnected | "Connected: …" | S6 |
| S-07 Updater card | idle | checking | N/A | N/A | error + "Check the internet connection" | = error | refused while listening | up to date / available / confirm / installing | none (Q10 designed all) |
| S-08 Stage window | "Waiting…" | N/A: events only | "—" | N/A | N/A: shows no errors | N/A | no song title until the next slide after a reload | singing | S1, S2; heard line (V14 1f); blink (§ 7) |
| S-09 Tray menu | 6 items | N/A | N/A | N/A | N/A | N/A | N/A | N/A | B-08 "Start / Stop listening" is a second Off |
| S-10 Run card (V14; mock only) | V10 states 1–16 | N/A | shadow day (R16) | N/A | position uncertain, STOP | N/A | NEXT "?" | following | tokens only from here |
| S-11 Health page (V13s; mock only) | V10 states 17–23 | Check again | no songs (R39) | N/A | red rows | N/A | "Ready, with a note" | "Ready for today" | tokens only from here |

## 5. Components (one look per role, L10)

| Component | Variants and states | v2 rule |
|---|---|---|
| Mode switch | Off / Songs / Songs + Scripture (disabled); selected; focus | track surface 1, inset 4, buttons 48 px, radius 7 (concentric); selected `--accent` + `--on-accent` |
| Status box | grey / amber / green / red light, sentence | light 24 px; sentence 17 px tabular; no motion |
| Button, primary | default, hover (pointer only), pressed, focus, disabled | `--accent` fill, 44 px min; today four separate classes (`.primary-btn`, `.file-btn`, `.listen-btn`, `.download-btn`) |
| Button, secondary | as above | surface 2, `--border-strong`, 44 px min |
| Live controls (Run) | HOLD (toggle, pressed = warn), Back one, Next, STOP | 48 px; STOP 56 px, full width, fixed under the three; white 20 px bold on danger |
| Link | default, hover, focus | 14 px, 44 px tall hit area (today 16 px tall, B-04) |
| Chip | ok / warn / idle (grey) / danger | symbol + words; dark text on ok and warn, white on idle and danger |
| Card (overlay) | Resume A, Resume B, suggestion, first run, Call for help | surface 3 on `--scrim`; no default button where S-14 says so |
| Field | text, number, select | surface 2, `--border-strong`, 44 px |

## 6. Law Pass, per screen (built screens on `main`; the mock for S-10, S-11)

| Screen | One primary action | HOLD and STOP: largest, fixed place? | Must the minder remember anything from another screen? | Motion tier |
|---|---|---|---|---|
| S-01 | the mode switch (Songs) | not present before V13a/V14 | where to load songs ("in Advanced", said in row 2: recognition, not recall) | constant: none today ✓ |
| S-02 | Next (57 × 32 px, 13.33 px: smaller than "Skip setup"'s line) | N/A | no | rare: none |
| S-03 | Save to Desktop | N/A | the tech lead's address (typed into the mail) | occasional: none |
| S-04 | Start Listening (largest, centred) | N/A (tech lead's panel); Listening shows red with an infinite pulse | no | many-times: 5 `transition: all`, 2 infinite pulses, 4 meter transitions |
| S-05 | Download | N/A | no | many-times: 1 `transition: all` |
| S-06 | Connect | N/A | no | none |
| S-07 | Check for updates | N/A | no | none |
| S-08 | none (a display) | N/A; the state pill is 12 px beside 28 px slide text: state is the weakest read | no | constant: the BLANK blink runs for the whole blank (B-02) |
| S-10 (mock) | none while following: HOLD is the first live control | **yes:** HOLD 48 px first in the row; STOP 56 px full width, same place in all 26 states | no (the badge and NOW/NEXT say it) | constant: none in v2 (V10's 300 ms strip fade goes) |
| S-11 (mock) | Start Songs | HOLD test row asks for one press | no | none |

Trade-off recorded (L17 against today's look): Call for help has the only red outline in Simple mode, so it is the
most distinct element and competes with a red light; v2 gives it the secondary look. If we make Call for help quieter,
we spend some findability; we accept this because red must mean stop or a problem (US-UI-04). Revisit if volunteers
cannot find it in the ten-minute session.

## 7. Motion spec

Personality crisp; tokens § 3.1. Constant tier (Simple status, Run card, stage): **no motion, instant state change**
(override 5). Under `prefers-reduced-motion: reduce`: one rule sets every animation and transition to 0 s and one
iteration; the state still changes.

| Where (`file:line`, `main`) | What moves | Job / tier | Fate in V19b |
|---|---|---|---|
| `main.css:60`, keyframes `:353` | listening badge pulse, infinite | decoration / constant | remove |
| `main.css:239`, keyframes `:349` | Listen button ring pulse, infinite | decoration / constant | remove |
| `main.css:81`, `:116`, `:228`, `:255`, `:293` | `transition: all 0.2s` on tabs, file button, Listen, round buttons, download | feedback / many times | remove (instant colour change is the pressed feedback) |
| `main.css:185`, `:697`, `:706`, `:842`; `stage.css:156` | width or `left` of progress, meter, peak, detection bars, stage progress | none (layout properties) / constant | remove |
| `stage.css:73`, keyframes `:75` | BLANK pill blink 1.4 s, infinite | focus / constant | remove (a static high-contrast pill) |
| `main.css:580` | edit hint fade 0.15 s on hover | feedback / many times | keep, `--dur-fast` |
| `main.css:876`, `:888`, keyframes `:890`, `:894` | toast in 0.2 s ease-out, out 0.3 s ease-in | orientation / occasional | keep, `--dur-base` and `--ease-out` / `--ease-in` |

Thirteen lines and three keyframes go; three stay with tokens. No new motion is added anywhere.

## 8. App flow: navigation, Back and recovery

```mermaid
flowchart LR
  Launch --> FR{first run done?}
  FR -- no --> S02[S-02 First run: device, app, model, 20 s test]
  FR -- yes --> S01[S-01 Simple mode]
  S02 -- Skip or Finish --> S01
  S01 -- Advanced --> S04[S-04 Slides] --- S05[S-05 Models] --- S06[S-06 Settings incl. S-07 Updates]
  S04 -- Simple mode --> S01
  S04 -- Set-up guide --> S02
  S01 -- Call for help --> S03[S-03 Review] -- Save or Cancel --> S01
  S01 -- Songs --> S11[S-11 Health page, V13s] -- Start Songs --> S10[S-10 Run card, V14]
  S10 -- Off in the switch --> S01
  S04 -- Stage or S key --> S08[S-08 Stage window]
```

| Screen | Back | Recovery from failure |
|---|---|---|
| S-01 | none (the root) | each red row names the fix and links its runbook (ADR-018 § 7) |
| S-02 | no Back between steps (gap, C-09); Skip on every step; Escape blocked | "Try again" / "Finish anyway" on a failed test |
| S-03 | Cancel or Escape; nothing written | a failed save says send the file by hand |
| S-04 … S-07 | "Simple mode" link (unreachable at 200 %, B-03); tabs | toasts name the failure (raw error, S6) |
| S-08 | closed from S-04 or the tray | none needed |
| S-10 | Off in the switch only; STOP has no confirm (FA-58) | Stopped clears only by Off then Songs after a green check (ADR-034 § 2) |

## 9. Client-side storage (the "schema" the interface owns)

Eight `localStorage` keys, none versioned (measured, `src/main.js`, `src/simple/*`): `voxxa.firstLaunchDone`,
`voxxa.audioDevice`, `voxxa.presenterForm`, `voxxa.lastModel`, `voxxa.smartConfig`, `voxxa.language`,
`voxxa.httpApi`, `voxxa.recentSetlists` (whole setlists with slide text, ADR-018 § 2). The Quick Scan found no
`clear()` (prefs survive updates). **Rule for V19b and later:** this overhaul adds no key. A future key that holds a
structure carries `v` and a forward migration (skill rule 20); the theme choice of § 3.4, if FA-82 is yes, is
`voxxa.theme` = `"system" | "dark" | "light"`, a plain string needing no version.

## 10. One-way doors

ADR-037 (Proposed) records them: colour ships as hex while the macOS floor is 10.15; the constant tier has no
motion; red is reserved for stop and problems; the overhaul is net zero or negative in its rows (override 6). None is
costly to reverse.

## 11. Pre-Code Gate (the skill's), for this spec

- [x] Each Must story has Given/When/Then with a failure case (§ 1).
- [x] Quality attributes ranked with numbers: read state < 1 s (US-UI-01); text ≥ 4.5:1 and UI ≥ 3:1 (§ 3.1); live
  controls ≥ 44 px, HOLD 48, STOP 56; 0 CSP violations; 0 animations in the constant tier; GUI and Simple rows net ≤ 0.
- [x] Every screen lists the eight states or N/A with a reason (§ 4); copy is the shipped and V10 words, with the
  changes proposed only in the sentence table (rows S1–S9) (audit § 7; founder cells empty).
- [x] Every screen has passed the Law Pass (§ 6).
- [x] Every Must story traces launch → success → back out, with a failure path (§ 8).
- [x] Every table has an access rule; mutations idempotent: N/A for the interface (no new command, endpoint or table;
  the one-toggle-at-a-time rule of ADR-017 § 1 stands).
- [x] Milestone 1 retires the biggest risk with measurable exit criteria (V19b slice 1: tokens and reduced motion,
  GUI row net ≤ 0, Simple row net 0, token test, e2e 0 CSP violations).
- [x] One-way doors recorded (ADR-037).
- [x] **The founder approved the pack: date 2026-12-01 (FA-85)**, with conditions: hex shipping yes; the accent set yes; red reserved yes; the constant tier may stay still "as long as it looks tasteful and well designed" (the Law Pass and the token contrast tests are the measure; a static state that reads as unfinished fails the slice); and FA-102 (moves only between pre-selected, defined slides, on the board's audio) is a product rule the interface must show, not hide.
