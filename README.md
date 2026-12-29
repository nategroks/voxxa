<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/voxxa-logo-on-dark.png" />
    <img src="docs/brand/voxxa-logo-on-light.png" alt="voxxa" width="200" />
  </picture>
</h1>

voxxa listens to a church's singing and teaching, and changes the slides in the slides app you already use. Today it changes slides for the songs only: slides for the teaching are not built yet. voxxa is a desktop app for the PC in the booth. It never puts the lyrics on the projector: that stays with your slides app.

**voxxa is not finished.** No church uses it in a service yet, and there is no release. If you try it, keep a person at the slides.

## What it does

- Listens to a feed from the sound desk, or to a microphone near the singers, and compares the words with today's songs.
- Moves your slides app to the slide that is being sung. It can go forward, go back, or jump to a chorus.
- Clears the slide when the singing stops, and brings it back when the singing starts again.
- Loads today's songs from [your song files](docs/SETLIST_FORMATS.md) or from a Planning Center plan. With FreeShow, it takes the slides from the show with the song's title.
- Hands the slides to you when you press **STOP** or change a slide yourself.
- Opens on one simple page for volunteers. **Advanced mode** has the other settings. **Make a help file** saves a report on the Desktop for your tech lead and sends nothing.

The speech recognition runs on your PC. voxxa uploads no sound and no words, and it has no account and no telemetry. It uses the internet only when you ask it to: to download the voice model, to load a plan from Planning Center, to look up an old hymn on Hymnary.org, or to look for an update.

## What works, and what does not yet

FreeShow comes first. The developers build and try voxxa with it.

| Slides app | State |
|---|---|
| FreeShow | Native (network API): drives and blanks slides, opens the next song, reads the current slide |
| ProPresenter 7.9 and later | Written from its published network API, and not tried in a service: moves and blanks slides, reads the current slide; you open each song yourself |
| ProPresenter 6, and 7.0 to 7.8 | Written for its WebSocket remote, and not tried in a service: moves slides, no blank |
| WorshipTools Presenter, EasyWorship, MediaShout and others | voxxa presses the next and previous keys. The slides app must stay in front |
| OpenLP | Not ready |
| OpenSong | Not ready: from the second song on, the slides can be one behind |

Also not there yet:

- An installer to download.
- A setup file for churches that uses the graphics card. The one you can make today is [only to try](docs/RELEASING.md#8-the-local-way-a-windows-setup-file-from-your-own-pc).
- Slides for the teaching, such as Bible verses. voxxa hears the teaching and has no slides for it. It clears the last song's slide when the talk begins, and it can show a song's slide when the speaker quotes that song. The switch shows *Songs + Scripture*, and you cannot choose it.
- macOS and Linux in a service. The code is written to build there, and nothing is measured.

[INTEGRATIONS.md](docs/INTEGRATIONS.md) has the details for each slides app.

## What you need

- Windows 11 (Windows 10 from version 2004 on may work; nobody has tried it), a processor with 4 cores and AVX2, and 16 GB of memory.
- FreeShow, for a first try.
- A feed from the sound desk, or a microphone near the singers.
- The internet once, for the voice model (75 MB).

A graphics card with 2 GB makes voxxa faster, in a build that you make yourself with the Vulkan SDK. [What PC does voxxa need?](docs/hardware.md) lists the times that were measured and says which numbers are estimates.

## Get voxxa

There is no installer yet. On Windows, [make the setup file yourself](docs/RELEASING.md#8-the-local-way-a-windows-setup-file-from-your-own-pc). On another system, [build voxxa from the source](#development).

Then read the [quick start](docs/quick-start.md). For the people in a church there are [playbooks, one short page for each job](docs/playbooks/README.md).

## Development

voxxa is a [Tauri 2](https://tauri.app) app: Rust in `src-tauri/`, plain JavaScript in `src/`. Install Node 22, Rust and [the other build tools](docs/releases/voxxad-cli-preview.md#build-from-source) first. Then run these commands in the folder of this repository. On Windows, use Git Bash:

```bash
npm ci
npm run build       # the window; the Rust build needs it
npx tauri dev       # starts voxxa, and starts it again when you change a file
```

To make an installer on macOS or Linux, run `npx tauri build`. Do not use that command on Windows: voxxa then understands singing about 3.5 times slower, and it works only on a processor like yours. On Windows, use [the script for the setup file](docs/RELEASING.md#8-the-local-way-a-windows-setup-file-from-your-own-pc).

On Ubuntu or Debian, install these packages first:

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev libxdo-dev
```

[CONTRIBUTING.md](CONTRIBUTING.md) says how to run the tests and how the code is laid out.

## Report a problem

Open an issue on GitHub. Say which commit you built, which slides app and version you use, what you did, and what happened. Leave out the name of your church, recordings, and the words of songs.

For a security problem, follow [SECURITY.md](SECURITY.md) and do not open an issue.

## Licence

Copyright (C) 2025-2026 the voxxa authors.

voxxa is free software: you may pass it on and change it under the terms of the GNU General Public License, version 3 or (at your choice) any later version. It comes with no warranty. See [LICENSE](LICENSE). The notices file beside it names what others made.
