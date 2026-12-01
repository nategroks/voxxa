# Build and development process look-back before deployment (2026-11-29)

The founder asked on 2026-11-29 for a look back through the build and development process "with 10x team, ponytail and
any other skills" before deployment. This is that one review transaction. Base: main `808274b` (PR #200 merged), read
in a detached read-only worktree; records only on `records/lookback-2026-11-29`. Lenses: 10x-Team Phase 5 (QA, Security)
and Phase 6 (DevOps, SRE); `ponytail-audit` at level `full` (skill text applied verbatim, § 4). The Claude Security full
scan is the orchestrator's (§ 6). No code changed. No cargo ran (the V3b lane holds the build slot). No microphone, no
installed app, no slides app touched (Presenter and FreeShow run on this PC; untouched). The private folders were not
opened; the private term file was read only by `grep -f` in the lane scan, never printed.

**Markers.** (measured) = measured by this review on 2026-11-29 between 21:00 and 23:30 church time (CST), at `808274b`,
with git, `gh` (read-only API calls), tokei 15.0.0 and `python scripts/loc_budget.py`; (cited) = from the `file:line`
named; (inferred) = derived from measured or cited numbers; (opinion) = this review's judgement. Paths are relative to
the repository root; `.10x/` paths drop the prefix where the context is clear.

**Top five findings.**
1. **High.** `main` requires 1 of 6 CI jobs ("media guard"), and the admin role bypasses it "always"; the agents push as
   that admin. Nothing stops a red or unreviewed commit reaching `main` (§ 1, R1).
2. **High.** The lane scan's second command silently loses its user-path and IP checks when typed inline, as the
   briefs print it: 1 of 3 planted lines found inline, 3 of 3 from a script file (§ 2, P7).
3. **High (before secrets exist).** Release secrets would be repository-wide, readable by a workflow on any branch an
   agent pushes; put them in a tag-only environment before the founder adds the first one (§ 1, R2).
4. **Medium.** The Presenter path to Gate 1 is tied to the FreeShow track: V11 waits for V8b, which waits for the
   founder's V3e rows. Split V11 so Presenter does not slip with FreeShow (§ 3).
5. **Medium.** The written freeze rules and the practice disagree: 5 merges landed inside the Friday 18:00 → Sunday 14:00
   window (FA-28, never answered), and lanes build on the booth PC on service days and would do so in the Christmas
   booth freeze (§ 2, P3).

---

## 1. Release pipeline

**The four questions, answered.**
- *Can a release be cut from main today with one tag?* Yes. `git tag v0.1.0-rc.2 <green main sha>` and a push run
  `build.yml`: it checks the tag form, that the tag's version equals `tauri.conf.json` (0.1.0, the same in `Cargo.toml`
  and `package.json`, measured), that the commit is on `main` (`build.yml:58-87`), and makes a draft pre-release only
  (`build.yml:89-127`). `v0.1.0-rc.1` is taken (draft since 2026-11-23, measured). Main `808274b` is green, 6 of 6 jobs,
  run 46344518644 (measured).
- *Signed or honestly unsigned?* Unsigned on every platform: the repository has 0 secrets and 0 variables (measured,
  names only). Windows says so twice (warning `build.yml:415`; body `docs/releases/release-body.md:26`). macOS (ad-hoc,
  not notarized) and Linux (no `.asc`) say so only in the run log; the draft's body is silent about them (R5).
- *What is missing for the next rc?* No code. The founder's approval of the tag (FA-08 has no recorded answer, § 2 P2),
  then the V0 proof: the Windows job's "-O2" check has never run in `build.yml` (last `build.yml` success 2026-11-23,
  V0 merged 2026-11-25; measured; `status.md:398`). Recommended before it: R3 (a green-CI check in the release job).
- *Required checks and CODEOWNERS right?* No (R1, R12). *Founder-only pipeline steps?* Eleven; the checklist lines are at
  the end of this section.

**Findings** (severity is (opinion); each with the smallest fix).

| # | Sev. | Finding | Evidence | Smallest fix |
|---|---|---|---|---|
| R1 | High | Ruleset `main` (id 27988429) requires only "media guard" (1 of 6 jobs); bypass actor = repository role 5 (admin), mode "always"; no pull-request rule; "branch up to date" off. Agents push with the admin identity, so a direct push or an admin merge skips every check | `gh api …/rulesets/27988429` (measured); job names `ci.yml:29,140,150,181` | Founder, settings only: require the 6 job names; remove the bypass actor (or limit it to pull requests); add a pull-request rule with 0 approvals (FA-88) |
| R2 | High (latent) | Secrets would be repository-level. Any workflow file on any pushed branch can read them; 13 `archive/*` branches carry old workflow files and one push already produced a run of an old `build.yml` (parse failure, 0 jobs, 2026-11-24) | 0 secrets today; 1 environment (`github-pages`, unprotected); run list (measured) | Founder: a `release` environment with a tag rule `v*`; signing and updater secrets go there, never at repository level; `environment: release` on the 3 build jobs, pinned by `release_config.rs` (FA-89) |
| R3 | Medium | The release job never checks that the tagged commit passed CI; with R1 open a red commit on `main` can be drafted | `build.yml:58-87` | ~8 lines in "Tag, version and main": read the check runs for `$GITHUB_SHA` and require the 6 CI jobs = success; pin it in `release_config.rs` |
| R4 | Medium | The V0 "-O2" check has never run in a real release job | runs (measured); `decisions/devops/church-autoadvance.md` (V0, "Proof still open") | Tag `v0.1.0-rc.2` on a green `main` commit; record the run ID and the two `-O2` lines (FA-90) |
| R5 | Medium | The draft body says Windows is unsigned but says nothing about macOS (not notarized: Gatekeeper blocks) or Linux (no `.asc`), nor that a key-less draft carries no updater manifest | `release-body.md:1-26`; `build.yml:196-198,241,294-296` | The release job appends one line per platform from the detected paths (Windows signer or "unsigned"; macOS notarized yes/no; Linux `.asc` yes/no; `latest.json` yes/no), ~10 lines |
| R6 | Medium | Updater key custody open since 2026-11-23: every installed copy trusts only pubkey ID 84F2CD98C608E9C9; a booth may never get an rc, so the minder flip needs a published full release, and the key must be settled before it | `tauri.conf.json:86`; `status.md:394,491`; `docs/RELEASING.md:66` | Founder confirms or regenerates the pair before any publish (FA-89) |
| R7 | Medium | Shadow Sundays run `voxxad` (CLI, not in the installers) "with the same build and configuration as the live run", but no record ties a scored Sunday to a commit or to the "-O2" check; the tools zip (V5c) is deferred | `plan.md:513` (cited); Cargo `cli` feature | One line in the shadow checklist: the `voxxad` commit hash and the "-O2" check result, numbers only. Later, optional: `build.yml` uploads `voxxad.exe` as a workflow artifact (not a release asset) |
| R8 | Low | `ci.yml` and `pages.yml` use mutable tags, one a branch (`dtolnay/rust-toolchain@master`); `build.yml` and `winget.yml` pin SHAs and a test enforces it only there. Impact is small (read-only token, no secrets on PRs) | `ci.yml:41,45,50,55,143,144,153,154,184`; `release_config.rs:368` | Pin by SHA as `build.yml`; extend the pin test to `ci.yml` and `full-eval.yml` (FA-02's drafted ticket) |
| R9 | Low | `bundle.targets: "all"` adds an `.rpm` and two `.app.tar.gz` nobody asked for: rc.1 had 9 assets, the body lists 6 | `tauri.conf.json:55`; `decisions/devops/church-autoadvance.md` (rc.1 assets) | List the targets (nsis, msi, dmg, appimage, deb); updater bundles stay behind `createUpdaterArtifacts` |
| R10 | Low | "Deploy Website" failed 11 of 11 runs (Pages disabled by decision); if Pages is ever enabled it publishes all of `docs/` | `gh run list` (measured); `pages.yml:30-33` | Delete `pages.yml` and the empty environment (§ 4, #6) |
| R11 | Low | `$schema` points at a third-party fork of Tauri (editors fetch it) | `tauri.conf.json:2` | The official Tauri v2 schema URL |
| R12 | Low | CODEOWNERS covers 3 kit paths; `process.md:26-28` says it lists owners per path. The workflows, `tauri.conf.json` (pubkey, CSP), `capabilities/` and `scripts/loc_budget.py` (the caps) are absent, and with every agent acting as the owner's account no code-owner review can be required | `.github/CODEOWNERS:3-5` | Add those paths (as a checklist); enforce by tests instead: `release_config.rs` and `capabilities.rs` exist; add "no existing cap rises versus `origin/main`" to `loc_budget.py` (~15 lines) |

**Kept as they are (positives).** Drafts only, a published tag is never rebuilt (`build.yml:103-108`); signing paths
skip cleanly and say so (`build.yml:397-419`); updater signatures are made over the final, Authenticode-signed bytes
(`build.yml:530-541`); one writer for `latest.json` (`build.yml:573-600`); release actions pinned by SHA and tested;
updates only when the operator asks, never while listening (ADR-020). Rollback for a service is the operator taking
over (V13a's HOLD and STOP hotkeys, merged today), not a downgrade (`RELEASING.md` § 5) (opinion: adequate).

**Founder-only pipeline checklist (numbers and yes/no only).**
1. Required checks on `main`: 1 / 6 today (measured) → 6 / 6. Bypass actors: 1 → 0.
2. Secrets in the `release` environment: SignPath 0 / 4, Azure 0 / 6, updater 0 / 2, winget 0 / 1 (measured: 0 in all).
3. Holds the private key of pubkey ID 84F2CD98C608E9C9: yes / no.
4. rc.2 approved: yes / no. Windows job: "-O2" flag lines 2 / 2; run ID recorded.
5. SignPath approval given within 3,600 s of the request (the step's timeout, `build.yml:500`).
6. Draft assets: 6 named in the body (9 until R9 lands).
7. Support address set (`src-tauri/src/help/mod.rs:16` is empty today, measured): yes / no.
8. winget identity confirmed: yes / no.
9. Social preview uploaded: yes / no.
10. Publish only when line 3 is "yes".
11. After publishing: `winget.yml` run conclusion; a full release only (pre-releases skip, `winget.yml:30-42`).

---

## 2. Development process

**FA-80 works (opinion, from the records).** One build lane plus one review transaction merged 6 PRs on 2026-11-29
between 16:24 and 21:02 (measured, 5 of them this wave). The reviews found and fixed real defects: V13a's review found a
must-fix (a Back press under HOLD moving forward three slides, `reviews/2026-11-29-ponytail-v13a.md:27`); V3e fixed 6 of
10 ponytail findings, V3 4 of 8, V19a 6 of 10 (cited, `status.md:27-34`). Keep the shape. The findings below are about
what surrounds it.

| # | Sev. | Finding | Evidence | Smallest fix |
|---|---|---|---|---|
| P1 | High | The state files are too long to be current. `status.md` 493 lines / 122,897 bytes; `handoff.md` 477 / 82,583 (measured). Every lane reads both first (`CLAUDE.md:8`): about 51,000 tokens (inferred, 4 bytes a token). `status.md` "In Progress" still holds Q3 items of 2026-11-12, "Pending" holds a done Q10 close-out with 5 unchecked sub-items, R15 quotes pre-V7 rows. Today's wave added 3,534 record lines against 1,763 code, script, test and kit lines (measured, `17468f8..808274b`) | `status.md:363-388,460`; `handoff.md:3-277` | A bounded "Current" section and an archive rule (below) |
| P2 | High | "Every FA is answered" is not true. No answer is recorded for FA-02 (ticket batch), FA-08 (Q11 batch: which build, rc, secrets, key), FA-09 (delete the prototype) or FA-28 (the freezes); FA-17 and FA-21 wait for the V10 walkthrough by the file's own line 65 (measured, grep of every FA id) | `handoff.md:8`; `founder-action-items.md:289,357-405,637-639` | Re-ask the four in one batch (§ 7: FA-90, FA-91, FA-95, FA-97) and correct the sentence |
| P3 | Medium | Freeze rules drift from practice. `process.md:91`: no merge Friday 18:00 → Sunday 14:00; PRs #191–#195 merged Friday 23:41 to Saturday 06:32 (measured). `CLAUDE.md:24`: "nothing runs on the booth on a service day"; today's lanes committed on the booth PC (where Presenter and FreeShow run, `reviews/2026-11-29-ponytail-v3.md:7`) between 16:24 and 21:02 (measured; cargo ran, `:7-9`). FA-28 recommends no dev build on the booth Dec 18 – Jan 3 while the plan schedules cargo steps then (`plan.md:68`) | as cited | One rule, written once (FA-91); move builds off the booth PC (FA-92) |
| P4 | Medium | Founder-item numbers collide across parallel lanes: FA-81 was taken by both the V3 review and V19a; renumbered to FA-86 | commits `d34dee7`, `6bc0a1f` | The orchestrator assigns FA numbers at merge; lanes use step-local ids (`V13A-01` worked) |
| P5 | Medium | Records mix UTC and local dates. Work done on the evening of 2026-11-29 (CST) is dated 2026-11-30: batch 10, batch 11, the V19a file names, `status.md:36` "Last Updated 2026-11-30". Batch 11 (2026-11-30) now reads as older than batch 12 (2026-11-29) | `founder-action-items.md:31,39,67`; `date` vs `date -u` (measured) | Church-local date in every record and file name |
| P6 | Medium | The built-in `/security-review` refused in 4 of 4 review transactions and `/code-review` needed a PR URL or path workaround or was done by hand: the review session's working directory is not a repository | `ponytail-v3e.md:67`; `ponytail-v13a.md:41,59`; `ponytail-v19a.md:41,57`; `ponytail-v3.md:40,58` | Start each review session inside its worktree; record each command's exit |
| P7 | High | The lane scan regex loses its user-path and IP checks when typed inline through the harness: a doubled backslash arrives single and escapes the next bar, merging the last two alternatives. Planted made-up lines: inline 1 of 3 found (only the e-mail), from a script file 3 of 3, bracket form 2 of 2 (measured; confirms `ponytail-v3e.md:84-88`). The regex is printed in 3 places | `skills-and-context-layout.md:207`; `process.md:121`; the wave's common rules | Commit one script for the regex part; run it in CI on the PR's changed files; the private term file stays local and is added by a local wrapper (§ 5, item 2) |
| P8 | Medium | The budget system escalates small placements to the founder and its 95 % trigger is always on. 5 rows and 1 driver are at or above 95 %: everything else 894 / 904, conductor 1,169 / 1,200, voxxad 573 / 600, voxxa-eval 594 / 600, GUI 2,860 / 3,000, `keystroke.rs` 396 / 400 (measured). Four line-placement escalations in 3 days (FA-78, FA-79, FA-86, V13A-01). Prompts budget one row while the code lands in another (V3: voxxad +21 unplanned; V13a: 58 hotkey lines). Per row "caps only go down", but the sum of caps went 13,517 (after Q10; inferred from the caps cited at `status.md:460-475`) → 16,483 (measured), +22 % (inferred), through new rows | `CLAUDE.md:31`; `loc_budget.py:158-175`; `ponytail-v3.md:76-87`; `ponytail-v13a.md:81-95` | Each prompt carries a row map (every row it may touch, with a share); replace the 95 % sentence by the Phase 2 share check; record one product-wide ceiling that new rows trade against (FA-96) |
| P9 | Medium | Orphaned steps: V1 (delete the prototype, uv) and V9 (session-log and help-bundle privacy) are pre-approved or depended on (V12 needs V9; the wiring table reserves V9 10) but have no row in the round-3 sequencing table; V19a/V19b are not in it either | `prompts-round-3.md:83-110`; `plan.md:177-180,409-412` | Add the rows (§ 3); V9 before the first service-audio shadow Sunday |
| P10 | Medium | Two ticket stores. Q-step tickets are issues (147 open, measured); V-step tickets stay drafted in review files because FA-02 was never answered (no `v*` labels among open issues, measured) | `founder-action-items.md:37` | FA-02 (a): the orchestrator files them per step (FA-97) |
| P11 | Low | `process.md` § 2 still draws two lanes, a comparator and verifiers A/B; FA-80 is a dated paragraph. Its gates list `kit_check`, which does not exist (V5b deferred) | `process.md:32-50,65-68,122,171`; `kit/tools/` (measured) | Redraw § 2 for FA-80; mark `kit_check` "after V5b" |
| P12 | Low | The kit's lyric-key guard is a manual grep; CI does not run it | `handoff.md:65-66`; `ci.yml` (measured) | A 3-line step in the `budgets` job |
| P13 | Low | Actual cost per step is never recorded, though `process.md:144-145` requires it (0 entries in `status.md`, measured), so the cost bands cannot be recalibrated | as cited | Record it or drop the rule |

**Proposed shape for the two state files (P1; opinion, not applied).**
- `status.md` opens with a **Current** section of at most 60 lines: the phase line; the last 5 merged steps (step, PR,
  merge hash, record path: one line each); the open founder items (ids and one line each); the two gates with their
  counters (Gate 1 0 / 2 scored shadow Sundays; Gate 2 0 / 4 green Sundays, 0 / 300 occurrences); the next 3 steps;
  health. Risks list only open risks with current numbers.
- `handoff.md` keeps at most 150 lines: the read-first pointer, the budget row table, "what the next steps have" only
  for steps not yet run, and the founder checklist pointer.
- **Archive rule:** when 5 newer steps have merged, a step's section moves to `.10x/archive/<file>-YYYY-MM.md`
  (append-only) and leaves one line with the commit hash, as the existing Handoff History does (`handoff.md:460-477`).
  Done checklists move at once. Facts that later steps need move into `CLAUDE.md` or the ADR first, then the section
  is archived. Git history stays the source of truth.

---

## 3. Critical path to deployment

**What the gates allow.** Gate 1: 2 consecutive scored shadow Sundays meeting the Correct bar, then songs mode with a
minder at the PC. Gate 2 removes the minder and is **Tier A only** (FreeShow with read-back) (cited, `process.md:97-101`;
ADR-022 § 3 at `adrs/022-score-following-follower-and-the-95-definition.md:19`). So "deployable on Presenter" can only ever mean Gate 1; Gate 2 needs FreeShow (cited).
ADR-022 § 3 also makes the V6 held-out gate and V11's safety tests preconditions of any ship (cited).

**The long pole is founder-side, not agent-side (inferred).** Scoring a Presenter shadow Sunday needs a desk recording
of the service and tapped truth (`plan.md:513`), which needs FA-06 option (b), consent for service audio
(`founder-action-items.md:380`). FA-06 is answered "the founder's own voice first; the worship team later"
(`founder-action-items.md:26`). V6 needs at least 10 songs and 2 worship leaders (`founder-action-items.md:379`). After
V3b, the agent-only queue is about 4 steps (V9, V1, V4, V13s); everything else waits for a founder action: consent and
recordings, the V8c task 0 probe line (`handoff.md:12`), F5 and the V3e rows, the V10 walkthrough (FA-17, 21, 58, 60,
61, 62 gate V13s and V14, `prompts-round-3.md:101-103`), and the release key.

**Shortest critical paths (inferred from the cited dependencies).**
- **Presenter, Gate 1:** FA-06 (b) → F1 recordings and tapping (Dec 6, Dec 13, January) → **V6** → **V11-B** (the
  follower port with Tier B keys only) → 2 scored shadow Sundays → the flip PR, which also needs **V13s**, **V8c** (a
  manual move must re-anchor, FA-61; Presenter has no read-back, so only a position source sees it), the V10 walkthrough
  answers, and a published release with the key settled (R6). In parallel now: **V3b** (input chain: the raw feed gave
  2 Whisper passes in 200 s, +12 dB gave 152, ADR-030:24) → V9 → V4 (the live configuration, ADR-022 § 3; CPU Tiny took
  138.2 s for a 120 s take, `status.md:9`).
- **FreeShow, Gate 1 then Gate 2:** F5 → V3e founder rows (a weekday before Dec 18) → go → **V8b** → V11-A (the Tier A
  jump test) → F7 dark Sundays Jan 10, 17, 24 → FA-48 at the end of January → double-build Sundays (Gate 1 on Feb 7
  and 14) → Gate 2, not before late April 2027 (cited, `plan.md:69-76`).
- **Dates.** On the plan's own calendar V6 reaches 10 songs Jan 4–10 and V11 ends about Jan 24 (cited, `plan.md:69-71`),
  so Presenter's shadow Sundays fall Jan 31 and Feb 7 at the earliest and the flip on Feb 14 at the earliest (inferred):
  no earlier than FreeShow's Gate 1. The split is worth doing because a V3e slip (founder rows after the Dec 18 freeze)
  then no longer delays Presenter (opinion). Founder time before the freeze: 14 weekdays, at most about 10 h at FA-71's
  4 h a week (inferred); the queued booth tasks (probe 5 min, F5 1 h, V3e 2 h, F4, two tapping sessions of 45 min) fit if
  consent arrives first (inferred).

| Step | Verdict | Reason | Gate affected |
|---|---|---|---|
| V3b task 6, input chain (building now) | keep | without it the booth feed reaches the recogniser 2 times in 200 s (ADR-030:24) | G1, G2 |
| V3b rest (onset port plan, F4 live test) | keep | V11 ports `aligner/onset/` from it; lateness beyond the 1 s match window is a miss and costs recall | G1, G2 |
| F1 corpus, FA-06 (b) | keep (founder) | V6 and every scored Sunday need service audio | G1, G2 |
| V6 held-out gate | keep | ADR-022 § 3 ship rule | G1, G2 |
| V4 GPU proof | keep | Gate 1 is scored on the live configuration | G1 |
| V3d remaining lab tasks | **merge** into V11 task 5 | the port plan is recorded (#191, #192); the remaining takes feed V11's equivalence run | none lost |
| V11 | **split**: V11-B after V6; V11-A (Tier A jump, `tier_a_jump_verifies_by_readback`) after V8b | Tier B (task 4b) needs no FreeShow driver; today V8b gates the whole step (`prompts-round-3.md:501,516`) | G1 on Presenter no longer waits for V3e |
| V9 session-log privacy | keep, **schedule** (orphan) | service-audio shadow Sundays write session logs on the booth | G1 (privacy) |
| V1 prototype delete | keep, **schedule** (orphan, S) | removes a script that opens the mic and presses keys unguarded (§ 4, #2) | none |
| V13s readiness | keep | health check within 30 min of the service (FA-67), watchdog, runbooks, before any key is pressed live | G1 flip, G2 |
| V8c position sources | keep (task 0 first, founder) | FA-61 re-anchor on Presenter | G1 flip on Presenter |
| V14 Run screen | keep, off the shadow path | the minder UI for the flip; waits on the V10 walkthrough | G1 flip |
| V19b overhaul | **merge** slice 1 into V14 (FA-84 (c)); **defer** slices 2–5 behind G1 | in no gate; restyling V14 twice wastes a step | none |
| V18 slice 2 | **defer** to before G2 | card v0 exists; G2 needs two volunteers passed | G2 |
| V12 practice memory | **defer** behind G1 | no gate names it | none |
| V3f aligner lab | **defer** | "never before V6 for any product decision" (`prompts-round-3.md:97`) | none |
| V3c | **cut** unless its condition holds | conditional on Small > 1.0 s per pass | none |
| V15 | **split**: G1 readiness (scoring checklist, runbook set, acceptance in occurrences) now; the full close later | Presenter scoring needs no read-back | G1 earlier |
| V16 rename and icon | keep timing as the founder chose (FA-72), but land it before the first publish | renames change exe and updater artefact names | none |
| F5 → V3e rows → V8b | keep (FreeShow track) | Tier A | G2 |
| V17 church side, F7 | keep, after the V3e go / FA-48 | the migration itself | G2 |
| Release chain (key, rc.2, signing, publish) | keep (founder) | a booth may never get an rc (`RELEASING.md:66`) | G1 flip |
| Q11, Q12 / Q13 | **defer** behind G1 | not in a gate | none |

---

## 4. Ponytail audit (level `full`)

What this repo does: voxxa listens to the singing in a church and tells the slide program (WorshipTools Presenter
today, FreeShow next) when to move to the next lyric slide. It is a Tauri desktop app (Rust core, web GUI) plus two
developer tools (`voxxad`, `voxxa-eval`) and a church setup kit. Load assumed: one operator on one booth PC, one service
at a time; the costly mistakes are a wrong slide in front of the room and the stream, a crash mid-service, and private
data in a public repository.

**Must fix**

1. **The app downloads its speech model from a moving address with no checksum** (`src-tauri/src/transcription/mod.rs:37-40`)
   - **What this is:** The app fetches the Whisper model file from Hugging Face at the `main` branch.
   - **Problem:** `main` can change. A booth would then run a different model than the one V6 measured (the "one frozen
     setting" of ADR-022), and whisper.cpp would parse a binary nobody checked. CI already pins the Tiny model's SHA-256
     (`full-eval.yml:39-40`); the app does not (0 checksum lines in `src-tauri/src`, measured). Issue #9 is open since Q2.
   - **Fix:** Put a commit hash in the URL and check a SHA-256 per model (6 constants; reuse CI's Tiny value). About 15
     lines in the recognizer row (208 left).
   - **If we skip it:** Accuracy numbers stop describing what the booth runs, and a changed file is loaded unverified.

2. **An old Python script opens the microphone and presses Right in whatever window has focus** (`main.py`, `voxxa/engine.py:6`, `voxxa/controller_keyboard.py:1-10`, `requirements.txt`)
   - **What this is:** The prototype from before the Rust app, still in the repository root.
   - **Problem:** `python main.py` on the booth during a service sends Right to the focused window (Presenter, the stream
     software, a terminal) with no front-window guard: both dangers the safety lines forbid. It needs 5 unpinned
     packages. FA-09 recommended deleting it; V1 never ran (§ 2, P9).
   - **Fix:** Delete the 8 files (336 lines, measured).
   - **If we skip it:** A second, wrong "how to run voxxa" path stays one command away.

3. **The privacy scan before each commit misses two of its checks when typed by hand** (`.10x/specs/2026-11-26-skills-and-context-layout.md:207`)
   - **What this is:** Each lane greps its staged files for private terms, user-profile paths, IP addresses, e-mail
     addresses and media names before committing.
   - **Problem:** Typed inline through the agent's shell, the path and IP alternatives match nothing; it still reports
     "0 hits" (measured, § 2 P7). The same regex is copied into three documents.
   - **Fix:** One committed script for the regex part, run locally and in CI; the private term list stays local.
   - **If we skip it:** A user-profile path or a LAN address can reach the public repository with a clean scan record.

4. **A broken PDF can crash the whole app** (`src-tauri/src/importers/pdf.rs`)
   - **What this is:** The PDF lyric importer (46 lines) pulls in 27 crates (cited, Q2 QA report § 9).
   - **Problem:** Q2 found panics on 4.8 % of mutated PDFs (now caught) and a stack overflow that cannot be caught
     (cited, `reviews/2026-11-11-qa-report.md:251`). Importing a bad PDF on a Sunday morning aborts the app.
   - **Fix:** Put the importer behind an off-by-default cargo feature, or cut it in the cut-list decision (FA-95).
   - **If we skip it:** One malformed file ends the session; 27 crates stay in every build.

**Should fix**

5. **Three features that do not work today still ship** (`src-tauri/src/hymnary/mod.rs`, `importers/easyworship.rs`, `discovery/mod.rs:213-275`)
   - **What this is:** Hymnary.org search (232 lines plus about 60 GUI lines), the EasyWorship importer (221 lines plus
     the bundled SQLite crate), and mDNS discovery (about 63 lines plus `mdns-sd`; the Presenter process detection in the
     same file stays).
   - **Problem:** Hymnary search answered 403 (#11), the EasyWorship importer refuses every real library (#38), mDNS has
     0 tests and listens on the LAN (#21) (cited, open issues, measured state). The cut-list decision has been pending
     since 2026-11-12 (`status.md:376`).
   - **Fix:** Decide the cut list (FA-95) and delete them.
   - **If we skip it:** About 516 Rust lines and 2 dependencies that can only fail stay to be read, built and patched.

6. **A workflow fails on every docs push** (`.github/workflows/pages.yml`)
   - **What this is:** GitHub Pages deployment; Pages is off by the founder's decision.
   - **Problem:** 11 of 11 runs failed (measured), so red runs on `main` are normal and get ignored.
   - **Fix:** Delete the file (37 lines) and the empty `github-pages` environment.
   - **If we skip it:** The next real red run is easier to miss.

7. **Code signing is described in three documents that must change together** (`SIGNING.md`, `docs/signing-policy.md`, `docs/RELEASING.md`)
   - **What this is:** 206 + 79 + 120 lines (measured); the records note they "now describe the same pipeline" (Q10).
   - **Problem:** The next signing change must edit all three; one will drift.
   - **Fix:** Keep the public policy page (SignPath needs it) and `RELEASING.md`; fold what is still true of
     `SIGNING.md` into `RELEASING.md` §§ 1 and 6; delete `SIGNING.md`.
   - **If we skip it:** The founder follows a stale page when the secrets are finally added.

8. **The records outweigh the code and every lane must read them first** (`.10x/`)
   - **What this is:** 4,036,282 bytes and 27,701 lines of records (measured) beside 16,621 lines of Rust code.
   - **Problem:** Stale lines mislead (§ 2, P1), and each lane spends about 51,000 tokens on two files (inferred).
   - **Fix:** The bounded sections and the archive rule in § 2.
   - **If we skip it:** Cost and confusion grow with every step.

9. **Two config lines turn on things nothing uses, and one points at a fork** (`src-tauri/tauri.conf.json:2,13`; `src-tauri/Cargo.toml` tauri feature `macos-private-api`)
   - **What this is:** macOS private APIs are enabled; they are only needed for transparent windows.
   - **Problem:** Both windows are `transparent: false` (`tauri.conf.json:28,41`). Private APIs also rule out a Mac App
     Store listing (inferred). The `$schema` URL is a third-party fork.
   - **Fix:** Remove `macOSPrivateApi` and the cargo feature (2 lines); use the official schema URL.
   - **If we skip it:** An unused capability stays switched on.

**Nice to have**

10. **A no-op function nobody calls** (`src-tauri/src/vad/mod.rs:83-87`): `VadEngine::initialize` has 0 callers (measured).
    Fix: delete 5 lines. If we skip it: a reader looks for a missing init step.
11. **An old self-review list in the public docs** (`docs/REVIEW.md`, 117 lines): the May-branch punch list, replaced by
    `.10x/reviews/` and the issues. Fix: delete it. If we skip it: two places look like the review record.
12. **The installers build formats nobody asked for** (`tauri.conf.json:55`): see R9.

Verdict: the code is in reasonable shape for one booth; fix 1–4 before the first published release, and decide the
cut list (5) so the deletions can happen.
Lean: -1,219 lines possible (896 code and config, 323 docs, measured; plus about 60 GUI lines, cited from Q2), -3 direct Rust dependencies from the default build
(`rusqlite`, `mdns-sd`, `pdf-extract`), -5 Python dependencies.
Not checked: no cargo, test or build ran; the GUI and the conductor, follower, dispatch and driver logic were not read
line by line (the review transactions of V8-lite, V13a and V3 cover the recent ones); no outside service was called (the
Hymnary 403 is Q2's measurement).

---

## 5. Proposed edits to the prompt pack and process (not applied)

1. `process.md` § 2: one diagram for FA-80 (build lane → review transaction with ponytail-review, `/code-review`,
   `/security-review`, the QA gates → merge); drop verifiers A/B or name them as the review's lenses; `kit_check`
   "after V5b".
2. Layout spec § 4.4, `process.md:119-123`, `CLAUDE.md` and every brief: replace the printed regex with
   `bash scripts/ci/lane_scan.sh` (committed; the regex part and the allowed exceptions) and a local wrapper that adds
   the private term file; add the regex part as a CI step over `git diff --name-only origin/main...HEAD`.
3. `CLAUDE.md` "Budget rows": replace "stop and report at 95 %" by "a step stops when its Phase 2 measured share exceeds
   what its row has left"; every prompt lists a row map (each row it may touch, with a share).
4. Prompt pack § 1 table: add rows for V1, V9, V19a and V19b; split V11 (V11-B, V11-A) and V15 (G1 readiness, close);
   merge V3d's remaining lab tasks into V11 task 5; mark V3f, V12, V18 slice 2, V19b slices 2–5, Q11–Q13 deferred (§ 3).
5. State files: the bounded "Current" section and the archive rule (§ 2).
6. Records: church-local dates in file names and text; the orchestrator assigns FA numbers at merge.
7. Review briefs: start the review session with its working directory inside the worktree; record the exit of
   `/code-review` and `/security-review`.
8. `process.md:144-145`: record each step's actual cost, or delete the rule.
9. One freeze rule (after FA-91), written in `CLAUDE.md` and `process.md` in the same words.
10. `ci.yml`: SHA-pin the actions; add the kit lyric-key grep and the lane-scan regex step; delete `pages.yml`.
11. `build.yml`: require the tagged commit's 6 CI jobs green (R3); one signing line per platform in the draft body
    (R5); list the bundle targets (R9).
12. The shadow Sunday checklist (`plan.md:513`): record the `voxxad` commit hash and the "-O2" check result (R7).
13. `RELEASING.md` § 1: the founder checklist of § 1 above, numbers and yes/no only.

---

## 6. Security scan reference

The Claude Security full scan of main 808274b finished on 2026-12-01 (21,351 s, verified, 78 of 78 researchers, 7 findings:
0 critical, 0 high, 2 medium, 5 low). Its record is `reviews/2026-12-01-security-scan.md` (findings, proposed tickets
SEC-01…SEC-06, FA-98); the report products stay local on the booth PC. F1 (floating actions in ci.yml poisoning the
release build cache) belongs with FA-88 and FA-89 of § 7. Security-relevant items this review found by other
means: R1, R2, R3, R8 (§ 1); P7 (§ 2); § 4 #1, #3, #4.

---

## 7. Founder decisions needed

Numbers FA-88 … FA-97: drafted as FA-87 … FA-96, renumbered at merge because V3b's records took FA-87 (the input
flag), the collision P4 describes. Each has a recommended answer (opinion).

| FA | Decision | Options | Recommend | Blocks |
|---|---|---|---|---|
| FA-88 | Protection of `main` | (a) as today (1 required check, admin bypass "always", no PR rule); (b) 6 required checks, bypass removed, a PR rule with 0 approvals; (c) (b) but the bypass kept for pull requests only | **(b)**: the agents act as the admin, so a bypass is a bypass for every lane | every merge |
| FA-89 | Release secrets and the updater key | (a) repository secrets; (b) a `release` environment limited to tags `v*`, secrets only there, and the key pair confirmed or regenerated before anything is published | **(b)** now, before the first secret is added | the first signed rc; any publish |
| FA-90 | The next rc and FA-08 | (a) tag `v0.1.0-rc.2` on a green `main` commit now, unsigned, to prove V0's "-O2" check, and answer FA-08 as "the booth gets only full releases; shadow Sundays use a locally built `voxxad` at a recorded commit"; (b) wait for signing | **(a)** | V0's proof; Q11's build |
| FA-91 | One freeze rule (FA-28 was never answered) | (a) no merge Friday 18:00 → Sunday 14:00 and no booth work Dec 18 – Jan 3; (b) no release, install or build on the booth Saturday 18:00 → Sunday 14:00 and Dec 18 – Jan 3; merges allowed (nothing installs itself) | **(b)** | the wave calendar; the Christmas weeks |
| FA-92 | Where lanes build | (a) on the booth PC, as now; (b) on CI and a separate development PC or cloud machine before Dec 18 | **(b)**: the booth PC drives the projector and the stream, and the freeze would stop every cargo step for 17 days | V8b, V13s, V11 in the freeze |
| FA-93 | Critical-path changes | (a) as written; (b) § 3: split V11 and V15, merge V3d's remainder into V11, defer V3f, V12, V18 slice 2, V19b slices 2–5 and Q11–Q13, schedule V1 and V9 | **(b)** | Presenter's Gate 1 independent of V3e |
| FA-94 | Consent for service audio (FA-06 (b)) | (a) after the shadow Sundays are planned; (b) ask the worship team now, aiming at the Dec 13 recording | **(b)**: no Gate 1 score and no V6 corpus without it | V6, Gate 1 |
| FA-95 | The cut list (pending since 2026-11-12) and FA-09 | (a) keep everything; (b) delete the Python prototype; cut Hymnary, the EasyWorship importer and mDNS; the PDF importer behind an off-by-default feature; Flatpak files kept or cut by your choice | **(b)** | § 4 #2, #4, #5 |
| FA-96 | The budget system | (a) as today; (b) a row map in every prompt, the 95 % sentence replaced by the Phase 2 share check, and one product-wide ceiling (today's total, 16,483) that new rows trade against | **(b)** | fewer escalations like FA-86 |
| FA-97 | Records rules and FA-02 | (a) as today; (b) the bounded state files and archive rule, church-local dates, FA numbers assigned at merge, and FA-02 (a): the orchestrator files the drafted V-step tickets | **(b)** | every lane's reading cost |

---

## 8. What this review did not check

- No cargo, no test run, no build, no GUI and no `build.yml` run (the V3b lane holds the build slot; tags are outward).
- The Claude Security scan (§ 6) and any security finding beyond the ones named here.
- Rust and GUI code line by line; the 147 open issues beyond counts and the wrong-slide and medium security labels.
- The V3b lane in progress; the lab, the private folders and the scan term list (used only through `grep -f`).
- FreeShow and Presenter themselves; any outside service (Hugging Face, Hymnary, SignPath).
- Founder time and cost actuals (not recorded, P13); the occurrence counts behind Gate 2.
- Whether the lanes before today typed the lane scan inline: the measurement above shows the inline form fails, not
  how each lane ran it.
