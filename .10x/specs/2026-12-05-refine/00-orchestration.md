# 00 · Orchestration: how the plan runs, lane by lane

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the founder 2026-12-05 20:35 UTC ("Yes to all", `07-founder-decisions.md`).

**Status:** Approved with the pack (FD-01). **Written:** 2026-12-05 (UTC) by the integrator (Opus).
**Built on:** `tmp\common-rules.md` (rewritten 2026-12-01, binding), the lane briefs `tmp\v22-build\brief.md`, `tmp\v23-build\brief.md`
and `tmp\review\v22-review-brief.md`, FA-80 (one build lane plus one review transaction per step), and the founder's standing order of
2026-12-05 05:03. This file replaces `common-rules.md` for every task in `06-implementation-plan.md`.

## Reading this file

1. [Knowing what this replaces](#knowing-what-this-replaces).
2. [Following the standing rules](#following-the-standing-rules): the safety rules word for word, then the lane mechanics.
3. [Running a lane](#running-a-lane): Phase A → founder approval → Phase B → review transaction → merge → rc → install.
4. [Using the six skills](#using-the-six-skills): which skill applies in which phase.
5. [Briefing a build lane](#briefing-a-build-lane) and [Briefing a review transaction](#briefing-a-review-transaction): the two
   prompt templates. A fresh lane runs a task from one of these plus its block in 06.
6. [Running the orchestrator's checklist](#running-the-orchestrators-checklist).

## Knowing what this replaces

| Earlier source | What it said | Status now |
|---|---|---|
| `.10x/specs/2026-10-24-delivery-plan-and-prompts.md` § 7 | One prompt per session, ponytail on, P-numbered prompts | Replaced. Its rule that the first increment retires the biggest risk stays (06, Milestone 1). |
| `.10x/specs/2026-11-11-prompts-10x-team.md` | Two lanes per step (`/10x` and `/ponytail`), a comparator, Q-numbered prompts | Replaced by FA-80: one build lane, then one review transaction. The state-file habits stay. |
| `tmp\common-rules.md` | The Never rules, cargo, gates, lane scan, git, records, final message, the standing order | Folded in below. The Never rules are copied word for word. |
| `tmp\v22-build\brief.md`, `tmp\v23-build\brief.md` (with AMENDMENT 1) | The build brief shape and the Phase A / Phase B split | Rewritten as the build template below. |
| `tmp\review\v22-review-brief.md` | The review brief: lenses, fix policy, final message | Rewritten as the review template below. |

The records layout (`.10x/status.md`, `handoff.md`, `decisions/<role>/`, `reviews/`, ADRs) and the founder's answer file
(`.10x/specs/2026-11-24-founder-action-items.md`) do not change.

## Following the standing rules

### Never

These are copied from `tmp\common-rules.md` without change. They bind every lane, every review and the orchestrator.

## Never
- Never open `C:\dev\voxxa-church-private\`, `C:\dev\voxxa-private\`, `fixtures/private/`, or any `.wav` / `.mp4` / `.m4a` / `.mp3`.
- Never touch `C:\dev\voxxa` or `C:\dev\voxxa-newton` (the founder's checkouts). Your worktree is the only tree you write.
- Never open the microphone. Never press a key into Presenter or FreeShow. Never send a request to the real FreeShow on this PC
  (ports 5505/5506), to the ATEM switcher, or to any LAN device. Never start an installed app (FreeShow, Presenter, voxxa).
- Never read, print, quote or commit lyrics or heard words. Slides are indices; songs are "P1", the church is "the pilot church",
  the PC is "the booth PC". Numbers, labels and file:line only, in every file, commit, PR and message.
- Never paste a secret. Secrets live in `Secrets.ts` (`bun C:\Users\Lighthouse Media\.claude\LIFEOS\TOOLS\Secrets.ts has KEY`).
- Caps only go down. Never raise a line-budget cap. `scripts/loc_budget.py` must exit 0 (tokei 15.0.0 is installed).
- Never merge. Draft PR only; the orchestrator runs the review transaction and merges.

### Surfacing a refusal

If the permission layer refuses an action, note it in your output and continue with what you can do. Do not route around it: no other
tool, no other path to the same effect. A refusal that blocks the task stops the lane, and the orchestrator puts it to the founder.

### Running cargo on the booth PC

- `CARGO_TARGET_DIR=C:\dev\v13a-pony-target` (warm cache), `-j 2`, **one cargo command at a time on this PC**, started in the background
  and polled (a cold command takes 10–20 min). A GPU build uses `C:\dev\vulkan-target` and still counts as the one cargo user.
- The booth PC is open for builds and tests at all hours until this plan is done (FD-08, founder 2026-12-05 06:17: "always
  open until this is done"). One rule, with no exception: no cargo command while a live service runs, because FreeShow and
  voxxa share the 4 cores. The founder approved it on 2026-12-05 at 20:35 UTC, with the summary that said "The builds run one
  at a time on the booth PC. None run during a service." For Sunday 2026-12-06 that means no cargo from 06:00 to 13:00
  America/Chicago. Before a cargo command, check that no service is running; if one is, wait.
- Every local release build sets the V0 flags first (`-O2` on whisper.cpp; `scripts/check-msvc-release-flags.sh` must pass). whisper-rs-sys
  does not rebuild when only flags change, so clean it first (`cargo clean -p whisper-rs-sys --release`; ticket 2026-12-05 03:45).

### Passing the gates

Before the draft PR: `cargo fmt --all -- --check`; `cargo clippy --all-targets -- -D warnings` and the same with `--features cli`;
`cargo test --features cli` (all green; count the tests before and after); every replay and golden test in `src-tauri/tests` unchanged
and green; `python -I scripts/loc_budget.py` exit 0; the media-guard test green. When `src/` changed: `npm run test:gui`,
`npm run test:gui:e2e` and `npm run build`. The mutation check, Quick Scan and Ship Audit rows are in 06 § Defining done.

### Scanning every commit

Pattern file: `C:\Users\Lighthouse Media\.claude\jobs\a943ff57\tmp\lane-scan-regex.txt`. Do not retype the regex inline; the Bash tool
mangles backslashes. On each commit's added lines,
`git diff -U0 <base>..HEAD | grep '^+' | grep -v '^+++' | grep -n -E -f "<pattern file>"` must print nothing.

### Committing and opening the draft PR

- Identity on every commit: `git -c user.name=nategroks -c user.email=90542470+nategroks@users.noreply.github.com commit …`
- Every commit message ends with these two lines:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`
  `Claude-Session: https://claude.ai/code/session_013pUm9EvnPiNtZ3A9SARJd7`
- Push: `git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push -u origin <branch>`
- Draft PR: `gh pr create -R nategroks/voxxa --draft --base main --head <branch> --title … --body-file …`. The body holds the Ship
  Audit table and ends with `🤖 Generated with [Claude Code](https://claude.com/claude-code)` and the session URL on the next line.
- The repo may warn "LF will be replaced by CRLF"; that is fine. Do not change `.gitattributes`.

### Keeping the records

- `status.md` and `handoff.md`: one entry each per lane, in the existing style (dated, bold lead, file paths in backticks).
- `.10x/decisions/<role>/church-autoadvance.md` for the roles the brief names; `.10x/reviews/YYYY-MM-DD-<T-xx>-tickets.md` for anything
  deferred.
- The founder's answers: `.10x/specs/2026-11-24-founder-action-items.md` (newest batch at the top) and `07-founder-decisions.md`. The
  process: `.10x/specs/2026-11-24-process.md` and this file.

### Writing the final message

Per task: what landed (file:line), rows before → after / cap, tests before → after, gates run with their result, the PR URL, deviations
from the brief with the reason, open items as ticket rows, and the founder's booth checklist lines. Numbers only; no lyrics; no private
paths.

## Running a lane

Every task in 06 runs through the same seven steps. T-01 and T-02 are booth and analysis tasks; they skip steps 1–4 and follow their
blocks in 06.

```mermaid
flowchart LR
    A["1 · Phase A<br/>spec and seams<br/>(no code)"] --> B{"2 · Founder<br/>approves?"}
    B -- "changes" --> A
    B -- "yes, dated" --> C["3 · Phase B<br/>supermatt:tdd build<br/>draft PR"]
    C --> D["4 · Review<br/>transaction"]
    D -- "High or Medium" --> D
    D -- "merge when CI is green" --> E["5 · Merge<br/>(orchestrator)"]
    E --> F["6 · rc tag<br/>(founder's go)"]
    F --> G["7 · Install<br/>rc_install_verified.py"]
```

1. **Phase A (spec and seams).** The build lane writes `.10x/specs/YYYY-MM-DD-<T-xx>-spec.md` in its worktree: the task restated, the
   code read with file:line, two or three approaches with cost and risk and one recommendation, edge cases, the seams with the break
   each test catches, the budget per row, a handoff per screen touched, and the done check from 06. No test and no application code.
   The lane stops and sends the spec path and a ten-line summary. Phase A uses no cargo, so it runs while another lane builds.
2. **Founder approval.** The orchestrator relays the summary. The founder approves, changes or rejects the spec and its seams. The
   approval date goes into the spec's header. No application code before that date (standing order, 2026-12-05 05:03).
3. **Phase B (build).** The same lane, resumed: red then green, one vertical slice at a time at the approved seams; the gates; the
   mutation check; Quick Scan; the Ship Audit rows; a de-ai pass on every doc and message string; the records; one draft PR.
4. **Review transaction.** A fresh review lane on the build branch. It fixes High and Medium findings on the branch with failing-then-
   passing tests and tickets the rest. Its verdict is one of: merge when CI is green, concerns, do not merge.
5. **Merge.** The orchestrator merges on green CI after a "merge" verdict. No lane merges.
6. **rc.** The orchestrator tags `v0.1.0-rc.N` when the founder says so. The build workflow makes the draft pre-release.
7. **Install.** On the founder's decision and never during a live service: `tmp\rc_install_verified.py <setup.exe> <tag epoch>`, which
   refuses while voxxa runs and reruns `/S` until the PE link stamp postdates the tag.

## Using the six skills

Each lane loads the six skills with the Skill tool at its start, plus `writing-skills:de-ai` for the last pass on prose.

| Skill | Phase A (spec) | Phase B (build) | Review transaction |
|---|---|---|---|
| `anthropic-skills:no-vibe-tells` | The task's slice of the Doc Pack; Law Pass and Motion Pass on paper; the Pre-Code Gate lines that apply | Phase 2 rules while building; Quick Scan; Ship Audit rows from 06 | Re-run Quick Scan and the Ship Audit rows; check the drift log (row 16) |
| `10x-Team:senior-engineer` | Read the code; two or three approaches; a recommendation; edge cases; the testing strategy | Hold to the approved approach | Code-review lens: correctness, clarity, simplicity, tests, security |
| `10x-Team:sde` | Read upstream decisions and the state files; plan the files | Small changes in the existing patterns; a test with every change; the state files | Write the review's state files |
| `writing-skills:google-dev-docs` | The spec's prose | Docs, runbooks, help text, error messages (what went wrong, how to fix it) | Check every changed doc and message |
| `design:design-handoff` | A handoff per screen touched: layout, tokens, components, every state, interactions, sizes, edge cases, motion, accessibility | Build to it | Compare each built state to it |
| `supermatt:tdd` | Name the seams and the break each test catches, for the founder to confirm | Red before green; one slice at a time; no change-detector tests; `mutate.sh` before finishing | Confirm each test goes red for its break; re-run a sample of mutations |
| `writing-skills:de-ai` | Last pass on the spec | Last pass on docs and copy | Last pass on the review record |

`mutate.sh` lives at `C:\Users\Lighthouse Media\.claude\plugins\synced\fb56fedf-23a1-42cf-b3ad-81f340d98ea0_16d357c6-2b17-43a6-8a8e-1f411bb525df\eb9bad6a-bfd3-46ad-b064-8555875016cc\skills\tdd\scripts\mutate.sh`.
Run it as `sh <that path> [-b BUILD] [-t SECONDS] TEST MUTATION...`; a large batch runs in the background, and the working tree stays
untouched until it exits.

## Briefing a build lane

Copy this template into `tmp\<slug>-build\brief.md`, fill every `<…>`, and start the lane with it. The orchestrator creates the worktree
first; the lane never runs `git worktree add` against `C:\dev\voxxa-newton`.

````markdown
# <T-xx> build lane: <task title> (voxxa, the booth PC, <date>)

You are the build half of FA-80 for task <T-xx>. You never merge.

## Read first, in order
1. `<pack>\00-orchestration.md` § Following the standing rules. They bind you.
2. `<pack>\06-implementation-plan.md`: the block for <T-xx> and § Defining done for every task.
3. Every ID the block cites: stories in `01-prd.md`, screens, seams and copy in `03-uiux-and-handoff.md`, flows in `04-app-flow.md`,
   entities and endpoints in `05-backend.md`, decisions in `07-founder-decisions.md` (with the founder's answers).
4. `.10x/handoff.md` (current section), the newest `.10x/status.md` entries, and the ADRs the block names.

`<pack>` is `.10x/specs/2026-12-05-refine/` in your worktree once the pack is merged; until then
`C:\Users\Lighthouse Media\.claude\jobs\a943ff57\tmp\refine-plan\`.

## Load the skills
With the Skill tool: `anthropic-skills:no-vibe-tells`, `10x-Team:senior-engineer`, `10x-Team:sde`, `writing-skills:google-dev-docs`,
`design:design-handoff`, `supermatt:tdd`, and `writing-skills:de-ai` for the last pass.

## Where you work
- Worktree `C:\dev\<slug>`, branch `<slug>/<short-name>` off `main` <sha> (<what main holds>).
- Budget rows you touch, now: <row> <used> / <cap>; <row> <used> / <cap>. Caps only go down.
- Tests now: cargo <n>, test:gui <n>, e2e <n>.

## Phase A: write the spec, then stop
Write `.10x/specs/<date>-<T-xx>-spec.md`:
1. The task in your own words, with its IDs.
2. The code you read, with file:line.
3. Two or three approaches, each with cost and risk; one recommendation.
4. Edge cases and failure paths.
5. The seams under test, each with the break it catches.
6. The budget per row: estimate, and what you remove if a row is full.
7. A handoff per screen touched (design-handoff), with every state from 03.
8. The done check from 06, copied.
Then stop. Send the spec path and a ten-line summary. Write no test and no application code.

## Phase B: build, after the approval
Start only when the orchestrator relays the founder's approval. Write the approval date in the spec's header.
1. Red then green, one slice at a time, at the approved seams only. Name each test's break in its name or comment.
2. Run the gates (00 § Passing the gates) and the lane scan on every commit.
3. Run the mutation check on every changed file; list survivors with the input you tried.
4. Run Quick Scan on the touched files; fix or justify each hit.
5. Check the Ship Audit rows 06 names for this task; put the table in the PR body.
6. Edit any doc in the pack the build departs from, and add a row to 06 § Recording drift.
7. Run a de-ai pass on every doc and message string you wrote.
8. Write the records: `status.md`, `handoff.md`, `decisions/sde/` and `decisions/senior-engineer/` for slug `church-autoadvance`, and a
   tickets file for anything deferred.
9. Commit, push, open the draft PR titled "<T-xx>: <title>".

## Your last message
00 § Writing the final message, plus the founder's booth checklist lines for this task.
````

## Briefing a review transaction

Copy this template into `tmp\review\<T-xx>-review-brief.md`, fill every `<…>`, and start a fresh lane with it after the build lane's
final message.

````markdown
# <T-xx> review transaction: <task title> (voxxa, the booth PC, <date>)

You are the review half of FA-80 for task <T-xx>. You never merge.

## Read first, in order
1. `<pack>\00-orchestration.md` § Following the standing rules. They bind you.
2. `<pack>\06-implementation-plan.md`: the block for <T-xx> and § Defining done for every task.
3. The approved spec `.10x/specs/<date>-<T-xx>-spec.md` (approval date in its header) and every ID it cites.
4. The build lane's final message: `<path>`.

## Load the skills
The same seven as the build lane.

## Where you work
- Worktree `C:\dev\<slug>-review` on branch `<slug>/<short-name>`, commits `<base>..<head>`, draft PR <url>.
- Budget rows and test counts the build lane reported: <rows>; cargo <n>, test:gui <n>, e2e <n>.

## Your lenses
1. **Acceptance.** Run each acceptance criterion and failure case the task's stories name. A Must criterion that fails is High.
2. **Seams and tests.** Each test goes red for its named break: revert the fix in a scratch copy, or re-run a sample of mutations with
   `mutate.sh`. A test that cannot go red, or a change-detector test, is Medium.
3. **Safety.** Any path where voxxa moves a slide while it is in Manual (after STOP, a hand move or a lost connection), starts
   following past a Not ready, starts again by itself, or blanks the screen against the operator is High.
4. **Budget and gates.** Rows before and after; no cap raised; the gates and the lane scan re-run by you, with numbers.
5. **Screens.** Every state in 03's table for each screen touched; Quick Scan; the task's Ship Audit rows.
6. **Docs and drift.** Every departure from the pack edited and logged; copy in the FA-110 voice; error lines say what went wrong and
   how to fix it; no lyric, title or heard word anywhere.

## Fixing what you find
Fix every High and Medium on the branch, each with a test that fails on the lane's head and passes after, using the commit identity and
trailers in 00. Put each Low in `.10x/reviews/<date>-<T-xx>-tickets.md`. If the permission layer refuses a fix, stop that fix, leave
the patch in `tmp\review\`, and report it. The PR stays a draft.

## Records
`.10x/reviews/<date>-review-<T-xx>.md` (verdict, findings by lens, gates, rows), one `status.md` line and one `handoff.md` line.

## Your last message
Verdict first: merge when CI is green, concerns, or do not merge. Then findings by lens with severity and file:line, the gates with
numbers, rows before → after, the commits you added, the founder's booth checklist lines, and what you could not verify.
````

## Running the orchestrator's checklist

For each task, in 06's order:

1. Check the decisions the task's block cites have answers in `07-founder-decisions.md` (a blank means the recommendation stands).
2. Create the worktree and branch off current `main`; fill the build template; start the lane.
3. Relay the Phase A summary to the founder. Record the answer and date in the spec through the lane.
4. Start Phase B. Allow one cargo user on the PC; queue the next lane's Phase B, never run it beside this one.
5. On the build lane's final message, fill the review template and start the review transaction.
6. On a "merge" verdict and green CI, merge. Update `status.md` and `handoff.md` if the lanes did not.
7. When a milestone's tasks are merged, ask the founder for the rc and the install date. Install with `rc_install_verified.py`.
8. After the first Sunday on a new rc, score it (T-01's method) and add the numbers to the milestone's exit check in 06.
