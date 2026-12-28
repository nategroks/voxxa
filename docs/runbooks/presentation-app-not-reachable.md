# Runbook: voxxa can't reach the presentation app

**For** the volunteer at the slides computer (Windows). It takes about five minutes.

## Symptoms

The light is **red** and says one of these (`<app>` is ProPresenter, FreeShow, OpenLP, OpenSong,
WorshipTools Presenter or "your slides app"):

- "I can't reach `<app>`, so I can't change slides. Is it open?" voxxa is not connected to the app
  you chose: it was closed, or its network option is off. Open it, or do step 3.
- "`<app>` won't take my password, so I can't change slides." The app is open and refused the
  password, or it needs one that voxxa does not have. voxxa keeps only FreeShow's. Do step 4.
- "`<app>` didn't change the slide." The app refused or did not answer. If a message at the
  bottom of the window says "Click your slides app first. I can only change its slides while its
  window is in front.", voxxa is pressing the keys for you and its own window was in front.

Or a message says that voxxa has stopped, because `<app>` "seems to have closed", "isn't responding"
or "won't take my password", or because voxxa "can't reach the computer with `<app>`".

Or the **Slides app** row of the check is red and says one of these:

- "I can't find `<app>`, your slides app. Open it, then press “Check again”." The app is closed, or
  its network option is off: steps 1 and 3. With WorshipTools Presenter: steps 1 and 2.
- "`<app>` won't take my password. Press “Open Settings”, type it again and press “Connect”." The app is open and
  refused the password, or it needs one that voxxa does not have. Do step 4.
- "I'm set up for a different slides app." The app wants a password and voxxa has none to try, or
  FreeShow has no password of its own yet. Do step 4.

With **WorshipTools Presenter** the light can also be **amber** and say "Bring WorshipTools
Presenter to the front." or "Put "`<song>`" live in Presenter." See
[WorshipTools Presenter](#worshiptools-presenter) below.

## Steps

1. Make sure the presentation app is open and a presentation is loaded.
2. **If voxxa presses keys for you** (no app was found in the set-up guide, or it found
   WorshipTools Presenter): click the top of the presentation app's window right after you press **Let
   voxxa change slides**, and leave it in front. Keys sent while voxxa's window is in front are
   refused on purpose.
3. **If voxxa talks to the app over the network:** in the app, check that its remote control or
   network option is on. voxxa looks on this computer at the usual ports: ProPresenter 1025,
   FreeShow 5506, OpenLP 4316, OpenSong 8082. ProPresenter shows its own port in its Settings >
   Network: if it is another one, type that one in step 4. If the app runs on another computer,
   both computers must be on the same network, and **Host** is that computer's address, not
   127.0.0.1.
4. In voxxa, press **Advanced mode**, then the **Settings** tab. Under **Presentation App**, press
   **Auto-detect**, or pick your app, check the host and port, type the password if it has one,
   and press **Connect**.
5. Or press **Advanced mode > Set-up**, go to step 2 ("Find your slides app"), and pick your app
   from the list. If it finds only WorshipTools Presenter, it connects at once. FreeShow asks for
   its password when voxxa does not have the right one. If the guide says "I can't find your slides
   app", or "I still can't find" and your app's name, open the app and press **Search again**.
6. Press **Simple mode** and check the light. It turns amber or green once voxxa is connected,
   and after the next slide change that reaches the app.

ProPresenter's WebSocket connection and OpenLP with a login need the password again after every
start of voxxa, and so does OpenSong with an API key: enter the key again under **Presentation
App > API key (optional)** and press **Connect**. voxxa keeps only FreeShow's password. Until you
connect in step 4, the **Slides app** row of the check is red after each start, and voxxa changes no
slides.

While you fix it, change the slides by hand in your presentation app.

## WorshipTools Presenter

WorshipTools Presenter has no remote control that voxxa can use, so voxxa presses its keys: Right
for the next slide and Left for the previous one. When Presenter is running, the set-up guide
finds it in step 2 and says so. After a restart, voxxa uses Presenter's keys again by itself.

- **Keep Presenter in front.** voxxa presses a key only while a Presenter window is in front.
  Otherwise nothing is pressed and the light is amber: "Bring WorshipTools Presenter to the
  front." Click into Presenter's window. The next slide change goes through.
  If voxxa's own window is in front, the light is **red** instead and says "WorshipTools Presenter
  didn't change the slide." The fix is the same: click into Presenter's window.
- **Start the first song on its blank, then leave the keys to voxxa.** Every song in Presenter
  opens on a blank slide. Before the service, click the first song in Presenter's service list
  and leave it on that blank: don't press Right yourself. When the singing starts, voxxa presses
  Right for the first lyrics, and at the end of each song it moves on through the next song's
  blank to its first lyrics.
- **Keep Presenter's service list in the same order as voxxa's songs, with nothing between two
  songs.** voxxa can't see Presenter's screen: it counts the slides. A reading or an announcement
  between two songs, or a different order, sends its keys to the wrong slide.
- **Going back to an earlier song, or skipping one.** Keys can't get there, so voxxa presses
  nothing and the light is amber: "Put "`<song>`" live in Presenter." Click that song in
  Presenter's service list and leave it on its blank. voxxa goes on from the next line sung.
- **Presenter shows the wrong slide.** Change it with your pedal or the Stream Deck. voxxa can't see
  a slide that you click in Presenter. If you clicked one, press **STOP** and go back to the slide
  that was up before it. Then press **Let voxxa change slides**.
- **voxxa can't clear Presenter's screen yet.** F10 clears the lyrics, but how to bring them back
  has not been tested, so voxxa doesn't press it. During a prayer the slide stays up and the light
  says so. Clear it in Presenter yourself if you need to. voxxa never presses F11 or F12 (they
  clear the background media, or everything), Up or Down, or the number pad's + or − (they change
  the service item).
- **Don't run Presenter as administrator.** Windows silently drops keys that an ordinary program
  sends to a program run as administrator: nothing moves, the light stays amber or green, and
  voxxa can't tell. If keys do nothing while Presenter is in front, close Presenter and start it
  normally. Check that its shortcut does not have **Run this program as an administrator** ticked
  (right-click the shortcut, **Properties**, **Compatibility**).

## When to ask your tech lead

Ask for help when the light is still red after step 6.

1. Press **Make a help file** in voxxa. It shows you every file it will save. Passwords are never
   in it. Nothing is sent.
2. Press **Save to Desktop**. Your e-mail program opens with a message that says which file to
   attach, and the folder with the file opens too.
3. Type your tech lead's address, drag the file into the message, and send it.

See also: [the quick-start](../quick-start.md).
