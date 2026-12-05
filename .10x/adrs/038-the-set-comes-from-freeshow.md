# ADR-038: The set comes from FreeShow's slides

**Status:** Accepted (2026-12-04, V17a's Phase 2 check: the founder's mandate FA-122 of the same day; the facts in
`specs/2026-12-04-prompts-v17a.md` § 2 are read in FreeShow 1.6.7, tag `v1.6.7`, commit 436d4b6, a clean clone)
**Date:** 2026-12-04
**Feature:** church-autoadvance (V17a)
**Author:** 10x-Team (Principal Architect, the V17a build lane)

Amends ADR-032 Decision 11 (`get_show` joins the parser) and Decision 13 (the per-song layout file is the set file this ADR
defines), and ADR-034 § 4 (three Songs-row codes and the Slides-app probe). Numbered 038: 037 is the interface tokens ADR.

## Context
- voxxa's set is built from Planning Center blocks, files or importers and never from FreeShow (`commands/mod.rs:154-171`,
  `main.js:419-445`); the follower moves FreeShow by place, voxxa slide n == FreeShow layout slide n (`dispatch.rs:230, 274`,
  `freeshow.rs:252-257`).
- W7 (merged 2026-12-04) cuts every Planning Center show into slides of at most 3 lines as child slides. FreeShow's flattened layout
  ref lists each child as its own entry after its parent (`shows.ts:393-459`) and `index_select_slide` subscripts that array
  (`apiHelper.ts:205`, `:248`). So a formatted song has more FreeShow slides than voxxa's set has, and every jump after the first child
  lands one or more slides early: the set is wrong by construction.
- `get_show {id}` returns the whole show, slide text included (`apiGet.ts:16-19`, `types/Show.ts:18-64, 89-112, 292-300, 320-327,
  372-388`). ADR-032 Decision 11 keeps text-carrying getters behind one parser; Decision 13 as amended (FA-56) already says voxxa derives
  a per-song layout file from the show through that parser in V17.
- The founder (FA-122, 2026-12-04): format FreeShow as needed, keep the slides human readable, account for the JSON file and metadata
  per set that voxxa generates from what it pulls from FreeShow, interact with FreeShow as a volunteer would from audio.
- Constraints: the conductor row has 23 lines left, "everything else" 1, readiness 9, wiring 30 (`scripts/loc_budget.py` at fd2fda5);
  no lyric, heard word or title may reach a log, a record or a bundle; Sunday is two days away.

## Decision
1. **FreeShow holds the slides; voxxa's set is derived from them.** When the presenter is FreeShow and connected, `load_setlist`,
   the health page's "Refresh from FreeShow" and `voxxad --set-from-freeshow` re-slice each song of the loaded order from
   `show_slides(title)`: one voxxa slide per entry of FreeShow's flattened active layout (parents, then their children, every entry
   kept, a disabled one flagged), text = the first text item's lines joined with `\n`, the group inherited by a child, sections as runs
   of equal group mapped to `verse | chorus | bridge | tag | other` by the first word (`refrain` → chorus). The conductor is built from
   the re-sliced songs. A song whose show is missing or ambiguous keeps its slides and is recorded `app: None`; readiness reports it and
   the follower refuses it as today (`select_presentation` → `Ok(false)` → the ask).
2. **`get_show` joins the parser** (ADR-032 Decision 11 extension): `SENT` gains it, `NEVER_CALL` loses it; the reply becomes
   `ShowSlides {show_id, layout_id, slides[{app_index, group, text, disabled}], fingerprint, formatted}` inside
   `setsource::parse::show_slides` and is dropped; its count becomes the show's `layout_len` (the same array). The no-body test
   asserts the raw body reaches no log sink, file or bundle. The trait gains `show_slides` (default `Ok(None)`) and `answers`
   (default `current_state().is_ok()`; FreeShow: `get_output` answered at all).
3. **Two hashes.** voxxa's `fingerprint` is SHA-256 over `app_index`, group and text per slide in order: what voxxa follows. The
   formatter's stamp `meta.voxxaFormat = {v: 1, hash}` is carried as `formatted`: what W7 wrote. A fingerprint that differs at check
   time means FreeShow changed since the set was built.
4. **The set file (FA-122).** `<data_dir>/voxxa/sets/<YYYY-MM-DD>-<fnv1a>.json`:
   `{v: 1, built_at, presenter: "freeshow", freeshow_version?, songs: [{title, app: {show_id, layout_id, slide_count, fingerprint,
   formatted} | null, slides: [{app_index, text}], sections}]}`. `fnv1a` is `session::fingerprint` over the re-sliced songs: the same
   value the session log's `start` line carries as `setlist`, with `set_file` (the basename) beside it, in the app as in voxxad. The
   path and counts may be logged, never the words. The "Recent setlist" the GUI keeps is the same songs (same `fnv1a`), so a relaunch
   reloads the set without FreeShow.
5. **"Never words" still means:** no lyric, heard word or title in a log line, a record, a commit, a PR, a help bundle or a kit file. The
   set file holds words as every setlist file always has, on this PC, in the app's own data folder; the words in memory come from
   FreeShow instead of Planning Center, through one parser, and nothing new logs them.
6. **Three readiness rows** (ADR-034 § 4 addendum): the Songs row is red with code 6 when any song's show is missing or ambiguous
   ("I can't find n of your songs in FreeShow. What to do: check the title in FreeShow matches the plan."), 7 when any song's current
   FreeShow fingerprint differs from the set's ("FreeShow changed n songs since I built the set. What to do: Refresh from FreeShow."),
   8 when any song has a slide longer than 3 text lines ("n slides are longer than 3 lines, so I'd fall behind on them. What to do:
   run the formatter, then Refresh."), in that precedence, each carrying its count; the check pulls `show_slides` again per song. The
   Slides-app probe asks `answers()`, so a cleared output is no longer "FreeShow isn't answering" (the V13s defect). The three rows
   carry a "Refresh from FreeShow" link; the Run screen is untouched.
7. **Budget:** a new row `setsource (src-tauri/src/setsource/)` at the estimate × 3 (ADR-028 amendment 5); `app` is not a field of
   `Song` (the conductor row); the built set lives in `Sessions.set`.
8. **Between services, from a FreeShow that answers (the V17a review, 2026-12-04).** The Run card's Check opens the health page while
   Songs runs (V14), so the set check pulls nothing while a session runs (`check_slot`'s `running`: no `get_show` holds the presenter
   a slide change waits on) and Refresh is refused then (`may_refresh`: it rebuilds the conductor and clears what was sent). A FreeShow
   that does not answer `get_output` gets no set check (the Slides-app row's red is the one reason, never "I can't find" every song),
   no refresh (the set keeps its `app`s), and no rebuild at a load (`BuiltSet::plain`, no file: the same songs on the same day are the
   same file name, so a closed FreeShow never writes `app: null` over the set it built). The order is proved against a port of
   `ref()` with every case it handles (test `the_order_is_freeshows_ref_and_each_index_lands_on_its_slide`).

## Alternatives Considered
| Alternative | Pros | Cons | Why Not |
|---|---|---|---|
| Keep the set from Planning Center and page lines in FreeShow (the output style's max lines) | no code | the style only pages the output; a paged slide hides lines 4+ when voxxa drives by index (FA-120); the set still disagrees with the layout | wrong slides by construction |
| Un-format FreeShow (one slide per Planning Center block) | the set matches again | 10–16-line slides on the projector; FA-119 forbids it | the founder's standard |
| Rebuild the set from the show files on disk (as W7 reads them) | no `get_show` | a second reader beside the API, FreeShow's data path in the app, stale while FreeShow runs | the API already holds the live show |
| `app` as a field of `aligner::Song` | one struct | the conductor row (23 left), every `Song {}` literal, no consumer yet | D6 of the spec |
| Resolve a show by its recorded id at check time | finds a renamed show | a renamed show would then be followed under the old title; the volunteer sees a mismatch | title-keyed: a rename is "missing" once voxxa reconnects (the show list is read at connect, `freeshow.rs` `connect`; until then the old name still finds the show by its id), which is the truth on Sunday |

## Consequences
### Positive
- voxxa's slide n is FreeShow's slide n again, for formatted and unformatted songs alike; W7-12 closes by construction.
- One parser owns every text-carrying getter; the set file is the per-song layout file ADR-032 Decision 13 asked for, with words,
  on this PC only.
- The health check can say, before the service, whether FreeShow and the set agree.
### Negative
- One `get_show` per song at load, at refresh and at every check (about 50 ms each by FreeShow's reply polling).
- A new row, a trait with two more methods, three more sentences for the founder to read.
- The set file duplicates the words the GUI's recent-setlist entry holds; both stay on this PC.
### Risks
- FreeShow's `get_show` shape on the booth differs from the 1.6.7 source (UNVERIFIED live until the first run); the stub is the
  regression net and the parser tolerates missing keys (an empty text, no group).
- A title that matches two shows stays "missing" (red) until the volunteer renames one; the sentence says what to do.
- The readiness pull doubles the request count at check time; nothing dispatches.

## Dependencies
- Depends on: ADR-032 (the driver, Decisions 5, 11, 13), ADR-034 § 4 (the rows), W7 (the children), V14 (the app's session log),
  `sha2` (FA-113).
- Constrains: V17 (the kit's layout file is this set file), the eval's `--truth-from-screen` (truth is tapped against the re-sliced
  set), any later occurrence resolver (reads `app_index` and the groups from the set file).
- Founder decisions: FA-122 (the mandate), FA-123 (max lines off), FA-124 (the formatter runs after every sync).

## Review trigger
The first booth run disagrees with the stub on `get_show`; a church needs repeating layouts; the set file is read by anything but voxxa;
the `setsource` row passes its 220 estimate or 95 % of its cap.

## Amendment 1 (2026-12-05, V22): the set is re-sliced at Songs and read back at launch
- **At Songs** (FA-130): before the microphone opens, when no session runs and the conductor is not inside a song,
  `setsource::at_songs_app` re-slices the loaded order from a connected FreeShow that answers, as Refresh does
  (`rebuild_into`, the set file written only for a set it keeps (the V22 review), `install_app`), and the window gets the songs (`set-refreshed`). FreeShow
  closed, another presenter, no set, or a rebuild that found no show at all: the set stays as loaded (D8 holds: never
  `plain` over a built set). Inside a song (Off then Songs, `Singing` or `InterVerseSilence`) the set is not rebuilt, so
  the slide and the conductor's position are kept (FA-129). The red rows 6/7/8 keep their rules.
- **At launch** (FA-132): with the saved presenter form FreeShow, once the reconnect settles, `load_setlist` with no JSON
  runs `setsource::today_app`: the newest `sets/<today>-*.json` by modified time (`today_set`) becomes the set through
  `read_set` (D7's reader, its first caller) without asking FreeShow, so a closed FreeShow keeps the `app`s; the
  conductor is built, `sent.global/song` cleared, nothing sent. A file of another day is not looked at; no file today, a
  set already loaded or a session running loads nothing.
- **One arming at a time:** a Songs start, Refresh and the launch load each hold `setsource::ARMING` from their checks to
  their install (or the microphone's start), so none installs a set under a session that has begun. D8's refresh rule is
  unchanged.
