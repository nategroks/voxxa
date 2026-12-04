# FreeShow reply fixtures (ADR-032 § D; Q13's FreeShow fixture)

Reply bodies the in-process stub (`tests/common/freeshow_stub.rs`) serves, in the shape FreeShow 1.6.7
(tag `v1.6.7`, commit 436d4b6) builds them, read in its source; no live reply is recorded here (the founder's
V3e `--record` rows were not run, and a live reply could carry slide text).

| File | Shape | Where |
|---|---|---|
| `get_output.json` | `{...request, data: output.out}`; `data.slide = {id, layout, index, line}`, `index` 0-based; the other keys are dropped by the driver's parser | `src/frontend/components/actions/api.ts:461`; `actions/apiGet.ts:34-37`; `actions/apiHelper.ts:248` |
| `get_shows.json` | `{...request, data: {<show id>: {name, category, timestamps, ...}}}`, the show index; the driver keeps id and name only | `actions/apiGet.ts:12-14`; `src/types/Show.ts:69-81` |
| `get_show_layout.json` | `{...request, data: [layout ref, ...]}`, one ref per slide of the show's active layout: `{type, layoutId, index, layoutIndex, id, data: SlideData}`, ids and flags, no text; the driver keeps the count only (FA-102); the stub builds `n` refs from the first one | `actions/apiGet.ts:21-24`; `helpers/show.ts:418-420`; `src/types/Show.ts:180-194`, `:372-388` |
| `get_show.json` | `{...request, data: show}`, the whole show: `settings.activeLayout`, `meta`, `slides{id: {group, children?, items[{lines[{text[{value}]}]}]}}`, `layouts{id: {slides: [{id, disabled?, children?}]}}`; the stub fills `slides` and the active layout from public-domain hymn lines (parents and children, one disabled entry, one 4-line slide, the formatter's stamp on one show); the parser (ADR-038) keeps ids, indices, groups, text and the flags and drops the rest | `actions/apiGet.ts:16-19`; `src/types/Show.ts:18-64`, `:89-112`, `:292-300`, `:320-327`, `:372-388`; `helpers/shows.ts:393-459` |
| `unauthorized.json` | the 401 body when a password is set and the bearer is missing | `src/electron/utils/api.ts:135-136` |

Ids are made up (eleven characters, as FreeShow's `uid(11)`); names are the public-domain titles of
`setlist.example.json`, plus two near-namesakes for the select's exact-or-unique rule (the review of
2026-12-02). The word `xq7sentinelword` is planted in fields the driver must drop; the tests
assert it never reaches the log sink.
