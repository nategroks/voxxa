#!/usr/bin/env python3
"""Make THIRD-PARTY-NOTICES.txt: what is inside voxxa that others made, and under which licence. Every installer carries it.

  python -I scripts/release/third_party_notices.py            after a change of src-tauri/Cargo.lock
  python -I scripts/release/third_party_notices.py --check    write nothing, only say whether the file is up to date

It asks cargo, without the network, which crates the program is made of on Windows, macOS and Linux, and takes the texts
out of the crates themselves. When cargo misses a crate: cargo fetch --locked --manifest-path src-tauri/Cargo.toml

A crate that brings no licence text stops it, by name. Look in the crate's project, put the text into packaging/licenses
and add a line to STORED. Standard library only.
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NOTICES = ROOT / "THIRD-PARTY-NOTICES.txt"
STORE = ROOT / "packaging/licenses"

# The systems that build.yml makes installers for.
TARGETS = "x86_64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-unknown-linux-gnu"

# Crates that come without a text, or with a pointer to one: the text of their project, by its address or, where the crate
# names none, by the crate.
# Each is the licence file as it stands there. jrmuizel's projects hold none: that file says so.
STORED = {
    "https://github.com/OpenByteDev/dlopen2": "dlopen2.txt",
    "https://github.com/dropbox/rust-alloc-no-stdlib": "alloc-stdlib.txt",
    "https://github.com/jedisct1/rust-siphash": "siphasher.txt",
    "https://github.com/jrmuizel/adobe-cmap-parser": "jrmuizel.txt",
    "https://github.com/jrmuizel/pdf-extract": "jrmuizel.txt",
    "https://github.com/jrmuizel/type1-encoding-parser": "jrmuizel.txt",
    "https://github.com/madsmtm/objc2": "objc2.txt",
    "https://github.com/rustaudio/sample.git": "dasp.txt",
    "https://github.com/servo/stylo": "mpl-2.0.txt",
    "https://github.com/tazz4843/whisper-rs": "whisper-rs.txt",
    "https://github.com/wravery/webview2-rs": "webview2-rs.txt",
    "libappindicator-sys": "libappindicator.txt",
}

# What is no crate, or stands inside one without a word of its own: name, what it is, address, texts.
PARTS = (
    ("whisper.cpp and ggml", "they recognize the words (MIT)", "https://github.com/ggml-org/whisper.cpp", ("whisper.cpp.txt", "ggml-parts.txt")),
    ("ONNX Runtime 1.22.0", "it runs the voice detector (MIT); with the notices of its own parts",
     "https://github.com/microsoft/onnxruntime", ("onnxruntime.txt", "onnxruntime-third-party.txt")),
    ("Silero VAD", "the voice detector's model (MIT)", "https://github.com/snakers4/silero-vad", ("silero-vad.txt",)),
    ("Whisper speech models", "by OpenAI (MIT); not in the installer, voxxa downloads the one you choose",
     "https://github.com/openai/whisper", ("openai-whisper.txt",)),
    ("Rust standard library", "MIT or Apache-2.0", "https://github.com/rust-lang/rust", ("rust.txt",)),
    ("WebView2 loader", "it opens the window on Windows (BSD-3-Clause)", "https://www.nuget.org/packages/Microsoft.Web.WebView2", ("webview2-sdk.txt",)),
    ("Vulkan headers", "they let voxxa use a graphics card (Apache-2.0 or MIT); only in the setup file that can do that",
     "https://github.com/KhronosGroup/Vulkan-Headers", ("vulkan-headers.txt",)),
    ("SQLite", "it reads EasyWorship's song files (public domain)", "https://sqlite.org/copyright.html", ()),
    ("Fonts and pictures", "voxxa brings no font: the window uses those of your computer. Its pictures are voxxa's own", "", ()),
)

# At the top of a crate one of LICENCE has to be there. AND are the lines that some licences want to go with them.
LICENCE = re.compile(r"(?:licen[cs]e|copying|unlicense)(?!.*\.spdx$)", re.I)
AND = re.compile(r"copyright|notice|authors|patents", re.I)
# A file with fewer letters only points to a licence ("see LICENSE-MIT"). The shortest that licences need is the ISC's, about 730.
WHOLE = 700
# Folders of a crate that are not built into voxxa: tests, and libraries that Linux brings itself.
NOT_BUILT = {"tests", "vendor"}
RULE = "=" * 60


class NoAnswer(Exception):
    pass


def shipped():
    """What cargo says of every crate that is part of the program on one of TARGETS. Tools of the build and of the tests are not."""
    found = {}
    for target in TARGETS:
        out = subprocess.run(["cargo", "metadata", "--offline", "--locked", "--format-version", "1", "--filter-platform", target],
                             cwd=ROOT / "src-tauri", capture_output=True)
        if out.returncode:
            raise NoAnswer(out.stderr.decode("utf-8", "replace").strip())
        answer = json.loads(out.stdout)
        packages = {p["id"]: p for p in answer["packages"]}
        needs = {n["id"]: [d["pkg"] for d in n["deps"] if any(k["kind"] is None for k in d["dep_kinds"])] for n in answer["resolve"]["nodes"]}
        root = answer["resolve"]["root"]
        todo, seen = [root], set()
        while todo:
            crate = todo.pop()
            if crate not in seen:
                seen.add(crate)
                todo += needs[crate]
        found.update((crate, packages[crate]) for crate in seen - {root})
    return list(found.values())


def locked(lock):
    """{(name, version)} of a Cargo.lock, without voxxa itself."""
    return {crate for crate in re.findall(r'^name = "(.+)"\nversion = "(.+)"$', lock, re.M) if crate[0] != "voxxa"}


def texts_of(crate):
    """The files with a crate's licence texts, or stop."""
    folder = Path(crate["manifest_path"]).parent
    files = [p for p in folder.rglob("*") if p.is_file() and p.suffix != ".rs" and (LICENCE.match(p.name) or AND.match(p.name))]
    files = sorted((p for p in files if not NOT_BUILT & set(p.relative_to(folder).parts[:-1])), key=lambda p: p.relative_to(folder).as_posix())
    if any(p.parent == folder and LICENCE.match(p.name) and len(p.read_text(encoding="utf-8-sig")) >= WHOLE for p in files):
        return files
    stored = STORED.get(crate["repository"] or crate["name"])
    if not stored:
        sys.exit(f"{crate['name']} {crate['version']}: no licence text in the crate, or only a pointer to one ({crate['license']}, {crate['repository']}). "
                 "Put its project's text into packaging/licenses and name it in STORED.")
    return [STORE / stored, *files]


def render(crates, lock):
    """The whole file. Equal texts, but for spaces and line ends, stand once."""
    texts, numbers = [], {}

    def numbered(files):
        mine = []
        for path in files:
            text = path.read_text(encoding="utf-8-sig")
            number = numbers.setdefault(" ".join(text.split()), len(numbers) + 1)
            if number > len(texts):
                texts.append(text.strip("\n").rstrip())
            mine.append(number)
        mine = sorted(set(mine))
        return f"text{'s' * (len(mine) > 1)} {', '.join(map(str, mine))}" if mine else ""

    lines = ["What is inside voxxa that others made", "",
             "voxxa itself is free software under the GNU General Public License, version 3 or later: see LICENSE.txt.",
             "The programs below are part of it, each under its own licence. The numbers lead to the texts further down.", ""]
    for name, what, address, files in PARTS:
        lines += [name, *("    " + line for line in (what, address, numbered(STORE / f for f in files)) if line)]
    lines += ["", "Rust crates. The source of each is at https://crates.io/crates/NAME/VERSION", ""]
    for crate in sorted(crates, key=lambda c: (c["name"], c["version"])):
        lines.append(f"{crate['name']} {crate['version']} ({crate['license'] or 'its own text'}): {numbered(texts_of(crate))}")
    others = locked(lock) - {(c["name"], c["version"]) for c in crates}
    lines += ["", "Named in Cargo.lock, but not part of voxxa on Windows, macOS or Linux: tools of the build, and crates for other systems", ""]
    lines += [f"{name} {version}" for name, version in sorted(others)]
    for number, text in enumerate(texts, 1):
        lines += ["", f"{RULE} Text {number} {RULE}", "", text]
    return "\n".join(lines) + "\n"


def main(args):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    p.add_argument("--check", action="store_true", help="write nothing; exit 1 when the file is not up to date")
    a = p.parse_args(args)
    try:
        crates = shipped()
    except NoAnswer as why:
        sys.exit(f"cargo gave no answer:\n{why}")
    text = render(crates, (ROOT / "src-tauri/Cargo.lock").read_text(encoding="utf-8"))
    if a.check:
        if not NOTICES.is_file() or NOTICES.read_text(encoding="utf-8") != text:
            sys.exit(f"{NOTICES.name} is not up to date: python -I scripts/release/third_party_notices.py")
    else:
        NOTICES.write_bytes(text.encode("utf-8"))
    print(f"{NOTICES.name}: {len(crates)} crates, {text.count(RULE + ' Text ')} texts")


if __name__ == "__main__":
    main(sys.argv[1:])
