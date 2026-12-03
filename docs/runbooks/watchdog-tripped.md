# Runbook: voxxa is holding on its own (the watchdog)

**For** the minder at the slides PC. Two minutes.

## What you see

The status line is **amber**: "I'm running slow. Holding slide n of m until I catch up." The stage strip
shows "voxxa holding". The slide on screen stays where it is; nothing is sent to the slides app.

## What voxxa did

A watchdog checks voxxa every half second while Songs is on. It holds the slide when one of these is true,
and writes the numbers to the session log:

| Code | Why | Clears |
|---|---|---|
| 1 | no audio reached voxxa for 2 s | by itself, 10 s after the audio is back |
| 2 | singing heard but nothing decoded for 8 s | when you press HOLD again (Resume) |
| 3 | decoding slower than 1.5 s per pass over the last 30 s | by itself, 10 s after it is fast again |
| 4 | sound on the line for 30 s with no words in it | when you press HOLD again (Resume) |
| 5 | a remote desktop session took the console | when you press HOLD again, after it is gone |

Listening, aligning and the log go on the whole time. A hold is the answer to every doubt: voxxa never
guesses a move while holding.

## What you do

1. Move the slides by hand (the pedal, the Stream Deck or the slides app's own Next) while the line is amber.
2. When the singers are between songs, press **HOLD** (F15 or the on-screen button): the line becomes
   "Holding slide n of m. Press HOLD again when you want me to move." Press **HOLD** again: voxxa follows
   again from the slide on screen. If the cause is still there, the amber line comes back within a second.
3. If the amber line comes back within a minute, press **STOP FOLLOWING** (F20) and drive the rest of the
   service by hand. voxxa keeps listening and logging. See `panic-pressed.md`.
4. After the service, tell the tech lead the time and the code. The session log has the numbers.

## For the tech lead

The thresholds are config with these defaults: gap 2000 ms, stall 8000 ms, slow 1500 ms p95 over 30 s, sound
without words 30 s at 10 dB over the floor, clear 10 s. A hold that trips every Sunday on code 3 means the PC
decodes too slowly: run the check's canary (`voxxad --check-ready`) and compare its pass time with the
manifest's. Codes 1 and 5 are the booth, not voxxa: the cable, the device by name, the remote-desktop rule
in `sunday-window.md`.
