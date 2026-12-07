#!/usr/bin/env python3
"""Fail if code exceeds the per-module line budgets of ADR-010 Decision 3, as amended by A8.

Unit: tokei "code" lines (no blanks, no comments). CSS/JS embedded in an HTML file
(tokei "blobs") is added to that HTML file's count, so moving GUI code inline does not
hide it. Budgets can only go down.
Usage: tokei must be on PATH. Run from the repo root.
"""
import json
import subprocess
import sys

RUST = "src-tauri/src/"
GUI_PATHS = ["src", "index.html", "stage.html"]
GUI_LANGS = ["JavaScript", "HTML", "CSS"]
PER_DRIVER_LIMIT = 400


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


# Recorded deviation from ADR-010 Decision 3 (ADR-016, user decision 2026-11-13):
# ADR-009's minimum (section labels, repeat-aware priors, word-token scoring,
# the evidence accumulator) gets its own row for aligner/evidence/ instead of
# raising the conductor row, which stays at 1200 and no longer counts it.
evidence = total(["aligner/evidence/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 Decision 2 and amendment 1,
# founder decision FA-54 2026-11-27, "take the number you need and multiply times
# 3"): the phrase-onset trigger (ADR-030: detector, arm/fire rules, break event)
# gets its own row for aligner/onset/, capped at 750 = the 250-line estimate x 3.
# It is split from the follower row's future scope, so the conductor row keeps
# its 1200 cap and no longer counts it. 0 lines at V7 (the path does not exist
# yet; the code lands with V11, planned in V3b). The review trigger fires when
# the row passes its 250 estimate.
onset = total(["aligner/onset/"])
conductor = total(["aligner/"]) - evidence - onset
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 2, founder answer
# V13A-01 (b) 2026-11-30, FA-54's "x 3"): the operator hotkeys (bind and unbind
# through the global-shortcut plugin, the key-to-command handler and the
# modifier wait; ADR-024 § 6, ADR-034 § 1) get their own row for
# presenters/hotkeys.rs, capped at 174 = the 58 lines measured at V13a x 3.
# The file is not a driver: the presenters row and the per-driver check no
# longer count it, and the presenters cap goes down by the same 58 lines,
# 2000 -> 1942, so its headroom is unchanged (545). The review trigger fires
# when the row passes its 58 estimate.
hotkeys = total(["presenters/hotkeys.rs"])
presenters = total(["presenters/"]) - hotkeys
importers = total(["importers/", "planning_center/"])
# Q7: both CLI tools moved from src/bin/ to src/cli/ so the installers leave
# them out (Cargo.toml, [[bin]] entries); the rows count the same files.
# Recorded deviation from ADR-010 Decision 3 (ADR-013, user decision 2026-11-12):
# the voxxad CLI binary gets its own row instead of raising "everything else".
# The listening loop it shares with the GUI lives in the library and counts in
# "everything else", which stays at 2500.
voxxad = total(["cli/voxxad/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-014, user decision 2026-11-12):
# the Whisper engine (transcription/, 251 code lines before Q4) and the new
# recognizer code (Recognizer trait, Hypothesis, the rolling window, all in
# transcription/) get one row instead of raising "everything else", which
# stays at 2500 and still holds the listening loop (listen.rs).
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 1 item 3, founder
# decision FA-54 2026-11-27): vad/ (125 code lines at 0190515, tokei 15.0.0) moves
# into this row, so the cap rises by exactly those 125 lines, 700 -> 825, and
# "everything else" falls by the same 125. A move under the same rule as the
# wiring split, not an increase: both headrooms are unchanged to the line
# (recognizer 268 left before and after, "everything else" 4 left before and
# after). V3b's energy gate (<= 40 lines) lands in vad/ inside this row.
recognizer = total(["transcription/", "vad/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-015, user decision 2026-11-13):
# the voxxa-eval binary (fixture scoring, Q5) gets its own row instead of
# raising "everything else", which stays at 2500.
voxxa_eval = total(["cli/voxxa-eval/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-017, user decision 2026-11-18):
# Simple mode and its first-run flow get their own row for src/simple/ instead
# of raising the GUI row, which stays at 3000 and no longer counts it.
simple = sum(n for f, n in gui.items() if f.startswith("src/simple/"))
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 1 item 2, founder
# decision FA-54 2026-11-27, "x 3"): the Sunday health check page (ADR-034; JS,
# HTML and CSS) gets its own row for src/health/, capped at 450 = the 150-line
# estimate x 3, subtracted from the GUI row the way src/simple/ is. 0 lines at
# V7 (the path does not exist yet; the code lands with V13s). The review trigger
# fires when the row passes its 150 estimate.
health = sum(n for f, n in gui.items() if f.startswith("src/health/"))
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 4, V14, 2026-12-03; the round-3
# block's budget line "Run row 350 (new, ADR-028)" of 2026-11-26): the Run card (the badge, NOW
# and NEXT, the reason line, HOLD / Back one / Next / STOP FOLLOWING, the Resume, suggestion and
# Off-confirm cards; JS and CSS) gets its own row for src/run/, capped at 350 as the block set it,
# subtracted from the GUI row the way src/simple/ and src/health/ are. The V10 mock measured the
# card at 206, the estimate V14 committed to; the review trigger fires when the row passes it.
run = sum(n for f, n in gui.items() if f.startswith("src/run/"))
# Recorded deviation from ADR-010 Decision 3 (ADR-019 § 10 and its Q9W amendment,
# user decision D5 2026-11-20): discovery (183 code lines at b154a55) gets its own
# row, capped at 250, for finding WorshipTools Presenter by process. "Everything
# else" no longer counts it, so its cap goes down by those 183 lines, 2500 -> 2317.
discovery = total(["discovery/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-020 § 5, founder decision
# 2026-11-23, the D5 precedent of ADR-019 § 10): the operator-initiated updater
# (the comparator, the listening rule and its two commands) gets its own row,
# capped at 150, instead of raising "everything else", which stays at 2317.
updater = total(["updater/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 Decision 1 and amendment 1,
# founder decision FA-10 2026-11-26, option (a)): the one approved 150-line
# increase. dispatch.rs (147), listen.rs (159), http_api/ (238) and commands/
# (744), together 1288 code lines at 0190515 (tokei 15.0.0), move out of
# "everything else" into this "wiring" row, capped at 1288 + 150 = 1438. No file
# moves. "Everything else" no longer counts them, so its cap goes down by exactly
# those 1288 lines (and by vad/'s 125 above): 2317 -> 904; its headroom is
# unchanged to the line (2313 / 2317 before, 900 / 904 after, 4 left). Every
# later step's wiring share is listed in ADR-028 amendment 1 (sum <= 135 of
# the 150). Caps still only go down.
wiring = total(["dispatch.rs", "listen.rs", "http_api/", "commands/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 1 item 2, founder
# decision FA-54 2026-11-27, "x 3"): the input chain (high-pass, gain, level and
# hum numbers, the degraded flag; ADR-030 as amended) gets its own row for
# input/, capped at 600 = the 200-line estimate x 3. 0 lines at V7 (the path
# does not exist yet; the code lands with V3b task 6). The review trigger fires
# when the row passes its 200 estimate.
input_chain = total(["input/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 1 and ADR-036
# Decision 10, founder decisions FA-54 and FA-77 2026-11-27, "x 3"): position
# sources (one interface; output-frame hashes, the scoped key hint, read-back
# adapters as data) get their own row for position/, capped at 900 = the
# 300-line estimate x 3. 0 lines at V7 (the path does not exist yet; the code
# lands with V8c). The review trigger fires when the row passes its 300 estimate.
position = total(["position/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 3, founder decision
# FA-111 2026-12-03, FA-54's "x 3"): Sunday readiness (ADR-034: the heartbeats and
# the off-thread watchdog, the re-arm rule, the service manifest, the health check
# behind the page and `voxxad --check-ready`, the canary) gets its own row for
# readiness/, approved at 900 = the 300-line estimate x 3 (the lane's estimate at
# the Phase 2 check was about 680). Built, the row measured 1,285 (tokei 15.0.0,
# rustfmt's widths: the 1.9 factor V2 saw, no scope added), so FA-111 was amended
# the same day under the founder's "add what lines you need then we can refine
# later": the cap is 1300 = the measured number plus the V12 --learn write it
# still owes, never higher; a slimming pass is ticket V13S-13. The review trigger
# fires at 95 % of the cap, as for every row. V17a (ADR-038, FA-122, 2026-12-04):
# the Songs row's three set codes and the Slides-app probe fix measured 1,307; its
# review moved the set check's presenter and slot reads into setsource/ and took
# the set out of the Probe both front doors fill (the page sets it alone), so the
# row measured 1,298 and the cap stayed 1300 (caps only go down). V13S-13's
# slimming pass stands.
readiness = total(["readiness/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 4, founder decision FA-114
# 2026-12-03, FA-54's "x 3" on the lane's measured 190): the session log (ADR-013's line
# schema, the recorder and the session file, shared by the app and voxxad since V14 task 1g;
# the operator's trace line) gets its own row for session/, capped at 570. "Everything else"
# never counted the path; voxxad's row shrinks by what moved out of cli/voxxad/events.rs and
# main.rs. The review trigger fires when the row passes 190.
session = total(["session/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 3, founder decision
# FA-112 2026-12-03, FA-54's "x 3" on the measured size, FA-79 c): the per-service
# report writer (`voxxa-eval --service-report`, ADR-034 section 8) gets its own
# row for cli/voxxa-eval/report.rs, capped at 720 = the 240 lines measured at
# V13s x 3; the voxxa-eval row no longer counts the file and keeps its 600 cap.
service_report = total(["cli/voxxa-eval/report.rs"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 5, founder mandate FA-122
# 2026-12-04, FA-54's "x 3" on the lane's estimate of 220): the set source (ADR-038: the
# get_show parser, the re-slice of the loaded order from FreeShow's flattened layout, the
# sections, the per-set JSON file and the readiness set check) gets its own row for
# setsource/, capped at 660 = 220 x 3. "Everything else" never counted the path. The review
# trigger fires when the row passes its 220 estimate.
setsource = total(["setsource/"])
# Recorded deviation from ADR-010 Decision 3 (ADR-028 amendment 6, T-33, founder approval
# 2026-12-05 "Yes to all"): the top-right flags get two rows. flags.rs (the payload, its limits
# and the one constructor per kind that holds the words) is subtracted from "everything else";
# src/flags/ (the pure list logic, the layer, its CSS) is subtracted from the GUI row the way
# src/simple/, src/health/ and src/run/ are. Caps 130 and 200 as the approved spec set them.
flags_rust = total(["flags.rs"])
flags_gui = sum(n for f, n in gui.items() if f.startswith("src/flags/"))
rest = (
    sum(rust.values())
    - conductor
    - evidence
    - onset
    - presenters
    - hotkeys
    - importers
    - voxxad
    - recognizer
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
)

checks = [
    ("conductor (aligner/)", conductor, 1200),
    ("conductor evidence (ADR-009 minimum, aligner/evidence/)", evidence, 500),
    ("presenters/ total", presenters, 1942),
    ("hotkeys (src-tauri/src/presenters/hotkeys.rs)", hotkeys, 174),
    ("importers/ + planning_center/", importers, 1600),
    ("everything else in src-tauri/src", rest, 904),
    ("wiring (dispatch.rs, listen.rs, http_api/, commands/)", wiring, 1438),
    ("discovery (src/discovery/)", discovery, 250),
    ("updater (src/updater/)", updater, 150),
    ("voxxad binary (src/cli/voxxad/)", voxxad, 600),
    ("recognizer (transcription/ + recognizer code + vad/)", recognizer, 825),
    ("voxxa-eval (src/cli/voxxa-eval/)", voxxa_eval - service_report, 600),
    ("service report (src-tauri/src/cli/voxxa-eval/report.rs)", service_report, 720),
    ("readiness (src-tauri/src/readiness/)", readiness, 1300),
    ("session log (src-tauri/src/session/)", session, 570),
    ("set source (src-tauri/src/setsource/)", setsource, 660),
    ("flags (src-tauri/src/flags.rs)", flags_rust, 130),
    ("onset (src-tauri/src/aligner/onset/)", onset, 750),
    ("input chain (src-tauri/src/input/)", input_chain, 600),
    ("position (src-tauri/src/position/)", position, 900),
    ("GUI (src/, index.html, stage.html)", sum(gui.values()) - simple - health - run - flags_gui, 3000),
    ("Simple mode (src/simple/*)", simple, 600),
    ("health check (src/health/)", health, 450),
    ("Run card (src/run/)", run, 350),
    ("flags (src/flags/)", flags_gui, 200),
]
for f, n in sorted(rust.items()):
    if f.startswith(RUST + "presenters/") and not f.endswith(("/mod.rs", "/hotkeys.rs")):
        checks.append((f"driver {f[len(RUST):]}", n, PER_DRIVER_LIMIT))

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
