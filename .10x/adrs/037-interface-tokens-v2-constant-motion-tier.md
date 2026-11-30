# ADR-037: Interface tokens v2: hex shipped from an OKLCH source, red reserved, a motionless constant tier, net-zero rows

**Status:** Proposed (2026-11-30); accepted with the founder's FA-85 (spec approval) and FA-81 (the accent) · **Date:** 2026-11-30 · **Feature:** church-autoadvance · **Reversibility:** Easy (a token block and one media rule; every decision below can be undone in one PR) · **Owner:** nategroks · **Author:** 10x-Team (UI consultant + Product Manager + QA + Security), V19a build lane

Records the one-way-door check of `specs/2026-11-30-interface-overhaul.md` § 10. Builds on ADR-017 (Simple mode), ADR-020
§ 4 (strict CSP) and ADR-028 (rows). Number: 037 is the next free number (033 stays reserved for an aligner).

## Context
- The shipped look is the stock indigo `#6366f1` with a glow, an opaque border, one radius token beside 13 literals,
  no reduced-motion rule and three infinite animations (measured, `reviews/2026-11-30-v19a-interface-audit.md` § 2).
  White on the accent is 4.467:1 (fails AA for normal text). Red means stop, a problem, Listening and Call for help.
- The founder chose a new mark, the circle logo (teal contour lines in a teal ring); V16 ships it as the icon.
- The macOS installer allows 10.15 (`tauri.conf.json:64`); its oldest WebKit has no `oklch()` and no `color-mix()`
  (cited, spec § 3.5). The CSP allows no inline style and no remote font (ADR-020 § 4).
- GUI is 2,860 / 3,000 and Simple mode 450 / 600, with V14, V9 and V13s's shares spoken for (ADR-028).

## Decision
1. **Colour ships as hex; its OKLCH value is the source** and lives in the spec and as a comment on the token line.
   `tests/gui/overhaul_tokens.test.mjs` (and, from V19b slice 1, the same test on the shipped `:root`) checks the hex
   against the source and every contrast pair. No `oklch()`, `color-mix()` or `text-wrap` in shipped CSS while the
   macOS floor is 10.15.
2. **Semantic tokens** (spec § 3.1): four lightness steps of a teal-tinted neutral for depth, alpha borders,
   `--border-strong` for fields at ≥ 3:1, `--on-accent`, `--on-status`, `--on-danger`, two radii and a nested-corner
   rule, motion and type tokens. The accent is one of the three logo-derived candidates (FA-81), never red.
3. **Red is reserved** for stop and problems. Listening, Call for help and the stage's talking state take other looks.
4. **The constant tier does not move.** Simple mode's status, the Run card and the stage window change state
   instantly; no decorative or infinite animation anywhere; one `prefers-reduced-motion` rule sets every remaining
   animation and transition to 0 s. Occasional-tier motion (toasts, the edit hint) uses the tokens.
5. **Net zero or negative.** Every V19b slice is ≤ 0 lines in the GUI row and in the Simple-mode row; a slice that
   cannot fit stops and reports by how many lines (override 6). No new row is proposed.
6. **Dark only** until the founder answers FA-82 (a light theme is costed at about 40 GUI lines, spec § 3.4).

## Alternatives
| Alternative | Why not |
|---|---|
| Ship `oklch()` with a hex fallback line before it | doubles every colour line in a row with 140 lines left; the fallback alone is what 10.15 renders |
| Keep the indigo, fix only `--accent-strong` (V10's `#5457e8`) | passes AA but keeps the generated look and an accent unrelated to the new mark |
| Animate the stage strip with a 300 ms fade (r2-44 § 2.4, the V10 mock) | the constant tier is instant (override 5); a fade on a state the leader must read is a delay |
| A light theme now | about 40 GUI lines for a dim booth; the stage stays dark anyway |

## Consequences
Good: AA everywhere the audit measured; a look tied to the product's mark; nothing moves on its own; the rows do not
grow. Bad: V14 and V13s take the tokens before they build (V14 must not port V10's `--accent-strong` and
`--field-border`); colour needs the test to stay true to its OKLCH source. Risk: the teal accent sits nearer the
green status colour than the indigo did (OKLab 0.145 for B against 0.381); status always carries a symbol and words.

## Review trigger
The macOS floor rises above 10.15 (OKLCH may then ship); the founder asks for a light theme; a volunteer misreads the
accent as a status in the ten-minute session; a slice cannot fit its row.
