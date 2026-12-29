# Runbook: the Sunday window

**For** the volunteer at the slides PC and the tech lead. What voxxa does on a service day and what you do
when a line turns amber or red. Numbers and slide positions only: never a song's words.

## The window

- No remote desktop into the booth PC from the evening before until after the last service. A remote session takes the
  console: voxxa holds the slide, and the check's tech-lead line turns red, until the session is gone. voxxa notices only Windows Remote Desktop, not other tools.
- Windows Update: active hours cover every service; automatic restart is off. The check says when
  Windows waits for a restart (a line for the tech lead): do it after the service, not before.
- Open voxxa before the service. It never opens the microphone by itself: a person
  chooses **Songs**, and the check runs first, within 30 minutes of the service.
- While it runs, usually for less than 20 seconds, the check page says "I'm checking everything." Then it shows
  one line per item, the ones to fix first, and one top line: "Everything's ready.", "Read these lines first. Then
  you're ready.", "Fix the first line if you can. You can still start." or "Not ready yet." A red Slides app line
  or a red Songs line keeps **Let voxxa change slides** off, and so does a check that fails. Everything else may
  start.
- One press of **Let voxxa change slides** is enough. When the check is more than a minute old, voxxa checks again
  first and then starts by itself. When it finds something new it does not start: read the line and press again.
- While Songs is on, press **STOP** (F20 or the button) for anything unplanned: a reading, a video, a song that
  is not on the list. Change the slides by hand. Press **Let voxxa change slides** when the next listed song begins.
  With any app but FreeShow, first go back to the slide that was up before, the same way you left it: voxxa counts Next and
  Back one, not your clicks. With ProPresenter 7.9 or later, open the song that begins and click its first slide instead.

## What voxxa does on its own, and what you do

| # | What went wrong | voxxa shows | voxxa does | You |
|---|---|---|---|---|
| 1 | The audio input moved, or it is "Default" and Windows chooses it | Sound red: "No sound is reaching me…"; with "Default", amber: "I may be using the wrong microphone…" | red: holds; amber: goes on | Advanced mode → Settings → Audio Device: pick the desk feed by name; press Check again |
| 2 | Hum on the line | Sound amber: "I hear a steady hum or music…" | words only, no early moves | mute the feed at the desk, check the floor; the isolator cable if it stays |
| 3 | The feed is too quiet | Sound amber: "The sound is very quiet…" | may hold after 30 s of sound with no words | raise the desk output or the PC input level |
| 4 | FreeShow closed or its port shut | on the check, Slides app red: "I can't find FreeShow, your slides app…"; in a song, a message: "FreeShow seems to have closed, so I've stopped." | moves nothing | open FreeShow and today's project; on the check press Check again, in a song press Let voxxa change slides |
| 5 | FreeShow's password changed | "FreeShow won't take my password, so I've stopped." | moves nothing | type the new one in Advanced mode → Settings → API password; press Connect |
| 6 | voxxa does not know a song well yet | Songs I know amber: "I don't know … well yet, so I may miss a slide…", with their titles | follows it like the others; may miss a slide | watch that song; press Next, then Let voxxa change slides, when a slide is missed |
| 7 | Presenter still open with FreeShow live | nothing: the check is green | goes on; FreeShow needs no window in front | close Presenter, so that nobody clicks in the wrong app |
| 8 | Somebody connected to this PC with Windows Remote Desktop | "I'm behind"; on the check, a red tech-lead line | holds; goes on 10 s after they are gone | nobody connects remotely; end the connection |
| 9 | The PC is too slow | "I'm behind" | holds; clears itself after 10 s healthy | change slides by hand meanwhile; if it keeps coming back, press STOP |
| 10 | No words come out of the singing | "I can't make out the words" | holds; clears itself 10 s after it hears words again | ask the desk for more of the singers; if it stays, press STOP and change the slides by hand |
| 11 | Recording and log clocks differ | nothing | nothing | the tech lead scores against the read-back |
| 12 | voxxa lost the place | "Please take over": "I've lost my place, so I've stopped…" | holds | press Next or Back one to put it right |
| 13 | voxxa and a person both pressed | "Please take over": "This slide may be wrong, so I've stopped…" | holds | answer the card "Is this line on the screen right now?"; use only the pedal or Stream Deck |
| 14 | Someone moved the slide in the app itself | with FreeShow, "You're in charge"; with another app nothing, voxxa cannot see it | FreeShow: moves nothing. Another app: counts on from its own last slide | FreeShow: right slide up, then Let voxxa change slides. Another app: press STOP, go back to the slide that was up before, then Let voxxa change slides |
| 15 | Power cut or a Windows restart | the Stream Deck button is dark | nothing | start voxxa, run the check, or run the service by hand |
| 16 | Both apps open, the graphics memory full | on the check, a red tech-lead line (VRAM) | nothing by itself; slow decoding is row 9 | close the app that is not live |
| 17 | Another program took the audio device | Sound red | holds | close that program; press Check again |
| 18 | The graphics card had too much to do and stopped | "I'm changing slides" in amber: "My graphics card stopped, so I'm going on without it…" | goes on; tries the card again by itself | nothing; if the slides come too late for you, press STOP and change them yourself |

Rows 8, 9 and 10 are the watchdog: see [voxxa is holding on its own](watchdog-tripped.md). STOP: see
[STOP was pressed](panic-pressed.md).

## After the service

The tech lead runs `voxxa-eval --service-report` on the session log (the service-day checklist's last step).
Any red line during the service gets an incident note (`kit/templates/incident.template.md`): the row number
above, the song position, the slide numbers, the seconds. No words.
