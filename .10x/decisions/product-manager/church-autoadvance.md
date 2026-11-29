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
