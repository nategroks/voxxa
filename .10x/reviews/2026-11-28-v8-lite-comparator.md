# V8-lite — comparator record (`v8l/final` off 82ddbf0; lanes `v8l/10x` f944d55 and `v8l/ponytail` 5e85903)

Numbers, names and paths only. Unattended, 2026-11-28. Both lane worktrees read, neither modified; no worktree removed.
Method: both records, `git diff 82ddbf0..<lane>` for each, ADR-025 §§ 2 and 6 word for word, plan V8 task 1, PR #184's
leading-blank logic (`presenters::step_from`, commit 9df9779), `commands::manual_step` and `commands::dispatch`, the
HTTP API's `/next` and `/prev`. The lane records are `reviews/2026-11-28-v8-lite-10x.md` and
`reviews/2026-11-28-ponytail-v8-lite.md`, committed as written.

**Result in one line.** Base the 10x lane; two grafts and one test case from the ponytail lane; the hold folded into a
match arm so the wiring row stays at **1,308 / 1,438** (+20, the ADR-028 amendment 1 § 5 ceiling to the line); tests
286 → **290**; every gate green on the final tree; ADR-025 Accepted for §§ 1–4 and § 6; the three tickets drafted, not filed.

## 1. What the lanes built (both off 82ddbf0; both: ADR-025 Accepted, § 5 deferred, § 7 Proposed, tickets drafted, eval unchanged)

| | 10x (`v8l/10x`, code 7e127b7) | ponytail (`v8l/ponytail`, code d2f1a53) |
|---|---|---|
| Wiring row | 1,308 / 1,438 (+20: `dispatch.rs` 147 → 167) | 1,304 / 1,438 (+16: `dispatch.rs` 147 → 162, `commands/mod.rs` 744 → 745) |
| Tests | 286 → 289 (three in `tests/dispatch.rs`) | 286 → 288 (two) |
| Field | private `Sent::position_uncertain`; methods `mark_position_uncertain`, `confirm_position`, reader | public `Sent.position_uncertain`; free functions `set_position_uncertain`, `clear_position_uncertain` |
| "Part-way" | a failure after ≥ 1 key went (`if i > 0`) | any lost key except an error equal to `keystroke::FRONT_MSG` (string compare) |
| Held while set | conductor Goto only | conductor Goto, Blank and Unblank (a `_ if` arm before the Blank arms) |
| Clearers | an operator Goto in `drive` (`operator == true`); the raw step | the raw step; `commands::manual_step` before its conductor-path Goto |
| `sent.song` per key | no (`sent.global` only) | yes (`(sent.global, sent.song)`) |

## 2. Rulings, from the texts

**2.1 "Part-way" (ADR-025 § 2: "If a sequence fails part-way, `position_uncertain` is set").** Ruling: the flag is set
when a key fails after at least one key of the sequence went; a first key that fails is not "part-way", because nothing
moved and the position is where it was. Reason: § 2's own context line (ADR-025 Context, line 9) names the harm as a
position left stale by an error mid-loop; with no key sent there is no stale position. On the keystroke driver a first-key
failure is the WorshipTools guard's pre-send refusal (`presenters/keystroke.rs:249-256` runs `guard` before `send`) or
the focus guard, so Q9W's amber flow (ADR-019 § 2: the operator brings Presenter to the front and voxxa resumes) is
unchanged and `tests/worshiptools.rs:321-368` (`sent == before` after the ask) still passes. The 10x rule is structural
(`if i > 0`, `dispatch.rs:208`); the ponytail reached the same result for the guard alone by comparing the error text with
`keystroke::FRONT_MSG`, which couples `dispatch` to one driver's sentence and would flag a first-key failure of any other
kind. **Taken: the 10x rule.** Residual risk, recorded in the security entry: a first-key *timeout* on a network stepping
driver after the request may have landed is not told apart from a refusal (V8b's verify is the answer there).

**2.2 What is held (§ 2: "no automatic moves until the operator confirms where the app is").** Ruling: a conductor
Goto is held; a conductor Blank or Unblank goes through. Reason: § 2 is the section "Positions are counted per key";
every sentence in it is about the position, and a "move" is a change of position. A Blank changes what the screen shows,
not which slide the app is on (hiding is never wrong); an Unblank restores what was visible before the Blank, which while
uncertain is the same unverified slide the app already showed, so holding it would add a black screen without verifying
anything. § 6's "stay blank with 'position unknown' if any step fails" is the trailing unblank of § 6's own
blank → steps → unblank sequence (V8b's), not a rule for a later conductor Unblank. Holding Blank and Unblank would also
break ADR-019 § 4 on WorshipTools: the ponytail's arm sits before `Blank | Unblank if !can_blank && !operator =>
return Ok(())`, so a prayer while uncertain would raise a red error twice. **Taken: the 10x reading**, written as a
guarded arm after the Blank and Unblank arms (`dispatch.rs:145`); the 10x tests pin a conductor Blank going through and an
operator Blank not clearing.

**2.3 What confirms (§ 2: "until the operator confirms where the app is"; the lane brief: "an operator Next or Back is
the confirm").** Ruling: the operator's own move confirms: an operator Goto (the song chip, `jump_to_song`,
`commands/mod.rs:640`, the only caller with `operator == true` for a Goto), the raw key with no song active
(`dispatch::step`), and the manual step's Next or Back with a song active; an operator Blank does not (it says nothing
about the slide). Fact that decided the graft: `commands::manual_step` dispatches the conductor-path Next or Back with
`operator == false` (`commands/mod.rs:605`; ADR-019 § 3: Next and Back must not vouch for a new song on a goto driver),
and the HTTP API's `/next` and `/prev` go through `manual_step` too (`http_api/mod.rs:227`, `:240`). In the 10x lane that
Goto was refused by the hold, so the Next button and `/next` could not clear the flag during a song: the lane's own
named confirm did not work, and its test drove with `operator == true` under a comment calling it "the conductor's manual
step". **Taken: the 10x operator-Goto clear plus the ponytail's `manual_step` line** (clear before the dispatch,
`commands/mod.rs:604`); the ponytail's "operator Gotos pass without clearing" was not taken. Shape: the song chip and the
manual step clear on the operator's act, before their keys go, and a key that fails part-way sets the flag again; the raw
step clears after its key lands. Open point: a manual-step Next whose first key is refused leaves the flag clear with the
per-key position standing; by 2.1 nothing moved, so that position is voxxa's best knowledge, and V14's Resume card is the
stronger confirm.

**2.4 `sent.song` per key (`presenters::step_from`, PR #184).** Ruling: the ponytail is right; the line is a required
graft. Reason, worked on `step_from` (`presenters/mod.rs:24-44`): for a WorshipTools song change it returns a start in the
*target* song's slots (`Some(g - 1)` when `s + 1 == song`: the blank the song opens on), and it records a blank itself as
`(first global of the song − 1, song)`. The loop's per-key value `cur + k` is therefore in the target song's coordinates;
tagging it with the old song mixes the two. Example (Song A global 0–3, Song B from 4): from A 3 to B 0 is two Rights
(A 3 → B's blank → B 0). Second Right lost: 10x wrote `(3, 0)`, read later as "A 3" although the screen is on B's blank;
after the operator's Next (`(4, 0)`, screen B 0) the next Goto to B 1 computed `cur = 3` and pressed two Rights: one too
many. The ponytail writes `(3, 1)`: B's blank in `step_from`'s own encoding; after the Next `(4, 1)`, and B 1 is one
Right. For drivers without blanks `step_from` ignores the song and nothing else reads `sent.song` but `tell_gui`'s change
test and the goto branch's `new_song` (`dispatch.rs:121`, `:172`; `commands::dispatch` builds `slide-advanced` from the
action, not from `sent`). Pinned by `a_lost_key_in_a_song_change_keeps_the_blank_count` (`tests/worshiptools.rs:390`),
which fails on the 10x code (three Rights instead of two).

## 3. Base lane

**10x**, by the brief's order: rulings 2.1 and 2.2 right, 2.3 half right (the operator Goto, not the manual step), 2.4
wrong; ponytail 2.4 right, 2.3 half right (the manual step, not the operator Goto), 2.1 right for the guard by a string
compare, 2.2 wrong. Then encapsulation: the 10x field is private, so "nothing else writes it" is a compile-time fact (a
`Sent { .. }` literal outside `dispatch.rs` no longer builds). Then tests: three against two, the third pinning the hold
on a goto driver through the setter (V8b's path). Lines: 20 against 16; the four extra are the private field's reader and
the operator-Goto clear, both kept.

## 4. Grafts and the fold (hashes on `v8l/final`)

| Commit | What | Wiring row after |
|---|---|---|
| d2eb6b9 | the 10x lane's 7e127b7 cherry-picked: code and three tests | 1,308 (`dispatch.rs` 167) |
| 55ac7bd | graft, ruling 2.4: `(sent.global, sent.song) = (Some(cur + (i as i64 + 1) * delta.signum()), Some(song))` (`dispatch.rs:214`, one line, 97 columns); the WorshipTools fake gains `lose_key(n)` (`tests/worshiptools.rs:49`) and the test at `:390`; the two per-key song assertions in `tests/dispatch.rs` follow | 1,308 |
| 21e2638 | graft, ruling 2.3: `state.sent.lock().await.confirm_position();` in `commands::manual_step` (`commands/mod.rs:604`, +1); the fold that pays for it: `drive`'s five-line `if operator { … } else if uncertain { return Err }` becomes the guarded arm `_ if sent.position_uncertain() && !operator => return Err(Other(UNCERTAIN_MSG.into())),` after the Blank and Unblank arms (`dispatch.rs:145`, `Other` added to the existing `use`) plus the three-line `if operator { sent.confirm_position(); }` (`:162-164`): −1; the ponytail's lost-raw-step case (`fail_key(1)` before `step`: the flag stays) added to `operator_confirm_clears_position_uncertain_and_the_next_goto_is_sent`; that test's comment now names what `operator == true` models (the song chip) | **1,308** (`dispatch.rs` 166, `commands/mod.rs` 745) |
| 35209c6 | the 10x lane's a56c91e cherry-picked: ADR-025 status line and note; the tickets | — |
| e911cf7 | the ADR-025 status note and the tickets merged: the ponytail's citations (`founder-action-items.md:231`, `:236`, `:239-240`, `:538-542`; `spec.md:477`, `:805`), its "not covered, by design" and dependency notes, its ids V8L-01 … V8L-03 and extra paths; every `path:line` on the final tree | — |
| this commit | this record; both lane records as written; `status.md`, `handoff.md`, `decisions/sde`, `decisions/security` and their indexes rewritten into one V8-lite entry each | — |

Not grafted, with the reason: the ponytail's `_ if` arm before the Blank arms (2.2); its `FRONT_MSG` compare (2.1); its
`UNCERTAIN_MSG` wording ("position uncertain: …"; the 10x sentence reads better behind the GUI's "didn't take the last
slide change:" prefix); its public field and free functions (encapsulation); its first test's Blank refusal (2.2).

## 5. Gates on the final tree (`-j 2`, one cargo command at a time, `CARGO_TARGET_DIR=C:/dev/v8l-10x-target`, rustc 1.99.1, tokei 15.0.0)

| Gate | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy --all-targets -- -D warnings` | clean, exit 0 |
| `cargo clippy --all-targets --features cli -- -D warnings` | clean, exit 0 |
| `cargo test --features cli` | **290 passed, 0 failed, 1 ignored** over 31 test binaries (82ddbf0: 286 / 0 / 1; `tests/dispatch.rs` 13 → 16, `tests/worshiptools.rs` 10 → 11) |
| eval step (`cargo build --features cli --bin voxxad --bin voxxa-eval && cargo run --features cli --bin voxxa-eval`) | `mode: replay`; total `21 21 21 0 1.00 1.00 2310 4870 0 0 7280 2490`, the nine columns `0.25 0.00 0 0 0.00 0 2800 3900 74.30`; every fixture row identical to V2's table (the 10x record § 5 lists the rows); `OK: no metric is worse`; exit 0 |
| `python scripts/loc_budget.py` | exit 0, every row OK; the one row that moved: wiring 1,288 → 1,308 / 1,438 (§ 6) |
| media guard (the `ci.yml` loop on the index at this commit) | 424 tracked paths (82ddbf0: 420; the four new files are the tickets and three records), no media outside the 15 allowed recordings, nothing under a private fixtures folder |
| `git grep -lIP '[\x00\x0b]'` on the staged files | nothing, every commit |
| lane scan (§ 7) | 0 private terms and 0 regex hits in every added line of every commit |

Not run: `cargo deny` (not installed here; no dependency added); the `npm` steps (no file under `src/` or `tests/gui/`
changed); the Windows socket-trace environment variables (CI-only). Builds re-dirtied `src-tauri/gen/schemas/*.json`;
restored with `git checkout --` before staging, never staged. Replay runs the conductor only (`cli/voxxad/events.rs`),
never `drive`; no conductor, recorder or event line changed, so every committed session log replays byte-identically
(`replay_determinism` and `replay_of_the_committed_fixtures_passes_the_baseline` are in the 290).

## 6. The wiring row (tokei code lines)

| File | 82ddbf0 | d2eb6b9 | 55ac7bd | 21e2638 (final) | Δ |
|---|---|---|---|---|---|
| `dispatch.rs` | 147 | 167 | 167 | 166 | +19 |
| `commands/mod.rs` | 744 | 744 | 744 | 745 | +1 |
| `listen.rs` | 159 | 159 | 159 | 159 | 0 |
| `http_api/mod.rs` | 238 | 238 | 238 | 238 | 0 |
| **wiring row** | **1,288 / 1,438** | 1,308 | 1,308 | **1,308 / 1,438** | **+20** (the ceiling; 130 left) |

Every other row is unchanged before and after (the 10x record § 3 lists them). No cap raised; no dependency.

## 7. Lane scan per commit (layout spec § 4.4), counts per file; scan 1 = the private terms file, scan 2 = the regex; "added" = the `+` lines of the commit's diff

| Commit | File | scan 1 whole / added | scan 2 whole / added |
|---|---|---|---|
| d2eb6b9 | `src-tauri/src/dispatch.rs` | 0 / 0 | 0 / 0 |
| | `src-tauri/tests/dispatch.rs` | 0 / 0 | 0 / 0 |
| | `src-tauri/tests/worshiptools.rs` | 1 / 0 (pre-existing) | 2 / 0 (pre-existing) |
| 55ac7bd | `src-tauri/src/dispatch.rs` | 0 / 0 | 0 / 0 |
| | `src-tauri/tests/dispatch.rs` | 0 / 0 | 0 / 0 |
| | `src-tauri/tests/worshiptools.rs` | 1 / 0 | 2 / 0 |
| 21e2638 | `src-tauri/src/commands/mod.rs` | 0 / 0 | 2 / 0 (the `password` configuration field name, pre-existing) |
| | `src-tauri/src/dispatch.rs` | 0 / 0 | 0 / 0 |
| | `src-tauri/tests/dispatch.rs` | 0 / 0 | 0 / 0 |
| 35209c6 | `.10x/adrs/025-commands-from-files-and-keys-safety-rules.md` | 0 / 0 | 0 / 0 |
| | `.10x/reviews/2026-11-28-v8-lite-tickets.md` | 0 / 0 | 0 / 0 |
| e911cf7 | the same two files | 0 / 0 | 0 / 0 |
| this commit | `.10x/decisions/sde/church-autoadvance.md` | 4 / 0 (pre-existing) | 19 / 0 (pre-existing) |
| | `.10x/decisions/security/church-autoadvance.md` | 0 / 0 | 11 / 0 (pre-existing) |
| | `.10x/decisions/sde/_index.md`, `.10x/decisions/security/_index.md` | 0 / 0 | 0 / 0 |
| | `.10x/handoff.md` | 9 / 0 (pre-existing, FA-12 (c)) | 12 / 0 (pre-existing) |
| | `.10x/status.md` | 8 / 0 (pre-existing, FA-12 (c)) | 5 / 0 (pre-existing) |
| | `.10x/reviews/2026-11-28-v8-lite-10x.md`, `.10x/reviews/2026-11-28-ponytail-v8-lite.md`, this file | 0 / 0 | 0 / 0 |

No matched line is printed anywhere; the whole-file hits are lines these commits did not add (FA-12 (c)).

## 8. Open points and calls made

1. The manual step and the song chip clear before their keys go (2.3): a Next whose first key is refused leaves the flag
   clear; V14's Resume card is the stronger confirm. The raw step clears after its key lands.
2. A first-key timeout on a network stepping driver is not told apart from a refusal (2.1); V8b's verify.
3. `tell_gui` tells the GUI the Goto's target after a partial run (`dispatch.rs:120-122`); V14 draws the flag (FA-62).
4. No test reaches `commands/mod.rs:604` (needs a Tauri `AppHandle`); read by eye; `dispatch::step`'s clear is tested.
5. The GUI shows `UNCERTAIN_MSG` red through `presenter-error` until V14 (`AMBER_ASKS`, `src/simple/logic.js:11`).
6. The comparator brief's ceilings sentence names "V13s about 55"; the round-3 V13s block and ADR-028 amendment 1 § 5 both
   say wiring ≤ 15 (the heartbeat publish calls), so `handoff.md` keeps the table's 15: the seven open ceilings sum to 150
   against 130 left.
7. The ponytail record's "HTTP gotos pass as operator actions" is not so: `/next` and `/prev` are `manual_step` calls
   (`http_api/mod.rs:227`, `:240`); the only `operator == true` Goto is the song chip. Corrected in the state files.
8. The PR number in `status.md` (#195) is the next GitHub number after #194 at the time of writing; the final message
   states the real one.
9. `drive`'s `let (delta, fwd) = …` binding duplicates `delta > 0` at no line cost either way; left as the base wrote it.

## 9. Safety in this run

No microphone, no audio device, no Presenter, FreeShow, voxxa GUI, Tauri dev server or installed app started;
`KeystrokeDriver` and the WorshipTools profile untouched and never exercised against a window (fake drivers only);
`voxxad` and `voxxa-eval` ran only through the test suite and the eval step on committed public fixtures; no lyric, slide
text or heard word read or written; the private scan-terms file was read by `grep -f` only and never printed; the two lane
worktrees were read, never modified; no worktree removed; no private folder, recording or media file opened; cargo one
command at a time at `-j 2`; no cap raised; no dependency; the pre-approved `gh` steps (push `v8l/final`, the draft PR,
the CI watch, the merge when green; no tag) follow this commit and nothing else is pushed; no issue filed; no secret
handled; no path under a user profile written into any repository file.
