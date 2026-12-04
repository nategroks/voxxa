# SDE — Index

## Discovered (what had been built before 10x-team)
- ~1,000 LOC Rust, ~380 LOC JS/HTML, ~260 LOC legacy Python. Pipeline and defects: `cto/church-autoadvance.md`, `staff-engineer/_index.md`.

## Active features
- `church-autoadvance` — Increment 0 complete; **Q1 merge done (2026-11-11)**; merge record, dependency table and debt in `church-autoadvance.md`. Next: Q2.
  - 2026-12-04 **W6** (build lane, `w6/rotation-from-plan`; the review transaction runs after it): the auto-advancing announcements rotation show built from the plan media FreeShow's Planning Center sync imported (FA-115 … FA-117), one stdlib lab script with a self-test, `scripts/lab/freeshow_rotation.py` (190 / 250 lines: the project by id or the newest name match, the image and video items after the "Slides Rotation Start" section up to the next section in plan order, one show with `nextTimer` 8 on pictures, `nextAfterMedia` with `loop: false` on videos and `end` on the last, placed once right after the anchor, the show reused by name, the plan's items left in place; refuses while FreeShow runs, without the anchor, with no media or with a file not yet downloaded; backups, atomic saves, counts only; W5's helpers imported); no code row touched, `ci.yml` +1 line for the self-test. Entry in `church-autoadvance.md`; records `specs/2026-12-04-prompts-w6.md`, `reviews/2026-12-04-booth-session-3.md`, `reviews/2026-12-04-w6-tickets.md`.
  - 2026-12-03 **V14** (build lane, `v14/build`; the review transaction runs after it): the Run screen for the minder in `src/run/` (248 / 350, the new row): the states and sentences as one pure function on the approved list (FA-110), the card with the first line of the current and next slide in this window only (FA-21), HOLD / Back one / Next / STOP FOLLOWING, Space = HOLD while Songs is on, the Resume card (yes / no form), the suggestion card, the Off confirm, the Check link; the stage strip in three states with the heard-words line gone (FA-60); the three screen commands and `get_status`'s `following` and `position_uncertain`; wiring net −1 by a fold; the mock on the approved words at 24 states. Task 1g built last in its own commit after FA-114 (the app's own session log in `src-tauri/src/session/`, 284 / 570). Not built: V11's side of the re-anchor. See `church-autoadvance.md` "V14".
  - 2026-12-03 **W5** (build lane, `w5/canva-pull`; the review transaction runs after it): the Canva to FreeShow weekly pull as two stdlib lab scripts with self-tests, `scripts/lab/canva_pull.py` (247 / 250 lines: OAuth 2.0 code + PKCE S256, the consent URL printed and nothing opened, the rotated refresh token owner-only outside the repo, paginated folder listing, PNG per page or MP4 by title or id, the export job polled, the manifest skip rule, stale files removed, counts only) and `scripts/lab/freeshow_place.py` (208 / 250: refuses while FreeShow runs, backs up, rebuilds the rotation show with `nextTimer` 8 / `nextAfterMedia` / `end` and the manual Announcements show, places both under their sections once, the media root once, ids stable); no code row touched, `ci.yml` +2 lines for the self-tests. Entry in `church-autoadvance.md`; records `specs/2026-12-03-prompts-w5.md`, `reviews/2026-12-02-booth-freeshow-session-2.md`, `reviews/2026-12-03-w5-tickets.md`.
  - 2026-12-02 **V19b slice 1** (build lane, `v19b/build`; the review transaction runs after it): tokens v2 with the ring teal (ADR-037, FA-81) in `main.css`, `stage.css` and `simple.css` (hex shipped, OKLCH in the comments), one reduced-motion rule, the 2 px ring with its fallback, `font: inherit` on controls, `user-select` on buttons, raw colours to tokens, red reserved (Listening and the stage hold off red, Call for help secondary), the 13 motion lines and 3 keyframes gone; the circle logo as the in-app mark with "voxxa" in type and as every app icon; GUI 2,869 → 2,809 / 3,000, Simple 450 / 450; `tokens.test.mjs` (10) and the e2e rows; T-01, T-02, T-05, T-06, T-11 (rule), T-13 (tokens), T-14 closed. Entry in `church-autoadvance.md`; record `reviews/2026-12-02-v19b-slice1.md`.
  - 2026-11-28 **V2** (comparator, `v2/final`; base the ponytail lane): `voxxa-eval`'s nine columns, the signed-delay helper, `--actions` and `--truth-from-screen` at 594 / 600; `--service-report` deferred to V13s pending FA-79 (both lanes measured the whole scope over the cap). Entry in `church-autoadvance.md`; records `reviews/2026-11-28-v2-comparator.md`, `reviews/2026-11-28-v2-10x.md`, `reviews/2026-11-28-ponytail-v2.md`.
  - 2026-11-28 **V8-lite** (comparator, `v8l/final`; base the 10x lane, two grafts and a test case from the ponytail lane): ADR-025 § 2 built: the position counted per key (`sent.song` too), the private `Sent::position_uncertain` flag with one setter (`mark_position_uncertain`) and one clearer (`confirm_position`: the song chip, the raw step, `commands::manual_step`), conductor Gotos held while set; the three readings of § 2 ruled from its text; wiring 1,288 → 1,308 / 1,438 (+20, the ceiling); tests 286 → 290; ADR-025 Accepted for §§ 1–4 and § 6; the three deferred tickets drafted (`reviews/2026-11-28-v8-lite-tickets.md`). Entry in `church-autoadvance.md`; records `reviews/2026-11-28-v8-lite-comparator.md`, `reviews/2026-11-28-v8-lite-10x.md`, `reviews/2026-11-28-ponytail-v8-lite.md`.
  - 2026-11-29 **V13a** (10x lane, `v13a/10x`; the review transaction runs after it): the `holding` and `stopped` flags with one writer `Sent::follow` and the fire-time re-check in `drive`, F13/F14/F15/F20 through the loaded plugin (`presenters/hotkeys.rs`), `/pause /resume /panic` and a numbers-only `/state`; wiring 1,308 → 1,334 / 1,438, presenters 1,396 → 1,455 / 2,000; 290 → 298 tests; entry in `church-autoadvance.md`.
  - 2026-12-01 **V8b** (build lane, `v8b/build`; the review transaction runs after it): the FreeShow driver v2 on 1.6.7 (ADR-032 Accepted): flat body, 1-based wire index, show and layout from `get_output`, one read-back after every move with `CtlError::Unverified` → `position_uncertain`, song select by id (`select_presentation`), bearer only, an open API refused, the never-call list in code; FA-102's bounded moves (the song's defined slide count from `Conductor::bound` and the show's from `get_show_layout`, both checked before any request); the `std::net` stub and 18 tests; presenters 1,397 → 1,547 / 1,942, wiring 1,348 → 1,373 / 1,438, conductor 1,169 → 1,177, voxxad 595 → 597, GUI 2,860 → 2,869; 316 → 333 passed, 0 failed, 1 ignored tests; `--watch` deferred (V8B-WATCH). Entry in `church-autoadvance.md`; records `reviews/2026-12-01-v8b-freeshow.md`, `reviews/2026-12-01-v8b-tickets.md`.

## [DISCOVERED 2026-11-11] What the May branch already built
See `decisions/architect/_index.md`. Net effect on the plan: P1.1 (wire the loop) is obsolete; P1.2–P1.6 (recognizer trait, eval, CLI) remain; P2.x narrows to "simple mode in front of the existing panels" plus signing; P3.1–P3.4 narrow to read-back, in-app playlist import and recorded-traffic fixtures; P3.5 (Planning Center) exists; P4–P7 unchanged except Flatpak already exists. Regenerated prompts: `specs/2026-11-11-prompts-10x-team.md`.

### Q0 verification (2026-11-11), for the Q1 SDE
- Q1 executes ADR-010 Decision 1 **as amended (A1–A15) and only once Accepted**. The path-by-path sides are in ADR-010 Appendix A.
- **Six textual conflicts:**

  | File | Resolution |
  |---|---|
  | `build.yml` | ours in both `releaseBody` hunks |
  | `README.md` | ours, then A11 |
  | `Cargo.toml` | May's deps block, our `[package]` |
  | `Cargo.lock` | start from ours and let cargo add May's crates; no bare `cargo update` |
  | `commands/mod.rs` | theirs |
  | `vad/mod.rs` | May's `backend,` plus the auto-merged `impl Default` |

- **Also in Q1:**
  - delete `lib.rs:105`
  - zip → 9
  - drop `env_logger`
  - regenerate `gen/schemas`
  - PD rewrite of `setlist.example.json` and the OpenLyrics example
  - GPL tag in the Flatpak metainfo
  - rewrite `loc_budget.py` (A8)
- Known clippy work after `cargo fmt`: `commands:479` (`unsigned_abs`), `commands:486` (`?`), `pptx:82` (collapsible match), `keystroke:38` (derive Default), and 8× `double_must_use` at `presenters/mod.rs:148`.
- Do not fix the 12 audit defects in Q1; they belong to Q2.
