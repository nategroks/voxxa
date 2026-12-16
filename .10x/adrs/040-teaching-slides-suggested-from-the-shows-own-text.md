# ADR-040: Teaching slides are suggested from the show's own text and the speaker's words; no OCR

**Status:** Proposed (draft, 2026-12-15, from the founder's direction of the same day: "teaching presentations using OCR from
visuals (or better visual system) to change the slide based on what the speaker is teaching") · **Feature:** church-autoadvance ·
**Reversibility:** Easy (one module, suggest-only) · **Owner:** nategroks · **Step:** T-39 (`specs/2026-12-15-T-38-T-40-plan.md`)

## Context
- voxxa follows sung words against known text (ADR-009, ADR-031). A teaching deck is different: the speaker paraphrases, pauses,
  takes questions, and goes back. Word order matches badly; vocabulary matches well (inferred).
- FreeShow keeps two show categories by default, `song` and `presentation` (`src/electron/data/defaults.ts:93-96`, tag `v1.6.7`;
  cited). A teaching deck built in FreeShow is a `presentation` show; its text is the church's own, read through the same
  `get_show` parser as songs (ADR-038), held in memory, never logged.
- ADR-036 rejected OCR for re-anchor: a tesseract-class dependency, words in memory, slow on the booth PC's GTX 960 (cited).
  The deck's own text is exact where OCR guesses; OCR only adds value on image-only slides (inferred).
- Refine US-30: non-song project items are left out of the set today, so a teaching show is never a target (cited).
- Sunday safety: the microphone opens only when a person arms it (CLAUDE.md). The listening loop already runs through a whole
  service once armed.

## Decision (proposed)
1. **A teaching item** is a show in the loaded FreeShow project whose `category` is `presentation`. `setsource` keeps such shows
   beside the songs, in `BuiltSet.teaching` (show id, layout id, one text per flattened layout entry), never in `songs`: the
   conductor and the follower never see them, so no song path can target one. The set file gains `teaching` (absent when empty,
   so older set files read unchanged).
2. **Text source:** the show's own text through the parser. A slide with fewer than 3 content words is a **manual slide**: words
   never suggest entering or leaving it, only the spoken cue (Decision 4) does.
3. **No OCR in v1.** Image-only slides stay manual. Review trigger below.
4. **The suggester** (`src-tauri/src/aligner/evidence/teaching.rs`, pure). Content words = `evidence::tokens` of 4 or more letters
   minus a fixed English stop list (in the module, about 60 words). It keeps the content words heard in the last 60 s. Per accepted
   transcript: `score(s) = |heard ∩ words(s)| / |words(s)|`. It suggests **the next slide only** when `score(next) ≥ 0.5`,
   `score(next) ≥ score(current) + 0.2` on 2 consecutive transcripts, and the current slide has been up ≥ 20 s (all opinion; the
   eval sets them). A **spoken cue** ("next slide", "next page", "next point" among the newest words) suggests the next slide at
   once. Forward only; never a jump of 2; never back.
5. **Suggest only.** The suggestion uses the Run card's suggestion card (S-04) with the badge "voxxa suggests"; the operator's tap
   sends FreeShow's own `next_slide`. voxxa never moves a teaching slide on its own in v1. "Moves it" needs shadow-Sunday numbers
   and a founder answer, as T-30 did.
6. **Arming:** nothing new. While a session runs and FreeShow's output shows a teaching show (`get_output`'s show id, already read
   for read-back), the song follower takes no Goto and no Blank, and the suggester runs. When the output shows a song again, the
   song follower resumes from FreeShow's slide (T-18). STOP and HOLD stop the suggester too.
7. **Logs:** `[TEACH] suggest slide=i score_milli=n cue=0|1` (numbers only). No `trace` kind is added (CLAUDE.md, ADR-003).
8. **Budget** (FA-54): new row `teaching (src-tauri/src/aligner/evidence/teaching.rs)` estimate 110, cap 330; set source +20
   (the category and `kind`); wiring ≤ 8 (the output-show check in the loop and the suggestion event); Run +10 (the card's second
   kind). The step stops at its Phase 2 check if wiring cannot fit (FA-74), and asks.

## Alternatives
| Alternative | Pros | Cons | Why not |
|---|---|---|---|
| OCR of the output (the founder's first idea) | reads image-only slides | a heavy dependency, words in memory per frame, slow on this PC (ADR-036); guesses text the show already has | the show's own text is exact; OCR kept as the review trigger's escalation, one-time at load, never per frame |
| Small sentence embeddings (bge-small, 30–130 MB) | handles paraphrase | a model, a runtime, a licence row (ADR-005) | escalation path if word overlap fails the bar |
| A local vision-language model | reads diagrams | about 5 s per query on CPU (cited: the founder's research report of 2026-12-15, outside this repository; one community benchmark of SmolVLM-256M) | too slow and heavy |
| Time-based advance | trivial | speakers do not keep time | no |
| Auto-advance in v1 | no tap | a wrong slide mid-sermon is the most visible mistake (`specs/2026-11-24-founder-action-items.md:757`) | suggest first, measure, then decide |

## Consequences
- **Good:** teaching decks get help with no new dependency and no model; the follower's song path is untouched.
- **Bad:** image-heavy decks get little help; a speaker who never uses the slide's words gets few suggestions.
- **Risks:** a suggestion during a song's spoken intro if the output shows a teaching show (the output decides the mode, so only
  when the operator put the deck up).

## Dependencies
Depends on ADR-038 (parser), ADR-036 and T-18 (resume from FreeShow's slide), refine S-04 (the suggestion card). Constrains T-34
(a teaching song is never a lead) and the set file (`kind`).

## Review trigger
More than 25 % of a month's teaching slides are manual (no text): reconsider OCR once at load. Suggestion acceptance under 60 %
across 4 Sundays: reconsider embeddings. A suggestion while a song shows: a bug.
