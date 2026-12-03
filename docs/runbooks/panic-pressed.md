# Runbook: STOP FOLLOWING was pressed

**For** the minder at the slides PC. One minute now, five after the service.

## What you see

The status line is **red**: "Stopped. You're driving for the rest of the service. I'll keep listening and
logging." The stage strip shows "You're driving". The slide on screen stays where it is.

## What voxxa did

F20, the on-screen STOP FOLLOWING button or the `/panic` route turned following off for the rest of this
session. Nothing is sent to the slides app from now on. Listening, aligning and the session log go on, so
the service is still scored afterwards. HOLD (F15) does not bring following back, on purpose.

## What you do

1. Drive the slides by hand for the rest of the service: the pedal's Next and Back, the Stream Deck, or the
   slides app itself. Nothing you press reaches voxxa's log as a move it made.
2. Leave voxxa on. Turning it Off mid-service loses the rest of the log.
3. After the service, choose **Off**, then **Songs**. The check page opens: voxxa follows again only when
   the check has run again and is not red ("Good to go" or "Good to go, with a note").
4. Write the incident note (`kit/templates/incident.template.md`): what the screen showed, what it should
   have shown, when, and what you pressed. Song positions, slide numbers and seconds only. Give it to the
   tech lead with the session log's name.

## For the tech lead

The session log has an `operator` line with `kind_code` 3 at the press and `watchdog` lines before it if
the watchdog had held. `voxxa-eval --service-report` counts the panic in the trend row (`n_panic`); any
panic is an incident write-up under the readiness review's gate rules, and the song it happened in is a
demotion candidate.
