# Framework files: what voxxa remembers of your songs

For the volunteer who wants to know what voxxa keeps. The voxxa app learns by itself whenever it listens. There are two ways: in a
service, with nothing to switch on, and in a [rehearsal](playbooks/rehearsal.md) that you start before it.

The part [Without the app](#without-the-app) is for the person who runs `voxxad` and `voxxa-eval`, voxxa's programs without a window.
Both are for developers and are not in the installer; [these notes](releases/voxxad-cli-preview.md) say how to build them.

## In short

1. Each time your church sings a song, voxxa writes down which slides were sung, when, and which of their words it heard.
2. A song that was learned once stays learned, also when you correct a word, split, join, add, drop or move slides, or change the title.
3. After one day voxxa expects the order it heard, and after two different days it can be sure of it. To go to a slide that it expects,
   two right words are enough for it; for any other slide of the song it wants three.
4. voxxa only ever adds to these files: it never deletes or changes what it wrote, and you never have to either.
5. The files hold the words of your songs and stay on this PC, so keep them as private as the songs themselves.

All these files together are the framework file of your church.

**What voxxa does lose:** a song that was rewritten so far that no slide kept most of its words. To voxxa that is a new song.

## Where the files lie

In the folder `practice` of your church folder: `%LOCALAPPDATA%\voxxa-church\practice`, unless your church folder is somewhere else. Each
service and each rehearsal adds a file, or more than one when voxxa was turned off in between or got other songs. The name begins with
`sung-` and the date.

- **Keep them private.** Never put them in the voxxa repository, nor in a shared or synced folder.
- **Copy the folder** when you back up the PC. To bring back a backup, or to join the files of two PCs, put all of them in the folder.
  Whatever lies there twice counts once.
- **A damaged line** never stops a service. voxxa leaves it out and reads the rest.
- **If the folder or a file in it cannot be read,** voxxa goes on with what it read there last. If it has read nothing since it was
  opened, it follows the songs without this help.

## In the app

- **It learns while it listens,** from **Let voxxa change slides** until **Off**, also after **STOP**, and from **Start rehearsal** until
  **Done**. It saves each song when the next one begins, or when it was not heard for 40 seconds, and the last one at the end.
- **It uses what it learned** from the next time on that you load the songs, press **Refresh from FreeShow** or start voxxa.
- **The check names the songs it does not know well yet.** voxxa knows a song when it has heard at least seven in ten of its slides.
  Slides of one or two words and the credits do not count.
- **When the band stops** and starts again somewhere else in the song: in a rehearsal that began with **Start rehearsal** voxxa does not
  take that for the way the song goes. In a service it does, for that day.
- **Did it learn something wrong on one day?** With voxxa closed, move that day's files out of the folder. The other days still count.

## Without the app

This part is for the person who runs the programs. Type the commands in a Command Prompt.

**1. In the service,** `voxxad` learns by itself while it listens. `--shadow` means that it writes down what it would do and moves nothing.
With `--reader` it also uses what it knows from earlier days.

```bat
voxxad --setlist today.json --device "<the feed from the desk>" --shadow --reader "{}"
```

The first line it prints holds `framework` and in it `runs`: how many times a song was sung on the days before. A 0 is right on the first
Sunday. Later it means one of two things. The folder is not the right one, or the clock of this PC is behind: `voxxad` reads only the
files whose name is from before the start, and it does not say which ones it left out. The number in a file's name, after the date, is the
time it was made, in ms since 1970. If the clock was wrong, set it right and start again. Nothing in the files is lost.

**2. After a service that an older `voxxad` listened to,** learn from its log. The set must be the one of that service; `learn` refuses
another one. It takes the set list that `voxxad` read, and also the app's own set file.

```bat
voxxa-eval learn "<the session log>" --setlist today.json
```

It answers with numbers only, for example `2027-01-03: 31 steps in 4 of 5 songs, 0 lines of the log skipped`. A step is one slide after
another. A power cut or a hard stop can cut a line of the log: it is skipped, and all the others count. Then look into the folder: there
is one file more. **Only now may the log go.** When there are no numbers but a message, nothing was learned: keep the log and
the set. If `voxxad` was started twice that day, there are two logs: learn from each. `voxxad` deletes its logs after 14 days, so learn soon.

**After a shadow Sunday**, take the set that you exported before the service. In the log folder, once for each log of that day:

```bat
voxxa-eval learn session-20270103-0955.jsonl --setlist "<the exported file>"
```

## Good to know

- **Learning twice does no harm.** The same service counts once, whether voxxa learned it live, from the log, or both. If the log lacks
  the end of a song, the longer run counts.
- **Only what was heard counts,** not what the slides did and not what a person put up. A song that voxxa could not hear teaches nothing.
- **Talk can be taken for singing,** but seldom. It takes six words of a slide close together, or its first four, as when a preacher quotes
  a song. voxxa asks for two different days, so one such Sunday makes nothing sure.
- **When it is sure:** the same slide came next on at least 2 different days, and in 80 of 100 cases. Anything less is one more guess
  beside the next slide in print.
- **A slide of one or two words** is too short to be heard, so voxxa cannot learn whether it is sung. It never jumps over such a slide on
  its own.
- **With `--bias`** a run teaches nothing: voxxa may have heard its own hint.
- **Only `voxxad` writes a log that can be learned from.** The voxxa app's own log leaves out what it needs. The app has learned already,
  while it listened.
- **With `--set-from-freeshow`,** use the set file that `voxxad` wrote at the start. The first line names it as `set_file`, and `learn`
  takes it as it is.
- **For a test,** name a folder of its own with `--framework "<folder>"`, or the test is learned as if your church had sung it.
- **A recording** (`--stdin-audio`) teaches `voxxad` nothing. But `learn` does learn from the log of a recording, and its answer then begins
  with "a recording played on". The day is the one in the log's name. So a service that was played on two days counts as two days: learn
  from one of the two logs only.
- **To play an old log again** (`--replay`), name the folder with `--framework`. Files that came later do no harm. If an older file is
  gone or was changed, `voxxad` refuses. It also refuses when two programs learned at the same time: the file of the first one still grew
  after the second had started, so the second one's log cannot be played again with it.
- **Older framework files** held only codes and counts. voxxa does not read them any more and does not touch them. What was learned
  into them can be learned again from the same logs.
