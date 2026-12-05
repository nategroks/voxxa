# 03 · UI/UX and handoff: every screen the operator sees, in every state

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).**

**Status: Approved, 2026-12-05. Founder approval: 2026-12-05 06:17 UTC (FD-01).**
Writer: agent v23-build (Opus). Skills followed: `no-vibe-tells` (doc 3, Phase 1 block, Law Pass, Motion Pass),
`design-handoff` (the handoff tables), `google-dev-docs` (this prose), `senior-engineer` and `sde` (code read first,
2–3 approaches per decision), `supermatt:tdd` (the seams named in § 9 for 06). Base read: main `d73532c` (rc.10),
read-only, in `C:\dev\voxxa-newton`. Every `file:line` below is on that commit.

Upstream: `01-prd.md` (US-10 … US-17, US-70 … US-75, P1 … P12). This document owns the screen ids S-01 … S-10, the
copy deck, the tokens, the components and the motion. IDs that other documents own are
final as of the integration (2026-12-05): flows F-xx (04), entities E-xx and endpoints API-xx (05), tasks T-xx (06).

## Reading this document

1. [Deciding the design system (Phase 1 block)](#deciding-the-design-system-phase-1-block)
2. [Using the tokens](#using-the-tokens)
3. [Using the components](#using-the-components)
4. [Designing the working animation](#designing-the-working-animation)
5. [Reading the screens S-01 … S-10](#reading-the-screens)
6. [Mapping every reported defect to the state that replaces it](#mapping-every-reported-defect-to-the-state-that-replaces-it)
7. [Choosing between approaches: six decisions](#choosing-between-approaches-six-decisions)
8. [Listing every operator-facing "Voxxa"](#listing-every-operator-facing-voxxa)
9. [Handing the seams to the implementation plan](#handing-the-seams-to-the-implementation-plan)
10. [Answering the open questions](#answering-the-open-questions)

Words used throughout. **Simple** is the full page (today `#app`, labelled "Advanced"). **Advanced** is the one-column
page (today `#simple`, labelled "Simple mode"). **The check** is today's health page. The window is 420 × 600 px; "200 %"
means Windows or webview zoom at 200 %, which leaves 210 × 300 CSS px.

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
               the mic glyph in the Start pill (index.html:149-152).
Density:       comfortable. Every live control ≥ 44 px; HOLD 48 px; STOP 56 px, full width.
Themes:        dark only.
Motion:        crisp for feedback (120 / 200 / 300 ms), and one new looping mark, "the working mark", for waits over
               300 ms (§ 4). The constant tier (status light, Run card, stage strip, check rows) never moves.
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
| Live controls | HOLD (toggle), Back one, Next, STOP | default, pressed (HOLD = `--warn`), focus, disabled | 48 px; STOP 56 px, full width, `--danger` + 20 px bold white | `.run-btn`, `.run-stop` |
| Mode switch | Off / Songs / Songs + Scripture (disabled) | selected, focus, disabled | track `--surface`, inset 4, 48 px buttons; selected `--accent` | `.s-switch` |
| Status box | grey / amber / green / red | sentence changes only | light 24 px (18 px on Simple), sentence `--fs-status`, no motion | `.s-status` |
| Check band | Checking / Ready / Not ready | the three only | `--surface` (Checking) · `--ok` + `--on-status` (Ready) · `--danger` + `--on-danger` (Not ready); `--fs-title` 700 | `.h-top` |
| Check row | green / amber / red / checking | link inside (What to do, Refresh from FreeShow) | dot 14 px with `role=img` label, name 96 px column, sentence; grey only while checking | `.h-rows li` |
| Chip | ok / warn / idle / danger | — | symbol + words; dark text on ok and warn | `.run-badge` |
| Card (overlay) | Resume, suggestion, Off confirm, first run, Call for help, diagnostic | open, closed | `--surface-3` on `--scrim`, `--shadow-overlay` (V19B234-06), `role=dialog`, focus trapped, pages behind inert | `.run-overlay .card`, `.fr-card`, `.modal` |
| Field | text, number, select, password | default, focus, error, disabled | `--surface-2`, `--border-strong`, 44 px, label above (never placeholder only) | — |
| Disclosure | Detection, For the tech lead, Hymnary, Planning Center | open, closed | a 44 px button or `summary` with ▸ / ▾ and `aria-expanded` | `<details>` |
| Key list | full, compact | — | `<dl>`: `<kbd>` term, action; `--fs-body` | `showShortcutHelp` toast (main.js:1657-1668) |
| Working mark | inline (16 px tall), band (20 px tall) | hidden, showing, still (reduced motion or past 30 s) | § 4 | none today |
| Toast | info, error | in, out | `--surface-3`, `--shadow-overlay`, 16 px; never over HOLD, STOP or a page link (V19B234-08) | `.toast` |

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

The constant tier gets no motion: the status light, the Run card, the check rows, the stage strip, the badge. Only one
mark moves per screen at a time. If a second wait starts on the same screen, the first mark's line names both
("Reading the set from FreeShow and checking…").

## Reading the screens

| S-id | Screen | V19a id | Stories |
|---|---|---|---|
| S-01 | Simple: the full page, Slides tab | S-04 | US-10, US-12, US-14, US-15, US-16, US-17, US-75, US-76 |
| S-02 | The check | S-11 | US-13, US-14, US-15, US-74 |
| S-03 | Advanced: the one-column page with the slide keys | S-01 | US-11, US-12, US-14, US-76 |
| S-04 | The Run card and its three cards (Resume, suggestion, Off confirm) | S-10 | US-71, US-72, US-17 |
| S-05 | The stage window | S-08 | US-72, US-75, US-76 |
| S-06 | The first-run guide | S-02 | US-10 |
| S-07 | Call for help | S-03 | US-11, US-62 |
| S-08 | Models tab | S-05 | US-15, US-21 |
| S-09 | Settings tab (presentation app, audio, recognition, privacy, updates, HTTP API, diagnostics) | S-06, S-07 | US-14, US-46, US-71, US-84 |
| S-10 | The tray menu and its icon | S-09 | US-14, US-18 |

Every screen lists all eight states: default, loading, empty, no results, error, offline (here: FreeShow or the
presentation app not answering, since voxxa uses no internet in a service), partial, success. "N/A" carries its reason.

### S-01 Simple (the full page, Slides tab)

**Purpose.** See the song, the current and next slide, and what voxxa hears; start and run Songs.
**Primary action.** "Start Songs" (the accent pill), which runs the check (S-02) inline. While following, HOLD.
**Stories.** US-10 (opens first, every launch), US-12 (one key map), US-14 (start through the check), US-15 (waits),
US-16 (fits 420 × 600), US-17 (names a hold), US-75 (red strip).

**Layout, top to bottom (420 × 600).**
1. Header: logo "voxxa" + page name "Simple" (`--text-dim`, 16 px), badge, link "Set-up guide", link "Advanced".
2. Tabs: Slides · Models · Settings.
3. The live block, shown while Songs is on or while its light is red: status box (18 px light, `--fs-body`), "What to
   do" link when red, the Run card's chip, HOLD (F15) and STOP FOLLOWING (F20), Check link. The card's song line, NOW,
   NEXT, Back one and Next are not drawn here: the page's own cards and ◀ ▶ already show them (D1).
4. Song chips (44 px hit area around a 32 px pill, V19B234-16).
5. Current card (text ≥ 18 px, `flex: 1`, min 105 px) and next card.
6. Sound meter row ("Hearing", never shrinks under its line).
7. Detection: a 44 px toggle "Detection ▸", closed by default, remembered in `voxxa.detectionOpen`.
8. Controls: ◀ · Start Songs / Turn off · ▶, then Blank · Stage · ?.

The Slides column scrolls inside the tab when its content is taller than the window; the header and tabs stay put.

| State | What shows (real copy) |
|---|---|
| Default (songs loaded, off) | Badge "Off". Pill "Start Songs". Cards show the first slide's text and the next. Live block hidden. |
| Loading (W1, W4) | Under the header: working mark + "Getting my voice model ready…" or "Loading today's set from FreeShow…". Start Songs stays enabled: the check reports what is missing. |
| Empty (no songs) | The loader: "Load songs to get started", "Choose files", the file types line, "Or search Hymnary.org…", "Or import from Planning Center" (until US-33 retires it). Start Songs is enabled and the check says "Not ready: load today's plan on the Slides tab." |
| No results | Hymnary search with no hit: "I found no public-domain hymn for that search. Try the first line or another title." |
| Error | A start refused by the backend: toast "I couldn't start listening: <reason>. Press Start Songs to try again." Badge back to "Off". Mic lost while on (main.js:853): live block red "I can't hear the mic. Check the cable, then press Start Songs again." with "What to do". |
| Offline (FreeShow closed) | Start Songs → check → "Not ready: open FreeShow, then press Check again." While on: *new* within 2 s of the loss (US-76, FD-02), live block red "I lost the connection to FreeShow. I'm holding and sending nothing. Open FreeShow; I'll ask before I move again." with "What to do"; the stage strip and the session log say it too, and when FreeShow answers the Resume card asks before any move (04 F-05). This replaces today's "FreeShow not found. I can't change slides." (simple/logic.js:31). |
| Partial (a hold, uncertain place) | Live block amber with the hold sentence, e.g. "I'm running slow. Holding slide 3 of 7 until I catch up." (US-17, health/logic.js:20-25). |
| Success (following) | Badge "Listening"; pill "Turn off"; live block green "Following <song>, slide 3 of 7."; chip "▶ voxxa moves it". |
| Stopped (US-75) | A red strip at the top of the live block: "Stopped. You're driving for the rest of the service. I'll keep listening and logging." The cards move down; nothing is covered. |

**States and interactions.**

| Element | Interaction | Behaviour |
|---|---|---|
| Start Songs pill | click, Enter, tray "Start Songs" | opens S-02 inline (US-14); never calls `start_listening` directly (today main.js:725-727 does) |
| Turn off pill | click | stops; if singing was heard in the last 5 min, the Off confirm card first (run/logic.js:20) |
| Space | keydown, focus not in a field or on a button | HOLD while Songs is on (run.js:125-133 rule); nothing while off (FD-04; today main.js:1623 starts listening) |
| → / N, ← / P, B / ., S, ? | keydown | next, back, blank, stage, key list (S-03's list, as a card, not a 10 s toast) |
| "Advanced" link | click | shows S-03; Songs, the log and FreeShow are untouched (US-11) |
| Detection toggle | click | opens or closes the rows; the choice survives restarts |
| Song chip | click | jumps to that song's first slide (unchanged) |

**Sizes.** 420 × 600: header on one line; with Detection closed and a 5-song set, nothing clips (V19B234-11 replaced).
200 % (210 × 300): the header wraps the two links to a second line; the badge's longest word fits (V19B234-12: the
blank state reads "Blank" alone, not "Blank (no match) · BLANK"); the Slides column scrolls; HOLD and STOP stack.

**Edge cases.** A 40-character song title wraps in the chip (two lines max, then ellipsis). A set of 12 songs: the chip
strip wraps; it never scrolls sideways. A slide of 3 lines at 18 px fits the current card at 420 px. Switching tabs
while Songs is on keeps the live block on Slides only; the badge shows the state on every tab.

**Motion.** W1, W4 marks only. No pulse on the badge or the pill (V19a § 7 removed them). Meter bars move with
`transform: scaleX` only (not `width`).

**Accessibility.** Focus order: Set-up guide → Advanced → tabs → live block (HOLD, STOP, Check) → chips → Detection →
◀ → Start Songs → ▶ → Blank → Stage → ?. Badge `role=status`. Start pill's name: "Start Songs" or "Turn off" (its title:
"Start Songs: I check first. Turn off: I stop following."). Detection: `button` with `aria-expanded`, `aria-controls`.

**Law Pass.** One primary action (Start Songs; while on, HOLD is first in the live block). Fitts: HOLD 48 px and STOP
56 px are the largest live controls and sit above the cards while following. Hick: starting is one button; the check
decides. Proximity: light, sentence and controls form one group. Jakob: green, amber and red mean what they mean in
every other screen. Trade-off: the live block pushes the cards down while following; accepted, because stopping a
wrong slide matters more than seeing the next one. Peak-end: the last thing after Start is the green line naming the
song.

### S-02 The check

**Purpose.** Answer "can I start now?" with one of two verdicts.
**Primary action.** "Start Songs".
**Stories.** US-13, US-14, US-15 (W3), US-74 (silent input).

**Where it shows (D4).** Inline: on S-01 it takes the Slides column's place under the tabs; on S-03 it takes the
place under the mode switch. The header, tabs and page link stay reachable, so the operator is never stuck in an
overlay (P3). The rest of the page is inert while the check runs, except the header.

**Layout.** Band (verdict), five rows, "For the tech lead" (closed), then Start Songs and Check again side by side, then
a full-width "Back to the main screen".

**The verdict (D2).** Exactly two answers after a result.
- **Ready** (green band): no blocking row is red (FD-06). Every other row stays listed with its colour and sentence;
  the band never turns amber and never says "with a note".
- **Not ready: <the one thing to do>** (red band): at least one blocking row is red. The fix comes from the first
  blocking red row in row order (Slides app, Songs, Sound when the mic delivers pure silence).
- **Start Songs** is enabled on Ready and disabled on Not ready. It has two states and never reads "anyway" (founder,
  2026-12-05 04:58). A red row that does not block (HOLD test, Log, a quiet but live mic) shows under Ready, so the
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
| HOLD test | "HOLD works." | "Press HOLD once now." (until pressed) · "Press HOLD once so I know it works." (after Check again) | "HOLD didn't come through. Use the on-screen button today and tell the tech lead." → "use the on-screen HOLD and tell the tech lead." |
| Log | "I can save my log." | — | "I can't save my log (disk full?). I'll still follow. Tell the tech lead." → "tell the tech lead I can't save my log." |

A code the page doesn't know: amber "I couldn't check <the mic / the slides app / the songs / the HOLD key / my log>.
Press Check again." It is never grey once a result arrived.

**For the tech lead** (closed by default; information, never in the verdict): the backend's hidden rows as
"Remote session: no.", "VRAM MiB: 0." and so on; "Last rehearsal: 3 days ago." or "No rehearsal on record."; "Rehearsed:
3 of 5 songs."; "FreeShow answers on the network, not just this PC." (Slides app code 2, today an amber row,
health/logic.js:52); "My passes take 7.9 s on this PC." (with "I'll be late. Close other apps, or pick the tiny model."
when over the slow line). The words "I'll suggest" are gone: the practice feature is not built.

| State | Band | Rows | Buttons |
|---|---|---|---|
| Default (result, all green) | green "Ready" | 5 green | "Start Songs" (enabled), "Check again" |
| Loading (W3) | `--surface` band: band mark + "Checking…" | 5 rows: idle dot, name, "Checking…" | Start disabled (no double press, US-13); Check again disabled |
| Empty (no songs) | red "Not ready: load today's plan on the Slides tab." | Songs red | Start disabled |
| No results | N/A: the check has no search | | |
| Error (the check can't run, or 10 s pass) | red "Not ready: press Check again." | one red row "I couldn't run the check. Press Check again." | Start disabled; Check again enabled |
| Offline (FreeShow closed) | red "Not ready: open FreeShow, then press Check again." | Slides app red; Songs "Checking…" turns to "I couldn't check the songs. Press Check again." (amber) | Start disabled |
| Partial (amber only) | green "Ready" | e.g. HOLD test amber "Press HOLD once now." | "Start Songs" enabled |
| Partial (a non-blocking red) | green "Ready" | e.g. Log red with its sentence | "Start Songs" (enabled) |
| Error (the mic delivers pure silence, FD-06) | red "Not ready: check the mic cable, then press Check again." | Sound red | Start disabled |
| Success | Start Songs → the check closes, Songs starts, S-01's live block shows green | | |
| From the Run card's Check link (Songs already on) | as above | as above | Start hidden; "Back to the main screen" only |

**Interactions.** Check again re-runs (rows return to "Checking…"; the old verdict is cleared first, so a verdict never
paints over stale or empty rows: seris.png). Esc = Back to the main screen. Back leaves Songs off and releases the keys
bound for the HOLD test. Pressing Off on S-03 while the check is open closes it; nothing starts.

**Sizes.** 420 × 600: band, five rows (one or two lines each), tech lead summary, buttons: fits without scrolling when
every row is one line; scrolls inside the region otherwise, buttons last. 200 %: row names go above their sentences
(the 96 px column drops); the two buttons stack; "Back to the main screen" stays full width.

**Edge cases.** The HOLD test press arrives while "Checking…": the row turns green when the answer lands. Five red rows:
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
tab", "in Settings"), not "in Advanced". Fitts: Start Songs is the first and largest action. Trade-off: amber rows
under a green band could read as "Ready, with a note" again; the band never mentions them, and each amber row names
its own step, so the operator can act or ignore it.

### S-03 Advanced (the one-column page, with the slide keys)

**Purpose.** The operator's quick view: one switch, one light, the slide keys listed.
**Primary action.** The mode switch (Songs).
**Stories.** US-11, US-12, US-14.

**Layout.** Logo "voxxa" + "Advanced"; Off · Songs · Songs + Scripture (disabled, "Scripture comes in a later
update"); the live block (status box, What to do, Now showing, the Run card while on); "Slide keys" (while off); "Call
for help"; link "Simple".

**Slide keys** (US-11, from `presenters/hotkeys.rs`: F13, F14, F15, F20, bound only while Songs is on):

```
Slide keys
From a pedal or Stream Deck, whatever window is in front, while Songs is on:
  F13  Next          F14  Back one
  F15  HOLD          F20  STOP FOLLOWING
In this window:
  →  or N   Next     ←  or P   Back
  Space     HOLD while Songs is on
  B  or .   Blank    S  Stage    ?  this list
```

| State | What shows |
|---|---|
| Default (off) | grey "Off. Choose Songs to start following."; Slide keys |
| Loading (W1) | status box: mark + "Getting my voice model ready…" |
| Empty (no songs) | *reworded* grey "Off. Load this week's songs on the Slides tab in Simple first." (simple/logic.js:21) |
| No results | N/A: no search |
| Error | red rows 1, 5, 6 (ADR-017 § 2), e.g. "I can't hear the mic. Check the cable, then choose Songs again." with "What to do" |
| Offline (FreeShow closed) | while on: *new* red "I lost the connection to FreeShow. I'm holding and sending nothing. Open FreeShow; I'll ask before I move again." with "What to do" (US-76); while off: "FreeShow not found. I can't change slides." (simple/logic.js:31, reworded, § 8) |
| Partial (model missing) | *reworded* grey "Off. Download the voice model on the Models tab in Simple first." (simple/logic.js:22) |
| Success | the Run card (S-04) in place of Now showing and the key list |

**Interactions.** Songs opens S-02 under the switch. Off while on asks first when singing was heard (run/logic.js:20).
"Simple" shows S-01 with the same song and slide. Space = HOLD while on.

**Sizes.** 420 × 600: switch, status, key list (two columns), Call for help, Simple link fit without scrolling while
off. 200 %: the key list becomes one column; the page scrolls; the switch's three buttons stack.

**Edge cases.** A church with no pedal: the key list still shows F-keys; the line "From a pedal or Stream Deck" says
when they apply. Songs pressed twice fast: the second press waits for the first to settle (the `pending` queue,
simple.js).

**Motion.** W1 only. **Accessibility.** Focus: Off → Songs → (Scripture skipped, disabled) → What to do → Run card →
Call for help → Simple. The key list is a `dl`; each `kbd` has its action as its description. **Law Pass.** One
primary action (the switch). Recognition over recall: the keys are on screen. Jakob: the same keys do the same thing on
S-01 (US-12).

### S-04 The Run card and its three cards

**Purpose.** While following, show what voxxa is doing and give HOLD and STOP at once.
**Primary action.** HOLD (F15). STOP FOLLOWING (F20) is the largest control.
**Stories.** US-71, US-72, US-17. On S-03 the full card shows; on S-01 its compact form (D1).

| State | Chip | Copy |
|---|---|---|
| Default (following) | "▶ voxxa moves it" | "Last move: <why>, 1.2 s ago." |
| Loading | N/A: the card shows only after Songs started; the light covers "Listening. Waiting for a song from the list." |
| Empty (no song yet) | "▶ voxxa moves it" | NOW "No song on screen yet"; the hold forms without a slide ("Holding.") |
| No results | N/A | |
| Error (a refused move) | "✋ You move it" | red "FreeShow didn't take the last slide change: <reason>." |
| Offline (FreeShow lost) | "‖ holding" (amber) | *new* red "I lost the connection to FreeShow. I'm holding and sending nothing. Open FreeShow; I'll ask before I move again." (US-76, FD-02) |
| Partial (holding, uncertain) | "‖ holding" (amber) | "Holding slide 3 of 7. Press HOLD again when you want me to move." · "Not sure where we are. Holding slide 3 of 7. Press Next if the band moved on." |
| Success (stopped by choice) | "✋ You move it" | red strip "Stopped. You're driving for the rest of the service. I'll keep listening and logging." |
| Resume card (after a restart, US-44) | | "Is this line on the screen right now?" Yes · No, it's behind · No, it's ahead (no default button, S-14) |
| Suggestion card | | "<song> is next (song 2 of 5). Put it live?" (run/logic.js:17) · Put it live · Not now |
| Off confirm | | "I heard singing in the last 5 minutes. Turn me off?" · Keep following · Turn off (run.js `#off-keep`, `#off-go`) |

**Fixes carried here.** The Check link gets 44 px and no extra width (V19B234-02). One button base for the card and the
pages (V19B234-03). `kbd` scoped to the card's buttons (V19B234-04). Overlay cards get `--shadow-overlay` (V19B234-06).
The cards cover the whole window over either page (`position: fixed`), since they can open on S-01 now.

**Sizes.** 420 × 600 on S-03: HOLD, Back one, Next in a row of three, STOP below at full width. On S-01 (compact): HOLD
and STOP side by side (1 : 2), Check link below. 200 %: everything stacks; STOP stays full width.

**Motion.** None (constant tier). **Accessibility.** HOLD is a toggle (`aria-pressed`). The cards are `role=dialog`,
focus trapped, both pages inert behind them. **Law Pass.** HOLD first, STOP largest, both in the same place in every
state (Fitts, consistency). The badge and NOW/NEXT mean nothing has to be remembered from another screen.

### S-05 The stage window

**Purpose.** A second-screen display for the band: now, next, and whether voxxa is following.
**Primary action.** None (a display).
**Stories.** US-72 (holds), US-75 (stop).

| State | What shows |
|---|---|
| Default | strip "▶ voxxa following", song, NOW text (large), NEXT text, "3 / 7" |
| Loading | N/A: events only; before the first event the page reads "Waiting…" (stage.html:19) |
| Empty | NOW "—", NEXT "(End of song)" |
| No results | N/A |
| Error | N/A: the stage shows no errors; a refused move shows "✋ You're driving" |
| Offline (FreeShow lost while following) | *new* "‖ holding: offline" (US-76, FD-02); when Songs is off the strip shows "✋ You're driving" |
| Partial (a hold) | *new* (V21-08) "‖ holding: slow", "‖ holding: no sound", "‖ holding: unclear", "‖ holding: no singing" (codes 5, 3, 4, 6); plain "‖ voxxa holding" for HOLD pressed |
| Success | "▶ voxxa following" |

**Sizes.** The stage window opens at 520 × 480 (its own size); at 200 % the reason words must fit the `nowrap` strip:
the four reason words above and "offline" are 6–10 characters each (V21-08's constraint). **Motion.** None (V19a removed the BLANK
blink). **Accessibility.** The strip is text, not colour alone. **Law Pass.** One glance, one meaning; the state is the
largest line after the slide text (V19a S-08 finding: today the 12 px pill beside 28 px text is the weakest read).

### S-06 The first-run guide

**Purpose.** Set up the mic, the presentation app, the voice model, and prove it with a 20-second test.
**Primary action.** "Next" on each step; "Finish" at the end.
**Stories.** US-10 (the guide opens over S-01 on a fresh profile, and Finish returns to S-01).

Steps (firstrun.js:10-15): "Which microphone?" · "Find your presentation app" · "Get the voice model" · "20-second test".

| State | What shows |
|---|---|
| Default | "Step 1 of 4", title, the step's line, Back (from step 2), "Skip setup", Next |
| Loading | W5 on step 2; the download bar on step 3; "Starting…" then the 20 s count on step 4 |
| Empty | no device: Default only; no app: W5's 30 s line ("I found no presentation app. I'll press the arrow keys…") |
| No results | = empty on step 2 |
| Error | *reworded* "I couldn't list the microphones: <reason>. Check that a sound device is plugged in, then press Back and Next." · "I couldn't connect: <reason>. Check that the app is open, then press Search again." · test fail verdict (simple/logic.js:63, reworded § 8) |
| Offline | the model download fails: "The download stopped: <reason>. Check the internet connection, then press Download again." |
| Partial | songs not loaded on step 4: "Load this Sunday's songs first. Then play 20 seconds of any song from the list." |
| Success | *reworded* "I followed the song and changed the slide. You're ready." then Finish → S-01 |

**Fixes carried here.** Both pages are inert behind the guide, not only `#simple` (V19B234-10). Step 4 has one accent
fill: the test button is secondary until the test passes (V19B234-14). "20‑second" uses a non-breaking hyphen
(V19B234-17). The guide's own 20-second test starts listening outside the check; it is a test with its own verdict and
stops itself (D-note in § 7, D1). **Sizes.** 420 × 600: the card fits; 200 %: the card scrolls inside a padded inner
box so the scrollbar clears the rounded corner (V19B234-17). **Motion.** W5; the 20 s count is text, not a ring.
**Accessibility.** `role=dialog`, focus trapped, Esc blocked (unchanged). **Law Pass.** One primary per step (Next);
"Skip setup" is a link. Progress is named ("Step 2 of 4"): the goal-gradient effect without a bar.

### S-07 Call for help

**Purpose.** Save a zip of the logs for the tech lead, with nothing sent.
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
**Motion.** W6. **Accessibility.** Dialog, focus trapped, both pages inert. **Law Pass.** One primary; Cancel is a link.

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
| Default | groups: Presentation app (select, its fields, Connect, Auto-detect, status "Not connected" / "Connected: FreeShow"), Audio device, Voice model in use, Language, Similarity threshold, Advance margin, Voice activity detection, Smart blanking, Privacy, Updates, Local HTTP API, Diagnostics |
| Loading | W7 in Connect ("Connecting…"), W5 under Auto-detect; Updates "Checking for updates…" |
| Empty | the device list holds "Default" only |
| No results | Auto-detect finds nothing: "I found no presentation app on this computer or network. Pick yours from the list and enter its port." |
| Error | *reworded* "I couldn't connect to FreeShow at <host>:<port>: <reason>. Check that FreeShow is open and its API is on, then press Connect." (today "Failed: <err>", V19a S6). While Songs is on, Connect is refused with "I'm following right now. Press Off, then connect." and HOLD and STOP stay as they were (FD-02, US-76). |
| Offline | the app not answering: as error; Updates with no internet: "I couldn't reach the update server. Check the internet connection, then press Check for updates." |
| Partial | a password form not reconnected after restart: "Enter the password again, then press Connect." |
| Success | "Connected: FreeShow on this computer." |

**Fixes carried here.** The diagnostic modal traps focus and closes on Esc, both pages inert (V19B234-09). The HTTP API
line lists `/listen/start` as "runs the check and starts on Ready; a Ready under a minute old starts at once" (D6, FD-03; API-47 in 05). **Sizes.** 200 %: every label sits above its
field; no field narrower than 160 px. **Motion.** W5, W7. **Accessibility.** Every field has a visible `label`; errors
sit under their field with `aria-describedby`. **Law Pass.** Groups by task (proximity); the Planning Center pair lives
in S-01's loader until US-33 retires it.

### S-10 The tray menu

**Purpose.** Reach voxxa when its window is hidden.
Items (tray/mod.rs:14-26): *reworded* "Start Songs" / "Turn off" (today "Start / Stop listening", V19a B-08), "Blank output",
"Stage", separator, "Show voxxa window", separator, "Quit voxxa". "Start Songs" shows the window and opens S-02
(US-14); it never starts directly (today main.js:911 calls `toggleListening`). The menu's states: N/A beyond the label swap
(a native menu). **Law Pass.** The start item matches the page's words (Jakob).

**The tray icon** (*new*, US-18, FD-05: "the tray icon can be initiate to show the status of listening, processing or singing").
Reading (the orchestrator's, pending the founder's correction): the icon itself shows the live state in four looks; the menu keeps "Start Songs". 06 T-32 builds it.

| Look | When | Shape (16 and 32 px, Windows tray at 100 % and 200 %) | Accessible name (the tooltip) |
|---|---|---|---|
| Off | Songs is off | the logo mark in `--text-dim`, outline only | "voxxa: off" |
| Listening | Songs is on and no song is heard yet, or voxxa holds or is stopped | the logo mark in the accent teal, outline only | "voxxa: listening", or "voxxa: holding" or "voxxa: stopped" |
| Processing | a pass is decoding sound that VAD marked as voice | the accent mark with the four pills of the working mark, still | "voxxa: working on what I heard" |
| Singing | following a song, no hold | the accent mark filled, with a small ▶ | "voxxa: following song n of m" |

Each look differs by shape as well as colour (WCAG 1.4.1). The icon changes at most once a second, so a decode pass every 1–4 s
does not flicker it; it never animates (constant tier, § 4). A hold or a stop never shows the singing look. The exact processing
trigger is T-32's Phase A to settle with the founder.

## Mapping every reported defect to the state that replaces it

| Defect | Source | Replaced by |
|---|---|---|
| "Good to go, with a note" with every row grey | seris.png; health.js:41, logic.js:101, :106 | S-02 Loading: band "Checking…", rows "Checking…", no verdict until a result |
| "Not ready yet" with a Practice row and "I'll suggest on those" | seris1.png | S-02 rows (five, no Practice); facts under "For the tech lead" (D3) |
| "My passes take 7.9 s on this PC." among the rows | seris1.png | S-02 "For the tech lead" |
| Start Songs dimmed with no reason given | seris1.png | S-02 band names the one fix; the button is on or off, never "anyway" |
| "Not now" as the only way out | seris1.png; health.js:129 | S-02 inline with "Back to the main screen", header and page link reachable (D4) |
| The full page hidden at launch; menu "not meaningful" | founder 04:58; index.html:11 | S-01 opens every launch, labelled "Simple" (D1) |
| Listen and Space bypass the check | main.js:725-727, :1623 | S-01 Start Songs and S-10 tray open S-02; Space = HOLD (US-12, US-14) |
| Shortcut help says "Space — Start / stop listening" | main.js:1659 | S-03 key list, shown by ? on both pages |
| V19B234-01 file picker unreachable by keyboard | review | closed in V19b (kept) |
| V19B234-02 Check link 24 px, too wide | run.css:28 | S-04 fixes |
| V19B234-03 two button bases | run.css:23 | Components: one primary, one secondary base |
| V19B234-04 unscoped `kbd` | run.css:27 | S-04 fixes |
| V19B234-05 `inset` on old Safari | run.css:36 | T-11; `position: fixed` + `top/right/bottom/left: 0` |
| V19B234-06 overlay card without shadow | run.css:37 | Components: Card uses `--shadow-overlay` |
| V19B234-07 Tab leaves the check into the page under it | health.js:103 | S-02 inline, the rest of the page inert while it runs |
| V19B234-08 toast over the status, STOP and the page link | main.css `#toast-container` | Components: Toast never over HOLD, STOP or a page link; on S-03 the text shows under the status sentence |
| V19B234-09 diagnostic modal traps no focus | index.html:371-382, main.js:1542-1563 | S-09 fixes |
| V19B234-10 guide leaves `#app` reachable | firstrun.js:44 | S-06 fixes (both pages inert) |
| V19B234-11 meter 17 px, detection clipped at 420 × 600 | main.css:171, :211, :733 | S-01: meter row never shrinks; Detection behind a remembered toggle; the column scrolls |
| V19B234-12 badge 1 px wider than the header at 200 % | main.css:91, main.js:867 | S-01 sizes: blank state reads "Blank" |
| V19B234-13 webview errors not in the saved log | help.js:76-78 | S-07 fixes |
| V19B234-14 two accent fills on step 4 | firstrun.js:187, :233 | S-06 fixes |
| V19B234-15 disabled buttons still change on hover | main.css:62-77 | Components: no hover change when disabled |
| V19B234-16 chip pills touch the song line and card | main.css:663-682 | S-01 layout: 44 px hit area around a 32 px pill |
| V19B234-17 scrollbar over the corner; "20-second" split; pressed secondary on a card | simple.css:28, firstrun.js:187, main.css:79 | S-06 fixes; Components (pressed secondary one step up on a card) |
| V21-08 the stage says "holding" without the reason | stage.js:43-45 | S-05 Partial: four short reason words (founder approves) |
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
S-01 reuses the same elements, so HOLD and STOP have one implementation.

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
| (a) Inline region on the page that started it (S-01 under the tabs, S-03 under the switch); header and page link stay live | moderate: the region mounts into two hosts | two layouts to test (420 and 200 % on both pages) |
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

**Answered (FD-03, 2026-12-05 06:17 UTC):** "that and tell voxxa to start listening". Reading (the orchestrator's, pending the founder's correction): the HTTP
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
| The launch page | e2e over the GUI mock: `#app` shown, `#simple` hidden after load and after reload; header link "Advanced", Advanced's link "Simple" | the rich page hidden again; a remembered page choice |
| The verdict | the pure function in `src/health/logic.js`: six backend rows → {Ready, Not ready + fix, five rows, start allowed} | a third verdict; amber turning the band red or "with a note"; Practice or pass time changing the verdict; a grey row after a result; amber's fix named over red's; a move-wrong red leaving Start enabled |
| Start goes through the check | e2e: Start Songs, the tray event and Advanced's Songs each make 0 `start_listening` calls until Start Songs on S-02; Back makes 0 | a path that starts directly |
| The HTTP start (API-47) | Rust router test: `POST /api/v1/listen/start` starts on a fresh Ready, else runs the check and starts only on Ready (PRD US-14, FD-03) | the endpoint starting past a Not ready or a stale Ready |
| Space | e2e: off → 0 starts; on → one HOLD, 0 stops | Space wired back to start or stop |
| The working mark | e2e: a mocked wait of 200 ms shows no mark; of 600 ms shows it; with reduced motion emulated, the mark's computed `animation-name` is none | a mark on fast waits; motion under Reduce Motion |
| The tray icon (US-18) | Rust unit test of a pure state → look function | the singing look while holding or stopped; more than one change a second |
| A lost FreeShow (US-76) | e2e with the presenter mock going silent; Rust test of the probe with a stub presenter | no sentence within 2 s; a move sent while FreeShow is lost |
| Fit | e2e at 420 × 600 and 210 × 300 on S-01, S-02 (both hosts), S-03: no element's text box clipped by an ancestor with `overflow: hidden` | V19B234-11 returning |

## Answering the open questions

Owner of every question: the founder. A blank answer means the recommendation stands. Answer them in
`07-founder-decisions.md`: Q-03-1 is FD-06, Q-03-2 FD-16, Q-03-3 FD-14, Q-03-4 FD-15, Q-03-5 FD-21, Q-03-6 FD-03. Q-03-1 and
Q-03-6 were answered on 2026-12-05 06:17 UTC (FD-06 as recommended; FD-03 as D6 now reads).

| # | Question | Recommended answer |
|---|---|---|
| Q-03-1 | Amber rows (mic quiet, press HOLD once) show under a green "Ready". Is that honest enough, or should any amber row make it Not ready? | Keep amber under Ready (D2 a). Making amber Not ready shows a red band on every booth without a pedal. |
| Q-03-2 | The new and reworded sentences in S-02, S-03, S-06, S-07 and § 8 (marked *new* or *reworded*). Approve them? | Approve; each keeps the FA-110 voice and names where to fix. |
| Q-03-3 | The stage reason words for V21-08: "slow", "no sound", "unclear", "no singing"? | Approve; each fits the strip at 200 %. |
| Q-03-4 | The working mark: four rising pills in the logo teal (D5). | Approve; see § 4 for the timings and the reduced-motion still mark. |
| Q-03-5 | When voxxa speaks about itself: "I", and "voxxa" in lower case elsewhere? | Yes. The product name in Windows is 02's call. |
| Q-03-6 | A Stream Deck "start" (HTTP): start on a recent Ready, else open the check on screen (D6)? | Yes. |
