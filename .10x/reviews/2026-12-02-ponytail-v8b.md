# Ponytail review — V8b, FreeShow driver v2 (2026-12-02): the review transaction

The single review transaction for step V8b (FA-80, 2026-12-02): the build lane's branch `v8b/build` (draft PR #212, HEAD
`6b6b07f`, off main `a4e1cb3`; main `0f15d64`, records only since) reviewed once with three lenses and the QA gates, fixed on
the same branch, then handed back. Spec: ADR-032 (Accepted in V8b) and the plan § V8b; founder rules FA-102, FA-104, FA-55 (a),
FA-56 (a), FA-57. **Verdict: merge when CI is green** (§ 8). Safety: no microphone, no audio device, no installed app, no request
to the FreeShow or the Presenter on this PC, no ATEM, no LAN device; the private folders and every media file untouched; every
request in the tests goes to an in-process stub on the loopback address; FreeShow's source read in the clean 1.6.7 checkout
(tag `v1.6.7`, commit 436d4b6) and never modified; cargo in `C:\dev\v13a-pony-target`, `-j 2`, one command at a time.

Commits added by this review (`git log 6b6b07f..HEAD`): **5cf0165** (unblank puts back the slide blank hid; a jump lands while
the output is cleared; `dispatch::hold_unverified`; the stub clears its output on `clear_slide`; one new test; the docs and the
CLAUDE.md fact), **055b77d** (the song select takes the show named as the title, else the one show its words name, else asks;
two near-namesakes in the fixture; the select test extended), **4a4363b** (`VOXXA_FS_KEY` read for the FreeShow presenter only),
then the records commit (this file, the tickets file, ADR-032's status note, the INTEGRATIONS firewall sentence, status and handoff).

## 1. Lens 1: ponytail-review (level full) on `git diff origin/main...HEAD`

What this change does: the FreeShow driver sends every action with its fields at the top level of the body and the slide number
counted from 1, names the show and layout it read from the output before each jump, reads the output back once after every move
and holds voxxa (through `Sent`'s one setter) when the read-back disagrees or never comes, selects a song by its show id and
confirms the id, sends the API password only as a bearer header, refuses an API that answers without one, and refuses any jump
past the loaded song's slide count or the show's slide count before a request goes out (FA-102). An in-process `std::net` stub
pins FreeShow 1.6.7's contract for 18 tests. Load assumed: one GUI or one `voxxad` on the booth PC, one FreeShow, a few moves a
minute; each jump is two or three getters and one select, about 150–200 ms by FreeShow's 50 ms reply polling
(`electron/utils/api.ts:267`), under FA-104's second.

| # | Finding (file:line at `6b6b07f`; FreeShow lines at `v1.6.7`) | Severity | Verdict |
|---|---|---|---|
| 1 | **After a Blank, no slide of the same song went out and the screen stayed black.** `blank` sends `clear_slide` (`freeshow.rs:310`), which on 1.6.7 empties the output's slide layer: `clearSlide` → `setOutput("slide", null)` (`output/clear.ts:98-124`, `:122`; `setOutput` has no lock check, `helpers/output.ts:144-215`). `goto_slide` then read the output first (`freeshow.rs:329`) and `read_output` answered the error "no slide on its output" (`:171-173`), so every same-song Goto after a Blank (the conductor's smart blank, the operator's Blank button) failed before sending, and `drive`'s trailing unblank (`dispatch.rs:283-285`) was never reached. Case: Blank at an instrumental, then verse 2: nothing moves until a song chip. A song change worked only because the select puts the first slide up first. | high | **fixed** (5cf0165): `read_output` returns `None` for a cleared output; `goto_slide` reads through `on_output`, which falls back to the slide `blank` hid (`shown`); `jump` is the one send-then-verify. Test `freeshow_unblank_puts_back_the_slide_blank_hid` (a Blank, then the song's next slide goes out) |
| 2 | **`unblank` sent `restore_output`, which restores a Clear All only, and could put a stale output back.** `restoreOutput` returns unless `outputCache` is set (`output/clear.ts:59-60`); only `clearAll` → `storeCache` fills it (`:24`, `:36-57`), and `clearSlide` writes a different store (`outputSlideCache`, `:114`). Two cases: (a) after voxxa's own Blank the operator's Unblank did nothing (the screen stayed black); (b) if the operator had pressed Escape (Clear All) earlier in the session, `outputCache` still held that output (nothing but `restoreOutput` clears it, `:83`), so voxxa's unblank after a *verified* jump (`dispatch.rs:283-285`) restored the pre-Escape slide and background over the slide it had just confirmed, unverified. | high | **fixed** (5cf0165): `blank` reads the output first and keeps the slide it hides; `unblank` reads the output, sends nothing when a slide is on it (the operator's stays), else jumps back to the hidden slide and verifies it; `restore_output` leaves the send list (7 actions). An unverified unblank holds like a jump's (`dispatch::hold_unverified`, also used by the goto). Same test, four cases: same-song Goto after a Blank, Blank then Unblank, a slide put up by hand while blank stays, a locked output holds |
| 3 | **The song select could pick the wrong near-namesake, confirmed by id.** `select_presentation` took the first show whose normalised name contained the title's words (`freeshow.rs:358`; `BTreeMap` order, so by id). Case: shows "Amazing Grace" and "Amazing Grace (My Chains Are Gone)", setlist title the second: `title_key` strips the bracket, both names contain the key, the pick is by id order, and the id check passes for whichever was picked: the wrong show is followed with the wrong slides on screen. `presentation_is` used the same containment, but there the operator chose and voxxa only checked. | medium | **fixed** (055b77d): the show named as the title wins, then the one named as the title without its bracket; otherwise the words must name exactly one show, or the select is `Ok(false)` and voxxa asks (FA-102: never a guess). Fixture: two near-namesakes; test `freeshow_select_refuses_a_title_without_a_show` covers the exact, the unique and the ambiguous case (its first run caught the review's own first rule, which let the bracket-stripped match win over the full name; corrected before the commit) |
| 4 | **The stub did not model `clear_slide`**, so the contract net could not catch 1 and 2: `clear_slide` fell through to the plain 204 and the output kept its slide (`tests/common/freeshow_stub.rs:288`). | medium | **fixed** (5cf0165): `clear_slide` empties the stub's output, locked or not, as FreeShow does; `restore_output` stays a no-op 204 after it (the real behaviour after a `clear_slide`); the header cites the lines |
| 5 | `voxxad` reads `VOXXA_FS_KEY` into `PresenterConfig.password` for every `--presenter` kind (`cli/voxxad/main.rs:313`): with the variable set, an OpenLP or OpenSong run would send FreeShow's key as its own password. | low | **fixed** (4a4363b): the key is read only for `freeshow`; one expression, wrapped by rustfmt to three lines (voxxad 597 → 599 / 600) |
| 6 | Note. `layout_len` keeps one show's slide count for the session (`freeshow.rs:182-194`): a show edited or switched to another layout mid-service makes a jump past the old count a hold (`SHORT_SHOW`), never a wrong move. FA-56's rule is that a followed song's layout does not change during a service. | note | noted; ticket row V8B-LAYOUT-CACHE (§ 7) |
| 7 | Note. The pre-read before each jump runs on the 750 ms verify timeout (`freeshow.rs:150-154`): a renderer stall there fails the Goto as a network error (no hold, nothing sent) and the next Goto tries again. ADR-032's "renderer stall" risk; holding on the read-back only is right. | note | no finding |
| 8 | Note. `disconnect` leaves `layout` and `shown` set (`freeshow.rs:287-293`); `base_url` is `None`, so nothing can be sent, and `connect` resets all three. | note | no finding |
| 9 | Note. An operator chip for the song already on screen re-selects (slide 1) then jumps: the chip's target is the song's first slide (`commands::jump_to_song`), so both bodies land on one slide; no flash. The lane's open question 1 (tickets file): yes, keep the select on every chip. | note | no finding |
| 10 | Note. Locks: `manual_step` and `jump_to_song` release the conductor before `dispatch` (`commands/mod.rs:613-622`, `:662-671`), the listen loop's `apply` drops its lock before the sink (`listen.rs:100-107`, `:116-117`), so the new `cond.lock().await` in `dispatch` (`commands/mod.rs:313`) cannot deadlock. | note | no finding |
| 11 | Note (lean). The never-call list is written three times (the driver, the test, the kit binding) and the test pins them against each other by string search (`tests/freeshow.rs:371-380`). The repetition is the pin; nothing to delete. | note | no finding |
| 12 | Note. The lane's open question 2: an `Unverified` goto leaves `sent` at the previous slide. Right: voxxa does not know where the app is, the hold flag says so, and `tell_gui` then tells the GUI nothing (the stage keeps the last confirmed slide). | note | no change |

Lean: `jump` replaces the send-then-verify lines in `goto_slide` (−3 there, +6 as one function); `hold_unverified` replaces the
five-line `inspect_err` in `drive` (−5, +9 as one function used twice). Net +37 code lines in `freeshow.rs` (269 → 306 / 400),
+3 in wiring, +2 in voxxad. Verdict after the fixes: Ship.

## 2. Lens 2: security (ADR-032 Decisions 8–9, FA-55 (a))

| # | Check | Verdict |
|---|---|---|
| S1 | The password reaches the wire only as `Authorization: Bearer`: `post` adds it with `bearer_auth` (`freeshow.rs:124-126`); the URL carries no query (`:252`); no body field holds it; FreeShow would also accept `?auth=` and body fields (`electron/utils/api.ts:20-36`), never used. Test 7 asserts every raw request line holding the token starts with `authorization:`. | clean |
| S2 | Never in a log, trace line, error string or GUI text: `connect` logs the base URL and a count (`:279`); the verify line is numbers (`:213-215`); `AuthRequired` displays "authentication required" (`presenters/mod.rs:185`); a reqwest error displays the URL, not a header; the GUI's `console.error("connect_presenter:", err)` prints that string; the help bundle's `redact` matches `pass` in any key (`help/mod.rs:40-67`) and the GUI's `localStorage` key is `voxxa.presenterForm.password`. Test 7 also asserts the ring log never holds the token. The password sits in the webview's `localStorage` in clear text (the lane's ticket V8B-PASSWORD-STORE). | clean; the store stays ticketed |
| S3 | The connect probe without the header: only a 401 proves a password (`freeshow.rs:263-272`; FreeShow `electron/utils/api.ts:135-138`, `checkAuth` `:38`); anything else is refused unless `require_password` is `false`; a network error ends the connect. Test 8. | clean |
| S4 | LAN exposure wording (`docs/INTEGRATIONS.md` § FreeShow: Tier A): REST and WebSocket listen on every interface (`:54-57`, `:121`), WebSocket with `cors: *` (`:65`); OSC binds every interface on UDP (`:166`, `:198`). All three check the password (`:135`, `:82`, `:178`). The sentence named TCP 5505 and 5506 only. | **fixed** (records commit, one line): UDP 5505 (OSC) added to the firewall sentence; the test card's FS14 row is the founder's (ticket row V8B-FS14-UDP) |
| S5 | `get_show` never sent (`NEVER_CALL` and the `SENT` allowlist, `freeshow.rs:53-76`, `:145-147`); `get_shows` only through `show_list` (`:226-231`), ids and normalised names kept; `get_show_layout`'s reply is layout refs: ids, indices, flags, `SlideData` (`types/Show.ts:180-194`, `:372-388`), of which only the count is kept (`:190`). No slide text in any log line (tests 6 and 11, the planted sentinel). The setlist title is never sent (select by id) or logged (test 11). | clean |
| S6 | The stub lives under `tests/common/` and is compiled only into the integration test through `#[path]` (`tests/freeshow.rs:14-15`); fixtures by `include_str!`. `Cargo.toml` and `Cargo.lock` are untouched on the branch (0 lines in the diff): no new dependency. | clean |
| S7 | `VOXXA_FS_KEY` read for every presenter kind (§ 1 #5). | **fixed** |
| S8 | voxxa's own HTTP API: untouched (no new route; `http_api/` not in the diff). | clean |

## 3. Lens 3: correctness against FreeShow 1.6.7 and FA-102

Every FreeShow claim read in the clean checkout at tag `v1.6.7` (commit 436d4b6); paths under `src/`, `actions/` =
`frontend/components/actions/`.

| # | Claim | FreeShow 1.6.7 | Driver / tests | Verdict |
|---|---|---|---|---|
| C1 | Fields at the top level, no `data` key | `electron/utils/api.ts:141` (`let data = req.body`), `:151` (passed whole to the action) | `send_action` (`freeshow.rs:145-157`); stub test `the_stub_ignores_a_nested_body_as_freeshow_does` | holds |
| C2 | `index` 1-based on the wire from voxxa's 0-based slide | `actions/api.ts:451-452` (`data.index--`) | `jump` sends `index + 1`; test 1 (`goto_slide(3)` → `index: 4`, `goto_slide(0)` → `index: 1`) | holds |
| C3 | Read-back shape `{slide: {id, layout, index, line}}`, 0-based | `apiHelper.ts:248` (`setOutput("slide", {id, layout, index, line: 0})`); `apiGet.ts:34-37` (`output.out`); getter reply `{...request, data}` `actions/api.ts:461` | `read_output` keeps the three fields (`:170-185` after the fix); test 2 | holds |
| C4 | 204 for non-getters and unknown actions | `electron/utils/api.ts:152-156`; an unknown action logs and returns nothing (`actions/api.ts:454`) | `post` maps 204 → `Null` (`:133`); the stub answers 204 to both; test 13 | holds |
| C5 | A song is selected before the jump on a song change | `name_select_show` and `id_select_show` set the editor's show only (`apiHelper.ts:35-57`); `index_select_slide {showId, index: 1}` loads the show (`:198`), uses its active layout (`:200-201`), and `outputSlide` sets the output (`:242-248`) | `dispatch::drive` selects on `new_song || operator` before `presentation_is` (`dispatch.rs:231-238`); `select_presentation` confirms the id by `get_output`; tests 5, 10, 12, 17 | holds; the block's `new_song && !operator` widened to the chip by the lane (deviation 9), kept (§ 1 #9) |
| C6 | Bounds against voxxa's map and the read-back | `getShowLayout` → `getLayoutRef(id)` (`apiGet.ts:21-24`, `helpers/show.ts:418-419`): one ref per layout slide; `selectSlideByIndex` indexes that same ref (`apiHelper.ts:200-206`) | `drive` refuses at or past `Conductor::bound` before any request (`dispatch.rs:209-213`); `layout_len` counts the refs and `goto_slide` refuses past them before sending; tests 15, 16, 18 | holds |
| C7 | Verify mismatch or timeout → hold, `mark_position_uncertain()`, no second move | a locked output drops the select without a word (`apiHelper.ts:243`); getter replies are polled every 50 ms for up to 10 s (`electron/utils/api.ts:267`) | `verify` (`freeshow.rs`), one read-back within 750 ms, `Unverified`; `hold_unverified` sets the flag for the goto and now the unblank; no retry; tests 3, 4, 14 and the new test's locked case | holds |
| C8 | No timers, no auto-advance in the driver | — | `grep -n "sleep\|Interval\|spawn\|timer" presenters/freeshow.rs`: the doc comment only | holds |
| C9 | `clear_slide` and `restore_output` | `clearSlide` → `setOutput("slide", null)` (`output/clear.ts:122`); `restoreOutput` only with `outputCache` (`:59-60`), filled by `clearAll` → `storeCache` (`:24`, `:36-57`) | the lane's `blank`/`unblank` assumed restore undoes the clear (§ 1 #1, #2) | **fixed** |
| C10 | `get_output` reads the first active output | `getOutput` → `getFirstActiveOutput` (`apiGet.ts:34-37`, `helpers/output.ts:656-671`, `:675-684`); `setOutput` targets every active output (`output.ts:152`) | on the booth both outputs carry the same slide unless the operator toggles one by hand | checklist row V8B-7 (§ 6) |
| C11 | FA-57: the 500 ms fade stays | nothing in the driver names a transition | `grep transition presenters/freeshow.rs`: none | holds |
| C12 | FA-56 (a): unique layouts | a repeating layout has more refs than voxxa's slides, so the show bound is loose but never refuses a slide the map defines | kit rule FS15 | holds |
| C13 | FA-104: a slide change within 1 s | each getter about 50 ms (`:267`), the select a few ms, the fade 500 ms | pre-read + (first time per show) layout + select + verify ≈ 150–200 ms plus the fade | holds (unmeasured live; V8B-2 counts the verify lines) |

## 4. QA gates (final tree)

All local on Windows 11, `CARGO_TARGET_DIR=C:\dev\v13a-pony-target`, `-j 2`, one cargo command at a time, toolchain as CI pins it.

| Gate | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 (final tree) |
| `cargo clippy --all-targets -- -D warnings`, and with `--features cli` | exit 0 both ways (final tree), 0 warnings |
| `cargo test --features cli`, before | **316** on main `a4e1cb3` (the lane's derivation from the test-function count; main not re-run); **333 passed, 0 failed, 1 ignored** on the lane's HEAD `6b6b07f`, re-run by this review (34 suites) |
| `cargo test --features cli`, after | **334 passed, 0 failed, 1 ignored** (final tree, 34 suites): one test added (`freeshow_unblank_puts_back_the_slide_blank_hid`), one extended (`freeshow_select_refuses_a_title_without_a_show`) |
| Replay / golden tests (`replay_determinism`, `replay_no_sockets`, `eval_numbers_only`) | green inside that run, unchanged (no conductor or eval change) |
| Media guard (`tests/media_guard.rs`) | green inside that run |
| `python -I scripts/loc_budget.py` (tokei 15.0.0) | exit 0. **presenters 1,397 → 1,547 (lane) → 1,584 (review) / 1,942**; **`freeshow.rs` 128 → 269 → 306 / 400**; **wiring 1,348 → 1,373 → 1,376 / 1,438** (`hold_unverified`); **voxxad 595 → 597 → 599 / 600** (§ 1 #5); conductor 1,169 → 1,177 → 1,177 / 1,200; everything else 895 → 895 / 904; GUI 2,860 → 2,869 → 2,869 / 3,000; Simple mode 450 / 600; no cap moved |
| `npm run build`, `npm run test:gui` | not re-run: the review touched no file under `src/` or `index.html` (the lane's run: built, 25 passed) |
| Lane scan (`lane-scan-regex.txt` from the file, `grep -E -f`, every added line) | **5cf0165** 0 hits / 170 added lines; **055b77d** 0 / 40; **4a4363b** 0 / 4; the records commit 0 / 178; the whole branch `origin/main...HEAD` 0 |
| CI on PR #212 | the lane's HEAD `6b6b07f` was green; the push runs the same jobs on the final head, and the orchestrator merges only when all are green (§ 8) |

## 5. Prompt acceptance (ADR-032 § D, the V8b block, FA-102)

| Item | State |
|---|---|
| Decisions 1–4, 6–11 in `freeshow.rs`; the trait's `select_presentation`, `presentation_id`, `require_password`, `Unverified` | present |
| The ten named tests plus the parser test, `capabilities_match_implementations` green | present (18 in the lane, 19 after the review) |
| Decision 5's select: by id through `index_select_slide {showId, index: 1}` (the 1.6.7 fact replaces `name_select_show`) | present; now exact-or-unique by name (§ 1 #3) |
| Decision 7's hold through `Sent`'s one setter, no retry | present; now for the unblank too |
| Decision 12 `voxxad --watch freeshow` | not built (voxxad 599 / 600; ticket V8B-WATCH, the lane's) |
| FA-102: both bounds before any request; no timer, no auto-advance | present (§ 3 C6, C8) |
| FA-55 (a), FA-56 (a), FA-57 | present (§ 3 C11, C12; § 2 S3) |
| Kit binding, test card rows V8B-1 … V8B-5, `docs/INTEGRATIONS.md` Tier A, ADR-024 § 2, ADR-006 amendment 1 | present; the docs gained the Blank/Unblank and the UDP 5505 sentences |

## 6. Founder's contract checklist for the booth (replaces the lane's § 6 where it differs)

Booth, weekday, no service. FreeShow 1.6.7 with its two outputs live as set up on 2026-12-01: the slides output on the Crestron
and the BMD HDMI, the lower third keyed on the Constellation (the founder watches the multiview); the API on the loopback address
with the stored key (FS13 set, FS14 in place); Presenter open; the test show (a unique layout, FS15) on the output. Numbers and
yes / no only; paste the cells into the test card rows.

| # | What to do | What to record |
|---|---|---|
| V8B-1 | Advanced → Presentation app → FreeShow; host as set, port 5506; the stored API key; Connect | connected: yes / no; FreeShow's log shows `get_output` then `get_shows`: yes / no |
| V8B-2 | Load the kit's test setlist; click the test song's chip; press Next once | the Crestron, the BMD HDMI and the keyed lower third all show slide 1 then 2: yes / no; `kind: verify` lines with `result: 0` in Advanced → Call for help → the log preview: __ of 2 |
| V8B-3 | PowerShell: read the key into `VOXXA_FS_KEY` (the lane's record § 6 step 3 has the two commands); `voxxad --setlist <the TTS fixture's setlist> --stdin-audio <the public TTS fixture> --realtime --presenter freeshow`; a song change in the fixture | the new song's first slide shows with no blank between: yes / no; `error` lines on stdout: __ |
| V8B-4 | Click three slides by hand in FreeShow; read the output after each (`scripts\lab\freeshow_out.py`, or Advanced → presenter state) | indices read back equal the clicked slides (0-based): __ of 3 |
| V8B-5 | PowerShell: one `curl.exe` POST of `{"action":"get_shows"}` to port 5506 without the key (the lane's record § 6 step 5) | HTTP code: ____ (expected 401) |
| V8B-6 (new) | With the test song on slide 2 by voxxa's chip: press voxxa's Blank, then Unblank. Then press Escape in FreeShow (Clear All), click slide 3, press voxxa's Blank, then Unblank | after the first Unblank the outputs show slide 2 again: yes / no; after the second Unblank they show slide 3 (not the pre-Escape output): yes / no; `kind: verify` lines added: __ of 2 |
| V8B-7 (new) | In FreeShow, turn one of the two outputs off, click a slide by hand, turn it on again; then press Next in voxxa | the two outputs and the lower third agree after voxxa's move: yes / no; an amber "FreeShow shows a different slide." appeared: yes / no |
| After | `Remove-Item Env:VOXXA_FS_KEY`; stop voxxad; leave FreeShow as it was | — |

A row that differs from the stub's contract is named in the test card cell; the stub is corrected in the same PR (ADR-024 § 5).

## 7. Deviations and tickets

Deviations from the brief: none by the review; the lane's ten (its record § 4) stand, with two more facts from this review in
ADR-032's status note (D8 the unblank, D9 the select rule).

Tickets added to `reviews/2026-12-01-v8b-tickets.md` (drafted, not filed; the FA-02 batch):
- **V8B-LAYOUT-CACHE** (§ 1 #6): `layout_len` keeps one show's count per session; decide whether a `SHORT_SHOW` hold should re-read
  the layout once before holding (about 3 lines), or stay as the FA-56 rule's tripwire.
- **V8B-FS14-UDP** (§ 2 S4): the test card's FS14 row names TCP 5505 and 5506; FreeShow's OSC listens on UDP 5505 with the same
  password check. Add UDP 5505 to the row and the firewall rule.
- **V8B-UNBLANK-CARD** (§ 6): rows V8B-6 and V8B-7 join the test card after FS15 once the founder runs them.

## 8. What the founder must still do

- Run the checklist in § 6 (V8B-1 … V8B-7) and paste numbers into the test card.
- Answer the lane's open asks: V8B-WATCH (FA-86 (a)), V8B-PASSWORD-STORE, V8B-SELECT-LAYOUT, V8B-TRACE, V8B-PREREAD.

Merge: the orchestrator, after CI is green on the final head (`gh pr ready 212`, `gh pr merge 212 --merge`); this review does not
merge. The merge commit's hash is on the PR.
