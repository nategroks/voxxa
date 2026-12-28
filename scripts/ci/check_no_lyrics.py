#!/usr/bin/env python3
"""No song, set or log among the tracked files, but for the made-up ones.

usage: check_no_lyrics.py [<repository>]   check it; exit 1 when something is found
       check_no_lyrics.py --self-test      plant files in a temporary repository

Fails on a new file that looks like a song or a set, and on a file voxxa writes
from what it heard: a log, the help bundle and its words, or the practice
file. It names the file, never a word. It cannot tell a real song from a
made-up one, so read what you add. A test that needs a song uses made-up words:
see fixtures/README.md.
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

# Made-up words only: a file joins this list after a person read it. scripts/fixtures/made_up_songs.py
# draws the words of all but get_show.json and voxxa_eval.rs, which hold placeholders.
MADE_UP_WORDS_ONLY = {
    "examples/song-b.chordpro",
    "examples/song-c.openlyrics",
    "fixtures/recordings/jump/session.jsonl",
    "fixtures/recordings/jump/setlist.json",
    "fixtures/recordings/prayer-before-first-song/session.jsonl",
    "fixtures/recordings/prayer-before-first-song/setlist.json",
    "fixtures/recordings/prayer-between-songs/session.jsonl",
    "fixtures/recordings/prayer-between-songs/setlist.json",
    "fixtures/recordings/prayer-then-reprise/session.jsonl",
    "fixtures/recordings/prayer-then-reprise/setlist.json",
    "fixtures/recordings/prayer-without-pause/session.jsonl",
    "fixtures/recordings/prayer-without-pause/setlist.json",
    "fixtures/recordings/refrain/session.jsonl",
    "fixtures/recordings/refrain/setlist.json",
    "setlist.example.json",
    "src-tauri/tests/fixtures/freeshow/get_show.json",
    "src-tauri/tests/fixtures/made-up-set.json",
    "src-tauri/tests/fixtures/voxxad/three-songs-setlist.json",
    "src-tauri/tests/fixtures/voxxad/session-three-songs.jsonl",
    "src-tauri/tests/voxxa_eval.rs",
}
SONG_FILES = (".openlyrics", ".chordpro", ".cho", ".sbsong", ".pro", ".pro6", ".pro7", ".sng", ".show", ".project", ".voxxa-set")
SLIDES = re.compile(r'"slides"\s*:\s*[\[{]')
# voxxa's memory of what was sung: the words of songs, in every folder.
MEMORY = re.compile(r"(?:.*/)?sung-[^/]*\.jsonl")

# What voxxa writes, by name (the root .gitignore refuses the same names): the
# practice file and other names of a framework file, sets, logs, the help bundle.
WRITTEN = re.compile(
    r"(?:^|/)(?:(?:practice|sets|sessions|frameworks?)/(?:.*/)?[^/]*\.jsonl?(?:\.\w+)?"
    r"|(?:\d{4}-\d\d-\d\d-)?[0-9a-f]{16}\.json(?:\.\w+)?"
    r"|[^/]*framework[^/]*\.jsonl?|[^/]*\.framework|[^/]*\.voxxa-[^/]*|[^/]*\.setlist\.json"
    r"|(?:session|console|observed|actions)(?:-[^/]*)?\.jsonl"
    r"|words-last-2-minutes[^/]*\.txt|voxxa-help-[^/]*\.zip)$"
)
# The same by shape, whatever the name: the practice file's keys in a JSON file;
# in any text a log's line or the head of the bundle's words (help/mod.rs); in a
# zip the name of the settings file, which every bundle holds.
LEARNED = re.compile(r'"song_fp"\s*:|"heard"\s*:\s*[\[{]|"(?:dwell|gaps)_ms"\s*:\s*\[')
HEARD = re.compile(r'^\s*\{"v":\s*\d+,\s*"t":\s*\d+,\s*"type":|^Words voxxa heard in the last\b', re.M | re.I)
BUNDLE = b"operator-settings.json"

def as_text(data):
    """A file's text, "" for a binary file. Windows PowerShell 5.1 writes UTF-16 for `>`."""
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        return data.decode("utf-16", "replace")
    return "" if b"\0" in data else data.decode("utf-8-sig", "replace")


def tracked(repo):
    """(name, bytes) of every tracked file that is there."""
    out = subprocess.run(["git", "-C", str(repo), "ls-files", "-z"], capture_output=True, check=True)
    for name in filter(None, out.stdout.decode("utf-8").split("\0")):
        if (repo / name).is_file():
            yield name, (repo / name).read_bytes()


def check(repo):
    found = []
    for name, data in tracked(repo):
        text = as_text(data)
        low = name.lower()
        is_json = low.endswith((".json", ".jsonl")) or text.lstrip().startswith(("{", "["))
        is_set = (
            low.endswith(SONG_FILES)
            or MEMORY.fullmatch(low)
            or (is_json and SLIDES.search(text))
            or (low.endswith(".xml") and "<lyrics" in text)  # OpenLyrics, OpenSong
        )
        if is_set and name not in MADE_UP_WORDS_ONLY:
            found.append(f"{name}: a song or a set that is not on the made-up list")
        elif name not in MADE_UP_WORDS_ONLY and (
            WRITTEN.search(low)
            or (is_json and LEARNED.search(text))
            or HEARD.search(text)
            or (data.startswith(b"PK") and BUNDLE in data)
        ):
            found.append(f"{name}: a file voxxa writes (practice, set, log or help bundle) that is not on the made-up list")
    return found


def plant(folder, files):
    """A repository in `folder` that tracks `files`, for a self-test."""
    for name, text in files.items():
        (Path(folder) / name).parent.mkdir(parents=True, exist_ok=True)
        (Path(folder) / name).write_bytes(text if isinstance(text, bytes) else text.encode())
    subprocess.run(["git", "init", "-q", folder], check=True)
    subprocess.run(["git", "-C", folder, "add", "-A"], check=True, capture_output=True)


def self_test():
    hits = {
        "new.openlyrics": "words",
        "Some.ChordPro": "words",
        "freeshow.show": "words",
        "service.project": "words",
        "opensong.xml": "<song><lyrics>words</lyrics></song>",
        "set.json": '{"slides": [ ]}',
        "show.json": '{"slides":{}}',
        "sung-2027-01-03-1000.jsonl": "words",
        "Sung-2027-01-03-1000 (2).jsonl": "words",
        "renamed.jsonl": '{"v":1,"slides":["words"]}',
    }
    by_name = [
        "practice/one-song.json",
        "practice/one-song.json.tmp",
        "9c1d0e7a52b4f831.json",
        "sunday.framework.json",
        "sunday.voxxa-framework",
        "sunday.framework",
        "framework/sunday.json",
        "sets/sunday.json",
        "2026-12-06-9c1d0e7a52b4f831.json",
        "2026-12-06-am.setlist.json",
        "session.jsonl",
        "session-20261206-0930-2.jsonl",
        "console-20261206.jsonl",
        "observed-20261206-0930.jsonl",
        "actions.jsonl",
        "words-last-2-minutes.txt",
        "words-last-2-minutes (1).txt",
        "voxxa-help-20261206-101500.zip",
    ]
    hits |= dict.fromkeys(by_name, "-")
    log = '{"v":1,"t":0,"type":"tick"}\n{"v":1,"t":9,"type":"window","text":"word"}'
    by_shape = {
        "memory.json": '{\n  "v": 1,\n  "song_fp": "0"\n}',
        "heard.txt": '\ufeff{"heard": {"2": ["word"]}}',
        "timings.json": '{"order": [0, 1], "dwell_ms": [9, 9]}',
        "sunday.txt": log,
        "with-a-line-above.log": "a plain line\n" + log,
        "powershell.txt": log.encode("utf-16"),
        "powershell-be.txt": b"\xfe\xff" + log.encode("utf-16-be"),
        "powershell.json": '{"song_fp": "0"}'.encode("utf-16"),
        "renamed.txt": "Words voxxa heard in the last 2 minutes of a log.\n\n9.0 s  word",
        "renamed.zip": b"PK\3\4 diagnostic-report.json {} PK\3\4 operator-settings.json {}",
        "set.bak": '{"slides": [{"text": "word"}]}',
    }
    hits |= by_shape
    fine = {
        "report.json": '{"slides": 13}',
        "config.json": '{"dwell_ms": 1500}',
        "schema.md": 'The file:\n\n{"song_fp": "0", "heard": {}, "slides": []}',
        "help.md": 'It starts with "Words voxxa heard in the last 2 minutes", then {"v":1,"t":0,"type":"tick"}.',
        "other.zip": b"PK\3\4 a.txt word",
        "src-tauri/src/practice/mod.rs": 'const KEY: &str = "song_fp";',
        "src-tauri/src/framework/mod.rs": "mod order;",
        "scores.jsonl": '{"setlist":{"slides":13}}',
        "setlist.example.json": '{"slides": []}',
    }
    with tempfile.TemporaryDirectory() as d:
        plant(d, {**hits, **fine})
        found = check(Path(d))
    missed = [name for name in hits if not any(f.startswith(name + ": ") for f in found)]
    assert not missed, f"not refused: {missed}"
    assert sorted(f.split(": ")[0] for f in found) == sorted(hits), found
    # The root .gitignore keeps the same names out of `git add`.
    root = Path(__file__).resolve().parents[2]
    ask = ["git", "-C", str(root), "check-ignore", "--no-index", "--", *by_name, *fine]
    ignored = subprocess.run(ask, capture_output=True, text=True).stdout.split("\n")
    assert set(ignored) - {""} == set(by_name), f".gitignore differs: {sorted(set(ignored) ^ set(by_name))}"
    print(f"self-test passed: {len(hits)} planted files named, {len(fine)} others not")


def main(args):
    if args == ["--self-test"]:
        return self_test()
    found = check(Path(args[0]) if args else Path(__file__).resolve().parents[2])
    for f in found:
        print(f"::error::{f}")
    if found:
        sys.exit("No song lyrics and no heard words in this repository: use words that never were a song (fixtures/README.md).")
    print("no lyrics: no song, set, log or practice file among the tracked files that is not on the made-up list")


if __name__ == "__main__":
    main(sys.argv[1:])
