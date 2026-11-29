# qa — Index

Decisions per feature, newest first inside each file.

## Active features
- `church-autoadvance`
  - 2026-11-29 **V10** (comparator, `v10/final`): `test:gui` 18 → 20 passed, e2e 209 → 247 passed, 0 failed (26 mock states walked under the CSP); the contrast numbers pinned by a node test that runs on three OSes; no Rust, no budget row.
  - 2026-11-28 **V18 slice 1** (comparator, `v18/final`): the minder card v0 mapped line by line to the SRE Sunday failure modes; the rota's shape checked (6 fields, 8 Sundays, no name twice in a row, the tapper on two of eight); the checklist +3 lines; the gates on kit files only (media guard 425 → 428 paths, lyric-key grep empty, none ignored, lane scan 0 in added lines). QA position: slice 1 complete; ready to merge once CI is green. Entry in `church-autoadvance.md`.
  - 2026-11-28 **V2** (comparator, `v2/final`): the nine eval columns pinned per fixture under the comparator's song-start ruling, the eight numbers proven unchanged on every row, 286 passed, 0 failed, 1 ignored (the ponytail lane's 8 tests, the 10x lane's two-song cases grafted); `--service-report` not built (FA-79). QA position: ready to merge once CI is green. Entry in `church-autoadvance.md`.
  - 2026-11-19 **Q7** close of Increment 1′: full-eval workflow (report only, 3 OSes, model pinned), replay-determinism test on 3 OSes (four fixture logs re-recorded so every log replays to its own actions), eval tables replay and full, release readiness. Report: `reviews/2026-11-19-qa-report.md`. Final at 6386f6b (both verifiers passed): ready to merge once the first CI run shows the socket, mutant and full-eval evidence; a developer preview, not a church release.
  - 2026-11-18 **Q6 close-out**: the user's baseline decision closed the blocking item; ponytail re-run compared and its scripted tests grafted; both verifiers passed at 97cc21b. QA position: ready to merge once CI is green. Final table: `reviews/2026-11-13-q6-eval-before-after.md` §7.
  - 2026-11-13 **Q6** conductor against the budget: six synthetic fixtures; before/after per fixture (false advances 1 → 0, p95 11.23 → 4.87 s); three verifier rounds; round 3 failed on one item, the `jump-be-thou-my-vision` baseline cells, which wait on the user. QA position: do not merge until the user decides. Summary: `reviews/2026-11-13-q6-eval-before-after.md`.
  - 2026-11-13 **Q5** `voxxa-eval` as the QA instrument (ADR-015); see `church-autoadvance.md`.
  - 2026-11-11 **Q2** verification of the merged base: simulate mode; 35/38 commands exercised; 18 fix-now items + Q2-44 fixed with failing-first tests; 34 tickets; ADR-011 stage window not audience-facing by default; cut-list evidence; founder checklist M1–M14. Report: `reviews/2026-11-11-qa-report.md`.
  - 2026-10-25 Windows verification of Increment 0: green with LLVM 20.1.8; bindgen 0.69 + LLVM 23 defect; build.yml YAML error. Install test pending.
