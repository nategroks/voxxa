# `voxxad` and `voxxa-eval`: two tools for developers

**Version:** the crate version, 101.2.0.
**How it is distributed:** source only. There is **no installer, no tag and no GitHub release**
for these tools. The church installers (`tauri build`) carry the voxxa app only. The two tools
need the off-by-default `cli` Cargo feature, so `tauri build` never builds them.

## What they are

- **`voxxad`** is voxxa without a window. It runs the GUI's listening loop and
  conductor on a WAV file, on an audio input device, or on a recorded session log (`--replay`).
  It prints one JSON object per line (event schema v1: `status`, `hypothesis`, `action`,
  `error`) and writes everything, recogniser windows included, to a session log.
- **`voxxa-eval`** scores `voxxad` against an operator's ground truth. It covers
  precision, recall, median and p95 latency, false and double advances, and blank and unblank
  timing. It checks the scores against `fixtures/baseline.json`.

## Build from source

Prerequisites: Rust (CI uses 1.99.1; the minimum is 1.90), Node 22, CMake and a C/C++
toolchain for whisper.cpp, and LLVM/libclang for its bindings. On Windows use LLVM 22 or
older: LLVM 23.1.4 produces empty bindings. On
Ubuntu/Debian, also install the packages in the README's "Development" section.

From the repository root (on Windows, in Git Bash):

```sh
npm ci && npm run build                     # the library embeds the GUI's dist/
cargo build --manifest-path src-tauri/Cargo.toml --features cli --bin voxxad --bin voxxa-eval
```

The binaries are in `src-tauri/target/debug/` (`voxxad.exe` and `voxxa-eval.exe` on
Windows). Add `--release` for an optimised build. On Windows, first run
`. .\scripts\dev\msvc-release-flags.ps1` in the same PowerShell window: without it, a release build
compiles whisper.cpp without optimisation and decodes slowly ([RELEASING.md](../RELEASING.md), section 7).

`voxxa-eval` runs the `voxxad` that sits in the same folder, so build both together.

## Speech model

`voxxad` never downloads anything. Install a model in the voxxa app (Models tab), or put the
file in `<data dir>/voxxa/models/`:

| OS | Folder |
|---|---|
| Windows | `%APPDATA%\voxxa\models\` |
| macOS | `~/Library/Application Support/voxxa/models/` |
| Linux | `~/.local/share/voxxa/models/` (or `$XDG_DATA_HOME/voxxa/models/`) |

Whisper Tiny comes from
`https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin` (77,691,713 bytes).
The app checks the SHA-256 of each file that it downloads and throws away a file that differs. It does not
check a file that you put there yourself: compare that one with
[the list](../../src-tauri/src/transcription/models.sha256) before use. `--model tiny|base|…`
picks one; by default `voxxad` uses the smallest model it finds.

## Running it safely

```sh
voxxad --help
voxxad --list-devices
voxxad --setlist today.json --stdin-audio service.wav --shadow                       # a file, nothing sent
voxxad --setlist today.json --device default --shadow --log-dir <a folder of its own>  # live, nothing sent
voxxad --setlist today.json --replay <session.jsonl>                                  # re-run a log
```

- **Start with `--shadow`.** It logs every action it would take and sends none. The default
  presenter is `none`, which also sends nothing.
- **Keystroke presenter: focus the presentation app.** `--presenter keystroke` types
  Next/Previous into whatever window has focus, including the terminal that started
  `voxxad`, where a keystroke can run a command. `voxxad` has no window, so it cannot guard
  focus. Prefer a network presenter (`freeshow` or `propresenter7_rest`, with `--host`
  and `--port`).
- Do not drive the same presentation software from `voxxad` and the voxxa app at once.
- **Audio files** must be 16 kHz mono WAV (16-bit PCM or 32-bit float). `voxxad` does not
  resample. Convert other files first:
  `ffmpeg -i in.wav -ar 16000 -ac 1 -c:a pcm_s16le out.wav`.
- Stop a live run with Ctrl+C. It writes a final `stop` line.
- To let `voxxad` learn from earlier Sundays which slide comes next, see [framework files](../framework-files.md).
- To drive `voxxad` from Bitfocus Companion, see `docs/INTEGRATIONS.md`, "Driving `voxxad`
  from Bitfocus Companion".

## Privacy

- **Session logs** hold every transcript, prayers and spoken names included. They are kept
  for 14 days in `<data dir>/voxxa/sessions/`. On Windows that is the **roaming**
  `%APPDATA%`, which a domain-joined profile may copy to a server. voxxa never
  uploads them. To keep them on the computer, use `--log-dir`, for example
  `--log-dir "%LOCALAPPDATA%\voxxa\sessions"`. Give it a folder of its own: `voxxad` deletes
  `session-*.jsonl` files older than 14 days there. Never commit a log of people:
  `fixtures/README.md` says which logs are in the repository.
- **What was sung** stays: with `--device`, `voxxad` keeps the words of the songs that were sung and when each
  slide was heard, in your church folder and without an end date. No talk and no prayer is in it. See
  [framework files](../framework-files.md).
- **Network:** `--replay` opens no socket; `--shadow` makes no network connection (on Linux/macOS tokio's signal driver creates one local AF_UNIX socketpair). CI checks `--replay` on Linux
  (strace, networking disabled) and Windows (ETW). Without `--shadow`, a network presenter talks to the host and
  port you give it, and that is the only network use. There is no telemetry.

## Evaluating

```sh
cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxa-eval                        # replay, as CI
cargo run --manifest-path src-tauri/Cargo.toml --features cli --bin voxxa-eval -- --full <folder with recordings>/*   # Whisper Tiny
```

`--full` needs recordings that are not in the repository (`fixtures/README.md`, "Made-up words").
`--full` throws away what Whisper prints, because it holds the words it heard. Exit codes: 0 means no metric is worse than the baseline, 1 means one is, 2 means
an error. When the eval goes red, see `docs/runbooks/eval-regression.md`.

## Known limits

- All six fixtures come from a computer voice that speaks; nobody sings. The numbers catch regressions;
  they do not predict accuracy in a church.
- Latency is stream time at file speed. Live, a pass on a processor with 4 cores takes more than 1 s.
- Lyrics stay up for the first 5-7 s of a prayer with no pause before it.
- Small output gaps: a shadow run's start line shows `"presenter": null`, and early errors go
  to stdout only.
- Neither tool is signed, and neither runs as a service. `voxxad` has no remote control:
  start and stop it as a process.
