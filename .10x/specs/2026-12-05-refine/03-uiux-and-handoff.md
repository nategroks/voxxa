# 03 · UI/UX and handoff: every screen the operator sees, in every state

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the founder 2026-12-05 20:35 UTC ("Yes to all", `07-founder-decisions.md`).

**Status: Approved, 2026-12-05. Founder approval: 2026-12-05 06:17 UTC (FD-01).**
Writer: agent v23-build (Opus). Skills followed: `no-vibe-tells` (doc 3, Phase 1 block, Law Pass, Motion Pass),
`design-handoff` (the handoff tables), `google-dev-docs` (this prose), `senior-engineer` and `sde` (code read first,
2–3 approaches per decision), `supermatt:tdd` (the seams named in § 9 for 06). Base read: main `d73532c` (rc.10),
read-only, in `C:\dev\voxxa-newton`. Every `file:line` below is on that commit.

Upstream: `01-prd.md` (US-10 … US-19, US-47, US-70 … US-78, P1 … P12). This document owns the screen ids S-01 … S-11, the
copy deck, the tokens, the components and the motion. IDs that other documents own are
final as of the integration (2026-12-05): flows F-xx (04), entities E-xx and endpoints API-xx (05), tasks T-xx (06).

## Reading this document

1. [Deciding the design system (Phase 1 block)](#deciding-the-design-system-phase-1-block)
2. [Using the tokens](#using-the-tokens)
3. [Using the components](#using-the-components)
4. [Designing the working animation](#designing-the-working-animation)
5. [Reading the screens S-01 … S-11](#reading-the-screens)
6. [Mapping every reported defect to the state that replaces it](#mapping-every-reported-defect-to-the-state-that-replaces-it)
7. [Choosing between approaches: six decisions](#choosing-between-approaches-six-decisions)
8. [Listing every operator-facing "Voxxa"](#listing-every-operator-facing-voxxa)
9. [Handing the seams to the implementation plan](#handing-the-seams-to-the-implementation-plan)
10. [Answering the open questions](#answering-the-open-questions)

Words used throughout. **Simple**, or **the main interface**, is the full page (today `#app`, labelled "Advanced"); voxxa
opens on it (FD-39). **Advanced mode** is the main interface with the hotkeys laid out and a small command console (FD-41).
Today's one-column page (`#simple`, labelled "Simple mode") retires. **Set-up** is the first menu, reached from the
"Set-up" link (FD-40). **The check** is today's health page. **Manual** is the state where the user drives (FD-27, FD-44).
The window is 420 × 600 px; "200 %" means Windows or webview zoom at 200 %, which leaves 210 × 300 CSS px.

Amendment 1 (2026-12-05) follows the founder's answers FD-26 … FD-45 (`07-founder-decisions.md`). Where this document
says "per T-xx spec", the lane spec for that task settles the detail; this document sets the frame and the founder's
words. The founder's labels are kept exactly: "Set-up", "Advanced mode", "Simple mode", "Start Listening", "Following",
"Listening", "Holding (no signal)", "Holding (interpreting signal)", "Manual".

## Deciding the design system (Phase 1 block)

Nothing here is new except the motion row. The rest restates ADR-037 and the V19a spec § 2
(`.10x/specs/2026-11-30-interface-overhaul.md:40-52`) so that this pack is complete on its own.

```
Brand colour:  --accent "ring teal" from the circle logo (FA-81), oklch(0.74 0.13 198), #09c2c7. Means "selected" or
               "the next step". Never red, never a status.
Status:        --ok green, --warn amber, --danger red, --idle grey. Status only; red means stop or a problem, nothing else.
Neutral ramp:  hue 205, --bg then --surface, --surface-2, --surface-3 (depth is lightness). Dark only (FA-82 not built).
Type:          the system UI stack (main.css:36), one family. Scale 14 / 16 / 17 / 20 px (--fs-small, --fs-body,
               --fs-status, --fs-title). Nothing a volunteer reads is below 14 px. The current slide text stays ≥ 18 px (US-16).
Spacing:       4-point steps. Most used: 8 inside a group, 16 between groups, 4 the switch inset (--inset).
Radius:        --r-control 8 px, --r-surface 12 px, --r-pill for chips and the working mark's pills. Nested = outer − gap.
Icon set:      none. The approved symbols ▶ ? ✋ ‖ ■ ◀ ▶, always with words beside them (V19a override 3). One SVG stays:
               the mic glyph in the Start Listening pill (index.html:149-152).
Density:       comfortable. Every live control ≥ 44 px; STOP 56 px (FD-33 makes it the one operator control).
Themes:        dark only.
Motion:        crisp for feedback (120 / 200 / 300 ms), and one new looping mark, "the working mark", for waits over
               300 ms (§ 4). The constant tier (status light, status word, stage strip, check rows, a flag once
               it has entered) never moves.
               Reduced motion: no movement anywhere; the working mark becomes a static mark.
Data:          one new client key, voxxa.detectionOpen (E-18; 05 owns it). The other voxxa.* keys stay.
```

## Using the tokens

Use the token name in code, never the value. Values are listed so a reviewer can check contrast; they live in
`src/styles/main.css:1-26` (`:root`).

| Token | Value | Use it for |
|---|---|---|
| `--bg` | #080d0e | the window |
| `--surface` · `--surface-2` · `--surface-3` | #0f1516 · #151d1e · #1d2728 | in-flow boxes · controls and fields · overlay cards, pressed |
| `--text` · `--text-dim` | #e5edee · #9dafb1 | body text · secondary text (never opacity) |
| `--border` · `--border-strong` | 12 % · 40 % white | separation only · fields and live buttons (3:1, WCAG 1.4.11) |
| `--ok` · `--warn` · `--danger` · `--idle` | #22c55e · #f59e0b · #ef4444 · #6b7280 | status dots, bands, chips |
| `--on-status` · `--on-danger` · `--on-accent` | #080d0e · #ffffff · #080d0e | text on ok/warn · on danger (≥ 20 px bold) · on accent |
| `--accent` · `--accent-hover` · `--focus` | #09c2c7 · #06adb2 · = accent | primary button, selected, focus ring, the working mark |
| `--scrim` · `--shadow-overlay` | 92 % bg · two soft layers | behind overlay cards · overlay cards and toasts |
| `--fs-small` · `--fs-body` · `--fs-status` · `--fs-title` | 14 · 16 · 17 · 20 px | labels · body and buttons · status sentence · bands, STOP |
| `--r-control` · `--r-surface` · `--r-pill` · `--inset` | 8 · 12 · 999 · 4 px | controls · cards · chips and pills · switch inset |
| `--dur-fast` · `--dur-base` · `--dur-slow` | 120 · 200 · 300 ms | press feedback · toast in, mark fade in · the show delay |
| `--ease-out` · `--ease-in` | (0.22, 1, 0.36, 1) · (0.32, 0, 0.67, 0) | entering · leaving |
| **new** `--dur-loop` | 1,100 ms | one cycle of the working mark |
| **new** `--ease-calm` | cubic-bezier(0.45, 0, 0.55, 1) | the working mark's rise and settle (symmetric, no snap) |
| **new** `--stagger` | 140 ms | the delay between the mark's pills |

Contrast: every text and UI pair above is measured in the V19a spec § 3.1 (≥ 4.5:1 text, ≥ 3:1 UI). The working mark
uses `--accent` on `--bg`, `--surface` or `--surface-2`: 9.3:1 or more (V19a § 3.2), so it reads at any opacity ≥ 0.6.

## Using the components

One look per role (L10). The "today" column names the class to fold where two looks exist.

| Component | Variants | States | Rule | Today |
|---|---|---|---|---|
| Button, primary | default, wide | default, hover (pointer only), pressed, focus, disabled | `--accent` fill, `--on-accent` text, 44 px min, `--r-control`; disabled 0.4 opacity and no hover change (V19B234-15) | `.primary-btn`, `.listen-btn`, `.file-btn`, `.download-btn` |
| Button, secondary | default | as primary | `--surface-2`, `--border-strong`, 44 px | `.secondary-btn`, `.h-again` |
| Link | default | hover, focus, pressed | 14 px, underlined, 44 px hit area, `--text-dim` → `--text` | `.s-link` |
| Live controls | Back one, Next, Blank, STOP (HOLD goes, FD-33) | default, pressed, focus, disabled | 48 px; STOP 56 px, `--danger` + 20 px bold white; its place per T-07 spec | `.run-btn`, `.run-stop` |
| Mode switch | Songs / Songs + Scripture (disabled) | selected, focus, disabled | track `--surface`, inset 4, 48 px buttons; selected `--accent`; lives in Set-up's first menu (S-06, FD-40) | `.s-switch` |
| Status word | Following, Listening, Holding (no signal), Holding (interpreting signal), Manual | word changes only | `--fs-status` or larger, one place per view, no motion (FD-35; place per T-07 spec) | the status box sentence |
| Flag (*new*) | information, needs you, problem | in, shown, cleared | top right, `--surface-3`, status colour edge, text not colour alone; never over the current card or Start Listening (S-11; per T-33 spec) | none today |
| Console (*new*) | one line | empty, typing, running, answered, refused | labelled text field + one answer line; fixed command list, never a shell (S-03; per T-35 spec) | none today |
| Status box | grey / amber / green / red | sentence changes only | light 24 px (18 px on Simple), sentence `--fs-status`, no motion | `.s-status` |
| Check band | Checking / Ready / Not ready | the three only | `--surface` (Checking) · `--ok` + `--on-status` (Ready) · `--danger` + `--on-danger` (Not ready); `--fs-title` 700 | `.h-top` |
| Check row | green / amber / red / checking | link inside (What to do, Refresh from FreeShow) | dot 14 px with `role=img` label, name 96 px column, sentence; grey only while checking | `.h-rows li` |
| Chip | ok / warn / idle / danger | — | symbol + words; dark text on ok and warn | `.run-badge` |
| Card (overlay) | Resume, suggestion, Off confirm, Set-up, Call for help, diagnostic | open, closed | `--surface-3` on `--scrim`, `--shadow-overlay` (V19B234-06), `role=dialog`, focus trapped, pages behind inert | `.run-overlay .card`, `.fr-card`, `.modal` |
| Field | text, number, select, password | default, focus, error, disabled | `--surface-2`, `--border-strong`, 44 px, label above (never placeholder only) | — |
| Disclosure | Detection, For the tech lead, Hymnary, Planning Center | open, closed | a 44 px button or `summary` with ▸ / ▾ and `aria-expanded` | `<details>` |
| Key list | full, compact | — | `<dl>`: `<kbd>` term, action; `--fs-body` | `showShortcutHelp` toast (main.js:1657-1668) |
| Working mark | inline (16 px tall), band (20 px tall) | hidden, showing, still (reduced motion or past 30 s) | § 4 | none today |
| Toast | info, error | in, out | `--surface-3`, `--shadow-overlay`, 16 px; never over STOP, Start Listening or a page link (V19B234-08). A notice that needs attention is a flag, not a toast | `.toast` |

## Designing the working animation

The founder asked for "a clean animation style similar to the loading for Discord but in our own css animation"
(2026-12-05 05:05). This section takes the feel (calm, rounded, a little playful, quick to read) and nothing else.
It copies none of Discord's assets, shapes or timings: no logo video, no pair of folding squares, no three bouncing
dots, no spinning ring arc. The shape comes from what voxxa does: it listens.

### The mark

Four rounded pills, side by side, like a small sound meter at rest. Each pill rises and settles in turn.

| Property | Inline mark | Band mark |
|---|---|---|
| Box | 16 × 16 px | 20 × 20 px |
| Pills | 4, each 3 × 16 px (band: 4 × 20 px), `--r-pill`, gap 1 px (band: 1.33 px), `--accent` | same, scaled |
| At rest | `transform: scaleY(0.45)`, `opacity: 0.6`, `transform-origin: 50% 50%` | same |
| One cycle | 0 % scaleY 0.45 / opacity 0.6 → 50 % scaleY 1 / opacity 1 → 100 % back, over `--dur-loop`, `--ease-calm`, infinite | same |
| Stagger | pill *n* starts `n × --stagger` later (0, 140, 280, 420 ms) | same |
| Show | the element mounts with `opacity: 0`; after `--dur-slow` (300 ms) it fades to 1 over `--dur-base`, `--ease-out` | same |
| Hide | removed when the wait ends; no exit animation (the result replaces it in the same place) | same |
| Animated properties | `transform` and `opacity` only (compositor; no layout, no paint) | same |
| Accessible name | `role=img aria-label="Working"` on the box; the line beside it carries the meaning | same |

Why these numbers. 1,100 ms with a 140 ms stagger gives a slow wave that crosses the four pills in 420 ms and rests,
which reads as "calm, working" rather than "alarm". The 0.45 floor keeps every pill visible, so the mark never looks
empty. Nothing moves before 300 ms, so a fast wait shows nothing (US-15).

### Reduced motion

When `prefers-reduced-motion: reduce` matches (Windows "Show animations in Windows" off), the pills stand still at
scaleY 0.5, 0.9, 0.65, 0.8 with opacity 1: a still meter. The line beside it is the same. The global rule
(main.css:29) already zeroes durations; the mark adds its own still heights so it does not freeze at its first
keyframe, where all four pills would look equal and flat.

### The waits that show it

Every wait has one line beside the mark. The line says what voxxa is doing, in the first person (FA-110). At 10 s the
line changes to say what is slow and what happens next. At 30 s the mark stops moving (it becomes the still mark) and
the line says what failed and how to fix it (US-15: "a wait never animates for more than 30 s without a result").

| ID | Wait | Where | Line under 10 s | Line at 10 s | At 30 s (still mark) |
|---|---|---|---|---|---|
| W1 | Model loads at launch | S-01 under the header; S-03 status box | "Getting my voice model ready…" | "Still loading the voice model. The first start after a restart takes longer." | "The voice model hasn't loaded. Open the Models tab and press Use on Tiny, or restart voxxa." |
| W2 | Refresh from FreeShow | S-02 Songs row (replaces the link while it runs); S-01 song strip | "Reading the set from FreeShow…" | "FreeShow is slow to answer. I'll keep trying for 20 s." | "FreeShow didn't answer. Check that FreeShow is open, then press Refresh from FreeShow." |
| W3 | The check runs | S-02 band | "Checking…" | — (the check fails at 10 s, US-13) | — |
| W4 | Today's set at launch (V22, `firstrun.js:90-92`) | S-01 song strip | "Loading today's set from FreeShow…" | as W2 | "I couldn't read today's set. Press Refresh from FreeShow." |
| W5 | Finding the presentation app | S-06 step 2; S-09 Auto-detect | "Looking for ProPresenter, FreeShow, OpenLP, OpenSong and WorshipTools Presenter…" (firstrun.js:125, kept) | "Still looking. Some apps take a few seconds to answer on the network." | "I found no presentation app. I'll press the arrow keys instead, so keep your presentation app in front." |
| W6 | Getting the help files ready | S-07 | "Getting the files ready…" (help.js:50, kept) | — | "I couldn't get the files ready. Press Cancel, then Call for help again." |
| W7 | Connect | S-09 Connect button | "Connecting…" (in the button) | — | "I couldn't connect. Check the host and port, then press Connect." |

A model download (S-06 step 3, S-08) keeps its progress bar: a known amount uses a determinate bar, not the mark.

### Motion Pass, per use

| Use | Job | Frequency tier | Duration and easing | Interruptible | Reduce Motion | If removed |
|---|---|---|---|---|---|---|
| W1 model load | orientation: "alive, not frozen" | rare (once per launch) | loop `--dur-loop`, `--ease-calm`; show after 300 ms | yes: the result replaces it | still mark + same line | the line still tells; nothing is lost but reassurance |
| W2 / W4 FreeShow read | orientation | occasional (a few per service) | as W1 | yes | as W1 | as W1 |
| W3 check | orientation, and it stops a double press | occasional | as W1, band size | yes (Back) | as W1 | the "Checking…" rows still tell |
| W5 discovery | orientation | rare | as W1 | yes (Skip, Back) | as W1 | as W1 |
| W6 help files | orientation | rare | as W1 | yes (Cancel) | as W1 | as W1 |
| W7 connect | feedback inside the pressed button | rare | as W1, inline | no (it ends in ≤ 30 s) | as W1 | as W1 |
| Toast in / out (kept) | feedback | occasional | `--dur-base` `--ease-out` in, `--dur-slow` `--ease-in` out | yes | 0 s | none |
| Edit hint fade (kept) | feedback | many times | `--dur-fast` | yes | 0 s | none |

The constant tier gets no motion: the status light, the status word, the check rows, the stage strip, the badge. Only one
mark moves per screen at a time. If a second wait starts on the same screen, the first mark's line names both
("Reading the set from FreeShow and checking…").

## Reading the screens

| S-id | Screen | V19a id | Stories |
|---|---|---|---|
| S-01 | Simple: the main interface, Slides tab | S-04 | US-10, US-12, US-14, US-15, US-16, US-17, US-19, US-27, US-75, US-76, US-77 |
| S-02 | The check | S-11 | US-13, US-14, US-15, US-74 |
| S-03 | Advanced mode: the main interface with the hotkeys and a command console | S-01 | US-11, US-12, US-14, US-77 |
| S-04 | STOP, Manual and the cards that remain (Resume, suggestion, Off confirm) | S-10 | US-71, US-72, US-75, US-77 |
| S-05 | The stage window | S-08 | US-72, US-75, US-76 |
| S-06 | Set-up (was the first-run guide) | S-02 | US-10, US-47 |
| S-07 | Call for help, opened from Settings | S-03 | US-10, US-62 |
| S-08 | Models tab | S-05 | US-15, US-21 |
| S-09 | Settings tab (presentation app, audio, recognition, privacy, updates, HTTP API, diagnostics, Call for help) | S-06, S-07 | US-14, US-46, US-71, US-84 |
| S-10 | The tray menu and its icon | S-09 | US-14, US-18 |
| S-11 | The top-right flags (*new*) | none | US-19, US-75, US-76, US-77 |

Every screen lists all eight states: default, loading, empty, no results, error, offline (here: FreeShow or the
presentation app not answering, since voxxa uses no internet in a service), partial, success. "N/A" carries its reason.

### S-01 Simple (the main interface, Slides tab)

**Purpose.** See the song, the current and next slide, and what voxxa hears; start listening, and take the slides back.
voxxa opens on this page (FD-39).
**Primary action.** "Start Listening" (the pill between ◀ and ▶), which runs the check (S-02) inline. While listening,
STOP (FD-33); its place is per T-07 spec. Whenever voxxa is not listening, Start Listening sits between ◀ and ▶ (FD-44).
**Stories.** US-10 (opens first, every launch), US-12 (one key map), US-14 (start through the check), US-15 (waits),
US-16 (fits 420 × 600), US-17 (status words), US-19 (flags, S-11), US-27 (one-song position), US-75 and US-77 (Manual),
US-76 (lost connection).

**Layout, top to bottom (420 × 600, dark theme).** This is the founder's screen of 2026-12-05 16:07 UTC (MAIN_INT.png),
which `07-founder-decisions.md` FD-39 describes in words. The pack never reproduces the picture: its slide cards show
licensed lyrics.
1. Header: the voxxa mark and wordmark; the status pill (green "Ready" in the founder's screen; the status words of US-17
   while listening); two text links on the right, "Set-up" (S-06, FD-40) and "Advanced mode" (S-03, FD-41). Flags (S-11)
   show at the top right, under the header (exact place per T-33 spec).
2. Tabs: Slides (selected, `--accent` fill) · Models · Settings.
3. Set line: "N songs · starting <first song title>", with an "Export" link on the right.
4. Song chips: one rounded chip per song, in one row that scrolls sideways; the current song's chip is filled `--accent`.
5. CURRENT SLIDE card: small-caps label, the slide text large (≥ 18 px, US-16), `--accent` outline.
6. NEXT SLIDE card: small-caps label, smaller text in `--text-dim`, no accent.
7. Position row: "n / N" across the whole set (the founder's screen reads "1 / 68"; FD-36) with a thin progress bar.
8. Hearing row: "Hearing:", the meter, and "No audio source detected yet" until a voice is heard; a new session shows
   it again (FD-28). The founder's screen shows "Hearing: Waiting for audio…", which is today's text; T-07 carries the
   change on the main interface (T-07 spec, b252f1f).
9. Control row: round ◀ (back one), the wide pill "Start Listening" with the mic glyph (primary, `--accent` outline),
   round ▶ (next).
10. Second row: Blank · Stage · ? (help).

Not on this page any more: Call for help (now in Settings, S-09; FD-34), HOLD (FD-33), the page name in the header (the
founder's screen shows none). The old live block and the Detection toggle are not in the founder's screen; whether they
stay, and where, is per T-07 spec.

The Slides column scrolls inside the tab when its content is taller than the window; the header, tabs and flags stay put.

| State | What shows (real copy) |
|---|---|
| Default (songs loaded, not listening) | The pill shows the last check's answer, green "Ready" or red "Not ready"; before any check, per T-07 spec. "Start Listening" between ◀ and ▶. The cards show the first slide and the next; position "1 / N"; "Hearing: Waiting for audio…". |
| Loading (W1, W4) | Under the header: working mark + "Getting my voice model ready…" or "Loading today's set from FreeShow…". Start Listening stays enabled: the check reports what is missing. |
| Empty (no songs) | The loader: "Load songs to get started", "Choose files", the file types line, "Or search Hymnary.org…". The Planning Center import is in Set-up (S-06, FD-40). Start Listening is enabled and the check says "Not ready: load today's plan on the Slides tab." |
| No results | Hymnary search with no hit: "I found no public-domain hymn for that search. Try the first line or another title." |
| Error | A start refused by the backend: toast "I couldn't start listening: <reason>. Press Start Listening to try again." The mic lost while listening (main.js:853): voxxa goes to Manual and a flag (S-11) reads "I can't hear the mic. Check the cable, then press Start Listening." |
| Offline (FreeShow closed) | Not listening: Start Listening → check → "Not ready: open FreeShow, then press Check again." While listening: within 2 s voxxa sends nothing, goes to Manual, and the flag "Lost connection to FreeShow" explains why (S-11; US-76, FD-42). voxxa never starts again by itself (T-37). This replaces today's "FreeShow not found. I can't change slides." (simple/logic.js:31). |
| Partial (an automatic hold) | Status "Holding (no signal)" or "Holding (interpreting signal)" (US-17, FD-35; which reason maps to which word is per T-09 spec), with the hold's sentence where T-07 spec puts it, e.g. "I'm running slow. Holding slide 3 of 7 until I catch up." |
| Success (following) | Status "Following"; the current song's chip filled; the position row moves with each slide. |
| Listening, no song placed yet | Status "Listening". |
| Manual (STOP, a hand move, a lost connection, a refused move; US-77) | Status "Manual"; a flag says you are driving and offers Start Listening (copy per T-33 spec); "Start Listening" between ◀ and ▶. Nothing on the page is covered. |

**States and interactions.**

| Element | Interaction | Behaviour |
|---|---|---|
| Start Listening pill | click, Enter, the tray's start item, the Stream Deck's start listening | opens S-02 inline (US-14); never calls `start_listening` directly (today main.js:725-727 does) |
| STOP | click, F20 | within 100 ms voxxa sends no move and goes to Manual (US-71); its place is per T-07 spec |
| ◀, ▶, Blank | click, F13, F14, ←, →, N, P, B or . | the move, then Manual (US-77) |
| Space, F15 | keydown | nothing (FD-04, FD-33); today main.js:1623 starts listening |
| S, ? | keydown | stage, the key list (Advanced mode's list, as a card) |
| "Set-up" link | click | opens S-06 (FD-40) |
| "Advanced mode" link | click | shows S-03; listening, the log and FreeShow are untouched (US-11) |
| Song chip | click | jumps to that song's first slide; while listening, that is a hand move, so Manual (US-77) |
| Export link | click | as today; T-07 spec confirms |

**Sizes.** 420 × 600: the header on one line; with a 5-song set nothing clips. 200 % (210 × 300): the header wraps the
two links to a second line; the chip row scrolls sideways; ◀ Start Listening ▶ stays on one row (US-16); the Slides
column scrolls.

**Edge cases.** A 40-character song title wraps in its chip (two lines max, then ellipsis). A set of 12 songs: the chip
row scrolls sideways and keeps the current chip in view (per T-07 spec), as the founder's screen shows (FD-39). A slide of 3 lines at 18 px fits the
current card at 420 px. Switching tabs while listening keeps the status pill and the flags on every tab.

**Motion.** W1, W4 marks only. No pulse on the pill (V19a § 7 removed it). Meter bars move with `transform: scaleX` only.
Flags as S-11.

**Accessibility.** Focus order: Set-up → Advanced mode → tabs → Export → chips → ◀ → Start Listening → ▶ → Blank →
Stage → ?. Flags are reachable by Tab after the header and never take focus by themselves (S-11). The status pill is
`role=status`. Accessible names for the pill and STOP are per T-07 spec.

**Law Pass.** One primary action (Start Listening; while listening, STOP). Proximity and Fitts: Start Listening sits
between ◀ and ▶, so after a hand move one press hands back (FD-44). Hick: starting is one button; the check decides.
Jakob: green, amber and red mean what they mean on every other screen. Peak-end: after Start Listening, the last thing
is "Following". Trade-off: the founder's screen leaves no room for the old live block; the status word and the flags
carry what it said, and T-07 spec must show that at 420 × 600.

### S-02 The check

**Purpose.** Answer "can I start now?" with one of two verdicts.
**Primary action.** "Start Listening".
**Stories.** US-13, US-14, US-15 (W3), US-74 (silent input).

**Where it shows (D4).** Inline: on S-01 and in Advanced mode (S-03) it takes the Slides column's place under the
tabs. The header, tabs and page link stay reachable, so the operator is never stuck in an
overlay (P3). The rest of the page is inert while the check runs, except the header.

**Layout.** Band (verdict), five rows, "For the tech lead" (closed), then Start Listening and Check again side by side, then
a full-width "Back to the main screen".

**The verdict (D2).** Exactly two answers after a result.
- **Ready** (green band): no blocking row is red (FD-06). Every other row stays listed with its colour and sentence;
  the band never turns amber and never says "with a note".
- **Not ready: <the one thing to do>** (red band): at least one blocking row is red. The fix comes from the first
  blocking red row in row order (Slides app, Songs, Sound when the mic delivers pure silence).
- **Start Listening** is enabled on Ready and disabled on Not ready. It has two states and never reads "anyway" (founder,
  2026-12-05 04:58). A red row that does not block (the key test, Log, a quiet but live mic) shows under Ready, so the
  operator can still start (PRD US-13).
- A Ready answer stays valid for 60 s if nothing changed (no load, no Refresh, no reconnect): Start then starts
  without re-running (US-14).

**Rows and copy.** Five rows. Practice is never a row (D3). The sentences keep the FA-110 approved wording except
where marked *new* (the founder approves those) or *reworded* (a place name that changed with the page names).

| Row | Green | Amber (Ready stays) | Red (Not ready: …) |
|---|---|---|---|
| Sound | "Hearing the singers' mic loud and clear." | "The mic is quiet. Ask the sound desk to turn up my feed." · "There's a hum on the line. I may be late on soft starts." | "I can't hear the mic. Check the cable, then press Check again." → "check the mic cable, then press Check again." · *new* (US-74) "I hear nothing from <device>. Check Windows Sound: turn off Voice Clarity and audio enhancements." → "turn off Voice Clarity in Windows Sound." |
| Slides app | "FreeShow is open and answering." · "Presenter is open. Keep it in front all service." | — | "FreeShow isn't answering. Open it, then press Check again." → "open FreeShow, then press Check again." · "Presenter is running as administrator, so my keys can't reach it. Restart it the normal way." → "restart Presenter the normal way." · *reworded* "I'm set to press keys, but you set up FreeShow. Connect FreeShow in Settings." → "connect FreeShow in Settings." |
| Songs | *new* "5 songs loaded for today." (codes 0, 1, 5) | *reworded* "This looks like last week's plan. Check the date on the Slides tab." | *reworded* "No songs loaded yet. Load today's plan on the Slides tab." → "load today's plan on the Slides tab." · *new* (V17A-19) "I can't find 2 of your songs in FreeShow. Make each title in FreeShow match the plan, then press Refresh from FreeShow." · "FreeShow changed 1 song since I built the set." + link "Refresh from FreeShow" → "press Refresh from FreeShow." · "3 slides are longer than 3 lines, so I'd fall behind on them. Run the formatter in FreeShow, then press Refresh from FreeShow." |
| Key test | Amendment 1: HOLD is gone (FD-33), so this row tests STOP (F20) in its place, or goes; per T-04 spec. Today: "HOLD works." | Today: "Press HOLD once now." | Today: "HOLD didn't come through. Use the on-screen button today and tell the tech lead." |
| Log | "I can save my log." | — | "I can't save my log (disk full?). I'll still follow. Tell the tech lead." → "tell the tech lead I can't save my log." |

A code the page doesn't know: amber "I couldn't check <the mic / the slides app / the songs / the STOP key / my log>.
Press Check again." It is never grey once a result arrived.

**For the tech lead** (closed by default; information, never in the verdict): the backend's hidden rows as
"Remote session: no.", "VRAM MiB: 0." and so on; "Last rehearsal: 3 days ago." or "No rehearsal on record."; "Rehearsed:
3 of 5 songs."; "FreeShow answers on the network, not just this PC." (Slides app code 2, today an amber row,
health/logic.js:52); "My passes take 7.9 s on this PC." (with "I'll be late. Close other apps, or pick the tiny model."
when over the slow line). The words "I'll suggest" are gone: the practice feature is not built.

| State | Band | Rows | Buttons |
|---|---|---|---|
| Default (result, all green) | green "Ready" | 5 green | "Start Listening" (enabled), "Check again" |
| Loading (W3) | `--surface` band: band mark + "Checking…" | 5 rows: idle dot, name, "Checking…" | Start disabled (no double press, US-13); Check again disabled |
| Empty (no songs) | red "Not ready: load today's plan on the Slides tab." | Songs red | Start disabled |
| No results | N/A: the check has no search | | |
| Error (the check can't run, or 10 s pass) | red "Not ready: press Check again." | one red row "I couldn't run the check. Press Check again." | Start disabled; Check again enabled |
| Offline (FreeShow closed) | red "Not ready: open FreeShow, then press Check again." | Slides app red; Songs "Checking…" turns to "I couldn't check the songs. Press Check again." (amber) | Start disabled |
| Partial (amber only) | green "Ready" | e.g. the key test amber (copy per T-04 spec) | "Start Listening" enabled |
| Partial (a non-blocking red) | green "Ready" | e.g. Log red with its sentence | "Start Listening" (enabled) |
| Error (the mic delivers pure silence, FD-06) | red "Not ready: check the mic cable, then press Check again." | Sound red | Start disabled |
| Success | Start Listening → the check closes, listening starts, the status reads "Listening", then "Following" | | |
| From the Check link while listening (its place per T-07 spec) | as above | as above | Start hidden; "Back to the main screen" only |

**Interactions.** Check again re-runs (rows return to "Checking…"; the old verdict is cleared first, so a verdict never
paints over stale or empty rows: seris.png). Esc = Back to the main screen. Back leaves listening off and releases the
keys bound for the key test. Pressing STOP while the check is open closes it; nothing starts.

**Sizes.** 420 × 600: band, five rows (one or two lines each), tech lead summary, buttons: fits without scrolling when
every row is one line; scrolls inside the region otherwise, buttons last. 200 %: row names go above their sentences
(the 96 px column drops); the two buttons stack; "Back to the main screen" stays full width.

**Edge cases.** The key test press arrives while "Checking…": the row turns green when the answer lands. Five red rows:
the band names only the first; each row carries its own fix. A device name of 60 characters in the US-74 row wraps.
Refresh from FreeShow runs W2 inside the Songs row, then re-runs the check.

**Motion.** W3 band mark while checking; W2 inline mark in the Songs row during Refresh. Rows and band change
instantly (constant tier).

**Accessibility.** The region is `section aria-label="Check"`. The band text is `role=status aria-live=polite`, so a
screen reader hears "Checking…", then "Ready" or "Not ready: …" once. Each dot: `role=img`, label "ok", "needs you",
"a problem" or "checking". Focus moves to the band when the check opens; order: row links → For the tech lead → Start
Songs → Check again → Back to the main screen.

**Law Pass.** One decision with two answers (Hick). Peak-end: the last word is "Ready" or the one fix. Tesler: the
tech lead's numbers exist but are folded. Recognition over recall: every red row says where to fix it ("on the Slides
tab", "in Settings"), not "in Advanced mode". Fitts: Start Listening is the first and largest action. Trade-off: amber rows
under a green band could read as "Ready, with a note" again; the band never mentions them, and each amber row names
its own step, so the operator can act or ignore it.

### S-03 Advanced mode (the main interface, with the hotkeys and a command console)

**Purpose.** The main interface with the keys laid out and a small console for voxxa's own commands, for the operator
who drives by keyboard or pedal and the tech lead who fixes things without leaving the window (FD-41: "basically this
interface but hotkeys laid out, and a small terminal space to send cli commands to voxxa in order to reset, detect a
different audio source, etc.").
**Primary action.** As S-01: Start Listening; while listening, STOP.
**Stories.** US-11, US-12, US-14, US-77.

**Layout.** S-01 from top to bottom, with the header link reading "Simple mode" in place of "Advanced mode", plus two
blocks whose place is per T-35 spec: the key list and the console. Today's one-column page (`#simple`,
simple.js:16-30) retires (FD-41 reading); what still serves from it, such as the key list, moves here. Until it retires, its
status row reads "No audio source detected yet." (amber, with the mic runbook) in every following state while no voice has been
heard this session: singing, between verses and the blank hold (T-06, FD-28; built 2026-12-07, `src/simple/logic.js`).

**Key list** (US-11, US-12; keys from `presenters/hotkeys.rs`; exact text per T-35 spec):

```
Slide keys
From a pedal, whatever window is in front, while listening:
  F13  Next          F14  Back one
  F20  STOP
In this window:
  →  or N   Next     ←  or P   Back
  B  or .   Blank    S  Stage    ?  this list
A slide key hands the slides to you (Manual). Start Listening hands them back.
```

F15 and Space are not listed: they do nothing (FD-04, FD-33). The Stream Deck sends no keys; its four buttons go
through voxxa's HTTP API (FD-30, FD-43; S-09's HTTP API line).

**Console.** One labelled text field and one answer line under it. It takes only voxxa's own commands from a fixed list,
never a system shell, and writes every command it runs to the session log (FD-41, orchestrator call). The founder
named two: reset, and detect a different audio source. The founder approved the list on 2026-12-05 at 20:35 UTC: help,
status, audio (list the inputs, or pick one), reconnect, reset, clear, off. `reset` stops listening and reloads the set
from FreeShow, and is refused while voxxa is following. The answers, and what each other command may do while
listening, are per T-35 spec. `help` lists the others.

| State | What shows |
|---|---|
| Default | as S-01 Default, plus the key list and an empty console |
| Loading | as S-01; a command that takes over 300 ms shows the working mark in the answer line |
| Empty (no songs) | as S-01 |
| No results (a command not on the list) | one answer line saying voxxa doesn't know that command and how to see the list (copy per T-35 spec); nothing runs |
| Error (a known command fails) | one answer line naming what failed and what to do (per T-35 spec) |
| Offline (FreeShow closed) | as S-01, with the flag (S-11) |
| Partial | as S-01 |
| Success (a command ran) | one answer line saying what changed. After "detect a different audio source", the input it found; an input change also raises the flag "Audio input source changed" (S-11, FD-29) |

**Interactions.** "Simple mode" shows S-01 with the same song and slide. In the console, Enter runs the line; every
key typed goes to the field, so no slide moves (US-12); Esc leaves the console and returns focus to the page.

**Sizes.** 420 × 600: the key list (two columns) and the console sit below the control rows, and the Slides column
scrolls. 200 %: the key list becomes one column; the console keeps its full width.

**Edge cases.** A church with no pedal: the key list still shows the F-keys; its first line says when they apply. A
pasted multi-line text in the console runs nothing until Enter, and runs only a line on the list.

**Motion.** W1 only. **Accessibility.** The console is a text field with a visible `label`; its answers go to a
`role=status aria-live=polite` line. The key list is a `dl`; each `kbd` has its action as its description. Focus: as
S-01, then the key list, then the console. **Law Pass.** Recognition over recall: the keys are on screen. Jakob: the same
keys do the same thing on S-01 (US-12). Tesler: the console carries the tech lead's tools without adding buttons to
S-01. Trade-off: a console invites typing anything; the fixed list and the no-shell rule keep it safe.

### S-04 STOP, Manual and the cards that remain

**Purpose.** While listening, give STOP at once; after STOP or any hand move, make it plain that the user is driving
(FD-33, FD-44). The Run card's HOLD goes (FD-33).
**Primary action.** STOP (F20) while listening; Start Listening in Manual.
**Stories.** US-71, US-72, US-75, US-77.

| State | Status word | What shows |
|---|---|---|
| Following | "Following" | as S-01 Success; STOP in its place (per T-07 spec) |
| Listening, no song yet | "Listening" | "Listening. Waiting for a song from the list." |
| An automatic hold | "Holding (no signal)" or "Holding (interpreting signal)" | the hold's sentence; the hold clears itself when its cause clears (US-72) |
| Error (a refused move, FA-102) | "Manual" | a flag names the refusal, e.g. "FreeShow didn't take the last slide change: <reason>. You're driving." (copy per T-33 spec) |
| Offline (the app lost) | "Manual" | the lost-connection flag (S-11) |
| Manual (STOP or a hand move) | "Manual" | a flag says you are driving; Start Listening between ◀ and ▶ |
| Resume card (after a restart, US-44) | "Manual" | voxxa reopens in Manual (FD-12) and moves nothing until Start Listening; whether the card stays is per T-20 spec |
| Suggestion card | | "<song> is next (song 2 of 5). Put it live?" (run/logic.js:17); no change in Milestone 3: T-34 (9acc8b0) leaves it as it is. Whether it stays once the set is matched as one song (FD-36): revisit after shadow-Sunday data (orchestrator, 2026-12-05) |
| Off confirm | | "I heard singing in the last 5 minutes. Turn me off?"; whether it stays now that STOP hands back in one press is per T-03 spec |

**Retired by amendment 1.** HOLD as a control (its button, F15, Space), its sentence "Holding slide 3 of 7. Press HOLD
again when you want me to move.", the "‖ holding" chip for a pressed HOLD, and the red strip "Stopped. You're driving
for the rest of the service. I'll keep listening and logging." (US-75). In Manual voxxa keeps listening, aligning and
logging: the mic and the session log stay open, so Start Listening hands back within the 1 s goal (settled 2026-12-05).

**Fixes carried here.** The Check link gets 44 px and no extra width (V19B234-02). One button base (V19B234-03). `kbd`
scoped to the buttons that show it (V19B234-04). Overlay cards get `--shadow-overlay` (V19B234-06) and cover the whole
window (`position: fixed`).

**Sizes.** STOP is at least 56 px tall; at 200 % it keeps the full width of its row. **Motion.** None (constant tier).
**Accessibility.** STOP is a plain button, not a toggle; "Manual" is announced once through the status `role=status`.
The cards are `role=dialog`, focus trapped, the window inert behind them. **Law Pass.** One control to stop (Hick). STOP
is the largest live control (Fitts). Start Listening beside ◀ and ▶ (proximity, FD-44).

### S-05 The stage window

**Purpose.** A second-screen display for the band: now, next, and whether voxxa is following.
**Primary action.** None (a display).
**Stories.** US-72 (holds), US-75 and US-76 (Manual).

| State | What shows |
|---|---|
| Default | strip "▶ voxxa following" (FD-35's "Following"; strip text per T-09 spec), song, NOW text (large), NEXT text, "3 / 7". With T-34, NEXT at a song's last slide shows the next song's first line, as the main window's NEXT card already does; the song name and "3 / 7" stay per song until the crossing (T-34 spec § 10; FD-47, answered 2026-12-05 20:35 UTC) |
| Loading | N/A: events only; before the first event the page reads "Waiting…" (stage.html:19) |
| Empty | NOW "—", NEXT "(End of song)"; with T-34, "(End of song)" shows only at the last slide of the set |
| No results | N/A |
| Error | N/A: the stage shows no errors; a refused move shows Manual ("✋ You're driving" today) |
| Offline (FreeShow lost while following) | Manual (US-76, FD-42), replacing the earlier "‖ holding: offline"; when listening is off the strip shows Manual too |
| Partial (a hold) | "Holding", with no parenthetical, for both automatic holds (FD-35 shortened to keep V21-08's limit; orchestrator call, which stands, 2026-12-05 20:35 UTC). No strip for a pressed HOLD: HOLD is gone (FD-33) |
| Success | "▶ voxxa following" |

**The state label** (the chip beside the song; T-06 § 7, FD-35; built 2026-12-07) shows FD-35's full words, apart from the
strip: "Listening"; "Following" while singing with a voice heard; "Holding (no signal)" while singing with nothing heard yet,
between verses, and in the blank hold with nothing heard; "Holding (interpreting signal)" in the blank hold after talking. It
replaces "Singing", "Waiting for the next verse", "Hearing talking, not a song" and "Hearing nothing yet". At 200 % in the stage's
520 × 480 the longest label wraps inside its chip (e2e).

**Sizes.** The stage window opens at 520 × 480 (its own size); at 200 % the words must fit the `nowrap` strip.
V21-08's constraint is 6–10 characters a word; "Holding (interpreting signal)" is 29, so the strip shows "Holding" while
S-01 and S-03 show the full words. **Motion.** None (V19a removed the BLANK
blink). **Accessibility.** The strip is text, not colour alone. **Law Pass.** One glance, one meaning; the state is the
largest line after the slide text (V19a S-08 finding: today the 12 px pill beside 28 px text is the weakest read).

### S-06 Set-up (was the first-run guide)

**Purpose.** Go back to the first menu: choose Songs (Songs + Scripture stays disabled), import from Planning Center, and
confirm the presentation software and the audio input voxxa detected, with a way to change either (FD-40). On a fresh
profile it opens over S-01 (US-10).
**Primary action.** Confirm both detected items and go back to S-01 (per T-36 spec).
**Stories.** US-10, US-47.

**Layout.** Order and copy per T-36 spec. The lines below are proposals in the FA-110 voice.
- The first menu: Songs · Songs + Scripture (disabled, "Scripture comes in a later update").
- "Import from Planning Center": uses the saved pair (`voxxa.pcoForm`, US-40) and never asks for it again. The
  one-time pairing lives in Settings (S-09), not here (FD-18, answered 2026-12-05 20:35 UTC).
- "Presentation software: FreeShow on this computer. Is that right?" with Yes and Change.
- "Audio input: <device>. Is that right?" with Yes and Change.

What stays of today's four steps (firstrun.js:10-15: "Which microphone?", "Find your presentation app", "Get the voice
model", "20-second test") is per T-36 spec.

| State | What shows |
|---|---|
| Default | the first menu, the import, the two "Is that right?" lines |
| Loading | W5 while voxxa looks for the presentation app; W1 while a model loads; W2 during an import |
| Empty | no app found: "I found no presentation app on this computer or network. Pick yours from the list." · no input found: "I found no microphone. Plug one in, then press Change." (copy per T-36 spec) |
| No results | = Empty for detection |
| Error | the import fails: one line naming what failed and what to do; the saved pair stays (per T-36 spec) |
| Offline | Planning Center unreachable: as Error; nothing is asked again |
| Partial | one item confirmed, the other not: the unconfirmed line keeps its question |
| Success | both confirmed: back to S-01. A change voids Ready, so the next Start Listening runs the full check (FD-31); an input change raises "Audio input source changed" (S-11, FD-29) |

**Fixes carried here.** The window is inert behind Set-up, not only `#simple` (V19B234-10). If the 20-second test stays,
V19B234-14 and V19B234-17 apply to it. **Motion.** W1, W2, W5. **Accessibility.** `role=dialog`, focus trapped; Esc
returns to S-01 except on a first run. **Law Pass.** One question per line ("Is that right?"). Recognition over recall:
voxxa shows what it found, so nobody has to know the device name.

### S-07 Call for help

**Purpose.** Save a zip of the logs for the tech lead, with nothing sent. Opened from Settings (S-09), off the main
interface (FD-34: "it doesn't need to be at the bottom of the main interface. Add it into settings"). Support
documentation, written with the release that ships the move (FD-45), says where to find it.
**Primary action.** "Save to Desktop".

| State | What shows (help.js:9-80, reworded to first person) |
|---|---|
| Default | "Call for help", the file list, "Include the last 2 minutes of words the app heard" (checked), Cancel, Save to Desktop |
| Loading | W6 "Getting the files ready…"; "Saving…" |
| Empty | "I found no record of words I heard, so there is no words file." |
| No results | N/A |
| Error | "I couldn't get the files ready: <reason>. Press Cancel, then Call for help again." · "I couldn't save the file: <reason>. Check that the Desktop has space, then press Save to Desktop again." |
| Offline | N/A: nothing is sent |
| Partial | words left out (box unchecked): the words file leaves the list |
| Success | "Saved <path>. Send that file to your tech lead." (+ "Its folder is open." or "I couldn't open its folder.") |

**Fixes carried here.** Webview errors reach the saved log (V19B234-13: one hook, so the help zip carries them).
**Motion.** W6. **Accessibility.** Dialog, focus trapped, the window inert. **Law Pass.** One primary; Cancel is a link.

### S-08 Models tab

**Purpose.** Download a voice model and choose the one in use. **Primary action.** "Download" (or "Use").

| State | What shows |
|---|---|
| Default | "Voice models", the line "Download a model to enable speech recognition. Larger models are more accurate but slower.", one row per model: name, size, status ("In use", "Downloaded", "Not downloaded"), button |
| Loading | download: the row's progress bar with "34 %"; Use: W1 inline in the button, "Loading…" |
| Empty | none downloaded: every row "Not downloaded"; S-01 and S-03 say "Download the voice model on the Models tab…" |
| No results | N/A |
| Error | *reworded* "The download stopped: <reason>. Press Download to try again." · "I couldn't load the model: <reason>. Press Use again, or pick Tiny." |
| Offline | no internet: the download error above |
| Partial | downloaded, not in use: "Use" |
| Success | "In use" (disabled button) |

**Fixes carried here.** Buttons are 44 px (V19a C-05). **Motion.** W1 for Use; a determinate bar for downloads.
**Accessibility.** Each row's button names its model ("Download Tiny"). **Law Pass.** One primary per row.

### S-09 Settings tab

**Purpose.** Set the presentation app, audio input, recognition, privacy, updates, the local HTTP API, diagnostics.
**Primary action.** "Connect" (presentation app). Each group is a `--surface` box with a 17 px heading.

| State | What shows |
|---|---|
| Default | groups: Presentation app (select, its fields, Connect, Auto-detect, status "Not connected" / "Connected: FreeShow"), Audio device, Voice model in use, Language, Similarity threshold, Advance margin, Voice activity detection, Smart blanking, Privacy, Updates, Local HTTP API, Diagnostics, Call for help (opens S-07; FD-34; its place in the list per T-07 spec). Changing the audio device raises the flag "Audio input source changed" (S-11, FD-29). |
| Loading | W7 in Connect ("Connecting…"), W5 under Auto-detect; Updates "Checking for updates…" |
| Empty | the device list holds "Default" only |
| No results | Auto-detect finds nothing: "I found no presentation app on this computer or network. Pick yours from the list and enter its port." |
| Error | *reworded* "I couldn't connect to FreeShow at <host>:<port>: <reason>. Check that FreeShow is open and its API is on, then press Connect." (today "Failed: <err>", V19a S6). While listening, Connect is refused with "I'm following right now. Press STOP, then connect." (copy per T-03 spec). After a reconnect voxxa stays in Manual (FD-02, US-76). |
| Offline | the app not answering: as error; Updates with no internet: "I couldn't reach the update server. Check the internet connection, then press Check for updates." |
| Partial | a password form not reconnected after restart: "Enter the password again, then press Connect." |
| Success | "Connected: FreeShow on this computer." |

**Fixes carried here.** The diagnostic modal traps focus and closes on Esc, both pages inert (V19B234-09). The HTTP API
line lists `/listen/start` as "runs the check and starts on Ready; a Ready under a minute old starts at once" (D6, FD-03; API-47 in 05), and the
four Stream Deck buttons: next, previous, blank, start listening (FD-30; API-41, API-42, API-43, API-47). **Sizes.** 200 %: every label sits above its
field; no field narrower than 160 px. **Motion.** W5, W7. **Accessibility.** Every field has a visible `label`; errors
sit under their field with `aria-describedby`. **Law Pass.** Groups by task (proximity); the Planning Center import lives
in Set-up (S-06, FD-40), and the one-time Planning Center pairing (app id, secret, verify, Forget these) moves into this
tab with T-23 (FD-18, answered 2026-12-05 20:35 UTC).

### S-10 The tray menu

**Purpose.** Reach voxxa when its window is hidden.
Items: plain labels for now (FD-32: "fair enough but make sure to add those in"); today's items (tray/mod.rs:14-26) are
"Start / Stop listening", "Blank output", "Stage", separator, "Show voxxa window", separator, "Quit voxxa". The start
item shows the window and opens S-02 (US-14); it never starts directly (today main.js:911 calls `toggleListening`).
The exact labels are per T-05 spec. The menu's states: N/A beyond the label swap (a native menu). **Law Pass.** The start
item matches the page's words (Jakob).

**The tray icon** (*new*, US-18, FD-05: "the tray icon can be initiate to show the status of listening, processing or singing").
The icon shows the live state in four looks; FD-32 confirms it must ship. 06 T-32 builds it.

| Look | When | Shape (16 and 32 px, Windows tray at 100 % and 200 %) | Accessible name (the tooltip) |
|---|---|---|---|
| Off | listening is off | the logo mark in `--text-dim`, outline only | "voxxa: off" |
| Listening | listening and no song is heard yet, or voxxa holds or is in Manual | the logo mark in the accent teal, outline only | "voxxa: listening", or "voxxa: holding" or "voxxa: Manual" |
| Processing | a pass is decoding sound that VAD marked as voice | the accent mark with the four pills of the working mark, still | "voxxa: working on what I heard" |
| Singing | following a song, no hold | the accent mark filled, with a small ▶ | "voxxa: following song n of m" |

Each look differs by shape as well as colour (WCAG 1.4.1). The icon changes at most once a second, so a decode pass every 1–4 s
does not flicker it; it never animates (constant tier, § 4). A hold or Manual never shows the singing look. The exact processing
trigger is T-32's Phase A to settle with the founder.

### S-11 The top-right flags (*new*)

**Purpose.** Tell the operator, at the top right of the window, anything that needs attention: what happened, what voxxa
did about it, and what to do (FD-26: "there should be notification flags at the top right corner for things like
this"; FD-29; FD-42; FD-44).
**Primary action.** The flag's one action when it has one (Start Listening in Manual); per T-33 spec.
**Stories.** US-19, US-75, US-76, US-77.

| Flag | When | What it says (the founder's words set the content; T-33 spec owns the copy) |
|---|---|---|
| Lost connection to <app> | the presentation app stops answering while listening (within 2 s) | "Lost connection to FreeShow" (or Presenter, or ProPresenter, whichever is in use; FD-26), then what happened, the likely cause (closed, frozen or not answering, password refused, port changed), what voxxa did ("I stopped moving slides; you're driving."), and what to do next, as fully as it can while staying easy to read (FD-42) |
| <app> is back | the app answers again | says so and offers Start Listening; voxxa never restarts itself (T-37 tickets auto-recover) |
| Audio input source changed | the input device changes (FD-29) | "Audio input source changed", the new device's name, and that the next start runs the full check |
| Manual | STOP, a hand move, a refused move | that you are driving now, with Start Listening (FD-27, FD-44) |
| The mic is lost | the input stops while listening | "I can't hear the mic. Check the cable, then press Start Listening." |

A lost-connection flag, as a proposal for T-33 spec:

```
Lost connection to FreeShow
FreeShow stopped answering. It may be closed or frozen, or its API password or port changed.
I stopped moving slides; you're driving.
Open FreeShow, or check Settings › Presentation app. Then press Start Listening.
```

| State | What shows |
|---|---|
| Default | no flag: nothing drawn |
| Loading | N/A: a flag is the result of an event |
| Empty | N/A |
| No results | N/A |
| Error | the flag itself (the lost mic, a refused move) |
| Offline | the lost-connection flag |
| Partial | more than one flag: how they stack, close and time out is per T-33 spec |
| Success | a cause that clears updates its flag (the app is back) |

**Rules.** A flag never covers the current slide card or ◀ Start Listening ▶. It never takes focus or the keys: F13,
F14 and F20 keep working while it shows. Its first line names the event in a few words; the explanation sits under it,
so a glance and a full read both work. Text, not colour alone, carries the meaning. **Sizes.** At 420 px wide, a flag is
the window width less 16 px at most; at 200 % it wraps and scrolls inside itself (per T-33 spec). **Motion.** Enters
with `--dur-base` and `--ease-out`; no loop; under Reduce Motion it appears without movement. **Accessibility.**
`role=status aria-live=polite`; whether the lost connection uses `role=alert` is per T-33 spec. **Law Pass.** One place
for every notice (Jakob). Each flag names its fix (recognition over recall). Trade-off: the founder asked for verbose
flags (FD-42), and a glance needs short ones; the first line serves the glance, the rest the full read.

## Mapping every reported defect to the state that replaces it

| Defect | Source | Replaced by |
|---|---|---|
| "Good to go, with a note" with every row grey | seris.png; health.js:41, logic.js:101, :106 | S-02 Loading: band "Checking…", rows "Checking…", no verdict until a result |
| "Not ready yet" with a Practice row and "I'll suggest on those" | seris1.png | S-02 rows (five, no Practice); facts under "For the tech lead" (D3) |
| "My passes take 7.9 s on this PC." among the rows | seris1.png | S-02 "For the tech lead" |
| Start Songs dimmed with no reason given | seris1.png | S-02 band names the one fix; the button is on or off, never "anyway" |
| "Not now" as the only way out | seris1.png; health.js:129 | S-02 inline with "Back to the main screen", header and page link reachable (D4) |
| The full page hidden at launch; menu "not meaningful" | founder 04:58; index.html:11 | S-01 opens every launch, labelled "Simple" (D1) |
| Listen and Space bypass the check | main.js:725-727, :1623 | S-01 Start Listening and S-10 tray open S-02; Space does nothing (US-12, US-14; FD-04, FD-33) |
| Shortcut help says "Space — Start / stop listening" | main.js:1659 | S-03 key list (Advanced mode), shown by ? in both views |
| Two stop controls, HOLD and STOP | founder, 2026-12-05 (FD-33) | STOP only (S-04); the automatic holds stay as status words |
| Call for help at the bottom of the main interface | founder, 2026-12-05 (FD-34) | S-07, opened from Settings (S-09) |
| A lost FreeShow shown as a red sentence in the live block | 01 US-76 before amendment 1 | the top-right flag (S-11) and Manual (FD-42) |
| V19B234-01 file picker unreachable by keyboard | review | closed in V19b (kept) |
| V19B234-02 Check link 24 px, too wide | run.css:28 | S-04 fixes |
| V19B234-03 two button bases | run.css:23 | Components: one primary, one secondary base |
| V19B234-04 unscoped `kbd` | run.css:27 | S-04 fixes |
| V19B234-05 `inset` on old Safari | run.css:36 | T-11; `position: fixed` + `top/right/bottom/left: 0` |
| V19B234-06 overlay card without shadow | run.css:37 | Components: Card uses `--shadow-overlay` |
| V19B234-07 Tab leaves the check into the page under it | health.js:103 | S-02 inline, the rest of the page inert while it runs |
| V19B234-08 toast over the status, STOP and the page link | main.css `#toast-container` | Components: Toast never over STOP, Start Listening or a page link; notices that need attention are flags (S-11) |
| V19B234-09 diagnostic modal traps no focus | index.html:371-382, main.js:1542-1563 | S-09 fixes |
| V19B234-10 guide leaves `#app` reachable | firstrun.js:44 | S-06 fixes (both pages inert) |
| V19B234-11 meter 17 px, detection clipped at 420 × 600 | main.css:171, :211, :733 | S-01: meter row never shrinks; Detection behind a remembered toggle; the column scrolls |
| V19B234-12 badge 1 px wider than the header at 200 % | main.css:91, main.js:867 | S-01 sizes: blank state reads "Blank" |
| V19B234-13 webview errors not in the saved log | help.js:76-78 | S-07 fixes |
| V19B234-14 two accent fills on step 4 | firstrun.js:187, :233 | S-06 fixes |
| V19B234-15 disabled buttons still change on hover | main.css:62-77 | Components: no hover change when disabled |
| V19B234-16 chip pills touch the song line and card | main.css:663-682 | S-01 layout: 44 px hit area around a 32 px pill |
| V19B234-17 scrollbar over the corner; "20-second" split; pressed secondary on a card | simple.css:28, firstrun.js:187, main.css:79 | S-06 fixes; Components (pressed secondary one step up on a card) |
| V21-08 the stage says "holding" without the reason | stage.js:43-45 | S-05 Partial: "Holding", FD-35's word without the parenthetical (FD-14 settled; orchestrator call, which stands, 2026-12-05 20:35 UTC) |
| V17A-19 "What to do:" inside the set sentences; "Refresh from FreeShow" said twice | health/logic.js Songs 6–8 | S-02 Songs row copy: plain steps; the link carries "Refresh from FreeShow" once |
| No working mark on waits | P11 | § 4, W1–W7 |

## Choosing between approaches: six decisions

### D1 · How the swap is done (Simple ↔ Advanced)

| Approach | Cost | Risk |
|---|---|---|
| (a) Swap labels and visibility; keep the DOM ids (`#app` is Simple, `#simple` is Advanced), each with a one-line comment. One set of live-block elements moves between the pages on switch. | about 40 GUI lines; e2e re-keyed on the load wait and the two link ids | the ids read backwards to a developer (a ticket renames them later) |
| (b) Rename the ids and selectors everywhere | about 300 touched lines in 8 files plus about 80 e2e lines | breaks run.js, help.js and firstrun.js keys for no visible gain; grows the review |
| (c) Merge the two pages into one responsive page | rewrite; past the GUI cap (2,803 / 3,000) | deletes a page (ADR-010 D4) and loses the quick view the founder asked to keep |

**Recommendation: (a).** It gives the founder exactly what he asked for at the lowest risk. The compact Run card on
S-01 reuses the same elements, so STOP has one implementation.

**Amendment 1.** FD-41 retires the one-column page: Advanced mode is S-01 plus the key list and the console (S-03), so
the second view becomes extras on the same page, and HOLD goes (FD-33). Keeping the ids, as (a) says, still holds. How
Advanced mode is built is per T-35 spec.

### D2 · How the verdict collapses to two states without growing the readiness row

| Approach | Cost | Risk |
|---|---|---|
| (a) GUI only: keep the backend's six codes; the GUI maps each to green, amber or red plus a fix phrase; a blocking red → Not ready (FD-06); every other row keeps its colour under a green "Ready" | 0 Rust lines; `src/health/logic.js` rewritten inside its 450 cap | the move-wrong list (which reds disable Start) lives in the GUI; one unit seam pins it |
| (b) The backend returns the verdict | grows `readiness/` past 1,300 / 1,300 | refused by the budget rule |
| (c) Amber also means Not ready ("Not ready: press HOLD once") | as (a) | a church with no pedal never sees "Ready"; operators learn to ignore the red band, which is the "with a note" problem again |

**Recommendation: (a)**, with PRD Q2's blocking list as 07 FD-06 states it (Slides app and Songs reds, and a mic that
delivers pure silence, make the check Not ready; other reds show under Ready, and the button never reads "anyway").
06 T-04 keeps that list in the start gate (FD-07), so the window and HTTP share it; the GUI reads "start allowed" from
API-07. This differs from my V23 phase A draft, which made amber Not ready (option c); the PRD's version reads
more honestly on a booth with no pedal.

### D3 · Where the practice rows go

| Approach | Cost | Risk |
|---|---|---|
| (a) Under "For the tech lead" as plain facts ("Last rehearsal: 3 days ago.", "Rehearsed: 3 of 5 songs.") | a few GUI lines | none for the verdict; the tech lead keeps the information |
| (b) Drop them from the GUI | fewest lines | deletes information (ADR-010 D4); comes back when practice ships |
| (c) Keep a Practice row, grey | none | the exact screenshot the founder rejected |

**Recommendation: (a).** No sentence promises a feature that isn't built.

### D4 · Where the check shows

| Approach | Cost | Risk |
|---|---|---|
| (a) Inline region on the page that started it (S-01 under the tabs; amendment 1: Advanced mode shares that place); header and page link stay live | moderate: the region mounts into two hosts | two layouts to test (420 and 200 % on both pages) |
| (b) A full-window page over both pages (`position: fixed`), both pages inert | small | the founder's "no way to navigate" stays true while it is open |
| (c) A modal card | small | same as (b), and the five rows don't fit a card at 200 % |

**Recommendation: (a)**, as PRD US-14 asks ("no overlay to leave").

### D5 · The working mark's shape

| Approach | Cost | Risk |
|---|---|---|
| (a) Four rounded pills that rise and settle (a sound meter at rest) | about 20 CSS lines, one keyframe | none known; tied to what voxxa does |
| (b) A ring with a gap that turns | about 10 lines | reads as the generic browser spinner, and close to other apps' ring loaders |
| (c) Three dots | about 10 lines | the closest shape to the chat-app loader the founder named; reads as "someone is typing" |

**Recommendation: (a).**

### D6 · What the HTTP start does (`POST /api/v1/listen/start`, http_api/mod.rs:86, :245)

The Stream Deck or a script can start listening today without any check. 05 owns the endpoint (API-47).

| Approach | Cost | Risk |
|---|---|---|
| (a) Follow the last check (PRD US-14): start if the last check said Ready less than 60 s ago and nothing changed; otherwise refuse with the blocking row's sentence | small Rust change in `http_api/`, not `readiness/`; the GUI reports each verdict to the backend | a Stream Deck press refused at the booth with no screen to read; the refusal must show in the window too |
| (b) Open the check: the endpoint asks the window to show S-02 and returns 202; the operator presses Start Songs | about 6 Rust lines in `http_api/` | the Stream Deck "start" button becomes "open the check"; tech leads relabel it |
| (c) Leave it outside the check and ticket it | 0 lines | breaks "every way in through the check" |

**Answered (FD-03, 2026-12-05 06:17 UTC):** "that and tell voxxa to start listening". Reading, confirmed by FD-31 and FD-43: the HTTP
start runs the check in the window; on Ready voxxa starts listening by itself; on Not ready nothing starts, the reply carries the
blocking row's sentence and the window shows the check. A Ready under 60 s old with no load, Refresh or reconnect since starts at
once without re-running. Which reply code means "check running" and which "refused" is T-04's Phase A to settle.

**Recommendation before the answer: (a) when a Ready under 60 s exists, else (b).** A booth that just checked starts at once from the
Stream Deck; one that didn't sees the check on screen instead of a silent refusal. The founder confirms (Q-03-6). Before the answer, 07 FD-03 kept (a) and replaced
(b)'s 202 with a 409 that carries the reason; the answer above supersedes that.

### Where the V23 phase A spec's ids went

The V23 phase A spec (`.10x/specs/2026-12-05-v23-spec.md`, local commit 842b0cc, not pushed) is folded into this
document. Its ids map as follows: US-V23-01 → US-10 and US-11 · US-V23-02 → US-14 · US-V23-03 → US-13 · US-V23-04 →
US-11 · US-V23-05 → US-12 (01 owns them). S-01, S-02 and S-03 keep their numbers. D1 → D1; D2 → D2 (changed: amber
stays under Ready, PRD Q2); D3 → D3; D4 (HTTP start) → D6. Q1 → Q-03-6; Q2 → Q-03-1. Seams S1–S5 → the first five
rows of the seam table below, in the same order.

## Listing every operator-facing "Voxxa"

The logo, the chip and the stage strip already write "voxxa" in lower case (run/logic.js:7, stage.js:4). Every other
operator-facing string writes "Voxxa". Recommendation: when the app speaks about itself, use "I" (FA-110 voice); where
the name stays, write "voxxa". Keep "Voxxa" only where Windows shows the product name (02 owns that call, PRD Q8).
07 decides both: FD-20 (the names Windows shows) and FD-21 (this table).

| Where | String today | Recommendation |
|---|---|---|
| `tauri.conf.json:3` | productName "Voxxa" | 02-trd decides (PRD Q8) |
| `tauri.conf.json:21` | window title "Voxxa" | 02-trd decides; recommend "voxxa" to match the logo |
| `tauri.conf.json:31`, `stage.html:6` | "Voxxa — Stage Display" | "voxxa stage" |
| `index.html:6` | `<title>Voxxa</title>` | as the window title |
| `index.html:334` | "Voxxa makes no outbound network calls except to apps you've explicitly connected to…" | "I make no network calls except to apps you connect, model downloads you start, and update checks you start below." |
| `index.html:364` | "For bug reports. Voxxa won't upload anything — copy the text…" | "For bug reports. I upload nothing: copy the text and attach it where you want." |
| `updates-logic.js:4`, `:5` | "Voxxa looks for a new version only when…", "…Voxxa never checks for updates while it is listening." | "I look for a new version only when you press Check for updates, never while I'm listening." · "Turn Songs off first. I never check for updates while I'm listening." |
| `updates-logic.js:16`, `:18`, `:20`, `:23` | "Voxxa 0.x is up to date." · "Voxxa 0.y is available…" · "Install Voxxa 0.y now? Voxxa will close…" · "…Voxxa will start again by itself." | "voxxa 0.x is up to date." · "voxxa 0.y is available. You have 0.x." · "Install voxxa 0.y now? I'll close, install it and start again." · "Installing voxxa 0.y. I'll start again by myself." |
| `firstrun.js:102` | "…so Voxxa presses its keys for you." | "…so I press its keys for you." |
| `firstrun.js:130` | "No presentation app found. Voxxa will press the arrow keys instead…" | W5's 30 s line |
| `firstrun.js:161` | "Voxxa needs a voice model, <name>…" | "I need a voice model, <name>. It downloads once and stays on this computer." |
| `firstrun.js:194-195` | "If Voxxa recognises it…" · "If Voxxa presses keys for you…" | "If I recognise it…" · "If I press keys for you…" |
| `help.js:54`, `:57-58`, `:69`, `:80` | "Voxxa couldn't get the files ready…" · "Voxxa will save these files…" · "Voxxa found no record…" · "Voxxa couldn't save…" · "…Voxxa couldn't open…" | S-07's first-person copy |
| `simple/logic.js:14` | "Voxxa can't clear <app>'s screen, so the slide stays up." | "I can't clear <app>'s screen, so the slide stays up." |
| `simple/logic.js:31` | "<app> not found. Voxxa can't change slides." | "<app> not found. I can't change slides." |
| `simple/logic.js:63`, `:65` | "Voxxa recognised the song, but…" · "Voxxa followed the song and changed the slide. You're ready." | "I recognised the song, but…" · "I followed the song and changed the slide. You're ready." |
| `tray/mod.rs:24`, `:26`, `:35` | "Show Voxxa window" · "Quit Voxxa" · tooltip "Voxxa" | "Show voxxa" · "Quit voxxa" · "voxxa" |
| `dispatch.rs:106` | "focus your presentation app: Voxxa's own window has the keyboard" | "Click into your presentation app: my own window has the keyboard." |
| `help/mod.rs:110`, `:159`, `:160` | words file heading "Words Voxxa heard…" · mail body "Voxxa needs help…" · subject "Voxxa: call for help" | "Words voxxa heard…" · "voxxa needs help…" · "voxxa: call for help" (third person: the tech lead reads these) |
| `cli/voxxad/main.rs:357` | "…download one in the Voxxa app" | tech lead's CLI: "…in the voxxa app" |
| `docs/runbooks/*.md` | 41 uses in 4 files (model-missing 5, no-audio-device 6, presentation-app-not-reachable 29, eval-regression 1) | lower-case in running text, one pass with the copy deck |
| `README.md` | 6 uses | 02-trd decides with the product name |

Not operator-facing, so unchanged: log lines (`lib.rs:181`, `:185`), the Hymnary user agent (`hymnary/mod.rs:33`),
code identifiers (`unwrapVoxxaSet`).

## Handing the seams to the implementation plan

06 owns the tasks; these are the test seams this document needs, each with the break it catches (`supermatt:tdd`).
No test asserts exact copy (no change detectors); the founder approves copy, the tests pin behaviour.

| Seam | Where | Break it catches |
|---|---|---|
| The launch page | e2e over the GUI mock: `#app` shown after load and after reload; header links "Set-up" and "Advanced mode"; Advanced mode's link "Simple mode" | the main interface hidden again; a remembered page choice |
| The verdict | the pure function in `src/health/logic.js`: six backend rows → {Ready, Not ready + fix, five rows, start allowed} | a third verdict; amber turning the band red or "with a note"; Practice or pass time changing the verdict; a grey row after a result; amber's fix named over red's; a move-wrong red leaving Start enabled |
| Start goes through the check | e2e: Start Listening in both views, Start Listening in Manual, and the tray event each make 0 `start_listening` calls until Start Listening on S-02; Back makes 0 | a path that starts directly |
| The HTTP start (API-47) | Rust router test: `POST /api/v1/listen/start` starts on a fresh Ready, else runs the check and starts only on Ready (PRD US-14, FD-03) | the endpoint starting past a Not ready or a stale Ready |
| Space and F15 | e2e: off or on → 0 starts, 0 stops, 0 holds (FD-04, FD-33) | Space or F15 wired back to anything |
| Manual (T-06) | e2e: a hand move while listening → status "Manual", then 0 moves from voxxa until Start Listening | an automatic move after a hand move |
| Flags (T-33) | e2e at 420 × 600 and 200 %: each flag's box never intersects the current card or the control row; focus stays where it was | a flag over Start Listening; a flag that takes the keys |
| The console (T-35) | unit test of the command parser: a line off the list runs nothing and never reaches a process call; every run is logged | text reaching a shell; an unlogged command |
| The working mark | e2e: a mocked wait of 200 ms shows no mark; of 600 ms shows it; with reduced motion emulated, the mark's computed `animation-name` is none | a mark on fast waits; motion under Reduce Motion |
| The tray icon (US-18) | Rust unit test of a pure state → look function | the singing look while holding or in Manual; more than one change a second |
| A lost FreeShow (US-76) | e2e with the presenter mock going silent; Rust test of the probe with a stub presenter | no flag within 2 s; a move sent while FreeShow is lost; voxxa starting again by itself when FreeShow is back |
| Fit | e2e at 420 × 600 and 210 × 300 on S-01, S-02 (both hosts), S-03, S-06 and a flag: no element's text box clipped by an ancestor with `overflow: hidden` | V19B234-11 returning |

## Answering the open questions

Owner of every question: the founder. A blank answer means the recommendation stands. Answer them in
`07-founder-decisions.md`: Q-03-1 is FD-06, Q-03-2 FD-16, Q-03-3 FD-14, Q-03-4 FD-15, Q-03-5 FD-21, Q-03-6 FD-03. Q-03-1 and
Q-03-6 were answered on 2026-12-05 06:17 UTC (FD-06 as recommended; FD-03 as D6 now reads). Amendment 1: FD-35 settles
Q-03-3 (the status words replace the reason words), and FD-43 confirms Q-03-6. Q-03-1's "press HOLD once" row becomes the
key test (FD-33, per T-04 spec).

| # | Question | Recommended answer |
|---|---|---|
| Q-03-1 | Amber rows (mic quiet, press HOLD once) show under a green "Ready". Is that honest enough, or should any amber row make it Not ready? | Keep amber under Ready (D2 a). Making amber Not ready shows a red band on every booth without a pedal. |
| Q-03-2 | The new and reworded sentences in S-02, S-03, S-06, S-07 and § 8 (marked *new* or *reworded*). Approve them? | Approve; each keeps the FA-110 voice and names where to fix. |
| Q-03-3 | The stage reason words for V21-08: "slow", "no sound", "unclear", "no singing"? | Approve; each fits the strip at 200 %. |
| Q-03-4 | The working mark: four rising pills in the logo teal (D5). | Approve; see § 4 for the timings and the reduced-motion still mark. |
| Q-03-5 | When voxxa speaks about itself: "I", and "voxxa" in lower case elsewhere? | Yes. The product name in Windows is 02's call. |
| Q-03-6 | A Stream Deck "start" (HTTP): start on a recent Ready, else open the check on screen (D6)? | Yes. |
