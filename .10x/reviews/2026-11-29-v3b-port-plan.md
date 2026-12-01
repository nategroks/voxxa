# V3b port plan (for V11): the onset trigger as `aligner/onset/`, and what V3b built for it to read

Written by the V3b build lane (code tasks), 2026-11-29. Numbers, names and file:line only; no word, slide text or title
from any take. Marks: (measured) = counted or run in this lane; (cited) = read in a named file; (inferred) = reasoned
from those; [est.] = an estimate.

## 1. What exists on `v3b/build` for V11 to read

| What | Where | What V11 does with it |
|---|---|---|
| `InputChain::degraded() -> bool`, the reasons as a bit set (`why`: 1 floor over the limit, 2 hum share over the limit, 4 band energy before an onset candidate) | `src-tauri/src/input/mod.rs` | the onset module disarms while it is true (ADR-030 amendment 1 § 3): words alone move the slide |
| `InputChain::note_band_before_onset()` | same | the detector calls it when it sees an onset candidate with no breath gap before it (§ 3); the flag then holds until the next level line, at most 1 s |
| `Trace::Level(Level)` (`kind: level`), once per second of audio; `Event::Trace` | `src-tauri/src/listen.rs` | V11 adds `Trace::Follow` beside it (one variant per kind; ADR-003 amendment 1) |
| `Biquad` (RBJ section, `Biquad::new(highpass, hz, q)`, `run`) | `src-tauri/src/input/mod.rs` | the detector's 300–4,000 Hz band-pass is two of these (a 300 Hz high-pass, a 4,000 Hz low-pass), exactly as the energy gate in `vad/mod.rs` builds it: 0 new lines for the filter |
| The reference detector and decision rules in Python, with 13 cases | `scripts/lab/onset_gate_cases.py` (`detect`, `decide`; 220 lines after the review, which made an onset restart dead reckoning, ADR-030 failure mode 3; `--self-test` in CI) | the oracle V11's Rust tests are written against |
| The energy gate OR'd with Silero | `src-tauri/src/vad/mod.rs` (`set_band_gate`, `band_open`) | nothing: the onset detector does its own 10 ms band frames; the gate only decides what Whisper is fed |

`listen::run` takes `input: Option<InputConfig>` (default `None` at both callers). V11 reads the chain's flag in the loop and passes
`chain.degraded()` to the follower as a `bool` with each tick; the loop already owns the chain, so this is one value, not a new channel.

## 2. Where the onset code goes (the `onset` row, not the follower row)

`src-tauri/src/aligner/onset/` (cap 750 = 250 × 3, ADR-028 amendment 1 § 4; the conductor row's `loc_budget.py` expression already
excludes this path). `pub mod onset;` is one line in `aligner/mod.rs` (the conductor row's 1 reserved line). Behind
`FollowerConfig.onset: Option<OnsetConfig>` with `#[serde(default)]` = `None` (default off, replay byte-identical; the same shape as
`ListenConfig.input`'s default). Files:

| File | Holds | Rust lines [est.] |
|---|---|---|
| `detector.rs` | 10 ms frames of the 300–4,000 Hz band; the floor (median of the first 100 real frames, then down at once and up at most 2 dB/s); the onset rule (above floor + 10 dB for 60 ms after ≥ 200 ms below floor + 5 dB); the `break` event | 80 |
| `rules.rs` | arm on the last 2 words; no arm when the slide's final 3 words occur earlier in it more than 4 words away; one step forward only, never across songs; the two clocks; dead-reckoning only while something sounds; the leading-blank mode (cued and ≥ 2 s quiet) | 90 |
| `mod.rs` | `OnsetConfig`, the `follow` trace payload fields it owns (`why=onset`, `arm`, `brk`), glue to the follower | 60 |
| **total** | | **230 [est.]** |

The 230 is (inferred): the Python reference's `detect` is about 30 code lines and `decide` about 29 (measured, a count of each function's non-blank lines); the V3d port plan measured
a Python-to-Rust factor of 2.37 on ten functions (cited, `reviews/2026-11-27-v3d-port-plan.md` § 1), which gives about 150 for those two plus
about 80 for config, the event types and the trace fields. It sits inside the 250 estimate; the review trigger fires only if the row passes 250.

## 3. The `break(gap_ms)` event (ADR-030 amendment, drafted here, accepted in V11)

The detector exposes one event to the follower, a number: `break(gap_ms)`. It is emitted when a stretch of at least 200 ms below
floor + 5 dB ends (the first frame at or above floor + 5 dB), with `gap_ms` the length of that stretch, rounded to 10 ms. An onset is the
later event (60 ms above floor + 10 dB after such a stretch). The follower's break gate (ADR-031 amendment 4: a jump needs a break
before its new words) reads `gap_ms` and the time it was emitted; it never reads audio. Both are numbers, so the `follow` trace line
carries them as `brk` (ADR-003 amendment 1's field list for `follow` already names `brk`). An onset candidate (6 frames above floor + 10 dB)
that arrives with fewer than 20 quiet frames before it is the third degraded reason: the detector calls `note_band_before_onset()`
and does not fire. **Open point for V11 to measure (inferred risk):** a solo singer's short consonant dips (under 200 ms) would also
raise this reason, so on the solo takes the share of time the level line flags `degraded` must be reported (task 4's cell); if it is
more than a few percent the reason is tightened (for example, band energy at or above floor + 10 dB throughout the 200 ms), not
silenced.

The floor warm-up is 1 s of real audio (100 frames; ADR-030 § 1 as amended in round 2; the lab's 100 frames, R14); digital silence
at the start is not counted (`onset_floor_starts_from_real_audio`).

## 4. The cases become Rust tests with the same names

`scripts/lab/onset_gate_cases.py` writes 13 cases; V11's `src-tauri/tests/onset_cases.rs` (uncounted) builds the same signals in memory (no
committed audio; the media guard stays green) and checks the same expectations:

| Detector (5) | Decision (8) |
|---|---|
| `onset_after_breath` (1 onset within 30 ms) | `fire_on_onset_after_arm` |
| `no_onset_without_breath` | `onset_arms_only_on_last_two_words` |
| `hum_alone_never_onsets` (60, 180, 300, 420 Hz at -60 dBFS in all) | `no_onset_on_slide_with_repeated_closing_words` |
| `onset_floor_starts_from_real_audio` | `onset_move_keeps_word_search_width` |
| `floor_rises_at_most_2_db_per_s` | `no_dr_through_quiet`, `first_slide_onset_needs_cue_and_quiet`, `no_onset_moves_on_words`, `at_most_3_steps_never_left` |

Two more tests belong to the onset module: `onset_disarmed_while_degraded` (the pin of the flag's contract exists in
`src-tauri/tests/input_chain.rs`; V11 adds the module's side: with `degraded()` true the module returns no fire for an armed slide) and a test
that `OnsetConfig` = `None` replays every committed log byte for byte.

## 5. Every fire passes the existing gates and the existing dispatch path

An onset fire is a conductor `Goto` and goes through `dispatch::drive`, which already holds: HOLD and STOP FOLLOWING
(`dispatch.rs:161`, the `following()` arm), an uncertain position (`dispatch.rs:172`), and operator actions win (`operator` passes both
guards). ADR-022 § 4's fire-time re-check (Pause, Off, the 5 s operator hold, the watchdog, the gate) is therefore V11's wiring of the
follower's own gate, not new dispatch code; an onset fire adds no key press path (Right only, at most 3 steps, never Left is the lab helper's rule, § 8 of ADR-030,
and `at_most_3_steps_never_left` pins the model). The trigger never moves a slide while `degraded` is set.

## 6. Size and the budget rows V11 will touch

| Row | Now (measured, V3b) | V11's share | Note |
|---|---|---|---|
| onset (`aligner/onset/`) | 0 / 750 | about 230 [est.] | estimate 250: passing it fires the review trigger |
| conductor (`aligner/`, without evidence and onset) | 1,169 / 1,200 (31 left) | `pub mod onset;` 1 + follower routing ≤ 20 | as ADR-028 amendment 1 § 5 |
| wiring | 1,348 / 1,438 (90 left; V3b took 14 of its 15 with its review) | ≤ 20 (Tier A/B dispatch and the follower hand-off) | the chain flag read costs one value, inside it |
| input chain | 161 / 600 (estimate 200) | 0 | V11 adds nothing to `input/` |

## 7. What V11 must not do

- Make the windows follow vocal activity (v1: the hop and the stitcher stay untouched; replay determinism, 47 § 3.5).
- Turn the onset on by default; it needs V3b's gates in the lab (founder-run), the early-fire budget on the tune corpus and ADR-030 § 4.
- Read a heard word or a title in any trace field (numbers only).
