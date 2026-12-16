# ADR-039: A vamp holds the slide; a tag line with no slide of its own becomes one, written to FreeShow only after the operator approves it

**Status:** Proposed (draft, 2026-12-15, from the founder's direction of the same day: "pick up on vamps and tags, and create a
slide if it is not in there"; write timing answered "operator approves live") · **Feature:** church-autoadvance · **Reversibility:**
Medium (one module, one row, one FreeShow write action; a written slide stays in the church's show) · **Owner:** nategroks ·
**Amends:** ADR-032 Decision 4 (the send list gains `set_show`), ADR-038 Decision 8 (one in-session change to one song),
ADR-003 (`operator` `kind_code` 12, applied by replay) ·
**Step:** T-38 (`specs/2026-12-15-T-38-T-40-plan.md`)

## Context
- The band plays with no click and no tracks (founder, 2026-12-15). Leaders vamp (repeat a whole slide) and tag
  (repeat one line, usually a chorus's last) when the room is with them. Neither is in the plan.
- The follower already stays on a slide whose words keep coming (ADR-009 stay prior; ADR-031 § 1: the plan is a hint). A vamp
  needs no new slide. A tag does: a 3-line slide stays up while the room sings one of its lines four times, so the screen shows
  two lines nobody is singing (inferred from FA-119's 3-line slides).
- FreeShow 1.6.7 (tag `v1.6.7`, commit 436d4b6) has three show-writing actions. `set_show {id, value}` parses `value` as a show
  and replaces it (`actions/apiHelper.ts:580-587`); a parse error is caught and logged inside FreeShow, so the API still answers
  204 (cited). `add_group` and `rearrange_groups` act through the editor's selection and drop handlers (`:599-623`), so their
  result depends on FreeShow's window (cited; fragile, opinion). `set_plain_text` is on the never-call list (ADR-032 Decision 10).
- ADR-011: voxxa never projects lyrics. Operator previews on the booth machine are allowed. ADR-038 Decision 5: no word reaches a
  log, record, commit or bundle. CLAUDE.md: never a heard word anywhere.
- ADR-038 Decision 8 refuses a re-slice while a session runs; refine T-19 ("ask about a change during the service") names the
  break this ADR must avoid: "a change mid-song re-slices under the singer".

## Decision (proposed)
1. **A vamp holds.** No new code path: a repeated slide keeps the follower on it. A conductor test pins it (T-38 task 2).
2. **A tag proposal** (`src-tauri/src/aligner/evidence/tags.rs`, pure, numbers out). On each accepted transcript, while a song's
   lyrics show and the current slide has 2 or more text lines: the newest words are scored against each line of the current
   slide (word-token LCS share of the line, `evidence::tokens`). A transcript **sings line L** when L scores ≥ 0.8 and every
   other line scores < 0.4 (opinion; the eval sets them). The watch proposes `TagProposal { song, slide, line }` when:
   the room has sung the slide's last line once since the slide went up; then 2 consecutive transcripts sing the same line L;
   L is not the whole slide; and no slide of the song is already exactly L's words (then the follower moves there itself).
   One proposal per (song, slide, line) per session; a dismissed one never comes back that session.
3. **The operator approves.** The proposal reaches the window as `tag-proposed {song, slide, line}` (indices only). The Run card
   shows it on the suggestion card (refine S-04, T-19) as "Add a tag slide?" with the line's text **read from the set in
   memory**, never from heard words (ADR-011 preview). Approve sends `approve_tag {song, slide, line}`; Dismiss sends
   `dismiss_tag`. The card goes when the song changes. Nothing is written without a person's tap.
4. **The write** (FreeShow only; every other driver answers `Unsupported`): the trait gains `insert_tag_slide(show_id, source,
   line) -> Result<ShowSlides, CtlError>`. FreeShow's driver:
   - reads `get_show` and checks the parsed fingerprint equals the set's fingerprint for that song; otherwise refuses with
     "FreeShow changed this song. I left it alone." (no write);
   - builds the edited show in memory with `setsource::parse::with_tag_slide`: a new slide copied from the source slide (style,
     colour, settings) whose first text item keeps only line L, `group: "Tag"`, no `children`; a new layout entry `{id}` right
     after the layout entry that holds the source slide (a parent or its child). The id is `vxt` + 8 hex of FNV-1a over
     (show id, source app index, line): a second approval of the same tag finds the id and writes nothing;
   - sends `set_show {id, value}` (`value` is the edited show as a JSON string, as `apiHelper.ts:583` parses it);
   - verifies by a second `get_show`: the re-parsed slides must equal the parse of the edited value (fingerprints equal).
     Otherwise `CtlError::Unverified("FreeShow didn't take the tag slide.")` and voxxa changes nothing.
   The raw show lives in memory for this one call and is dropped; the log gets `[FREESHOW] tag_slide verified|refused n` (slide
   count only). The no-body test (ADR-038 Decision 2) extends to `set_show`.
5. **The set changes for that one song** (amends ADR-038 Decision 8). `with_tag_slide` also returns `at`, the app index the new
   slide lands on. After a verified write, `setsource::add_tag` builds the new song with the pure
   `evidence::tags::insert_tag(song, at, source, line)` (the new slide's text is line `line` of slide `source`'s own text; the
   sections after `at` shift by one; the new slide is its own `tag` section), checks it against the re-read `ShowSlides`
   (same texts in the same order, else refuses and changes nothing), renumbers every song's slide ids (ids run across the set,
   `setsource::renumbered`), swaps the songs into the conductor with `Conductor::replace_songs` (current song, slide, state and
   blank kept; the insert is after the holder, so no index at or before the current slide moves), sends the window
   `set-refreshed` as Refresh does, and writes the day's set file again. Every other song, and every other in-session
   re-slice, stays refused as before.
6. **Replay stays exact** (ADR-013; amends ADR-003's `operator` trace row, `kind_code` 7–11 today, written at
   `commands/mod.rs:424`). The insert is logged as `trace {kind: "operator", t, kind_code: 12, source: 2, song, at, slide,
   line}` (numbers only; `source` keeps its meaning, 2 = screen). Replay (`cli/voxxad/events.rs:18`) applies `kind_code` 12 with
   the same `insert_tag` and `replace_songs`, so a session log with a tag reproduces every later action. Replay skips every other
   `trace` line as today.
7. **Never:** a heard word as slide text; a new song; a write to any app but FreeShow; a write with no person's tap; a write when
   the show's fingerprint differs from the set's; a write while `position_uncertain`, HOLD or STOP is set.
8. **Probe before build (T-38 task 0, the founder):** on the booth with FreeShow 1.6.7 open and a copy of a public-domain hymn
   show, `freeshow_probe.py --tag-row`: `set_show` with one added slide while the show is (a) closed in the editor, (b) open in
   the editor, (c) on the output. Numbers and yes/no only: slide count after, output index kept, editor still responsive. If (b)
   or (c) breaks FreeShow, the write waits for the song's end (the card says "I'll add it after this song.").
9. **Budget** (FA-54, × 3 of the estimate; caps only go down): new row `tags (src-tauri/src/aligner/evidence/tags.rs)`
   estimate 120, cap 360; set source +55 (`with_tag_slide`, `add_tag`; 456 / 660 today); presenters +50 (trait default and
   FreeShow's method; 1,547 / 1,942); conductor +8 (`replace_songs`; 1,186 / 1,200, 14 left); wiring ≤ 8 (two commands, one
   event, the watch fed in the loop; 1,428 / 1,438, 10 left); voxxad +10 (replay applies code 12; 421 / 600); Run +30
   (249 / 350). A row that cannot fit stops the step at its Phase 2 check and asks for
   3 × the measured number (FA-74). The module sits under `evidence/` so `lib.rs` (everything else 904 / 904) gains no line.

## Alternatives
| Alternative | Pros | Cons | Why not |
|---|---|---|---|
| Write automatically, no tap | no operator step | a wrong tag on the projector mid-song; no person decides | founder chose operator approval (2026-12-15) |
| Write only after the service | zero live risk | the tag never helps the Sunday it happened | kept as the fallback if probe (b)/(c) fails |
| `add_group` / `rearrange_groups` | no full-show write | act through the editor's selection; result depends on FreeShow's window | fragile (cited, opinion) |
| Show the tag line on voxxa's own output | no write to FreeShow | voxxa would project lyrics (ADR-011) | refused |
| Build the slide from heard words | catches spontaneous lines | heard words on screen; licensing; CLAUDE.md | refused |
| Leave the 3-line slide up | nothing to build | two unsung lines on screen during every tag | the problem this ADR exists for |

## Consequences
- **Good:** the room sees the line it sings; the church's show gains the tag for next week too; the write is idempotent and
  verified; no word leaves the PC.
- **Bad:** voxxa writes to the church's FreeShow show for the first time while it is open (W7 writes with FreeShow closed); a
  `set_show` replaces the whole show, so a concurrent edit in the same second is lost (guarded by the fingerprint read just before).
- **Risks:** FreeShow's editor or output misbehaving on a live `set_show` (the probe); thresholds tuned on one leader (the eval);
  the conductor row's 14 lines.

## Dependencies
Depends on ADR-009, ADR-011, ADR-031, ADR-032, ADR-038, refine T-19 (the suggestion card S-04). Constrains T-19's card (one more
kind), ADR-034 (no new readiness row: the readiness row is full).

## Review trigger
The probe breaks FreeShow in (b) or (c); a dismissed-proposal rate over 50 % across 4 Sundays (the thresholds are wrong); any
proposal whose line was not sung (a false tag); FreeShow changes `setShowAPI` in a stable release.
