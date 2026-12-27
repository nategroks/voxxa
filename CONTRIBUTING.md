# Contributing to voxxa

voxxa is GPL-3.0-or-later. Every commit that you contribute must carry a `Signed-off-by: Your Name <you@example.com>` line (`git commit -s`), which certifies the Developer Certificate of Origin in `DCO`. Commits from before this rule have none, and neither has the maintainers' own commit that brought in this version. Keep changes small and complete: the smallest diff that fully solves the issue, with one test for any new branch, loop or parser. For a change to how voxxa is built up, open an issue first and say what you want to change and why.

Found a security hole? Do not open an issue: see [SECURITY.md](SECURITY.md).

## Code layout

- `src-tauri/`: Rust backend: audio capture (cpal), VAD, Whisper (whisper-rs), the conductor (`aligner/`), presenter drivers, setlist importers.
- `src/`, `index.html`, `stage.html`: the frontend, vanilla HTML/CSS/JS with Tauri IPC and no runtime npm dependencies.
- Voice models: voxxa downloads the one you choose into the user data directory (for example `~/.local/share/voxxa/models/` on Linux).

## Run the tests

You need Node 22, Rust 1.90 or later, Python 3.9 or later, and [tokei](https://github.com/XAMPPRocky/tokei) for the line budgets. The Rust build also needs CMake, a C++ compiler and LLVM: see [the list of build tools](docs/releases/voxxad-cli-preview.md#build-from-source), which also says which LLVM is too new on Windows. On Windows, run these commands in Git Bash, and keep the folder's path short. Build the window first: the Rust build puts `dist/` into the program and stops without it.

```bash
npm ci && npm run build
npm run test:gui                                          # the window's logic and the docs
npm run test:gui:e2e                                      # the whole window in a headless browser, with a mock backend
(cd src-tauri && cargo test --locked --features cli)      # the backend
python scripts/ci/check_no_lyrics.py && python scripts/loc_budget.py
```

One test, `the_canary_replays_the_spoken_prayer_within_budget`, runs the real speech model against the clock. It skips itself when the Whisper Tiny model is not installed. With the model it needs a quiet computer: if it fails while something else is running, close that and run it alone, with `cargo test --locked --features cli --test readiness the_canary` in `src-tauri`.

No test needs a microphone, a church or a slides app. A test uses made-up words, never the words of a song or anything a person said: `fixtures/README.md` says how.

### Presenter drivers

Slide control is abstracted behind the `PresentationController` trait in
`src-tauri/src/presenters/`. Each concrete driver implements the same
async surface (`next_slide`, `prev_slide`, `blank`, `goto_slide`,
`current_state`) and declares what it supports through `Capabilities`.
The drivers are:

- `keystroke`: universal arrow-key sender, with per-app key profiles
  (ProPresenter, EasyWorship, OpenLP, MediaShout, SongShow Plus,
  PowerPoint, Keynote, VideoPsalm, WorshipTools Presenter, Proclaim,
  FreeShow). Works against any app that has focus.
- `propresenter7_rest`: official HTTP REST API for ProPresenter 7.9+
  (default port 1025, configurable in ProPresenter → Settings → Network).
- `propresenter7_ws`: WebSocket remote for ProPresenter 7.0–7.8, and ProPresenter 6.
- `freeshow`, `openlp_v2`, `opensong`: the network APIs of those apps. `openlp_v2` and `opensong` are not ready for a service.

Pick and configure the active driver in **Settings → Presentation App**.
Integration details for each app are in `docs/INTEGRATIONS.md`.
