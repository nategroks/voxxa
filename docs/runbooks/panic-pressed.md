# Runbook: STOP was pressed

**For** the volunteer at the slides PC. One minute.

## What you see

The light is **red**: "You're in charge", and under it "Want me back? Get the right slide up, then press “Let voxxa change
slides”." The stage strip shows "You're in charge" too, and the badge in Advanced mode says "Manual: you're driving". What is on
the screen stays.

## What voxxa did

STOP (the button, or the F20 key) ends the following at once. voxxa goes on listening and writing its log, but it moves no
slide by itself. A blank screen stays blank until you move.

## What you do

1. Change the slides yourself: **Next** (F13), **Back one** (F14), or the slides app itself.
2. Put the right slide on the screen. With any app but FreeShow, use voxxa's **Next** and **Back one** for that: voxxa cannot
   see a slide that you click in the app.
3. When the next listed song begins, press **Let voxxa change slides**. voxxa follows again. If it presses keys for your app,
   click back into the app now.
4. Do you want no more help today? Do not choose **Off**, and stay in charge: then voxxa's log of the service is whole.

Was a wrong slide the reason? Write the incident note after the service (`kit/templates/incident.template.md`): what the screen
showed, what it should have shown, when, and what you pressed. Song positions, slide numbers and seconds only, never words.

## For the tech lead

The session log has an `operator` line with `kind_code` 3 at the press, after `watchdog` lines if the watchdog had held.
`voxxa-eval --service-report` counts the presses in the trend row (`n_panic`). STOP before a reading or a video is normal use;
STOP because of a wrong slide is an incident, and that song is one to rehearse again.
