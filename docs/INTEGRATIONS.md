# Integrating hardware and automation with voxxa

voxxa exposes an opt-in HTTP API on `127.0.0.1` (see **Settings →
Local HTTP API**). With it on, anything that can fire an HTTP request
can drive voxxa: Stream Decks, Bitfocus Companion, foot pedals,
QLab cues, shell scripts, MIDI-to-HTTP bridges, the works.

The API is intentionally tiny: four actions and one read-only status,
so a 20-line integration is realistic.

## Endpoint reference

Base URL: `http://127.0.0.1:<port>` (default `7575`, configurable).

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/v1/state` | The status snapshot, read-only (for a button's feedback) |
| POST | `/api/v1/next` | Next slide: a hand move, so voxxa goes to Manual |
| POST | `/api/v1/prev` | Previous slide: a hand move, so voxxa goes to Manual |
| POST | `/api/v1/blank` | Blank the audience output: a hand move, so voxxa goes to Manual |
| POST | `/api/v1/listen/start` | The button "Let voxxa change slides", through the same check the booth runs |

`/pause`, `/resume`, `/panic` and `/listen/stop` are gone and answer
`404`. STOP is a button in voxxa's window and the F20 key, and nothing
over HTTP stops the listening.

Next, Previous and Blank while voxxa follows put it in **Manual** (it
stops moving slides and keeps listening), and the window says "You're in
charge now." While voxxa is Off or already in Manual they only move.
With FreeShow, a start in Manual picks back up from the slide on
screen. With any other app voxxa does not read the slide then. It counts
from the last slide it sent, its own Next and Previous included.

Every request needs `Authorization: Bearer <token>`. Type a token of at
least 16 characters in the **Bearer token** field in Settings, or leave it
blank and voxxa generates one when you turn the API on and shows it there.
Requests from a web browser are refused (see Security notes).

### `GET /api/v1/state`

```json
{
  "following": 0,
  "song": 1,
  "slide": 4,
  "position_uncertain": 0,
  "health": 1,
  "t": 1765200000000
}
```

Numbers only: `following` 0 following, 1 holding, 2 Manual
(stopped); `song` and `slide` the song and setlist-wide slide voxxa is on,
-1 with none; `position_uncertain` 0 or 1; `health` the last check's code,
0 before any, then 1 green, 2 amber, 3 red; `t` milliseconds since the
epoch.

### Write endpoints

Next, Previous and Blank return `204 No Content` on success, `401` on a
missing or wrong token, `403` for a browser request, or `500` with a JSON
`{"error": "..."}` body on failure.

### `POST /api/v1/listen/start`

Every way to start runs one rule: voxxa starts only on a check
that said **Ready** less than a minute ago, with no set load, Refresh,
reconnect, mic change or STOP since. A fresh Ready starts at once.
Otherwise voxxa shows its window, runs the check there, and starts if it
says Ready. A saved presentation app that voxxa can connect to and cannot
reach is **Not ready**. The reply:

| Code | Means |
|---|---|
| `204` | Started (in Manual: following again) |
| `202` | The check is still running, or another start's check is; voxxa starts by itself if it says Ready. Read `/api/v1/state` for the result |
| `409` `{"error": "..."}` | Refused: the check said Not ready (the sentence names the row), voxxa is already following, somebody closed the check on the PC, the set-up guide is open, or nothing is loaded |
| `503` `{"error": "..."}` | The window did not begin the check within 5 seconds; nothing starts later |
| `500` `{"error": "..."}` | The check said Ready but the start failed (the microphone, the model) |

The reply waits at most 20 seconds for the check. The window shows the
outcome as a flag at its top right.

## Stream Deck (Elgato)

Two paths depending on how deep you want to go.

### Path A — built-in "Website" action

The simplest. No plugin needed.

1. Drag the **System → Website** action onto a key.
2. **URL**: `http://127.0.0.1:7575/api/v1/next` (or whichever endpoint
   you want on that key).
3. **Access in Background**: ON.
4. **HTTP method**: switch to **POST** in the action's properties.
5. **Headers**: add `Authorization: Bearer <your-token>`.

Repeat for Prev, Blank and the start (`/api/v1/listen/start`).
The downside: no visual feedback — the key just fires.

### Path B — Bitfocus Companion (stream-deck.com)

For visual feedback (following or Manual, song and slide numbers) use
Companion as the middleware. Companion has a Generic HTTP module that does
GET + POST against arbitrary URLs and can store the JSON response into
variables. Every action has a **Header** field: put the token there, or
voxxa answers `401`.

Setup sketch:

```text
1. Add a Connection → Generic HTTP, set Base URL = http://127.0.0.1:7575
2. In each action below, set Header = {"Authorization": "Bearer <your-token>"}
3. Add four Buttons → Action → HTTP POST: /api/v1/next, /api/v1/prev,
   /api/v1/blank, /api/v1/listen/start
4. Add a custom variable, voxxa_state, and a Trigger that runs every second:
   Action → HTTP GET /api/v1/state, JSON Response Data Variable = voxxa_state,
   JSON Stringify Result off
5. Add a Feedback that turns the button amber when "following" in voxxa_state
   is 2 (Manual). "song" and "slide" are in it too
```

Once that's wired, you get a real voxxa control surface with live
status feedback on every key. We wrote this from the module's help page and
have not tried it on a Stream Deck.

## Foot pedals

Most USB foot pedals show up to the OS as either a keyboard (sending
PgUp / PgDn / Space / arrows) or a HID device. Two options:

1. **Keyboard-emulating pedal**: just use voxxa's built-in keyboard
   shortcuts (`←`, `→`, `B`, `S`). Map the pedal to the keys
   you want via the pedal's own configurator. voxxa must have main-
   window focus. A pedal that sends F13 (Next), F14 (Back) or F20
   (STOP) works from any window while voxxa is on.
2. **HID pedal + bridge script**: more flexible because it doesn't
   require voxxa's window focus. Write a tiny bridge that listens for
   pedal events and POSTs to the HTTP API.

Example bridge in Python with `hidapi`:

```python
import hid, requests

VOXXA = "http://127.0.0.1:7575"
TOKEN = "paste-the-token-from-voxxa-settings"
HEADERS = {"Authorization": f"Bearer {TOKEN}"}

# Replace with your pedal's vendor/product IDs (lsusb / Device Manager).
VENDOR_ID = 0x05F3
PRODUCT_ID = 0x00FF

dev = hid.device()
dev.open(VENDOR_ID, PRODUCT_ID)
print("Pedal connected.")
while True:
    report = dev.read(8, timeout_ms=1000)
    if not report:
        continue
    # Tailor this to your pedal's encoding — most are 1 byte: left, center, right.
    pressed = report[0]
    if pressed == 1:
        requests.post(f"{VOXXA}/api/v1/prev", headers=HEADERS)
    elif pressed == 2:
        requests.post(f"{VOXXA}/api/v1/blank", headers=HEADERS)
    elif pressed == 4:
        requests.post(f"{VOXXA}/api/v1/next", headers=HEADERS)
```

## QLab (Mac show-control)

QLab's **Network** cue sends OSC, plain text or hex, and no HTTP request with a
token. Use a **Script** cue, which runs AppleScript, and let it call `curl`:

```applescript
do shell script "curl --fail --silent --max-time 5 -X POST -H 'Authorization: Bearer <your-token>' http://127.0.0.1:7575/api/v1/blank"
```

QLab and voxxa must run on the same Mac, because voxxa answers only on
`127.0.0.1`. We wrote this from QLab's manual and have not tried it.

Sequence voxxa's blank into your QLab cue list at the right downbeat
and the audience-facing output stays clean across set changes without
manual operator intervention.

## MIDI

There's no direct MIDI surface in voxxa, but a 20-line Python bridge
with `mido` does the job:

```python
import mido, requests

VOXXA = "http://127.0.0.1:7575"
TOKEN = "paste-the-token-from-voxxa-settings"
HEADERS = {"Authorization": f"Bearer {TOKEN}"}

# CC -> action map. Customise to your controller.
MAP = {
    20: "next",
    21: "prev",
    22: "blank",
    23: "listen/start",
}

with mido.open_input() as port:
    print("Listening for MIDI...")
    for msg in port:
        if msg.type == "control_change" and msg.value > 0:
            action = MAP.get(msg.control)
            if action:
                requests.post(f"{VOXXA}/api/v1/{action}", headers=HEADERS)
```

## Shell automation

Manual cron-like triggers, or one-off cues from any terminal:

```bash
TOKEN=paste-the-token-from-voxxa-settings

# Status snapshot
curl -s -H "Authorization: Bearer $TOKEN" http://127.0.0.1:7575/api/v1/state | jq .

# Next slide
curl -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:7575/api/v1/next

# Blank
curl -X POST -H "Authorization: Bearer $TOKEN" http://127.0.0.1:7575/api/v1/blank
```

## Driving `voxxad` from Bitfocus Companion

`voxxad` is voxxa without a window: the same listening loop and conductor,
started from a command line. It prints one JSON line per event and writes a
session log. It is a **developer preview**. It is not in the
installers; build it from source (`docs/releases/voxxad-cli-preview.md`).
For a booth that runs the voxxa app, use the app's HTTP API with Companion
instead (Path B above).

`voxxad` has **no HTTP API and no remote control**. Companion can only start
it as a program and stop it by ending the process. Both need Companion to
run on the same computer as `voxxad`, and an action that runs a local
program or script. Some Companion versions have one (it may be called
"Run shell path (local)"); **check your Companion version** and its
modules. This guide names no other Companion feature.

### 1. Shadow first

Run every new setup in shadow mode for at least one rehearsal.
`--shadow` computes and logs every action and sends nothing to the
presentation software. Start script for Windows (`start-voxxad.cmd`):

```bat
@echo off
rem One voxxad at a time: a second one would drive the same screen.
tasklist /FI "IMAGENAME eq voxxad.exe" | find /I "voxxad.exe" >nul && exit /b 0
start "voxxad" /min "C:\voxxa\voxxad.exe" --setlist "C:\voxxa\today.json" ^
  --device default --shadow --log-dir "%LOCALAPPDATA%\voxxa\sessions"
```

On macOS or Linux (`start-voxxad.sh`):

```sh
#!/bin/sh
pgrep -x voxxad >/dev/null && exit 0
nohup /opt/voxxa/voxxad --setlist "$HOME/voxxa/today.json" \
  --device default --shadow >/dev/null 2>&1 &
```

- `--device` takes a name from `voxxad --list-devices`, or `default`. Use
  the desk feed or a USB audio interface, not the laptop microphone.
- The setlist is the `voxxad --setlist` JSON format (see
  `fixtures/recordings/*/setlist.json`).
- After the rehearsal, open the newest `session-*.jsonl` and compare its
  `action` lines with what the operator did.

### 2. Stop

- **macOS and Linux:** `pkill -INT -x voxxad`. `voxxad` stops as on Ctrl+C
  and writes a final `stop` line (`"reason":"stopped"`).
- **Windows:** `taskkill /IM voxxad.exe /F`. Windows has no command that
  sends Ctrl+C to another console program, so this ends the process at
  once. The session log keeps every line written so far (each line is
  written when it happens); only the final `stop` line is missing.

Put the start script on one Companion button and the stop command on
another. Do not run `voxxad` and the voxxa app on the same presentation
software at the same time.

### 3. Driving the presentation software

Replace `--shadow` with a presenter only after a clean shadow rehearsal:

- **Prefer a network presenter:** `--presenter propresenter7_rest`,
  `freeshow`, `openlp_v2` or `opensong`, with `--host` and `--port`.
  These talk to the presentation software over its own API, whatever
  window has focus.
- **Keystroke (`--presenter keystroke`): focus the presentation app.**
  `voxxad` has no window, so it cannot check focus. It
  types Next/Previous into **whatever window has focus**: a terminal (where
  a keystroke can run a command), a document, or Companion's own window.
  Use it only when the presentation app stays focused for the whole
  service, and never start it from a terminal you keep using.
  `voxxad` prints a warning to stderr when it starts this way.

### Privacy and files

- **Session logs** hold every transcript, prayers and spoken names
  included, for 14 days. They default to `<data dir>/voxxa/sessions`. On
  Windows that is the roaming `%APPDATA%`, which a domain profile may copy
  to a server. `--log-dir "%LOCALAPPDATA%\voxxa\sessions"` keeps them on
  the computer. Give `--log-dir` a folder of its own:
  `voxxad` deletes `session-*.jsonl` files older than 14 days there.
- **Network:** `--replay` opens no socket; `--shadow` makes no network connection (on Linux/macOS tokio's signal driver creates one local AF_UNIX socketpair). A network
  presenter is the only network traffic `voxxad` makes, and only without
  `--shadow`. `voxxad` never downloads a model: install one in the voxxa
  app first, or see the release notes.
- **Audio files** (`--stdin-audio`) must be 16 kHz mono WAV. Convert
  others with `ffmpeg -i in.wav -ar 16000 -ac 1 -c:a pcm_s16le out.wav`.

## FreeShow: Tier A (jump and read-back)

voxxa follows a song on its own only in an app that can jump to any slide and
report which slide it shows (**Tier A**). FreeShow is the first.
Apps that only take keys (WorshipTools Presenter) are **Tier B**: voxxa
presses Next or Back once for each slide until it is at the one it heard. It
steps as many slides as it takes, in both directions, and every slide in
between is seen. A limit on the number of steps is planned and not built. How
the FreeShow driver works (built against FreeShow 1.6.7):

- **voxxa moves only to slides it was given, and only when it hears them.**
  A move goes out only when the audio from the board has told the follower
  which slide of the loaded song is being sung; the driver has no timer, no
  auto-advance and no "next" when unsure. Before any request, the target is
  checked against the song's slide count in the loaded setlist and against
  the show's slide count read from FreeShow; a slide outside either is
  refused with the numbers in the log, and voxxa holds until you press Next,
  Back or a song chip.
- **Every move is checked.** A jump is `index_select_slide` naming the show
  and the layout FreeShow has on its output and the slide number, counted
  from 1 on the wire. After every move voxxa reads the output back once; if
  the slide, show or layout differs, or no answer comes within 750 ms, voxxa
  holds every automatic move and shows "FreeShow shows a different slide."
  until you press Next, Back or a song chip. It never retries by itself.
- **A song change selects the song.** voxxa puts the song on FreeShow's
  output by its show id, checks the id came back, then jumps to the slide.
  It finds the id by the song's name in FreeShow's show list, which it reads
  when it connects, when you load a set or press **Refresh from FreeShow**,
  and again in the check when a title is not there. A song FreeShow does not
  have by that name is blanked and asked for, as before.
  If someone puts another show on the output by hand, voxxa asks ("FreeShow
  shows another song: click that song in voxxa to follow it.") instead of
  pulling the output back.
- **Blank and Unblank.** Blank clears FreeShow's slide layer (`clear_slide`).
  Unblank puts back the slide voxxa hid, by the same checked jump; FreeShow's
  own restore action undoes a Clear All only, so voxxa never sends it. A
  slide someone put up by hand while blank stays.
- **voxxa reads the words of today's songs from FreeShow.** It asks for them
  with `get_show`, one song at a time: when you load a set, when you press
  **Refresh from FreeShow**, and in the check. It keeps them on this PC, with
  the set, and sends them nowhere. The other calls that read are `get_output`,
  `get_shows` and `get_show_layout`: voxxa keeps ids, names and a slide count
  of those and drops the rest. The getters that return the words or the group
  label of the slide on the screen are never called.
- **The API password is required.** FreeShow's API listens on every network
  interface of the PC, and its password is optional (both from FreeShow's
  own source). So: set an API password in FreeShow (Settings → Connections),
  enter it in voxxa (the set-up guide asks for it, and so does the FreeShow
  panel in Advanced mode), and firewall TCP 5505 and 5506 and UDP
  5505 (FreeShow's OSC) so only the PC itself can reach them (test card rows
  FS13–FS14). voxxa sends the
  password only as an `Authorization: Bearer` header, never in a URL or a
  body, and never writes it to a log, a help bundle or a kit file. When it
  connects, voxxa first sends one request without the password: if FreeShow
  answers it, the API is open and voxxa refuses to connect ("FreeShow's API
  has no password. Set one in Settings → Connections."). An expert may set
  `require_password` to false in the connect call; the GUI does not offer it.
- **`voxxad --presenter freeshow`** reads the password from the environment
  variable `VOXXA_FS_KEY`; it is never given on the command line.
- **`id_select_group`** (the "go to the next chorus" action) is a Companion
  convenience for a person to press, not something voxxa follows with: it
  plays the next slide with that group key after the current one, so it
  cannot reach "verse 3" and ignores imported keys such as `verse 1`.
- **Unique layouts.** A followed song's FreeShow layout lists every slide
  once (test card row FS15), so FreeShow's slide number is voxxa's.

## WorshipTools Presenter: Tier B (keys only); MIDI deferred

voxxa drives presentation apps in tiers. ProPresenter 7.9+, FreeShow,
OpenLP and OpenSong are driven over their own local network APIs (OpenLP and
OpenSong are not ready for a service yet). Apps without
one are **Tier B**: voxxa presses their keys. WorshipTools Presenter is Tier B.
It has no local API: its Remote and Stage Display apps go through WorshipTools'
cloud. voxxa drives it this way:

- **Found by its process.** On Windows, the set-up guide finds a running
  `Presenter.exe` and connects the keystroke driver with the **WorshipTools
  Presenter** key profile. **Advanced mode > Settings > Auto-detect** lists it too:
  click it, then press **Connect**. There is no host or port. The profile
  is saved and reconnected at every start.
- **Keys only when Presenter is in front.** With this profile a key is sent only
  while the front window belongs to Presenter's process. Otherwise nothing is
  sent and the status light is amber: "Bring WorshipTools Presenter to the
  front." The other key profiles have no such check.
- **Every song opens on a blank slide.** In Presenter each song starts on a
  blank (Presenter's slide 1), and Right on a song's last slide shows the next
  song's blank. voxxa counts those blanks: put the first song live and
  leave it on its blank, and voxxa presses Right for its first lyrics. When the
  next song in the setlist starts, voxxa presses through its blank to its first
  lyrics by itself. This needs Presenter's service list in the same order as
  voxxa's setlist, with nothing between two songs. A change keys can't make
  (back to an earlier song, or past a song) presses nothing and the light asks:
  "Put "`<song>`" live in Presenter." The operator's own Next and Previous work
  as before.
- **Keys:** Right and Left only. No blank key yet: F10 clears the lyrics, but
  how to bring them back is unconfirmed, so the profile reports `can_blank:
  false`. voxxa skips its own blanks and refuses the Blank button. It never sends
  F11, F12, Up, Down or the number pad's + and −.
- **Run Presenter normally, not as administrator.** Windows drops keys that an
  ordinary program sends to a program running as administrator, and voxxa
  cannot tell.
- **MIDI is deferred**. Presenter accepts MIDI In, but only with
  loopMIDI or rtpMIDI installed. voxxa sends no MIDI to presentation apps yet.
  MIDI is the named next step if keys prove unreliable in use. (The
  [MIDI](#midi) section above is the other direction: a MIDI controller driving
  voxxa through the HTTP API.)
- **`voxxad --presenter keystroke`** always uses the universal key profile, with
  no WorshipTools guard and no song rule. Don't use it with Presenter.

The operator steps are in the runbook
[voxxa can't reach the presentation app](runbooks/presentation-app-not-reachable.md#worshiptools-presenter).

## Security notes

- The HTTP server binds **only** to `127.0.0.1`, and voxxa has no setting
  to expose it on the LAN or the internet. Do not tunnel or port-forward
  it: anyone who reaches it can blank or move the audience screen and turn
  the microphone on.
- Every request needs the bearer token. voxxa generates a random one when
  the field is blank. The token lives in memory only and is not saved, so
  after a restart turn the API on again and update your integration.
- Requests from web browsers are refused with `403`: any request with an
  `Origin` header, and any request whose `Host` is not `127.0.0.1:<port>`
  or `localhost:<port>`. A web page open on the booth machine therefore
  cannot drive voxxa (cross-site requests, DNS rebinding). Stream Deck,
  Companion, scripts and `curl` send no `Origin` and are unaffected.
