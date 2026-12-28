# Runbook: voxxa is holding on its own (the watchdog)

**For** the volunteer at the slides PC. Two minutes.

## What you see

The light is **amber** and the big words are one of the four in the table. The slide on the screen stays where it is; voxxa sends
nothing to the slides app. The stage strip shows "voxxa is waiting", and the badge in Advanced mode starts with "Holding".

## What you do

1. Move the slides by hand (**Next** and **Back one**, with the pedal or the Stream Deck).
2. Find the words in the table and do the one thing beside them. They go away by themselves, 10 seconds after all is well again.

| voxxa says | Why | You |
|---|---|---|
| "I can't hear" | no sound came in for 2 seconds | check the cable and the sound desk |
| "I can't make out the words" | someone sings, but voxxa got no words out of it for 20 seconds | ask the desk for more of the singers |
| "Just music" | 30 seconds of sound with no words in it | nothing, if the band plays and nobody sings |
| "I'm behind" | the PC needs more than 4 seconds for one listen | close other programs, but not the slides app |

"I'm behind" also shows while somebody is connected to this PC with Windows Remote Desktop. End that connection.

If the words come back again and again, press **STOP** (F20) and change the slides by hand. voxxa goes on listening and logging. See
[STOP was pressed](panic-pressed.md). After the service, tell the tech lead the time and the words you saw.

## For the tech lead

The watchdog looks twice a second while Songs is on. Each hold and each clear is one `watchdog` line of numbers in the
session log, by code: 1 no sound, 2 no words from singing, 3 slow, 4 sound without words, 5 a remote desktop session.

The limits: gap 2,000 ms, stall 20,000 ms, slow 4,000 ms (95 of 100 passes over 30 s), sound without words 30 s at 10 dB
over the floor, clear 10 s. To change one, write it in `watchdog.json` in voxxa's data folder.

Code 3 on every Sunday means that the PC is too slow for the model: choose Tiny, or see [the hardware page](../hardware.md).
Codes 1 and 5 are not voxxa: the cable, the input chosen by name, and the rule on remote desktops in
[the Sunday window](sunday-window.md).
