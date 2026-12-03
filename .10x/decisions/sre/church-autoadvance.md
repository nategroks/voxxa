# SRE — church-autoadvance

## 2026-11-19 — Q7 final (`q7/base` @ 6386f6b; both verifiers passed)
- **The runbook was exercised by a verifier:** replay from the root (exit 0), a one-fixture run (exit 1 on the total row, as the runbook says to expect) and a full eval through the stderr filter (exit 0 in 1,955 s on a loaded PC, the table equal to replay, the filtered stderr empty).
- **Two runbook-adjacent nits are tickets:** `docs/runbooks/eval-regression.md:89` says "run the printed `voxxad` command", but `voxxa-eval` prints `voxxad`'s stdout, not the command (Q7-13); and that message carries recognised words in full mode (Q7-11).
- **Decision: the zero-sockets test is part of the eval's gate set.** On Windows it counts only socket-create and connect events inside each replay's own start-to-exit window (pid alone was flaky, security review §10). If it goes red, read which pid and event ids it names before suspecting replay.
- **Open:** the full-eval workflow's first real runs, on the Q7 PR and then once by hand on `main`, set its real time budget per OS; until then 180 min is a guess.

## 2026-11-19 — Q7 finish on `q7/base`
- **Runbook change (5807ba3, from ponytail's review):** full mode's stderr is filtered to `voxxa-eval:` lines (`2> >(grep '^voxxa-eval' >&2)` in bash), as `full-eval.yml` does. `2>/dev/null` also hid voxxa-eval's exit-2 messages, which section 5 of the runbook needs for triage.
- **`fixtures/README.md` now states the determinism contract** (afeec76). The runbook's step 3c and the README agree.
- **Timing:** the full eval took 38 min in Q7 on the shared 4-core PC, against about 12 min on an idle PC in Q6. The workflow comment says so; the 180 min timeout stays.

## 2026-11-19 — Q7: runbook "eval shows regression"; what the eval gates guard

### Decisions
- **Runbook:** `docs/runbooks/eval-regression.md`. Symptoms: the CI eval step, the `voxxa_eval` and `replay_determinism` tests, and the full-eval workflow's warning, each with the line it prints and what that metric means. Triage: replay against full, and how to find the change. Then decide: real regression or re-record, with recall and missed read first, then fix or revert. It says how to change `baseline.json`: tighten in the same commit, and loosening needs the owner's approval every time. It covers errors (exit 2) and the full-eval checksum failure, and how to close out without pasting transcript text.
- **Severity order** for an eval FAIL, highest first: a false or double advance, or lower precision (a wrong slide can reach the screen); then recall or missed (a slide never shown); then blank or unblank (lyrics stay up in a prayer); then latency. A latency FAIL on a row whose recall rose is read as an improvement that needs an approved threshold change (the Q6 lesson).
- **Gates, by what they catch:**
  - CI replay step + `replay_of_the_committed_fixtures_passes_the_baseline`: a conductor or scorer change made a fixture worse. It needs no model; it runs on 3 OSes.
  - `replay_determinism` (new in Q7): replay stopped reproducing a log's own actions (a conductor change, so the log must be re-recorded with a reason), or two replays differ (nondeterminism: a bug).
  - `replay_no_sockets` (new in Q7): replay opened a socket (Linux and Windows only).
  - Full-eval workflow (manual, report only): the recogniser or the OS changes what Whisper hears. It never blocks a merge.
- **Re-recording is part of operating the eval, not a fix.** After a re-record for a non-recogniser reason, the replay table must equal the table from before it. Q7 re-recorded four logs. The input lines were byte-identical and the table was unchanged (QA report §3).

### Operability notes
- The eval has no service to page: it runs in CI. Its "incident" is a red PR or a red `main`. The owner of a red `main` is whoever merged last: fix forward or revert the same day.
- Time budget: in debug on the reference PC, a replay of all six fixtures takes about 2.5 min. The determinism test replays every log twice in parallel (about 80 s). The full eval took 38 min in debug on the reference PC in Q7 (another lane's full eval shared the 4-core PC; about 12 min on an idle PC in Q6); the workflow has a 180 min timeout per OS.
- **Model supply chain:** the app's model URL is a moving `main`. The workflow pins the SHA-256, and a mismatch fails the job; the runbook says not to just update the hash. The app itself still checks no hash (Q2-27, #9).

### Open
- The full-eval workflow's first real runs (3 OSes) happen on the Q7 PR. Until then its timing and the non-Windows tables are unknown.
- Ticket Q7-02: no notification or trend for the report-only full eval. Someone has to read the job summary.

## 2026-12-03 — V13s: the off-thread watchdog, the health check, the runbooks and the per-service report (SRE)

### Decisions
- **The watchdog is the one place doubt becomes a hold** (FA-102): five reasons, each a number against a threshold that is config with the block's defaults (`gap_ms` 2000, `stall_ms` 8000, `slow_p95_ms` 1500 over 30 s, `sound_no_words_ms` 30 000 at 10 dB over the floor, `clear_ms` 10 000, `tick_ms` 500; `<data dir>/voxxa/watchdog.json`, any subset). `audio_gap` and `slow` clear after 10 s healthy; `decoder_stall`, `sound_no_words` and `remote_session` clear on Resume and trip again at once when the condition persists. Every change is a `trace` line of numbers in the session log and a GUI event, so the service report counts holds and their seconds.
- **What each threshold costs a slide change (FA-104):** 0 ms on the happy path, by construction: the wrappers add one mutex lock per event and one `Instant` pair per decoder pass (microseconds, unmeasured), the relay one channel hop per chunk, and the thread never waits before a move. A trip holds the slide: `audio_gap` 2.0 to 2.5 s after the last captured chunk, `decoder_stall` 8.0 to 8.5 s after the last window while voice is owed, `slow` within one tick of the p95 passing 1.5 s, `sound_no_words` 30 s of sound with no words, `remote_session` within one tick. A hold costs the minder the slide moves until the clear (10 s healthy for 1 and 3) or a Resume; it never costs a wrong move.
- **The check is the Sunday gate:** six rows and four hidden rows as codes and numbers; the worst colour wins; a note may start; only a red Slides-app row blocks; after a STOP FOLLOWING the next Songs needs a check that allowed Start. `voxxad --check-ready` prints every item as `name code number colour` (11 lines) so a tech lead reads it in one glance and a script can diff it.
- **The canary** is voxxad running itself on the committed public recording (11.7 s of audio) with the Tiny model inside a 30 s budget; its action list and pass p95 are written to the manifest and compared on the next check (red at 1.5 × the recorded pass time, or a different list). Measured on this PC: one run under 15 s alone; the test uses a 90 s budget because fifteen tests share the four cores.

### Operability notes
- The runbooks are three and short (49, 42, 35 lines): `sunday-window.md` holds the booth policy as FA-67 was answered and the 17 failure modes as one table (what voxxa shows, does, what the minder does); `watchdog-tripped.md` the five codes, their clears and the thresholds; `panic-pressed.md` the stop, the re-arm after a check and the incident note. Each is reachable from its status row through `help::RUNBOOKS`.
- The per-service report (`voxxa-eval --service-report`) is the record for the gates: S1–S10 where the inputs exist (S5, S7, S8, S9 are `null` until the follow line, the levels and the dispatch times are logged), the hold count and seconds, the panic count, the demotion list; one `trend.csv` row per service under one header.
- Time: the check's level sample is 10 s; `--check-ready` with the canary about 25 s on this PC; the page's check 10 s plus the probes.

### Open
- V13S-02 (VRAM), V13S-06 (the LAN self-probe on the booth), V13S-10 (a change in the last tick before Off is not logged), V13S-13 (the slimming pass on the readiness row; V13S-01 answered (a), cap 1,300).
