---
name: voxxa-freeshow-probe
description: How to build on, self-test and (for the founder) run voxxa's FreeShow probe and verify helper, and what must never be logged. Use when touching scripts/lab/freeshow_probe.py or freeshow_out.py, writing a FreeShow fixture, or reading the V3e review.
---

# FreeShow probe (V3e)

Two stdlib Python scripts in `scripts/lab/` (PEP 723, no dependency, uncounted by `loc_budget.py`; 150 + 100 lines, cap 250):
`freeshow_probe.py` (the fixed probe sequence) and `freeshow_out.py` (`FreeShowOut.goto(index) -> (ok, how)` for the
private lab helper; it imports `freeshow_probe`, so keep the two together).

## What an agent may do
- Run the self-tests only: `uv run --no-project scripts/lab/freeshow_probe.py --self-test` and the same for
  `freeshow_out.py`. They start a fake server on `127.0.0.1` with a made-up key and made-up text fields, and prove the
  text and the key reach neither stdout nor the record. CI runs both (`budgets` job).
- Edit the scripts, keeping both self-tests green and the line caps.
- **Never run the probe against a real FreeShow.** The founder runs it on the booth PC, on a weekday, with FreeShow's
  output on the booth monitor, from the checklist in `.10x/reviews/2026-11-29-v3e-freeshow.md`.

## What never gets logged, printed or recorded
- The key. It is read from the environment variable `VOXXA_FS_KEY` only (never an argument, a file or the clipboard),
  sent in the `Authorization: Bearer` header only, never in a URL, query or body.
- Any value of a `text`, `name`, `path`, `lyrics`, `words` or `value` field, a show name, a slide word or a group label.
  Redaction is at the parse step: key names and types survive; only `slide.id`, `slide.layout` and `slide.index` keep
  their values (and only if they look like an id or an index).
- Raw replies. They stay out of the repository; `--record` writes the redacted rows only, and nothing goes under
  `src-tauri/tests/fixtures/freeshow/` until the media guard has passed on it and the Security role has read each file.

## Never-call list (mirrors `kit/templates/bindings/freeshow.json`)
`get_output_slide_text`, `get_output_group_name`, `get_plain_text`, `get_slide` (text getters); `get_show` only through
a parser that keeps ids. Every write action in `refused` (`create_show`, `set_plain_text`, `set_show`, ...). The probe
sends only: `get_shows`, `get_output`, `index_select_slide`, `id_select_group`, `next_slide`, `previous_slide`,
`restore_output`.

## Wire facts the probe tests (source: `.10x/reviews/2026-11-26-freeshow-source-notes.md`, commit `c84386f3`)
- Fields go at the top level of the body, not under `data` (shape A moves, shape B does not: row FS3).
- `index` is 1-based on the wire and 0-based in `get_output` (row FS4). `index: 0` selects nothing.
- Always send `showId` and `layoutId`, or the jump targets the editor's active show.
- 204 means accepted, not done: read `get_output` back after every move (rows FS5, FS7).
- `id_select_group` takes a global group key and wraps; it cannot address verse 3 (row FS6).
- No password on the API: the probe stops (FA-55 (a)); it requires a 401 for the request without the key first.

## Safety lines for this step
127.0.0.1 only. Never while FreeShow's output is on the projector or the stream. Never on a service day. Never with the
church's library in FreeShow. Never press keys in FreeShow or Presenter. Numbers, indices, ids and key names only.
