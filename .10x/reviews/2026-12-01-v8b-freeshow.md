# V8b: FreeShow driver v2 (ADR-032), built and tested against the stub (build lane record)

**Status 2026-12-01: built on `v8b/build` off main a4e1cb3, one build lane (FA-80); the review transaction runs on the draft PR.
The driver is UNVERIFIED live until the founder's V8b contract checklist (§ 6) passes on the booth.**
Author: the V8b build lane (10x-Team prompt V8b, Phase 2 check of ADR-032 then Phase 4; Senior Engineer (integrations) + SDE +
Security Engineer + QA Engineer roles). No FreeShow, Presenter, microphone, ATEM, LAN device or installed app was touched; cargo ran in
`C:\dev\v13a-pony-target` with `-j 2`, one command at a time; FreeShow's source (tag `v1.6.7`, commit 436d4b6) was read in a
clean scratch checkout and never modified or copied. No lyric, heard word, private path or secret appears in any file of this step.

## 1. What landed, by file

| Task | File | What |
|---|---|---|
| 1 Driver | `src-tauri/src/presenters/freeshow.rs` (128 → 269 code lines of 400) | `send_action` builds `{"action": …, ...fields}` with no `data` key, from a send allowlist (`SENT`, `:50`) and never from `NEVER_CALL` (`:62`; `:144-159`); `post` sends the bearer as `Authorization` only and maps 401 → `AuthRequired`, 204 → `Null` (`:114-142`); `read_output` keeps `(slide.id, slide.layout, slide.index)` and drops the rest (`:161-175`); `goto_slide` reads the output, refuses with `OTHER_SONG` (`:48`) when it holds another show than the one selected, sends `index + 1` with `showId` and `layoutId`, then `verify` (`:304-316`); `verify` is one re-read within 750 ms, the numbers-only `[FREESHOW] trace {"kind":"verify",…}` log line, `Unverified(DIFFERENT_SLIDE)` on a mismatch or no reply, no retry (`:180-204`); `select_presentation` maps the title to a show id from `get_shows` (normalised as `presentation_is`), puts the show's first slide on the output and confirms the id (`:324-338`); `connect` probes once without the header, refuses with `NO_PASSWORD` (`:43`) unless `require_password` is false, then `get_shows` through the id-and-name parser `show_list` (`:206-212`, `:227-258`); `current_state` returns ids and the 0-based index (`:340-347`); `Capabilities::FULL` (`:219`). |
| FA-102 bounds | `freeshow.rs` `layout_len` and the check in `goto_slide`; `dispatch.rs` the check before the confirm; `src-tauri/src/aligner/mod.rs` `Conductor::bound` (+8, conductor row 1,169 → 1,177 / 1,200); `commands/mod.rs` and `cli/voxxad/main.rs` pass the count | a Goto at or past the song's defined slide count is refused before any request with the numbers and holds (`slide N is past the song's M slides`); a jump past the show's slide count (`get_show_layout`, ids and flags only, counted once per show) is refused before sending (`FreeShow's show has no such slide.`, the numbers in the log) and holds; the select names only a show matching the setlist's title. |
| 1 Trait | `src-tauri/src/presenters/mod.rs` (208 → 215) | `PresenterConfig.require_password: Option<bool>` (`:121-123`), `PresenterState.presentation_id` (`:154-156`), `CtlError::Unverified(&'static str)` (`:167-171`, Display `:186`), `select_presentation` default `Ok(false)` (`:222-227`). |
| 1 Other drivers | `openlp_v2.rs:227`, `propresenter7_rest.rs:216` | `presentation_id: None` in their state literals (+1 each). |
| 2 Dispatch | `src-tauri/src/dispatch.rs` (178 → 199) | `norm_name` and `title_key` as `pub fn` (`:115-129`), shared with the driver; `presentation_is` trusts the operator on an ids-only state (`:133-152`); the goto branch selects on `new_song || operator` before `presentation_is` (`:217-227`) and maps a goto's `Unverified` to `sent.mark_position_uncertain()` (`:231-239`). |
| 2 Wiring | `src-tauri/src/commands/mod.rs` (763 → 767) | `ConnectPresenterArgs.require_password` passed into the config; `dispatch` reads the song's bound under the conductor lock, releases it, then calls `drive` with it (FA-102). |
| 3 `--watch` | not built | the voxxad row has 3 lines left; ticket V8B-WATCH (`reviews/2026-12-01-v8b-tickets.md`). |
| 1 voxxad | `src-tauri/src/cli/voxxad/main.rs` (595 → 597) | `password: std::env::var("VOXXA_FS_KEY").ok()` in `connect_presenter`; the `--host`/`--port` usage line (`:38`) names it; the sink reads the song's bound under the conductor lock and passes it to `drive` (FA-102). |
| 4 Stub | `src-tauri/tests/common/freeshow_stub.rs` (new, about 290 lines; `get_show_layout` answers layout refs built from the fixture, `layout_len` configurable) | `std::net::TcpListener` on loopback port 0, one thread per connection: top-level fields, `index--`, 204 for non-getters and unknown actions, `{...request, data}` for getters, 401 JSON when a password is set and the bearer is missing or wrong, a lock flag, `land_on`, a reply delay from the N-th move; every request captured (target, headers, body, raw text). |
| 4 Fixtures | `src-tauri/tests/fixtures/freeshow/{get_output,get_shows,get_show_layout,unauthorized}.json`, `README.md` | reply shapes from the 1.6.7 source (cited in the README), made-up ids, public-domain titles, a planted sentinel word in the fields the driver must drop. |
| 4 Tests | `src-tauri/tests/freeshow.rs` (new, 15 tests), `src-tauri/tests/dispatch.rs` (+3, −1) | § 3. |
| 5 GUI | `index.html:205-206`, `src/main.js` (1,394 → 1,401), `src/simple/logic.js:12`, `src/simple/firstrun.js:72-75` (comment) | an API password field in the REST panel, shown for FreeShow only; sent as `args.password`; saved with the FreeShow form so `reconnectPresenter()` works at launch; restored into the field; `AMBER_ASKS` gains `DIFFERENT_SLIDE` and the other-song ask. |
| 5 Kit | `kit/templates/bindings/freeshow.json` | `app_versions` 1.6.7; `note`, `transport.http.note`, `identity_note`, `goto_scope_note`, `readback.note`, `parsed_only_note` rewritten with the 1.6.7 file:line facts and the select mechanism; `{app_slide1}`, `{item.project_item_index1}`, `require_password: true`, `verify_after_move: true`, `verify_timeout_ms: 750`, `keep_fields` and the never-call names under `refused` were already present and are now pinned by `freeshow_refused_actions_never_sent`. |
| 5 Test card | `kit/templates/presenter-test-card.md` (after FS15) | the V8b contract checklist V8B-1 … V8B-5 (§ 6). |
| 5 Docs | `docs/INTEGRATIONS.md` ("FreeShow: Tier A") | the tiers, the verify, the song select, no words read, the LAN exposure and the password and firewall in plain words, `VOXXA_FS_KEY`, `id_select_group` as a Companion convenience, unique layouts. |
| 5 ADRs | `032` (Accepted; status note), `024` § 2 (`{item.project_item_index1}`), `006` (amendment 1, the two tiers, FA-47), `CLAUDE.md` § FreeShow driver facts | — |
| State | `decisions/{sde,security,qa}/church-autoadvance.md` and their `_index.md`, `status.md`, `handoff.md`, `reviews/2026-12-01-v8b-tickets.md`, this record | — |

## 2. Budget rows (tokei 15.0.0, `python -I scripts/loc_budget.py` exit 0; caps unchanged)

| Row | a4e1cb3 | v8b/build | Cap | Share |
|---|---|---|---|---|
| presenters/ | 1,397 | **1,547** | 1,942 | +150 of 150 (`freeshow.rs` +141, `mod.rs` +7, `openlp_v2.rs` +1, `propresenter7_rest.rs` +1) |
| driver `presenters/freeshow.rs` | 128 | **269** | 400 | — |
| wiring | 1,348 | **1,373** | 1,438 | +25 of 30 (`dispatch.rs` +21, `commands/mod.rs` +4) |
| conductor (`aligner/`) | 1,169 | **1,177** | 1,200 | +8 (`Conductor::bound`, FA-102; a row the brief did not allocate) |
| everything else | 895 | 895 | 904 | 0 |
| voxxad | 595 | **597** | 600 | +2 (the password line; the FA-102 bound; `--watch` deferred, V8B-WATCH) |
| GUI | 2,860 | **2,869** | 3,000 | +9 (`main.js` +7, `index.html` +2) |
| Simple mode | 450 | 450 | 600 | 0 (a regex line and comments) |
| every other row | unchanged | unchanged | — | — |

## 3. Tests

`cargo test --features cli` (Windows, this PC): **316 → 333 passed, 0 failed, 1 ignored**. The named tests, all in `src-tauri/tests/freeshow.rs`
against the stub unless noted:

| # | Test | Asserts (measured against the stub) |
|---|---|---|
| 1 | `freeshow_goto_sends_top_level_fields_and_one_based_index` | `goto_slide(3)` posts exactly `{action, showId, layoutId, index: 4}`, no `data` key on any request; `goto_slide(0)` posts `index: 1`; the stub stores index 3 |
| 2 | `freeshow_readback_index_is_zero_based` | after that move the stub holds index 3 and `current_state()` reports `slide_index 3`, `presentation_id` the show, no name |
| 3 | `freeshow_goto_verifies_and_flags_uncertain_on_mismatch` | a stub that lands on slide 1, and a locked stub: the conductor's Goto returns the sentence `FreeShow shows a different slide.`, `position_uncertain` is set, `sent` unchanged, the next automatic Goto sends nothing |
| 4 | `freeshow_goto_flags_uncertain_on_timeout_without_retry` | the jump's read-back held 1.5 s (over the 750 ms cap): the same sentence, the flag set, exactly 2 `index_select_slide` bodies (the select and the one jump), then nothing |
| 5 | `freeshow_goto_always_names_show_and_layout` | over a session of 2 song selects and 4 jumps: every jump names `showId` and `layoutId` (the show's active layout); the selects name `showId` and `index: 1` |
| 6 | `freeshow_never_calls_text_getters` | over a session of every driver method no received action is on the never-call list and every one is on the send list (7 names); the sentinel the fixtures plant is absent from the log sink |
| 7 | `freeshow_token_only_in_authorization_header_and_never_logged` | the probe carries no header; every later request carries `Bearer <token>` and nothing else holds the token (target, body, any raw line but `authorization:`); the ring log (`recent_log()`) holds `[FREESHOW]` lines and never the token; a wrong password is refused as `authentication required` with neither password logged |
| 8 | `freeshow_open_api_is_refused_by_default` | a stub with no password: the connect fails with `FreeShow's API has no password. Set one in Settings → Connections.`, exactly one request (the `get_output` probe, no header) was sent; with `require_password: false` it connects and moves; a stub with a password and no password given: `authentication required` |
| 9 | `freeshow_refused_actions_never_sent` | no received action is in the kit binding's `refused` list; the binding and the driver's `NEVER_CALL` are in step; `require_password`, `verify_after_move`, `verify_timeout_ms` 750 and `keep_fields` pinned |
| 10 | `freeshow_select_presentation_then_goto` (`tests/dispatch.rs`) | a fake whose select answers `Ok(true)`: a Blank then a new song gives `["select", "goto 0", "unblank"]`, a slide inside the song `["goto 3"]`, the song chip `["select", "goto 0"]`; `Ok(false)`: `["select", "blank"]` and the ask, then the operator's chip `["select", "goto 0", "unblank"]` |
| 11 | `freeshow_show_list_body_never_written` (Decision 11) | after connect and a select the log holds the connect line and neither the sentinel, a show id nor a title |
| 12 | `freeshow_operator_song_change_is_asked_not_pulled_back` (V3e ticket 2) | the output changed to another show by hand: the conductor's jump is refused with `FreeShow shows another song: …`, nothing sent, the flag not set, the operator's show stays; the chip for that song then jumps |
| 13 | `the_stub_ignores_a_nested_body_as_freeshow_does` | the stub's own contract: a nested body moves nothing and answers 204; a flat one stores `index − 1`; an unknown action answers 204 |
| 14 | `an_unverified_goto_holds_until_the_operator_confirms` (`tests/dispatch.rs`) | with a fake: `Unverified` from `goto_slide` sets the flag through the one setter, `sent` stays, the conductor is held, the chip clears and jumps |
| 15 | `freeshow_goto_outside_the_song_is_refused_before_any_request` (FA-102) | slide 5 of a 4-slide song: refused with `slide 5 is past the song's 4 slides`, the flag set, no request of any kind; a Goto for a song outside the order (count 0): refused, nothing sent; the chip for a defined slide clears and moves |
| 16 | `freeshow_goto_beyond_the_shows_slides_is_refused_before_sending` (FA-102) | `goto_slide(4)` on a 4-slide show: `FreeShow's show has no such slide.`, no `index_select_slide`, one `get_show_layout`; slide 3 then goes, the count read once per show; a show of 3 slides under a 4-slide song: slide 4 passes the song bound, is refused by the show bound, the flag set, the output stays, the next automatic Goto held |
| 17 | `freeshow_select_refuses_a_title_without_a_show` (FA-102) | a title with no matching show, and an empty title: `Ok(false)` and no request; a matching title selects by id |
| 18 | `an_out_of_range_goto_is_refused_before_any_request` (`tests/dispatch.rs`, FA-102) | with a fake: the song bound refuses before any driver call, with the numbers, and holds; a song outside the order (count 0) likewise; the chip clears |

`capabilities_match_implementations` (the unit test in `presenters/mod.rs`) passes with FreeShow at `Capabilities::FULL`. Replay:
`replay_determinism`, `replay_no_sockets` and `eval_numbers_only` unchanged and green (no conductor change; `voxxa-eval` untouched).
GUI: `npm run test:gui` 25 passed (the `AMBER_ASKS` case included); `npm run build` built with 0 errors.

## 4. Deviations from the prompt block and ADR-032, with the reason

1. **Decision 5's select is by id through `index_select_slide {showId, index: 1}`, not `name_select_show`.** On 1.6.7
   `name_select_show` (`apiHelper.ts:45-57`) and `id_select_show` (`:35-43`) only set the editor's active show; the output never
   changes, so "`name_select_show` then `get_output`" could not confirm a song. The id is still the one `get_shows` mapped to the
   title at connect; the title never leaves voxxa.
2. **The show and layout are read fresh before each jump** (V3e review ticket 2), not cached from the last `get_output`; a jump into
   a show the operator replaced is refused with an ask. Cost: one getter per move, about 50–100 ms by FreeShow's 50 ms reply polling
   (`electron/utils/api.ts:267`); ticket V8B-PREREAD.
3. **The song select is the one `index_select_slide` body without `layoutId`** (a show's layout id is unknown before it is on the
   output; FreeShow uses the show's active layout, `apiHelper.ts:200-201`, `:247-248`). Every jump names both. Ticket V8B-SELECT-LAYOUT.
4. **The verify trace is a log line**, not a session-log `trace` line (no `Event::Trace` channel from a driver; voxxad has 4 lines).
   Ticket V8B-TRACE. Its fields: `t_sent`, `t_ack` (ms since the epoch), `result` 0/1/2, `show_ix` and `layout_ix` 0 as sent / 1 other
   / −1 no reply, `index` as read back or −1.
5. **`voxxad --watch freeshow` is not built** (FA-86 (a); the voxxad row 597 / 600). Ticket V8B-WATCH; checklist row V8B-4 reads the
   output by hand.
6. **`get_show` is on the driver's never-call list** (the prompt's list; the ADR's Decision 11 and the binding keep it parsed-only):
   the driver needs `get_shows` only. V17 lifts it when its layout file does.
7. **A non-loopback host warns in the log**, not amber in the GUI (connect has no amber channel).
11. **FA-102 (added to the acceptance during the build):** bounded moves only. The song bound needs the song's defined slide count at
    the dispatch boundary, so `Conductor::bound` was added (8 lines in the conductor row, which the brief did not allocate;
    1,169 → 1,177 / 1,200, no cap moved) and `drive` gained a `song_slides` parameter (every caller updated). The show bound reads
    `get_show_layout`, a getter the binding did not list before: its reply is layout refs (ids, indices, flags), never text
    (`types/Show.ts:180-194`, `:372-388`); only the count is kept, once per show. "Too small" cannot occur (unsigned indices); a song
    outside the loaded order counts as 0 slides and is refused the same way.
8. **The GUI keeps the FreeShow password** with its form in the webview's storage (the brief asks for persistence; the help bundle
   redacts it, the backend never logs it); ticket V8B-PASSWORD-STORE names the credential store as the later home.
9. **The select runs on every song chip**, the same song included (the operator may have changed the show by hand), not only on
   `new_song && !operator` as the block says: on `!operator` alone, the chip could never bring FreeShow back to voxxa's song.
10. **One lane, no `v8b/ponytail`, no comparator** (FA-80); the review transaction runs on the draft PR.

## 5. Gates (this PC, Windows 11; `CARGO_TARGET_DIR=C:\dev\v13a-pony-target`, `-j 2`, one at a time)

| Gate | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings |
| `cargo clippy --all-targets --features cli -- -D warnings` | exit 0, 0 warnings |
| `cargo test --features cli` | exit 0: 333 passed, 0 failed, 1 ignored (316 on a4e1cb3, derived from the test-function count: 317 attributes, one `#[ignore]`; main was not re-run on this PC) |
| replay / golden tests (`replay_determinism`, `replay_no_sockets`, `eval_numbers_only`) | green, unchanged, inside that run (`replay_determinism` 2 passed; `replay_no_sockets` 4 passed, 1 ignored; `eval_numbers_only` exit 0) |
| `python -I scripts/loc_budget.py` | exit 0 (§ 2) |
| media guard (`tests/media_guard.rs`) | green, inside that run (0 refused paths; the fixtures are JSON and a README) |
| `npm run build` | built (vite, 0 errors) |
| `npm run test:gui` | 25 passed, 0 failed |
| lane scan per commit (`lane-scan-regex.txt` over every added line) | 0 hits on each of the 4 commits |

## 6. Founder contract checklist, rewritten for the current booth

Where: the booth PC, a weekday, no service. FreeShow 1.6.7 open with its outputs as set up in `specs/2026-12-01-founder-freeshow-displays.md`
(the operator screen's output on, the lower-third output the one voxxa's moves must show on; the founder watches the ATEM multiview);
Presenter open; the test show (a unique layout) on the output; the API password set and the loopback firewall rule in place (FS13, FS14).
Numbers and yes / no only; paste the cells into the test card rows V8B-1 … V8B-5.

1. Advanced → Presentation app → FreeShow; host as set, port 5506; API password; Connect. Record: connected yes / no.
2. Load the kit's test setlist; click the test song's chip; press Next once. Record: the lower third shows slide 1 then 2 yes / no;
   count the `[FREESHOW] trace {"kind":"verify"…"result":0…}` lines in Advanced → Call for help → the log preview: __ of 2.
3. PowerShell: `$k = Read-Host "FreeShow API key" -AsSecureString; $env:VOXXA_FS_KEY = [System.Net.NetworkCredential]::new('', $k).Password`;
   then `voxxad --setlist src-tauri\tests\fixtures\voxxad\pd-hymns-setlist.json --stdin-audio <a public TTS fixture in that folder> --realtime --presenter freeshow`
   with the test setlist's songs loaded in FreeShow under the same titles. Record: the song change shows the new song's first slide with
   no blank between yes / no; `error` lines on stdout: __.
4. Click three slides by hand in FreeShow; after each, read the output once (`uv run --no-project scripts\lab\freeshow_out.py` prints
   the index, or Advanced → presenter state). Record: indices read equal the clicked slides (0-based) __ of 3. (`--watch` is deferred,
   V8B-WATCH.)
5. PowerShell: `curl.exe -s -o NUL -w "%{http_code}" -X POST -H "Content-Type: application/json" -d "{\"action\":\"get_shows\"}" http://localhost:5506/`
   (no password). Record: the code, expected 401.
6. Afterwards: `Remove-Item Env:VOXXA_FS_KEY`; stop voxxad; leave FreeShow as it was.

A row that differs from the stub's contract is named in the test card cell; the stub is corrected in the same PR (ADR-024 § 5).
