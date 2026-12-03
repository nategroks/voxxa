# Service-day checklist (live readiness, 30 minutes before the service)

Date: __________  Operator: ______________  Plan: `services\__________.service.json`

Minder: ____  Tapper: ____  Manual song: ____  
The minder is today's name on the rota; the tapper is the consented volunteer who taps the recording afterwards (one Sunday in four, else blank); the manual song is the plan position of the song run by hand this month, a number, not a title.

## The check (2 minutes)
- [ ] Open voxxa and choose **Songs**. The check page opens first: six lines and one top line
- [ ] Read the colour. **Green** "Good to go" or **amber** "Good to go, with a note": press **Start Songs**.
      **Red** "Not ready yet": the red line says the one thing to do; do it, then press **Check again**.
      Only a red Slides-app line keeps Start Songs off
- [ ] When the HOLD line asks, press **HOLD** once on the pedal or Stream Deck (F15), then once more: the line
      turns green ("HOLD works."). If it does not, use the on-screen button today and tell the tech lead
- [ ] Top line: ______  Lines not green (name and the words): ____________________________________
- [ ] Songs the page says it will only suggest on (not rehearsed): ___ of ___; you move those
- [ ] Tech lead only, from the command line within 30 minutes of the service: `voxxad --check-ready --setlist
      services\<date>-<slot>.setlist.json --manifest manifests\<date>-<slot>.json`; every item prints a code,
      a number and a colour; the canary runs on the public recording and reports its pass time

## Licences
- [ ] Every song has a licence row; no red line from `songcheck`
- [ ] For each Creative Commons song, the credit line shows in the app (footer or a last `Credit:` slide):
      ______________ [ ]  ______________ [ ]  ______________ [ ]
- [ ] If the service is streamed or recorded: no CC BY-ND song is in the plan; SA and NC songs are as agreed

## Audio (30 seconds, at the soundcheck)
- [ ] Level: run the level command from `church-setup-checklist.md` § 8 with `-t 10` while one singer sings;
      peaks between about -20 and -6 dBFS: ____
- [ ] Hum: mute the feed at the desk and run it again; the quiet level (`RMS level dB`) is at least 30 dB below
      the peaks [est.]: ____
- [ ] The voice is on the channel found at setup; the device is picked **by name** in voxxa's settings, never
      "Default" (the check's Sound line is red on "Default")
- [ ] Feed: vocal-only or a full mix ____ (both work; the mix is the degraded mode: words alone move the slide)

## The booth
- [ ] The live slides app is in front on the output; voxxa's own window is **not** on the projected or streamed screen
- [ ] The app is not run as administrator; with FreeShow live, Presenter is closed
- [ ] No remote desktop into this PC from Saturday 18:00 to Sunday 14:00 (`docs/runbooks/sunday-window.md`)

## Mode for today
- [ ] Shadow (voxxa listens and logs, moves nothing; the `--shadow` command line, tech lead only) **or** Songs
      (voxxa moves song slides). Use Songs only after two shadow Sundays met the bar in prompt 07
- [ ] Shadow service to be scored: the desk-feed recording is started before the first song (prompt 07, "How a
      shadow service is scored"), and signed consent covering service audio (the consent form's "Services" and
      "Audio recordings kept until" boxes) is in `consent\` for everyone who sings or speaks. No consent: do not record; the service is "not scored"
- [ ] Cue words and scripture stay at "voxxa suggests"

## During the service
- **HOLD** (F15) is the safe button: voxxa keeps the slide and sends nothing until you press it again.
  "Holding slide n of m": move the slides yourself meanwhile.
- "I'm running slow. Holding slide n of m until I catch up.": voxxa's own hold; `docs/runbooks/watchdog-tripped.md`.
- **STOP FOLLOWING** (F20) is for the rest of the service: "Stopped. You're driving…"; `docs/runbooks/panic-pressed.md`.
- "Not sure where we are" or "I've lost the place": press Next if the screen is behind, Back if it is ahead.
- Do not choose Off mid-song unless something is wrong; HOLD is the safe button.

## After the service (tech lead, 5 minutes)
- [ ] `voxxa-eval --service-report sessions\session-<date>-<time>.jsonl --out reports` (add `--truth
      recordings\<date>-<slot>\truth.jsonl` when the service was tapped): `reports\service-<date>-<slot>.json`
      and one row in `reports\trend.csv`, numbers only
- [ ] When FreeShow was live, also run `voxxa-eval --truth-from-screen sessions\session-<date>-<time>.jsonl` on
      its own (today's `setlist.json` beside the log): the scores against what the screen showed
- [ ] Any red line, hold or STOP FOLLOWING during the service: an incident note from `incident.template.md`
      (the row number from `sunday-window.md`, song positions, slide numbers, seconds; no words)
- [ ] Songs the report lists for demotion: ______ (prompt 07 applies them next week)
