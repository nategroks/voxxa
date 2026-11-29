# Ponytail review — V3e, agent half (2026-11-29): the review transaction

The single review transaction for step V3e (FA-80, 2026-11-29): the build lane's branch `v3e/build` (draft PR #198, HEAD
`b399d93` off main `17468f8`) reviewed once with three lenses and the QA gates, fixed on the same branch, then merged when
green. Prompt: `specs/2026-11-26-prompts-round-3.md` § V3e. No Rust in this step, so no cargo ran. Nothing was run against
FreeShow or Presenter: both scripts ran only against their built-in fakes on 127.0.0.1. Safety: no microphone, no audio
device, no installed app, no key pressed in any application; FreeShow's source was read at commit `c84386f3` through two
read-only GitHub API file reads (public, GPL-3.0); the private folders untouched except the scan-terms file, read by
`grep -f` and never printed; no lyric or heard word read or printed; no process left running.

Commits added by this review (`git log b399d93..HEAD`): **2aac578** (the two scripts, the CI time bound, the skill's line
count), **905f32e** (checklist, probe sheet, binding note, tickets), **a70d051** (merge of main `c4470b7`, PR #197 V10, at
the orchestrator's request; two record conflicts resolved by keeping both sides), then this records commit.

## 1. Lens 1: ponytail-review (level full) on `git diff origin/main...HEAD`

What this change does: two stdlib lab scripts that move FreeShow's output through its HTTP API and read back the slide ids
and index only (a fixed probe sequence, and a verify helper for the private lab), a founder checklist and probe sheet so
the founder can measure FS1–FS14 and LR1 on the booth PC, a binding-note update and the CLAUDE.md FreeShow facts. Load
assumed: one person, one run, on one PC; the scripts are run by the founder by hand and by CI as self-tests.

| # | Finding (file:line at `b399d93`) | Verdict |
|---|---|---|
| 1 | **Must fix.** The probe ran its ten moves back to back (about a second in all), so the founder could not compare each printed `slide_index` with the booth monitor; FS5 counts exactly that ("matches the screen after every move, count of 10"), and FS5 is in the go rule (`freeshow_probe.py:80-82`; checklist row 4 said "after each move look"). | **fixed**: `--pause S` (default 3) after each read-back; checklist row 4 reads "moved" from the screen |
| 2 | **Must fix.** Checklist rows 5–6 (FS8, FS11) gave `voxxad --shadow --model small ... --minutes 3`: voxxad parses no `--minutes` (`src-tauri/src/cli/voxxad/cli.rs:44` rejects it as an unknown argument) and needs `--setlist` plus `--stdin-audio`, `--device` or `--replay`; and voxxad on this main prints no pass time and no dropped-hop count (`main.rs:165-171`, the stop line carries the reason only). The founder's one weekday session would have stopped at row 5. | **fixed**: a command that runs (`--setlist src-tauri\tests\fixtures\voxxad\pd-hymns-setlist.json --stdin-audio <public-domain recording> --realtime --shadow --model small`), restart until the minutes pass, the three cells "not available"; ticket 5 |
| 3 | **Should fix.** FS7 ("a chorus repeated by one call") was mapped to the probe's `A_index_3`, the first forward jump into the chorus, not a repeat (review file § 3 row 4). | **fixed**: new row 4b: a later verse put on the output by hand, then one `FreeShowOut.goto(2)` back to the chorus, `verified` confirms the ids |
| 4 | **Should fix.** FS2's LAN request used plain `curl`, which Windows PowerShell 5.1 maps to `Invoke-WebRequest`; the flags fail with a parameter error the founder could read as "refused". | **fixed**: `curl.exe` with the same POST as the 401 check, `000` means refused; a second device confirms when the PC's own address answers (Windows can treat it as local traffic) |
| 5 | **Should fix.** The summary's median and p95 included `get_shows`; with 12 samples the p95 is the slowest one, so a slow `get_shows` would be reported as the verify latency's p95 (`freeshow_probe.py:62`). | **fixed**: `get_output` calls only; key renamed `get_output_calls` |
| 6 | **Should fix.** `freeshow.json` `goto_scope_note` said "V8b's loader accepts it"; no loader reads `goto_scope` at all today (no `.rs`, `.py` or `.ts` reader). | **fixed**: "no loader reads goto_scope yet, so V8b's loader must accept it" (also review file § 7) |
| 7 | Note. The probe sends the no-key request first (the prompt lists it last) and stops unless it gets 401, so no write action reaches an API without a password. | accepted deviation (fail-closed) |
| 8 | Note. `FreeShowOut.goto`'s last poll can end up to one request timeout after `timeout_s` (the read started before the deadline); the logged ms is the true value. | noted, not changed |
| 9 | Note. FS4's `index: 1` is a no-op when slide 1 is already on the output (the precondition); `A_index_2`'s `slide_index` 1 is the deciding cell, and a 0-based wire would still show as `A_index_1` mismatching. | noted |
| 10 | Note. `--record` is written once at the end; a Ctrl+C mid-run leaves the stdout rows only. | noted, not changed |

Lean: nothing to delete; both scripts sit at their caps (150 / 150, 100 / 100), the CI step is two lines. Verdict after the
fixes: Ship.

## 2. Lens 2: built-in code review (`/code-review medium 198`)

| # | Finding | Verdict |
|---|---|---|
| CR1 | One immediate `get_output` after a 204 can be stale, making shape A look unmoved. | **fixed in the checklist**: "moved" is read from the screen during the pause; a row that disagrees with the screen is an FS5 miss. The single immediate read stays: it is the prompt's sequence and exactly what V8b's one re-read will see |
| CR2 | `goto` ignored the jump's reply; a failed jump could end as `timeout` or `verified`. | **fixed**: no 204 → `send_failed`; self-test case (a wrong key). One timeout for both requests and window kept (LR1 uses the 0.75 s default) |
| CR3 | The probe's median is a getter round trip, not move-to-verified, yet the edit list set the helper's timeout to 3 × it. | **fixed**: § 2 names it the `get_output` round trip and adds LR1's act-to-`verified` median; edit list item 2 uses the 0.75 s default for LR1 |
| CR4 | The helper keeps the first show; after an operator song change the next jump names the old show and FreeShow loads it again. | **fixed in docs**: edit list item 3 (never change the show mid-run); ticket 2 row for V8b. Code unchanged (a pre-read per jump costs a round trip and a line the cap does not have) |
| CR5 | A jump could go out without `layoutId` (`select_show` without a layout, or a layout failing the id test). | **fixed**: `select_show(show_id, layout_id)` needs both; `goto` returns `no_target` without both; the verify compares the whole `(show, layout, index)` |
| CR6 | Identifier-like dict keys print; `slide_index` printed raw; § 8 claimed both self-tests plant the sentinel as a key. | **partly fixed**: `slide_index` only as an int; § 8 corrected. Keys: note N2 (§ 3) |
| CR7 | `--show-id` without `--layout-id` mixed two shows' ids. | **fixed**: both flags or neither |
| CR8 | A non-dict `slide` crashed the run; the record is written only at the end. | **partly fixed**: no crash (`dig`); record-at-end noted (#10 above) |

## 3. Lens 3: security review (the `backend-design:security-reviewer` agent on the diff, then the repo's own checks)

| # | Finding | Verdict |
|---|---|---|
| S1 | `urlopen` uses environment and Windows proxy settings and follows redirects, keeping the `Authorization` header: a set proxy or a 3xx from a program squatting on the port could carry the key off the PC. | **fixed**: `post` uses `http.client` straight to 127.0.0.1 (no proxy, no redirect). The self-test sets `HTTP_PROXY` and still passes; the old code stops on it (checked) |
| S2 = N2 | `shape()` prints a dict key that matches the identifier pattern; a word-like key would print. | noted, not changed: the prompt asks for the reply key names (FS5 needs them); FreeShow's `get_output` keys are field names and `get_shows` keys are generated show ids; this step's FreeShow holds only public-domain shows (safety line); a dict past 12 keys prints as a count |
| S3 | `slide_index` copied raw; a non-dict `slide` crashed. | **fixed** (as CR6, CR8) |
| S4 | `freeshow.json` keeps `get_show` in `getters_allowed` and `parsed_only`, while the prompt's facts list it among the text getters. | noted, deviation for the founder: the binding follows the integration ruling recorded in its own `never_read_note` and `parsed_only_note` (V17); neither script calls `get_show` |
| S5 | `--record DIR` has no path rule. | noted: the checklist sends it to `<church_root>\reports\`; the rows hold shapes, ids and numbers only |
| S6 | Binding `default_port` 5506 vs the probe's 5505. | **checked and fixed in docs**: at `c84386f3` the WebSocket server is `http.createServer(app)` on the same Express app (`src/electron/utils/api.ts:54`), so a POST to 5505 reaches it (source notes fact 15); checklist row 4 now says to rerun with `--port 5506` if 5505 refuses |
| S7 | The URL's scheme and path are ignored. | noted: the host is pinned |

Repo checks: no Rust change, so voxxa's own HTTP binding is untouched; the token travels only in the `Authorization`
header from `VOXXA_FS_KEY` (both self-tests assert it); no text getter is sent by either script; the only key-like
string in the diff is the made-up self-test token; the test words are made up ("zorblax"); no file under
`src-tauri/tests/fixtures/freeshow/`; no FreeShow data, id or password committed (the fakes use `s1` and `l1`).
`/security-review` was invoked and refused to run: it needs the session's working directory to be a git repository, and
this session's was not (the worktree is reached by absolute path). The agent review and the checks above cover the
same diff.

## 4. QA gates (final tree)

| Gate | Result |
|---|---|
| `freeshow_probe.py --self-test` | pass, 0.8 s (local, Python 3.9.7); asserts: no leak of the made-up text or key, 401 row, shape A moves, shape B does not, key only in `Authorization`, a set proxy not used |
| `freeshow_out.py --self-test` | pass, 1.4 s; outcomes 4 → 5 (`verified`, `verified` backward, `mismatch`, `timeout`, `send_failed`), no leak, loopback only |
| CI self-test step | ubuntu `budgets` job, about 3 s, loopback fakes only, no network; `timeout-minutes: 1` added as the hard bound |
| `python scripts/loc_budget.py` | exit 0; no row touched (wiring 1,308 / 1,438; everything else 894 / 904; presenters 1,396 / 2,000; driver `freeshow.rs` 128 / 400). Lab scripts (uncounted) 249 → 250 / 250 |
| Media guard (the `ci.yml` check, run locally) | 0 refused; 435 tracked paths before the merge, 444 after |
| `kit/tools/kit_check.py` | not present |
| Lane scan, every commit's added lines | build commits (16 files): 0 term hits; 3 regex hits, all the prose word "bearer" followed by a word (the scan is case-insensitive), no token or credential. Review commits 2aac578 and 905f32e: 0 / 0. Merge a70d051 (19 files from main): 0 / 0 |
| CI on PR #198 | 6 / 6 green at `b399d93`; the re-run after this push is in the PR checks |

**Process finding for the look-back (layout spec § 4.4 regex; the spec is not edited here).** The build lane reported that
the regex's `C:\\Users\\` alternative makes GNU grep drop the IP alternative. Tested here: with the bytes intact (the regex
in a script file), GNU grep 3.0 finds both the path line and the IP line (2 of 2). Typed inline through this harness's
shell tool, `\\` arrives as a single backslash and the same grep finds nothing at all (0 of 2, exit 1), silently. The
lane's bracket form `C:[\]Users[\]` gives 2 of 2 both ways. Run the scan from a script file, or use the bracket form.

## 5. Prompt acceptance and exit checklist

| Item (prompt § V3e) | State |
|---|---|
| Probe `scripts/lab/freeshow_probe.py`: PEP 723, stdlib, flags, fixed sequence, redaction, key from the environment, ≤ 150 | present (150 lines; no-key request first, § 1 #7) |
| Verify helper `freeshow_out.py`: `FreeShowOut`, `goto -> (ok, how)`, `select_show` by id, self-test, ≤ 100 | present (100 lines; `select_show` now needs a layout id too) |
| Edit list for the lab helper, no lab text quoted | present (review file § 6, 9 items) |
| FS test card rows FS1–FS14 + LR1, paste cells numbers or yes / no | present as the sibling `presenter-test-card-fs.md` (deviation: the long card already uses FS13–FS14) |
| Founder checklist in order, weekday, booth monitor only | present (review file § 3; rows 2, 4, 4b, 5, 6 fixed here) |
| Review file: a row per FS item and LR1, numbers only | present, every row "not run" |
| LR1 scored; verdict go / no-go / Holyrics | **pending the founder** (cannot exist before his rows) |
| Record for V8b: body shape, index base, latency, key names, key paths | present as cited source facts; latency cells empty until FS5 and LR1 |
| FA-48 sheet with numbers; FA-44 recorded | **pending the founder** (lines present, numbers empty) |
| W1 resolution draft; dispatch song-select ticket | present (tickets 1 and 2; tickets 3–5 added notes) |
| Binding corrected (flat, `{app_slide1}`, show and layout, `goto_scope` unique layout, `require_password`, text getters in `refused`, facts in `note`) | present (V17's rewrite plus V3e's `goto_scope`); `get_show` stays parsed-only (S4) |
| No `src-tauri/tests/fixtures/freeshow/` file before the founder's redacted run | present (none added) |
| Probe's self-test in CI against the fake | present (and the helper's) |
| State files: decisions sde, qa, security; status; handoff; tickets; this record | present |
| Python ≤ 250 across both scripts; no new dependency; no Rust | 250 / 250; none; none |

## 6. Deviations

1. The no-key request runs first, not last (fail-closed; § 1 #7).
2. The FS sheet is a sibling file (build lane's deviation, kept).
3. FS8's pass-time median and p95 and FS11's dropped-hop count are "not available" from voxxad on this main (ticket 5).
   Neither is in the go rule (FS8's rule is the VRAM line with no FS11 stutter), so the verdict is not blocked.
4. FS7 is measured with `freeshow_out` after the probe (row 4b), not inside the probe's fixed sequence.
5. `get_show` stays in `getters_allowed` and `parsed_only` per the binding's recorded integration ruling, against the
   prompt's list of text getters (S4).
6. The three public-domain hymn `.txt` files are not in the repository (only `examples/amazing-grace.txt`); FS9 uses the
   kit's staged copies (ticket 4).

## 7. What the founder must still do

- Run the checklist in `reviews/2026-11-29-v3e-freeshow.md` § 3 on a weekday (F5's install first), FreeShow's output on
  the booth monitor only, and paste numbers, yes / no and key names into § 4 and the sheet; then the verdict line.
- Confirm or overrule deviation 5 (`get_show` parsed-only) before V8b builds its parser.
- Approve tickets 1–5 in `reviews/2026-11-29-v3e-tickets.md` for the FA-02 batch (ticket 5: voxxad's pass-time line).
