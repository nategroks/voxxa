# 06 — Live readiness: the Sunday checks before voxxa follows the service

| | |
|---|---|
| Run with | skill `voxxa-church-setup` |
| Who | the operator, 10 minutes before the service; the agent (optional) walks the list |
| Time [est.] | 10 minutes |
| Cost band | S |
| Inputs | `kit/templates/service-day-checklist.md`; the day's service plan; `songs.csv`; `church-profile.json`; the check page's colour and lines (voxxa, Songs); the last two `reports\service-*.json` (numbers only) |
| Outputs | the ticked checklist; the mode for today (shadow or songs) |
| Acceptance | every box ticked or a named reason; mode chosen by the rule below |
| Stops at | any change to the presentation app's content (the operator does it) |

## Prompt

> You are helping a church's operator get voxxa ready for today's service. Read
> `kit/templates/service-day-checklist.md`, today's `<church_root>\services\<date>-<slot>.service.json`,
> `<church_root>\songs.csv` and `<church_root>\church-profile.json`.
>
> Rules: never read lyrics or setlists; never press keys in the presentation app; never start voxxa yourself.
> Numbers, titles from the church's own plan, and yes/no answers only. Never send church data out.
>
> 1. Walk the operator through the checklist in order, one section at a time; wait for each answer. The first
>    section is the check page: ask for the top line ("Everything's ready.", "Read these lines first. Then you're
>    ready.", "Fix the first line if you can. You can still start.", "Not ready yet.") and the words of every line
>    that is not green, but not the song titles under the "Songs I know" line; each red or amber line already says the
>    one thing to do, so repeat it and wait. A red Slides app line or a red Songs line keeps the start off, and the top
>    line then begins with "Not ready yet."
> 2. Audio, numbers and yes/no only (the checklist's 30-second check; the operator runs it): singing peaks about
>    -20 to -6 dBFS; the quiet level is at least 30 dB below them (no hum) [est.]; the voice is on the channel
>    found at setup; a vocal-only feed is present (if not, the onset trigger stays off and voxxa waits for words,
>    as before). For a keys-only app (a `keystroke.*` profile): the presentation app's window is in front.
>    A full mix is the degraded mode and is supported; with the input chain on, the session log's `level` line says `degraded`.
> 3. From `songs.csv`, list today's songs whose licence is amber or red and the reason; list the Creative Commons
>    songs whose credit must show in the app, so the operator can tick each one.
> 4. If the church streams or records and a CC BY-ND song is in the plan, say so first: the operator decides with
>    the worship leader whether to swap it.
> 5. For an app that gets key presses, compare the plan's song order with the app's list as the operator reads it
>    out. Nothing may stand between two songs in that list: voxxa does not see the item, does not ask, and its keys
>    for the next song walk into it. Name each such item; the operator moves it behind the last song. When its turn
>    comes, the operator presses STOP and shows it from there. When the next song begins, they first go back to the
>    slide that was up before, the same way they left it (pedal presses are counted, clicks are not), then press
>    "Let voxxa change slides" and click back into the app.
> 6. Mode for today: "songs" only if the last two services in shadow mode met the bar in prompt 07. Read the bar
>    numbers from the last two `<church_root>\reports\service-<date>-<slot>.json` files (the `slo` block: S1, S2,
>    S3, S4; `null` means not logged, which does not pass) instead of asking for them; with fewer than two
>    reports the mode is "shadow". Cue words and scripture stay at "voxxa suggests".
> 7. Remind the operator in one line each: STOP (F20) is the safe button, and voxxa then moves nothing until
>    "Let voxxa change slides" is pressed; Next is F13 and Back one is F14; the operator always wins; voxxa's window
>    must not be on the projected or streamed screen; no remote desktop into the PC until
>    after the last service.
>
> Finish with: ready / not ready, the mode, and the open items.
