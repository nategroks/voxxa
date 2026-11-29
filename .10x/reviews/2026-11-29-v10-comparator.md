# V10 — comparator record (`v10/final` off main 17468f8; lanes `v10/10x` 55f6c7e and `v10/ponytail` 3ff9111 off 155180e)

Numbers, names and paths only. Unattended, 2026-11-29. Both lane worktrees read, neither modified; no cargo; npm only
(`npm ci`, `build`, `test:gui`, `test:gui:e2e`), headless Edge under the harness, stopped by the script; no app, no
microphone, no key pressed anywhere; the private scan-terms file read by `grep -f` only, never printed. Method: both lane
records, `git diff 155180e..<lane>` for each, the V10 block of `specs/2026-11-26-prompts-round-3.md` (the acceptance), then
the mock run on the final tree. Lane records: `reviews/2026-11-28-v10-10x.md` (the 10x lane's, copied under a dated name:
both lanes named theirs `2026-11-28-v10-run-mock.md`), `reviews/2026-11-28-ponytail-v10.md` and
`reviews/2026-11-28-ponytail-v10-run-mock.md`. The final sentence table, contrast numbers and line count are in
`reviews/2026-11-29-v10-run-mock.md`.

**Result in one line.** Base: the **10x lane** (mock commits 9e45ee7 and 7fef1c9 cherry-picked as 11e4a78 and fd4ce6e);
grafts from the ponytail lane: the node test of the tokens and contrast numbers (rewritten) with its `test:gui` line, three
sentence rows (R55–R57); `test:gui` 18 → **20 passed**, e2e **247 passed, 0 failed**; the founder's walkthrough and his
FA-17 / 21 / 58 / 60 / 61 / 62 answers are **pending** and every Founder cell is empty.

## 1. The two lanes against the prompt's acceptance

Both lanes: `tests/gui/` only, no Rust, no shipped GUI file, a mock page that runs from disk or under the e2e harness,
Pause shown as HOLD, FA-61 over 44 § 2.1 (a manual move keeps the badge, no demotion), a record with the sentence table and
an empty founder column. Differences:

| Acceptance item | 10x | ponytail |
|---|---|---|
| States on screen | **26** (16 Run incl. the shadow-day card, 7 health, 3 strip; the FA-21 checkbox) | 22 (15 Run, 7 health; the strip under the Run states) |
| Three badge phrases and symbols | yes | yes |
| NOW / NEXT, "likely" only with a confirmed practice run | yes | yes |
| Amber "Not sure. Holding slide n of m." | yes | yes |
| HOLD toggle, Back one, STOP FOLLOWING with its post-stop sentence | yes | yes |
| Health page: six rows in three colours, top line in three forms | yes | yes |
| Stage strip in three states, heard-words line gone | yes (states 24–26) | yes |
| **Shadow-day line on the Run card** | **yes (state 16; the card shows the one line)** | health page only; the Run card's line is listed as a skip |
| Resume card in both forms; suggestion card | yes | yes |
| Contrast: `--accent-strong`, `--field-border`, three chips | yes (#5457e8 5.377; #666680 3.097–3.553) | yes (#585ae6 5.224; #707090 3.615–4.147); pinned by a node test |
| Run card line count | 206 (markers, recounted 60 + 115 + 31) | 124 (a smaller mock, another rule) |
| Walkthrough | the founder's 30 min table and the 10-minute volunteer run (FA-07 b) | the founder's walk and the volunteer run (record § 6) |
| Smoke / e2e step | yes: 247 passed, 0 failed | yes: 242 passed, 0 failed |
| Node test of the table | none | `run_mock.test.mjs`, 3 cases; `test:gui` 18 → 21 |
| ui-consistency check against Simple mode | **yes**, one read-only agent with a planted-fault calibration; 12 differences reported, the fixable ones fixed in 7fef1c9, the rest kept on purpose (record § 9) | none (the lane ran `ponytail-review`) |

Both lanes' tests exist and pass. The base is the 10x lane because it covers every acceptance item (the ponytail mock lacks
the shadow-day Run card and has four fewer states) and its mock was checked against the shipped Simple mode. The ponytail
lane's node test is the better test discipline: it runs on Linux and macOS CI, where the e2e does not.

## 2. Rulings

1. **Base lane: 10x.** Reason above. The prompt prefers the lane whose e2e exists and passes; both qualify, so the
   acceptance coverage decides.
2. **Token values.** Keep the 10x pair in the mock (`--accent-strong` #5457e8, `--field-border` #666680). Both pairs pass
   AA; the ponytail `--field-border` #707090 has more margin (3.615 against 3.097 on `--surface-2`). V14 decides the shipped
   values (the record shows both, `reviews/2026-11-29-v10-run-mock.md` § 10). Spec § 4.7's 4.47 and 1.32 confirmed by both.
3. **Line count: 206.** The ponytail lane's 124 counts a mock without the shadow-day Run card by a different rule; 206 is
   the count between the markers, recounted here, and is the estimate V14 commits to (350 cap, 144 left).
4. **Pause = HOLD.** Both lanes agree (V14 re-scope; ADR-034 § 1); the 10x mock's state 6 carries both names so the founder
   can keep or drop "Pause".
5. **FA-61.** Both lanes show the badge unchanged after a manual move and the sentence "You moved it. voxxa is following
   from here." (the answered FA-61 over 44 § 2.1's demotion sentence).
6. **The founder's cells stay empty.** No sentence is marked approved; the table has 57 rows (R1–R57).

## 3. Grafts from the ponytail lane

| # | Graft | Where |
|---|---|---|
| 1 | The node test of the copied tokens and the contrast numbers, rewritten for the base lane's two token values (2 cases) | `tests/gui/run_mock.test.mjs` |
| 2 | `test:gui` runs the new file (Linux and macOS CI check the numbers; the page walk stays Windows only) | `package.json` (1 line) |
| 3 | Three sentence rows the base table lacked: the shipped between-items sentence, the song line, the kept Simple-mode controls (R55–R57) | `reviews/2026-11-29-v10-run-mock.md` § 2 |
| 4 | The ponytail pair of token values and its contrast numbers, shown beside the base pair | `reviews/2026-11-29-v10-run-mock.md` § 10 |

Not grafted: the ponytail mock itself (its seven-state health page matches the base's seven; no other state was missing from
the base except "Listening. Waiting…", shipped and not drawn); its two drafted health sentences (H6 "all rehearsed", H26 "moves
all 5 songs": the base's R35 and R48 stand); its `window.runMock` export (the base is a closed script; the node test reads the
CSS only).

## 4. Numbers on the final tree (Windows 11, Node 24.22, npm 11, Edge headless)

| Command | Main 17468f8 / lane baseline | `v10/final` |
|---|---|---|
| `npm run build` | ok | ok |
| `npm run test:gui` | 18 passed | **20 passed, 0 failed** |
| `npm run test:gui:e2e -- <scratch>` | 209 passed | **247 passed, 0 failed**, 0 CSP violations, 26 mock screenshots |
| `python scripts/loc_budget.py` | exit 0 | exit 0; GUI row 2,860 / 3,000 and Simple mode 450 / 600, unchanged; health check 0 / 450; no Rust row moved |

No budget row touched (`tests/gui/` is outside every row; no Rust; no shipped GUI file). The ui-consistency check was not
re-run: the 10x lane ran it on this exact mock (record § 9) and the comparator added no page, style or script change, only a
node test that reads the CSS.

## 5. Contrast, the final numbers (WCAG 2.2; `reviews/2026-11-29-v10-run-mock.md` § 3 and § 10)

`--accent-strong` #5457e8: white 5.377, on `--surface` 3.465, `--surface-2` 3.202, `--bg` 3.673. `--field-border` #666680: on
`--surface` 3.351, `--surface-2` 3.097, `--bg` 3.553. Today's values fail: white on `--accent` 4.467, `--border` on `--surface`
1.323. Chips: dark on amber 9.197, dark on green 8.668, white on red (20 px bold) 3.763 (large text, AA 3.0), white on the strip's
grey 4.834.

## 6. Lane scan and gates

Before each commit: the private-terms scan and the regex scan over the staged files (counts per file, never the matched
line), `scripts/loc_budget.py`; results in the commit's own entry below.

- Cherry-picks 11e4a78 and fd4ce6e: scanned as written by the 10x lane (its record: 0 hits in added lines).
- Graft commit and records commit: see the final message and the PR body; zero hits required, none allowed.

## 7. Open points

- The founder's walkthrough (`reviews/2026-11-29-v10-run-mock.md` § 5.1), his FA-17, FA-21, FA-58, FA-60, FA-61 and FA-62
  answers, and the one-volunteer run (§ 5.2, FA-07 b) are pending. V13s, V14 and V18 slice 2 use only the approved list; it is
  empty until he answers.
- The e2e walk runs on Windows CI only (as before); the node test runs on all three.
- The mock is never shipped; V14 ports the `@run-card` parts into `src/run/` with the approved words.
