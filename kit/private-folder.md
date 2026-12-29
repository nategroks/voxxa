# The private church folder

Every church keeps one private folder on its booth PC: `<church_root>`. It holds everything that belongs to
that church. It never leaves the booth PC. This page describes its **layout only**; it contains no church data.

`<church_root>` is `%LOCALAPPDATA%\voxxa-church\`, one church per PC. The optional lab lives in it, in
`<church_root>\lab\`.

Never put `<church_root>` inside a code repository, OneDrive, Dropbox, Google Drive, a network share, the
roaming `%APPDATA%` folder (a domain profile may copy it to a server), voxxa's install folder
`%LOCALAPPDATA%\voxxa\` (Windows folder names ignore case; Explorer may show it with a capital letter) or voxxa's
app-data folder `%LOCALAPPDATA%\com.voxxa.app\`. The default `%LOCALAPPDATA%\voxxa-church\` sits beside those two
folders, never inside them: installing, updating, uninstalling or renaming voxxa never touches it.

The voxxa app keeps its own files outside `<church_root>`, in `%APPDATA%\voxxa\`: its session logs in `sessions\` (kept 14
days; the app's own log holds no heard words) and the voice models in `models\`. With any app it also keeps
every set you loaded there, words included, in `sets\`: nothing deletes them. `%APPDATA%` is the roaming folder: a domain
profile may copy it to a server. The sets under **Recent setlists**, words included, are in voxxa's window storage under
`%LOCALAPPDATA%\com.voxxa.app\`. The uninstaller's box "Delete the application data" removes that last folder and none of
the others: leave it empty on a PC that stays. For a PC that leaves the church see `docs/signing-policy.md`, "Uninstalling".

What the app learns goes into `<church_root>`: a practice file in `practice\` for each service and each rehearsal in which it
heard a song.

`voxxad`, the program without a window for a [shadow Sunday](../docs/playbooks/shadow-sunday.md), writes into `<church_root>` too: a
practice file in `practice\` for each session in which it heard a song from a sound input (a recording that is played to
it adds none), and with `--log-dir` its logs in `sessions\`.

Some rows below are for jobs that are coming (`kit/README.md` "What is there today"): nothing fills them yet.

## Layout

```
<church_root>\
  .ignore                       one line: *   (code-search tools skip this folder)
  README.md                     "Private. Never leaves this PC." and the backup rule
  church-profile.json           intake answers (from templates/church-profile.template.json)
  rota.csv                      the minder rota (from templates/rota.template.csv)                 NAMES, never leaves this PC
  songs\
    <slug>.txt                  one song's words, one slide per paragraph          LYRICS
  songs.csv                     licence register, one row per .txt                 no lyrics
  licences\
    <slug>.md                   where the licence was found, with date and link   no lyrics
  layout.json                   the master layout (from templates/layout.template.json)
  services\
    <yyyy-mm-dd>-<slot>.service.json      weekly service plans, e.g. 2026-12-06-am.service.json
    <yyyy-mm-dd>-<slot>.setlist.json      coming: compiled from the plan                   LYRICS
  practice\
    sung-<yyyy-mm-dd>-<number>.jsonl      what voxxa learned in one service or rehearsal, words of the songs included  LYRICS, PRIVATE
  sessions\
    session-*.jsonl             voxxad --log-dir logs: every word heard, prayers included  PRIVATE, 14-day rotation
  inbox\
    <anything>.wav|.mp3|.m4a|.mp4      recordings as received; deleted after intake
  recordings\
    <yyyy-mm-dd>-<id>\
      audio.wav                 16 kHz mono 16-bit PCM
      source.md                 where it came from, consent reference, retention date (no lyrics)
      setlist.json, truth.jsonl, intake.json   made during intake, then copied into fixtures\ (wav-intake checklist)
      actions.jsonl             a shadow-Sunday replay's would-be moves (prompt 07)               PRIVATE
  fixtures\
    manifest.json               which fixtures are tune vs held-out, truth hashes, look count
                                (from templates/fixtures-manifest.template.json)
    tune\<yyyy-mm-dd>-<id>\      audio.wav, setlist.json, truth.jsonl, intake.json
    heldout\<yyyy-mm-dd>-<id>\   same; chosen by hand once, before any tuning; never re-tuned on
  reports\
    eval-<date>-<commit>.json   numbers only
    review-<date>.md            after-service review (prompt 07), numbers and song positions only
    LICENSED_RUNS.md            one row per local evaluation run: numbers, licence class, credit line
  lab\                          optional uv project for evaluation tools (templates/lab/)
  consent\
    <date>-<name>.pdf           signed recording consent forms (templates/recording-consent.template.md)
  tools\                        (only if a future voxxa version allows programs; empty today)
```

## Rules

1. **Not a git repository.** A refusing hook can be skipped and does not stop someone adding a remote.
2. **Backups:** once a week, make a new dated copy of the folder on one BitLocker-encrypted drive kept at the
   church. Nowhere else. Never use `/MIR`: it copies an accidental delete into the backup.
   ```powershell
   robocopy "<church_root>" "E:\voxxa-backup\<yyyy-mm-dd>" /E /XD sessions inbox
   ```
   - `E:` is the backup drive's letter; `<yyyy-mm-dd>` is today's date, so each week gets its own folder. In
     PowerShell: `"E:\voxxa-backup\$(Get-Date -Format yyyy-MM-dd)"`. robocopy exit codes below 8 mean success.
   - `/XD sessions inbox` leaves out the session logs (every word heard, kept 14 days only) and unprocessed
     recordings, so the backup does not keep them for 8 weeks.
   - Keep the last 8 dated copies; delete the oldest when a ninth is made.
   - Every quarter, check that one copy restores: copy one dated folder to a temporary folder on the booth PC,
     compare the file count with `(Get-ChildItem -Recurse -File <folder>).Count`, then delete the temporary copy.
   - A deleted recording stays in older copies for up to 8 weeks; on a withdrawal of consent, delete it from
     every dated copy too.
3. **BitLocker** on the booth PC if the folder holds any recording.
4. **Retention:** recordings carry a retention date in `source.md`; delete the audio once it is reduced to
   numbers-only fixtures or the date passes. Session logs rotate after 14 days. Practice files stay: what voxxa
   learned about a song is never deleted, also when somebody withdraws consent (section 6 of the consent form says so).
   What is in them: `docs/framework-files.md`.
5. **Talk is private:** any recording kept as a fixture has its talk and prayer spans replaced with silence at
   intake; only the span times are kept. Everyone whose voice is recorded has signed consent on the kit's form,
   `templates/recording-consent.template.md` (a parent or guardian signs for a minor), filed as
   `consent\<date>-<name>.pdf` before the recording is made. On a withdrawal, delete that person's recordings and
   every fixture made from them within 7 days.
6. **Agents** may read only the files a prompt names, and never `songs\*.txt`, `*.setlist.json`, `setlist.json`,
   `truth.jsonl`, `actions.jsonl`, `sessions\*`, `practice\*`, `consent\*`, `reports\*` or `licences\*` contents,
   or any audio. They may list file names, write a new file a prompt names, and run tools that print counts.
7. **Nothing from here is ever committed** to the voxxa repository. The repository helps, but does not know every
   file: its `.gitignore` refuses the songs register, layout, plans, sets, practice files, logs, truth files and the
   usual recording types; its two guards (`src-tauri/tests/media_guard.rs`, `scripts/ci/check_no_lyrics.py`) refuse
   media, songs, sets, logs and practice files by name and by shape. The rota, consent forms, licence notes and
   `songs\*.txt` are refused by nobody. Keep the folder outside the repository.
8. **Secrets** (presentation-app passwords, API tokens) are never stored in this folder.
