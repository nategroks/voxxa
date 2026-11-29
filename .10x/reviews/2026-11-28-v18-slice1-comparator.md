# V18 slice 1 — comparator record (`v18/final` off 155180e; lanes `v18/10x` 72b1405 and `v18/ponytail` 0d7602f off 82ddbf0)

Numbers, names and paths only. Unattended, 2026-11-28. Both lane worktrees read, neither modified; no worktree removed;
no cargo, no npm, no Python, no app, no microphone, no key pressed anywhere; the private scan-terms file read by `grep -f`
only, never printed. Method: both records, `git diff 82ddbf0..<lane> -- kit/` for each, `diff -u` of the two cards, the
two rota files, the two rota READMEs, the two checklist edits and the two `kit/README.md` edits; then the sources named
in the comparator brief: the V18 block of `specs/2026-11-26-prompts-round-3.md` (tasks 1a, 4, 8), spec § 4.7 and § 4.13
(the staging table), spec § 7 item 6 (shadow Sundays, the two gates), `reviews/2026-11-26-r2-44-ui.md` § 2.5,
`reviews/2026-11-26-r2-45-consultant.md` § 5 V18, `reviews/2026-11-26-r2-43-sre.md` § 3, FA-58, FA-61, FA-66, FA-69,
FA-70, FA-71, `docs/quick-start.md` § 3, `docs/runbooks/presentation-app-not-reachable.md` (the Presenter steps), the
plan's calendar (`specs/2026-11-24-church-autoadvance-plan.md` § 2), the five kit files that use the example date
2026-12-06. The lane records are `reviews/2026-11-28-v18-slice1-10x.md` and `reviews/2026-11-28-ponytail-v18-slice1.md`,
committed as written; `writing-skills:plain-language` then `de-ai` on the final card.

**Result in one line.** Base the ponytail lane (its kit commit 2aeb3ad cherry-picked as d7c5f24); six rulings from the
sources; the 10x lane's better lines grafted in 64a1bc2; the card at **350 words on its prose lines** (374 by `wc -w` on
the whole file), 54 sentences, longest 23, 2 passives, 0 "AI", 0 control names; every gate green on every commit; lane
scan 0 private terms in every added line of every commit.

## 1. What the lanes built (both off 82ddbf0; both: card v0 with the print comment, the rota with eight placeholder Sundays and a five-line `rota.README.md`, the checklist line, the two README entries "v0 (V18 slice 1)", `rota.csv` listed private; plain-language pass done; scans 0 in added lines)

| | 10x (`v18/10x`, kit f60a787) | ponytail (`v18/ponytail`, kit 2aeb3ad) |
|---|---|---|
| Card | 346 words (`wc -w`), 315 prose, 36 lines; 55 sentences avg 5.7, longest 24; 2 passives | 357 words on prose lines (381 `wc -w`), 45 lines; 54 sentences avg 6.2, longest 17; 1 passive |
| Card content only here | "Choose Songs when the checklist says so" (grey); "do that one thing, then leave the keys" (amber); "Fill in its Minder, Tapper and Manual song line"; "Nobody is blamed for a wrong slide; the review needs your numbers"; two inline note blanks | the Shadow Sunday sentence; "Click the first song in Presenter and leave it on its blank slide"; rule 2's reason (the double press); rule 3's reason ("voxxa has not learned it") and the step after the song; a two-row notes table; the "Tech lead (printed copy only)" blank; "A blank is fine. Wrong words are not." |
| Rota | dates 2027-01-03 … 2027-02-21; tapper rows 4 and 8; `manual_song` 3 on rows 1–5, 5 on rows 6–8; `pressed_record` yes 6 / no 2; `notes` empty | dates 2026-12-06 … 2027-01-24; tapper rows 4 and 8; `manual_song` 3 on row 3, 5 on row 7; `pressed_record` yes 7 / no 1; one `notes` example `song 2 slide 4` |
| Rota README | heading + 4 bullets, 197 words; cites FA-66, FA-69; "no git, no cloud, no e-mail, no photo"; explains the no-`#`-row choice; "the consented volunteer who taps the truth"; "blank otherwise" | 5 sentence lines, 143 words; no FA numbers; "copy it into the church folder as `rota.csv`"; `pressed_record` = the rehearsal capture by that Sunday's minder, no when a voice had no consent |
| Checklist | +3 lines (the blanks line with long blanks, the note line, a blank line) | +2 lines (the prompt's exact blanks with the note in parentheses on the same line, a blank line) |
| `kit/README.md` | "the minder's one page for WorshipTools Presenter; v1 (FreeShow) comes with V14"; "eight placeholder Sundays, no names; the rules are in rota.README.md" | "the minder's one-page card for WorshipTools Presenter; v1 comes with V14"; "eight placeholder Sundays, "Name 1" to "Name 3"; rules in rota.README.md beside it" |
| `kit/private-folder.md:34` | a prose tag ("volunteers' names; never leaves this PC") | the file's right-hand tag column ("NAMES, never leaves this PC") |
| Open points | `rota.csv` not in `.gitignore` or the media guard (V5b) | the same; the morning-song assumption for prompt 06; the checklist's pedal and Pause lines until V13a; `kit/README.md:4` "AI agent" (tech-lead text) |

## 2. Rulings, from the sources

**2.1 (a) The Shadow Sunday sentence.** Ruling: **keep** (card line 10: "Shadow mode today? voxxa moves nothing: run the
slides as always and still fill in this card."). Sources: spec § 4.13 stage 0 is "voxxa in shadow on Presenter (today);
the volunteer drives the screen"; spec § 7 item 6 and its round-3 gate 1 need two scored shadow Sundays **with a minder at
the PC** before the default flips; the V18 block and 45 § 5 both say slice 1 "unblocks the first scored shadow Sunday with
a volunteer at the PC"; the checklist's "Mode for today" line reads "Shadow (voxxa listens and logs, moves nothing)". So
the first Sundays this card is used are shadow Sundays, and a minder who reads "hands off the keys" and clicks nothing
leaves the screen where it is: 43 § 3 row 15's case (voxxa moving nothing; the runbook line is "run the service by hand").
The 10x card has no such line. Taken: the ponytail sentence, 17 words.

**2.2 (b) The morning-song rule's wording.** Ruling: the card tells the minder what to do and the tech lead what to do in
one clause, with no reason about learning: card line 25, "**A song added this morning** is this month's manual song. You
run its slides; the tech lead leaves it out of voxxa's list. When it ends, click the next song in Presenter on its blank
slide; voxxa carries on." Sources: 43 § 3 row 13 (the double press: if the song stays in voxxa's list while the minder runs
it, voxxa in Songs mode presses keys on it too); the runbook's "Put `<song>` live in Presenter" path and the checklist's
lines 8–9 (an item voxxa does not follow sits between two songs; voxxa asks for the next song, so the minder clicks it on its
blank and voxxa carries on). The ponytail's "voxxa has not learned it, so" is a reason, not an instruction, and names
rehearsal learning (prompt 05's domain); the 10x rule had no step after the song and no tech-lead clause. Prompt 06's
morning-change rule itself is slice 2 and must say the same thing (handoff).

**2.3 (c) "Clear All" and "Off" after the service.** Ruling: **both, in that order**: Presenter's Clear All, then voxxa Off
(card line 38: "Press **Clear All** in Presenter. Switch voxxa to **Off**."). Sources: V18 task 1a's "then Clear All";
44 § 2.5 step 6 "Choose Off"; the runbook's "Voxxa can't clear Presenter's screen yet" (so Clear All can only be
Presenter's). Both lanes had both; the ponytail wording kept (the 10x: "Clear All in Presenter. Choose Off in voxxa.").

**2.4 (d) `pressed_record`.** Ruling: **the rehearsal capture, pressed by that Sunday's minder on rota; "no" when a voice had
no consent** (`rota.README.md:5`). Sources: 45 § 5 task 4 ("pressed record at rehearsal"), the V18 block task 8 (prompt 05
gains "who presses record (the minder on rota)" and the guest rule: capture only if every voice has consent), FA-71 (the
labour rules). Both lanes read it as the rehearsal; only the ponytail README says who presses and names the no case. Taken:
the ponytail definition, with the 10x's "consented" and "blank otherwise" grafted onto the `tapper` column in the same line.

**2.5 (e) The rota's placeholder dates.** Ruling: **the kit's example date**, the eight Sundays from 2026-12-06 to
2027-01-24 (the ponytail's). Sources: the kit uses 2026-12-06 as its example in five files (`kit/private-folder.md:41`,
`kit/templates/church-setup-checklist.md:62`, `kit/templates/practice-session-checklist.md:12`,
`kit/templates/service.template.json:4-5`, `kit/templates/fixtures-manifest.template.json:25,33`), so the rota's first row
is the kit's own example service `2026-12-06-am`; the template is for any church, and Jan 10, 2027 is the pilot's dark
Sunday 1 (F7; plan § 2), a church fact that belongs on the church PC, not in the kit; the 10x's first row 2027-01-03 falls
inside the Christmas booth freeze (Dec 18 – Jan 3). All eight are Sundays (`date -d … +%a`).

**2.6 (f) The checklist edit.** Ruling: **+3 lines** against main (`service-day-checklist.md:5-7`): the blanks line exactly
as the V18 prompt writes it (`Minder: ____  Tapper: ____  Manual song: ____`), the one-sentence note on the next line, one
blank line. The ponytail's +2 puts the note in parentheses on the same line as the blanks, so the blanks are not their own
line; the 10x's +3 separates them in the source, but a Markdown renderer joins two adjacent lines into one paragraph, so the
blanks line ends with two spaces (a hard break) and prints on its own line in plain text and in a renderer alike. The 10x's
longer blanks (`______________`) differ from the prompt's text and are not taken. The note merges both lanes: "today's name
on the rota" and "taps the recording afterwards" (ponytail: plainer than "taps the truth"), "consented" and "else blank"
(10x), "a number, not a title" (10x).

## 3. Base card, grafts, trims

**Base: the ponytail card** (2aeb3ad, cherry-picked as d7c5f24). Completeness against the lane brief's list and the rulings:
every section in order, the pitch, the projector line, the four colours, the three rules with FA-61's wording, the notes
table, Clear All then Off, who to tell, the rule of the room, the v1 foot note, **plus** the Shadow sentence (2.1), the
runbook's "first song on its blank slide" step (line 11), a reason on rule 2 (the double press, 43 § 3 row 13) and the
tech-lead blank for the printed copy. Plain-language numbers: longest sentence 17 against 24, 1 passive against 2. Word
count 357 on prose lines against the 10x's 346 by `wc -w`: both "about 350".

**Grafts from the 10x lane (f60a787), in 64a1bc2:** card line 10 "fill in its Minder, Tapper and Manual song line" (the
only place the card points at the new checklist line); line 17 "do that one thing, then leave the keys"; line 39 "Nobody
is blamed; the review needs your numbers" (shortened from "Nobody is blamed for a wrong slide; …"; it replaces "Nothing else
leaves this PC", which the rota README now carries); `kit/README.md:105` "v1 (FreeShow) comes with V14";
`rota.README.md:4` "no git, no cloud, no e-mail, no photo" and "a real name never goes into the kit"; `rota.README.md:5` "the
consented volunteer" and "blank otherwise"; the checklist's +3 form (2.6).

**Not taken from the 10x lane, and why:** "Choose Songs when the checklist says so" (the mode for today is the tech lead's,
prompt 06 step 6; the GUI has no shadow switch: `grep -i shadow docs/quick-start.md src/simple/*.js` is empty, so the card
cannot tell a minder which switch position a shadow Sunday needs); the red line's "Tell the tech lead after the service"
(After 3 says it); the "Minder on duty" blank (longer); the rota dates (2.5); `manual_song` on every row (F6 says one song
by hand during one service a month: the ponytail's rows 3 and 7); the 10x README's FA numbers (a public kit file for a
church; the ponytail README cites none); the 10x's prose tag in `private-folder.md` (the ponytail's uses the file's
right-hand tag column).

**Comparator trims and edits on the ponytail text (64a1bc2):** "voxxa is off / is listening and waiting / is following the
song" → "off / listening and waiting / following the song" (the heading already names voxxa's light; −6 words); "A blank is
fine. Wrong words are not." → "A blank beats wrong words." (−3); "Tick every box, or write why not." dropped (the checklist
is the instruction; −7); the foot note's "Until then, this v0 card is the only one." dropped (the title says card v0; −9);
"Message the lines above" → "Message these lines" (−1); "comes with step V14" → "comes with V14" (−1); rule 3 rewritten per
2.2 and split into two sentences (the longest sentence 25 → 23). Net: 357 → **350** words on prose lines.

**Final card numbers** (`kit/templates/minder-role-card.md` at 64a1bc2): 374 words by `wc -w` on the whole file; **350** on
the prose lines (the print comment, the table rows and the horizontal rule stripped; the lanes' measure); 45 lines, 29
non-blank; 54 sentences, average 6.1 words, longest 23 (the amber line's third sentence); passives 2 of 54 (the pitch's
"is allowed to", the prompt's words; "Nobody is blamed", the blameless line), both kept; 0 words from the plain-language
jargon list and 0 from the de-ai vocabulary list; Flesch reading ease about 84 (an awk vowel-group estimate, not a library);
0 "AI", 0 "Voxxa", 0 em dashes; FA-58 control names (`F1[345]`, `F20`, HOLD, STOP FOLLOWING, health check, badge, pedal,
Stream Deck, Pause, Resume, Run screen): 1 hit, the foot note's "Run screen" (it names what card v1 adds). Sections: Before
(10 minutes), the light, During: three rules, the rule of the room, After, the tech-lead blank, the foot note.

**Rota (base the ponytail's, unchanged):** `sunday,minder,tapper,pressed_record,manual_song,notes`; 8 rows × 6 fields
(`awk -F,`); minder 1-2-3-1-2-3-1-2 (no repeat); tapper rows 4 (Name 2) and 8 (Name 3), never that row's minder;
`pressed_record` yes 7 / no 1 (row 5); `manual_song` 3 on row 3 and 5 on row 7; `notes` row 4 `song 2 slide 4` (the form
prompt 07 uses; labels and numbers, no words); dates 2026-12-06 … 2027-01-24, 8 of 8 Sundays. `rota.README.md`: 5 lines,
147 words after the grafts.

**Checklist:** 45 → 48 lines; lines 5–7 added; nothing else changed (`git diff 155180e HEAD -- kit/templates/service-day-checklist.md`: +3, −0).
**README:** `kit/README.md:105` and `:108` changed, 0 added. **Private folder:** `kit/private-folder.md:34` added.

## 4. Commits on `v18/final` (`git log --oneline 155180e..HEAD`, oldest first)

| # | Commit | Content | Files |
|---|---|---|---|
| 1 | d7c5f24 | cherry-pick of the ponytail kit commit 2aeb3ad (author and message kept; committer the lane identity) | 6 kit files, +53 −33 |
| 2 | 64a1bc2 | the grafts, rulings (b) and (f), the trims; the rota README and README-entry grafts | 4 kit files, +13 −12 |
| 3 | the records commit | this record; both lane records as written; "V18 slice 1" in `decisions/product-manager`, `decisions/qa`, `decisions/security` and their `_index.md`; the `status.md` bullet and Last Updated line; the `handoff.md` section | 12 files |

The lanes' records commits (72b1405, 0d7602f) are not cherry-picked: `status.md`, `handoff.md` and the decision files moved
on main (V8-lite) after the lanes branched; the records are written fresh against 155180e.

## 5. Gates (per commit; no cargo, no npm, no Python)

| Gate | d7c5f24 | 64a1bc2 | records commit |
|---|---|---|---|
| media-guard `run:` block (`ci.yml:181-215`, run as a script over `git ls-files`) | 425 tracked paths, nothing refused | 425, nothing refused | 428, nothing refused |
| lyric-key grep `git grep -nE '"(text\|lyrics\|slides\|words\|run)"' -- 'kit/**/*.json'` | empty (11 JSON files) | empty | empty |
| `git check-ignore -v` on every touched file | none ignored (6) | none ignored (4) | none ignored (12) |
| raw control bytes `git grep -lIP '[\x00\x0b]' -- kit/` | empty | empty | empty |
| index blobs `git ls-files --eol` | i/lf on all 6 | i/lf on all 4 | i/lf |
| lane scan (§ 6) | 0 private terms, 0 regex hits in added lines | 0 / 0 | 0 private terms in added lines; regex hits in added lines only in the copied ponytail record (its allowed class) |

## 6. Lane scan (layout § 4.4), counts per file, never a matched line

Scan 1 = the private terms file (9 lines, read by `grep -c -i -F -f`, never printed). Scan 2 = the regex. "full" = every
line of the committed file; "added" = the lines the commit adds.

| Commit | File | scan 1 full | scan 1 added | scan 2 full | scan 2 added |
|---|---|---|---|---|---|
| d7c5f24 | `kit/README.md` | 0 | 0 | 2 | 0 |
| d7c5f24 | `kit/private-folder.md` | 0 | 0 | 9 | 0 |
| d7c5f24 | `kit/templates/minder-role-card.md` | 0 | 0 | 0 | 0 |
| d7c5f24 | `kit/templates/rota.README.md` | 0 | 0 | 0 | 0 |
| d7c5f24 | `kit/templates/rota.template.csv` | 0 | 0 | 0 | 0 |
| d7c5f24 | `kit/templates/service-day-checklist.md` | 0 | 0 | 0 | 0 |
| 64a1bc2 | `kit/README.md` | 0 | 0 | 2 | 0 |
| 64a1bc2 | `kit/templates/minder-role-card.md` | 0 | 0 | 0 | 0 |
| 64a1bc2 | `kit/templates/rota.README.md` | 0 | 0 | 0 | 0 |
| 64a1bc2 | `kit/templates/service-day-checklist.md` | 0 | 0 | 0 | 0 |
| records commit | `.10x/decisions/product-manager/_index.md` | 0 | 0 | 0 | 0 |
| records commit | `.10x/decisions/product-manager/church-autoadvance.md` | 2 | 0 | 0 | 0 |
| records commit | `.10x/decisions/qa/_index.md` | 0 | 0 | 0 | 0 |
| records commit | `.10x/decisions/qa/church-autoadvance.md` | 3 | 0 | 10 | 0 |
| records commit | `.10x/decisions/security/_index.md` | 0 | 0 | 0 | 0 |
| records commit | `.10x/decisions/security/church-autoadvance.md` | 0 | 0 | 11 | 0 |
| records commit | `.10x/handoff.md` | 9 | 0 | 12 | 0 |
| records commit | `.10x/reviews/2026-11-28-ponytail-v18-slice1.md` | 0 | 0 | 2 | 2 |
| records commit | `.10x/reviews/2026-11-28-v18-slice1-10x.md` | 0 | 0 | 0 | 0 |
| records commit | `.10x/reviews/2026-11-28-v18-slice1-comparator.md` | 0 | 0 | 0 | 0 |
| records commit | `.10x/status.md` | 8 | 0 | 5 | 0 |

Scan 2's whole-file hits in `kit/README.md` (2) and `kit/private-folder.md` (9) are the pre-existing folder names used as
path names and media types named as types (the V5a comparator's classes). The records commit's whole-file scan 1 counts in
`decisions/product-manager/church-autoadvance.md`, `decisions/qa/church-autoadvance.md`, `status.md` and `handoff.md` are
the pre-existing pilot lines FA-12 (c) leaves; the ponytail record's two scan 2 hits are its own table rows naming the
private folders as path names (the allowed class); 0 private terms in every added line of every file.

## 7. Open points (all in `handoff.md`)

1. **V5b:** `rota.csv` is listed as private (`kit/private-folder.md:34`) but is in neither `.gitignore` nor the media-guard
   list (both lanes); V5b's church file-name guards and `kit_check` take it.
2. **V13s (and V13a):** `kit/templates/service-day-checklist.md:26` (a pedal or Stream Deck with F13, F14, F15) and `:46-48`
   (Pause, Resume, Off mid-song) name controls that do not exist before V13a and tell the minder to press keys; card v0
   says hands off. V13s's checklist rewrite (layout § 3.3) settles it; until then the tech lead strikes those lines on the
   printed copy (both lanes).
3. **V18 slice 2:** prompt 06's morning-change rule must match card rule 3 (the morning song is left out of voxxa's list and
   run by hand; the minder clicks the next song on its blank); prompt 05's "who presses record" is `pressed_record` as
   `rota.README.md:5` defines it; `kit/README.md:4` says "AI agent" (tech-lead text; FA-70 is about volunteer-facing text;
   slice 2 edits that file).
4. **Not measured:** the printed page at 14 pt (no application may be started; 29 non-blank lines).
5. **Process (from the 10x record § 6.11):** both lanes shared one session scratchpad and one lane's scratch file was
   overwritten from outside; this comparator used its own subfolder. Give each lane its own scratch folder, as
   `process.md` § 3 does for target directories.

## 8. Safety in this run

No app, build, dev server, cargo, npm, Python, microphone or audio device started; no key pressed anywhere; nothing under
the private folders opened except the scan-terms file, read by `grep -f` and never printed; both lane worktrees read, never
modified; no worktree removed; nothing pushed before the records commit; then, pre-approved: push `v18/final` only, the
draft PR, the CI watch, the merge when green; no tag; no force-push; no other branch touched; no secret; no connector; no
user-profile path in any repository file.
