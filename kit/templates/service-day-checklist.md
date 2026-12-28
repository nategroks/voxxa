# Service-day checklist (live readiness, 30 minutes before the service)

Date: __________  Operator: ______________  Plan: `services\__________.service.json`

Minder: ____  Tapper: ____  Manual song: ____  
The minder is today's name on the rota; the tapper is the consented volunteer who taps the recording afterwards (one Sunday in four, else blank); the manual song is the plan position of the song run by hand this month, a number, not a title.

## The check (2 minutes)
- [ ] Open voxxa and choose **Songs**. The check page opens first: one top line and six lines, the ones to fix first
- [ ] Read the top line. **Green** "Everything's ready.": go on. **Amber** "Read these lines first. Then you're
      ready.": read the amber lines, then go on.
      **Red** "Fix the first line if you can. You can still start.": do what the first line says if there is time.
      **Red** "Not ready yet.": the first lines say what to do; do it, then press **Check again**.
      A red Slides app line or a red Songs line keeps the start off
- [ ] When the "Pedal or key" line asks, press **STOP** once on the pedal or Stream Deck (F20): the line turns
      green ("It works."). If it does not, use the STOP button in voxxa's window today and tell the tech lead.
      If you have none, press **No, or not sure**; voxxa remembers it on this PC
- [ ] Top line: ______  Lines not green (name and the words): ____________________________________
- [ ] New songs, by the "Songs I know" line: ___ of ___ (their titles stand under it). voxxa follows those too and
      may miss a slide: then press Next, then **Let voxxa change slides**. In an app that only gets key presses use
      the pedal for Next, not voxxa's window
- [ ] Press **Let voxxa change slides**, once. If the check is more than a minute old, voxxa checks again first and
      then starts by itself. If the page stays, it found something new: read it, and press again
- [ ] Tech lead only, and only with a `voxxad` built from the source, within 30 minutes of the service: `voxxad
      --check-ready --setlist services\<date>-<slot>.setlist.json`; every item prints a code, a number and a
      colour (`voxxad --check-ready --help` lists the rest)

## Licences
- [ ] Every song has a licence row, and none is red by the rules in `licence-kinds.csv` (checked by hand)
- [ ] For each Creative Commons song, the credit line shows in the app (footer or a last `Credit:` slide):
      ______________ [ ]  ______________ [ ]  ______________ [ ]
- [ ] If the service is streamed or recorded: no CC BY-ND song is in the plan; SA and NC songs are as agreed

## Audio (30 seconds, at the soundcheck)
- [ ] Level: run the level command from `church-setup-checklist.md` § 8 with `-t 10` while one singer sings;
      peaks between about -20 and -6 dBFS: ____
- [ ] Hum: mute the feed at the desk and run it again; the quiet level (`RMS level dB`) is at least 30 dB below
      the peaks [est.]: ____
- [ ] The voice is on the channel found at setup; the device is picked **by name** in voxxa's settings, never
      "Default" (the check's Sound line is amber on "Default": Windows may choose another microphone)
- [ ] Feed: vocal-only or a full mix ____ (both work; the mix is the degraded mode: words alone move the slide)

## The booth
- [ ] The live slides app is in front on the output; voxxa's own window is **not** on the projected or streamed screen
- [ ] The app is not run as administrator; with FreeShow live, Presenter is closed
- [ ] No remote desktop into this PC from the evening before until after the last service (`docs/runbooks/sunday-window.md`)

## Mode for today
- [ ] Shadow (voxxa listens and logs, moves nothing; the `--shadow` command line, tech lead only) **or** Songs
      (voxxa moves song slides). Use Songs only after two shadow Sundays met the bar in prompt 07
- [ ] Shadow service to be scored: the desk-feed recording is started before the first song (prompt 07, "How a
      shadow service is scored"), and signed consent covering service audio (the consent form's "Services" and
      "Audio recordings kept until" boxes) is in `consent\` for everyone who sings or speaks. No consent: do not record; the service is "not scored"
- [ ] Cue words and scripture stay at "voxxa suggests"

## During the service
- **STOP** (F20) is the safe button, for anything nobody planned: "You're in charge". voxxa moves no slide until you press
  **Let voxxa change slides**; `docs/runbooks/panic-pressed.md`.
- **Next** (F13) and **Back one** (F14) move the slide by hand, and then you're in charge; press **Let voxxa change slides**
  when the right slide is up.
- "I can't hear", "I can't make out the words", "I'm behind" or "Just music": voxxa's own hold. Change the slides yourself
  until it goes on; `docs/runbooks/watchdog-tripped.md`.
- "Please take over": press Next if the screen is behind, Back one if it is ahead.
- Do not choose Off in the middle of a song unless something is wrong. Press STOP.

## After the service (tech lead, 5 minutes)
- [ ] `voxxa-eval --service-report sessions\session-<date>-<time>.jsonl --out reports` (add `--truth
      recordings\<date>-<slot>\truth.jsonl` when the service was tapped): `reports\service-<date>-<slot>.json`
      and one row in `reports\trend.csv`, numbers only. No download holds `voxxa-eval` yet: skip this without one
      built from the source
- [ ] Any red line, any hold, any STOP because of a wrong slide: an incident note from `incident.template.md`
      (the row number from `sunday-window.md`, song positions, slide numbers, seconds; no words)
- [ ] Songs the report lists for demotion: ______ (for the voxxa team; nothing applies it yet)
