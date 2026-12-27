# Week by week

For the tech lead.

## Midweek: songs and slides

1. Read last Sunday's notes. Fix what was wrong in your presentation app.
2. Put next Sunday's songs in. 2 or 3 lines on a slide work best.
3. With FreeShow, voxxa takes the slides from the show. With every other app, each song needs the same slides, in the same order, in
   voxxa and in your app, with no title slide and no blank slide that only one of them has. The blank on which WorshipTools Presenter
   opens a song is right. If you changed a slide in one, change it in the other too. Count the slides of each song in both, and step
   through each song once. In your app's list the songs stand in the same order as in voxxa, and nothing stands between two of them: a
   reading or an announcement goes behind the last song. Only ProPresenter 7.9 and later needs neither.
4. A new song, or new words in an old song: sing it once with voxxa before Sunday.

## Saturday: load the set

1. Press **Change today's songs**. The songs you have stay until the new ones are in; **Not now** keeps them.
2. Press **Choose files**. Or open **Or import from Planning Center**, choose the plan and press **Import this plan**. voxxa then
   names each song that has no words in Planning Center: write them there, and import the plan again. A hymn from the search
   goes in after the songs that are there.
3. Press **Simple mode**, then **Songs**. Read each row. If you changed a slide in FreeShow after you loaded the set, press **Refresh
   from FreeShow**.
4. Press **Not now** to leave the check.
5. If voxxa is closed before Sunday, the volunteer picks the set again under **Recent setlists**. That is on their card. With
   FreeShow, the list you loaded last comes back each time you open voxxa, until midnight.

**Recent setlists** keeps every list that you loaded. If you put words right, it keeps the list with the new words and the list as it
was before. voxxa has no button that deletes one. The list holds about 4.5 million letters, which is years of Sundays or one very large
song library. When it is full, a new set still goes in and voxxa says that it is not in the list: press **Export** to keep it as a file.

## Sunday: a song is added

Before the service, load the new list the same way and run the check again. While voxxa is following a song, do it in **Advanced
mode**: voxxa stops first and the badge says **Manual: you're driving**, so no slide moves by itself. Change the slides by hand, and
press **Let voxxa change slides** when you are ready: voxxa checks the new songs first. No time for that? Press **STOP** before the
new song and run it by hand.

## The voice model

Bigger models hear better and are slower. The model is in **Advanced mode** > **Models**.

| Your PC | Use | Why |
|---|---|---|
| no graphics card, or the normal installer | Tiny | the bigger ones are too slow on a processor |
| a graphics card, and a voxxa built for it | what the check chooses | we have measured one card so far |

The check may tell you more about the model:

- **This PC is fast enough.** In the last session voxxa needed a second or less for one listen. That is good.
- **This PC is slow, so I may change slides late.** One listen takes longer than that. Close other programs, and use the Tiny model.
  See [the hardware page](../hardware.md).
- **I can't use this PC's graphics card, so I'll be late. Tell the person who looks after this PC.** The graphics card
  was not used. Update its driver. If the line stays, write it on [the project's issue page](https://github.com/nategroks/voxxa/issues). With the Tiny
  model it says **about 4 seconds late**.
- **This PC can't run the listening file you chose, so I'm using a smaller one.** voxxa chose a smaller model by
  itself. Leave it.

For both, **For the tech lead** under the check's lines says which model runs.

## Updates

1. Update on a Monday, Tuesday or Wednesday. Never between Friday evening and Sunday afternoon.
2. Before you update, check that you still have the installer of the version you run now. You need it to
   [go back](go-back-to-the-last-version.md).
3. Press **Advanced mode** > **Settings** > **Check for updates**. voxxa never looks by itself.
4. After an update run the check again and sing one song.

## Once a month

- Test the pedal or the Stream Deck with the check.
- Ask each volunteer to press **STOP** and **Let voxxa change slides** once.
- Look at the disk. If it is full, the check says **The slides will work, but this PC may be full.**

## When a PC leaves the church

voxxa keeps your songs, with their words, on the PC, also after you uninstall it. So first copy the songs you need. Then uninstall
voxxa in Windows and tick "Delete the application data": that takes the settings, the saved passwords and the recent sets away. Delete
two folders by hand: `%APPDATA%\voxxa` and `%LOCALAPPDATA%\voxxa-church`. If your church folder stands somewhere else, a file in the
first one says where: look before you delete ([which file](../signing-policy.md#uninstalling)). If the PC stays, leave that box empty
and delete nothing.

## What is coming

The framework file is coming. voxxa will build one by itself each time it has listened to a set: the order sung, the repeats and the
timings. It will hold the title and the words of the songs too, so keep it as private as the songs. It will stay on this PC, and it is
meant to help voxxa follow the same songs better. Today the app does not learn from one week to the next. More:
[framework files](../framework-files.md).
