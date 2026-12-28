# voxxa church kit

This kit helps a church prepare for voxxa: its songs and licences, consent forms, a private folder, its Sunday
checks. A church's tech lead can follow it by hand, or let an AI agent (Claude Code) run the numbered prompts with
them. The kit is pages, prompts and templates. It holds no program.

**Windows booth PCs only** until voxxa's macOS and Linux steps ship.

**Start in voxxa itself.** The set-up guide opens by itself the first time you open voxxa. The
[playbooks](../docs/playbooks/README.md) take you from the set-up day to Sunday, and need no command line. Use the
kit beside them, for what they leave out.

The kit has jobs you can do today and jobs that are coming. "What is there today" says which is
which. A page for something that is not built yet, or that a church cannot get yet, starts with "Coming, do not use
yet."

## What is there today

| Job | Today | Coming |
|---|---|---|
| Set voxxa up | the guide in the app; [set-up day](../docs/playbooks/new-church-set-up-day.md) | |
| Songs and licences | by hand: `prompts/02-song-library.md` | a program that checks the song files |
| The rehearsal | practise with voxxa and the band: [before the first Sunday](../docs/playbooks/before-the-first-sunday.md). The voxxa app learns nothing from it | the practice session: voxxa listens, moves nothing and learns each song's order and pace |
| A shadow Sunday | with a program built from the source: [shadow Sunday](../docs/playbooks/shadow-sunday.md) | a button for it in voxxa |
| Score a recording | with a program built from the source | that program in a download |
| Master layout, service plan, binding profiles | written down for people. voxxa reads none of these files | voxxa reads and checks them |

---

## Two folders, never mixed

| Folder | What it holds | Where | Shared? |
|---|---|---|---|
| **The kit** (`kit/`) | templates, prompts, skills, checklists; made-up examples and public-domain titles only | the public voxxa repository | yes, public |
| **The church folder** (`<church_root>`) | the church's songs and lyrics, licence register, church profile, master layout, weekly service plans, practice files (words of the songs included), recordings, reports | the booth PC only; default `%LOCALAPPDATA%\voxxa-church\`, beside voxxa's install and app-data folders, never inside them | **never**: no git, no cloud sync, no e-mail, no upload |

`private-folder.md` shows the church folder's layout. Copy templates **out of** the kit into the church folder;
never copy anything **into** the kit.

## The rules every person and agent follows

1. **Lyrics stay in the church folder.** Nobody prints, pastes, quotes or uploads song words or the words voxxa
   heard. Agents work with counts, section labels (V1, C, B), file names and line numbers only.
2. **Numbers only** in any report, ticket or message that leaves the booth PC.
3. **No church data to outside services** (no Planning Center, Drive or Gmail connectors during setup; see
   `templates/agent-settings.example.md`).
4. **voxxa never projects lyrics.** The presentation app shows the words and the credit line; voxxa only tells it
   which slide to show.
5. **Agents never press keys in the presentation app** and never start voxxa listening. The tech lead does every
   step that touches the real app, the microphone or a recording.
6. **Every song has a licence record** before it is "ready". Missing licences warn; they never block Sunday.

## Two tiers of presentation app

Not every presentation app lets voxxa work alone. The kit sorts apps into two tiers.

| Tier | Apps | What voxxa does |
|---|---|---|
| **A: jump and read-back** | FreeShow; ProPresenter 7.9 and later | voxxa can jump to a named slide and read back which slide is showing. Only a Tier A app may follow a service without a person at the keys, and only after the shadow Sundays in `prompts/07-review.md` pass. |
| **B: keys only** | WorshipTools Presenter; the universal keystroke profile | voxxa presses Next and Back and shows a suggestion card for anything else. A minder stays at the keys for the whole service. |

OpenLP and OpenSong are in neither tier: their drivers are not ready for a service.

The kit never promises that voxxa runs on its own on a Tier B app. Write the tier in `church-profile.json`
(`presentation_app_tier`).

## How a new church uses the kit (10 steps)

Steps 7 and 10 are coming. Skip them for now.

| # | Step | Prompt | Skill | Who | Time [est.] |
|---|---|---|---|---|---|
| 1 | Intake: app, PC, audio feed, streaming, licences | `prompts/01-intake.md` | voxxa-church-setup | tech lead + agent | 45 min |
| 2 | Install voxxa and follow the guide in the app ([set-up day](../docs/playbooks/new-church-set-up-day.md)); install ffmpeg for the sound check; hardware check | in 01 | voxxa-church-setup | tech lead | 30 min |
| 3 | Make the church folder from `private-folder.md` | in 01 | voxxa-church-setup | tech lead + agent | 15 min |
| 4 | Type in the songs, one `.txt` each, plus `songs.csv` | `prompts/02-song-library.md` | voxxa-song-intake | tech lead | 5 min per song |
| 5 | Write the master layout (`layout.json`), a record for people: voxxa does not read it yet | `prompts/03-layout.md` | voxxa-layout-author | tech lead + agent | 1 h |
| 6 | Check the binding profile and run the presenter test card | `prompts/04-bindings.md` | voxxa-layout-author | tech lead | 30 min |
| 7 | **Coming.** Practice session: voxxa listens to the rehearsal and learns each song. Today: [practise with the band](../docs/playbooks/before-the-first-sunday.md) | `prompts/05-practice-session.md` | voxxa-practice-session | operator | rehearsal + 15 min |
| 8 | Sunday readiness checks | `prompts/06-live-readiness.md` | voxxa-church-setup | operator | 10 min |
| 9 | After the service: numbers and next steps | `prompts/07-review.md` | voxxa-church-setup | operator + agent | 15 min (+ tapping for a scored shadow service) |
| 10 | **Coming.** Any recording (.wav or video): intake and evaluation | `prompts/08-wav-intake.md` | voxxa-wav-intake | tech lead + agent | 20 min + tapping |

Start with at least two **shadow Sundays**: voxxa listens and is scored, and moves nothing. Today that takes a
program that is not in the installer: somebody builds it from the source
([shadow Sunday](../docs/playbooks/shadow-sunday.md)). Let voxxa move slides only when the numbers meet the bar in
`prompts/07-review.md`. If the service is recorded for the score, the recording needs consent that covers service
audio.

## What is in the kit

```
kit/
  README.md                      this file
  private-folder.md              the church folder's layout and rules
  templates/
    church-profile.template.json the intake answers (no lyrics, no secrets)
    layout.template.json         the master layout: graphics, cue words, modes, hotkeys
    service.template.json        a weekly service plan
    bindings/*.json              how each presentation app does each action (read-only reference)
    song.template.txt            one song's words, as voxxa and the presentation app read them
    songs.template.csv           the licence register
    licence-kinds.csv            what each licence allows
    church-setup-checklist.md
    practice-session-checklist.md coming, do not use yet
    wav-intake-checklist.md      coming, do not use yet
    service-day-checklist.md
    presenter-test-card.md
    recording-consent.template.md
                                 the consent form for anyone whose voice is recorded
    intake.template.json         one recording's numbers and licence classes (no titles, no words)
    fixtures-manifest.template.json
                                 which test recordings are tune or held-out, truth hashes, look count
    truth-v2.example.jsonl       a made-up truth file with the optional v2 rows
    service-report.example.json  for the voxxa team: the shape of a service report, made-up numbers
    trend.example.csv            for the voxxa team: the shape of the table of services, made-up numbers
    agent-settings.example.md    agent permissions for church setup
    lab/pyproject.template.toml  optional private lab for recordings and evaluation
    incident.template.md         a draft: a one-paragraph incident note, numbers and labels only
    minder-role-card.md          the minder's one-page card for WorshipTools Presenter; a card for FreeShow comes later
    repertoire-inventory.template.csv
                                 a draft: columns for the song inventory before a migration
    rota.template.csv            eight placeholder Sundays, "Name 1" to "Name 3"; rules in rota.README.md beside it
  prompts/01-…08-…md             what an agent runs, in order (05 and 08: coming, do not use yet)
  skills/<name>/SKILL.md         five skills that wrap the prompts (practice session and recording intake: coming)
```

## Install the skills

Copy each folder under `kit/skills/` into the project's `.claude/skills/` (a checkout of the voxxa repository on
the booth PC) or into the user's skills folder. In PowerShell, from the repository root:

```powershell
New-Item -ItemType Directory -Force .claude\skills | Out-Null
Copy-Item -Recurse -Force kit\skills\* .claude\skills\
```

Leave out `voxxa-practice-session` and `voxxa-wav-intake`: they are coming.

Use `main`, not the tag `kit-v0.1.0`, which is an old kit. Write the commit you used in `church-profile.json`
(`kit_version`). From the next kit tag on, use a **tagged** kit, not whatever is on `main` that day.

## The master layout in one paragraph

voxxa does not read `layout.json` yet. Today it is a written agreement for the people in the booth; what follows is
what it will do.

`layout.json` says **what** should happen in this church's services: which graphics exist (logo, welcome,
prayer card, giving), which spoken phrases suggest them ("let us pray" → prayer card), which modes each
trigger uses (voxxa does it / voxxa suggests / off), and which hotkeys the operator uses. It never says
**how**: the binding profile for the church's presentation app does that (a key press, an API call, or a
sentence to the operator). The weekly service plan lists the items in order and can only make voxxa *more*
cautious than the layout. Change presentation app → change one field (a graphic with no mapping for the new app
becomes a reminder to the operator, `hint`). Command lines started from a layout are
not supported (a safety rule).

## Versioning

The kit gets tags `kit-vMAJOR.MINOR.PATCH` in the voxxa repository, from its first release on. MAJOR: a template's format changes
(`layout_version`, `service` format). MINOR: new prompts, templates or skills. PATCH: wording. The church
folder records the kit version it came from in `church-profile.json` (`kit_version`). Templates are never
applied over a church's files automatically.

**Upgrading a church folder to a new kit tag.** Every kit release has upgrade notes (below). To upgrade:

1. Read the upgrade notes of every tag after the church's `kit_version`, up to the new tag.
2. `git checkout kit-v<new>` in the repository checkout on the booth PC; copy the skills again ("Install the
   skills" above).
3. Copy only the templates the notes name into `<church_root>`, and carry the church's own values across by hand.
   Never copy a template over a church file that holds the church's answers.
4. Set `kit_version` in `church-profile.json` to the new tag.

### Upgrade notes

- None yet. The tag `kit-v0.1.0` is older than this kit: do not use it.

### Keeping the tools current

- **voxxa itself** updates through its signed updater, and only when a person presses **Check for updates**. The program
  refuses an update only while it is listening; it does not look at the day or the clock. So people keep the rule of the
  [weekly page](../docs/playbooks/week-by-week.md): update on a Monday, Tuesday or Wednesday, never between Friday evening
  and Sunday afternoon.
- **ffmpeg** (the sound check): `winget upgrade --id Gyan.FFmpeg -e`.
- **uv** (only for the optional private lab): version 0.13.10 or newer. Install it with
  `winget install --id astral-sh.uv -e`, update it with `winget upgrade --id astral-sh.uv -e`.

## Tools and when they arrive

None of these is in a download today. Do not look for them, and never put a local or test build on a church's booth
PC. They will ship as one signed zip beside the installer, with the version number of the app.

| Tool | Is it there? | What it does | Today instead |
|---|---|---|---|
| `songcheck.py` | coming | checks `songs\*.txt` against `songs.csv` and the licence rules | `templates/church-setup-checklist.md` § 4, by hand |
| `kit_check.py` | coming | refuses lyrics, media and private strings in files before they become public | never copy church files into the repository. The repository has its own guard, `scripts/ci/check_no_lyrics.py` |
| `voxxad` | in the source, in no download | runs voxxa without a window; in shadow mode it moves nothing and writes a session log | build it: [the notes](../docs/releases/voxxad-cli-preview.md) |
| `voxxad --learn`, `voxxad --confirm` | coming | turn a rehearsal's log into practice memory; confirm a song | `voxxad` writes a practice file by itself in each session with sound from a device, so on every shadow Sunday: [framework files](../docs/framework-files.md). Nobody confirms a song yet |
| `voxxad --check-layout` | coming | checks `layout.json` and service plans | `prompts/03-layout.md`, by hand |
| `voxxa-eval` | in the source, in no download | scores a recording (model Tiny) or a log of voxxa's moves against tapped truth, numbers only | build it with `voxxad` |
