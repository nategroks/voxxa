# Fixtures

Recorded sessions with the right answers beside them. `voxxa-eval` uses them to score how well voxxa follows.

```
fixtures/
  baseline.json              the thresholds: CI fails when a score is worse
  recordings/<name>/         one fixture per folder:
    setlist.json             the songs voxxad follows (--setlist format)
    truth.jsonl              what the operator did, and when
    session.jsonl            a recorded voxxad session log (Whisper Tiny)
  tools/record-session.ps1   record the desk's sound and the slide changes
  tools/tap-truth.ps1        slide changes for an audio.wav that you have
  SOURCES.md                 what each fixture was made from
  private/<name>/            your own fixtures, on your own PC only
                             (never committed; "Private fixtures" below)
```

`fixtures/` commits no audio.

## Made-up words

The sample songs are "Song A" to "Song E". A script draws their words, their lines and their repeats from one fixed number,
by a rule: `scripts/fixtures/made_up_songs.py`. Run it, and it checks that every set here and every file in `examples/`
holds exactly what the rule draws; `--write` writes them again. No song was changed to
make them. Set by hand are only the numbers of slides and lines, the shape of the one chorus (a call and its answer) and
the apostrophe before one word.

A log here keeps the times of a recording in which a computer voice read other texts. Its words are the sample songs' words
at those times, and drawn talk. The maintainers make these logs, from recordings of a computer voice only. Never do that with
a licensed song, or with anything a person sang or said: those stay outside every repository, with other words or not. Do not
swap the words of a real text one by one either: the lengths and the repeats of the words give the text away.

Two spoken prayers, written for voxxa and read by a computer voice, are committed for the tests that need sound:
`prayer.wav` and `prayer-second-voice.wav` in `src-tauri/tests/fixtures/voxxad/`.

`scripts/ci/check_no_lyrics.py` fails in CI when it finds a new song, set or log that is not on its list of files with
made-up words. It cannot tell a real song from a made-up one: read what you add.

## Running the eval

From the repository root (Windows, macOS or Linux):

```sh
cargo build --manifest-path src-tauri/Cargo.toml --features cli --bin voxxad --bin voxxa-eval
cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxa-eval                                       # replay, as CI does
cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxa-eval -- --full fixtures/private/my-song    # Whisper Tiny on your own recording
```

Both tools need the `cli` feature. It is off by default, so the installers leave the tools out. The tests that run them
need it too: `cargo test --manifest-path src-tauri/Cargo.toml --features cli`.

`voxxa-eval` runs the `voxxad` built beside it on every folder in `fixtures/recordings`, or on the folders you name. It
reads the `action` lines that `voxxad` prints, scores them against `truth.jsonl`, and prints one table row per fixture and
a total. It checks each row against `baseline.json`.

- **Replay (the default, and CI):** `voxxad --replay session.jsonl --setlist setlist.json`. It needs no model and no
  audio, and gives the same result on every OS. It runs today's conductor on what the recogniser wrote then, so it measures
  a change to the conductor's logic. It builds the conductor from the settings in the log's first line, not from today's
  defaults: a change to a default in `SmartConfig` or `EvidenceConfig` does not show until the logs are recorded again.
- **Determinism (`src-tauri/tests/replay_determinism.rs`):** every committed log replays to its own `action` lines, byte
  for byte, twice. A pull request that changes what the conductor does turns this test red. Say in it which slides changed
  and why. The maintainers have the recordings and make the new logs. `docs/runbooks/eval-regression.md` tells a wanted
  change from a real regression.
- **Full (`--full`):** `voxxad --stdin-audio audio.wav --setlist setlist.json --shadow --model tiny`, at file speed. It
  needs `ggml-tiny.bin`: download Tiny in the app. The fixtures in `fixtures/recordings` have no audio here, so use it on
  your own ("Private fixtures" below). An `audio.json` beside the setlist is a recipe: a list of WAV files and silences,
  joined into `audio.wav` first. It prints numbers only, never the words it hears. A debug build takes about 2 s per
  second of audio.
- `--record` also saves the session log as the folder's `session.jsonl`. It holds every word heard.
- `--baseline <file>` checks against another thresholds file.
- `--actions <file.jsonl> <fixture dir>` scores an action list in `voxxad`'s output format (a saved
  `voxxad … > actions.jsonl`, or a session log) against the fixture's `truth.jsonl`. It does not run `voxxad`.
- `--truth-from-screen <session.jsonl>` takes the truth from what the operator did in that session: the log's `trace`
  lines of `kind: screen`. It scores the log's own action lines and needs `setlist.json` beside the log. An operator
  presses about 0.5 s late, so every time column prints `n/a`. voxxa writes no such lines yet, so this is ready before
  its logs are.
- Exit status: 0 when no metric is worse than the baseline, 1 when one is (each prints
  `FAIL <row>: <metric> is <value>, baseline needs …`), 2 on an error, such as a missing file, a bad line, or a `voxxad`
  that failed.

**A release build on Windows.** The `cmake` crate builds whisper.cpp for a Windows release without `/O2`, and Whisper then
runs about 3.5 times slower. In Windows PowerShell, from the repository root:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
. .\scripts\dev\msvc-release-flags.ps1   # this window only; `powershell -File` would lose the flags
cargo clean --manifest-path src-tauri/Cargo.toml -p whisper-rs-sys --release   # once: cargo never rebuilds whisper.cpp by itself
cargo build --manifest-path src-tauri/Cargo.toml --release --features cli --bin voxxad --bin voxxa-eval
```

Run the script in every window you build a release from. To check a build, in
Git Bash: `bash scripts/ci/check-msvc-release-flags.sh
src-tauri/target/release` (with `CARGO_TARGET_DIR` set, that folder's
`release`); it prints the two flag lines and fails without `-O2`.

## truth.jsonl

One JSON object per line, in time order. `t_ms` is milliseconds from the
first sample of `audio.wav`, the same timeline as `voxxad`'s `t` at file speed.

```json
{"t_ms":2100,"song":0,"slide":0}
{"t_ms":16100,"song":"Song A","slide":1}
{"t_ms":30400,"blank":true}
{"t_ms":40500,"song":0,"slide":1}
```

- `{"t_ms","song","slide"}`: the operator shows a slide. `song` is the 0-based
  index in `setlist.json` or its exact title; `slide` is the 0-based slide in
  that song (as in `voxxad`'s `goto` lines).
- `{"t_ms","blank":true}`: the operator blanks the screen. The slide row after
  a blank is the unblank (to show the same slide again, repeat its slide row).
- Lines with an `event` key (`record-session.ps1` metadata) are skipped.

## Metrics

Truth row *i* owns the actions with `t` in `[t_i - 1000, t_{i+1} - 1000)`
(the last row owns everything after `t_i - 1000`). So an action may be up
to 1 s early (operators press 200-400 ms late), and a late action matches
until 1 s before the operator's next change; from then on it belongs to the
next row. Every truth row is matched by at most one action: the first `goto`
(for a slide row) or `blank` (for a blank row) in its span that shows the
same thing. There is no "already showing" rule: a row whose slide was
already on screen still needs its own `goto`.

| Column | Definition |
|---|---|
| slides | truth slide rows |
| gotos | `goto` actions |
| hits | gotos that matched a slide row |
| missed | slide rows no goto matched |
| precision | hits / gotos (1.00 when there are no gotos) |
| recall | hits / slides (1.00 when there are no slide rows) |
| median ms, p95 ms | latency of the hits: action `t` minus truth `t_ms`, nearest rank (`-` when there are no hits) |
| false/set | false advances in the fixture (one fixture is one set): a goto or blank that matched no row and is not a double |
| double | a goto to the slide already shown with no blank since, or a blank while blank: the screen would not change (dispatch drops it); any is a regression |
| blank ms | per truth blank: the matched blank's `t` minus `t_ms`; the worst is shown, `miss` if any truth blank had none, `-` if there are none |
| unblank ms | per truth blank followed by a slide row: the first `goto` or `unblank` after `voxxad`'s matched blank, minus that slide row's `t_ms`; worst shown, `miss` when `voxxad` did not blank or never showed anything again |

The total row sums the counts (so its false/set is the sum over all sets)
and computes the ratios, percentiles and worst timings over all fixtures'
actions together. Explicit `unblank` actions count only for unblank timing:
they are never counted as false or double advances, even when one re-shows
lyrics in the middle of a prayer. That is a known gap; the conductor emits
`unblank` rarely.

**The other columns** (they have no thresholds in `baseline.json`) come from one per-row table: for every truth row, the
**signed error** shown − truth in ms, the first `goto` to that row's slide
between the neighbouring rows' times (so a move 2 s early still counts, unlike
the 1 s match window above), or nothing when the slide never came. A **song
start** is a slide row whose previous truth row is not a slide of the same
song: the first row, the row after a blank, a new song. Song performances =
song starts.

| Column | Definition |
|---|---|
| on_time_1500 | share of non-song-start rows with a signed error in [−1000, +1500] ms (`-` with none) |
| tight_300 | share of non-song-start rows with a signed error within ±300 ms (tight on time) |
| early_300, early_1000 | rows (song starts included) shown more than 0.3 s and more than 1.0 s before the truth |
| wrong_per_10_songs | gotos to a slide that is neither the current truth row's nor the next slide row's (a skip of two is one), × 10 / song performances |
| hidden_mid_song | blanks that start while the truth shows a slide and last over 1 s (the screen's blank start and a blank carried out of a truth blank are late starts, not hides; a blank after the last truth row is never one) |
| song_start_median_ms, song_start_p95_ms | the signed error of the song starts, nearest rank |
| wrong_slide_s | seconds the shown slide (by slide id; blank counts) differs from the truth slide, from the first truth row to 10 s after the last, in 50 ms steps |

## baseline.json

`{"<fixture or total>": {"<metric>": <worst accepted value>}}`. Metric names:
`precision`, `recall` (minimums), `median_ms`, `p95_ms`, `false_advances`,
`double_advances`, `blank_ms`, `unblank_ms` (maximums). Every row needs an
entry: a new fixture without thresholds fails, and so does an unknown metric
name. Every metric that has a value in a row needs a threshold there; only a
metric shown as `-` (nothing to measure, such as `unblank_ms` when no slide
follows the blank) may be left out, so dropping a threshold fails instead of
switching its gate off. A `miss` or `-` fails any threshold set for that
metric.

These are thresholds, not the last numbers. They start at the first replay's
values: each latency (median, p95, blank, unblank) is the next multiple of
500 ms strictly above the measured worst (1,500 becomes 2,000; 2,900
becomes 3,000), headroom for hop jitter when a log is re-recorded; counts
and ratios are exact (a ratio with no short decimal form, such as 13/14, is
cut to three decimals: 0.928). Update them:

- **Tighten** in the same commit as a change that improves a metric.
- **Loosen** only with the reason in the commit message (a re-recorded log,
  a new fixture shape), never to make an unexplained regression pass.
- Adding a fixture: run the eval, then add its row and update `total`.
  The rows of the fixtures already there are never loosened. `total` is a
  different measurement once the set changes, so it is set from the new
  set's numbers by the same rule; name each changed total threshold in the
  commit message.

The gate checks the full set; running on a subset changes the total row.

## The current fixtures

A computer voice read all six: speech, not singing, and no music. They test the pipeline and the scoring. They do not say
how well voxxa follows a congregation. A truth row stands at the first word of each part, 100 ms after the part starts.

| Fixture | Shape | What it measures |
|---|---|---|
| `prayer-then-reprise` | 2 s silence, verse 1, 2 s, verse 2, 4 s, a prayer, 2 s, verse 2 again, 4 s; one song of three | blank after a pause, unblank on the reprise, a late move to verse 2 |
| `prayer-without-pause` | 1 s, verse 1, 1 s, verse 2, the prayer straight after, 6 s; truth uses titles, as `record-session.ps1` writes them | blank during a prayer with no pause before it |
| `refrain` | 2 s, verse 1, 1 s, refrain, 1.5 s, verse 2, 1 s, refrain, 1.5 s, verse 3, 1 s, refrain, 4 s; the set has section labels (`sections[].kind`); truth slides 0, 1, 2, 1, 3, 1 | a repeated chorus: one slide shown three times |
| `jump` | 2 s, verse 1, 1.5 s, verse 3, 1.5 s, verse 4, 1.5 s, verse 1 again, 4 s; truth slides 0, 2, 3, 0 | a skipped verse and a return to the first |
| `prayer-before-first-song` | 1 s, the prayer, 2 s, verse 1, the prayer straight after, 1 s, verse 2, 3 s | an opening prayer, and a prayer between two verses |
| `prayer-between-songs` | 2 s, song 1 verses 1 and 2, 1 s, a prayer, 2 s, song 2 verses 1 and 2, 4 s | a prayer after a short breath, then the next song |

## Recording a real fixture

1. Install ffmpeg once: `winget install Gyan.FFmpeg`
2. Find the input name: `.\fixtures\tools\record-session.ps1 -List`
   Use the desk feed or the USB audio interface, not the PC microphone.
3. Record:
   ```powershell
   .\fixtures\tools\record-session.ps1 -Device "<name from step 2>" `
       -Name my-song -Song "Song A" -OutDir fixtures\private
   ```
4. Watch the slides. Press **Enter** the moment each slide changes.
   `n` + Enter starts the next song (you type its title), `q` + Enter stops.
5. Correct `truth.jsonl` by hand:
   - add the first slide row: the script records only changes and puts the
     first song only on its `start` event line, which the eval skips, so the
     slide on screen when recording started has no row. Without it every
     real recording scores a false advance on its first slide. Add
     `{"t_ms":<when it went up>,"song":"Song A","slide":0}`
     (`0` if it was already up);
   - add a `{"t_ms":…,"blank":true}` row for each blank: the script has no
     blank key.
6. Write the recording's `setlist.json` in the format `voxxad --setlist`
   reads (`{"setlist":[{"title":…,"slides":[{"id":0,"text":…}]}]}`, as in
   `recordings/prayer-then-reprise/setlist.json`), with the slides as they
   were shown, in order: truth `slide` counts Enter presses.
7. Run `voxxa-eval --full fixtures/private/my-song`. The folder stays on your
   PC: git ignores it. A recording of people never gets a copy in this repository.

The script writes 16 kHz mono 16-bit PCM, the only format `voxxad` reads.
Convert any other recording first:
`ffmpeg -i in.wav -ar 16000 -ac 1 -c:a pcm_s16le audio.wav`.
About 1.9 MB per minute.

DirectShow takes about 1-1.6 s to open the device before ffmpeg records
anything. On stop, the script measures that gap (`audio_offset_ms` on the
start line) and shifts every `t_ms` so 0 is the first audio sample. The
remaining error is human reaction time (~200-400 ms late), which the 1 s
early tolerance above covers.

## Rules

- No song's words in git, in the public domain or not: made-up words only. For a
  new test, write words that never were a song.
- No audio in git: the root `.gitignore` ignores every audio and video type. Speech
  with no song in it can be committed: add it to the media guard's list, then
  `git add -f` it, or its test passes on your PC and fails in CI.
- A church's recordings stay on the church's machine and one encrypted drive. Never
  commit or upload them, and delete them once you have the timing data.
- A session log holds every word heard, prayers and names included. Never commit a
  log of people. `voxxad` writes its logs to `<data dir>/voxxa/sessions`, on Windows
  the roaming `%APPDATA%`, which a domain profile may copy to a server: `--log-dir`
  moves them. `voxxa-eval --full` sends them to a temporary folder instead.

## Private fixtures (licensed songs)

A licensed song, or a church's own, is tested on your own PC, under the church's licence. Its media, audio and lyrics are never committed.

- A licensed fixture lives only in `fixtures/private/<name>/` on your own PC. Git ignores `fixtures/private/` and every audio and video file type (root `.gitignore`).
- Nothing made from a licensed song leaves that PC: no commit, no upload.
- AI agents never open, print, copy or move a licensed fixture or its source media. A person makes the fixture with the steps below.
- Tests use placeholder words, and eval output for a private fixture is numbers only: `voxxa-eval --full` prints the table and its errors name a file, a line number or `voxxad`'s exit status, never the words heard.
- Two checks refuse media in git: `src-tauri/tests/media_guard.rs` and the "media guard" job in `.github/workflows/ci.yml`. Both fail on any tracked audio or video file and anything under `fixtures/private/`; only the two spoken prayers in `src-tauri/tests/fixtures/voxxad/` are allowed, by name.

### Making a private fixture

One folder: `fixtures/private/<name>/`, with `audio.wav`, `setlist.json` and `truth.jsonl` (plus your `slides.txt`). The commands below call it `my-song`. Run everything in Windows PowerShell from the repository root. The source video or recording stays where it is, and nothing made from it leaves the PC.

1. **Once.** Install ffmpeg (`winget install Gyan.FFmpeg`, then open a new PowerShell window). Download the Whisper Tiny model in voxxa (Advanced, then Models, then Tiny; it is saved as `%APPDATA%\voxxa\models\ggml-tiny.bin`). Build the tools:
   ```powershell
   cargo build --manifest-path src-tauri/Cargo.toml --features cli --bin voxxad --bin voxxa-eval
   ```
2. **The folder.**
   ```powershell
   New-Item -ItemType Directory -Force fixtures\private\my-song
   ```
3. **The audio.** Replace `<path>` with the full path of the video or recording and keep the quotes:
   ```powershell
   ffmpeg -i "<path>" -vn -ar 16000 -ac 1 -c:a pcm_s16le fixtures\private\my-song\audio.wav
   ```
   `-vn` drops the picture. The WAV is 16 kHz mono 16-bit, the only format `voxxad` reads (about 1.9 MB per minute).
4. **The setlist**, from the church's own text (licensed, or the church's own song). In Notepad, write the song's slides as Presenter shows them during this recording, in the order they are shown (a chorus sung three times is written three times), with one empty line between slides. Save it as `fixtures\private\my-song\slides.txt` (encoding "UTF-8"). Then paste this into PowerShell:
   ```powershell
   $dir = (Resolve-Path fixtures\private\my-song).Path
   $text = [IO.File]::ReadAllText("$dir\slides.txt") -replace "`r`n", "`n"
   $i = 0
   $slides = @($text -split "`n\s*`n" | ForEach-Object { $_.Trim() } | Where-Object { $_ } |
       ForEach-Object { [ordered]@{ id = $i; text = $_ }; $i++ })
   $setlist = [ordered]@{ setlist = @([ordered]@{ title = "My song"; slides = $slides }) }
   $json = ConvertTo-Json -InputObject $setlist -Depth 5
   [IO.File]::WriteAllText("$dir\setlist.json", $json, [Text.UTF8Encoding]::new($false))
   "setlist.json: $($slides.Count) slides"
   ```
   It prints only the number of slides. It writes the file without a byte-order mark: `Set-Content -Encoding utf8` or `Out-File` in Windows PowerShell 5.1 would add one, and `voxxa-eval` then stops with "not a setlist (Syntax error at line 1, column 1)". Slides are numbered from 0 in the order of `slides.txt`.
5. **The truth** (when each slide went up). Play the WAV and press Enter at each slide change:
   ```powershell
   powershell -ExecutionPolicy Bypass -File fixtures\tools\tap-truth.ps1 -Wav fixtures\private\my-song\audio.wav
   ```
   The WAV plays on the default speakers (use headphones if the sanctuary is in use). Press **Enter** when the first slide's words begin (that is slide 0, so the first slide gets its row; `record-session.ps1` cannot do this), then **Enter** each time the next slide's words begin. **A number** + Enter marks that slide (a slide out of order), **b** + Enter a blank screen, **n** + Enter the next song (not needed for one song), **q** + Enter stops. It writes `truth.jsonl` next to the WAV and refuses to overwrite one. A key press lands about 200-400 ms late; the eval accepts an action up to 1 s early.

   By hand instead: play the WAV in any player, note when each slide's words begin, and write one line per slide in Notepad, in time order (the format is § truth.jsonl above; `t_ms` is milliseconds from the start of `audio.wav`, `song` is 0, `slide` counts the paragraphs of `slides.txt` from 0). Save it as `fixtures\private\my-song\truth.jsonl`, encoding "UTF-8" (not "UTF-8 with BOM"):
   ```json
   {"t_ms":4200,"song":0,"slide":0}
   {"t_ms":19850,"song":0,"slide":1}
   ```
6. **Check the setup** with the spoken prayer that is in the repository (nothing private; nothing is moved or sent):
   ```powershell
   cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxad -- --setlist src-tauri/tests/fixtures/voxxad/three-songs-setlist.json --stdin-audio src-tauri/tests/fixtures/voxxad/prayer.wav --shadow --model tiny --log-dir "$env:TEMP\voxxad-check" 2>$null | Select-Object -Last 1
   ```
   It shows one line. With `"reason":"end_of_audio"` in it, the model and `voxxad` work. An `"error"` line says what is wrong: most often the model is missing (step 1). No line at all means that the tools are not built (step 1).
7. **Run the eval:**
   ```powershell
   cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxa-eval -- --full fixtures/private/my-song
   ```
   It takes about 2 s per second of audio and prints `mode: full (Whisper Tiny)`, a table with the rows `my-song` and `total`, and `FAIL` lines. The committed `baseline.json` has no thresholds for a private fixture, so the `FAIL` lines and exit code 1 are expected: this run is a report, not a gate. Exit code 2 is an error; it names a file, a line number or `voxxad`'s exit status only. Do not add `--record` (it saves every word heard as `session.jsonl`), and do not run `voxxad` on this audio by hand (its output is the words). If step 6 worked but this run stops with "voxxad failed with exit code: 1", `audio.wav` is missing or is not 16 kHz mono 16-bit: redo step 3.
8. **Before you commit.** `git status --short` must list nothing under `fixtures/private/` and no audio or video file, and the guard must pass:
   ```powershell
   cargo test --manifest-path src-tauri/Cargo.toml --test media_guard
   ```
   Never `git add -f` anything in `fixtures/private/`. The fixture can stay on your PC for later runs; `Remove-Item -Recurse fixtures\private\my-song` deletes it (the source is not in it).
