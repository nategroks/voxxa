# V3e: FreeShow probe, founder checklist, edit list, verdict (agent half)

**Status 2026-11-29: the agent half is built; every FS row and LR1 is "not run". The verdict is "pending the founder's rows".**
Author: the V3e build lane (10x-Team prompt V3e, Phase 2 evidence; Senior Engineer integrations + QA + Security roles).
Branch `v3e/build` off main `17468f8`. No Rust, no cargo, no FreeShow or Presenter contact: the scripts ran only against
their built-in fake servers on 127.0.0.1 with a made-up key and made-up text fields.

## 1. What was built

| Item | File | Size / result |
|---|---|---|
| Probe | `scripts/lab/freeshow_probe.py` | 149 lines; `--self-test` passes (measured, V3e lane, 2026-11-29) |
| Verify helper | `scripts/lab/freeshow_out.py` | 100 lines (total 249 of 250); `--self-test` passes (measured) |
| Probe sheet | `kit/templates/presenter-test-card-fs.md` | FS1–FS14 + LR1, paste cells numbers / yes-no only |
| Source notes | `.10x/reviews/2026-11-26-freeshow-source-notes.md` | 17 facts, commit `c84386f3`, re-read 2026-11-29 |
| Skill | `.claude/skills/voxxa-freeshow-probe/SKILL.md` | 45 lines |
| Binding | `kit/templates/bindings/freeshow.json` | `goto_scope` = `unique_layout`; note extended; the rest was already corrected by V17 (see § 7) |
| CI | `.github/workflows/ci.yml` (`budgets` job) | both self-tests, ubuntu only, about 2 s |
| Facts | `CLAUDE.md` § "FreeShow driver facts" | 9 lines |

Budget rows: no change (`loc_budget.py` ran: wiring 1,308 / 1,438; everything else 894 / 904; presenters 1,396 / 2,000;
`driver presenters/freeshow.rs` 128 / 400). The lab scripts are uncounted; if the EM wants a "lab scripts" row, the
number is 249 of 250 (ticket in `2026-11-29-v3e-tickets.md`).

## 2. Facts for V8b (cited from source, commit `c84386f3`; not yet measured live)

| Fact | Value | Where | Mark |
|---|---|---|---|
| Body shape | fields at the top level of the JSON body: `{"action":"index_select_slide","showId":…,"layoutId":…,"index":N}`; a `data` wrapper is ignored | `src/electron/utils/api.ts:141,151`; `src/frontend/components/actions/api.ts:448-464`, `:245` | (cited); FS3 measures |
| Index base | 1-based on the wire, 0-based in `get_output`; `index: 0` selects nothing | `actions/api.ts:454-455`; `actions/apiGet.ts:37-40` | (cited); FS4 measures |
| Key paths in `get_output` | reply `{...request, data: {slide: {id, layout, index, line}, ...}}`; kept: `data.slide.id` (show id), `data.slide.layout` (layout id), `data.slide.index` | `actions/api.ts:464`; `apiGet.ts:37-40`; `apiHelper.ts:242-253` | (cited); FS5 measures |
| Target | `showId` and `layoutId` are needed, else the editor's active show is used | `actions/apiHelper.ts:198-202` | (cited); FS7 measures |
| Replies | non-getters answer 204 even when nothing moved; a locked output is a silent no-op | `utils/api.ts:152-156`; `apiHelper.ts:243` | (cited) |
| Verify latency | median ____ ms, p95 ____ ms; timeout = 3 × median, at most 750 ms | FS5 summary line | (measured) empty until the founder runs FS5 |
| Auth | 401 JSON without the key; token in `Authorization: Bearer` | `utils/api.ts:135-136`, `:17-38` | (cited); FS2 measures |

## 3. Founder checklist (in this order; weekday, no service or rehearsal)

You are at the keyboard. Ctrl+C stops any run. FreeShow's output goes only to the booth monitor, never the projector
or the stream. The church's library never enters FreeShow. Paste only numbers, yes / no, key names. Fill the sheet
`kit/templates/presenter-test-card-fs.md` (keep it as `<church_root>\presenter-test-card-freeshow-<date>.md`) and
copy the same cells into § 4. A row you skip says "not run".

**Setup, once.** Open PowerShell in the repo. Put the key in this session only (it is never typed on a command line,
never saved):
`$k = Read-Host "FreeShow API key" -AsSecureString; $env:VOXXA_FS_KEY = [System.Net.NetworkCredential]::new('', $k).Password`
Check uv: `uv --version`. Raw probe output goes to `<church_root>\reports\probe-<date>\` (private); only the cells below leave.
Precondition: the test show exists as a unique layout (groups V1–V4 and C, every slide once), its **third slide is a
chorus slide**, and its first slide is on the output (FreeShow's output on the booth monitor). The three public-domain
hymn `.txt` files are not in this checkout (only `examples/amazing-grace.txt` is committed); use the kit's staging copies.

| Order | Row | Exact command or click | Cell to fill |
|---|---|---|---|
| 1 | FS1 | FreeShow: Settings → About for the version and date; Settings → Updates: auto-update off | version, date, auto-update off |
| 2 | FS2 | No probe run here (it would start moving slides). Send one request without the key to each port: `curl.exe -s -o NUL -w "%{http_code}" -X POST -H "Content-Type: application/json" -d "{\"action\":\"get_shows\"}" http://127.0.0.1:5505/` and the same for `:5506`; expect 401. Windows Defender Firewall → Inbound rules: TCP 5505 and 5506 scoped to 127.0.0.1. From the booth PC's own LAN address (ipconfig) run `curl -m 3 -s -o NUL -w "%{http_code}" http://<LAN address>:5505/`: a refusal or timeout is "refused" | the four FS2 yes / no cells |
| 3 | FS9 | FreeShow: import each of the three hymn `.txt` files; per song count slides and groups by eye; read `presenter_slides` from `songs.csv`; check the layout lists every slide once | the nine counts, two yes / no |
| 4 | FS3–FS7 | Put the test show's first slide on the output. Run `uv run --no-project scripts\lab\freeshow_probe.py --port 5505 --record <church_root>\reports\probe-<date>`. It sends ten moves, each followed by `get_output`, and ends with a summary row (median, p95 ms). The run takes under 15 s. After each move look at FreeShow's output and note whether it agrees with the printed `slide_index`. If it stops with "no show on the output", put a slide on the output, or pass `--show-id` and `--layout-id` (read from your private notes; never pasted) | FS3: the `A_index_*+get_output` rows show `match` true; the `B_nested_index_2+get_output` row's `slide_index` equals the previous row's (2). FS4: `A_index_1+get_output` `slide_index` 0; `index_0+get_output` unchanged. FS5: the key names in `reply`, the count of the 10 moves whose `slide_index` agrees with the screen, the summary median and p95. FS6: `group_chorus+get_output` `slide_index` (a chorus slide: yes / no) and `group_verse_1+get_output` unchanged. FS7: `A_index_3` is one `index_select_slide` call naming show and layout, from slide 2 (a verse) to slide 3 (the chorus): `slide_index` 2 and the screen agree, yes / no; the reply keys include `id` and `layout`, yes / no |
| 5 | FS8 | Presenter open; FreeShow output on the booth monitor with a video playing; Task Manager → Performance → GPU: note dedicated memory MiB, GPU %, CPU %; run `voxxad --shadow --model small` on the public-domain fixture for 3 minutes (`--minutes 3`) and read the pass-time median and p95 from its status line. Repeat with FreeShow closed | the FS8 cells, both halves |
| 6 | FS11 | Same setup, 10 minutes (`--minutes 10`); look for stutter on the booth monitor; read the dropped-hops count from the session-end line | stutter yes / no, dropped hops |
| 7 | FS12 | FreeShow: the output style the followed songs use → text transition | ms; 0 ms settable yes / no |
| 8 | FS13 | In FreeShow's output settings and Presenter's output settings: which of NDI, second display, key/alpha FreeShow offers; which input Presenter feeds the Blackmagic chain; put FreeShow's lower third on the booth monitor only | the FS13 cells |
| 9 | FS14 | Read FreeShow's shortcut list and Presenter's shortcut list; look for F14, F15, F20 | the FS14 cells |
| 10 | FS10 | Skipped (FA-53 dropped 2026-11-27) | "skipped" |
| 11 | LR1 | Apply the edit list in § 6 in the private lab. Then: `--dry-run` on T1 replayed into FreeShow (`--freeshow http://127.0.0.1:5505 --parts --dry-run`); then live singing of the test hymn with at least 2 detours (an extra chorus, a return to verse 1): `--parts --freeshow http://127.0.0.1:5505 --minutes 6`, Presenter open as on a Sunday, Task Manager GPU memory and the pass-time line watched. Ctrl+C at the first wrong slide. Record the feed and the tap truth; score with `evalparts.py` | the LR1 cells |

After row 11: stop any process you started (voxxad, the lab helper, the probe); close the test show if you like; unset
the key: `Remove-Item Env:VOXXA_FS_KEY`.

## 4. Rows (all "not run")

| Row | Result | Status |
|---|---|---|
| FS1 version and date; auto-update off | version ____ date ____ off ____ | not run |
| FS2 401 on 5505 / 5506; loopback rule; LAN request refused | ____ / ____ / ____ / ____ | not run |
| FS3 shape A moves / shape B does not | ____ / ____ | not run |
| FS4 `index: 1` first slide; `index: 0` nothing; `slide_index` after `index: 2` | ____ / ____ / ____ | not run |
| FS5 key names; matches the screen of 10; median and p95 ms | ____ / ____ / ____ / ____ | not run |
| FS6 `chorus` lands on the next chorus; `verse 1` moves nothing | ____ / ____ | not run |
| FS7 chorus repeated by one call; ids confirm | ____ / ____ | not run |
| FS8 VRAM MiB, GPU %, CPU %, pass median / p95, with and without FreeShow | ____ | not run |
| FS9 slides / groups / csv per song; names match; every slide once | ____ | not run |
| FS10 | skipped (FA-53) | skipped |
| FS11 stutter; dropped hops | ____ / ____ | not run |
| FS12 text transition ms; 0 ms settable | ____ / ____ | not run |
| FS13 lower-third path (NDI / second display / key-alpha; Presenter input; matches) | ____ | not run |
| FS14 hotkey collisions F14 / F15 / F20 | ____ | not run |
| LR1 moves; verified / mismatch / timeout; median ms; VRAM peak; pass median / p95; `evalparts.py`; detours; wrong slides | ____ | not run |

## 5. Verdict: pending the founder's rows

Rule (prompt V3e task 5): **go** if FS3 has a working shape, FS5 matches the screen on every move, FS7 repeats a chorus
by one call, FS8 stays at or under 1,600 MiB total with no FS11 stutter [est.; the founder may change the line, FA-49],
and FS9's counts and group names match. **Holyrics fallback** only if FS3 and FS5 fail so that no deterministic jump
exists (R17). **No-go** otherwise, naming the row. Verdict: ______. Record for V8b once filled: the body shape, the
index base, the verify latency (timeout = 3 × median, at most 750 ms), the `get_output` key names, and the show and
layout ids' key paths (`data.slide.id`, `data.slide.layout`; § 2 holds the cited values).

FA-48's criteria sheet: V3e go yes / no ____; FreeShow read-back agreement ≥ 99 % and 0 `position_uncertain` is a
later dark-Sunday number (V8b, F7), not this step's; library re-imported, groups match labels (FS9) ____.
FA-44: record as answered (d) and (e) with the FS rows as evidence once the rows are in.

## 6. Edit list for the private lab helper (numbered; no lab text quoted; agents never open `live.py`)

1. Put `scripts/lab/` of this repository on the helper's import path and `import freeshow_out` (it needs
   `freeshow_probe.py` beside it; both stdlib).
2. Add a `--freeshow <url>` flag. When present, build one `FreeShowOut(url, timeout_s=<FS5's 3 × median, at most 0.75>)`
   and use it **instead of** the key-press class: every place the helper sent a key for a move calls
   `out.goto(slide)` with voxxa's 0-based slide index (the class adds 1 on the wire). The URL must be `127.0.0.1`;
   the class refuses any other host.
3. Do not call `goto` at start. The operator puts the test show's slide 1 on the output, and the first `goto` aims at
   the show on the output (the class reads it from `get_output`). If that first `goto` returns `no_target`, stop.
4. Add a `--parts` flag that builds the parts-map follower from the take folder (as the parts arm already does for the
   offline score) instead of the plan-order follower, and maps each of its `(t, slide, why)` acts to
   `out.goto(slide)`.
5. Allow a backward move (a lower slide index than the current) **only** when `--freeshow` is set; without it the
   helper keeps its forward-only rule.
6. Log every move as one line: act time, `slide` index, `why`, and the `how` returned (`verified`, `mismatch`,
   `timeout`, `no_target`) with the ms from the class's log line. Never log a word, a show name or an id other than
   what the class prints.
7. On `mismatch` or `timeout` at any move: stop sending, print the line, wait for the operator (Ctrl+C). Never retry the jump.
8. Count `verified`, `mismatch` and `timeout` and print the three counts and the median ms from act to `verified` in
   the end line (the LR1 cells).
9. Pytest (lab uv project): a fake `FreeShowOut` returning the three outcomes drives the helper; assert no retry after
   `mismatch`, a backward move is refused without `--freeshow`, and the end line carries the three counts.

## 7. Binding seeds (task 6): what changed

V17 (2026-11-26) had already rewritten `freeshow.json` from the source: flat bodies, `{app_slide1}` and
`{item.project_item_index1}`, `showId` and `layoutId` on every jump, the `require_password` flag set to true, the four text getters in
`refused` and `never_read`, the cited facts in `note`. V3e (2026-11-29) re-read each cited line against `c84386f3`,
changed `goto_scope` from `presentation` to `unique_layout` (new vocabulary value; V8b's loader accepts it) with a
`goto_scope_note`, and added note item (6). Nothing under `src-tauri/tests/fixtures/freeshow/` was added: those records
come from the founder's redacted `--record` run, after the media guard passes on them and the Security role has read
every file. Q13's FreeShow seeds are the `get_output` shape in § 2 and the probe's row names.

## 8. Security review (the role inside this transaction)

- **No string from a `text`, `name`, `path`, `lyrics`, `words` or `value` field can reach stdout, the record or a log.**
  `freeshow_probe.shape()` replaces every leaf by its type and length; only the three KEEP paths keep a value, and only
  an int or a string matching `^[A-Za-z0-9_-]{1,40}$`. Dict keys print only if they match an identifier pattern, else
  `<key>`; a dict of more than 12 keys prints as a count. `freeshow_out` reads three fields (`id`, `layout`, `index`)
  with the same id test and prints only ids, the index, how and ms. Error paths print the exception type name only.
  Both self-tests plant a made-up sentinel in `text`, `name`, `path` and as a dict key in the fake's reply and assert it
  is absent from stdout, the record and the helper's log (measured, 2026-11-29).
- **The bearer goes in `Authorization` only.** The self-test asserts every authenticated request carries
  `Bearer <key>` and the key appears in no path or body, stdout or record. The key is read from the environment
  (`--auth-env`, default `VOXXA_FS_KEY`); no argument, file or clipboard path exists. No password is written to any
  file in this change (the lane scan found none).
- **127.0.0.1 only.** `freeshow_probe.post` builds the URL itself; `FreeShowOut` raises on any other host (asserted).
- **An API without a password is refused.** The probe sends the no-key request first and stops unless it gets 401 (FA-55 (a)).
- **Write actions sent:** only `index_select_slide`, `id_select_group`, `next_slide`, `previous_slide`,
  `restore_output` (the prompt's fixed list). Never a text getter. `get_shows` is reduced to a count shape.
- **Residual risks (opinion, V3e lane):** (a) a slide id that is itself a word would print; show and layout ids are generated
  identifiers, so the id test is a guard, not a proof. (b) `--record` raw replies are
  not stored at all, so there is nothing raw to leak; the redacted rows are the whole record. (c) The probe moves the
  real output of the founder's FreeShow: it needs the test show on the booth monitor and nobody in the room's
  projector path.

## 9. Tests

`freeshow_probe.py --self-test` and `freeshow_out.py --self-test`: pass locally on Windows (through `uv run --no-project`) and are
wired into CI's `budgets` job (ubuntu). The probe's test covers: shape A moves, shape B does not, the 401 row, the
sentinel and key never leaking, the key only in `Authorization`. The helper's test covers `verified`, `verified` after a
backward move, `mismatch` (a stuck fake), `timeout` (a fake slower than `timeout_s`), no leak, loopback only.
