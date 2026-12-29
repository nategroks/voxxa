#!/usr/bin/env python3
"""Fail if a part of the code has more lines than its budget.

Unit: tokei "code" lines (no blanks, no comments). CSS/JS embedded in an HTML file
(tokei "blobs") is added to that HTML file's count, so moving GUI code inline does not
hide it.
Usage: tokei must be on PATH. Run from the repo root.
"""
import json
import subprocess
import sys

RUST = "src-tauri/src/"
GUI_PATHS = ["src", "index.html", "stage.html"]
GUI_LANGS = ["JavaScript", "HTML", "CSS"]
PER_DRIVER_LIMIT = 400
FREESHOW_LIMIT = 410  # the one driver that reads the app back after each move


def per_file(paths, langs):
    """{normalised path: tokei code lines} for the given paths and languages."""
    out = subprocess.run(["tokei", "-o", "json", *paths], check=True, capture_output=True, text=True).stdout
    data = json.loads(out)
    files = {}
    for lang in langs:
        for report in data.get(lang, {}).get("reports", []):
            name = report["name"].replace("\\", "/")
            name = name[2:] if name.startswith("./") else name
            stats = report["stats"]
            code = stats["code"] + sum(b["code"] for b in stats.get("blobs", {}).values())
            files[name] = files.get(name, 0) + code
    return files


rust = per_file([RUST], ["Rust"])
gui = per_file(GUI_PATHS, GUI_LANGS)


def total(prefixes):
    return sum(n for f, n in rust.items() if any(f.startswith(RUST + p) for p in prefixes))


# Each part has a cap of its own, so growth shows where it happens. A change may lower a cap. Raising one, or adding a row, is a
# decision to ask for, not a way to make a red check green. What each row holds stands beside its lines.
pace = total(["aligner/evidence/reader/pace.rs"])  # how long each step of a song took, and when the next slide is due by it
reader = total(["aligner/evidence/reader"]) - pace  # the rules that read whole windows, and what earlier days say comes next
evidence = total(["aligner/evidence/"]) - reader - pace  # how sure the follower is: section labels, repeats, word scores
onset = total(["aligner/onset/"])  # a row before its code: the start of a sung phrase
conductor = total(["aligner/"]) - evidence - reader - pace - onset
hotkeys = total(["presenters/hotkeys.rs"])  # keys for the operator, no driver, so not in the presenters' row
presenters = total(["presenters/"]) - hotkeys
importers = total(["importers/", "planning_center/"])
voxxad = total(["cli/voxxad/"])  # the tool without a window; the listening loop it shares with the app counts elsewhere
gpu = total(["transcription/gpu.rs"])  # which models the graphics card runs, and the way back to the processor
cards = total(["transcription/cards.rs"])  # what the window says of this PC's graphics card, and the way to its driver
card_listener = total(["transcription/helper.rs", "transcription/fallback.rs"])  # the listener on the graphics card, a process of its own, and what follows when it fails
recognizer = total(["transcription/", "vad/"]) - gpu - cards - card_listener  # Whisper, its window of sound and the speech detector
voxxa_eval = total(["cli/voxxa-eval/"])  # scores a run against the truth
simple = sum(n for f, n in gui.items() if f.startswith("src/simple/"))  # Simple mode; the pages below stand beside it, so the GUI row does not count them
health = sum(n for f, n in gui.items() if f.startswith("src/health/"))  # the health check page
run = sum(n for f, n in gui.items() if f.startswith("src/run/"))  # the Run card: what is on now, what comes next, STOP, Next, Back one
discovery = total(["discovery/"])  # finds a slides app by its process
updater = total(["updater/"])  # updates that the operator starts
wiring = total(["dispatch.rs", "listen.rs", "http_api/", "commands/"])  # the code that joins the parts: the listening loop, the sends, the commands and the local HTTP API
input_chain = total(["input/"])  # the sound before the recogniser: filter, gain, level and hum
position = total(["position/"])  # where the slides app is, asked or read back
readiness = total(["readiness/"])  # heartbeats, the watchdog, the check before a service
session = total(["session/"])  # the log of one session, the same for the app and voxxad
service_report = total(["cli/voxxa-eval/report.rs"])  # the report after a service
setsource = total(["setsource/"])  # songs and slides as FreeShow holds them
flags_rust = total(["flags.rs"])  # notices at the top right: their words
flags_gui = sum(n for f, n in gui.items() if f.startswith("src/flags/"))  # notices at the top right: the layer that shows them
console = sum(n for f, n in gui.items() if f.startswith("src/console/"))  # the console in Advanced mode
setup = sum(n for f, n in gui.items() if f.startswith("src/setup/"))  # the first-run guide
setup_look = sum(per_file(["src-tauri/installer/look"], ["C"]).values())  # the plugin that paints the setup file's pages
gate = total(["gate/"])  # one rule for every way to start listening
practice = total(["practice/"])  # the songs that were sung: their files, how today's slides find them, the learner
rehearsal = total(["rehearsal.rs"])  # voxxa listens and learns, and no slide moves
rest = (
    sum(rust.values())
    - conductor
    - evidence
    - reader
    - pace
    - onset
    - presenters
    - hotkeys
    - importers
    - voxxad
    - recognizer
    - gpu
    - cards
    - card_listener
    - voxxa_eval
    - discovery
    - updater
    - wiring
    - input_chain
    - position
    - readiness
    - session
    - setsource
    - flags_rust
    - gate
    - practice
    - rehearsal
)

checks = [
    ("conductor (aligner/)", conductor, 1212),
    ("conductor evidence (aligner/evidence/)", evidence, 500),
    ("reader (src-tauri/src/aligner/evidence/reader.rs and reader/)", reader, 611),
    ("pace (src-tauri/src/aligner/evidence/reader/pace.rs)", pace, 129),
    ("presenters/ total", presenters, 1962),
    ("hotkeys (src-tauri/src/presenters/hotkeys.rs)", hotkeys, 174),
    ("importers/ + planning_center/", importers, 1600),
    ("everything else in src-tauri/src", rest, 915),
    ("wiring (dispatch.rs, listen.rs, http_api/, commands/)", wiring, 1465),
    ("discovery (src/discovery/)", discovery, 250),
    ("updater (src/updater/)", updater, 150),
    ("voxxad binary (src/cli/voxxad/)", voxxad, 615),
    ("recognizer (transcription/ + recognizer code + vad/)", recognizer, 927),
    ("graphics card (src-tauri/src/transcription/gpu.rs)", gpu, 169),
    ("the card's page (src-tauri/src/transcription/cards.rs)", cards, 173),
    ("card listener (src-tauri/src/transcription/helper.rs, fallback.rs)", card_listener, 384),
    ("voxxa-eval (src/cli/voxxa-eval/)", voxxa_eval - service_report, 600),
    ("service report (src-tauri/src/cli/voxxa-eval/report.rs)", service_report, 720),
    ("readiness (src-tauri/src/readiness/)", readiness, 1308),
    ("session log (src-tauri/src/session/)", session, 570),
    ("set source (src-tauri/src/setsource/)", setsource, 662),
    ("flags (src-tauri/src/flags.rs)", flags_rust, 130),
    ("start gate (src-tauri/src/gate/)", gate, 420),
    ("practice (src-tauri/src/practice/)", practice, 443),
    ("rehearsal (src-tauri/src/rehearsal.rs)", rehearsal, 210),
    ("onset (src-tauri/src/aligner/onset/)", onset, 750),
    ("input chain (src-tauri/src/input/)", input_chain, 600),
    ("position (src-tauri/src/position/)", position, 900),
    ("GUI (src/, index.html, stage.html)", sum(gui.values()) - simple - health - run - flags_gui - console - setup, 3600),
    ("Simple mode (src/simple/*)", simple, 600),
    ("health check (src/health/)", health, 450),
    ("Run card (src/run/)", run, 350),
    ("flags (src/flags/)", flags_gui, 200),
    ("console (src/console/)", console, 180),
    ("set-up (src/setup/)", setup, 680),
    ("setup's look (src-tauri/installer/look/)", setup_look, 513),
]
for f, n in sorted(rust.items()):
    if f.startswith(RUST + "presenters/") and not f.endswith(("/mod.rs", "/hotkeys.rs")):
        limit = FREESHOW_LIMIT if f.endswith("/freeshow.rs") else PER_DRIVER_LIMIT
        checks.append((f"driver {f[len(RUST):]}", n, limit))

failed = False
for label, n, limit in checks:
    over = n > limit
    failed |= over
    print(f"{'OVER' if over else 'OK  '} {label}: {n} / {limit}")

with open("package.json", encoding="utf-8") as fh:
    runtime_deps = json.load(fh).get("dependencies", {})
if runtime_deps:
    failed = True
    print(f"OVER runtime npm dependencies: {sorted(runtime_deps)} (the GUI must have none)")
else:
    print("OK   runtime npm dependencies: none")

sys.exit(1 if failed else 0)
