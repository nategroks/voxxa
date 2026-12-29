<img src="brand/voxxa-logo-on-light.png" alt="voxxa" width="140" />

# voxxa quick-start (Windows)

voxxa listens to the singing and teaching, and changes your slides (today for the songs only).
Nothing it hears leaves this PC. Your tech lead gives you the installer: run it and start **voxxa**.
(Tech lead: [how to make it](RELEASING.md#8-the-local-way-a-windows-setup-file-from-your-own-pc).)

## 1. The set-up guide (first start)

It opens once, and from **Advanced mode > Set-up**. A step about the graphics card may come too:

1. **Let me hear the singers.** Choose your sound board. If there is none, choose a microphone.
2. **Find your slides app.** Open it first and pick it. FreeShow asks for its password. None
   found? Choose yours and keep it in front: voxxa presses its keys. (Not OpenLP or OpenSong yet.)
3. **Download one file.** Press **Download** (the Tiny voice model, 75 MB, once; needs internet).
4. **Try it with a song.** Do this when nobody watches: your slides move. Press **Choose song
   files** and play one of the songs. When the singing starts, press **Start the 20-second test**,
   then **Let voxxa change slides**.

## 2. The controls

- **The switch.** **Songs** opens the check. Then press **Let voxxa change slides**. **Off** stops.
- **STOP.** The slide stays up, and you take over.
- **Change today's songs** (**Choose today's songs** while there are none). Pick song files or an
  older list. The songs you have stay until the new ones are in.
- **Advanced mode.** [Slides, keys, every setting](advanced-mode.md). **Simple mode** goes back.

## 3. The light under the switch

- **Grey:** "I'm off", or something is missing; the line under it says what to press. If a file is
  missing, **What to do** opens [model missing](runbooks/model-missing.md).
- **Amber:** voxxa waits, asks you to take over, or goes on without its graphics card. The line
  under the big words says which.
- **Green:** "I'm changing slides". Nothing to do, unless the line asks you to watch the screen.
- **Red:** you're in charge, or the microphone or the slides app has a problem. **What to do** opens
  the page for it: [no audio device](runbooks/no-audio-device.md) or
  [slides app not reachable](runbooks/presentation-app-not-reachable.md). You can always change
  the slides by hand. Cards for Sunday: [playbooks](playbooks/README.md).

## 4. Make a help file

It shows every file it will save: a diagnostic report, your settings (no passwords or keys) and the
last 2 minutes of heard words, if any (a box leaves them out). Nothing is sent. **Save to Desktop**
opens an e-mail naming the file, and its folder: add your tech lead's address, drag the file in.

## 5. Updates

voxxa never looks for updates by itself. Your tech lead can press **Check for updates** in
**Advanced mode > Settings** (not while voxxa is listening); an update installs only after a yes.
