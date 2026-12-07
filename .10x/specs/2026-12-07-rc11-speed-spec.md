# rc.11 speed spec: measure the founder's clock, one identity per slide, no stale moves, then the M3 gains

| | |
|---|---|
| Status | **Draft for the founder (Phase A), review round 1 applied.** Not approved. No code and no test written. |
| Date | 2026-12-07 |
| Written in | `C:\dev\t13-speed` (scratch; the team lead turns it into a worktree later). Code read at main `618f9d9`; the M1 spec branches at their close-out heads: `t03/hold-through-reconnect` (6b92a08; the head 60c7464 merges main), `t06/no-speech-no-blank` (e88549e), `t04/start-gate` (5ec60cf), `t05/ways-in-through-check` (073a551); and `refine/t34-one-song` (824c7ae). |
| Release | rc.11 = M1 safety + this speed work + the AI panel in the Set-up wizard (founder, 2026-12-07 15:21 UTC). The plan had M3 in rc.12 (`06-implementation-plan.md:87`, `:104`); the founder moved it. |
| Binding founder decisions | **2026-12-06:** target 0.8 s on average, 1.0 s max as a tracked goal. **2026-12-07 ("first two words, always"):** the clock runs from the moment the singer begins the first two words of the new line to that slide showing on the output; every report gives the mean, the 95th percentile and the worst case. **2026-12-07 15:21 UTC:** quoted below; the speed work is in rc.11. **Standing:** FA-102 (hold when unsure; only pre-selected slides; one move path through `dispatch.rs`); STOP and Manual beat everything; licensed lyrics never leave the PC; nothing on the listening thread that slows it; builds never during a service. |
| Traces | FA-102, FA-104 · FD-37, FD-38, FD-46 … FD-49 · F-0013 item 4 (Q3-4), F-0014, F-0020 item 3 · US-20 … US-27, US-83 · ADR-013, ADR-014, ADR-016, ADR-021, ADR-022, ADR-028, ADR-030 · 02 stages 1-9 · T-34 spec · `C:\_lh\shared\voxxa-vision-architecture.md` § 4, § 5, § 8 |
| Rows touched | session (+4), service report, recognizer, conductor evidence, conductor (+2), wiring (net down), voxxad, everything else (+1), and one new row, `pace/` (ADR-028 amendment 8, open point 5) |

The founder, 2026-12-07 15:21 UTC, verbatim: "1 second goal after hearing first 2 words for ALL slides, doesn't matter what it
is, there should also be regex run an different hash generated for each slide so there is no conflict between 2 slides that
may start with the same first 2 words."

Examples use made-up words ("alpha bravo charlie"). No lyric, title or name appears here. Nothing was built or run except
`python -I scripts/loc_budget.py` at 618f9d9 (exit 0). Review round 1 re-read the code at the same commits and ran nothing.
Paths under `src-tauri/src/` unless shown otherwise.

## 1. The task

The 15:21 words ask for four things: one clock for every kind of slide, starting at the first two words; one cleaned text form,
written as regular expressions, for every slide and every heard word; a hash per slide that never collides, even when two slides
open with the same two words; and a rule that picks between such slides or holds. R11-1 builds the clock. R11-2 builds the rest:
the cleaned form (written as regular expressions here and in the code's doc comment, built in plain Rust, § 4.1), an identity per
slide that cannot collide by construction (`SlideId`, which takes the hash's place, open point 10), and a next-only rule that leaves
every shared opening to the words path. R11-3 closes a confirmed bug on the same path. R11-4 buys the time.

**The 1.0 s max is out of reach in rc.11, on both readings of the clock** (§ 7.2, § 7.3). On the GPU the words path's p95 is
about 7 s, and even the key path, if turned on, has a worst case near 1.4 s from the second word at HOP 1 s. rc.11 measures the
gap and narrows it. It does not close it.

Five tickets, in delivery order, each with its own exit tests. The R11 numbers are this spec's; the integrator gives the new
tickets their T-numbers.

| # | Ticket | What it buys | Exit |
|---|---|---|---|
| R11-1 | T-13 · the yardstick | Every move logs its start stamps and parts in ms on one `heard` trace, numbers only; the report derives the founder's clock and gives mean, p95 and worst, by path | § 3.7 |
| R11-2 | Slide identity and the two-word key (new) | One normalised form, one identity per slide (`SlideId`), and a next-only two-word path that ships off | § 4.9 |
| R11-3 | The stale-transcript gate (Q3-4, new) | A hypothesis older than X (HOP + the loaded model's pass p95) is dropped, never applied | § 5.7 |
| R11-4 | The M3 gains: T-14, T-34, T-16, T-15 | The time, ticket by ticket; existing specs reused. T-30 leaves rc.11 (§ 6.4) | § 6 |
| R11-5 | The budget on the booth | Every "today" cell in § 7 measured, or named as still open | § 7.4 |

In rc.11 "ALL slides" means all song slides: no scripture or cue kind exists in the code (§ 8, open point 7).

Out of scope: the M1 tasks; the AI panel (its own spec; § 6.1 names the one rule it must keep for T-14); lowering the 1,500 ms
dwell; HOP 500 (US-25, open point 8); T-30 (§ 6.4); scripture and cue slides (§ 8).

## 2. The code read

| Where | What it does today |
|---|---|
| `commands/mod.rs:286-320` | The GUI runs the whole hot path on one thread: `listen::run` inside `spawn_blocking`. The clock is `\|_\| Instant::now()`; the input chain is `None` (`:315`) |
| `listen.rs:74`, `:77` | `HOP` 1 s, `WINDOW` 5 s. `Rolling::new` keeps its own copies (`transcription/recognizer.rs:219-232`) |
| `listen.rs:187-194` | Decode only after speech in the last hop; skip hops, never catch up, while the loop is more than a hop behind. The gate opens while `lag − caught_up ≤ HOP` (`:194`), so a decode may start up to one HOP behind its baseline; the existing test asserts exactly that (`d.1 <= hop`, `tests/voxxad_events.rs:1441`). Any slow stage costs decodes |
| `transcription/recognizer.rs:255-263` | `Rolling` decodes only on whole-second boundaries; several boundaries in one `feed` give one decode, of the newest window |
| `listen.rs:97`, `:100-101`, `:137-139` | Stream 0 is `start = clock(0)`, taken inside `listen::run`, after `audio.start()` (`commands/mod.rs:258`), the session open, `set_following` (`:272`), `hotkeys::bind` (`:273`), the watchdog spawn and `spawn_blocking` (`:286`). The loop's lag behind the audio: elapsed time less samples / 16 kHz, saturating at 0, so samples captured before `start` are invisible. `caught_up` is the lag the last time the queue was empty (the baseline: "device latency, dropped samples"). On a sample clock all of it is 0, so file-speed runs and replay never see compute time |
| `listen.rs:195-241` | Per decoded hop: `now` stamped after the decode (`:197`), the window event, `stitcher.next`, the heard event, `apply` under the conductor lock (`:215`; the all-songs score runs inside it, detection rows built inside it), the bias, the action event, which carries the post-decode stamp (`:240`). 38 code lines from `:196` |
| `transcription/recognizer.rs:40-58` | `Word` = text, start in stream seconds, confidence. `Hypothesis.end` = stream time where the decoded audio ends. Nothing downstream uses the word starts |
| `transcription/recognizer.rs:88-121` | The stitcher holds new words until 4 (`MIN_WORDS`), then hands all of them on at once ("every 1 to 3 s of singing", `:99`). `held` counts words since the last hand-off, not since a slide boundary. `next` adds a hop's new words to `heard` before it checks the count (`:112-114`). `heard` keeps the last 32 words with the start of each word's first sighting, when it sat in the newest hop at the window's edge, where Whisper's token times are least reliable (`:275-281`). Text only goes on |
| `aligner/mod.rs:421-425` | The conductor drops any transcript under 4 words |
| `aligner/mod.rs:441`, `:575-607`, `:735-794` | `score_all_songs` on every transcript: a character `partial_ratio` per song, then a softmax. About 70 ms per song on the dev PC (`:161-167`); never measured on the booth |
| `aligner/evidence/mod.rs:45-58`, `:127-185` | The tracker: last 12 words; priors stay 1.0, next 0.9, chorus 0.8, section 0.6, other 0.4; decay 0.3; a move needs ≥ 0.35, a 0.05 margin and 1,500 ms since the last move. A tie keeps the current slide, else goes to the nearest after it, wrapping (`:165-171`). `left`, the slide an operator just left, gets prior 0 (`:107-110`, `:143`) |
| `aligner/evidence/mod.rs:213-224` | `Tracker::next`, private to `evidence`: the next non-empty slide, or the slide after the verse at a chorus's end. `None` at a song's last slide |
| `aligner/mod.rs:611-628`, `aligner/evidence/mod.rs:181-184` | `follow` sets `current_slide_in_song`, and the tracker its `at`, before the Goto is dispatched |
| `aligner/evidence/mod.rs:61-69` | `tokens`: lower case, letters and digits, apostrophes joined, any other mark splits. Song detection and `best_slide` only lower-case raw text, punctuation kept (`aligner/mod.rs:427-429`, `:555-562`). No Unicode normalisation anywhere |
| `aligner/mod.rs:18-48` | `Slide { id, text, kind }`; `kind` is `"credit"` or absent. `Song` has no id. `Slide.id` is not unique across a set. Only (song index, slide index) is |
| `aligner/mod.rs:145-152` | `Input` is `Tick`, `Speech` or `Heard(String)` |
| `commands/mod.rs:294-298` | Each move: `rt_handle.block_on(dispatch(..))` on the listening thread, then its fate line. This is the only `trace_dispatch` call (`:296`): only conductor moves write fates, and each non-`Noop` action gets exactly one, in order (`session/mod.rs:339-350`). The fate's `t` is taken when it is written (`:344`) |
| `listen.rs:121-126` | The tick's Blank and Unblank dispatch from the tick branch, through the same sink |
| `dispatch.rs:214-328`, `presenters/freeshow.rs:395-435` | Inside a song: 3 sequential FreeShow requests (pre-read, select, verify). A song change: 5, 6 on a layout-cache miss, 1 more after a blank. `dispatch.rs:288` forces a second jump even when the target is slide 0. `goto_slide` refuses a target past the show's own layout (`freeshow.rs:401-408`); `jump` verifies show, layout and index (`:226-259`, ADR-032 Decision 7); `select_presentation` puts the show's first slide up with its first request and its read-back checks the show id only (`:426-430`). Any Goto after a Blank unblanks (`dispatch.rs:325-327`) |
| `commands/mod.rs:164-173`, `:518-526`; `setsource/mod.rs:388-397` | `load_setlist` has no running check; `stop_session` sets no flag on `Sent`; `install_app` clears `Sent`'s song and slide (`:393-394`) |
| `presenters/freeshow.rs:42-45` | Send timeout 3 s; `get_output` 750 ms. A stalled FreeShow can hold the loop about 4.5 s inside a song and about 11 s on a song change (inferred from the timeouts) |
| `presenters/freeshow.rs:226-250` | The verify trace (`t_sent`, `t_ack`) goes to the diagnostics log, not the session log. No FreeShow round trip has been measured |
| `session/mod.rs:1-7`, `:339-350` | The app's session log is numbers only: no `hypothesis` or `window` line. The `dispatch` trace carries `result` and `reason_code` only (`listen.rs:63-66`) |
| `session/mod.rs:184-213` | One unbuffered `writeln!` per line, on the listening thread, after each event's dispatch |
| `cli/voxxad/main.rs:42`, `:184-194` | `voxxad --shadow` dispatches nothing, so a shadow log has no `dispatch` line |
| `cli/voxxad/events.rs:44-53` | Replay feeds only stitched `hypothesis` lines (4+ words); it skips windows and traces |
| `cli/voxxa-eval/report.rs:231`, `:236` | The service report's `dispatch` and `backend` slots are `null`, waiting |
| `cli/voxxa-eval/score.rs:30-40`, `:106`, `:191`, `:208`, `:267` | `--service-report --truth` already scores timing against tapped truth: per-hit latency, action `t` minus truth `t`; nearest-rank median and p95 (`NAMES`); song-start delays and on-time shares (`V2`); all through the private `rank`, the same rule as `PassTimes::of`. `score.rs` counts in the voxxa-eval row (599 / 600) |
| `scripts/lab/freeshow_format_songs.py:36-49` | The song formatter drops filler-only lines. Its filler set: oh, yeah, yea, whoa, woah, hey, ah, la, na, m, hm, after collapsing doubled letters with the backreference `(.)\1+` (`:48`, Python's `re`). It keeps filler words inside a line |
| `session/mod.rs:139-148`, `readiness/manifest.rs:57-62`, `cli/voxxa-eval/report.rs:161-165` | Three copies of 64-bit FNV-1a; `readiness::manifest::fnv1a` is `pub`. Replay refuses a log whose set fingerprint differs; readiness keys "promoted" to a per-song fingerprint. A new serialised field on `Slide` or `Song` would break replay of every committed log |
| `Cargo.lock:4077-4079` | `regex` 1.12.3 is in the lock through `tauri-utils`, `tauri-plugin-shell` and `urlpattern`; it is not a direct dependency. It rejects backreferences, and `fancy-regex` is not in the lock |
| `transcription/mod.rs:69-71` | The app's decoder keeps whisper.cpp's default thread count and encoder context |
| `src/simple/simple.js:24` | "Songs + Scripture" is a disabled button; 01 keeps it so (`01-prd.md:152`) |

Measured numbers this spec builds on:

| What | Number | Source |
|---|---|---|
| CPU Tiny, app decoder flags, booth | median 2,254 ms, p95 2,459 ms (n 12: at n 12 the nearest-rank p95 is the largest pass) | `.10x/reviews/2026-12-05-review-v22.md:34-41` |
| CPU Tiny, booth flags, 4 threads (whisper.cpp's default on this PC, which the app keeps) | take medians 2,339-2,379 ms; take p95s 2,453, 2,613 and 5,082 ms | V24, `C:\dev\v24-gpu\.10x\specs\2026-12-05-prompts-v24.md:71` (untracked) |
| Vulkan Base, booth flags, FreeShow open | medians 253-274 ms, worst p95 314 ms, VRAM peak 1,335 MiB | same, `:68` |
| Vulkan Small, booth flags | take p95s 761-765 ms; over 301 passes median 733 ms, worst p95 806 ms; VRAM peak 1,648 MiB | same, `:70`, `:127` |
| Pass times over 301 passes of fixture audio | CPU Tiny median 2,326 ms, worst p95 5,195 ms; Vulkan Base 264 / 304 ms | same, `:123`, `:126` |
| The follower in audio time (6 public recordings, 21 truth slides; hop and word waits included, pass compute not) | Vulkan Base: fixture median 1,600 ms (best 1,200), worst-fixture p95 6,900 ms | same, `:99-111` |
| Inferred live lag (fixture median + median pass) | CPU Tiny ~4.3 s; Vulkan Base ~1.9 s; Vulkan Small ~2.5 s | same, `:118-127` |
| Vulkan Medium | crashed at load, out of device memory (0xC0000005) | same, `:94-96` |
| First GPU run | 23.6 s | same, `:140-145` |
| rc.10's check page | "My passes take 7.9 s on this PC"; cause unexplained (US-22) | `02-trd.md`, § Adding it up |
| Onset lab, 1 s passes, Small (not the booth feed) | medians of \|delay\| over slides after the first, not means: T1 1.90 → 0.18 s; T2 2.12 → 0.04 s; P1, full band, 4.30 → 4.01 s. Detector found 10/11, 5/6, 2/11 slide starts; T1 fired 7 of 11 changes by onset and had one early move at −0.26 s | `.10x/adrs/030-phrase-onset-trigger-arm-on-words-fire-on-onset.md:12-21` |

## 3. R11-1 · T-13: the yardstick

### 3.1 The clock

The founder's clock runs from the moment the singer begins the first of the slide's first two words to the moment that slide
shows on the output. voxxa can observe two points.

- **The start.** Whisper gives every heard word a start in stream time. The start of the first of the slide's first two words,
  found among the stitcher's recent timed words, is the start stamp. R11-1 compares words in `evidence::tokens` form
  (`aligner/evidence/mod.rs:61-69`), so it depends on nothing new; R11-2 switches the search to `identity::words` when it lands.
  A miss on a digit or a filler word falls to `src` 1 and is counted (§ 3.4).
- **Which sighting of a word.** A word is seen in up to five windows. The stitcher keeps the start of its first sighting
  (`transcription/recognizer.rs:111-113`), when the word sat in the newest hop at the window's edge, where the code says Whisper's
  token times are least reliable (`:275-281`). The stamp uses the start from the latest hypothesis that held the word before that
  hypothesis's newest hop, and falls back to the first sighting only when no later one exists.
- **Showing.** FreeShow's read-back that confirms the target is the last thing voxxa sees. The `dispatch` line is written right
  after it returns (`commands/mod.rs:294-297`, `session/mod.rs:344`), so that line's `t` is the showing stamp. The read-back sees
  the change start; the 500 ms fade (FD-38) runs after it (open point 2).
- **Showing, on a song change.** `select_presentation` puts the show's first slide on the output with its first request and
  confirms the show with a read-back (`freeshow.rs:426-430`). `dispatch.rs:288` then runs `goto_slide`: a pre-read, a possible
  layout fetch, a second jump and a verify, and M1 adds T-06's pre-read. The fate line comes after all of that, so on a song change
  whose target is slide 0 the stop stamp is 3 to 4 requests late. The `dispatch` line stays as it is (§ 3.3), so the report keeps
  song changes in their own row and says the stop is late there. T-16's one-jump trim (§ 6.3) moves that stamp as well as the
  slide, so its gain on song changes is read with that in mind.

Two readings of "first two words" come from every move's stamps, so a report can show either without new data (open point 1):

- **lag**, reading A, the decided clock: from the first word begun to showing.
- **two**, reading B, the 15:21 wording "after hearing first 2 words": from the end of the second word to showing. Whisper
  gives no word end, so the third word's start stands in, or the hypothesis end when the second word is the last one heard. Both
  fall at or after the second word's true end, so **two is a lower bound**.

Where the stamps are biased, the bias favours small numbers. So the report gives its headline twice, with and without `src` 1
moves (misheard or missed openings, likely the slower moves), with the `src` 1 share beside it, and booth line 2 measures the
stamps against truth.

### 3.2 Approaches

| | How | Meets the founder's clock | Cost | Risk |
|---|---|---|---|---|
| A | From the decision (the `action` line) to the fate line | No: it starts after the words, the hop wait and the decode | None; T-06's booth line already reads it | Hides the largest stages |
| B | US-20's wording: from "the audio of the window that decided" to the read-back | No: a 5 s window has no one start | Small | Half of the plan's break ("lag measured from the decision, not the heard words") |
| **C (recommended)** | Stamp the start from the slide's first two words among the heard word starts; stop at the read-back; log the stamps and the decision's parts on one `heard` trace and derive both readings in the report; score against tapped truth when a truth file exists | Yes: an estimate in every session, exact when truth is tapped | Moderate: the word starts must leave the stitcher | Whisper's word starts are approximate and unmeasured; booth line 2 settles it |

### 3.3 The change

**What each move logs.** One `heard` trace per conductor `Goto`, live and shadow, numbers only, written by the per-hypothesis
function right after `apply`. The `dispatch` line stays exactly as it is. The schema stays v1 (a new trace kind is additive).
An operator move writes no `heard` trace. Each field has one instant:

| Field | Meaning |
|---|---|
| `t` | The post-decode stamp (`listen.rs:197`), the same `t` as the move's `action` line (`:240`) |
| `w1_ms` | The first of the slide's first two words began: an offset back from `t` |
| `w2_ms` | The second word ended (the third word's start, or the hypothesis end): an offset back from `t`. A lower bound on that word's end (§ 3.1) |
| `age_ms` | `t` − the decoded audio's end (`Hypothesis.end`), less the loop's baseline: the pass plus the backlog the decode gate allowed. Exactly the quantity the stale gate compares (§ 5.2). The score is not in it |
| `score_ms` | `apply`'s own time: post-apply − post-decode (the all-songs score and the tracker) |
| `base_ms` | The loop's baseline `caught_up` at `t` (§ 3.3, the clock mapping) |
| `path` | 0 words (the tracker), 1 the two-word key (R11-2), 2 onset (reserved for T-30, § 6.4), 3 song start (detection) |
| `src` | 0 the slide's first two words were found among the heard words; 1 not found, so the deciding transcript's first new word stands in |

**What the report derives, with no app logic.** Only conductor moves write fates (`commands/mod.rs:296` is the only
`trace_dispatch` call), and each non-`Noop` action gets exactly one, in order (`session/mod.rs:339-350`). So `report.rs` pairs
each `heard` trace with the `action` line of the same `t`, and then with the next fate line in order:

- **lag** (reading A) = fate `t` − (heard `t` − `w1_ms`);
- **two** (reading B) = fate `t` − (heard `t` − `w2_ms`);
- **send** = fate `t` − action `t` − `score_ms`: the checks, T-06's pre-read, the requests and the verify, from the end of
  `apply`;
- **age** = `age_ms`; **score** = `score_ms`.

So lag − two is the two words' singing time, and lag − age − score − send is the singing plus the wait for a decode (§ 7.1 rows
0, 3, 3a and 4 together; T-13 cannot split them). Live and shadow logs share this one derivation. A shadow log simply has no fate:
its decision column runs from the first word begun to the end of `apply` (`w1_ms + score_ms`), and `path` makes every would-be
key move in it attributable (open point 3). T-16's queue carries nothing extra for the clock.

**Where it is computed.**

1. The stitcher hands out its last 32 heard words with their starts (`Stitcher::recent`, recognizer row). Beside each it keeps
   the start from the latest hypothesis that held the word before that hypothesis's newest hop (§ 3.1). `heard` itself, and so
   `overlap` and every transcript, stay as they are.
2. After an `apply` that returns a `Goto`, the per-hypothesis code takes the target's text from the `Goto` (`slide_text`, as the
   bias does at `listen.rs:231-239`), tokenises it (`evidence::tokens`; R11-2's `identity::words` once it lands) and finds the
   latest pair of heard words equal to its first two words, at or before the deciding words. It emits one `heard` trace. Numbers
   only, one line per move, not per hop.
3. **The onset stamp, set now for T-30 (path 2).** An onset move fires before its words are decoded, so a search at or before the
   deciding words would find the previous line. For path 2 the search runs after the fire: the move's `heard` trace is written
   when the slide's first two words arrive, within a set time (T-30's spec sets it), or at that time with `src` 1. When the first
   word starts after the slide showed, the move is an **early fire**: counted as an error, outside the latency mean, never a
   near-zero or negative lag.

**The clock mapping.** Stream time maps to the loop's clock with stream 0 anchored at the first chunk's arrival, less that
chunk's length, instead of `clock(0)` taken inside `listen::run` (`listen.rs:97`). That call runs after `audio.start()`
(`commands/mod.rs:258`) and the session setup (`:258-311`); samples captured in that gap put stream 0 before `start`, `lag`
saturates at 0 (`listen.rs:139`), and the code cannot see it, so word starts would map late and lag and age would read low.
Word starts and the audio end then map with the loop's baseline `caught_up` (`listen.rs:100-101`), the same baseline the decode
gate subtracts (`:194`), so a device clock that drifts against `Instant` moves the stamps with the audio. Drift of 50 ppm over a
2 h service is 0.36 s (inferred, unmeasured). The baseline goes on every `heard` and `stale` trace as `base_ms`, and the report
prints its last and largest value per session. Device latency before a chunk reaches the loop (driver buffers) stays unseen: a
small constant that makes lag read low, which booth line 2 measures. On a sample clock the anchor is `clock(0)` and the baseline
0, so a file-speed test pins the arithmetic and replay is unchanged.

**The per-hypothesis block moves.** `listen.rs:196-241` (38 code lines), from the post-decode stamp to the action event, moves
unchanged in behaviour into a new `pace/` module as one function; `listen.rs` keeps the call. Every later speed change to that
block (the stamps, the stale gate, the two-word lead, T-16's send) then lands in `pace/`, not in wiring. That needs a new row
(§ 9, open point 5). R11-1 merges after all of M1, and its move merges before any other rc.11 wiring line (§ 9). The existing
`voxxad_events.rs` and `replay_determinism.rs` tests pin the move. `Trace::Heard(pace::Heard)` is one wiring line, as
`Trace::Operator(crate::session::Operator)` is; its payload lives in `pace/`.

**The report.** `report.rs` fills its `dispatch` slot and reuses what `--service-report --truth` already has:

- With `--truth`: the existing `Metrics` (`score.rs:30-40`: per-hit latency, action `t` minus truth `t`, `:106`), its nearest-rank
  median and p95 (`NAMES`, `:191`), song-start delays and on-time shares (`V2`, `:208`), all through `score::rank` (`:267`), the
  same rule as `PassTimes::of`. `rank` is made `pub` in place (0 lines). `score.rs` counts in the voxxa-eval row (599 / 600), so
  `Metrics` itself does not change: `report.rs` computes the mean and the worst from its `latency` vector and adds send, so
  truth-to-showing is the existing latency plus send. No tap calibration is subtracted: no truth file carries one today.
- From the `heard` traces: one row per path that has data (in rc.11, path 0 and path 3; path 1 only with the switch on), each
  split inside-song against song-change (T-34's booth line; the song-change stop is late, § 3.1): n, mean, p95 and worst for lag
  and two, and the age, score and send parts. The headline is given with and without `src` 1, with the `src` 1 share beside it.
- Counts: sent, refused, `src` 1, stale drops and drop share (R11-3).
- A shadow log has no fate line, so it gets its own decision column. It is never mixed with the showing clock.

`voxxa-eval`'s own row is 599 / 600, so all of this goes in `report.rs` (253 / 720).

**Files:** `pace/` (new), `listen.rs`, `transcription/recognizer.rs`, `cli/voxxa-eval/report.rs`, `cli/voxxa-eval/score.rs`
(`pub` on `rank`, in place), `lib.rs` (`mod pace;`), `scripts/loc_budget.py`, ADR-028 amendment 8; tests `tests/pace.rs` (new),
`tests/voxxa_eval.rs`.

### 3.4 Edge cases

| Case | Behaviour |
|---|---|
| A refused move | Its `heard` trace is written at the decision; its fate says refused, so the report counts it apart and never in a latency figure (US-20) |
| An operator move (Next, Back, a song chip) | No `heard` trace |
| A blank or an unblank | Not a slide change on the clock; counted apart |
| A song started mid-way (`best_slide` past its first slide) | The slide's first two words were not sung: `src` 1 |
| The first two words misheard | `src` 1; the headline is given with and without them, and their share |
| The same pair earlier in the 32-word memory | The latest pair at or before the deciding words |
| Two moves close together | Each `heard` trace pairs with the `action` line of its own `t` and the next fate in order |
| A song change | The stop stamp is 3 to 4 requests late (§ 3.1); its own report row |
| An onset move (T-30, later) | The stamp is searched after the fire; a first word after showing is an early fire, an error outside the mean (§ 3.3) |
| A shadow run | No fate line; the decision column only |
| An old log | No `heard` traces; read as before |
| The capture's start gap and clock drift | Stream 0 anchored at the first chunk; the baseline subtracted and logged (§ 3.3). Device latency before the loop is unseen: a small low bias that booth line 2 measures |
| Privacy | Stamps are milliseconds. No normalised word or key reaches a line (test, § 3.5) |
| The extra line on the listening thread | One small `heard` line per move until T-16, beside the existing line every 200 ms tick; estimated microseconds, not measured |

### 3.5 Seams under test

Test first. Behaviour, not wording: no test reads a message string or source text. Made-up words only.

| Seam | Test (red first) | The break it catches |
|---|---|---|
| `pace` per-hypothesis function, sample clock, scripted words with starts, stub sink | A `Goto` after "… alpha bravo" whose target opens "alpha bravo": `w1_ms` equals the scripted start back from `t`; `w2_ms` uses the third word's start | the lag measured from the decision or the window end |
| same | The target's first two words absent from the heard words: `src` 1, the first new word's start | a guessed start reported as found |
| same | A word first seen at a window's edge, then inside a later window at another start: the stamp uses the later start | the edge-of-window first sighting used |
| same | `score_ms` equals a stub `apply`'s scripted time; `age_ms` excludes it | the score counted as age |
| same, wall-clock stub | A 2 s gap between `clock(0)` and the first chunk does not shift the stamps; a constant 2 s baseline does not shift `age_ms` and does not drop a 300 ms pass; a 50 ppm drift over a scripted 2 h leaves `age_ms` flat and shows in `base_ms` | lag and age read low; a baseline counted as age |
| same, a stub path-2 move | The first word starts after the fire: counted as an early fire, no lag | early fires as near-zero or negative lag |
| `report.rs` (`tests/voxxa_eval.rs`) | Sent moves on paths 0 and 3, inside-song and song-change: lag, two and send derived from heard → action → fate; mean, nearest-rank p95 (`score::rank`) and worst per row; refused and `src` 1 counted, not averaged; the headline with and without `src` 1; a shadow log fills only the decision column; a shadow key move is attributed to path 1 | paths mixed; refusals averaged; shadow mixed with showing; a key move not attributable |
| same, `--truth` | Truth-to-showing equals `Metrics` latency plus send; no calibration subtracted | a second, disagreeing truth table |
| Replay (`replay_determinism.rs`, unchanged) | Every committed log replays its action lines byte for byte | the moved block changed behaviour |
| `eval_numbers_only` (unchanged) | Green | a word in the report |
| Privacy | A marker word in a slide and in the heard words reaches no session line, report or diagnostics line | a word or key in a log |

Mutations for the check: the stamp's pair search (latest ↔ earliest), the offset's sign, `src` forced to 0, the sighting rule
(later ↔ first), the baseline not subtracted, the pairing off by one fate, p95 by a different rank.

### 3.6 Budget

`pace/` +73 (38 moved, 35 new); wiring about −28 (38 move out; the call, as rustfmt lays out its arguments, about +7;
`Trace::Heard(pace::Heard)` +1; the anchor at the first chunk +2); session 0; service report +35; recognizer +5
(`Stitcher::recent` and the later-sighting start); voxxa-eval 0 (`rank` made `pub` in place); everything else +1 (`mod pace;`).
Estimates; § 9 has the merge-order table.

### 3.7 Exit

1. Every test in § 3.5 red, then green; every mutation red or a listed survivor.
2. `replay_determinism`, `conductor_unchanged` and `eval_numbers_only` unchanged and green; `loc_budget.py` exit 0.
3. Booth lines 1 and 2 run once rc.11 is installed.
4. The first live Sunday on rc.11 has a report with the song rows filled. No latency number gates it (2026-12-06: tracked).

## 4. R11-2 · Slide identity and the two-word key

### 4.1 One normalised form

Both sides, every slide's text and every heard word, pass through one function, `identity::words`: `evidence::tokens`
(`aligner/evidence/mod.rs:61-69`), then two steps in plain Rust. The table writes each step as a regular expression, so the
founder can read his rule as he asked for it, and the same table sits in the function's doc comment. The code uses no regex
engine (§ 4.7).

| Step | As a regex | Replaced by | Example (made-up) | Code |
|---|---|---|---|---|
| 1 Apostrophes join | `['\u{2019}]` | nothing | "can't" → "cant" | `tokens` |
| 2 Every other mark splits; lower case | `[^\p{L}\p{N}]+` | one space | "Alpha-bravo," → "alpha bravo"; "3:16" → "3 16" | `tokens` |
| 3 Numbers one way | `\b\d+\b` | words for 0 to 99; larger numbers stay digits | "3 keys" → "three keys"; "21" → "twenty one" | a lookup table |
| 4 Filler out | a word whose doubled letters collapse (`(.)\1+` → `$1`) into the formatter's set: oh, yeah, yea, whoa, woah, hey, ah, la, na, m, hm | dropped | "ooh alpha" → "alpha" | a loop that skips a letter equal to the one before |

Step 4's pattern has a backreference (`\1`). Python's `re` takes it, and the formatter uses it (`freeshow_format_songs.py:48`).
Rust's `regex` crate rejects backreferences, and `fancy-regex` is not in the lock (`Cargo.lock`). So step 4 cannot be a Rust
regex at all, and the founder is told so (open point 10).

The filler set is the formatter's (`freeshow_format_songs.py:36`). The Rust test and the script's own self-test both pin it by
value, so a change to one fails a test until the other follows. The formatter drops filler-only lines; voxxa also drops filler
words inside a line, on both sides, so a sung "oh" before a line never counts as one of its first two words.

Not in rc.11: ordinals ("3rd" → "third"), which serve scripture references and go with the scripture ticket (§ 8); diacritic
folding (no direct Unicode-normalisation crate; Whisper's and FreeShow's text are both expected to be composed, not checked);
number words past 99; and "and" inside numbers. The tracker's own `tokens` stays as it is, so no committed action line moves
(§ 4.7, open point 11).

### 4.2 One identity per slide

- **Identity.** `SlideId { song, slide }`: the song's position in the set and the slide's index in it. Unique by
  construction. `Song` has no id, `Slide.id` is not unique, and one song can appear twice in a set (T-34 § 7, a reprise). A
  title or a content hash would collide on a reprise; the set position never does.
- **No conflict.** Two slides that open with the same words, or carry the same whole text, still have different positions, so
  their `SlideId`s differ. That is what "no conflict between 2 slides" asks for, and it holds by construction, with no hash
  (open point 10).
- **No separate hash.** A per-slide hash would be computed and never read: nothing caches by it (the key is read from the slide
  text at each lead), nothing logs it, and the rule compares one slide by `SlideId` (§ 4.4). It would also be a fourth copy of
  FNV-1a (`session/mod.rs:139-148`, `readiness/manifest.rs:57-62`, `cli/voxxa-eval/report.rs:161-165`). If the founder still wants a
  hash value per slide, it calls `readiness::manifest::fnv1a`, which is already `pub`, and nothing reads it.
- **Runtime only.** `SlideId` is not serialised: a new field on `Slide` or `Song` changes the set fingerprint and breaks replay of
  every committed log (§ 2). It is never logged, and neither is a key: a two-word key can be reversed with a dictionary.

### 4.3 The key

`Key` = a slide's first two normalised words. There is no index or map: the key path compares the heard pair with one slide, the
tracker's expected next (§ 4.4), and reads that slide's text at each lead, so an inline edit is seen at once, as the tracker sees
it today (`aligner/evidence/mod.rs:141-142`). A slide with fewer than two normalised words, an empty slide or a credit slide has no
key and is never a key-path target.

Set-wide counts, numbers only, go on the start line's `info`: slides, keyed slides, keys shared inside a song, keys shared across
the set. They tell the founder how often a shared opening leaves a move to the words path. Nobody has counted that on a real set,
and rules for moves other than the next slide wait for these counts (open point 3).

### 4.4 The rule (FA-102): the expected next only

On a key lead (§ 4.5), with the key path armed:

1. **The only target is the tracker's expected next**, `Tracker::next` (`aligner/evidence/mod.rs:213-224`). `next` is private to
   `evidence`; `identity.rs` is its child module and may call it. At a song's last slide `next` is `None`, so the key path never
   crosses songs: T-34's lead stays a target for the words path only, behind T-34's guard (the lead must score strictly above every
   slide of A on the newest words, T-34 spec § 4.3).
2. **Move to it only when all of these hold:** it opens with the key pair; the current slide does not open with the pair; the pair
   is not the current slide's last two words (a repeat or a tag: hold); and the target is not the tracker's `left` slide, the one
   an operator just left (`evidence/mod.rs:107-110`, `:143`).
3. **Otherwise nothing happens**, and the words path decides on the next transcript as today.

So one misheard pair can move only one slide forward, to the slide the tracker already weights 0.9. A slide behind the current
one, a mid-section slide, another song's lead and the `left` slide are never key targets.

**One decision per input.** The lead is its own input (`Input::Lead`) and returns at most one `Goto`. The 4-word transcript that
follows is a separate input and goes to the tracker; after a key move the 1,500 ms dwell holds the tracker, so the two paths never
make two moves on the same words. The key path carries no decision from one input to the next (there is no third-word wait), so
the two paths cannot disagree on one input: when the key path does not move, the words path alone decides.

Every move goes out as the same `Action::Goto` through `dispatch::drive`. STOP, Manual, the automatic holds, an uncertain position
and the slide bound refuse it there, as they refuse any move (`dispatch.rs:227`, `:238`, `:255`).

The first draft's wider rule (any single candidate in the span, several candidates by a third word) waits for booth line 4's
counts. If they show that non-next moves with shared openings are common, a later ticket adds them, behind T-34's guard.

### 4.5 The two-word path

The words path waits for 4 new words (stitcher and conductor). The key path acts on 2.

- **The key pair.** The first two normalised words heard after the arm point, found by word start among the stitcher's timed
  words (`Stitcher::recent`, § 3.3). The arm point is the stream time just after the current slide's last two words, found by the
  same search R11-1's stamps use. The pair is not the two newest words: `held` counts words since the last hand-off, not since the
  slide boundary (`transcription/recognizer.rs:111-121`), so with 3 held words "alpha bravo charlie" the newest pair is
  "bravo charlie", and with the current slide's last word followed by "alpha" it straddles the boundary.
- **Input.** On the first decoded hop where the pair is complete, `pace/` hands it on once as `Input::Lead`, whatever the held
  count and without consuming a held word. That includes a hop whose new words fill the stitcher's 4 and drain it: the lead goes
  first, then the 4-word transcript, which still follows as today. So every armed line gets its lead; none is lost to the drain.
  The lead passes the stale gate (§ 5.4).
- **Armed** after the current slide's last two words were heard (ADR-030's ARM rule), while lyrics show and once the 1,500 ms
  dwell has passed, and only when both of ADR-030's other arm conditions hold:
  - the slide has no repeated closing words. No key path on a slide whose final 3 words occur earlier in it more than an echo
    (4 words) away (ADR-030 Decision 2, failure mode 2, which fired 5 s early in the lab); such slides move on words;
  - ADR-022's margin gate holds at arm time: the current slide's evidence leads every other slide's by the margin, so a tracker
    on the wrong slide does not make a wrong move faster (ADR-030 Risks).
- **Disarmed** on any move or position change the key path did not make (`manual_step`, `jump_to_song`, T-05's re-anchor, a
  words-path move, a song start), on Off then Start, on STOP or Manual, once the lead is spent, and after the next 4-word
  transcript (the words path has then had its turn). The arm records the position and the last move's time, and any later move
  voids it.
- **Scope.** The current song only. Never another song, never while blank, never the first song of the service: song starts keep
  today's strict detection (ADR-022; T-34 Q3, Q9).
- **After a key move** the tracker is left as its own move to that slide leaves it, and the 40-word buffer clears, as on every move.
- **Code.** The handler is an `impl Conductor` block in `aligner/evidence/identity.rs`. A child module may read its parents'
  private fields, so the conductor row pays only `Input::Lead` and its arm in `apply` (+2). The arm's state lives on the `Tracker`
  (evidence row).
- **Switch.** `EvidenceConfig.key_path`, serde default `false`, `Default` `false`. It is absent from every committed log, so replay
  stays byte for byte. It sits in the evidence config that `SmartConfig` nests (`aligner/mod.rs:94`), so the conductor row pays
  nothing for it.
- **On only with shadow numbers** (open point 3). 01 keeps the 4-word floor until shadow data shows it is safe (`01-prd.md:157`);
  building it off by default keeps that condition.
- **Replay.** `voxxad` writes a `lead` line when the switch is on, and replay feeds it. The app writes no words, as today.

### 4.6 What the key path saves

| Case | Saving (inferred) |
|---|---|
| Armed; the pair opens the expected next | The move goes on the hop that completes the pair: about 0 to 0.5 s sooner than the words path on reading A (§ 7.2) |
| Anything else | 0: the words path decides as today. Nothing waits |

In rc.11 the switch is off, so the gain is 0 (§ 6.0). How many moves get a lead is unknown until T-13's `path` counts exist
(booth line 6).

### 4.7 Approaches

| Choice | Options | Recommended | Why |
|---|---|---|---|
| The regex | (a) the `regex` crate made direct; (b) plain Rust on top of `evidence::tokens` | (b) | Step 4 needs a backreference, which the `regex` crate rejects; `fancy-regex` would be a new crate. Steps 1 and 2 are exactly what `tokens` does today. The regex notation stays in § 4.1's table and the doc comment, so the founder still reads his rules as regex. No direct `regex` dependency |
| One tokenizer or two | Move the tracker to the new form, or keep `tokens` | Keep `tokens` in rc.11 | Moving it changes action lines: the six fixtures re-record and `conductor_unchanged` goes red (open point 11) |
| Song id | set position; title; per-song fingerprint | set position | The only one unique on a reprise |
| Hash | FNV-1a 64; none | none | Nothing would read it; `SlideId` cannot collide (§ 4.2, open point 10) |
| The rule | a key → candidates map with a third-word tie rule; the expected next only | next only | The third-word wait (0.5 to 1.8 s) cost about what the words path's next cadence costs, so it rarely beat a plain hold; a single-candidate move let two words jump to any slide in the song, a section start for example, where the tracker needs about 3 words and 0.35 evidence today, widening the misfire surface FA-102 guards; nobody has counted shared openings yet. Next only drops the map, the third word and about 45 evidence lines |
| Where the code lives | `aligner/evidence/identity.rs`; a new row | evidence | T-34's Q12 precedent; evidence has room (§ 9) |

**Files:** `aligner/evidence/identity.rs` (new), `aligner/evidence/mod.rs` (`key_path`, `pub mod identity`, the arm on the
`Tracker`), `aligner/mod.rs` (`Input::Lead`), `transcription/recognizer.rs` (the pair after the arm point), `pace/` (the lead's
call), `session/` (the `lead` line), `cli/voxxad/events.rs` (replay feeds it), `scripts/lab/freeshow_format_songs.py` (its
self-test pins the filler set); tests `tests/identity.rs` and `tests/conductor_key.rs` (new).

### 4.8 Edge cases

| Case | Behaviour |
|---|---|
| Two slides in one song open alike; the expected next is one of them | The expected next, if armed and the current slide does not share the opening |
| The same, the expected next not among them | No key move; the words path |
| The current slide and the next open alike | No key move; the words path |
| A repeat or a tag: the pair equals the current slide's last two words | Hold; the words path |
| A pair equal to the opening of a slide behind, a mid-section slide or the `left` slide | No key move |
| The current song's last slide; the next song's lead; a reprise | `next` is `None` at a last slide, so no key move and no crossing. T-34's lead is a words-path target only, behind T-34's guard. A reprise keeps distinct ids |
| A slide of filler only ("oh oh") | No key; tracker only |
| A one-word slide | No key |
| A credit or an empty slide | No key; never a key-path target. Credits stay tracker candidates, as today |
| "3" sung, "three" on the slide | One key (step 3) |
| A hyphenated word | Two words on both sides (step 2) |
| Accented letters, composed on one side, decomposed on the other | Different keys; not handled in rc.11; the words path still runs |
| An inline edit during a service | Seen at the next lead |
| The pair heard inside the current slide | Not armed until the slide's last two words; never armed on a slide whose closing words repeat earlier in it |
| An arm, then `manual_step`, `jump_to_song`, a re-anchor or Off then Start | Disarmed: no key move |
| The 3-word hand-off "alpha bravo charlie", where "bravo charlie" opens another slide | The pair is "alpha bravo", the first two words after the arm point |
| The pair lands in a hop that drains the stitcher's 4 | The lead still goes out, before the transcript |
| A misheard pair equal to the next slide's opening | The risk the shadow bar measures (open point 3) |
| STOP, Manual, a hold, an uncertain position | `drive` refuses |
| The switch off | Today's actions, byte for byte |

### 4.9 Seams and exit

| Seam | Test (red first) | The break it catches |
|---|---|---|
| `identity::words` (`tests/identity.rs`) | Each row of § 4.1, slide side and heard side, gives the same words; the filler set by value | the two sides normalised differently |
| `SlideId` | Two slides in one song with the same first two words: one key, distinct ids; a reprise: distinct ids | two slides that open alike collide |
| Conductor with `Input::Lead`, scripted clock (`tests/conductor_key.rs`) | The next slide opens with the pair, armed: one move to it. The current slide also opens with the pair: no move. The dwell holds; blank never moves; after a key move, the next line moves on words | the rule picks wrongly |
| same, across songs | A's closing pair repeated as a tag when B opens on it: no crossing. A's chorus and B's lead share a key at A's end: no crossing | the key path crosses songs past T-34's guard |
| same, repeats and other slides | A tag inside a song that equals another slide's key: no move on the pair. A pair equal to the current slide's last two words: no move. A single slide behind the current one opens with the pair: no move | a move on a repeat; a jump backward on two words |
| same, the pair | A 3-word hand-off whose words 2-3 open the next slide does not move; a hand-off that straddles the boundary uses the pair after the arm; the pair arriving inside a 4-word drain still gives a lead, before the transcript | the newest pair used; a lead lost to the drain |
| same, the arm | A slide with repeated closing words never arms mid-slide; an arm under a failed margin gate gives no move; an arm, then `manual_step` or `jump_to_song`, then a matching pair: no move; the `left` slide is never a key target; a credit or an empty slide is never a key target | the path fires mid-slide, on a wrong tracker, after an operator move, or on the left slide |
| same, one decision per input | A key move, then a transcript within the dwell that points elsewhere: no second move | two moves on one line's words |
| `dispatch::drive` (`tests/dispatch.rs`) | A key-path `Goto` under STOP is refused; the stub records nothing | the key path bypasses STOP |
| serde and replay | A config without `key_path` reads `false`; `replay_determinism`, `conductor_unchanged`, `conductor_scripted`, `conductor_evidence` unchanged | the switch's default is wrong |
| `EvidenceConfig` | `key_path` on changes a decision (the existing every-value test, `tests/conductor_evidence.rs:487-568`) | a dead switch |
| Cost | 10,000 leads: each under 1 ms on CI | the listening thread slowed |
| Privacy | Marker words: no key, pair or word in any app line | keys in a log |

Mutations: the next-only clause removed (any slide that opens with the pair), the current-slide check removed, the repeat check
removed, `left` allowed, the arm check removed, the repeated-closing-words check removed, the margin gate at arm removed, the
disarm on a position change removed, the pair taken as the two newest words.

Exit:

1. Every test red, then green; every mutation red or a listed survivor.
2. Off by default; replay and the golden tests unchanged.
3. The start line's counts present on the booth (booth line 4).
4. On by default only after open point 3's shadow bar (booth line 6).

## 5. R11-3 · The stale-transcript gate (Q3-4)

### 5.1 The bug

Confirmed by two checkers (F-0013 item 4): nothing checks how old a transcript is, so a slow decode can move a slide late. The
decode runs on the listening thread. A pass that took 7.9 s (rc.10's check page) or 5 s (V24's CPU worst p95) hands the conductor
words the singer sang seconds ago. The tracker's priors allow a move to any section start, so a late move can land behind the
singer.

### 5.2 Age

`age` = the post-decode stamp (`listen.rs:197`, the `t` of the action line) − the clock time of the decoded audio's end
(`Hypothesis.end`, mapped as in § 3.3), less the loop's baseline `caught_up`. That is the pass time plus the backlog the decode
gate allowed when the pass began. It stops before `apply`, so the score is not in it. The gate, `age_ms` and exit 3 all read this
one quantity. On a sample clock it is 0, so file-speed runs and replay never drop anything.

### 5.3 X = HOP + the loaded model's pass p95

**Age is backlog plus pass.** The decode gate lets a decode start while the loop is up to one HOP (1 s) past its baseline behind
the audio (`listen.rs:194`; the existing test asserts `d.1 <= hop`, `tests/voxxad_events.rs:1441`), and `Rolling` decodes only
on whole-second boundaries (`transcription/recognizer.rs:255-263`). When a pass is longer than the hop, the loop is behind after
every pass, and after a D-second pass the next decode starts about D − ceil(D − 1) s behind: 0.5 s after a 2.5 s pass, 0.95 s
after a 1.95 s pass. So on CPU Tiny the backlog at decode start spreads over 0 to 1 s, and age spreads from the pass to the pass
plus 1 s. When the pass is shorter than the hop (GPU), the loop catches up before the next boundary and age is about the pass.
Inferred from the code, not run.

**So X = HOP + the loaded model's pass p95, rounded up to 100 ms.** Then only a pass slower than the p95 can be dropped, whatever
the backlog: at most about 5 % of hypotheses by construction. Booth line 3 reports the share against a 5 % ceiling.

| Loaded model | Pass p95 used | X | Basis |
|---|---|---|---|
| CPU Tiny (today; T-14's fallback) | ~2,600 ms | 3,700 ms | V24, booth flags, 4 threads (whisper.cpp's default on this PC, which the app keeps, `transcription/mod.rs:69-71`): take p95s 2,453 and 2,613 ms, and one take at 5,082 ms (V24 `:71`). V22's 2,459 ms is the largest of 12 passes (at n 12 the nearest-rank p95 is the max) |
| GPU Base (T-14) | 314 ms | 1,400 ms | V24 worst take p95 (`:68`); 304 ms over 301 passes (`:126`) |
| GPU Small (if T-14 picks it, § 6.1) | 806 ms | 1,900 ms | V24 worst p95 over 301 passes (`:127`); take p95s 761-765 ms (`:70`) |

Each X is provisional until a booth `voxxad --realtime` run on that model measures age (booth line 3). Before T-14 lands the booth
runs CPU Tiny, so X is 3,700 ms; T-14 sets X from the model it loaded, never from the backend alone. CPU X still drops V24's
5,082 ms take p95 and rc.10's 7.9 s passes.

Why not 3,000 ms on the CPU, as first drafted: that figure took the p95 plus about 0.5 s of backlog, but the backlog reaches a
full hop. At the median pass (2,254 ms), about a quarter of ordinary CPU hypotheses would have been older than 3,000 ms and
dropped, more near the p95 (inferred), turning the booth's only working path into a standing hold.

The cost: a dropped hypothesis's words are gone for good (§ 5.5), and the right move waits for the next fresh hop, about a hop
plus a pass. That is the trade, for this pre-apply gate: a later right move instead of a late one that may be wrong. 02 ranks
safety first. A refusal at send (T-16, § 6.3) is a different case and needs a take-back. Open point 4.

### 5.4 The change

- In the per-hypothesis function in `pace/`, after `stitcher.next` on every decoded hop, whether or not it returned text, and before
  the heard event and `apply`: when `age > X`, write one `stale` trace with `age_ms` and `base_ms`, numbers only, clear `held`
  (`Stitcher::pause(false)`), and go on to the next hop. The words are never applied. Clearing `held` matters when `next` returned
  `None`: a stale hop's new words would otherwise wait in `held` and ride the next fresh transcript under its fresh age.
  `voxxad` writes no `hypothesis` line for them, so replay never sees them.
- The two-word lead (R11-2) passes the same gate.
- With T-16 (sends off the loop): a second check at send, with a take-back in the conductor (§ 6.3).
- **The take-back on any refusal that leaves voxxa following (Grok Build, G-0025; in R11-3, so it does not wait for T-16).**
  When `drive` refuses a conductor move and voxxa is still following, the move is taken back in the conductor as § 6.3
  describes: the position `Sent` holds is restored, the tracker is reset to that slide, and the refused target is not marked
  `left`. The refusals this covers: T-03's short automatic hold (the first missed FreeShow check), the watchdog's hold (today's
  behaviour has the same gap: a refused move leaves the conductor one slide ahead, the screen keeps the old slide for the whole
  target slide, and the next move skips it), an uncertain position, and from T-16 a stale send. STOP, Manual and a hand move
  need none: voxxa leaves following and the re-arm anchors. Test (`tests/pace.rs`): a Goto refused under the short hold, the
  hold lifts, the next fresh hypothesis on the same slide sends that slide (no skip); a Goto refused while stopped is not
  taken back.
- T-15's live pass time and US-23's amber line show the cause, so a run of drops reads as a slow PC, not a silent one.

**Files:** `pace/`, `listen.rs` (`Trace::Stale(pace::Stale)`), with T-16 `dispatch.rs` (the reason code); tests `tests/pace.rs`,
`tests/voxxad_events.rs`.

### 5.5 Edge cases

| Case | Behaviour |
|---|---|
| A long run of drops (a stalled GPU) | voxxa holds the slide on screen; no words reach the conductor. The silence blank still runs on the VAD's speech times (`aligner/mod.rs:378-381`), as today. T-15 shows amber |
| A send blocks the loop (before T-16) | The decode gate already skips hops while the loop is over a hop past its baseline (`listen.rs:194`), so a slow send costs decodes, not stale moves. The first decode after the loop catches up has at most a hop of backlog |
| A dropped hypothesis's words | Gone for good. `stitcher.next` has already added them to `heard` (`transcription/recognizer.rs:112-114`), so `overlap` strips them from the next window and the next fresh hypothesis does not carry them. The gate also clears `held`, so no stale word reaches the conductor later |
| A sample clock, replay | Never drops |
| `voxxad --realtime` | Drops as the app does; the wall-clock harness, and the run that measures age on the booth before X is fixed (booth line 3) |

### 5.6 Seams under test

| Seam | Test (red first) | The break it catches |
|---|---|---|
| `pace` function, wall-clock stub, recogniser stub | GPU Base X (1,400 ms): a 1,500 ms pass gives one `stale` line, no heard event, no action; a 300 ms pass that starts 0.9 s behind applies. CPU Tiny X (3,700 ms): a 2,254 ms pass that starts 0.9 s behind applies; a 3,000 ms pass that starts 0.8 s behind is dropped; a 5,082 ms pass is dropped | age measured without the backlog or past `apply`; X keyed to the backend; a dropped hypothesis reaching the conductor |
| same | A stale hop leaves 2 held words, then a fresh hop: neither stale word is applied | a stale word riding a fresh transcript |
| same | A constant 2 s baseline: a 300 ms pass is not dropped | the baseline counted as age |
| Sample clock | 50 hypotheses, none dropped | file-speed runs changed |
| The listening loop (`tests/voxxad_events.rs`, the slow-recogniser pattern at `:1422-1450`), wall clock | Stub passes of 2.3 s and of 2.6 s over the test's speech: no hypothesis dropped (age at most 1.0 s + the pass, under 3.7 s). Every 20th pass at 5 s: the drop share is at most 5 %. No move comes from a decode older than X | the gate dropping ordinary CPU hypotheses; the gate bypassed in the loop |
| T-16's sender (after T-16) | A move refused as stale at send is taken back, decided again and sent on the next fresh hypothesis; order kept (§ 6.3) | the conductor left ahead of the screen |

Mutations: `>` ↔ `>=`, X keyed to the backend instead of the model, the backlog term dropped (X = the p95), the gate moved after
`apply`, `held` not cleared on a drop, the baseline not subtracted.

### 5.7 Exit

1. Every test red, then green; every mutation red.
2. Replay unchanged.
3. Booth line 3: a GPU session and a CPU-fallback session report their stale counts and drop shares (ceiling 5 %), and no `heard`
   trace in either log has an `age_ms` over that model's X. `age_ms` is the quantity the gate compares (§ 5.2).

## 6. R11-4 · The M3 gains

### 6.0 Gain per line, and the order

Each gain is a marginal: what the ticket adds on top of the tickets before it, in delivery order, on reading A, from one model
(§ 7). Measured where a measurement exists, inferred and labelled where it does not. Lines are this spec's estimates.

| Ticket, in delivery order | Marginal gain per move | Basis | Lines (est.) | Gain per line |
|---|---|---|---|---|
| T-14 GPU recognition | ~2.4 s on every words move (~4.3 → ~1.9 s) | V24's inferred live lag table (`:118-127`): CPU Tiny ~4.3 s, Vulkan Base ~1.9 s. Its parts: the decode (measured, V22 and V24) and the hop wait (inferred) | ~60 | ~40 ms |
| T-34 one song (after T-14) | At a song boundary ~1.9-4.4 s: the 1 or 2 extra GPU cadences a boundary costs today (~1.5-2 s each, 02 stage 5a) plus the all-songs score (~0.35 s). Inside a song ~0.35 s (the all-songs score skipped) | inferred (70 ms per song, dev PC); T-34 spec § 5 puts the boundary at ~1.6-1.9 s with T-14 | ~66 net | ~30-65 ms at boundaries; ~5 ms inside |
| T-16 send off the loop (after T-14, T-34) | On the mean, only the one-jump trim at song changes: one request, ~50-70 ms (inferred from 02's 150-200 ms for 3). Inside a song 0: taking the send off the loop does not show the slide sooner. Its gain is in the tail: no decodes lost after a slow FreeShow (today up to ~4.5 s, ~11 s at a song change, § 7.1 row 14), which is what 06 frames it as (`06-implementation-plan.md:461-466`) | inferred; no FreeShow round trip measured | ~60 | ~1 ms on the mean, at song changes only |
| T-15 live pass time | 0 | display only | ~15 | 0 |
| R11-2 key path | 0 in rc.11: it ships off. Turned on: 0 to 0.5 s on next-slide moves that get a lead (§ 7.2: key ~1.9 s against words ~1.9-2.4 s on reading A) | inferred | ~85 | 0 in rc.11; up to ~6 ms when on |
| T-30 onset trigger | not in rc.11 (§ 6.4) | — | — | — |

Delivery order: **T-14 → T-34 → T-16 → T-15** (open point 9). T-14 comes first by gain per line, and every later figure assumes
its passes. T-34 comes next: its boundary gain is the next largest, and its spec allows T-14 ahead of it (T-34 spec § 6). T-16
follows for its tail, and T-15 shows the pass time last. The order asked for put T-30 first; T-30 leaves rc.11 (§ 6.4), and
ADR-030's lab shows it pays off only near 1 s passes (T-14) and needs a next slide at song ends (T-34).

Labels: in the plan, T-15 is "pass time visible while Songs runs", with no latency effect. The FreeShow sending fix is T-16, and
"one jump per song change" is T-34's Q10 trim, which T-16 carries.

### 6.1 T-14 · GPU recognition on the GTX 960

Reuse the 06 block (`06-implementation-plan.md:443-452`) and V24-01 … V24-05. No spec yet. What changes for 0.8 s and 1.0 s:

- Base on Vulkan is the decode step's whole target (p95 ≤ 300 ms). Medium crashed; Small ran 2.57 s per pass on sung audio in
  the lab before the decoder flags (ADR-030 Context), and 733 ms median, 806 ms worst p95 with them (V24 `:127`).
- **The model is a choice, unverified.** Every GPU figure in this spec assumes Base. V24 § 6 calls Small the more accurate model
  on degraded sung audio, and neither model has been checked on P1 or the booth feed (V24 `:133-134`). ADR-030 recorded Base
  following 5 of 11 changes on T1 against Small's 9 of 11, before the decoder flags. With Small the words path is about 2.5 s
  (V24, inferred), and its pass p95 (765-806 ms) plus today's all-songs score comes close to the hop. T-14's spec picks the model.
- The loaded model sets X (R11-3: HOP + its pass p95) and fills the report's `backend` slot (`report.rs:236`).
- **The AI panel's one rule.** It ships in the same rc. Base takes 1,335 of 2,048 MiB with FreeShow open (V24), so a local model
  left loaded at Start Listening would push Whisper off the GPU. The vision's VRAM check before the mic opens
  (`readiness/gui.rs:71`, `:128`) belongs to that spec; booth line 5 checks it here.
- The first GPU run took 23.6 s, over US-83's 20 s; the warm-up runs before Songs (V24-03).
- An out-of-memory crashed the process instead of returning an error (V24 Medium), and a failed load renames the model file aside
  (`transcription/mod.rs:187-199`). T-14's spec settles both before it promises US-21's fallback ladder.
- US-21's "Ready with a note" row needs readiness lines: 1,299 / 1,300 after T-04 (`loc_budget.py:226`). T-14's spec finds them or
  stops.
- The `gpu-vulkan` feature lives only as an uncommitted edit in `C:\dev\v24-gpu`, with a guard test that forbids any workflow
  naming it. T-14 ships it in `build.yml`, so that guard is replaced in the same PR.

Exit: the 06 block's "done when"; the report shows the backend and `age_ms` on the first live Sunday (reported, not gated).

### 6.2 T-34 · one song (approved spec, reused)

The spec stands as approved (FD-46 … FD-49). What changes:

- The lead stays out of R11-2's key path: it is a target for the words path only, behind T-34's guard (§ 4.4).
- Budget: after M1 the conductor is 1,196 / 1,200 (`loc_budget.py:213`), and R11-2 takes it to 1,198. The Q12 move into
  `evidence/songs.rs` is the only way in; the spec's fallback ("14 lines for about 20") is gone.
- Two stale lines in its text: 02 stage 9 already reads 500 ms, and T-30 is in M3 (FD-49), not M6. With T-30 out of rc.11
  (§ 6.4), the ADR-030 amendment (Q8) stays a doc change.
- Its booth line (boundary lag against inside-song lag) needs a live Sunday on rc.11, since shadow logs have no fate line; or it
  reads R11-1's shadow decision column. The song-change stop stamp is 3 to 4 requests late (§ 3.1), so the comparison says so.

Exit: its 13 tests and its mutation list; the report's song-change row beside the inside-song row.

### 6.3 T-16 · a slow FreeShow does not cost heard words; one jump per song change

Reuse the 06 block (`:461-466`) and US-26. No spec yet. Its gain on the mean is small (§ 6.0); its value is that a slow FreeShow
no longer costs decodes (§ 7.1 row 14). These are T-16 invariants, set here; T-16's spec keeps them and tests each one:

- **One ordered queue for every conductor action.** The send and the fate leave the listening thread. The per-hypothesis moves
  and the tick's Blank and Unblank (today dispatched from the tick branch, `listen.rs:121-126`) all enter one queue in `pace/`.
  One sender sends them in order, waits for each read-back and writes each fate line (US-26). Order must hold across kinds: a
  queued Goto that lands after a Blank unblanks the screen (`dispatch.rs:325-327`).
- **A queued move carries its session and set generation, and dies with them.** It is dropped, never sent, on Off
  (`stop_session` sets no flag on `Sent`, `commands/mod.rs:518-526`), on a set change (`load_setlist` has no running check,
  `:164-173`, and `install_app` clears `Sent`'s song and slide, `setsource/mod.rs:393-394`, so an old set's Goto would be selected
  by its old title, outside the loaded set: FA-102), on STOP, on Manual, and on any operator or hand move decided before its send
  (ADR-022 § 4: Pause, Off and any operator action cancel pending moves). M1's rule, "a move in flight may land, nothing after it
  goes" (the T-03 and T-06 close-outs), then holds for queued moves by rule, not only by tokio's FIFO lock order.
- **One way out.** The sender's only call is `commands::dispatch`, which goes through `dispatch::drive`. Nothing in `pace/` talks
  to a presenter.
- **The stale check at send, with a take-back** (the same take-back R11-3 already applies to every refusal that leaves voxxa
  following, § 5.4). A move older than X at send is refused with a new reason code (the next free one
  after M1's 4 and 5), and nothing is sent. A refusal alone would leave the conductor ahead of the screen: `follow` has already set
  `current_slide_in_song`, and the tracker its `at`, before the dispatch (`aligner/mod.rs:618-627`, `evidence/mod.rs:181-184`).
  The target then holds the stay prior, the conductor never sends it again, the screen keeps the previous slide for the whole of
  the target slide, and the next move skips past it. So the sender takes the move back in the conductor: it restores the position
  `Sent` holds, as T-06 round 5's `Conductor::blank_refused` does for a refused Blank, and resets the tracker to that slide without
  marking the refused target as `left` (`moved_by_other` would, `evidence/mod.rs:192-195`, and give it prior 0). The next fresh
  hypothesis decides again. The alternative is to keep only the pre-apply gate (§ 5.4) and no send-time check.
- **M1 rides the same path:** T-06's pre-read before each song change (≤ 750 ms, unmeasured) and T-03's 1 s probe on its own
  client. T-16's spec states how its queue meets M1's `sending()` guard in `position/` (about 239 / 900 after M1,
  `loc_budget.py:232`) and the in-flight-send bound T-03 left open (its open point 3).
- **One jump per song change, T-34 Q10's narrower trim.** Drop the second jump only after a select that already landed on the
  target: its read-back shows the target's show, layout and index (`shown`, `freeshow.rs:432`). For every other target keep both
  FA-102 checks: `goto_slide`'s refusal of a target past the show's own layout (`freeshow.rs:401-408`) and `jump`'s verify of
  show, layout and index (`:226-259`, ADR-032 Decision 7). `select_presentation`'s read-back checks only the show id (`:428-430`),
  so a direct select to any target would drop both. If T-16's spec still wants a direct select, it keeps a layout-length check
  (each set show's length cached at Songs armed, when ADR-038 already reads FreeShow) and verifies show, layout and index after the
  one jump, holding on a mismatch. Whether today's two jumps show slide 0 visibly is unverified.
- `freeshow.rs` is about 376 / 400 after M1 (`PER_DRIVER_LIMIT`, `loc_budget.py:16`), 4 lines under its 95 % mark (380). T-16's
  spec counts the trim first, or keeps today's chain.

Exit: the 06 seam (a presenter stub that sleeps 3 s; the next decode runs on time), and a test per invariant: a queued Goto and a
Blank stay in order; an operator Back while a move waits behind a 3 s stub send refuses the queued move; Off with a move queued
sends nothing; a set change with a move queued sends nothing; a move refused as stale at send is decided again and sent on the next
fresh hypothesis; a target past the show's layout is refused before any request; a landed index that differs sets the hold. Send
on song changes reported before and after, with the stop stamp's move (§ 3.1) stated.

### 6.4 T-30 · onset trigger: out of rc.11

T-30 leaves rc.11. It costs about 264 lines (onset ~250, wiring +4, `pace/` +10) for 0.29 s on a full-band feed (P1: the lab
detector found 2 of 11 slide starts), the lowest gain per line in § 6.0, and § 7.3 shows the words path is software's ceiling on
the booth's band feed.

Before any spec: run the onset lab detector on a recorded booth-feed sample, on the booth PC (booth line 8). A lab script needs no
budget row, and only numbers leave the PC. T-30 is specced only if that run beats P1. ADR-030 (Proposed), FD-49 and the 06 block
(`:522-532`) stand unchanged meanwhile, and R11-1 already defines the onset stamp (path 2, § 3.3), so T-30 will need no new
yardstick.

### 6.5 T-15 · live pass time

Reuse the 06 block (`:454-459`). No latency gain. One change: the live p95 uses the report's nearest-rank rule (§ 3.3). Still
open from the map: US-23's amber at a p95 over the 1 s hop, against the watchdog's 4,000 ms "slow" default
(`readiness/watchdog.rs:43-44`); T-15's spec picks one.

Exit: the 06 seam: through `get_status`, the live p95 equals the stop line's p95 over the same passes.

## 7. R11-5 · The latency budget, line by line

### 7.1 Per step

Reading A (§ 3.1), a move inside a song on the words path, unless a row says otherwise. "Today" is the booth on rc.10 / 618f9d9
(CPU Tiny). "After rc.11" assumes T-14 with Base (§ 6.1: the model is unverified) and the tickets above. "Bound" is each step's
p95 or worst case from its own limit: a hop, a measured p95, a timeout. The last column says which T-13 figure fills the cell,
and where T-13 cannot. The first draft's "for a 0.8 s mean" column mixed the paths (it kept the decode, which is off the onset
path's critical path, left out the onset detector, and counted the read-back twice); § 7.3 gives what 0.8 s needs path by path.

| # | Step | Mechanism | Today (CPU Tiny) | After rc.11, typical (GPU Base) | After rc.11, bound (p95 / worst) | Basis | T-13 figure |
|---|---|---|---|---|---|---|---|
| 0 | The first two words are sung | the singer | ~1.0 s sung (~2 words/s); ~0.7 s spoken | same | not voxxa's | inferred (02 stage 5a; vision § 5) | lag − two |
| 1 | Capture to the loop | cpal, resample, mpsc | ~10 ms | same | device latency, unmeasured | inferred | none: before the loop sees a sample (a low bias, booth line 2) |
| 2 | Voice latch | VAD, 250 ms (`vad/mod.rs:28`) | 0 mid-song; ≤ 250 ms after a gap | same | 250 ms | code | none |
| 3 | Words past the first two | tracker ~3 new-line words (§ 7.2 note) | ~0 extra at a 3 s cadence | words path ~0.5-1.0 s more singing; key path 0 | a misheard line waits for the next words: unbounded | inferred | with rows 3a and 4: lag − age − score − send − (lag − two); T-13 cannot split rows 3, 3a and 4 |
| 3a | The stitcher's hand-off | holds new words until 4, then hands all of them on (`transcription/recognizer.rs:111-120`) | ~0 extra at a 3 s cadence | binds: ~1.5-2 s of singing per hand-off (02 stage 5a); the key path's lead is exempt (§ 4.5) | a line's opening that lands in a draining hop waits a further cadence | code; inferred times | as row 3 |
| 4 | Wait for the next decode | `HOP` 1 s, skipped hops | 0-3 s, mean ~1.5 s | 0-1 s, mean ~0.5 s; ~0.25 s at HOP 500 | 1 s at HOP 1 s; one more hop when a word is cut at the window's edge | inferred; V24's follower times include it (§ 7.2) | as row 3 |
| 5 | Decode | whisper.cpp | median 2,254 ms, p95 2,459 ms | median 253-274 ms | worst p95 314 ms (Small 806 ms) | **measured** (V22, V24) | `age_ms`: pass plus backlog, not split |
| 6 | Stale gate | R11-3 | none | one comparison | drops past X (§ 5.3) | code | stale count and share |
| 7 | Score and decide | all-songs score, tracker | ~0.3-0.4 s for 5 songs | ≤ 10 ms in a T-34 span; key path < 1 ms | unmeasured on the booth | inferred (70 ms per song, dev PC) | `score_ms` |
| 8 | Dwell | 1,500 ms since the last move | binds on short lines only | kept (01 non-goal) | 1,500 ms | code | none |
| 9 | Dispatch checks | `drive` | < 1 ms | same | < 1 ms | estimate | inside send; T-13 cannot split rows 9 to 12 |
| 10 | T-06's pre-read (song change, blank) | one `get_output` | not in 618f9d9 | typical unmeasured | 750 ms timeout | M1 | inside send |
| 11 | Send and read-back | 3 requests inside a song (pre-read, select, verify); 5-6 at a song change | ~150-200 ms | ≤ 100 ms p95 target after the decision (ADR-022 § 1); one jump per song change | ~4.5 s inside a song, ~11 s at a song change (the 3 s send and 750 ms verify timeouts) | inferred; never measured | send |
| 12 | Read-back | the verify `get_output` | inside row 11 | inside row 11 | inside row 11 | — | inside send |
| 13 | FreeShow fade | 500 ms sine (FD-38) | 500 ms | 500 ms | 500 ms | set | none (open point 2) |
| 14 | A slow FreeShow holds the loop | `block_on` | up to ~4.5 s (~11 s at a song change); decodes skipped | 0 (T-16) | 0 after T-16 | inferred from the timeouts | `age_ms` after a slow send |

### 7.2 Totals per path (inferred until T-13)

The words path's basis is V24's follower in audio time (`:99-111`), which includes the hop and word waits (rows 0 to 4) but not
the pass: on Vulkan Base the fixture median was 1,600 ms and the worst fixture's p95 6,900 ms, over 21 truth slides. Those are a
median and a p95. The founder's mean sits above the median on a distribution with that tail; T-13 measures it.

| Path | In rc.11 | Reading A, typical | Reading A, p95 / worst | Reading B, typical | Reading B, worst | How |
|---|---|---|---|---|---|---|
| Today, CPU Tiny, words | yes | ~3.5-4.5 s (V24 inferred ~4.3 s) | rc.10's 7.9 s passes put moves 8 s or more late | ~2.5-3.5 s | — | 02 § Adding it up; V24 `:123` |
| Today, a song boundary, CPU Tiny | yes | ~6.5-10.5 s | later when it waits out the 5 s blank | ~5.5-9.5 s | — | T-34 spec § 5 |
| GPU Base, words path | yes | ~2.0 s median (1.6 s follower + 0.26 s pass + ~0.15 s send); the mean above it | p95 ~7.2 s (6.9 s + pass + send); worst unmeasured | ~1.0 s median | p95 ~6.2 s | V24 `:110`, `:126` |
| GPU Small, words path | if T-14 picks Small | ~2.5 s (V24, inferred) | unmeasured | ~1.5 s | — | V24 `:127` |
| GPU Base, key path | off by default (open point 3) | ~1.9 s | ~2.4 s, + a hop when a word is cut at the window's edge | ~0.9 s (hop 0.5 + decode 0.27 + send 0.15) | ~1.4 s at HOP 1 s (hop 1.0 + decode p95 0.31 + send 0.1-0.2), before a word cut at the window's edge or a send timeout | this spec's sum |
| the same at HOP 500 (US-25) | not in rc.11 | ~1.7 s | — | ~0.7 s | ~0.9 s | hop mean 0.25 s |
| Onset path (T-30), vocal feed | not in rc.11 (§ 6.4) | ~0.2-0.5 s to the change starting; the onset detector itself ≤ 50 ms (02 § Adding it up) | early fires: T1 had one at −0.26 s | the move lands before reading B's clock starts | — | ADR-030 lab **medians of \|delay\|** over slides after the first, not means: 0.18 s (T1, 7 of 11 changes fired by onset), 0.04 s (T2) |
| Onset path, band feed | not in rc.11 | falls back to words, as the words path | — | — | — | ADR-030 P1: 2 of 11 slide starts found |
| A spoken two-word cue, GPU key path (later) | not in rc.11 | ~1.4-1.6 s | — | ~0.7-0.9 s | — | 0.7 s spoken + the same stages, HOP 500 or 1 s |

Every GPU row assumes Base unless it says Small (§ 6.1).

Why the tracker needs about three new-line words: on a 4-word transcript whose newest two words open the next slide, that
slide's lead term is 0.5 (`aligner/evidence/mod.rs:80-92`). Its evidence is then 0.7 × 0.9 × 0.5 ≈ 0.32, under the 0.35
threshold; with three such words it is ≈ 0.47. Read from the code; not run.

### 7.3 What is still unverified, and what the goal needs

1. Every figure except the decode (booth-measured) and V24's follower times (audio time, public recordings) is inferred. No
   FreeShow round trip, booth score time or Whisper word-start error has been measured.
2. **The 1.0 s max is out of reach in rc.11, on both readings.** On reading A the words path's p95 is about 7 s. On reading B the
   words path's p95 is about 6 s, and even the key path, if turned on, has a worst case near 1.4 s at HOP 1 s before a word cut at
   the window's edge or a send timeout. The first draft set the key path's typical 0.9 s against the max, which compares a typical
   value with a max. No rc.11 configuration meets the max on either reading. rc.11 tracks it (2026-12-06) and reports the gap.
3. **What a 0.8 s mean needs, path by path.** The words path (GPU Base, about 2.0 s median, the mean above it): it cannot.
   The key path on reading B (about 0.9 s typical): close to 0.8 s only on the next-slide moves that get a lead, and it ships off.
   The onset path on reading A (T-30, later): if onset moves land at ~0.35 s and words moves average ~2.1 s, a 0.8 s mean needs
   about **74 %** of moves on the onset path (0.74 × 0.35 + 0.26 × 2.1 ≈ 0.80). The lab detector found 2 of 11 slide starts on a
   full band (P1), and even on a vocal mic T1 fired 7 of 11 changes by onset. Unless the booth's real feed does far better,
   reading A's mean stays near the words path. That is software's ceiling on this feed. A vocal-only feed (ADR-030 § 5) is the
   lever past it, and strategy S3 holds hardware for later.
4. **The model.** Every GPU figure assumes Base; Small is the more accurate model on degraded sung audio, and neither is checked
   on P1 or the booth feed (§ 6.1). With Small the words path is about 2.5 s and X moves to 1,900 ms (§ 5.3).
5. T-06's pre-read adds an unmeasured read to every song change.
6. Whether a song change today shows slide 0 visibly, or runs two fades.
7. The 4-core PC also runs FreeShow, T-03's probe and, after the AI panel, any helper. Contention is unmeasured.

### 7.4 What settles it, and the exit

R11-5 is the measurement ticket. Exit: after the first live Sunday on rc.11, and a rehearsal with taps (booth line 2), every
"Today" and "After rc.11" cell above that § 7.1's last column ties to a T-13 figure is replaced by a number from T-13's traces;
every other cell is marked "still unmeasured" with the reason. The report gives mean, p95 and worst by path, inside-song and
song-change apart. No number gates rc.11 (2026-12-06: tracked).

## 8. Slide kinds in rc.11 (no ticket)

The first draft's R11-6 ("every slide kind measured on one clock") had no source. `Slide.kind` is only `"credit"` or absent
(`aligner/mod.rs:21-26`, set by `importers/txt.rs:74`), nothing in `setsource/` reads a scripture or cue category, and only
conductor moves carry lag numbers. So in rc.11 a scripture or cue row could never fill, and a credit row would hold only `src` 1
moves. R11-6 is dropped, and so is the `kind` field: `path` already splits the report's rows. Its one real test, that a credit or
an empty slide is never a key-path target, is in R11-2 (§ 4.9).

| Kind | In rc.11 | Waits for |
|---|---|---|
| Song lyric | Moves on the words path; the key path behind its switch; measured on the founder's clock; one identity per slide | nothing |
| Credit, empty | Never a key-path target; credits stay tracker candidates, as today | nothing |
| Scripture, cue | No such kind exists in the code: not measured, keyed or moved | the ticket that creates the kind. Scripture needs a founder scope decision (01's "No Scripture mode"; the button is disabled). Cues follow the vision's Phase 0 (booth OCR probe), Phase 2 (setup), ADR-039 and Phase 4, which waits for the M3 bar and for the Q3-3 and Q3-4 fixes; R11-3 is one of Phase 4's preconditions |

So in rc.11 **"ALL slides" means all song slides**, and the founder is told so plainly (open point 7). Each later kind gets its
clock, its key and its report row in the ticket that creates it. One option for then: log the lag of operator moves on those
kinds, as the human baseline the automatic path has to beat.

## 9. Line budget

Measured at 618f9d9 with `python -I scripts/loc_budget.py` (tokei 15.0.0, exit 0). Caps at `scripts/loc_budget.py:213-237`, and
the per-driver cap `PER_DRIVER_LIMIT` at `:16`; caps only go down (`:6`). "After M1" is the M1 specs' close-out (Amendment 2,
2026-12-07) at the branch heads (t03 6b92a08, t06 e88549e, t04 5ec60cf, t05 073a551): the shared table
(`t05/ways-in-through-check:.10x/specs/2026-12-05-T-05-spec.md:836-852`) and the wiring recount (`:96-104`, `:806`), which
says every older wiring figure is superseded. The first draft read the older commits (375c11c, a89754a, cc27ceb, e474d43), whose
wiring figure (1,433) the close-out replaced. Every other figure is this spec's estimate, not laid out with rustfmt. Each lane
recounts its own lines, uses the room, then stops and reports. No cap is raised. T-30 has left rc.11 (§ 6.4), so its columns and
the onset row are gone.

| Row (cap, `loc_budget.py` line) | main | after M1 | R11-1 | R11-3 | R11-2 | T-14 | T-34 | T-16 | T-15 | End (est.) |
|---|---|---|---|---|---|---|---|---|---|---|
| wiring (1,438, `:219`) | 1,428 | 1,436 (1,437 with T04-R7); 1,437 / 1,438 at T-06's merge; 1,438 at T-04's with T04-R7 | ≈ −28 | +1 | +1 | +2 | 0 | −3 | +3 | ~1,412 (~1,413) |
| `pace/` (new; cap 270 proposed, ADR-028 amendment 8) | none | none | +73 | +13 | +6 | 0 | 0 | its spec (06: ~60) | 0 | ~92 before T-16 |
| session (570, `:227`) | 329 | 340 | 0 | 0 | +4 | 0 | 0 | 0 | 0 | ~344 |
| service report (720, `:225`) | 253 | 253 | +35 | 0 | 0 | +2 | 0 | 0 | 0 | ~290 |
| voxxa-eval (600, `:224`) | 599 | 599 | 0 (`rank` made `pub` in place) | 0 | 0 | 0 | 0 | 0 | 0 | 599 |
| recognizer (825, `:223`) | 657 | 657 | +5 | 0 | +5 | ≤ +60 | 0 | 0 | 0 | ~727 |
| conductor (1,200, `:213`) | 1,186 | 1,196 | 0 | 0 | +2 | 0 | −44 | 0 | 0 | ~1,154 |
| conductor evidence (500, `:214`) | 215 | 215 | 0 | 0 | +65 | 0 | +110 | 0 | 0 | ~390 |
| voxxad (600, `:222`) | 436 | 436 | 0 | 0 | +3 | 0 | 0 | 0 | 0 | 439 |
| everything else (904, `:218`) | 903 | 899 (904 / 904 after T-03, 901 after T-04) | +1 | 0 | 0 | 0 | 0 | 0 | 0 | 900 |
| position (900, `:232`) | 0 | ~239 (~244 with T05-R4) | 0 | 0 | 0 | 0 | 0 | its spec | 0 | ~239 |
| driver `freeshow.rs` (400, `PER_DRIVER_LIMIT` `:16`; 95 % at 380) | 324 | ~376 | 0 | 0 | 0 | 0 | 0 | ≤ +4 | 0 | ≤ 380 |
| readiness (1,300, `:226`) | 1,300 | 1,299 | 0 | 0 | 0 | T-14's spec | 0 | 0 | 0 | ≤ 1,300 |
| Run (350, `:236`) | 253 | 239 | 0 | 0 | 0 | 0 | 0 | 0 | +10 | ~249 |

- **Wiring: the merge order.** After M1 the row has 2 lines of room (1 with T04-R7), and 0 at T-04's merge with T04-R7. So
  R11-1 merges after all of M1 (T-05 last), and its move (about −28: 38 code lines out of `listen.rs:196-241`, the call and
  `Trace::Heard(pace::Heard)` and the first-chunk anchor back in) merges **before any other rc.11 wiring line**, so T-14's +2 or
  R11-3's +1 cannot land first. Merging after T-04 also keeps "everything else" under its cap: it reaches 904 / 904 after T-03
  and falls to 901 at T-04 and 899 at T-05, so R11-1's `mod pace;` (+1) lands at 900 / 904. Without the new row, wiring has 2 or
  1 lines for all of rc.11's speed work: R11-3's `Trace::Stale` and its check alone would not fit, and T-16 stops by its own rule
  (`06-implementation-plan.md:466`).
- **Wiring: its cap after the move (ADR-028 amendment 8 states it).** The precedents split. Amendment 1 § 2 (the `vad/` move,
  ADR-028 `:92`) and amendment 2 (hotkeys: presenters 2,000 → 1,942, `:168`) lowered the giving row's cap by the moved lines.
  Amendment 4 (session: voxxad 593 → 420 with its cap kept at 600, `:215`) and T-34's Q12 did not. Two options, the founder's
  call (open point 5):
  - (a) lower wiring to 1,438 less the lines R11-1 frees net of its own wiring adds, measured at merge (about 28, so about
    1,410). Wiring then keeps its 2 (1) lines, and T-14's +2, T-15's +3 and R11-3's and R11-2's +1 each go behind one call line in
    their own rows, or stop;
  - (b) keep 1,438, with the founder's explicit yes. The freed lines carry rc.11's specced wiring adds (+4 net; End ~1,412).
  **Recommendation: (b)**, because every later wiring add above is specced, small, and genuine wiring; (a) is the stricter
  precedent and costs each of those tickets a detour.
- **The new row.** ADR-028 amendment 8 (T-04 takes 7 for its `gate/` row and merges first; R11-1 merges after M1, so the numbers
  never swap). Row `pace (src-tauri/src/pace/)`: the per-hypothesis path from a decoded hop to the move: the stamps and the clock
  mapping, the stale gate, the lead's call, and later T-16's ordered sender. Sized on what rc.11 has specced: R11-1 73 + R11-3 13
  + R11-2 6 ≈ 92, so **cap 270** under FA-54's × 3 (ADR-028 amendment 1), review trigger at 92. T-16 has no spec yet; 06's ~60
  fits under 270, and T-16's spec re-estimates. Since caps only go down, a larger cap now would be a one-way grant for unspecced
  work. `loc_budget.py` gains the row and subtracts it from "everything else", with a comment citing the amendment. It lands with
  R11-1's code (open point 5).
- **Evidence.** About 390 / 500 after R11-2 and T-34 (`:214`), under its 95 % mark (475). Next-only takes about 45 lines off the
  first draft's 110. The vision's cue check (about 60, Phase 4) would take it to about 450; not rc.11's.
- **Conductor.** 1,196 / 1,200 after M1 (`:213`); R11-2 pays +2 (`Input::Lead` and its arm in `apply`), so 1,198. The switch lives
  in `EvidenceConfig` and the arm's state on the `Tracker`, both in evidence. T-34's Q12 move then frees about 70.
- **voxxa-eval** stays at 599 / 600 (`:224`): any line there stops the lane. `score.rs` counts there, so the report reuses
  `Metrics` unchanged and makes `rank` `pub` in place. The report work goes in `report.rs` (253 / 720, `:225`).
- **Position.** About 239 / 900 after M1 (`:232`). T-16's queue meets `position/`'s `sending()` guard (T-06), so T-16's spec
  counts this row too.

## 10. Booth lines (Phase B, for the founder)

Nothing on the booth during a service (Sundays 06:00-13:00 America/Chicago). No build while voxxa or FreeShow serves. Install
only after the founder closes voxxa. Only numbers leave the PC.

1. **The yardstick (R11-1).** With rc.11 installed, FreeShow open and a known set: Songs on; sing, or play a public test
   recording into the board, through 10 slide changes and one song change. Every conductor move has a `heard` trace with
   `w1_ms`, `w2_ms`, `age_ms`, `score_ms`, `base_ms`, `path` and `src`; the `dispatch` lines are as before; the lane scan finds
   no word. `voxxa-eval --service-report` prints mean, p95 and worst by path, inside-song and song-change apart.
2. **Against truth (R11-1).** Repeat line 1 with an observer tapping each line start. Report, by path, the signed mean and the
   p95 of (app lag − tapped lag), and the `src` 1 share, numbers only. No tap calibration is subtracted unless the truth file
   carries one. This says how good Whisper's word starts, and the capture's latency before the loop, are as a stamp.
3. **Stale (R11-3).** First, a `voxxad --realtime` run on the CPU fallback measures age before X is fixed (§ 5.3). Then one
   session on the GPU build and one on the CPU fallback (V24-01's missing `vulkan-1.dll`): report each stale count and drop
   share against a 5 % ceiling (over it, open point 4 is revisited), and that no `heard` trace has an `age_ms` over that model's X.
4. **Counts (R11-2).** Arm Songs on the next Sunday's set and read the start line: keyed slides, keys shared in a song, keys
   shared across the set.
5. **GPU (T-14).** V24-01 … V24-05. Then use the AI panel's helper in Set-up and press Start Listening at once: voxxa refuses or
   warns while a model holds GPU memory, and Whisper loads the chosen model on the GPU.
6. **Shadow (R11-2).** On shadow Sundays run `voxxad --shadow` with `key_path` on. Each would-be key move is the one whose
   `heard` trace has `path` 1, so it is attributable without a fate line. Score those moves on tapped truth and report wrong
   slides. Open point 3's bar.
7. **Where it lands (R11-5).** The first live Sunday on rc.11: the report's dispatch block by path, inside-song and song-change
   apart. The founder reads it against 0.8 s and 1.0 s. It fills § 7's "After rc.11" cells that T-13 can fill.
8. **The onset lab on the booth feed (T-30's gate, § 6.4).** On the booth PC, outside a service, run the onset lab detector on a
   recorded booth-feed sample. Report slide starts found, numbers only; the recording stays on the PC. T-30 is specced only if
   this beats P1 (2 of 11).

## 11. Doc Pack drift this spec carries

Each item is edited in the PR that lands the part it belongs to.

- US-20 measures from "the audio of the window that decided" (`01-prd.md:298-304`); the founder's clock is first two words to
  showing (R11-1's PR).
- 02's rank 2 (median ≤ 1.0 s, p90 ≤ 1.5 s, `02-trd.md:62`) and the M3 exit (median ≤ 2.0 s, p90 ≤ 2.5 s,
  `06-implementation-plan.md:104`) predate 2026-12-06: a 0.8 s mean target, a 1.0 s max tracked, mean, p95 and worst reported.
- 02's stage 9 counts to the slide command; the founder's clock stops at showing (open point 2).
- 06 puts M3 in rc.12 (`:87`, `:104`); the founder put the speed work in rc.11.
- 06's wiring path still ends at 1,422 (`:62-63`); the M1 specs' close-out ends at 1,436 (1,437 with T04-R7).
- The T-34 spec says 02's stage 9 reads 100 ms (it reads 500 ms) and lists T-30 under M6. T-30 now leaves rc.11 (§ 6.4), which
  06's M3 block and FD-49's placement need to say.
- 02 stage 5a and § Adding it up give the GPU words path from the 4-word hold; V24's follower times (median 1,600 ms, worst-fixture
  p95 6,900 ms, audio time) now stand in for that figure (§ 7.2).
- M3 waits on T-02 (`06-implementation-plan.md:79-81`), and no T-01 or T-02 record exists on any branch (open point 6).

## 12. Open points

Founder decisions first. Each has a recommendation.

1. **Founder: where the clock starts for a spoken phrase.** For a spoken phrase such as a two-word sermon cue, does the clock
   start when the speaker begins the first word, or when the second word has been heard? The 15:21 wording says "after hearing
   first 2 words"; 2026-12-07 says "first two words, always", from the moment they begin. **Recommendation:** derive both on
   every move (R11-1's stamps do), so neither reading loses data. For sung lines keep the decided start, the first word begun.
   For spoken phrases (cues, and scripture when it comes) start when the second word has been heard. No system can recognise a
   spoken phrase before it is said, and from the first word a two-word cue cannot average under about 1.4 to 1.6 s on this PC
   (§ 7.2), so its goal would be out of reach by design. Neither reading meets the 1.0 s max in rc.11 (§ 7.3): the case for
   reading B on spoken phrases rests on what a phrase allows, not on the max.
2. **Founder: where the clock stops.** FreeShow's read-back sees the change start; its 500 ms fade (FD-38) runs after.
   **Recommendation:** stop at the read-back, and print "+500 ms if the fade counts" as a second column. The fade is a fixed style
   choice, the same on every move, and the read-back is the last point voxxa can observe.
3. **Founder: the two-word key path.** The 15:21 words ask for a decision on two words for every slide; 01 keeps the 4-word floor
   until shadow data shows it is safe (`01-prd.md:157`). **Recommendation:** build it in rc.11 off by default (`key_path`), next
   slide only (§ 4.4), and turn it on only after 4 shadow Sundays scored on tapped truth show 0 key-path moves to a wrong slide,
   the bar the vision uses for cues. The bar is measurable: each would-be key move carries `path` 1 on its `heard` trace, shadow
   logs included (§ 3.3, booth line 6). That keeps both the founder's words and 01's condition. Moves to slides other than the
   next wait for booth line 4's counts of shared openings.
4. **Founder: X for the stale gate.** **Recommendation:** X = HOP + the loaded model's booth pass p95 (§ 5.3): about 3,700 ms on
   CPU Tiny, 1,400 ms on GPU Base, 1,900 ms on GPU Small, each fixed after a booth `voxxad --realtime` run measures age (booth
   line 3) and revisited after the first T-13 numbers. **Expected drop rate:** only a pass slower than the p95 can be dropped,
   so at most about 5 % of CPU hypotheses on an ordinary day; the booth line reports the share against a 5 % ceiling. The first
   draft's 3,000 ms would have dropped about a quarter of ordinary CPU hypotheses (inferred). It trades a late move for a hold,
   so it is the founder's call (FA-102).
5. **Founder: one new line-budget row, and wiring's cap after the move.** **Recommendation:** approve `pace/` through ADR-028
   amendment 8 (after T-04's 7): estimate 92, cap 270 (FA-54's × 3), with the per-hypothesis block moved out of `listen.rs` in
   R11-1, merged after M1 and before any other rc.11 wiring line (§ 9). Amendment 8 also states wiring's cap after the move:
   (a) 1,438 less the lines R11-1 frees, about 1,410, or (b) 1,438 kept, with the founder's explicit yes. Recommendation (b):
   rc.11's specced wiring adds (+4 net) then fit; under (a), T-14, T-15, R11-2 and R11-3 each put their wiring behind one call
   line or stop. After M1 the wiring row has 2 lines of room (1 with T04-R7). If the row is declined: the stale gate and the stamps
   go in the recognizer row (657 / 825), and T-16 proposes its own row when it comes.
6. **Founder: the rc.11 cut line.** rc.11 now holds M1, this work and the AI panel. **Recommendation:** in before the tag: R11-1,
   R11-3 and T-14. Should be in: R11-2 (switch off), T-34 and T-16. May follow in a later rc: T-15. Out of rc.11: T-30, until the
   onset lab beats P1 on a booth-feed sample (§ 6.4, booth line 8). The first draft's R11-6 is dropped (§ 8). rc.11 ships on M1's
   safety gates, not on a latency number (2026-12-06: tracked), and M3's median and p90 bar becomes a tracked line. On M0: no T-01
   or T-02 record exists in git. R11-1 and R11-3 need neither, so they can be built now and merge after M1 (§ 9); T-02's verdict
   may still reorder the M3 tickets, as 06 says.
7. **Founder: "ALL slides" in rc.11.** **Recommendation:** say plainly that in rc.11 "ALL slides" means all song slides. No
   scripture or cue kind exists in the code (§ 8); each gets its clock, its key and its moves in the ticket that creates it.
   Scripture needs a scope decision (01's non-goal); cues follow the vision's phases, after R11-3.
8. **Founder: HOP 500 (US-25, now M6).** After T-14 the decode wait (mean about 0.5 s) and the stitcher's 4-word hand-off
   (§ 7.1 row 3a) are the largest steps left on the words path; the hop wait is the largest on the key path. **Recommendation:**
   decide after the first live T-13 numbers. If the wait shows as the largest part, move US-25 in after T-14; it needs a pass p95
   at or under 0.4 s, and V24 measured 314 ms at worst on Base (806 ms on Small).
9. **Team lead: M3 order and labels.** Order by marginal gain per line, in delivery order, and by dependency:
   T-14 → T-34 → T-16 → T-15 (§ 6.0); T-30 out of rc.11. The request named T-15 "the FreeShow sending fix" and T-16 "one jump per
   song change"; in the plan T-15 is the live pass time, and both sending items are T-16.
10. **Founder and team lead: identity, hash and regex.** `SlideId` (the song's set position, the slide's index) is the per-slide
    identity. It cannot collide by construction, so two slides that open alike, or carry the same text, never conflict: that meets
    "no conflict between 2 slides". **Recommendation:** no separate hash, since nothing would read it (§ 4.2). If the founder still
    wants a hash value per slide, `readiness::manifest::fnv1a` (already `pub`) gives one, and nothing reads it. The cleaned form is
    written as regular expressions in § 4.1 and in the code's doc comment, and built in plain Rust on `evidence::tokens`. Tell the
    founder plainly: the doubled-letter filler rule needs a backreference, which Rust's `regex` crate cannot express, so no regex
    crate is added. Ordinals wait for the scripture ticket.
11. **Team lead: the tracker's tie rule.** A tie between two other slides goes to the nearest one after the current slide,
    wrapping (`aligner/evidence/mod.rs:165-171`): a pick, not a hold. R11-2's next-only rule never picks between other slides; it
    moves to the expected next or leaves the move to the words path. Changing the tracker moves
    action lines and re-records the six fixtures. **Recommendation:** leave it in rc.11; open a ticket once T-13 shows how often
    ties decide.
12. **Team lead: T-16 and `freeshow.rs`.** About 376 / 400 after M1 (`PER_DRIVER_LIMIT`, `loc_budget.py:16`), with the 95 % mark
    at 380. T-34 Q10's narrower trim (skip the second jump only after a select that landed on the target) costs few lines. A
    direct select to any target would need a layout-length check and a full verify (§ 6.3); T-16's spec counts those lines first or
    keeps the narrower trim.
13. **Review round 1 (2026-12-07): findings applied in another form, one line each.**
    - The song-change stop stamp: no offset on the fate line, because the `dispatch` line stays as it is (§ 3.3); song changes get
      their own report row, with the bias stated (§ 3.1).
    - The loop's baseline goes on every `heard` and `stale` trace as `base_ms`, not on the stop line: the stop line would cost
      wiring lines the row does not have.
    - "Move only when the words path agrees" for a single non-next candidate has nothing to apply to: next-only never moves on one.
