# V8-lite — the three deferred tickets (plan V8 steps 2, 3, 4), drafted, not filed

Drafted 2026-11-28 by the V8-lite 10x lane (`v8l/10x`, off 82ddbf0); the ponytail lane's draft (`v8l/ponytail` c5eec5d)
merged in by the comparator on `v8l/final`: its ids V8L-01 … V8L-03, its extra paths and its filing notes. They join the
founder's one ticket batch (FA-02, option (a): the orchestrator files them under the founder's approval). **No GitHub
issue is created by this step.** Line numbers are read on `v8l/final`: V8-lite touches `src-tauri/src/dispatch.rs`,
`src-tauri/src/commands/mod.rs:599-604` (four comment lines and the `manual_step` confirm, so that file's later lines
sit 4 below their 82ddbf0 numbers) and two test files; every other file below is untouched since 82ddbf0. Each ticket is
deferred behind the first autonomous Sunday (R17, FA-72); the founder's batch-6 answer adds the trigger: V8 steps 2–4 run
after V8c proves re-anchor. The WorshipTools profile keeps its existing `Presenter.exe` guard
(`src-tauri/src/presenters/keystroke.rs:49-63`) exactly as it is until then. Plan step 5 (the GUI tests for the two
`statusLight` sentences, word for word) is folded into tickets 1 and 3, which own the sentences.

Plan § 5 already lists two FA-02 rows for V8 (`specs/2026-11-24-founder-action-items.md:308`): "partial key sequence
leaves voxxa N slides off (`dispatch.rs:163-175`; S-10)" is **built by V8-lite** (per-key position, `position_uncertain`),
so that row needs no ticket, or closes on filing; "universal keystroke profile types into any window (`keystroke.rs:59-63`,
`INTEGRATIONS.md:260-266`; S-09)" is ticket 1 below, written out.

## Ticket 1 (V8L-01) — Every keystroke profile needs a target (plan V8 step 2; ADR-025 § 1; S-09)

**Plan text (`.10x/specs/2026-11-24-church-autoadvance-plan.md:402`):** "Every keystroke profile needs a target:
generalise `keys_allowed` (`keystroke.rs:59-63`) from 'WorshipTools only' to 'the profile's target process':
WorshipTools keeps `Presenter.exe`; other named profiles take their executable from a table (mark each name
[UNVERIFIED] until a test card confirms it); the universal profile records the front process when Songs starts
(operator clicks the presentation window; amber until then). Keys go only to the target; otherwise nothing is sent and
the amber sentence 'Bring <app> to the front.' shows."

**Files it would touch:**

| Path | Lines | What changes |
|---|---|---|
| `src-tauri/src/presenters/keystroke.rs` | 49 (`FRONT_MSG`), 54-57 (`is_presenter_exe`), 61-63 (`keys_allowed`: today `profile != WorshipToolsPresenter || is_presenter_exe(front)`), 130-145 (`KeystrokeProfile`, nine profiles) and 153-202 (their key maps: the per-profile executable table goes beside them), 206-210 (`guard`), 213-215 (`front_exe`) | the guard takes the profile's target, not only WorshipTools; `keystroke.rs` is 396 / 400, so the table and the capture live in `presenters/mod.rs` or a new presenters-row file |
| `src-tauri/src/presenters/mod.rs` | 107-120 (`PresenterConfig`), 182-213 (the trait) | the captured or tabled target travels with the config; the amber sentence per app |
| `src-tauri/src/discovery/mod.rs` | 43 (`presenter_process`: the process-by-name lookup the universal profile's capture would reuse; `keystroke.rs:66-98` `process_path` and `:99-114` `process_paths` already read the process list) | the capture reuses the discovery lookup |
| `src-tauri/src/commands/mod.rs` | 670-687 (`connect_presenter`: `PresenterConfig` built at 675-681, `connect` at 682); 277-285 (`voxxa_focused`: the foreground-pid read at the one dispatch path); 575-605 (`manual_step`: the operator steps that would also need the target) | where the operator's click on the presentation window records the front process when Songs is turned on (wiring row; its share is not in ADR-028 amendment 1 § 5 and must be stated at filing) |
| `src/simple/logic.js` | 11 (`AMBER_ASKS`, today only the WorshipTools sentence), 16-35 (`statusLight`) | the sentence "Bring <app> to the front." for every keystroke profile, with the GUI tests word for word in `tests/gui/simple_logic.test.mjs` (plan V8 step 5) |
| `docs/INTEGRATIONS.md` | 260-266, 290-296 ("found by its process" generalises), 323-324 | the keystroke paragraphs stop saying "whatever window has focus" |
| `kit/templates/bindings/keystroke.universal.json`, `kit/templates/bindings/keystroke.worshiptools_presenter.json` | (whole files) | the target executable name per profile, [UNVERIFIED] until a test card confirms it (CODEOWNERS: the founder reviews); the recorded target, if the capture is persisted per church |

**Acceptance (plan V8):** `every_keystroke_profile_requires_a_target` passes with fake drivers; no key to a window that is
not the target; GUI test for the amber sentence; replay unchanged. **Budget:** presenters row 1,396 / 2,000 (604 left) for
the table, the capture and the check; `keystroke.rs` stays ≤ 400; the wiring lines for the capture call need a stated
share. **Safety:** fake drivers and pure helpers only; never a key into a real app. Tier B keeps the universal fallback
until then (ADR-032 § 17).

Deferred behind the first autonomous Sunday (R17, FA-72).

## Ticket 2 (V8L-02) — `voxxad --presenter keystroke` refuses to start without `--target-exe <name>` (plan V8 step 3; ADR-025 § 1)

**Plan text (`.10x/specs/2026-11-24-church-autoadvance-plan.md:403`):** "`voxxad --presenter keystroke` refuses to
start without `--target-exe <name>` (update `docs/INTEGRATIONS.md:260-266`)."

**Files it would touch:**

| Path | Lines | What changes |
|---|---|---|
| `src-tauri/src/cli/voxxad/cli.rs` | 8-16 (`Args`), 25-40 (`parse_args`: `--presenter` at 33, `--shadow` at 40) | the `--target-exe <name>` flag |
| `src-tauri/src/cli/voxxad/main.rs` | 35-36 (usage text), 96-99 (the stderr warning "keystroke types into the focused window", which the refusal replaces), 267-293 (`connect_presenter`: the universal profile at 285; the target goes into the config) | the refusal, before any presenter is built |
| `docs/INTEGRATIONS.md` | 260-266, 323-324 | the flag and the refusal |
| `src-tauri/tests/voxxad_events.rs` | 1407 (the `voxxad(args)` helper the argument tests use) | `voxxad_keystroke_requires_target_exe` goes beside them |

**Acceptance (plan V8):** `voxxad_keystroke_requires_target_exe`; `--shadow`, `--replay` and `--presenter none` unchanged;
replay unchanged (`--replay` never builds a presenter, `main.rs:82`). **Budget:** voxxad row 552 / 600 (48 left), share
≤ 5 lines for the flag and the refusal (ADR-028 amendment 1 § 5: "V8 `--target-exe` (≤ 5) … deferred with their steps
(R17) and come back only inside what is left then"); the target check itself is ticket 1's, in the presenters row.
**Depends on** ticket 1.

Deferred behind the first autonomous Sunday (R17, FA-72).

## Ticket 3 (V8L-03) — An elevated target is refused with a red sentence (plan V8 step 4; ADR-025 § 3; S-12)

**Plan text (`.10x/specs/2026-11-24-church-autoadvance-plan.md:404`):** "Elevated target: on connect and every 60 s,
check whether the target process is elevated while voxxa is not (Win32 FFI in the existing style, no new crate); if so,
red: 'Presenter runs as administrator; voxxa's keys can't reach it.' If the check needs more than about 40 lines, stop
and report."

**Files it would touch:**

| Path | Lines | What changes |
|---|---|---|
| `src-tauri/src/presenters/keystroke.rs` | 20-32 (`foreground_pid`: the `extern "system"` style to follow), 66-98 (`process_path`) and 99-116 (`process_paths`): the other two `#[cfg(windows)]` FFI blocks, with their `#[cfg(not(windows))]` stubs at 34-41 and 117-125; 281-286 (`connect`: the first check) | the elevation check (`OpenProcessToken` / `GetTokenInformation(TokenElevation)` on the target and on voxxa's own process), the same shape as the existing blocks; the file is 396 / 400, so the check goes beside ticket 1's code in the presenters row |
| `src-tauri/src/commands/mod.rs` or the listening loop | 670-687 (`connect_presenter`: the on-connect check); the 60 s re-check beside the listening loop's sink (240-260) or the health check's Slides-app row (ADR-034 § 4, V13s) | the re-check's call site (wiring; share to be stated at filing) |
| `src/simple/logic.js` | 16-35 (`statusLight`; today a dispatch error is red with the app name prefixed, line 25) | the red sentence, word for word, with its GUI test in `tests/gui/simple_logic.test.mjs` (plan V8 step 5) |
| `docs/runbooks/presentation-app-not-reachable.md` | 78-81 ("Don't run Presenter as administrator") | the runbook step points at the new red sentence |

**Acceptance (plan V8):** `elevated_target_is_refused` passes with a fake elevation probe; the Win32 call is never made in
tests; GUI test for the red sentence; replay unchanged. **Open fact:** ADR-025's context line 10 marks "SendInput reports
no error" as [UNVERIFIED]; the check is needed because the drop is silent (runbook lines 78-81, handoff M15); V8-lite's
`position_uncertain` counts such a key as landed, by design. **Budget:** presenters row; about 40 lines, else stop and
report. **Depends on** ticket 1 (the target to check). **Note for the filer:** ADR-034 § 6's RDP check
(`GetSystemMetrics(SM_REMOTESESSION)`, "Win32 FFI in `keystroke.rs`'s style") and § 4's Slides-app row are the natural
home for this probe when V13s lands; file it so the two are built once.

Deferred behind the first autonomous Sunday (R17, FA-72).
