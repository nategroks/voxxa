# Booth session 4, the facts of 2026-12-04 (the raw Planning Center song imports in FreeShow 1.6.7)

Facts relayed by the orchestrator from the booth PC on 2026-12-04, recorded by the W7 build lane (`w7/song-formatter`) after
`reviews/2026-12-04-booth-session-3.md`. Numbers and `file:line` only; no lyric, title or path; nothing here was done by this lane
(the lane never reads the real FreeShow data). The founder's decisions are batch 18 (FA-119 … FA-121) in
`specs/2026-11-24-founder-action-items.md`; the step is W7 (`specs/2026-12-04-prompts-w7.md`); the tickets drafted from these rows are
W7-01 … W7-13 in `reviews/2026-12-04-w7-tickets.md`. FreeShow lines at tag `v1.6.7`.

## 1. What was seen, in order

| When | Fact | Effect |
|---|---|---|
| 2026-12-04, booth | FreeShow 1.6.7's Planning Center sync imported the Sunday songs as one slide per arrangement section with every line of the section (`request.ts:1028-1065`, `getShow`): slides of 10, 13 and 16 lines were on screen. | FA-119; W7 cuts them to ≤ 3 lines (`sizes`: 10 → 3/3/2/2, 13 → 3/3/3/2/2, 16 → 3/3/3/3/2/2). |
| same | Inside the slide text: label lines such as `(REPEAT)`, `MISC 1`, `(PRE-CHORUS)`, `(VAMP)`, and lines that are only filler (`Oh`, `Yeah`). The import strips only its own markers: bare or bracketed chord-chart headers (`request.ts:109`; no REPEAT or MISC, never in parentheses), chord lines (`request.ts:57-91`), `//` repeat delimiters (`request.ts:649-673`, expanded `897-935`), COLUMN_BREAK and TRANSPOSE lines (`songKeywords.ts:5-12`). | FA-119's label and filler rules (W7 rules 1 … 6). |
| same, founder | "Max 3 lines per slide, no label lines, no filler-only lines, everything else kept in order"; "we need to format ALL songs like this moving forward". | FA-119; W7 approved as the step. |
| same, orchestrator (the v13 script) | Max lines 3 on both outputs' styles (the PROJECTOR style's `lines` set to 3) and the slide grid preview at 2 columns; backups taken, atomic saves, FreeShow closed. The style's max lines only pages the output (`src/frontend/components/output/Output.svelte:242`, `getOutputLines`); voxxa selects by layout index (`src-tauri/src/presenters/freeshow.rs:253-255`, `index_select_slide`), so a paged slide would hide its lines 4 and up under voxxa. | FA-120; real ≤ 3-line slides are mandatory, the style is the safety net. |
| same, source check (this lane) | FreeShow's API has no action that edits one slide's lines; `set_plain_text` (`src/frontend/components/actions/api.ts:231`) rewrites a whole show from plain text through `formatText` (`src/frontend/components/show/formatTextEditor.ts:14-19`: slides split on blank lines, run styles lost) and `set_show` (`api.ts:232`) replaces a show. The brief's premise "no action edits slide text" holds for one slide, not for a whole show. | W7 writes the show files with FreeShow closed (W5's and W6's way); the live path is W7-10. |
| same, source check (this lane) | A sync keeps a locally edited song only with Song origin "local" or a "yes" in the keep-local dialog (`src/frontend/IPC/responsesMain.ts:430`); "online" re-imports (`:442-459`). A re-imported show has no `meta.voxxaFormat` stamp. | FA-121 pending; W7 formats a re-imported song again (its stamp rule); run after every sync (W7-08). |
| same, source check (this lane) | FreeShow's own "max lines per slide" template setting makes children the way W7 does (`src/frontend/components/helpers/historyActions.ts:655-683`, `splitToMaxLines`), and the output's layout ref gives every child its own index (`src/frontend/components/helpers/shows.ts:428-456`; `index_select_slide` reads that ref, `src/frontend/components/actions/apiHelper.ts:197-209`). | W7's children are one slide each for `index_select_slide`; verify on the booth at the first run (W7-11). |

## 2. What it changes in the plan

- **FA-119.** W7 (`specs/2026-12-04-prompts-w7.md`): `scripts/lab/freeshow_format_songs.py` formats every `origin: "pco"` show (or one by
  name) on the booth after every Planning Center sync, FreeShow closed, dry run first; idempotent through `meta.voxxaFormat`; a
  hand-edited song is left alone unless `--force`; the first real run is the orchestrator's after the review.
- **FA-120.** No code change; recorded as the safety net. FA-103's order step (Planning Center → FreeShow) inherits the formatted songs.
- **FA-121.** The founder's call; until then every sync may re-import raw songs and the formatter runs again (W7-08).
- **Not done by this lane:** no real FreeShow data read or written; no FreeShow or voxxa started; no network call; no cargo run.
