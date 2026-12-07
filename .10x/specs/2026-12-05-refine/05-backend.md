# 05 · Backend schema: what voxxa stores, and how it changes

**Approved by the founder 2026-12-05 06:17 UTC (FD-01).** **Amendment 1:** 2026-12-05, folds in FD-26 … FD-49; approved by the founder 2026-12-05 20:35 UTC ("Yes to all", `07-founder-decisions.md`).

| | |
|---|---|
| Status | Approved (Pre-Code Gate passed). Approval date: 2026-12-05 06:17 UTC (FD-01) |
| Written | 2026-12-05 by refine-flow-data (Opus), read-only against `C:\dev\voxxa-newton` at main `d73532c` (rc.10) |
| Owns | `E-xx` entities, `API-xx` endpoints, storage versions and migrations, access rules, data classes, and the file and registry facts for the executable rename |
| Cites | `US-xx` (01-prd), `F-xx` (04-app-flow), `S-xx` (03-uiux), `FD-xx` (07-founder-decisions) |

voxxa has no server and no database. Its "backend" is the Rust half of one desktop app, a few files under `%APPDATA%\voxxa`, the WebView2 `localStorage` of the app's window, and the FreeShow files that two prep scripts edit. This doc lists each of those as an entity, gives every command and HTTP route as an endpoint, and says how each stored shape changes without losing data.

## Before you read

- Every claim about code cites `file:line` at main `d73532c`. Paths are relative to `C:\dev\voxxa-newton` unless they start with a drive or `%VAR%`.
- **Booth facts** come from a read-only directory and registry-key listing on 2026-12-05. I did not open any file in those folders.
- **One read was refused.** The permission layer denied a PowerShell read of the installed `voxxa.exe` version resource, the values inside the `Uninstall\Voxxa` key, the shortcut targets, and `HKCU\Software\Voxxa`. Per the brief I did not route around it. The PE fields below come from the build code (`tauri-build`), not from the installed file. T-24 reads them on the booth with the founder present before the rename ships.
- Rules of this lane: I did not read FreeShow's data, open an audio device, start voxxa, call FreeShow, or run cargo or npm. No lyric or heard word appears here.

## Listing the entities

### E-01 Set file

The plan's songs as FreeShow slices them, written when a set is built or refreshed, read at launch (ADR-038).

| Field | Type | Default / constraint | Source |
|---|---|---|---|
| `v` | integer | `1`; any other value is refused with "not a v1 set file" | `src-tauri/src/setsource/mod.rs:235-239` |
| `built_at` | string, RFC 3339 local time | set at build | `setsource/mod.rs:210-220` |
| `presenter` | string | `"freeshow"` | `setsource/mod.rs:210-220` |
| `songs[]` | array, plan order | at least one song | `setsource/mod.rs:210-220` |
| `songs[].title` | string | the plan's title; matched to a FreeShow show by name | `setsource/mod.rs:210-220` |
| `songs[].app` | object or `null` | `null` when FreeShow has no show for the title | `setsource/mod.rs:210-220` |
| `songs[].app.show_id`, `.layout_id` | string | FreeShow ids | `setsource/mod.rs:210-220` |
| `songs[].app.slide_count` | integer | the active layout's length | `setsource/mod.rs:210-220` |
| `songs[].app.fingerprint` | string, SHA-256 hex | over the slices; the check compares it | `setsource/mod.rs:210-220`, `:341-367` |
| `songs[].app.formatted` | boolean | the show carries the formatter's stamp | `setsource/mod.rs:210-220` |
| `songs[].slides[]` | `{app_index: integer, text: string}` | **full slide text** | `setsource/mod.rs:210-220` |
| `songs[].sections` | array | omitted when empty | `src-tauri/src/aligner/mod.rs:44-47` |

- **Location:** `%APPDATA%\voxxa\sets\<YYYY-MM-DD>-<fnv1a>.json` (`setsource/mod.rs:96-98`).
- **Written by:** the app, on build, Refresh, and the re-slice at arming (`setsource/mod.rs:224-231`, `:388-397`, `:409-421`). The write replaces a file of the same name in place; it is not atomic.
- **Read by:** the app at launch: the newest file whose name starts with today's date (`setsource/mod.rs:454-481`). The shadow-Sunday runbook copies it by hand to `%APPDATA%\voxxa\shadow\<date>\set.json`.
- **Kept:** forever. Nothing sweeps the folder (no delete in `setsource/mod.rs`).
- **Class:** licensed content (slide text). Stays on the PC.

### E-02 Session log

One JSON Lines file per Start Songs (ADR-013). The app writes numbers only: no heard words and no slide text (`session/mod.rs:24-33`, ADR-003 amendment 1).

| Field | Type | Notes | Source |
|---|---|---|---|
| `v` | integer | `1` on every line | `src-tauri/src/session/mod.rs:24-33` |
| `t` | integer, ms | since the session started | `session/mod.rs:28-30` |
| `type` | string | `status`, `action`, `error`, `tick`, `speech`, `trace`; `hypothesis` and `window` exist in the format but the app does not write them | `session/mod.rs:36-70` |
| `status.state` / `.info` | string / object | `start` carries mode, presenter, set fingerprint, set file, decoder, log name, version; `stop` carries `passes` and `reason` `stopped` or `device_lost`. T-03 (US-76, FD-02): `presenter_lost` with `{"reason_code": n}`, 1 closed, 2 password, 3 frozen, 4 moved, 5 unreachable, one per loss plus one per change of cause; `presenter_back` with no info; additive, the schema stays v1 (`session::status_into`) | `session/mod.rs:38-45`, `src-tauri/src/commands/mod.rs:266-270`, `:329-333` |
| `action` | `goto {song, slide, global, title}`, `blank`, `unblank` | `title` is the song title, not slide text | `session/mod.rs:72-85` |
| `trace` | object, numbers only | `operator {kind_code, source}` (`source` 0 key, 1 HTTP, 2 screen, 3 the presenter probe's STOP, T-03), `dispatch {result, reason_code}`, `watchdog {reason_code, value, action}` | `commands/mod.rs:421-426`, `session/mod.rs:339` |
| `console` (*new*; T-35) | `verb`, `args`, `outcome` | one line per console command (API-49): the matched verb or `unknown`, the validated argument, 0 ran / 1 refused / 2 failed. Never the typed text. While no session is open the same line goes to `console-YYYYMMDD.jsonl` in this folder, on the same 14-day sweep, and Call for help collects it | T-35 spec § 5 (caf3000) |

- **Location:** `%APPDATA%\voxxa\sessions\session-YYYYMMDD-HHMM[-N].jsonl` (`session/mod.rs:243-246`, `:257-296`). The name is created with `create_new`, so a log is never overwritten (`session/mod.rs:279`).
- **Written by:** the app (one session at a time, `commands/mod.rs:478-485`) and `voxxad` with `--log-dir` (shadow Sunday writes its own folder).
- **Read by:** `voxxa-eval` (scoring), the help bundle (`src-tauri/src/help/mod.rs:87-90` orders logs by name), the check page's pass-time line.
- **Kept:** 14 days; older logs are deleted when a session opens (`session/mod.rs:22-23`, `:217-226`).
- **Class:** operational, no PII. `voxxad` shadow logs also carry `hypothesis` lines (heard words): **licensed content**, kept on the PC, never in a bundle.

### E-03 Presenter form (`voxxa.presenterForm`)

| Field | Type | Notes | Source |
|---|---|---|---|
| `kind` | string | e.g. `free_show` | `src/main.js:1346-1353` |
| `host`, `port`, `username` | string, integer, string | FreeShow default port 5506 (`src-tauri/src/presenters/freeshow.rs:41`) | `main.js:1346-1353` |
| `keystroke_profile` | string or absent | keystroke drivers only | `main.js:1346-1353` |
| `password` | string or absent | **FreeShow API password**, saved only for `free_show` (ADR-032 Decision 8) | `main.js:1352` |

- **Location:** WebView2 `localStorage` of the main window. On disk under `%LOCALAPPDATA%\com.voxxa.app\` (the folder exists on the booth; the `EBWebView` subfolder is WebView2's standard layout, not checked).
- **Class:** secret (the password). Cleartext in the WebView profile today. The help bundle redacts it, because `password` matches `pass` (`help/mod.rs:41-65`).

### E-04 Planning Center pair (`voxxa.pcoForm`)

| Field | Type | Notes | Source |
|---|---|---|---|
| `appId` | string | Planning Center personal access token id | `src/main.js:131`, `:179` |
| `secret` | string | its secret | `main.js:179` |

- **Written:** after `pco_verify` accepts the pair (`main.js:179`). **Removed:** "Forget these" (`main.js:150-154`).
- **Location:** same WebView2 `localStorage` as E-03.
- **Class:** secret. Cleartext today (V22 chose option O3a). The help bundle redacts both (`appid` and `secret` match, `help/mod.rs:41-43`). This doc never prints its value, and no log line carries it.
- **Amendment 1 (FD-18, answered 2026-12-05 20:35 UTC):** Set-up's import reads this pair and never asks for it again (FD-40).
  The one-time pairing (entering and verifying the pair) moves to Settings with T-23, so Set-up only imports; the key and its
  fields stay as they are.

### E-05 Operator preferences (other `voxxa.*` keys)

| Key | Value | Source |
|---|---|---|
| `voxxa.firstLaunchDone` | `1` when the guide finished or was skipped | `src/simple/firstrun.js:8`, `:46` |
| `voxxa.audioDevice` | device name; `""` means the Windows default | `firstrun.js:41`, `main.js:1502` |
| `voxxa.lastModel` | model name, e.g. `Tiny` | `main.js:1047`, `:1065` |
| `voxxa.smartConfig` | the conductor's tuning (`SmartConfig`) | `main.js:1438`, `src-tauri/src/aligner/mod.rs:71-99` |
| `voxxa.language` | language code or `null` | `main.js:1043` |
| `voxxa.httpApi` | port only; the token is never stored | `main.js:1515`, `src-tauri/src/http_api/mod.rs:137-150` |

- **Class:** operational. None is secret. The help bundle includes them (`help/mod.rs:70-84`).

### E-06 Recent setlists (`voxxa.recentSetlists`)

At most 8 entries and about 1 MB, each with **full song text** (`main.js:478-482`, `:496-501`). The help bundle leaves the whole key out (`help/mod.rs:76`). **Class:** licensed content.

### E-07 Watchdog thresholds (`watchdog.json`)

| Field | Type | Default | Booth | Source |
|---|---|---|---|---|
| `gap_ms` | u64 | 2,000 | default | `src-tauri/src/readiness/watchdog.rs:38-39` |
| `stall_ms` | u64 | 20,000 | 30,000 | `watchdog.rs:40-42` |
| `slow_p95_ms` | u32 | 4,000 | 30,000 | `watchdog.rs:43` |
| `p95_window_ms` | u64 | 30,000 | default | `watchdog.rs:44` |
| `sound_no_words_ms` | u64 | 30,000 | default | `watchdog.rs:45` |
| `sound_over_floor_db` | f32 | 10.0 | default | `watchdog.rs:46` |
| `clear_ms` | u64 | 10,000 | 5,000 | `watchdog.rs:47` |
| `tick_ms` | u64 | 500 | default | `watchdog.rs:48` |

- **Location:** `%APPDATA%\voxxa\watchdog.json`, any subset of fields (`watchdog.rs:15-18`, `:53-58`). Booth values: tickets file, FA-126.
- **Read by:** the app at each session start. **Written by:** a person, by hand.
- **Gap:** a file that does not parse is ignored and every default applies, with no message (`watchdog.rs:55-57`). The booth would then run with the tighter defaults without anyone knowing.

### E-08 Model files

`%APPDATA%\voxxa\models\ggml-<name>.bin` (`src-tauri/src/transcription/mod.rs:108-113`; names `:27-34`: tiny, base, small, medium, large-v3-turbo, distil-large-v3). Written by `download_model` (`commands/mod.rs:644-676`), read by `load_model`. Class: public binary.

### E-09 Rehearsal manifests

`%APPDATA%\voxxa\manifests\*.json`: what the last rehearsal ran, frozen (`src-tauri/src/readiness/manifest.rs:1-3`, `:26-41`). Fields: `version`, `model_sha256`, `backend`, `config_fnv1a`, `setlist_fnv1a`, `freeshow_version`, `songs[] {fp, practice_fp, status}`, `canary_actions`, `canary_pass_ms`, `written_at`. Written by `voxxad --check-ready --write-manifest`; read by the check (`readiness/gui.rs:56`). Class: operational.

### E-10 Help bundle

A zip on the Desktop, written only when the operator presses Save (`help/mod.rs:202-215`). It holds the operator settings with secrets redacted and recent setlists left out (`help/mod.rs:70-84`), recent session logs, and `words-last-2-minutes.txt` only when its box stays checked (`help/mod.rs:21`; `src/simple/help.js:6`). Nothing is sent; the operator attaches it to the e-mail draft (`help/mod.rs:220-226`). Class: operational, plus **licensed content** when the words file is included.

### E-11 Runtime state (memory only)

Not stored on disk. Listed because the state machines in 04-app-flow run on it, and because a restart loses it.

| Part | Holds | Source |
|---|---|---|
| `Sent` | last slide sent, song, blank, position-uncertain, HOLD, STOP, watchdog hold and reason. Planned: T-05 deletes the operator HOLD and keeps the watchdog hold; the re-arm (code 4) clears the watchdog hold on Ready, as Resume (code 2) did (T-05 spec § 3.4) | `src-tauri/src/dispatch.rs:14-43` |
| `BuiltSet` | the set of E-01, in memory | `setsource/mod.rs:107-151` |
| `Shared` | heartbeat, last check health, checked-since-stop, Resume flag | `src-tauri/src/readiness/mod.rs:32-40` |
| HTTP API token | generated or typed at each API start | `http_api/mod.rs:137-150` |
| `ARMING` lock, `Sessions` | one start or refresh at a time; one session | `setsource/mod.rs:383`, `commands/mod.rs:461-515` |

### E-12 FreeShow show file (fields the formatter touches)

`<Documents>\FreeShow\Shows\<name>.show`, a JSON pair `[id, show]`. The formatter (`scripts/lab/freeshow_format_songs.py`, W7) changes, on shows with origin `pco` or the one named:

- `show.slides[*]`: lines re-cut to at most `--max-lines` (default 3); label, repeat-mark and filler lines removed; new child slides with fresh 11-character ids (`freeshow_format_songs.py:5-21`, `:79-117`).
- `show.layouts[<active>].slides`: a slide left with no line leaves the layout (`freeshow_format_songs.py:20`).
- `show.meta.voxxaFormat = {v: 1, hash: <sha256 of the slide lines in layout order>}` (`freeshow_format_songs.py:20-21`, `:141`). No stamp means format; an equal hash means skip; another hash means hand-edited since, skip unless `--force`.

Class: licensed content. The script prints counts only, never a title, line or path (`freeshow_format_songs.py:24`).

### E-13 FreeShow index and projects (fields the rotation script touches)

- `%APPDATA%\FreeShow\shows.json`: one entry per show; the formatter keeps names and ids, and timestamps follow the show (`freeshow_format_songs.py:23-24`); the rotation script adds or updates the rotation show's entry.
- `<Documents>\FreeShow\Config\projects.json`: the rotation script adds one item `{id, type: "show"}` right after the anchor section, once (`scripts/lab/freeshow_rotation.py:11-17`, `:71`).
- `<Documents>\FreeShow\Shows\Announcements rotation.show`: one slide per media file; pictures `nextTimer = --seconds` (default 8), videos `nextAfterMedia`, the last slide loops (`freeshow_rotation.py:12-16`, `:231`).

On the booth, the project template "Sunday" (`5170a286461`) holds the rotation show `c14ad932f1e`, set by a one-time configure step (tickets file, 2026-12-04 22:40; that script is in `tmp\`, not in the repo, and I did not read it).

### E-14 FreeShow backups

Before the first write of a run, each script copies every file it touches to `<Documents>\FreeShow-backup-YYYY-MM-DD\<file>.<tag>` (`freeshow_format_songs.py:145-148`; `freeshow_rotation.py:89-93`). Both save atomically through `freeshow_place.save` and refuse while `FreeShow.exe` runs. Nothing deletes old backup folders. Class: licensed content.

### E-15 Install footprint

| Item | Value on the booth (observed) | Comes from |
|---|---|---|
| Program folder | `%LOCALAPPDATA%\Voxxa\` with `voxxa.exe` and `uninstall.exe` | NSIS `MULTIUSER_INSTALLMODE_INSTDIR "${PRODUCTNAME}"` |
| Start menu shortcut | `Voxxa.lnk` | NSIS `CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"` |
| Desktop shortcut | `Voxxa.lnk` | NSIS `CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk"` |
| Uninstall entry | `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Voxxa` (values not read: refused) | NSIS `UNINSTKEY` |
| Autostart | none: no voxxa value under `HKCU\...\Run` | — |
| WebView2 data | `%LOCALAPPDATA%\com.voxxa.app\` | `identifier`, `src-tauri/tauri.conf.json:5` |
| App data | `%APPDATA%\voxxa\` | code literal `"voxxa"` (`readiness/gui.rs:184-185`, `transcription/mod.rs:109-112`) |

NSIS facts come from the Tauri CLI 2.10.1 template compiled into `node_modules/@tauri-apps/cli-win32-x64-msvc/cli.win32-x64-msvc.node` (read with a string search; version from `node_modules/@tauri-apps/cli/package.json:3`).

### E-16 Service day record (new; T-21)

One small file per service day that indexes the day's session logs (02 door D5, ADR-013 amendment 3). It holds no text.

| Field | Type | Notes |
|---|---|---|
| `v` | integer | `1` |
| `date` | string | `YYYY-MM-DD`, local time |
| `set_file` | string | the E-01 file name in use that day |
| `sessions` | array of strings | E-02 file names, in start order |
| `totals` | object, numbers only | moves, holds, stops, refused moves |

- **Location:** `%APPDATA%\voxxa\services\<YYYY-MM-DD>.json` (proposed path, 02).
- **Written by:** the app at each Stop, through a temp name and a rename. **Read by:** "Past services" (US-45) and `voxxa-eval --service-report`.
- **Kept:** as long as the session logs it names. Writing it never changes or deletes a session file.
- **Access:** the app writes; the app and `voxxa-eval` read. **Class:** operational, no PII.

### E-17 Hold state across a restart (new; T-20, FD-12)

| Field | Type | Notes |
|---|---|---|
| `holding` | boolean | the operator's HOLD. Amendment 1: T-05 deletes the operator-HOLD machine (FD-33; T-05 spec § 3.4, cb31b5a), so no surface sets it any more. T-20 spec drops the field or replaces it with Manual; the watchdog hold is not an operator state and is not stored here |
| `stopped` | boolean | STOP FOLLOWING |
| `at` | string | ISO time of the last change |

- **Location:** `%APPDATA%\voxxa\hold.json` (proposed path, 02).
- **Written by:** the app on each STOP or Manual change. **Read by:** the app at launch (T-20's spec decides how old a file may be and still count).
- **Access:** the app only. **Class:** operational, no PII.

### E-18 GUI storage version and the Detection key (new; T-22, T-08)

| Key | Type | Notes |
|---|---|---|
| `voxxa.storageVersion` | integer | `1`. Read before E-03 … E-06, so a broken or older value gets a per-key fallback instead of reading as "never set" (US-46) |
| `voxxa.detectionOpen` | `"1"` or absent | whether S-01's Detection disclosure is open (03 Phase 1 block) |

- **Location:** WebView2 `localStorage`, profile `%LOCALAPPDATA%\com.voxxa.app\`. **Access:** the GUI only. **Class:** preference, no PII.

## Drawing the relationships

```mermaid
erDiagram
    SET_FILE ||--|{ SET_SONG : "holds, plan order"
    SET_SONG ||--o{ SET_SLIDE : "sliced into"
    SET_SONG }o--o| FREESHOW_SHOW : "title matches name, show_id"
    FREESHOW_SHOW ||--|{ FREESHOW_SLIDE : "active layout"
    FREESHOW_SHOW ||--o| FORMAT_STAMP : "meta.voxxaFormat"
    SHOWS_INDEX ||--o{ FREESHOW_SHOW : "indexes"
    FREESHOW_PROJECT ||--o{ PROJECT_ITEM : "plan order"
    PROJECT_ITEM }o--o| FREESHOW_SHOW : "type show"
    PROJECT_TEMPLATE ||--o{ FREESHOW_SHOW : "rotation show first"
    BACKUP }o--|| FREESHOW_SHOW : "copy before a script write"
    SESSION_LOG }o--|| SET_FILE : "start.info set_file and fingerprint"
    SESSION_LOG ||--|{ LOG_LINE : "appends"
    SESSION_LOG }o--o| SESSION_LOG : "resumes (planned v2)"
    MANIFEST }o--|| SET_FILE : "setlist_fnv1a"
    MANIFEST }o--|| MODEL_FILE : "model_sha256"
    WATCHDOG_CONFIG ||--o{ SESSION_LOG : "thresholds in force"
    PRESENTER_FORM ||--|| FREESHOW_API : "host, port, password"
    PCO_PAIR ||--o{ SET_FILE : "plan import gives the order"
    HELP_BUNDLE }o--o{ SESSION_LOG : "includes recent"
```

### Indexing the reads the screens make

voxxa has no query engine. The reads that need to be fast, and how they find their data:

| Read | How it finds the data | Cost |
|---|---|---|
| Today's set at launch | list `sets\`, filter by today's date prefix, take the newest | one directory listing (`setsource/mod.rs:454-466`) |
| A song's FreeShow show | `get_shows` at connect, kept as normalized name → id (`freeshow.rs:92`, `:276-290`) | one request per connect |
| Set freshness | `get_show` per song, compare fingerprints (`setsource/mod.rs:341-367`) | one request per song per check |
| Newest manifest | list `manifests\`, newest `.json` (`readiness/gui.rs:196-205`) | one listing |
| Recent logs for the help bundle | sort names (`help/mod.rs:87-90`) | one listing |

The set folder grows by one file per refresh and nothing sweeps it. At about one set a day it stays small for years. 06 may add a sweep with the logs' 14-day rule; if it does, it must never delete today's newest set.

## Calling the API

### Reading the conventions

- Tauri commands return `Result<T, String>`. The string is the error the page shows. The page prints it in a toast or the status line, so every error string follows the copy rule: what went wrong, then what to do, in the FA-110 first-person voice.
- All commands are local to the app's own WebView. The capability file limits which windows may call them (`src-tauri/capabilities/`, not re-read here).
- **Mutates** says whether the call changes state that outlives the call. **Guard** says what stops a duplicate from doing harm.

### Tauri commands

| ID | Command | Request | Response | Known errors | Mutates | Guard |
|---|---|---|---|---|---|---|
| API-01 | `load_setlist` | `{json?}`; no JSON = today's set from disk | songs | "not a v1 set file" | in-memory set | `ARMING` (`setsource/mod.rs:471-472`) |
| API-02 | `refresh_set_from_freeshow` | none | songs | "No setlist loaded"; "Songs is running, so I kept the set as it was."; "FreeShow isn't answering, so I kept the set as it was." | E-01, in-memory set | `ARMING`; refused while running (`commands/mod.rs:178-184`, `setsource/mod.rs:308-316`) |
| API-03 | `update_slide_text` | song, slide, text | none | "No setlist loaded" | in-memory set | none |
| API-04 | `start_listening` | none | none | "No setlist loaded. Load a setlist first."; "No Whisper model loaded. Download one from the Models tab first."; `REARM_MSG`; "Already running" | E-02 (new file), `Sent`, hotkeys | `ARMING` + `Sessions.begin` (`commands/mod.rs:238-276`, `:478-485`) |
| API-05 | `stop_listening` | none | none | — | E-02 (stop line) | always returns Ok; a second call finds no session to stop (inference from `commands/mod.rs:517-531`) |
| API-06 | `get_status` | none | `StatusInfo` (`commands/mod.rs:25-48`) | — | no | — |
| API-07 | `check_ready` | device, profile, songs | rows, hidden rows, today, pass p95 | string from the probe | `Shared.health`, checked-since-stop; clears a stale HOLD when no session runs | none needed (`readiness/gui.rs:20-80`) |
| API-08 | `release_hotkeys` | none | none | — | hotkeys | idempotent (`presenters/hotkeys.rs:33`) |
| API-09 | `follow` | `stop: bool` | none | — | `Sent` flags | HOLD from the screen is a toggle (code 0): a double press cancels itself (`commands/mod.rs:441-444`) |
| API-10 | `confirm_position` | delta −1, 0, +1 | none | — | `Sent`, count | none (`commands/mod.rs:452-456`) |
| API-11 | `step_manual` | delta | none | driver error | FreeShow output | none: each call is one move by design (`commands/mod.rs:685-700`) |
| API-12 | `blank_manual` | none | none | driver error | FreeShow output | not checked |
| API-13 | `jump_to_song` | song index | none | "No setlist loaded" | FreeShow output | none (`commands/mod.rs:758-771`) |
| API-14 | `connect_presenter` | `ConnectPresenterArgs` | `PresenterInfo` | "Stop following first, then connect." while a session runs and voxxa follows (T-03, `Sent::may_reconnect`), before anything connects; driver error, e.g. the API needs a password | driver; resets the sent slide only (`Sent::reconnect`: `global`, `song`, `blank`); STOP, the automatic holds and the uncertain position stay | `ARMING` first, the refusal before the connect, the reset after the swap (T-03 § 3, the shared reconnect order) |
| API-15 | `disconnect_presenter` | none | none | — | driver | idempotent |
| API-16 | `get_presenter_info` | none | kind, name, connected, capabilities | — | no | — |
| API-17 | `get_presenter_state` | none | slide index, presentation id | "no slide" when the output is clear | no | — (`freeshow.rs:438-447`) |
| API-18, 19 | `list_presenters`, `discover_presenters` | timeout | found apps | — | no | — |
| API-20, 21 | `list_audio_devices`, `select_audio_device` | device name | names / none | — | selected device | idempotent |
| API-22, 23, 24 | `get_model_status`, `download_model`, `load_model` | model name | list / none | "Unknown model: …" (`commands/mod.rs:640`) | E-08, loaded model | download: not checked for a second concurrent call |
| API-25 | `set_language`, `get_language` | code | none / code | — | engine language | idempotent |
| API-26 | `get_smart_config`, `set_smart_config` | `SmartConfig` | config / none | — | conductor config | idempotent |
| API-27 | `parse_song_text`, `parse_song_bytes`, `import_easyworship_db`, `hymnary_search`, `hymnary_fetch` | text, bytes, query, slug | songs | parse or network error | no | — |
| API-28..31 | `pco_verify`, `pco_list_service_types`, `pco_list_plans`, `pco_import_plan` | `app_id`, `secret`, ids | org name, lists, songs | Planning Center HTTP error | no backend state; the page saves E-04 after `pco_verify` | — (`commands/mod.rs:940-972`) |
| API-32 | `toggle_stage_display` | none | visible | — | stage window | toggle (`commands/mod.rs:897-908`) |
| API-33 | `get_http_api_status`, `start_http_api`, `stop_http_api` | port, token? | status / token in force / none | "the API token must be at least 16 characters" | HTTP server | start while running: not checked (`commands/mod.rs:864-891`) |
| API-34 | `help_bundle_preview`, `write_help_bundle`, `open_help_email`, `open_runbook` | include words / name | files / path / none | "Press Call for help again"; "No Desktop folder"; "No help file saved yet" | E-10 | each Save writes a new time-stamped zip (`help/mod.rs:202-226`) |
| API-35 | `get_network_stats`, `generate_diagnostic_report` | — | stats / text | — | no | — |
| API-36 | `check_for_update`, `install_update` | — | update info / none | updater error | installs a new build | not checked |
| API-37 | event `voxxa://flag` (*new*; T-33) | backend → window: `{kind, cause?, text, detail?, action?}` | none | — | no | T-33 spec is the source of truth for the kinds, the dedupe and the payload (FD-26, FD-29, FD-42). The UI lane proposed API-48; that id is `POST /api/v1/listen/stop`, so the integrator assigned API-37. A session start's clear (every flag but a ready verdict) comes on the event `session-started`, which the presenter probe sends as each session begins, before its first ask (T-03 review); Simple mode's status poll no longer fires it |
| API-49 | `log_console` (*new*; T-35) | `verb`, `args`, `outcome` (0 ran, 1 refused, 2 failed) | none | — | E-02 `console` line, or `console-YYYYMMDD.jsonl` while no session is open | one call per line entered; never logs the typed text as free text (FA-114). T-35 spec (v23/rich-page-first, caf3000) is the source of truth for the verbs and the line shape |

### Local HTTP API

Listens on `127.0.0.1` only, port 7575 by default (`http_api/mod.rs:4`, `:6`). Every route needs `Authorization: Bearer <token>`. A request with an `Origin` header, or a `Host` that is not local, gets 403; a wrong token gets 401, compared in constant time (`http_api/mod.rs:153-180`). Success is 204 with no body unless stated; a failure is 500 `{"error": "<reason>"}`.

| ID | Method and path | Does | Response | Mutates | Guard today | Planned |
|---|---|---|---|---|---|---|
| API-40 | `GET /api/v1/state` | reads | 200 `{following, song, slide, position_uncertain, health, t}` (`http_api/mod.rs:118-127`) | no | — | kept and read-only: Companion's button feedback polls it, and a 202 from API-47 tells the caller to read it. It is not a button, so FD-30's four actions still hold (T-04 D-11) |
| API-41 | `POST /api/v1/next` | one move forward | 204 | FreeShow | none | accepts `Idempotency-Key`; a repeat within 10 s returns 204 and moves nothing. A press puts voxxa in Manual (FD-27, FD-43); the Stream Deck's next button (FD-30) |
| API-42 | `POST /api/v1/prev` | one move back | 204 | FreeShow | none | same as API-41; the Stream Deck's previous button |
| API-43 | `POST /api/v1/blank` | blank output | 204 | FreeShow | not checked | a press puts voxxa in Manual; the Stream Deck's blank button (FD-30) |
| API-44 | `POST /api/v1/pause` | HOLD on (code 1) | 204 | `Sent` | idempotent: sets, never toggles | **removed** (T-04): HOLD leaves every surface (FD-33). The route answers 404 and changes no state |
| API-45 | `POST /api/v1/resume` | HOLD off, watchdog hold off (code 2) | 204 | `Sent` | idempotent | **removed** (T-04), as API-44. The way past a watchdog hold is STOP, then Start Listening: the re-arm (code 4) clears it on Ready (T-05) |
| API-46 | `POST /api/v1/panic` | STOP FOLLOWING (code 3) | 204 | `Sent` | idempotent | **removed** (T-04): STOP stays on its button and F20 at the booth (FD-33), and it is not one of the four Stream Deck actions (FD-30). 404, no state change |
| API-47 | `POST /api/v1/listen/start` | starts following | 204 | E-02, `Sent` | `ARMING` + "Already running"; **no check** | a Ready under 60 s old with nothing changed since starts at once; otherwise the window runs the check and voxxa starts on Ready, or replies with the blocking row's sentence on Not ready (04-app-flow F-03, FD-03; confirmed by FD-31 and FD-43). The Stream Deck's start listening button calls it (FD-30). Reply codes (T-04 spec § 3.6, 279e7aa): 204 started (in Manual, re-armed in place); 202 check running, read API-40 later; 409 refused, with the blocking sentence; 503 the window did not begin the check within 5 s |
| API-48 | `POST /api/v1/listen/stop` | Off | 204 | E-02 | idempotent | **removed** (T-04): not one of the four (FD-30). 404, no state change. Off lives in Advanced mode, the console's `off` and the tray (T-35) |

Routes today: `http_api/mod.rs:78-87`. After T-04 the router keeps API-40 … API-43 and API-47; each removed route answers 404
and changes no state, which T-04's router test proves (T-04 spec § 3.10, D-16).

The tray icon (US-18, FD-05, T-32) reads the session state the backend already holds. It adds no route, no command and no stored
data.

### Mapping the lane specs' ids

The Doc Pack's ids are canonical. Where a lane spec proposed a different id, read it as the pack's id below. Lanes keep their spec
text until their next edit; nothing else changes.

| Lane spec (branch, commit) | Lane's id | What it names | Pack's id |
|---|---|---|---|
| T-33 (`v23/rich-page-first`, caf3000) | API-48 | the flag event `voxxa://flag` | **API-37**. API-48 is `POST /api/v1/listen/stop`, which T-04 removes |
| T-33 | S-11 (T-35) | Advanced mode | **S-03** |
| T-33 | S-12 (T-36) | Set-up | **S-06** |
| T-33 | component "Flag" | the top-right flags | **S-11** in 03, and the Flag row of 03's component inventory |
| T-35 (same branch) | S-11 | Advanced mode | **S-03** |
| T-35 | API-49 | `log_console` | **API-49** (kept) |
| T-36 (same branch) | S-12 | Set-up | **S-06** |
| T-05 (`t05/ways-in-through-check`, cb31b5a) | S-03 | today's one-column page (`#simple`), retiring | none of its own: 03 S-03 now names Advanced mode, which replaces that page (FD-41) |
| T-05 | "S-04 Stage strip" (its handoff heading) | the stage window's state label | **S-05**; 03 S-04 is STOP, Manual and the cards |
| T-06 (`t06/no-speech-no-blank`, 84b95ee) | S-03 | the one-column page's no-audio row | as T-05's S-03 |
| T-34 (`refine/t34-one-song`, 9acc8b0) | Q1 … Q13 | its decisions | **FD-46** = Q4, **FD-47** = Q5, **FD-48** = Q6, **FD-49** = Q13, all answered yes 2026-12-05 20:35 UTC. Q1 … Q3 and Q7 … Q12 are orchestrator calls with no FD number |
| Any lane | "08 FD-09 … FD-21", "09 FD-22 … FD-28" | founder rows from the drafts | the same row plus 17 (FD-26 … FD-45) |

T-03 (d087110), T-04 (279e7aa) and T-07 (caf3000) use the pack's ids as they stand.

### Guarding the mutations that matter

| Mutation | Risk if repeated or raced | Guard today | Planned |
|---|---|---|---|
| Start (API-04, API-47) | two sessions, two loops sending moves | `ARMING` lock, then `Sessions.begin` refuses "Already running" and releases on a failed start (`commands/mod.rs:478-485`) | keep; the GUI disables Start while arming; new copy "I'm already following. Press Off first if you want to start again." |
| Refresh (API-02) and the launch load (API-01) | a refresh mid-start swaps the set under the loop | `ARMING`; refused while running | keep; write E-01 atomically (temp name, then rename) |
| Reconnect FreeShow (API-14) | **mid-session reconnect resets `Sent`, which clears HOLD, STOP and the watchdog hold** (`commands/mod.rs:825`) | none | built (T-03): `ARMING` first; refused while a session runs and voxxa follows: "Stop following first, then connect.", before anything connects. In Manual or Off, keep STOP and the automatic holds across the reconnect and reset only the sent slide, after the swap. A lost connection raises the flag (API-37), puts voxxa in Manual, and is logged (FD-02, FD-27, FD-42, US-76, T-03) |
| Next / Prev over HTTP (API-41, API-42) | a Stream Deck retry moves two slides | none | optional `Idempotency-Key` header, remembered for 10 s |
| Save help bundle (API-34) | two zips | each Save makes a new time-stamped file | keep |

## Versioning the stored shapes

The rule (no-vibe-tells rule 20): an upgrade never wipes what the operator stored. A reader that meets a version it does not know keeps the file, falls back, and says so.

| Store | Version marker today | Reader on an unknown or broken shape today | Planned |
|---|---|---|---|
| E-01 set file | `v: 1` | refuses the file (`setsource/mod.rs:239`); launch shows no set | v2 only if a field changes meaning; readers accept v1 and v2; an unknown `v` leaves the file in place and the status says "I couldn't read today's set. Press Refresh from FreeShow." |
| E-02 session log | `v: 1` per line | each consumer decides | v2 adds one optional start-line field, `resumes` (04-app-flow F-07). Additive: v1 readers that ignore unknown fields keep working. I did not verify that `voxxa-eval` ignores unknown fields; 06 adds a test. |
| E-03..E-06 `localStorage` | **none** | `readJsonStorage` swallows parse errors and returns null (`main.js:1440-1456`), so a broken value looks like "never set" and the guide may reopen | add `voxxa.storageVersion = 1`. A startup migration runs steps from the stored version up. A value it cannot parse is copied to `voxxa.<key>.unreadable` before any default replaces it. |
| E-07 `watchdog.json` | none | ignored silently; all defaults apply (`watchdog.rs:55-57`) | keep the file untouched; the check page's tech-lead section shows "watchdog.json can't be read; I'm using the defaults." |
| E-09 manifests | `version` is the app build, not a schema | not checked | add `schema: 1` on the next write; a manifest without it reads as schema 1 |
| E-12 FreeShow stamp | `meta.voxxaFormat.v: 1` | another shape counts as hand-edited and is skipped (`freeshow_format_songs.py:136-141`, self-test `:219-220`) | keep |

### Moving the saved secrets (if 02-trd picks it)

Today E-03's password and E-04's pair sit in cleartext in the WebView profile (option O3a). The booth already keeps another token encrypted with Windows DPAPI (LighthouseSync's Canva token, tickets file 2026-12-03). If 02-trd moves voxxa's secrets the same way (option O3c), migrate them without loss:

1. On the first launch of the new build, read `voxxa.pcoForm` and the `password` in `voxxa.presenterForm`.
2. Write them to `%APPDATA%\voxxa\secrets.dpapi`, encrypted to the current Windows user.
3. Read the file back and decrypt it. Only when the read-back matches, remove the two values from `localStorage`.
4. If any step fails, leave `localStorage` as it was and try again next launch.

"Forget these" then deletes the file entry. The help bundle never includes the file.

## Controlling access

voxxa runs as one Windows user on one PC. There is no other account to keep out, so "access" means which process may read or write each store.

| Store | voxxa app | voxxad | voxxa-eval | FreeShow observer | Formatter | Rotation script | FreeShow | Installer / updater |
|---|---|---|---|---|---|---|---|---|
| E-01 set file | read, write | read (`--setlist`) | read | read (`--set`) | — | — | — | — |
| E-02 session logs | write (own), read (help) | write (`--log-dir`) | read | read (`--log`) | — | — | — | — |
| E-03..E-06 WebView storage | read, write | — | — | — | — | — | — | keeps (profile not touched) |
| E-07 watchdog.json | read | read | — | — | — | — | — | — |
| E-08 models | read, write | read | read | — | — | — | — | — |
| E-09 manifests | read | write | — | — | — | — | — | — |
| E-10 help bundle | write | — | — | — | — | — | — | — |
| E-12 show files | read through FreeShow's API only | — | — | read through the API only | read, write (FreeShow closed) | — | read, write | — |
| E-13 shows.json, projects.json | — | — | — | — | read, write | read, write | read, write | — |
| E-14 backups | — | — | — | — | write | write | — | — |
| E-15 program folder | read | — | — | — | — | — | — | write |

LighthouseSync writes only to Planning Center (tickets file, 2026-12-03 21:40). voxxa never writes FreeShow's files; it talks to FreeShow through the REST API on port 5506 (`freeshow.rs:1`, `:41`).

## Classifying the data

| Class | What | Where | Rule |
|---|---|---|---|
| Licensed content (lyrics) | slide text, recent setlists, shadow `hypothesis` lines, the help bundle's words file, FreeShow shows and their backups | E-01, E-06, E-02 (voxxad only), E-10 (opt-in), E-12..E-14 | stays on the PC. Never in CI, a fixture in the repo, a log line from the app, or a bundle unless the operator keeps the words box checked. |
| Secrets | FreeShow API password, Planning Center pair, HTTP API token | E-03, E-04, E-11 | never logged, never in a bundle (redacted, `help/mod.rs:41-65`), never printed in a doc |
| Church metadata | song titles, plan names | E-01, E-02 `action.title` | stays on the PC; the help bundle carries titles only where the error names them |
| Personal data | none stored. Planning Center plans can name people (the scheduled team); `pco_import_plan` returns songs only (`commands/mod.rs:968-979`); I did not read `PcoClient::import_plan` to confirm it never reads people | — | 06 adds a test that an import returns no person name |
| Operational | thresholds, preferences, manifests, numbers-only logs | E-05, E-07, E-09, E-02 (app) | may go in a help bundle |

## Renaming the executable

The founder asked to change the name "Voxxa" to "voxxa" (2026-12-05 05:05). 02-trd owns the decision and 06 the task. This section gives every place the name comes from, and what each place does on an upgrade.

### Finding every source of the name

| Where the operator sees it | Value today | Set by | Changes if `productName` becomes `voxxa`? |
|---|---|---|---|
| `.exe` file name | `voxxa.exe` (booth listing) | Cargo `[[bin]] name = "voxxa"` (`src-tauri/Cargo.toml:17-19`); no `mainBinaryName` in `tauri.conf.json` | no, already lower case |
| Task Manager name, Properties → File description | "Voxxa" (from build code; installed file not read) | `tauri-build` 2.7.4 sets `FileDescription` = `productName` (`~/.cargo/registry/.../tauri-build-2.7.4/src/lib.rs:833-853`) | yes |
| Properties → Product name | "Voxxa" (same) | `tauri-build` sets `ProductName` = `productName` (same lines) | yes |
| Properties → Company | "voxxa" (inference) | `publisher`, else the identifier's second part (same lines); `tauri.conf.json` has no `publisher` | no |
| Properties → Original filename, Internal name | not set by `tauri-build`; `tauri-winres` 0.3.5 fills its own defaults (`tauri-winres-0.3.5/src/lib.rs:143-171`) | can be set in `[package.metadata.tauri-winres]` in `Cargo.toml` (none today) | no |
| Program folder | `%LOCALAPPDATA%\Voxxa` | NSIS `${PRODUCTNAME}` | yes, see upgrade path |
| Start menu and Desktop shortcut | `Voxxa.lnk` | NSIS `${PRODUCTNAME}.lnk` | yes, see upgrade path |
| Apps & features entry | key `Uninstall\Voxxa`; `DisplayName` = `${PRODUCTNAME}` | NSIS `UNINSTKEY`, `WriteRegStr ... "DisplayName" "${PRODUCTNAME}"` | yes |
| Installer file | `Voxxa_<version>_x64-setup.exe`, `Voxxa_<version>_x64_en-US.msi` | bundler from `productName` (`scripts/release/test_release_scripts.py:18-23`) | yes |
| GitHub release title | "Voxxa vX.Y.Z" | `.github/workflows/build.yml:111` | only if edited |
| winget package | `nategroks.Voxxa` | `scripts/release/test_release_scripts.py:95` | only if edited; a new id would be a new package |
| Main window title | "Voxxa" | `src-tauri/tauri.conf.json:21` | no, set on its own |
| Stage window title | "Voxxa — Stage Display" | `tauri.conf.json:31` | no |
| Tray | "Show Voxxa window", "Quit Voxxa", tooltip "Voxxa" | `src-tauri/src/tray/mod.rs:24`, `:26`, `:35` | no, code strings |
| Help e-mail subject | "Voxxa: call for help" | asserted in `src-tauri/tests/help_bundle.rs:413` | no |
| Log line | "Voxxa started successfully" | `src-tauri/src/lib.rs:181` | no |
| Autostart | none exists | — | — |

Tests and scripts that name the folder or files: `src-tauri/src/presenters/keystroke.rs:425` and `src-tauri/tests/worshiptools.rs:168-169` use `C:\Program Files\Voxxa\voxxa.exe` as a sample path (the guard they test does not depend on the case); `scripts/release/test_release_scripts.py:18-95` names the release assets; the booth's `tmp\rc_install_verified.py:4` reads `%LOCALAPPDATA%\Voxxa\voxxa.exe`. A search of `src-tauri/tests/release_config.rs` and `packaging.rs` found no "Voxxa".

**Correction to the brief:** the installed binary is already `voxxa.exe`, not `Voxxa.exe`. What reads "Voxxa" is the file description and product name in the PE resource (what Task Manager shows), the folder, the shortcuts, and the Apps entry. All of them come from `productName`.

### Tracing the upgrade from an installed "Voxxa"

If the founder sets `productName` to `voxxa` (07 FD-20 recommends it) and leaves `identifier` as `com.voxxa.app`:

1. **Program folder.** The new installer targets `%LOCALAPPDATA%\voxxa`. NTFS treats that as the existing `Voxxa` folder and keeps its old case. Nothing breaks. The folder still reads "Voxxa" in Explorer; leave it.
2. **`voxxa.exe`.** Same name as today, so the rename adds no risk. The W6-12 first-silent-run problem stays, and `rc_install_verified.py` still catches it; its path resolves case-insensitively.
3. **Shortcuts.** `CreateShortcut` over an existing `Voxxa.lnk` reuses the existing file, and NTFS keeps the old name's case, so the Start menu would still say "Voxxa". To show "voxxa", add an NSIS pre-install hook that deletes `$SMPROGRAMS\Voxxa.lnk` and `$DESKTOP\Voxxa.lnk` first. Tauri 2 supports this through `bundle.windows.nsis.installerHooks` with `NSIS_HOOK_PREINSTALL` (`node_modules/@tauri-apps/cli/config.schema.json:3019`). A taskbar pin is its own copy and keeps working (inference, not tested).
4. **Apps & features.** The key `Uninstall\voxxa` is the same key as `Uninstall\Voxxa` (registry names ignore case). The installer rewrites `DisplayName`, so the list shows "voxxa".
5. **WebView2 data and app data.** Both are keyed by `identifier` and the literal `voxxa`, so `localStorage` (the FreeShow password, the Planning Center pair, the first-run flag) and `%APPDATA%\voxxa` survive. **Never change `identifier`:** a new identifier is a new WebView2 profile, and every saved secret and preference would look lost.
6. **Updater.** `latest.json` points at release asset names. Rename the assets and update `scripts/release/updater_manifest.py`'s tests in the same change, so an rc.10 install can still find the next build.
7. **Verify on the booth:** after the install, the Start menu, Desktop and Apps entry read "voxxa"; Task Manager shows "voxxa"; the PCO pair and FreeShow connection are still there; the PE stamp check passes.

Display strings that stay "Voxxa" unless the founder accepts 07 FD-21: the two window titles and the tray strings. They are set in their own places and do not follow `productName`.

## Open questions

Owner: the founder. Each has my recommended answer. Answer them in `07-founder-decisions.md`: 1 is FD-23, 2 is FD-02,
3 is FD-24, 4 is FD-20, 5 is FD-25.

1. **Where do the saved secrets live?** Today the Planning Center pair and the FreeShow API password sit in cleartext in the WebView profile. **Recommend:** move both to a DPAPI-encrypted file under `%APPDATA%\voxxa`, with the verified move above. It needs no new dependency if 02-trd confirms the Windows API is already reachable from the Rust side.
2. **May the operator reconnect FreeShow while following?** Today a reconnect resets the follower and clears STOP. **Recommend:** no. Refuse with "I'm following right now. Press Off, then connect."
3. **Should `/next` and `/prev` take an idempotency key?** **Recommend:** yes, optional, remembered for 10 s. A Stream Deck or pedal that retries must not move two slides.
4. **Does the program folder need to read "voxxa" in Explorer?** **Recommend:** no. Renaming a running app's folder is the riskiest step of the upgrade and the operator never opens it. Change the shortcuts and Apps entry only.
5. **Should old set files be swept?** **Recommend:** yes, with the logs' 14-day rule, never deleting today's newest set.
