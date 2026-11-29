# V10 — Run-screen clickable mock: the sentences, the contrast numbers, the Run card's line count, the walkthrough (2026-11-28)

Plan step V10 (`specs/2026-11-26-prompts-round-3.md` § V10 over `specs/2026-11-24-church-autoadvance-plan.md` § V10; spec
§ 4.7; `reviews/2026-11-26-r2-44-ui.md` §§ 2.1, 2.2, 2.4, 2.6). Ponytail lane, branch `v10/ponytail` off 155180e, worktree only;
the lane record is `reviews/2026-11-28-ponytail-v10.md`. The mock lives in `tests/gui/run-mock/` and is never shipped. No shipped
GUI file changed, no Rust, no dependency. **Founder walkthrough pending:** every "Founder" cell below is empty until he has the
mock in front of him. V13s and V14 use only the approved list (§ 3) and nothing else.

## 1. How to open the mock

- **From disk, no command:** open `tests/gui/run-mock/index.html` in Edge or Chrome (double-click it). The step list on the left
  walks the 22 states; the 420 px window on the right is the Run screen or the health page; the leader's stage strip sits under
  the window. Nothing reaches a slides app or a microphone. (Without the mocked backend the steps set the screen directly.)
- **Under the mocked backend, one command:** `npm run build && npm run test:gui:e2e -- <dir>` (as `ci.yml` runs it). The run
  serves the mock beside the built app with `tests/gui/mock-tauri.js` injected and the app's own CSP, walks every state, and saves a
  screenshot per state as `<dir>/41-run-mock-NN-<state>.png` (22 files) with `<dir>/results.json`.
- **Node only:** `npm run test:gui` checks the state table, the copied tokens and the contrast numbers without a browser.

## 2. The 22 states, in click order

| # | State id | Screen | What it shows | Asks |
|---|---|---|---|---|
| 1 | `following` | Run | green light, badge ▶ voxxa moves it (green chip), NOW firm, NEXT provisional with "likely", the reason line, the strip "▶ voxxa following" | FA-61 (badge words) |
| 2 | `first-line` | Run | the same with the first line of the NOW and NEXT slides (made-up words) | **FA-21** |
| 3 | `by-pace` | Run | a move by pace: the second `why` on the reason line | — |
| 4 | `suggests` | Run | Presenter (keys only), a song without a confirmed practice run: badge ? voxxa suggests (amber chip), NEXT "?", the keys-only line under the buttons | **FA-17** |
| 5 | `not-sure` | Run | amber light and sentence, the badge keeps its word on an amber chip, NEXT "?" with no label, strip "‖ voxxa holding" | FA-62 (sentence) |
| 6 | `lost` | Run | amber: the lost sentence; otherwise as 5 | FA-62 |
| 7 | `watchdog` | Run | amber: the watchdog sentence (ADR-034 § 2); otherwise as 5 | FA-62 |
| 8 | `manual-next` | Run | the operator pressed Next: green, the moved sentence, the badge unchanged (no demotion), the third `why` | FA-61 (re-confirm) |
| 9 | `hold-on` | Run | HOLD pressed: amber, the holding sentence, HOLD shows pressed, strip "‖ voxxa holding"; HOLD on the screen toggles it | FA-58 (re-confirm) |
| 10 | `hold-off` | Run | HOLD pressed again: following again | FA-58 |
| 11 | `back-one` | Run | Back one: a manual move, re-anchored, not demoted, the fourth `why` | FA-61 |
| 12 | `stopped` | Run | STOP FOLLOWING, no confirm: red, the post-stop sentence, every badge ✋ You move it (grey chip), HOLD and STOP disabled, strip "✋ You're driving" | FA-58 (re-confirm) |
| 13 | `resume-count` | Run | the keys-only Resume card, "slide __ of __" form, two fields and one Resume button, no default | — |
| 14 | `resume-line` | Run | the Resume card if FA-21 is yes: the first line and three equal buttons, no default, focus on nothing | **FA-21** |
| 15 | `suggestion` | Run | between items: the listening light (shipped row 10) and a suggestion card with two buttons (placeholder words) | — |
| 16 | `health-green` | Health | top line "Ready for today", six green rows, the today line, Start Songs enabled | **FA-62** |
| 17 | `health-note` | Health | top line "Ready, with a note": five amber rows (one of each row's amber sentences), Log green, Start Songs enabled | **FA-62** |
| 18 | `health-note-2` | Health | the other amber sentences (Sound, Songs) and the HOLD test row before its press (○) | **FA-62** |
| 19 | `health-red` | Health | top line "Not ready": every red sentence but one, Practice amber (never red), Start Songs disabled (Slides app red) | **FA-62** |
| 20 | `health-red-presenter` | Health | the other red Slides-app sentence (Presenter run as administrator), Start Songs disabled | **FA-62** |
| 21 | `health-red-log` | Health | only Log red: top line "Not ready", Start Songs stays enabled (only the slides app blocks); the Songs row in its note form, the wireframe's today line | **FA-62** (second question) |
| 22 | `health-shadow` | Health | all green plus the seventh line at the top (shadow day) | — |

The stage strip is visible under the window in states 1–15: "▶ voxxa following" (1–4, 8, 10, 11, 13–15), "‖ voxxa holding"
(5–7, 9), "✋ You're driving" (12). It carries the badge's colour and symbol, two words and the song position; no heard words (FA-60).
On the Run screen HOLD, Back one, Next and STOP FOLLOWING work (they change the screen; nothing is sent anywhere); the Resume and
suggestion cards close on any of their buttons.

## 3. The sentences (FA-62): approve each word for word, or replace it

Every amber and red sentence of 44 § 2.2 and every state sentence of 44 § 2.1 as proposed, plus the sentences the mock had to show
with them (the badge, NEXT, the strip, the reason line, the buttons, the cards, the health top lines and green rows). "n of m" is the
slide inside the song; the mock shows "4 of 8". Column "Founder": **approved** / **replaced by …**. Empty until the walkthrough.

### 3.1 The Run screen's state sentences (the light's sentence; V14 task 1b, one pure function)

| # | State (light) | Proposed words | Source | Founder |
|---|---|---|---|---|
| S1 | following (green) | Following It Is Well, slide 4 of 8. | shipped, ADR-017 row 9 (`src/simple/logic.js:33`); 44 § 2.1's wireframe writes the title in quotes: Following "It Is Well", slide 4 of 8. | |
| S2 | not sure (amber) | Not sure. Holding slide 4 of 8. | 44 § 2.1 and F6 (replaces spec § 6's "Not sure where we are. If the screen is behind, press Next.") | |
| S3 | lost (amber) | Lost the place. Holding slide 4 of 8. | prompts round 3 § V14 task 1b | |
| S4 | watchdog hold (amber) | voxxa is slow right now. Holding slide 4 of 8. | ADR-034 § 2 | |
| S5 | HOLD (amber) | Holding slide 4 of 8. Press HOLD again to let voxxa move. | 44 § 2.1; ADR-034 § 2 | |
| S6 | after a manual move (green) | You moved it. voxxa is following from here. | FA-61 as answered 2026-11-27 (`founder-action-items.md:135`); V14 task 1b. 44 § 2.1 proposed "You moved it. voxxa suggests until the next song." (a demotion), which FA-61 replaced; the mock shows the FA-61 words only. | |
| S7 | STOP FOLLOWING (red) | Stopped. You move every slide today. voxxa still listens and keeps its log. | 44 § 2.1; ADR-034 § 2 | |
| S8 | between items (amber) | Listening. Waiting for a song from the list. | shipped, ADR-017 row 10 | |
| S9 | shadow day (the Run card's one line; V14 acceptance) | Shadow today: voxxa listens and logs, moves nothing. | 44 § 2.2; FA-52 as answered; the same words as H30 | |

### 3.2 The badge, NOW and NEXT, the reason line, the strip, the buttons, the cards

| # | Where | Proposed words | Source | Founder |
|---|---|---|---|---|
| B1 | badge, autonomous | ▶ voxxa moves it | FA-61 (words approved 2026-11-27; the symbol from 44 § 2.1) | |
| B2 | badge, suggest-only | ? voxxa suggests | FA-61 | |
| B3 | badge, after STOP FOLLOWING (and `position_uncertain`) | ✋ You move it | FA-61; V14 task 1 | |
| B4 | the NOW box | NOW / C · slide 4 of 8 (+ the slide's first line if FA-21 is yes) | 44 § 2.1 | |
| B5 | the NEXT box, confirmed practice run | NEXT / V3 · slide 5 of 8 · likely | 44 § 2.1 | |
| B6 | the NEXT box, no confirmed run, or two candidates | NEXT / V2 · slide 2 of 5 · ? | 44 § 2.1; prompts § V10 | |
| B7 | the NEXT box while not sure, lost or the watchdog holds | ? | 44 § 2.1 ("'?' with no label") | |
| B8 | the reason line | Last move: heard the words. 0.3 s ago. | 44 § 2.1 (form); spec § 4.7 (`why`) | |
| B9 | `why` values on the reason line | heard the words / by pace (words unclear) / you pressed Next / you pressed Back | spec § 4.7 table ("Heard the words", "By pace (words unclear)", "You pressed Next"); "you pressed Back" is the mock's addition for Back one | |
| B10 | the song line | Song 2 of 5 · It Is Well | shipped (ADR-017 § 1 item 3) | |
| B11 | the three live buttons | ‖ HOLD / ◀ Back one / Next ▶ | 44 § 2.1; FA-58 | |
| B12 | the red button | ■ STOP FOLLOWING (rest of service) | 44 § 2.1; FA-58 | |
| B13 | the keys-only line under the buttons (Presenter) | Pedal or Stream Deck only while Presenter is in front; if you click here, click back into Presenter. | V14 task 1; 44 F4; ADR-019 § 2 | |
| B14 | stage strip, following (green) | ▶ voxxa following | 44 § 2.4; FA-60 | |
| B15 | stage strip, holding (amber) | ‖ voxxa holding | 44 § 2.4 | |
| B16 | stage strip, after STOP FOLLOWING (grey) | ✋ You're driving | 44 § 2.4 (there also "after a manual move"; FA-61 keeps the strip green after a manual move) | |
| B17 | stage strip, right side | It Is Well · C · 4 of 8 | 44 § 2.4 | |
| B18 | Resume card, count form (FA-21 no) | Presenter shows slide __ of __ (not counting its blank)? / Resume | spec § 4.7 (S-14, no default button) | |
| B19 | Resume card, line form (FA-21 yes) | Is the projector showing this line? / Yes / No, it is behind / No, it is ahead | 44 F5; V14 task 1e (three equal buttons, no default, focus on nothing) | |
| B20 | the other controls | Call for help / Advanced / Off / Songs / Songs + Scripture | shipped (ADR-017 § 1) | |

### 3.3 The health page: the top line and the green rows

| # | Row | Proposed words | Source | Founder |
|---|---|---|---|---|
| H1 | top line, green | Ready for today | 44 § 2.2; FA-62; ADR-034 § 4 | |
| H2 | top line, amber | Ready, with a note | 44 § 2.2 (its wireframe also shows "● Ready, with one note."); FA-62 | |
| H3 | top line, red | Not ready | 44 § 2.2; FA-62 | |
| H4 | Sound, green | Hearing the singers' mic. Level good, line clean. | 44 § 2.2 wireframe; FA-62 | |
| H5 | Slides app, green | FreeShow is open and answering. | 44 § 2.2 wireframe | |
| H6 | Songs, green | 5 songs loaded for today, all rehearsed. | **mock draft** (44's wireframe has only the note form, H14) | |
| H7 | Practice, green | Learned yesterday (Sat). | 44 § 2.2 wireframe | |
| H8 | HOLD test, green | HOLD works. | 44 § 2.2 wireframe | |
| H9 | HOLD test, not yet (○) | Press HOLD once now. | 44 § 2.2 wireframe | |
| H10 | Log, green | voxxa can write its log. | 44 § 2.2 wireframe | |

### 3.4 The health page: the amber rows (a note; Start Songs stays enabled)

| # | Row | Proposed words | Source | Founder |
|---|---|---|---|---|
| H11 | Sound | The mic is quiet. Ask the sound desk to turn up voxxa's feed. | 44 § 2.2 table | |
| H12 | Sound | There is a hum on the line. voxxa may be late on soft starts. | 44 § 2.2 table | |
| H13 | Slides app (keys only) | Presenter is open. Keep it in front all service. | 44 § 2.2 table | |
| H14 | Songs | 5 songs loaded for today. 1 not rehearsed: voxxa suggests on it, you move. | 44 § 2.2 wireframe (◐) | |
| H15 | Songs | 2 of 5 not rehearsed: voxxa suggests on them, you move them. | 44 § 2.2 table | |
| H16 | Songs | This looks like last week's plan. Check the date in Advanced. | 44 § 2.2 table | |
| H17 | Practice | Learned 3 weeks ago. Words changed on 1 song: voxxa suggests on it. | 44 § 2.2 table (never red) | |
| H18 | HOLD test | HOLD not pressed yet. Press it once so we know it works. | 44 § 2.2 table | |

### 3.5 The health page: the red rows (only a red Slides-app row disables Start Songs)

| # | Row | Proposed words | Source | Founder |
|---|---|---|---|---|
| H19 | Sound | Can't hear the mic. Check the cable, then press Check again. | 44 § 2.2 table (the shipped row 1 says "then choose Songs again") | |
| H20 | Slides app | FreeShow is not answering. Open it, then press Check again. | 44 § 2.2 table | |
| H21 | Slides app | Presenter runs as administrator; voxxa's keys can't reach it. | 44 § 2.2 table; spec § 6; ADR-025 § 3 (an existing sentence) | |
| H22 | Songs | No songs loaded. Load today's plan in Advanced first. | 44 § 2.2 table | |
| H23 | HOLD test | HOLD did not arrive. Use the button on screen today and tell the tech lead. | 44 § 2.2 table | |
| H24 | Log | voxxa can't save its log (disk full?). It will still follow. Tell the tech lead. | 44 § 2.2 table | |

### 3.6 The health page: the other lines

| # | Where | Proposed words | Source | Founder |
|---|---|---|---|---|
| H25 | the today line | Today: voxxa moves 4 songs, suggests 1. | 44 § 2.2 wireframe | |
| H26 | the today line when nothing is suggest-only | Today: voxxa moves all 5 songs. | **mock draft** (44 has no zero form) | |
| H27 | the two buttons | Start Songs / Check again | 44 § 2.2 wireframe | |
| H28 | the footer | Tell the tech lead if a line is red. | 44 § 2.2 wireframe | |
| H29 | the row labels and symbols | Sound / Slides app / Songs / Practice / HOLD test / Log; ● ok, ◐ note, ○ not yet, ✕ problem | 44 § 2.2 | |
| H30 | the seventh line, shadow day | Shadow today: voxxa listens and logs, moves nothing. | 44 § 2.2; FA-52 as answered | |

### 3.7 Mock-only words, not for approval

The suggestion card's words ("Heard the cue words for Welcome. Show the Welcome slide?" with "Show it" / "Not now") are
placeholders: V13s and V14 write the real ones with the cue engine (ADR-024 § 5). The step titles and notes on the left of the mock
are for the founder, not for a volunteer. No sentence anywhere in the mock contains "AI" (FA-70; `tests/gui/run_mock.test.mjs`
checks the step texts).

### 3.8 Plain-language notes on the proposed words (for the founder to weigh, not changes)

Checked against `writing-skills:plain-language`: every sentence is under 25 words (the longest, B13, is 19); every one names the
next action in its second sentence where there is one; no jargon from the skill's list. Four things a volunteer may stumble on:
(1) H11 "voxxa's feed" and H4/H12 "line clean" / "a hum on the line" are sound-desk words; plainer: "voxxa's microphone" and
"no hum" / "a hum on the sound". (2) H7 and H17 "Learned …" has no subject; plainer: "voxxa learned the songs yesterday (Sat)."
(3) S1 with the title in quotes (the wireframe) or without (shipped): the mock shows the shipped form. (4) H2 "Ready, with a
note" against the wireframe's "Ready, with one note": the mock shows the form the text and FA-62 name.

## 4. Contrast (WCAG 2.2 §§ 1.4.3 and 1.4.11; four significant figures)

Method: each hex colour to linear sRGB, relative luminance L = 0.2126 R + 0.7152 G + 0.0722 B, ratio (L1 + 0.05) / (L2 + 0.05),
rounded to four significant figures; AA text ≥ 4.5, AA large text (≥ 18.66 px bold or ≥ 24 px) and UI components ≥ 3.0. The
token values are read from `src/styles/main.css:1-13` and `src/simple/simple.css:12-15`; every number below is pinned by
`tests/gui/run_mock.test.mjs` ("contrast"), which also reads the corrected values back from `tests/gui/run-mock/run-mock.css`.
The mock uses the corrected values; **V14 decides for the shipped CSS.**

| Pair | Values | Ratio | AA text (4.5) | AA large / UI (3.0) | Verdict |
|---|---|---|---|---|---|
| white on `--accent` (today's selected mode button, `simple.css:9`) | #ffffff on #6366f1 | **4.467** | fail | pass | spec § 4.7's 4.47 confirmed |
| **`--accent-strong` proposed**, white text on it | #ffffff on #585ae6 | **5.224** | pass | pass | the mock's selected button and focus ring |
| `--accent-strong` on `--surface` | #585ae6 on #12121a | **3.567** | — | pass | the button edge against its panel |
| `--accent-strong` on `--surface-2` | #585ae6 on #1a1a26 | **3.296** | — | pass | |
| `--accent-strong` on `--bg` | #585ae6 on #0a0a0f | **3.781** | — | pass | |
| `--border` on `--surface` (today's field border) | #2a2a3a on #12121a | **1.323** | — | fail | spec § 4.7's 1.32 confirmed |
| `--border` on `--surface-2` (inputs sit on surface-2) | #2a2a3a on #1a1a26 | **1.222** | — | fail | |
| `--border` on `--bg` | #2a2a3a on #0a0a0f | **1.402** | — | fail | |
| **`--field-border` proposed** on `--surface` | #707090 on #12121a | **3.912** | — | pass | the Resume card's fields, the NEXT box's dashed edge |
| `--field-border` on `--surface-2` | #707090 on #1a1a26 | **3.615** | — | pass | |
| `--field-border` on `--bg` | #707090 on #0a0a0f | **4.147** | — | pass | |
| amber chip, dark text | #0a0a0f on #f59e0b | **9.197** | pass | pass | 44 F8's 9.2 confirmed |
| green chip, dark text | #0a0a0f on #22c55e | **8.668** | pass | pass | 44 F8 wrote 9.2 by hand |
| red button, white text at 20 px bold | #ffffff on #ef4444 | **3.763** | fail | pass | large text only, as 44 F8 says; 44 F8's 3.8 confirmed |
| grey chip and strip, white text | #ffffff on #6b7280 | **4.834** | pass | pass | why the ✋ chip and strip take white text |
| grey chip, dark text (not used) | #0a0a0f on #6b7280 | 4.086 | fail | pass | |
| amber chip, white text (not used) | #ffffff on #f59e0b | 2.148 | fail | fail | why amber takes dark text |
| green chip, white text (not used) | #ffffff on #22c55e | 2.279 | fail | fail | why green takes dark text |
| `--text-dim` on `--surface` (the reason line, the NEXT box text) | #8888a0 on #12121a | 5.391 | pass | pass | |
| `--danger` on `--surface` (the red button's edge) | #ef4444 on #12121a | 4.951 | — | pass | |

Why #585ae6 and #707090: `--accent-strong` needs white text at ≥ 4.5 and a ≥ 3.0 edge on both panel colours at once, which holds
for a luminance between about 0.12 and 0.18; #6366f1 sits just above (4.467 for white) and #4f46e5 just below (2.963 on `--surface`);
#585ae6 is the same hue with both margins (0.72 and 0.30). `--field-border` at #707090 keeps the palette's grey-blue and clears 3.0
on `--surface-2`, where inputs sit, by 0.6; #6b6b85 would pass too (3.608 / 3.334).

## 5. The Run card's line count (the estimate V14 commits to)

Counted in the mock with the markers `run-card:start` / `run-card:end` plus the run parts of the words table and the state function
(code lines, no blanks or comment-only lines; tokei 15.0.0 gives 297 code lines for the three mock files):

| Part of the Run card | Where | Lines |
|---|---|---|
| markup (switch, light, song line, badge, NOW, NEXT, reason, three buttons, STOP, keys-only line, Call for help, the three cards) | `index.html` between the markers | 18 |
| styles | `run-mock.css` between the markers | 29 |
| render and the two move paths | `run-mock.js` between the markers | 29 |
| the words (badge, state sentences, `why`, the cards) | `run-mock.js` `WORDS`, run keys | 21 |
| the state function (light, sentence, chip, NEXT, strip) | `run-mock.js` `viewOf`, run branch | 17 |
| the button wiring and the backend hookup | `run-mock.js` `boot` | 10 |
| **Run card in the mock** | | **124** |

The health page is 39 lines in the mock (V13s's row, cap 450) and the strip 10 (the GUI row, V14 task 1f's ≤ +15); the step list and
the scaffolding are the rest. **V14 commits to 124 as the estimate for the Run card against its 350 cap.** Not in the mock, so not in
the 124: the hysteresis (a state holds for 2 windows), the F13/F14/F15/F20 hotkey registration, Space as HOLD while voxxa's window
is in front, the `/state` reads, the Off confirm, `prefers-reduced-motion` on the light, the runbook links; V14 budgets them inside
the remaining 226.

## 6. The walkthrough

### 6.1 The founder's 30 minutes (no volunteers; open `tests/gui/run-mock/index.html`)

| Minute | Do | Decide / write down |
|---|---|---|
| 0–3 | Open the mock. Read the left column once. Click step 1. | Does the window read like Simple mode with Songs on? |
| 3–8 | Steps 1, 3 and 8: the badge, NOW and NEXT, the reason line; press Next ▶ and ◀ Back one on the screen. | **FA-61 re-confirm:** the three badge phrases and symbols (B1–B3); a manual move keeps "voxxa moves it" and shows S6. |
| 8–11 | Steps 2 and 14: the first line of the NOW and NEXT slides; the yes/no Resume card. | **FA-21:** yes / no. If yes, B19 and S9's ADR-017 amendment go into V14. |
| 11–14 | Step 4: Presenter, suggest-only, the keys-only line; step 13: the count form of the Resume card. | **FA-17:** (a) pedal or Stream Deck sending F13–F24 plus the HTTP route, (b) keyboard F-keys after a conflict check, (c) both. Also B13's words. |
| 14–18 | Steps 5, 6, 7: the three amber holds. | S2, S3, S4 approved or replaced. |
| 18–22 | Steps 9–12: press ‖ HOLD twice on the screen, then ◀ Back one, then ■ STOP FOLLOWING. | **FA-58 re-confirm:** HOLD a toggle, Back one, STOP with no confirm; S5, S7, B11, B12 approved or replaced. The strip under the window: **FA-60 re-confirm** (B14–B17, no heard words). |
| 22–27 | Steps 16–22: the health page in its three top lines; press Start Songs on steps 19 and 21. | **FA-62:** (1) each of H1–H30 approved or replaced; (2) "Ready, with a note" may start Songs, and only a red Slides-app row blocks (step 21 shows the one red row that does not block). |
| 27–30 | Fill the "Founder" column of § 3 and the answer cells in § 7. | Anything the mock should show that it does not (§ 8). |

### 6.2 One volunteer on the mock only (44 § 2.6; FA-07 (b)); timed, no private data

The founder runs it; the volunteer is "M1" in the record, never named. Each block has a stopwatch time and a done-when cell.

| Minute | 44 § 2.6 block | On the mock | Done when | Time (s) | Pass |
|---|---|---|---|---|---|
| 0–2 | watch voxxa follow one rehearsed song; the trainer points at the badge and NOW / NEXT | steps 1, 3, 8 | M1 says what ▶, ? and ✋ mean (B1–B3) | | |
| 2–5 | a planted wrong move; hold → back → resume twice without a prompt | step 5, then on the screen: ‖ HOLD, ◀ Back one, ‖ HOLD again; repeat | M1 does hold → back → resume twice unprompted | | |
| 5–8 | the health check alone, including the HOLD test press, reading the top line aloud | steps 17 and 18 (the trainer silent) | M1 reads the top line aloud, names one amber line and what it asks | | |
| 8–10 | failure drill: the trainer closes the slides app; read the red line, STOP FOLLOWING, one slide by hand, say who you tell | step 19 (read the Slides-app line), then step 12 or ■ STOP FOLLOWING on any run step, then Next ▶ once | M1 states the post-stop rule in their own words ("I move the slides; voxxa still listens") and names the tech lead | | |

Record: four times, four pass cells, the total (target ≤ 10 minutes), and which sentence M1 asked about, by its number in § 3.
No words M1 said are written down beyond yes / no per cell.

## 7. The questions to ask with the mock in front of him (answer cells empty)

| Item | Question | Where in the mock | Answer |
|---|---|---|---|
| FA-17 | How the operator overrides while Presenter is in front: (a) pedal or Stream Deck on F13–F24 plus the HTTP route, (b) keyboard F-keys after a conflict check, (c) both | step 4 | |
| FA-21 | Show the first line of the current and next slide on the Run screen (operator window only; amends ADR-017)? If yes, the Resume card asks yes/no (B19). | steps 2, 14 | |
| FA-62 (1) | The health-check sentences H1–H30, word for word | steps 16–22 | per row in § 3 |
| FA-62 (2) | "Ready, with a note" may start Songs; only a red Slides-app row blocks | steps 17, 21 | |
| FA-58 re-confirm | HOLD (toggle), Back one, STOP FOLLOWING with no confirm and the post-stop sentence S7; keys never collide with the slides app's hotkeys (FS14) | steps 9–12 | |
| FA-60 re-confirm | The strip in three states, the heard-words line gone | under the window, steps 1–15 | |
| FA-61 re-confirm | The badge words B1–B3; a manual move re-anchors and keeps the badge (S6) | steps 1, 8, 11 | |
| Mock-draft words | H6, H26 (the mock's own), S1 with or without quotes, H2 against "with one note" | steps 16, 21, 1, 17 | |
| Pause | The plan's Pause is shown as HOLD (prompts § V14: "Pause becomes HOLD"); agree? | steps 9–10 | |

## 8. What the mock does not show (named, not hidden)

The Off confirm ("Keep following" focused while singing was heard in the last 5 minutes); the hotkeys themselves (F13, F14, F15, F20)
and Space as HOLD; the hysteresis (a state holds for 2 windows); the shadow line as a Run-card state of its own (its words are H30;
the health page shows them, step 22); the Companion page (FA-59: not now); the first-run flow and the Call for help review screen
(unchanged, Q8/Q9); `aria-live` beyond the sentence; a Tab order with NOW in it (NOW is not a control in the mock); the stage
strip's 300 ms fade is in the stylesheet (and off under `prefers-reduced-motion`) but not scripted.

## 9. The harness

- `tests/gui/run-mock/index.html` (59 lines), `run-mock.js` (185), `run-mock.css` (99): the mock. `tests/gui/run_mock.test.mjs`
  (94): the node checks, in `npm run test:gui` (one `package.json` script line). `tests/gui/e2e.mjs` (+46 lines): the `/run-mock/`
  route beside `dist/` and the walk (33 checks, 22 screenshots).
- Results on this PC (Windows 11, Node 24.22.1, Edge headless): `npm run test:gui` **21 passed, 0 failed** (18 before);
  `npm run test:gui:e2e` **242 passed, 0 failed** (209 before), zero CSP violations on every page, the browser and the server
  stopped by the script. No shipped file changed; `scripts/loc_budget.py` counts `src/`, `index.html` and `stage.html` only, so no
  row moved.
