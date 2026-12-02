# Product Manager — church-autoadvance

Date: 2026-10-24 · Status: Proposed · Spec: `.10x/specs/2026-10-24-software-strategy.md`, `.10x/specs/2026-10-24-business-strategy.md` · Research: `.10x/specs/2026-10-24-user-research-plan.md`

## Problem
Volunteer slide operators (72% of churches are mostly volunteer-run; "ease of use for volunteers" is the top buying criterion) must advance lyric slides by hand while watching a worship leader who repeats choruses unplanned. Mistakes are visible to the whole congregation; training takes months; recruitment is hard.

## Users and journeys (3)
1. **Operator, Sunday 9:45:** opens Voxxa, switches to Songs, sees green, keeps hands free for lights/camera; intervenes only when the light turns red. Success: zero wrong slides. Cost of failure: congregation sees the wrong words; volunteer feels blamed.
2. **Worship leader:** nothing changes; the screen follows a repeated bridge. Success: never has to glance at the booth.
3. **Pastor/administrator (buyer):** reads one page, picks the price for their size, knows who answers on Sunday. Success: signs in under 10 minutes without a demo.

## Scope v1 (Windows launch)
In: Songs mode with ProPresenter 7.9+, FreeShow, OpenLP native; keystroke fallback for others; one-screen UI; `voxxa.toml`; Call-for-help bundle; signed installer + Store listing; eval harness.
Conditional on research O6: Songs + Scripture.
Out: lyric display, media, remote/phone control, cloud sync, SongSelect, MIDI, macOS/Linux polish (later increments).

## Success criteria (measurable)
- Eval corpus: advance precision ≥ 0.95 at recall ≥ 0.9; false advances < 1 per 10-song set; p95 latency ≤ 2.5 s (default model, 4-core CPU).
- Usability: 5 of 5 volunteers reach green within 10 minutes using only the quick-start card.
- Business (month 12): ≥ 300 churches active weekly; conversion to any paid line measured; decision gate at 3%.

## User stories (v1)
- As an operator I switch one control and Voxxa follows the song, so I can watch the room instead of the screen.
- As an operator I see why Voxxa stopped (no mic / app not found / lyrics do not match) in one sentence with a link that fixes it.
- As an operator I press Call for help and the support person has everything they need without me reading log files.
- As a buyer I see one price for my church size and what "Sunday Support" promises, in plain words.
- As a tech director I can drive and observe Voxxa from Companion or a script because the CLI is the product.

## Non-goals stated to users
Voxxa never shows lyrics, never uploads audio, never replaces the presentation software, never reports to CCLI for you.

## Pilot church (confirmed by the user, 2026-10-25)
- **The Lighthouse, Midlothian** is pilot church #1. To confirm with them before Increment 3: presentation software and version, booth computer OS, how audio reaches the booth, weekly attendance band, who operates slides, and consent for the recorded-service corpus (research plan §6).
- **2026-11-20 (R0, ADR-019): the pilot runs WorshipTools Presenter** on the booth PC LHMEZPC01. It is Tier 3 (keys only, no read-back), so ADR-006's review trigger fired. Voxxa finds it by process and presses keys only when it is in front, and it never steps past a song's end (Right there jumps to the next service item). Each song change is one operator action ("Put … live in Presenter"). Q9W and Q9V run before Q10.
- Two further pilots still to recruit, ideally covering the other two Tier 1 apps so all three native adapters get a real install.

## 2026-11-29 — V10 (comparator, `v10/final` off 17468f8; lanes `v10/10x` 55f6c7e and `v10/ponytail` 3ff9111 off 155180e): the Run-screen mock, its 57 sentences waiting for the founder
Record: `reviews/2026-11-29-v10-comparator.md` (base, grafts, rulings), `reviews/2026-11-29-v10-run-mock.md` (the sentence table, contrast, line count, walkthrough), beside the lane records `reviews/2026-11-28-v10-10x.md`, `reviews/2026-11-28-ponytail-v10.md` and `reviews/2026-11-28-ponytail-v10-run-mock.md`. `tests/gui/` only: no Rust, no shipped GUI file.
- **Base: the 10x lane.** It covers every acceptance item of the round-3 V10 block: 26 states (the three badge phrases and symbols, NOW / NEXT with "likely" only after a confirmed practice run, amber "Not sure. Holding slide n of m.", HOLD as a toggle, Back one, STOP FOLLOWING with its post-stop sentence, the health page in three colours with the top line in three forms, the stage strip in three states, the shadow-day line on the Run card, the Resume card in both forms, the suggestion card). The ponytail mock has 22 states and no shadow-day Run card. Grafted: its node test of the tokens and the contrast numbers, three sentence rows.
- **The founder's side is pending.** Every Founder cell of the 57-row sentence table (R1–R57) is empty; his walkthrough (30 minutes, the mock only) and his FA-17, FA-21, FA-58, FA-60, FA-61 and FA-62 answers are not recorded; the one-volunteer run (FA-07 b, ten minutes, timed) is scripted, not run. V13s and V14 use the approved list only; it is empty today.
- **Calls for the founder to overturn** (record § 7 of the mock record): Pause is HOLD (state 6 shows both names); FA-61 as answered over 44 § 2.1 (a manual move keeps the badge, no demotion); "End of song" in NEXT; the suggestion card's words are new; the shadow day shows one line and no strip.
- **Numbers.** Run card **206 code lines** in the mock (the estimate V14 commits to; Run row cap 350, 144 left); health page 71 (V13s's row estimate 150); strip 18, net +5 after the heard-words line goes. Contrast: `--accent-strong` fails AA text at the shipped 4.467 and the mock carries #5457e8 (5.377); `--field-border` fails at 1.222 and the mock carries #666680 (3.097–3.553); chips: dark on amber 9.197, dark on green 8.668, white 20 px bold on red 3.763 (large text), white on the strip's grey 4.834. V14 decides the shipped values (the ponytail pair #585ae6 / #707090 is recorded beside).

## 2026-11-28 — V18 slice 1 (comparator, `v18/final` off 155180e; lanes `v18/10x` 72b1405 and `v18/ponytail` 0d7602f off 82ddbf0): the minder card v0's words, the rota's columns, the checklist line; the six rulings
Record: `reviews/2026-11-28-v18-slice1-comparator.md` (§ 2 rulings, § 3 base and grafts), beside the lane records `reviews/2026-11-28-v18-slice1-10x.md` and `reviews/2026-11-28-ponytail-v18-slice1.md`. Kit and docs only: d7c5f24 (the ponytail kit commit cherry-picked), 64a1bc2 (the grafts and rulings), then the records commit. The card is written for what exists on its date (Simple mode: the switch, the light with one sentence, Call for help; Presenter in front; no Run screen; no HOLD, Back one or STOP FOLLOWING, FA-58): `kit/templates/minder-role-card.md`, **350 words on its prose lines** (374 by `wc -w`), 45 lines, one page at 14 pt (`<!-- print: A4/Letter, 14 pt -->`).
- **Who the card is for.** One volunteer from the slide team at the booth PC on a WorshipTools Presenter Sunday, read once before the service and glanced at under stress: three sections in the order of the day (Before, During, After), one job per sentence, 54 sentences averaging 6.1 words, the longest 23.
- **The pitch** ("You don't run slides. You make sure the machine is allowed to.", the prompt's words) is the second line; every other line follows from it: Presenter in front, hands off the keys, each song left on its blank.
- **Shadow Sundays (ruling a, kept from the ponytail lane).** Line 10: on a shadow Sunday voxxa moves nothing, so the minder runs the slides as always and still fills in the card. Spec § 4.13 stage 0 and § 7 item 6: the first Sundays this card is used are scored shadow Sundays with a minder at the PC; without the sentence, "hands off the keys" leaves the screen where it is.
- **The light** (lines 16–19) uses the four colours of `docs/quick-start.md` § 3 and the two Presenter amber asks of the runbook, in the volunteer's words, never the app's sentences (V10 approves those, FA-62; card v1 quotes them). From the 10x lane: "do that one thing, then leave the keys". Not taken: "Choose Songs when the checklist says so" (the mode for today is the tech lead's, prompt 06 step 6; the GUI has no shadow switch, so the card cannot name a switch position for a shadow Sunday).
- **The three rules** (lines 23–25) are the prompt's three. Rule 1 carries FA-61's answer (a manual click re-anchors: "voxxa follows on from the slide you chose"). Rule 2 gives its reason (a double press, SRE failure mode 13). **Rule 3 (ruling b):** "A song added this morning is this month's manual song. You run its slides; the tech lead leaves it out of voxxa's list. When it ends, click the next song in Presenter on its blank slide; voxxa carries on." The minder's action and the tech lead's in one clause; the ponytail's "voxxa has not learned it" (a reason about rehearsal learning) is dropped; prompt 06's morning-change rule (slice 2) must say the same.
- **After (ruling c):** the two-row table for song position, slide number and what happened (never the words on the slide), then Presenter's **Clear All**, then voxxa **Off** (44 § 2.5 step 6; the runbook: voxxa cannot clear Presenter's screen), then one message to the tech lead today; the tech lead talks to the worship leader; the blameless line from the 10x lane, "Nobody is blamed; the review needs your numbers" (prompt 07 reads the notes as context).
- **Roles, never names:** "the tech lead", "the worship leader", "the minder". Blanks for the printed copy only: Sunday, Minder, "Tech lead (printed copy only)". No "AI" (FA-70); "voxxa" lower case throughout; the rule of the room closes the During section with its plain reading, "A blank beats wrong words."; the foot note, "Card v1 (FreeShow, with the Run screen) comes with V14.", is the last line so v0 is never taken for the final card.
- **Rota words (rulings d, e).** The rules sit in `kit/templates/rota.README.md` (5 lines, 147 words), not a `#` row: every kit CSV keeps its header on line 1 and a spreadsheet import takes that row as the header (both lanes chose this). FA-69 as answered: three names from the slide team, one or two may start, the founder may fill in until there are more; one Sunday each; no name twice in a row; names stay on the church PC (no git, no cloud, no e-mail, no photo; a real name never goes into the kit). `pressed_record` is the rehearsal capture by that Sunday's minder on rota, no when a voice had no consent (45 § 5 task 4; the V18 block task 8); `tapper` the consented volunteer, one Sunday in four, blank otherwise (FA-66, FA-71); `manual_song` a plan position, never a title, on one Sunday a month (F6; rows 3 and 7); `notes` song positions and slide numbers only. Dates: the eight Sundays from 2026-12-06, the kit's example date in five files; the pilot's Jan 10, 2027 is a church fact that stays on the church PC.
- **The checklist line (ruling f):** `Minder: ____  Tapper: ____  Manual song: ____` exactly as the prompt writes it, on its own line (a two-space hard break so a renderer keeps it so), with one sentence under it saying what each blank is for; +3 lines, nothing else in the file changed. Its pre-existing pedal and Pause lines (`:26`, `:46-48`) contradict the card until V13a; V13s's rewrite settles them (handoff).
- **Not written (slice 2, after V10's approved words):** the ten-minute session, the drill and its six fault cards, the worship-leader card, prompt 10, the skill, the "founder's week" README section, the prompt 05/06/07 edits, card v1. No congregation notice at all (FA-70).

## 2026-11-30 — V19a (build lane, `v19a/build`): the interface audit, the overhaul spec and the founder's five questions
Records: `reviews/2026-11-30-v19a-interface-audit.md`, `specs/2026-11-30-interface-overhaul.md`, ADR-037 (Proposed), `specs/2026-11-30-prompts-v19.md` § V19b.
- **The outcome the spec serves:** a minder in a dim room reads voxxa's state in under a second and holds or stops it without hunting;
  nothing reads as generated. Five interface stories US-UI-01 … 05, each with a failure case (spec § 1).
- **Verdicts:** all nine shipped screens "Ship with fixes"; Cat-A 0, Cat-B 12, Cat-C 11 (measured on the mock; the real app not run).
- **Product calls proposed (each the founder's):** the accent from the circle logo, B "ring teal" (FA-81); dark only, a light theme costed at
  about 40 GUI lines (FA-82); red only for stop and problems, so Listening and Call for help lose their red (US-UI-04); Call for help gets the
  secondary look, a findability trade-off recorded in spec § 6 (revisit if volunteers miss it in the ten-minute session).
- **Words:** no sentence changed. Nine rows (S1–S9) wait for the founder's cells (FA-83): the stage's "Holding" (collides with HOLD) and
  "Blank — no match", raw error text in four help and first-run sentences and in Settings, "Whisper Models", the tray item.
- **Order (FA-84, recommended (a)):** V19b slice 1 (tokens and reduced motion) before V14, so V14 builds the Run card once on final tokens;
  slices 2–5 after V14; slice 5 (the stage) only if V14 has not taken the strip.

## 2026-12-02 — V19b slice 1 (build lane, `v19b/build`): the look on the shipped screens (UI consultant)
Records: `reviews/2026-12-02-v19b-slice1.md` (the screenshot list by state, § 4), ADR-037 (its decisions 1–5 now built).
- **The founder's answers applied:** B, the ring teal with dark text (FA-81); dark only (FA-82); no sentence changed (FA-83: S5, S6 and S9 keep their
  words; the approved rows belong to slices 3–5); slice 1 before V14 (FA-84); FA-85's conditions (hex yes, the accent set yes, red reserved yes,
  the still constant tier judged on the screenshots); FA-102's hold reads plainly (amber chip and a static BLANK pill on the stage, amber light
  and sentence in Simple mode).
- **Law Pass on the built screens** (420 px and 200 %): S-01 one primary action, the switch, the only accent fill on the screen; the groups
  survive a blur (switch, status box, NOW, the two links at the bottom); nothing to recall; no motion. S-04 the Listen button is the largest
  control and the only accent outline, filled with its word while listening; the badge carries the state's word. S-08 the chip and the pill read
  at 14 px bold with dark text on amber or green; no red anywhere on the stage.
- **The still constant tier:** `v19b-420-01` … `-06` and `-10` … `-12` with their 200 % twins are the evidence (record § 4); a state that reads as
  unfinished is the review transaction's to name (FA-85's measure).
- **Trade-off kept from spec § 6:** Call for help is the quieter secondary look so red means stop or a problem; revisit if volunteers miss it in
  the ten-minute session. **The wordmark:** the circle carries no name, so "voxxa" is set in type beside it, lowercase, at the title size.
