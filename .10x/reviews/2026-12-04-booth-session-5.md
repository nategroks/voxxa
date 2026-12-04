# Booth session 5, 2026-12-04 (FA-127: the first green live follow)

Facts relayed by the orchestrator from the booth PC. Numbers and `file:line` only; no lyric, heard word, title or
church path. Songs are "P1", the pilot church is "the pilot church", the PC is "the booth PC". The step built from
this record is V21 (`specs/2026-12-04-prompts-v21.md`, ADR-034 amendment 2); the tickets are
`reviews/2026-12-04-v21-tickets.md`.

## 1. The run

First live follow on the booth, 19:41-19:49 (480 s). Tiny model, Scarlett Solo input set from FreeShow, one
formatted song (W7's ≤ 3-line slides, re-sliced from FreeShow by V17a). Result once it was running:

| Metric | Value |
|---|---|
| Duration | 480 s |
| Speech events | 245 |
| Watchdog holds | 0 (once the thresholds were raised) |
| Slide moves in FreeShow | 26 |
| Wrong moves | 0 |

## 2. The four invisible fixes it took to get there

Each failed silently: the operator saw nothing that said why.

1. **Keystroke mode while FreeShow was configured.** The presentation-app selector was on the keystroke driver
   while FreeShow was the connected, answering app, so nothing reached FreeShow and nothing said so. A failed
   reconnect falls back to the keystroke default (`src/simple/logic.js` chosenOk path).
2. **The set was Planning Center text until "Refresh from FreeShow".** The loaded order was the Planning Center
   import, not the FreeShow slides, until the health page's Refresh link re-sliced it (V17A-03).
3. **Windows 11 Voice Clarity on the Scarlett fed silence to shared-mode capture.** The stream opened at 48 kHz x2,
   the meter never moved, the VAD never fired, no error, in every version ever installed on this PC. Turning Voice
   Clarity off on the voxxa input fixed it (FA-125).
4. **The watchdog held the follower for the rest of the song and the Run card showed nothing.** The watchdog
   (ADR-034 § 3, `src-tauri/src/readiness/watchdog.rs`) held and dispatch refused every move (`dispatch.rs` HELD_MSG)
   while nothing on the Run card named the hold: `slow` tripped at p95 9,185 ms (default was 1,500), `decoder_stall`
   at 15,374 ms (default was 8,000), `slow` self-cleared but `decoder_stall` had no self-clear, so every goto from
   slide 7 to 14 was refused to the end of the song. The session log's "action goto" line is written before
   dispatch (`commands/mod.rs`), so the log showed decisions, not sends. The booth override
   `%APPDATA%\voxxa\watchdog.json` = {slow_p95_ms 30000, stall_ms 30000, clear_ms 5000} unblocked the run (FA-126).

## 3. Measured pass times on this 4-core PC (tiny model)

| | ms |
|---|---|
| Median | 2,300 |
| Spikes | 4,100 / 9,200 / 18,100 |

Causes of the spikes: FreeShow rendering, Windows Defender, other load. These numbers set V21's new defaults
(`slow_p95_ms` 4,000 = 4 x the loop's 1,000 ms HOP; `stall_ms` 20,000).

## 4. What V21 changes (ADR-034 amendment 2)

- Every watchdog reason self-clears after `clear_ms` healthy (`decoder_stall` and `sound_no_words` included).
- Defaults fit this PC; the booth override stays until the founder removes it.
- `get_status.hold_reason` names the hold; the Run card and the Simple sentence say it; the stage strip shows "holding"
  without the reason (the V21 review, ticket V21-08).
- Each move's fate is a `dispatch` trace line in the session log (numbers only; none for a `Noop`, the V21 review).
- The health page shows the last session's pass p95, red past `slow_p95_ms`; the GUI stop line gains `passes` as `voxxad`
  writes it (the V21 review).
- The stage and Simple status say "Hearing nothing yet" in `blank_hold` when no voice has been heard this session; the
  dead-silent feed of cause 3 stays `listening` and does not reach it (ticket V21-04).
- A keystroke driver active while FreeShow is configured is refused at Songs with a What-to-do.
