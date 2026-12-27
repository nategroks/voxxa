# Presentation-app test card (one per app and version)

A person runs this at the booth PC with the presentation app open and **no service running**. voxxa is not
listening. Agents never press keys in the presentation app; they only read the answers.

App: ______________  Version: ______________  Date: __________  Tester: ______________

| # | Test | How | Answer |
|---|---|---|---|
| T1 | voxxa finds the app | voxxa first-run step 2, or Advanced → presentation app | found / not found |
| T2 | Right on a song's last slide | put a song live on its last slide, press Right | next song's blank / next song's first slide / nothing / other: ____ |
| T3 | Blank key | which key clears only the lyrics (not the background or media)? | key: ____ |
| T4 | Unblank key | after T3, which key brings the lyrics back? | key: ____ |
| T5 | Right when the next item is a graphic | put the last slide of a song live, next item a graphic, press Right | ____ |
| T6 | Next service item key | is there a key for "next item in the service list"? may voxxa use it? | key: ____  allowed: yes / no |
| T7 | Function keys used by the app | does the app react to F6, F7, F8, F9, F13–F19? | list: ____ |
| T8 | Confirm the `goto.keys` chord | press the binding profile's `goto.keys` chord by hand: WorshipTools Presenter, Right Right from a song's last slide when the next song is the next item in the list; the universal profile, Home on a song's later slide | WorshipTools: next song's first slide / other: ____  universal: the song's first slide / other: ____ |
| T9 | Window names | the main window's title, and the title of one edit dialog (so voxxa sends keys only to the main window) | main: ____  dialog: ____ |
| T10 | Administrator | is the app run as administrator? (it must not be: Windows silently drops voxxa's keys) | yes / no |
| T11 | Credit line | does the app have a footer or copyright field per song for the CC credit line? | yes (where: ____) / no → use a `Credit:` last slide |
| T12 | API (network apps only) | does the app's remote/API page show enabled, port, password? | port: ____ (never write the password here) |

The binding profiles cite these row numbers (for example "test card T4" for the unblank key and "test card T8"
for a `goto.keys` chord); a `keys` step is used only after its row confirms it on this app and version.

Keep this card in `<church_root>\` as `presenter-test-card-<app>-<date>.md`. voxxa's team needs only the answers,
never screenshots of song text.

---

## FreeShow rows (FS1, FS2 and FS13–FS20)

Only for a church that runs FreeShow or is moving to it. A church that stays on a keys-only app skips this
section.

The numbers FS3 to FS12 are not used.

Rules for every FreeShow row:

- A person runs every step on a weekday with no service or rehearsal. Agents never install, start or click
  anything in FreeShow or Presenter; they only read the answers.
- The church's current app stays the live output. FreeShow has no output on the projector or the
  stream while you fill in these rows.
- The FreeShow API password is **never** written on this card or in any file, chat or paste.
- Answers are numbers, yes / no or one of the listed choices. Never paste a reply, a show or layout id, a show
  name, slide words or a screenshot.

### When FreeShow is first installed (FS1 and FS2)

| # | What to do | What to record |
|---|---|---|
| FS1 | Install FreeShow from its official release page, stable channel only, never a beta; check the checksum if the page publishes one; turn auto-update off | version: ____  release date: ____  auto-update off: yes / no |
| FS2 | Send one request without the password to port 5505 and one to port 5506; check that Windows Defender Firewall has inbound rules for TCP 5505 and 5506 that allow `127.0.0.1` only; send one request to this PC's own LAN address | 401 when no password is sent, 5505: yes / no, 5506: yes / no  loopback firewall rule exists: yes / no  LAN-address request refused: yes / no |

### Before voxxa connects to FreeShow (FS13–FS15)

| # | What to do | What to record |
|---|---|---|
| FS13 | In FreeShow, Settings → Connections: check the API password is set; send one request without it | password set: yes / no  401 without it: yes / no |
| FS14 | In Windows Defender Firewall, check the inbound rules for TCP 5505 and 5506 | rules allow `127.0.0.1` only: yes / no |
| FS15 | For each song voxxa will follow in FreeShow: check the layout lists every slide once, and FreeShow's slide count against `presenter_slides` in `songs.csv` | songs checked: __  unique layout: __ of __  slide count equals `presenter_slides`: __ of __ |

### Before the first Sunday with FreeShow live (FS16–FS20)

| # | What to do | What to record |
|---|---|---|
| FS16 | Open FreeShow's stage display on a phone on the booth's network. voxxa's own strip is the worship leader's cue; voxxa writes no FreeShow stage text | opens on a phone: yes / no |
| FS17 | Find how the projector and the stream get FreeShow's output; confirm the stage output is never in the stream | HDMI split / capture of a window / other  stage output never in the stream: yes / no |
| FS18 | Check the FreeShow version is pinned and auto-update is off | auto-update off: yes / no  version equals `freeshow_version` in `church-profile.json`: yes / no |
| FS19 | Check that the followed output style's text transition is still FreeShow's 500 ms default | 500 ms default: yes / no |
| FS20 | Find out, from FreeShow's documentation, whether its Planning Center import carries song words or only the service order. Never connect the church's Planning Center account to find out; FreeShow's Planning Center connection stays off until this is answered and the song library is clean | carries song words: yes / no |

The FreeShow binding profile (`bindings/freeshow.json`) cites these rows; each of its http steps runs only after
its rows and its contract test pass. Keep the FreeShow answers in `<church_root>\` as
`presenter-test-card-freeshow-<date>.md`.
