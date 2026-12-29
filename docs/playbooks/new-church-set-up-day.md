# New church: set-up day

For the tech lead. Do this on a weekday, with one singer. You need no command line.

## Before you start

- A Windows PC that passes [the hardware page](../hardware.md), with its screen and the projector connected.
- The voxxa installer. Keep a copy of it; you need it if you ever [go back](go-back-to-the-last-version.md).
- The name and the password of an administrator of this PC. Windows may ask for them once, for a free helper file from Microsoft.
- The internet, for the installation and once to download the voice model (75 MB).
- The songs for one service, in your presentation app and as [song files](../SETLIST_FORMATS.md) or a Planning Center plan.

## 1. Bring the singing into the PC

1. Ask the sound desk for a feed of the singers. A feed of only the singers works best. A full mix of the band works less well.
   Or, without a desk, take a USB microphone near the singers (not measured).
2. Plug it into the PC, through USB or a line input.
3. In Windows sound settings, open that input and turn off Voice Clarity and the other audio enhancements. Voice
   Clarity can give voxxa silence, with no error message.

## 2. Open your presentation app to voxxa

| App | Where | Port |
|---|---|---|
| FreeShow | Settings > Connections: turn the API on and set a password | 5506 |
| ProPresenter 7.9 or later | Settings > Network: turn it on; it shows its port there | often 1025 |
| OpenLP (not ready for a service yet) | Settings > Remote | 4316 |
| OpenSong (not ready for a service yet) | Settings > General > System > Automation API | 8082 |
| WorshipTools Presenter and others | nothing: voxxa presses the arrow keys | none |

If your app has a port in this table, the check says **… is ready.** when voxxa reaches it. If it says **I can't find …. Open it, then
press “Check again”.**, voxxa does not start until your app answers.

If voxxa presses keys for your app, the check cannot see that app. It asks **Is … open?** Look for yourself. Only WorshipTools Presenter
is looked for. When it is there, the check says **… is open.** and **I can only change slides while its window is in front.**

OpenSong is not ready for a service yet. OpenSong puts a blank slide of its own between two songs, and voxxa does not count it. From
the second song on, the screen can be one slide behind. Do not use it in a service.

We tried a ProPresenter older than 7.9 only with a stand-in and not with the real app. If you have one, try
a whole service with it on a weekday first. When such a ProPresenter was closed, also press **Connect** again (part 5).

voxxa refuses a FreeShow without a password, so set one. With an app that gets keys, keep that app in front for the whole
service, and have a pedal or a Stream Deck: the **Next** and **Back one** buttons in voxxa's window do nothing for such an app.

## 3. Install voxxa

1. Run the installer. Windows may warn you, because the installer is not signed yet. Go on only if you know where the file came from.
2. Open voxxa. The set-up guide opens by itself.

## 4. Follow the set-up guide

1. **Let me hear the singers**: choose the input from part 1 by its name, not **Default**. If it is not in the list, plug it in and
   press **Search again**. Then press **Next**.
2. **Find your slides app**: open your app before this step. With FreeShow, type its password there and press **Connect**. Pick any
   other app from the list; WorshipTools Presenter is connected at once. If the guide says **I can't find your slides app. Open it and
   press “Search again”, or choose it here.**, it found none. If your app has a port in part 2, open it and press **Search again**. If
   it has none, choose it there by name, and voxxa presses its keys. Then press **Next**. Is your app on another computer, and the guide
   does not find it? Choose nothing, press **Next** and do part 5.
3. **Download one file**: this is the voice model. Press **Download** and wait, then press **Next**. If the download stops, check the
   internet and press **Download** again. If the guide says that this PC may be full, make room first. A step about the
   graphics card may come too: press **Next**, or **Go on without it**.
4. **Try it with a song**: press **Finish anyway**. You run this test in part 6, when your songs are loaded.

## 5. Connect your presentation app

Go on to part 6 if the guide said **Connected to …**, or if voxxa presses keys for your app. You need this part for an app on another
PC, a ProPresenter with a port other than 1025, a ProPresenter older than 7.9, an OpenLP with a login and an OpenSong with a key.

1. Press **Advanced mode**, then **Settings**.
2. Under **Presentation App** choose your app. ProPresenter shows its port in Settings > Network: under **Port**, type the port
   that stands there. If the app is on another PC, type that PC's address as **Host**. If neither is so, leave both as they are.
   If your app is not in the list, choose **Keystroke (any app)**, then your app under **Key profile**. The key that
   blanks the screen differs between apps, so do not leave the first choice there.
3. FreeShow: type its password in **API password**. OpenSong: if you set a key there, type the same key; if not, leave the
   field empty.
4. Press **Connect**. The line below says **Connected: …**.

## 6. Load your songs

1. Press **Slides**, then **Choose files**. Or open **Or import from Planning Center**.
2. With FreeShow, each song needs the same title as its show in FreeShow. Slides of 2 or 3 lines work best. Longer slides work
   too: the check says how many there are, and voxxa starts.
3. With every other app, voxxa counts slides. So each song needs the same slides, in the same order, in voxxa and in your app. A title
   slide or a blank slide that only one of them has puts the wrong slide up from there on. Count the slides of each song in both, then
   step through each song once. WorshipTools Presenter opens each song on a blank slide of its own. That one is right: voxxa counts it.
   In your app's list the songs stand in the same order as in voxxa, and nothing stands between two of them: voxxa steps from the last
   slide of a song straight into what comes next. Put readings and announcements behind the last song. Only ProPresenter 7.9 and later
   needs neither.
4. With ProPresenter, open each song there yourself when the one before it ends, and click its first slide. voxxa changes the slides of
   the song that is open; it cannot open the next one. It knows a song by its name, so the name in ProPresenter must contain the song's
   title. What stands in brackets in the title does not count.
5. If you do not use WorshipTools Presenter, close it. The guide would connect to it by itself.
6. Press **Set-up**, then **Next** until you see **Try it with a song**. This moves your real slides, so do it when nobody is watching.
   Play or sing one of the songs. When the singing starts, press **Start the 20-second test**. The check opens. Clear the red rows and
   press **Let voxxa change slides**. If voxxa presses keys for your app, click into your presentation app at once. When it worked, the
   guide says **I heard the song. Is its slide on the big screen? Then you're ready. If not, press “Try again”.** If it did not work,
   the guide says what to change.

## 7. Set the keys

A pedal or a Stream Deck can send F13 (Next), F14 (Back one) and F20 (STOP). Without one, press the buttons in voxxa's window. If
voxxa presses keys for your app, only **STOP** works there (part 2).

## 8. Run the check

Press **Simple mode**, then **Songs**. Press the STOP key once for the row **Pedal or key**. If you have none, press **No, or not sure**:
voxxa remembers it on this PC, and **We do have one** takes it back.

Clear every red row, press **Check again**, and stop when the top line says **Everything's ready.** or **Read these lines first. Then
you're ready.**

## 9. Sing one whole song

Press **Let voxxa change slides** and sing it as you do on Sunday, repeats included. Count the slides that came wrong or too late, and
write the number down. We have no pass mark yet: if you would not accept it on a Sunday, do not use voxxa in a
service yet.

Do you sing songs in two languages? That is not measured. Leave **Transcription language**, in **Advanced mode** > **Settings**, on
**Auto-detect** and try one such song today.

## 10. Get the room ready

1. Turn off sleep on this PC, and set Windows so that it never restarts on a Sunday.
2. Show voxxa to two volunteers. Print the three cards and write your phone number on them.
3. Go on with [Before the first Sunday](before-the-first-sunday.md).

You bring the words. How your church sings them voxxa learns by itself: while it listens, it writes the order sung, the repeats and
the timings in a framework file. Such a file holds the title and the words of the songs too. It stays on this
PC; keep it as private as the songs. More: [framework files](../framework-files.md). It can learn them before the first service too: see
[Rehearsal](rehearsal.md).
