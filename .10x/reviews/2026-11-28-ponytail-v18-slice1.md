# Ponytail lane — V18 slice 1 (2026-11-28)

Independent pass, as the process rule asks. The task: **slice 1 of plan step V18** in `specs/2026-11-26-prompts-round-3.md` § V18
(tasks 1 (a) the minder card v0, 4 the rota, 8's checklist line; kit and docs only), run from the orchestrator's lane brief. Method:
`ponytail` at level `full` and `ponytail-review`, then `writing-skills:plain-language` and its `de-ai` step on the card. Worktree
`C:/dev/v18-pony`, branch `v18/ponytail` off `origin/main` 82ddbf0. The 10x lane's worktree was not read. The user was absent: every
question ponytail would have asked is decided in § 2 and recorded; nothing was stopped on.

Commits (`git log --oneline 82ddbf0..HEAD`): **2aeb3ad** (the six kit files), then the records commit (this file, the three decision
files, `status.md`, `handoff.md`). Nothing was pushed; no PR, no `gh` command, no workflow ran anywhere.
Safety: no build of any kind (no `cargo`, no `npm`, no Python), no microphone or audio device, no GUI or installed app, no `voxxad`
or `voxxa-eval`, no key pressed in Presenter, FreeShow or any application, no recording, no private folder read beyond the scan-terms
file the scan command reads (never printed; 9 lines), no lyric or heard word anywhere. Scratch files (an awk script, the commit
messages, the record texts) live in the session scratchpad outside the repository.

## 1. What I built

| File | Change | Lines (+/−) |
|---|---|---|
| `kit/templates/minder-role-card.md` | Rewritten to card v0 for WorshipTools Presenter: a 14 pt print comment, title, two blanks (Sunday, Minder), the pitch, *Before the service* (the checklist, the first song on its blank with Presenter in front, the "never on the projector or the stream" line, the light's four colours), *During* (the three rules), the rule of the room with a one-line plain reading, *After* (a two-row notes table for song position, slide number and what happened; Clear All and Off; one message to the tech lead), a tech-lead blank for the printed copy, and the v1-with-V14 foot note. The draft's "notes for the voxxa team" block is gone (its sources are this record). | 34 / 30; 45 lines, 29 non-blank |
| `kit/templates/rota.template.csv` | Header `sunday,minder,tapper,pressed_record,manual_song,notes` and 8 rows: Sundays 2026-12-06 … 2027-01-24; `Name 1`, `Name 2`, `Name 3` rotating 1-2-3-1-2-3-1-2; a tapper on rows 4 and 8 who is not that Sunday's minder; `pressed_record` yes on 7 rows, no on 1; `manual_song` 3 on row 3 and 5 on row 7; one `notes` example (`song 2 slide 4`). | 9 / 1; 9 lines |
| `kit/templates/rota.README.md` (new) | Five lines: the title (copy the template into the church folder as `rota.csv`), the three-names rule with FA-69's relaxation, one Sunday each and no name twice in a row, names stay on the church PC and the filled file is private (`kit/private-folder.md`), the six columns' meanings. | 5 / 0 |
| `kit/templates/service-day-checklist.md` | Line 5 (and its blank separator): `Minder: ____  Tapper: ____  Manual song: ____` with a one-sentence note on the three blanks. Nothing else changed. | 2 / 0; 47 lines |
| `kit/README.md` | Tree entries `:105` and `:108` now read "v0 (V18 slice 1)" (the card: for WorshipTools Presenter, v1 with V14; the rota: eight placeholder Sundays, the rules in `rota.README.md`). No other change. | 2 / 2 |
| `kit/private-folder.md` | `:34`: `rota.csv` in `<church_root>` listed as NAMES, never leaves this PC. | 1 / 0 |
| Records | this file; `decisions/product-manager/church-autoadvance.md`, `decisions/qa/church-autoadvance.md`, `decisions/security/church-autoadvance.md` ("V18 slice 1"); `status.md` (the V18 slice 1 paragraph in the "Since V0" list with its Next pointer); `handoff.md` (a V18 slice 1 section after the V2 one). | records commit |

## 2. Assumptions and decisions (the user was absent)

1. **Rota rules in a sibling README, not a `#` row.** Every kit CSV (`songs.template.csv`, `licence-kinds.csv`, `repertoire-inventory.template.csv`) keeps its header on line 1 and a spreadsheet import takes that row as the header, so a `#` row would make the header row 2 on the church PC. The five rules do not fit one readable line either. `kit/templates/rota.README.md` is exactly five lines, as the brief allows; the README tree names it inside the rota's own entry, so the "two entries only" rule for `kit/README.md` holds.
2. **A Shadow Sunday sentence on the card** (`minder-role-card.md:10`). The kit starts every church in Shadow for two Sundays and V18 unblocks the first scored shadow Sunday with a volunteer at the PC; on such a Sunday voxxa moves nothing, so "hands off the keys" alone would stall the screen. One sentence; found by the review in § 3.
3. **`pressed_record` is the rehearsal capture by the minder on rota** (round-3 § V18 task 8: prompt 05 gains "who presses record (the minder on rota)" and the guest rule; `45-consultant.md` § 5 task 4: "pressed record at rehearsal"), not the Sunday desk recording. The README says so and names the no case (a voice without consent); the placeholder rows show yes on 7 Sundays and no on 1.
4. **Tapper on rows 4 and 8**, one Sunday in four (FA-66), a different name from that Sunday's minder (FA-71: a consented volunteer taps songs only, after the service; the minder is busy in the service and this spreads the labour).
5. **`manual_song` on rows 3 and 7** (one a month, F6), as plan positions 3 and 5; **`notes`** in the `song n slide m` form prompt 07 already uses for positions ("song 2"): positions and indices with their labels, never a title or a word from a slide.
6. **Dates** are the eight Sundays from 2026-12-06, the kit's own example date (`private-folder.md:41`), made up; checked with `date`.
7. **"Switch voxxa to Off" after the service** (`:38`) is not in the brief's list; kept (three words) because the switch exists today and `44-ui.md` § 2.5 step 6 has it. **"Clear All"** is Presenter's button, named as the brief names it; the card never names a key.
8. **Rule 3's "voxxa has not learned it"** (`:25`) assumes a song added on the morning stays **out** of voxxa's plan. If a tech lead adds it, voxxa in Songs mode would press keys on it while the minder runs it (a double press, `43-sre.md` § 3 row 13). The morning-change rule is prompt 06's (slice 2); flagged in `handoff.md`.
9. **The checklist line is its own paragraph** (a blank line, then the line): a line glued to the Date / Operator / Plan paragraph would render as one run-on line on a printed form. The diff is +2 lines, one of them blank.
10. **Light colours and the Presenter asks** are paraphrased from `docs/quick-start.md:27-36` and `docs/runbooks/presentation-app-not-reachable.md:17-19`, `:54-72`, in a volunteer's words; V10's approved sentences do not exist yet (FA-62), and the foot note (`:45`) says v1 comes with V14.
11. **FA-69 wording in `rota.README.md:2`:** three names from the slide team, one or two may start, the founder may fill in until there are more; "no name twice in a row" (`:3`) is written without a two-name exception because two names alternating satisfy it.
12. **`kit/README.md:4` ("let an AI agent (Claude Code) run the numbered prompts") is left.** The README is tech-lead text; FA-70 is about volunteer-facing text; the README is also slice 2's file (task 9). Noted in the Security entry and the handoff.
13. **`status.md`'s "Last Updated" line is left** for the comparator; the brief asks for the paragraph and the Next pointer only, with no rewrite of earlier text.
14. **One commit for the six kit files** (the brief's "three kit files" plus the README entries, the private-folder line and the rota README that belong with them), one for the records.

## 3. Ponytail review of the change (ponytail-review, on my own diff before the commit)

What this change does: it replaces the placeholder minder card with a one-page card v0 for WorshipTools Presenter, fills the rota
template with eight placeholder Sundays and a five-line README of rules, and adds one line to the service-day checklist, with the
README entries and the private-folder line that point at them. Load assumed: one church, one printed card per Sunday, one
spreadsheet opened by the tech lead on the booth PC; no tool reads any of these files.

**Must fix** (fixed before the commit)

1. **The card stalls the screen on a Shadow Sunday** (`kit/templates/minder-role-card.md:10-11`, first draft)
   - **What this is:** the card tells the minder to keep hands off the keys because voxxa presses them.
   - **Problem:** the kit's first two Sundays, and V18's first scored Sunday with a volunteer, run in Shadow, where voxxa moves nothing. A minder obeying the draft would let the slides stop.
   - **Fix (done):** one sentence in item 1: in Shadow voxxa moves nothing, run the slides as always and still fill in the card. 20 words.
   - **If we skip it:** the first Sunday the card is used ends with a stuck screen and a volunteer who did what the card said.

**Should fix** (2 and 3 fixed; 4 to 6 left, with the reason)

2. **`pressed_record` had no definition** (`kit/templates/rota.README.md:5`, first draft)
   - **What this is:** the column the brief lists as yes/no.
   - **Problem:** "record" could mean the Sunday desk recording (prompt 07) or the rehearsal capture (prompt 05); the two have different owners and different consent.
   - **Fix (done):** the README says it is the rehearsal capture by the minder on rota and that a voice without consent makes it no; the rows now show both values.
   - **If we skip it:** two tech leads fill the column two ways and prompt 07's scoring question ("was the desk feed recorded") gets the wrong answer.
3. **Rule 3 gave no reason** (`kit/templates/minder-role-card.md:25`, first draft)
   - **What this is:** a song added on the morning is run by hand.
   - **Problem:** without "voxxa has not learned it" a minder may try to let voxxa follow it, and nothing rehearsed it.
   - **Fix (done):** six words added; the sentence after it says what to do when the song ends.
   - **If we skip it:** one late or wrong slide on every morning addition.
4. **The checklist contradicts the card** (`kit/templates/service-day-checklist.md:25`, `:45-47`)
   - **What this is:** the checklist still lists a pedal or Stream Deck with F13, F14, F15 and a Pause / Resume / Next section.
   - **Problem:** those controls do not exist before V13a (FA-58); the card says hands off the keys; a minder reads both on the same morning.
   - **Fix (left):** outside this slice by the brief ("nothing else in that file changes"); layout § 3.3 gives the checklist rewrite to V13s. Recorded in the QA entry and `handoff.md` (the tech lead strikes the lines on the printed copy until then).
   - **If we skip it:** a volunteer looks for a pedal that is not there; no screen harm.
5. **`kit/README.md:4` says "AI agent"** (left): tech-lead text, not volunteer-facing (FA-70); the README is slice 2's file. Noted.
6. **`rota.csv` is not in `.gitignore` or the media-guard list** (left): kit and docs only in this slice; V5b owns the church file-name guards. `kit/private-folder.md:34` lists it as private. Noted in the Security entry and `handoff.md`.

**Nice to have** (left)

7. **The `notes` example carries the labels `song` and `slide`** (`kit/templates/rota.template.csv:5`): the brief says numbers and indices; the labels make the two numbers readable and prompt 07 writes positions the same way. Left.
8. **Page fit:** 29 non-blank lines at 14 pt (opinion: one A4 or Letter page with normal margins; a print preview was not run because no application may be started). If it spills, the two empty table rows (`:35-36`) are the first cut.

Verdict: Ship (1 to 3 fixed; 4 to 6 belong to V13s, slice 2 and V5b). Lean: −0 lines possible beyond what was cut (the draft's team-notes block, 5 lines, is gone). Not checked: the printed page; the second lane.

## 4. The card's word count and the plain-language result

| Measure (measured, the lane's awk pass on the committed card) | Value |
|---|---|
| `wc -w` on the prose lines (the print comment, table rows and the rule stripped) | **357** |
| Words in sentences (headings, list markers, blanks and markup stripped) | 337 |
| `wc -w` on the whole file | 381 |
| Lines / non-blank lines | 45 / 29 |
| Sentences; average words per sentence; longest | 54; 6.2; 17 (none over 25) |
| Flesch reading ease (estimate: syllable count by vowel groups) | about 87 |
| Passive-looking sentences | 1 of 54 (the pitch, the prompt's own words, kept) |
| Jargon-list and puffery hits (`plain-language`, `de-ai` lists) | 0 |
| Word grep for "AI", F13/F14/F15/F20, HOLD, Back one, STOP FOLLOWING, health check, pedal, Stream Deck, Pause, Resume | 0 |
| Capital "Voxxa" in the six files | 0 |

The brief's "about 350 words at most" is met on the first row. `rota.README.md`: 14 sentences, longest 19 words, Flesch about 76. The checklist line: 6 sentences, longest 19 words, Flesch about 84. The `de-ai` pass kept one "X is fine, Y is not" pair on the rule of the room, because a volunteer does believe a blank screen is the failure.

## 5. Gates and the lane scan (counts per file; never a matched line)

Gates on the kit commit 2aeb3ad: the media-guard job's `run:` block (copied from `.github/workflows/ci.yml:173-213`): **421 tracked paths, no media outside the 15 allowed recordings**; `git grep -nE '"(text|lyrics|slides|words|run)"' -- 'kit/**/*.json'`: empty (11 JSON files, unchanged); `git check-ignore -v` on the six files: none ignored (exit 1); `git ls-files --eol`: i/lf on all six (the working copies were written LF; HEAD is LF).

| Commit | File | Scan 1 (private terms, whole file) | Scan 1 (added lines) | Scan 2 (regex, whole file) | Scan 2 (added lines) |
|---|---|---|---|---|---|
| 2aeb3ad | `kit/README.md` | 0 | 0 | 2 (pre-existing: the `songs\` folder name) | 0 |
| 2aeb3ad | `kit/private-folder.md` | 0 | 0 | 9 (pre-existing: `songs\`, `recordings\`, media types as types) | 0 |
| 2aeb3ad | `kit/templates/minder-role-card.md` | 0 | 0 | 0 | 0 |
| 2aeb3ad | `kit/templates/rota.README.md` | 0 | 0 | 0 | 0 |
| 2aeb3ad | `kit/templates/rota.template.csv` | 0 | 0 | 0 | 0 |
| 2aeb3ad | `kit/templates/service-day-checklist.md` | 0 | 0 | 0 | 0 |
| records | `.10x/decisions/product-manager/church-autoadvance.md` | 2 (pre-existing, FA-12 (c)) | 0 | 0 | 0 |
| records | `.10x/decisions/qa/church-autoadvance.md` | 3 (pre-existing) | 0 | 10 (pre-existing) | 0 |
| records | `.10x/decisions/security/church-autoadvance.md` | 0 | 0 | 11 (pre-existing) | 0 |
| records | `.10x/handoff.md` | 9 (pre-existing) | 0 | 12 (pre-existing) | 0 |
| records | `.10x/status.md` | 8 (pre-existing) | 0 | 5 (pre-existing) | 0 |
| records | `.10x/reviews/2026-11-28-ponytail-v18-slice1.md` (this file) | 0 | 0 | 2 | 2 (the two folder names in this table's commit-1 rows, used as path names: the allowed class) |

Scan 1's whole-file counts for `status.md` and `handoff.md` are pre-existing mentions (FA-12 (c), no scrub); every added line is 0.

## 6. Not built, open questions

- **Not built (slice 2, after V10's approved words):** the ten-minute session, the monthly drill and its six fault cards, the worship-leader card, prompt 10, the `voxxa-minder-training` skill, the "founder's week" README section, the prompt 05/06/07 edits, card v1. No congregation notice (FA-70).
- **Open for the comparator:** the sibling README versus a `#` row (§ 2.1); the Shadow sentence's place (§ 2.2); `pressed_record`'s meaning (§ 2.3); "Off" after the service (§ 2.7); the morning-song assumption for prompt 06 (§ 2.8).
- **Open for V13s:** the checklist lines that contradict card v0 (§ 3.4). **For V5b:** `rota.csv` in the guards (§ 3.6).
- **Not measured:** the printed page at 14 pt (no application started).
