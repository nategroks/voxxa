# ADR-041: The set file comes from any slides app that can read its slides; ProPresenter 7 first, after a probe

**Status:** Proposed (draft, 2026-12-15, from the founder's direction of the same day: "it should run regardless of which
application is being used") · **Feature:** church-autoadvance · **Reversibility:** Easy (one parser per app) · **Owner:**
nategroks · **Step:** T-40 (`specs/2026-12-15-T-38-T-40-plan.md`), after refine Milestone 4 · **Extends:** ADR-038 (the set file)

## Context
- ADR-038 builds the set file from FreeShow only: `show_slides(title) -> ShowSlides` on the presenter trait, one parser per app,
  the reply dropped after parsing (cited, `presenters/mod.rs:232-236`).
- The refine PRD scopes out every app but FreeShow "in this refinement"; ProPresenter, Proclaim and OpenSong follow in the suite
  order (FA-92; cited, `specs/2026-12-05-refine/01-prd.md:150`).
- ADR-036 already gives every app a position (frame hashes, a key hint, read-back where it exists). What a non-FreeShow app lacks
  is the **set**: today its slides come from Planning Center or a file, so voxxa slide n may not be the app's slide n (the V17a
  break, ADR-038 Context).
- Drivers today: ProPresenter 7.9+ REST (`goto_slide` via `/v1/presentation/active/{index}/trigger`, read-back via
  `/v1/presentation/slide_index`), OpenLP v2, OpenSong; Proclaim has commands and no slide read-back (cited: the founder's
  research report of 2026-12-15, outside this repository, from Faithlife's App Command API page).
  The shape of ProPresenter's presentation reply (where groups, slides, text and the arrangement live) is **unverified** here.

## Decision (proposed)
1. **One shape for every app.** `ShowSlides` and the set file stay as ADR-038 defines them. A driver that can read a
   presentation's slides implements `show_slides(title)` and builds `ShowSlides` through **its own parser module** in
   `setsource/` (`parse.rs` is FreeShow's). Same rules: the reply is dropped after parsing, no word is logged, the no-body test
   covers it.
2. **Order** (FA-92): ProPresenter 7.9+ REST next; then OpenLP v2 and OpenSong as bindings files where their replies are JSON
   (ADR-024, ADR-036 Decision 2). **Proclaim** has no slide read-back: it keeps Planning Center or file sets and ADR-036's frame
   hashes. Keystroke-only apps (WorshipTools Presenter and the like) keep files and frame hashes.
3. **ProPresenter 7, probe first (T-40 task 0, the founder):** with ProPresenter 7.9+ and a public-domain hymn presentation that
   has an arrangement, `scripts/lab/pp7_probe.py` records **key paths and counts only, never a value**: the replies of
   `GET /v1/libraries`, `GET /v1/library/{id}`, `GET /v1/presentation/{uuid}`; where the group names, the slide list, each
   slide's text and the arrangement order sit; and whether `/v1/presentation/{uuid}/{index}/trigger` counts from 0 or 1. The
   parser is written only from that line of numbers and key paths.
4. **The order of slides** is the order the app's trigger index counts (ADR-038's rule): for ProPresenter, the active
   arrangement flattened if the trigger index counts arrangement slides, else the presentation's group order. The probe decides.
5. **Budget** (FA-54): set source +60 (`setsource/pp7.rs`; after T-38 and T-39 about 521 / 660); presenters +35 (ProPresenter's
   `show_slides` and the title-to-uuid map). No new row.

## Alternatives
| Alternative | Pros | Cons | Why not |
|---|---|---|---|
| Read the app's files on disk (`.pro` protobuf, OpenSong XML) | no network | file formats change; CLAUDE.md forbids reading an app's data folder | API only |
| OCR every slide once at load | any app | a dependency; one rendering per slide; still no index map | frame hashes already give position |
| Wait for every app's API before shipping any | one release | FreeShow churches wait for nothing | one app at a time (FA-92) |

## Consequences
- **Good:** ProPresenter churches get the V17a fix (voxxa's slide n is the app's slide n) with the same set file and checks.
- **Bad:** one parser per app to keep current across app releases (ProPresenter's 2026 release notes fixed `slide_index`
  more than once; cited: the research report of 2026-12-15, outside this repository).
- **Risks:** the probe needs a ProPresenter install (a trial is enough); a church on ProPresenter 7.0–7.8 (WebSocket only) gets
  no set source.

## Review trigger
The probe shows text is not in the presentation reply (then ProPresenter stays on files); a ProPresenter release changes a key
path the parser reads; a second church asks for OpenLP or OpenSong.
