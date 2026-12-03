# Runbook: the Sunday window

**For** the minder at the slides PC and the tech lead. What voxxa does on a service day and what you do
when a line turns amber or red. Numbers and slide positions only: never a song's words.

## The window (booth policy, decided 2026-11-27)

- No remote desktop into the booth PC from Saturday 18:00 to Sunday 14:00. A remote session takes the
  console: voxxa holds the slide, and the check's tech-lead line turns red, until the session is gone.
- Windows Update: active hours cover every service; automatic restart is off. The check shows a pending
  reboot the day before (a note for the tech lead).
- voxxa may start with Windows on a service day. It never opens the microphone by itself: a person
  chooses **Songs**, and the check runs first, within 30 minutes of the service.
- The check page shows one line per item and one top line: "Good to go", "Good to go, with a note", "Not
  ready yet". A note may start. Only a red Slides-app line keeps **Start Songs** off.
- While Songs is on, press **HOLD** (F15 or the on-screen button) for anything unplanned. HOLD is the safe
  button; **STOP FOLLOWING** (F20) is for the rest of the service.

## What voxxa does on its own, and what you do

| # | What went wrong | voxxa shows | voxxa does | You |
|---|---|---|---|---|
| 1 | The audio input moved or "Default" is the wrong device | Sound red: "I can't hear the mic…" | holds | Settings → Audio Device: pick the desk feed by name; press Check again |
| 2 | Hum on the line | Sound amber: "There's a hum on the line…" | words only, no early moves | mute the feed at the desk, check the floor; the isolator cable if it stays |
| 3 | The feed is too quiet | Sound amber: "The mic is quiet…" | may hold after 30 s of sound with no words | raise the desk output or the PC input level |
| 4 | FreeShow closed or its port shut | Slides app red: "FreeShow isn't answering…" | holds | open FreeShow, load today's project, press Check again |
| 5 | FreeShow's password changed | Slides app red | holds | enter the password in Advanced → FreeShow |
| 6 | A song was not rehearsed | Songs amber: "… aren't rehearsed…" | suggests on it, moves nothing | you move that song |
| 7 | Presenter still open with FreeShow live | Slides app amber: "Presenter is open…" | goes on | keep the live app in front all service |
| 8 | A remote session took the console | the holding line; on the check, a red tech-lead line | holds until it is gone and you press HOLD twice | nobody connects remotely; disconnect it |
| 9 | Slow decoding (GPU driver, CPU fallback) | "I'm running slow. Holding slide n of m until I catch up." | holds; clears itself after 10 s healthy | move slides by hand meanwhile; if it keeps coming back, STOP FOLLOWING |
| 10 | The recogniser stalls | the same holding line | holds until you press HOLD again (Resume) | press HOLD twice; if it stays, STOP FOLLOWING and drive |
| 11 | Recording and log clocks differ | nothing | nothing | the tech lead scores against the read-back |
| 12 | voxxa lost the place | "I've lost the place. Holding slide n of m…" | holds | press Next or Back to put it right |
| 13 | voxxa and a person both pressed | "Not sure where we are. Holding…" | holds | answer the Resume card; use only the pedal or Stream Deck |
| 14 | Someone pressed Next in the app itself | a wrong suggestion, never a wrong screen | goes on | answer the Resume card so voxxa knows where the screen is |
| 15 | Power cut or a Windows restart | the Stream Deck button is dark | nothing | start voxxa, run the check, or run the service by hand |
| 16 | Both apps open, the graphics memory full | on the check, a red tech-lead line (VRAM) | nothing by itself; slow decoding is row 9 | close the app that is not live |
| 17 | Another program took the audio device | Sound red | holds | close that program; press Check again |

Rows 9 and 10 are the watchdog: see `watchdog-tripped.md`. STOP FOLLOWING: see `panic-pressed.md`.

## After the service

The tech lead runs `voxxa-eval --service-report` on the session log (the service-day checklist's last step).
Any red line during the service gets an incident note (`kit/templates/incident.template.md`): the row number
above, the song position, the slide numbers, the seconds. No words.
