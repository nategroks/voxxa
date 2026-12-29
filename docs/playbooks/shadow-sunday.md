# Shadow Sunday

For the tech lead. On a shadow Sunday voxxa listens and writes down which slide it would show, and it moves nothing. The
volunteer runs the slides as on any other Sunday. The church notices nothing.

The voxxa app has no button for this yet. It takes `voxxad`, voxxa's program without a window. It is in no download: somebody who
builds programs makes it from the source ([how](../releases/voxxad-cli-preview.md)). If you have nobody for that, practise with the
band ([before the first Sunday](before-the-first-sunday.md)), and keep a person at the slides who can take over.

Do not press **Let voxxa change slides** and then **STOP** in a service to get the same thing. voxxa could move a slide before you
press **STOP**.

## Before Sunday

1. Put `voxxad` on the slides PC. It uses the voice model that you downloaded in voxxa.
2. Load the set in voxxa and press **Export**. That file is the set for `voxxad`. Keep it on this PC: it holds the words of your songs.
3. Look up the name of your sound input: `voxxad --list-devices`.
4. Try it on a weekday, in a Command Prompt, with the command below. Someone sings a verse. Lines appear with the words it heard, and
   lines with `"action"` for each slide it would show.

```bat
voxxad --setlist "<the exported file>" --device "<the name of the input>" --shadow --log-dir "%LOCALAPPDATA%\voxxa\sessions"
```

`--shadow` is the part that keeps voxxa's hands off the slides. Never leave it out here.

## On Sunday

1. Press **Quit voxxa** in the tray menu. voxxa stays closed until the service is over.
2. Half an hour before the service, start `voxxad` with the same command. Its window shows every word it hears: keep it off the
   projector and the stream.
3. The volunteer runs the slides as always.
4. If the slides or the projector stutter, press Ctrl+C in that window at once. That is always right. The slides are not touched.
5. After the last song press Ctrl+C, and always before you shut down the PC: it then writes the last line of its log.

## The score

`voxxad` does not see which slide the volunteer shows. So a score needs a recording of the service, and somebody who marks in it when
each slide was right. [The review page](../../kit/prompts/07-review.md) says how, under "How a shadow service is scored". Everyone who
sings or speaks must sign the [consent form](../../kit/templates/recording-consent.template.md) first. The recording stays on this PC.

Let voxxa move slides in a service only after two shadow Sundays in a row that pass all four lines, and then with a person at the
slides:

- the right slide was reached for at least 95 of 100 slides sung;
- at most 1 wrong move in 10 songs;
- the words never went off in the middle of a song;
- nothing was shown during talk or prayer.

Do not expect the first one to pass.

## Afterwards

The log holds every word that voxxa heard, prayers and names included. Keep it on this PC, never send it, and delete it after the
score. A shadow Sunday also teaches voxxa your songs: what stays, in your church folder, is the words of your songs and when each slide
was sung ([what voxxa remembers](../framework-files.md)). The app uses it from the next time on.
