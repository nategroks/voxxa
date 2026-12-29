"""The release made on one PC, tried on a made-up PC: made-up files, and a stand-in for every program. Nothing is built here.

  python -m unittest discover -s scripts/release -v
"""
import contextlib
import datetime
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/release"))
import build_local as bl  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
VERSION = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"]
SETUP = f"voxxa_{VERSION}_x64-setup.exe"
FRIDAY = datetime.datetime(2027, 1, 8, 10, 0)
NO = (False, "")  # what a program answers when it says no and nothing else
# The word that makes voxxa its own helper. Asked with another one, the whole program would open.
WORD = re.search(r'const LISTEN: &str = "(--[a-z-]+)";', (ROOT / "src-tauri/src/transcription/gpu.rs").read_text(encoding="utf-8")).group(1)

# The real files that the script reads. Everything else on the made-up PC is made up.
FILES = ("src-tauri/tauri.conf.json", "src-tauri/installer/cxx-library.nsh", ".github/workflows/build.yml", "docs/releases/setup-file-body.md")

CACHE = "GGML_AVX2:BOOL=ON\nGGML_NATIVE:BOOL=OFF\nGGML_VULKAN:BOOL=OFF\n"
CARD_CACHE = CACHE.replace("VULKAN:BOOL=OFF", "VULKAN:UNINITIALIZED=ON")
PROJECT = "<EnableEnhancedInstructionSet>AdvancedVectorExtensions2</EnableEnhancedInstructionSet>"


def number(value, size=4):
    return value.to_bytes(size, "little")


def program(names, late=(), linker=(14, 44), kind=0x20B):
    """The smallest file that has what the script reads in a Windows program: one section, with the names of DLLs."""
    first, texts = 0x1000, b""

    def rows(some, row, place):
        """A table of DLLs: in each row the address of a name, and an empty row at the end."""
        nonlocal texts
        table = b""
        for name in some:
            table += (b"\0" * place + number(first + 0x800 + len(texts))).ljust(row, b"\0")
            texts += name.encode() + b"\0"
        return table + b"\0" * row

    now, later = rows(names, 20, 12), rows(late, 32, 4)
    body = (now.ljust(0x400, b"\0") + later).ljust(0x800, b"\0") + texts
    places = [(0, 0)] * 16
    places[1] = (first, len(now))
    places[13] = (first + 0x400, len(later)) if late else (0, 0)
    head = (number(kind, 2) + bytes(linker)).ljust(108, b"\0") + number(16) + b"".join(number(a) + number(b) for a, b in places)
    section = b".rdata\0\0" + number(len(body)) + number(first) + number(len(body)) + number(0x400) + b"\0" * 16
    start = b"MZ".ljust(0x3C, b"\0") + number(0x80)
    coff = number(0x8664, 2) + number(1, 2) + b"\0" * 12 + number(len(head), 2) + b"\0" * 2
    return (start.ljust(0x80, b"\0") + b"PE\0\0" + coff + head + section).ljust(0x400, b"\0") + body


class RealGit(unittest.TestCase):
    """The working tree, asked of git itself, with the .gitignore of this repository."""
    def test_what_git_ignores_and_the_build_would_take(self):
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(bl, "ROOT", Path(folder)):
            def write(name):
                path = Path(folder) / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("made up", encoding="utf-8")
                return path

            shutil.copy(ROOT / ".gitignore", folder)
            for name in ("index.html", "public/icon.svg", "src/main.js", "src-tauri/build.rs", "src-tauri/installer/look/voxxalook.c"):
                write(name)
            for command in (["init", "-q"], ["add", "."], ["-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "all"]):
                subprocess.run(["git", *command], cwd=folder, check=True, capture_output=True)
            for name in ("node_modules/a/b.js", "dist/index.html", "release/old.exe", "scripts/release/__pycache__/a.pyc", "src-tauri/target/a/b.bin"):
                write(name)
            write("src-tauri/installer/look/voxxalook.dll")  # from an earlier build: every build makes it new
            bl.check_tree()
            for name in ("public/songs.csv", "public/bells.wav", ".env.local", "src/session-1.jsonl", "src-tauri/old.bin", "src-tauri/installer/look/other.dll"):
                with self.subTest(name):
                    path = write(name)
                    with self.assertRaises(SystemExit) as stop:
                        bl.check_tree()
                    self.assertIn(name, str(stop.exception))
                    path.unlink()

    def test_a_file_that_the_build_only_wrote_again_is_no_change(self):
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(bl, "ROOT", Path(folder)):
            cargo = Path(folder) / "src-tauri/Cargo.toml"
            schema = Path(folder) / "src-tauri/gen/schemas/windows-schema.json"
            schema.parent.mkdir(parents=True)
            (Path(folder) / ".gitattributes").write_bytes(b"* text eol=crlf\n")  # as Git for Windows has it by itself
            for path in (cargo, schema):
                path.write_bytes(b"one\r\ntwo\r\n")
            for command in (["init", "-q"], ["add", "."], ["-c", "user.name=Test", "-c", "user.email=test@localhost", "commit", "-qm", "all"]):
                subprocess.run(["git", *command], cwd=folder, check=True, capture_output=True)
            for path in (cargo, schema):
                path.write_bytes(b"one\ntwo\n")
            with self.assertRaises(SystemExit):
                bl.check_tree()
            bl.put_back()
            bl.check_tree()
            # What a person wrote meanwhile stays, and it is no longer the commit.
            cargo.write_bytes(b"one\nthree\n")
            bl.put_back()
            self.assertEqual(cargo.read_bytes(), b"one\nthree\n")
            with self.assertRaises(SystemExit) as stop:
                bl.check_tree()
            self.assertIn("src-tauri/Cargo.toml", str(stop.exception))


class MadeUpPc(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve() / "voxxa"
        for name in FILES:
            self.write(name, (ROOT / name).read_text(encoding="utf-8"))
        self.write("THIRD-PARTY-NOTICES.txt", "made-up notices")
        self.packages({"node_modules/vite": {"version": "6.0.0"}, "node_modules/for-a-mac": {"version": "1.0.0", "optional": True}},
                      {"node_modules/vite": {"version": "6.0.0"}})
        tools = self.write("tools/VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt", "14.44.35207\n").parents[3]
        self.write("Git/bin/bash.exe", "")

        self.says = {
            "git --exec-path": f"{self.root}/Git/mingw64/libexec/git-core",
            "cargo --version": "cargo 1.99.1 (5f94df478 2026-08-27)",
            "clang.exe --version": "clang version 20.1.8\nTarget: x86_64-pc-windows-msvc",
            "clang --version": NO,
            "vswhere.exe": str(tools),
            "git status --porcelain": "",
            "git status --ignored": "!! src-tauri/target/",
            "git rev-parse HEAD": COMMIT,
            f"git merge-base --is-ancestor {COMMIT} origin/main": "",
            f"git rev-parse -q --verify refs/tags/v{VERSION}": NO,
            "test_version.py": "",
            "third_party_notices.py --check": "",
            "check-msvc-release-flags.sh": "",
            "git checkout -- src-tauri/gen/schemas": "",
            "git diff --quiet -- src-tauri/Cargo.toml": "",
            "git checkout -- src-tauri/Cargo.toml": "",
        }
        self.missing = set()
        self.asked, self.shown = [], []
        # What the made-up build leaves behind.
        self.exe = program(["KERNEL32.dll", "MSVCP140.dll"])
        self.cache, self.project, self.builds, self.setups = CACHE, PROJECT, True, [SETUP]
        self.compiles = True

        for what in (mock.patch.object(bl, "ROOT", self.root), mock.patch.object(bl, "asked", self.answer),
                     mock.patch.object(bl, "shown", self.start), mock.patch.object(sys, "platform", "win32"),
                     mock.patch.dict(os.environ, {"ProgramFiles": str(self.root)}),
                     mock.patch.object(shutil, "which", lambda name: None if name in self.missing else name)):
            what.start()
            self.addCleanup(what.stop)
        os.environ.pop("LIBCLANG_PATH", None)  # patch.dict puts it back
        os.environ.pop("VULKAN_SDK", None)

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text if isinstance(text, bytes) else text.encode("utf-8"))
        return path

    def packages(self, lock, there):
        self.write("package-lock.json", json.dumps({"packages": {"": {"version": VERSION}, **lock}}))
        self.write("node_modules/.package-lock.json", json.dumps({"packages": there}))

    def answer(self, *command):
        line = " ".join(map(str, command))
        self.asked.append(line)
        found = [says for part, says in self.says.items() if part in line]
        self.assertEqual(len(found), 1, f"no answer, or two, for: {line}")
        return found[0] if isinstance(found[0], tuple) else (True, found[0])

    def start(self, command, env):
        self.shown.append((" ".join(map(str, command)), env))
        if "clean" in command:
            shutil.rmtree(self.release / "build")
            return True
        if "setup_look.py" in command[-1]:
            return self.compiles
        if self.builds:
            self.whisper(self.cache, self.project)
            self.write(self.at("voxxa.exe"), self.exe)
            for name in self.setups:
                self.write(self.at(f"bundle/nsis/{name}"), b"a made-up setup file")
        return self.builds

    @property
    def release(self):
        return self.root / self.at("")

    def at(self, name):
        return f"src-tauri/target/x86_64-pc-windows-msvc/release/{name}"

    def whisper(self, cache, project, number="0123"):
        self.write(self.at(f"build/whisper-rs-sys-{number}/out/build/CMakeCache.txt"), cache)
        self.write(self.at(f"build/whisper-rs-sys-{number}/out/build/ggml/ggml.vcxproj"), project)

    def run_it(self, *args, now=FRIDAY):
        """(why it stopped or None, what it printed)"""
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            try:
                bl.main(list(args), now)
            except SystemExit as stop:
                return str(stop.code), out.getvalue()
        return None, out.getvalue()

    def stops(self, *words, args=("--check",), now=FRIDAY):
        why, _ = self.run_it(*args, now=now)
        self.assertIsNotNone(why, f"it went on without: {words}")
        for word in words:
            self.assertIn(word, why)
        return why


class FirstChecks(MadeUpPc):
    def test_a_good_pc_passes_and_check_does_nothing_else(self):
        before = sorted(p for p in self.root.rglob("*"))
        why, out = self.run_it("--check")
        self.assertIsNone(why)
        self.assertIn(VERSION, out)
        self.assertIn(COMMIT[:9], out)
        self.assertEqual(self.shown, [])
        self.assertEqual(sorted(p for p in self.root.rglob("*")), before)

    def test_only_on_windows(self):
        with mock.patch.object(sys, "platform", "linux"):
            self.stops("Windows")
        self.assertEqual(self.asked, [])

    def test_never_while_a_service_may_run(self):
        # 10 January 2027 is a Sunday.
        for day, hour, minute, free in [(9, 23, 59, True), (10, 0, 0, True), (10, 4, 59, True), (10, 5, 0, False), (10, 6, 0, False),
                                        (10, 12, 59, False), (10, 13, 0, True), (11, 9, 0, True)]:
            with self.subTest(day=day, hour=hour, minute=minute):
                now = datetime.datetime(2027, 1, day, hour, minute)
                if free:
                    self.assertIsNone(self.run_it("--check", now=now)[0])
                else:
                    self.asked.clear()
                    self.stops("Sunday", now=now)
                    self.assertEqual(self.asked, [], "it leaves the PC alone")

    def test_a_tool_that_is_missing_is_named(self):
        for tool in ("git", "cargo", "npm", "cmake", "clang"):
            with self.subTest(tool):
                self.missing = {tool}
                self.stops(tool)
        self.missing = set()
        self.says["vswhere.exe"] = ""
        self.stops("C++ build tools")
        (self.root / "Git/bin/bash.exe").unlink()
        self.stops("Git for Windows")

    def test_an_llvm_that_is_too_new(self):
        for version, good in [("20.1.8", True), ("22.1.0", True), ("23.0.0", False), ("23.1.4", False), ("100.0.0", False)]:
            with self.subTest(version):
                self.says["clang.exe --version"] = f"clang version {version}\nTarget: x86_64-pc-windows-msvc"
                if good:
                    self.assertIsNone(self.run_it("--check")[0])
                else:
                    self.stops(version, "winget install -e --id LLVM.LLVM --version 20.1.8")

    def test_the_llvm_that_rust_takes_is_the_one_that_is_asked(self):
        for named, folder in [("", self.root / "LLVM/bin"), ("D:/other/bin", Path("D:/other/bin")), ("D:/other/bin/libclang.dll", Path("D:/other/bin"))]:
            with self.subTest(named), mock.patch.dict(os.environ, {"LIBCLANG_PATH": named} if named else {}):
                self.asked.clear()
                self.assertIsNone(self.run_it("--check")[0])
                self.assertIn(f"{folder / 'clang.exe'} --version", self.asked)

    def test_a_libclang_without_its_clang(self):
        self.says["clang.exe --version"], self.says["clang --version"] = NO, "clang version 23.1.4"
        self.stops("23.1.4")
        # Nobody can say which one it is: it goes on, and a wrong one stops the build itself.
        self.says["clang --version"] = NO
        self.assertIsNone(self.run_it("--check")[0])

    def test_the_rust_of_build_yml_makes_it(self):
        pinned = re.findall(r"toolchain: (\S+)", (ROOT / ".github/workflows/build.yml").read_text(encoding="utf-8"))
        self.assertEqual(set(pinned), {"1.99.1"}, "then change the made-up PC's answer too")
        self.says["cargo --version"] = "cargo 1.99.10 (0000 2027-01-01)"
        self.stops("rustup default 1.99.1", "1.99.10")

    def test_the_windows_packages_are_those_of_the_lock_file(self):
        self.packages({"node_modules/vite": {"version": "6.0.1"}}, {"node_modules/vite": {"version": "6.0.0"}})
        self.stops("npm.cmd ci")
        self.packages({"node_modules/vite": {"version": "6.0.1"}}, {})
        self.stops("npm.cmd ci")
        (self.root / "node_modules/.package-lock.json").unlink()
        self.stops("npm.cmd ci")

    def test_build_tools_that_are_newer_than_the_library_the_setup_asks_for(self):
        place = "tools/VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt"
        for tools, good in [("14.29.30133", True), ("14.44.35207", True), ("14.45.36231", False), ("14.50.35717", False)]:
            with self.subTest(tools):
                self.write(place, tools)
                if good:
                    self.assertIsNone(self.run_it("--check")[0])
                else:
                    self.stops(tools, "14.44", "cxx-library.nsh", "cxx-library.wxs")

    def test_a_changed_file_is_named(self):
        self.says["git status --porcelain"] = " M src/main.js\n?? notes.txt"
        self.stops("src/main.js", "notes.txt")
        self.says["git status --porcelain"] = (False, "fatal: not a git repository")
        self.stops("git gave no answer", "not a git repository")

    def test_a_file_that_git_ignores_and_the_build_would_take(self):
        self.says["git status --ignored"] = "!! public/songs.csv\n!! src-tauri/target/"
        self.assertNotIn("target", self.stops("public/songs.csv"))
        self.says["git status --ignored"] = (False, "fatal: not a git repository")
        self.stops("git gave no answer", "not a git repository")

    def test_a_release_comes_from_main_and_a_try_need_not(self):
        self.says[f"git merge-base --is-ancestor {COMMIT} origin/main"] = NO
        self.stops(COMMIT[:9], "main", "--try")
        self.assertIsNone(self.run_it("--check", "--try")[0])

    def test_a_version_that_is_out_is_not_made_twice(self):
        tag = f"git rev-parse -q --verify refs/tags/v{VERSION}"
        self.says[tag] = "f" * 40
        self.stops(VERSION, "another commit")
        self.assertIsNone(self.run_it("--check", "--try")[0], "nobody gets that one")
        self.says[tag] = COMMIT
        self.assertIsNone(self.run_it("--check")[0])

    def test_versions_that_differ_and_old_notices(self):
        self.says["test_version.py"] = (False, "AssertionError: a long list")
        self.assertNotIn("AssertionError", self.stops("python -I scripts/release/test_version.py"))
        self.says["test_version.py"] = ""
        self.says["third_party_notices.py --check"] = (False, "THIRD-PARTY-NOTICES.txt is not up to date: do this")
        self.stops("THIRD-PARTY-NOTICES.txt is not up to date: do this")

    def test_what_was_made_before_is_not_written_over(self):
        self.write(f"release/{VERSION}/{SETUP}", "the one that is out")
        self.stops("release", VERSION, args=())
        self.assertEqual(self.shown, [])


class AsRead(unittest.TestCase):
    def test_people_read_r101_2(self):
        read = {"101.2.0": "R101.2", "101.10.0": "R101.10", "101.2.1": "R101.2.1", "101.2.10": "R101.2.10", "0.1.0": "0.1.0"}
        self.assertEqual({v: bl.as_read(v) for v in read}, read)


class Build(MadeUpPc):
    def test_the_whole_way(self):
        why, out = self.run_it()
        self.assertIsNone(why)
        self.assertEqual([line for line, _ in self.shown],
                         [f"{sys.executable} -I scripts/release/setup_look.py",
                          "npm run tauri -- build --target x86_64-pc-windows-msvc --bundles nsis --ci --no-sign"])
        folder = self.root / "release" / VERSION
        self.assertIn(str(folder), out)
        self.assertEqual(sorted(p.name for p in folder.iterdir()),
                         sorted([SETUP, f"{SETUP}.sha256", "THIRD-PARTY-NOTICES.txt", "release-text.md"]))
        self.assertEqual((folder / SETUP).read_bytes(), b"a made-up setup file")
        sha = hashlib.sha256(b"a made-up setup file").hexdigest().upper()
        self.assertEqual((folder / f"{SETUP}.sha256").read_bytes(), f"{sha}  {SETUP}\n".encode())
        text = (folder / "release-text.md").read_text(encoding="utf-8")
        for part in (f"## voxxa {bl.as_read(VERSION)} for Windows\n", SETUP, sha, COMMIT):
            self.assertIn(part, text)
        self.assertNotRegex(text, "__[A-Z0-9_]+__")

    def test_a_try_is_no_release(self):
        why, out = self.run_it("--try")
        self.assertIsNone(why)
        self.assertIn("only to try", out)
        folder = self.root / "release" / f"{VERSION}-try"
        self.assertEqual(sorted(p.name for p in folder.iterdir()), sorted([SETUP, f"{SETUP}.sha256", "THIRD-PARTY-NOTICES.txt"]))

    def test_the_flags_are_those_of_build_yml(self):
        yml = (ROOT / ".github/workflows/build.yml").read_text(encoding="utf-8")
        env = bl.environment({})
        for name in ("CMAKE_C_FLAGS_RELEASE", "CMAKE_CXX_FLAGS_RELEASE"):
            self.assertEqual(re.findall(rf"^ +{name}: (.+)$", yml, re.M), [env[name]])
        portable = re.search(r"CMAKE_PROJECT_INCLUDE: \$\{\{ github.workspace \}\}/(.+)", yml)[1]
        self.assertEqual(env["CMAKE_PROJECT_INCLUDE"], f"{self.root.as_posix()}/{portable}")
        self.assertTrue((ROOT / portable).is_file())
        self.assertIn("npm run tauri -- build --target \"$TARGET\"", yml)
        self.assertIn(f"TARGET: {bl.TARGET}\n", yml)

    def test_nothing_that_is_set_on_this_pc_changes_the_build_and_no_key_gets_in(self):
        mine = ["RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS", "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER", "CARGO_PROFILE_RELEASE_LTO", "RUSTC_WRAPPER",
                "CMAKE_GENERATOR", "WHISPER_NATIVE", "GGML_NATIVE", "ORT_LIB_LOCATION", "CL", "_CL_", "LINK", "_LINK_", "CFLAGS",
                "CXXFLAGS_x86_64-pc-windows-msvc", "TARGET_CC", "STATIC_VCRUNTIME", "VITE_ANYTHING", "NODE_OPTIONS",
                "TAURI_CONFIG", "TAURI_SIGNING_PRIVATE_KEY", "TAURI_SIGNING_PRIVATE_KEY_PASSWORD", "AZURE_CLIENT_SECRET"]
        kept = ["PATH", "SYSTEMROOT", "TEMP", "USERPROFILE", "PROGRAMFILES(X86)", "LIBCLANG_PATH", "CARGO_HOME", "RUSTUP_HOME", "CLASSPATH", "CommonProgramFiles"]
        env = bl.environment({name: "from this PC" for name in mine + kept})
        self.assertEqual({k for k, v in env.items() if v == "from this PC"}, set(kept))
        self.assertEqual(env["CARGO_ENCODED_RUSTFLAGS"], "", "empty, and it goes before any rustflags in a settings file of cargo")
        self.assertEqual(Path(env["CARGO_TARGET_DIR"]), self.root / "src-tauri/target")

    def test_an_old_whisper_with_other_flags_is_thrown_away_first(self):
        self.whisper(CACHE.replace("OFF", "ON"), PROJECT)
        self.assertIsNone(self.run_it()[0])
        self.assertEqual([line for line, _ in self.shown][0], "cargo clean --manifest-path src-tauri/Cargo.toml --release "
                                                               "--target x86_64-pc-windows-msvc -p whisper-rs-sys")
        self.assertEqual(self.shown[0][1], self.shown[-1][1], "in the same folder as the build")

    def test_a_good_whisper_stays(self):
        self.whisper(CACHE, PROJECT)
        self.assertIsNone(self.run_it()[0])
        self.assertNotIn("cargo clean", self.shown[0][0])

    def test_without_the_plugin_that_paints_it_there_is_no_setup(self):
        self.compiles = False
        self.write(self.at(f"bundle/nsis/{SETUP}"), "from an earlier build")
        self.stops("setup_look.py", args=())
        self.assertEqual(len(self.shown), 1, "it stops before the hour of the build")
        self.assertFalse((self.root / "release").exists())

    def test_build_yml_makes_the_plugin_before_the_installers(self):
        yml = (ROOT / ".github/workflows/build.yml").read_text(encoding="utf-8")
        self.assertEqual(yml.count("python -I scripts/release/setup_look.py\n"), 1)
        self.assertLess(yml.index("python -I scripts/release/setup_look.py"), yml.index('npm run tauri -- build --target "$TARGET" --config'))
        self.assertGreater(yml.index("python -I scripts/release/setup_look.py"), yml.index("runs-on: windows"))

    def test_a_build_that_stops_leaves_nothing_to_hand_on(self):
        self.builds = False
        self.write(self.at(f"bundle/nsis/{SETUP}"), "from an earlier build")
        self.stops("The build stopped", args=())
        self.assertFalse((self.root / "release").exists())
        self.assertFalse((self.root / self.at(f"bundle/nsis/{SETUP}")).exists(), "an old setup file is never taken for the new one")

    def test_no_setup_file_or_two(self):
        for self.setups in ([], [SETUP, "voxxa_9.9.9_x64-setup.exe"]):
            self.stops(f"There are {len(self.setups)} setup files", args=())
            self.assertFalse((self.root / "release").exists())

    def test_a_file_that_changes_during_the_build(self):
        answers = iter(["", " M src/main.js"])
        self.says["git status --porcelain"] = ""
        plain = self.answer
        with mock.patch.object(bl, "asked", lambda *c: (True, next(answers)) if c == ("git", "status", "--porcelain") else plain(*c)):
            self.stops("src/main.js", args=())
        self.assertFalse((self.root / "release").exists())

    def test_another_commit_after_the_build(self):
        heads = iter([COMMIT, "f" * 40])
        plain = self.answer
        with mock.patch.object(bl, "asked", lambda *c: (True, next(heads)) if c == ("git", "rev-parse", "HEAD") else plain(*c)):
            self.stops("another commit", args=())
        self.assertFalse((self.root / "release").exists())

    def test_what_the_build_writes_into_the_repository_is_put_back_before_the_tree_is_looked_at(self):
        self.run_it()
        back = self.asked.index("git checkout -- src-tauri/gen/schemas")
        self.assertEqual([i > back for i, line in enumerate(self.asked) if line == "git status --porcelain"], [False, True])

    def test_whisper_for_this_pc_only_or_slow(self):
        for name, cache, project in [
            ("made for this processor", CACHE.replace("OFF", "ON"), PROJECT),
            ("nobody said for which", "GGML_AVX2:BOOL=ON\n", PROJECT),
            ("AVX-512", CACHE, PROJECT.replace("Extensions2", "Extensions512")),
            ("AVX-512 beside AVX2", CACHE, PROJECT + PROJECT.replace("Extensions2", "Extensions512")),
            ("as an option", CACHE, PROJECT + "<AdditionalOptions>/arch:AVX512 %(AdditionalOptions)</AdditionalOptions>"),
            ("as gcc writes it", CACHE, PROJECT + "<AdditionalOptions>-march=native</AdditionalOptions>"),
            ("no processor named: slow", CACHE, ""),
        ]:
            with self.subTest(name):
                self.cache, self.project = cache, project
                self.stops("whisper.cpp", args=())
                self.assertFalse((self.root / "release").exists())
        self.cache, self.project = CACHE, PROJECT
        self.says["check-msvc-release-flags.sh"] = (False, "CMAKE_C_FLAGS_RELEASE has no -O2")
        self.stops("has no -O2", args=())

    def test_two_whispers_and_nobody_knows_which_is_inside(self):
        self.whisper(CACHE, PROJECT)
        self.whisper(CACHE, PROJECT, "4567")
        self.assertIsNone(self.run_it()[0])
        self.assertIn("cargo clean", self.shown[0][0])

    def test_a_dll_that_nobody_has_looked_at(self):
        for exe in (program(["KERNEL32.dll", "Strange.dll"]), program(["KERNEL32.dll"], late=["Strange.dll"])):
            self.exe = exe
            self.stops("strange.dll", "DLLS", args=())
            self.assertFalse((self.root / "release").exists())

    def test_a_program_linked_with_newer_tools_than_the_library(self):
        self.exe = program(["KERNEL32.dll"], linker=(14, 50))
        self.stops("14.50", "14.44", "cxx-library.nsh", args=())
        self.assertFalse((self.root / "release").exists())


class WithTheCard(MadeUpPc):
    """--card: the voxxa that can use a graphics card. It is only to try."""
    def setUp(self):
        super().setUp()
        self.sdk = self.write("sdk/1.4.363.0/Bin/glslc.exe", "a made-up compiler").parents[1]
        self.write("sdk/1.4.363.0/Lib/vulkan-1.lib", "a made-up library")
        pinned = {name: hashlib.sha256((self.sdk / name).read_bytes()).hexdigest() for name in ("Bin/glslc.exe", "Lib/vulkan-1.lib")}
        self.answered, self.answers = [], 3
        for what in (mock.patch.object(bl, "SDK_PARTS", pinned), mock.patch.dict(os.environ, {"VULKAN_SDK": str(self.sdk)}),
                     mock.patch.object(bl, "card_answer", lambda exe: self.answered.append(exe) or self.answers)):
            what.start()
            self.addCleanup(what.stop)
        self.exe, self.cache = program(["KERNEL32.dll"], late=["vulkan-1.dll"]), CARD_CACHE

    def test_the_whole_way(self):
        self.says[f"git merge-base --is-ancestor {COMMIT} origin/main"] = NO  # a branch will do
        why, out = self.run_it("--card")
        self.assertIsNone(why)
        self.assertIn("only to try", out)
        line, env = self.shown[-1]
        self.assertEqual(line, "npm run tauri -- build --target x86_64-pc-windows-msvc --bundles nsis --ci --no-sign --features gpu-vulkan")
        include = f"{self.root.as_posix()}/src-tauri/cmake/gpu-vulkan.cmake"
        self.assertEqual((env["CMAKE_PROJECT_INCLUDE"], env["VULKAN_SDK"]), (include, str(self.sdk)))
        self.assertTrue((ROOT / "src-tauri/cmake/gpu-vulkan.cmake").is_file())
        self.assertEqual(self.answered, [self.release / "voxxa.exe"])
        self.assertEqual(sorted(p.name for p in (self.root / "release" / f"{VERSION}-card").iterdir()),
                         sorted([SETUP, f"{SETUP}.sha256", "THIRD-PARTY-NOTICES.txt"]), "no text for the release page")

    def test_the_usual_build_knows_nothing_of_it(self):
        self.exe, self.cache = program(["KERNEL32.dll"]), CACHE
        self.assertIsNone(self.run_it()[0])
        self.assertNotIn("vulkan", self.shown[-1][0] + self.shown[-1][1]["CMAKE_PROJECT_INCLUDE"])
        self.assertEqual(self.answered, [])

    def test_the_kit_is_the_one_that_was_looked_at(self):
        self.assertIsNone(self.run_it("--card", "--check")[0])
        self.write("sdk/1.4.363.0/Bin/glslc.exe", "another compiler")
        self.stops("glslc.exe", "1.4.363.0", args=("--card", "--check"))
        (self.sdk / "Bin/glslc.exe").unlink()
        self.stops("glslc.exe", bl.SDK_FILE, bl.SDK_SHA256, args=("--card", "--check"))
        with mock.patch.dict(os.environ, {"VULKAN_SDK": str(self.root / "sdk/1.4.999.0")}):
            self.stops("1.4.999.0", bl.SDK_FILE, args=("--card", "--check"))
        self.assertIsNone(self.run_it("--check")[0], "only the build with the card needs it")

    def test_a_whisper_of_the_other_kind_is_thrown_away_first(self):
        self.whisper(CACHE, PROJECT)
        self.assertIsNone(self.run_it("--card")[0])
        self.assertIn("cargo clean", self.shown[0][0])
        self.shown.clear()
        self.exe, self.cache = program(["KERNEL32.dll"]), CACHE
        self.assertIsNone(self.run_it()[0])
        self.assertIn("cargo clean", self.shown[0][0])

    def test_a_build_without_the_card_inside(self):
        self.cache = CACHE
        self.stops("without the graphics card", args=("--card",))
        self.exe, self.cache = program(["KERNEL32.dll"]), CARD_CACHE
        self.stops("without the graphics card", args=("--card",))
        self.assertFalse((self.root / "release").exists())

    def test_a_program_that_does_not_answer_as_it_should(self):
        for self.answers in (0, None, 0xC0000005):
            self.stops(WORD, args=("--card",))
            self.assertFalse((self.root / "release").exists())


@unittest.skipUnless(sys.platform == "win32", "a program that Windows runs")
class CardAnswer(unittest.TestCase):
    """The question itself, asked of a made-up program."""
    def ask(self, *lines, limit=60):
        with tempfile.TemporaryDirectory() as folder:
            made = Path(folder) / "voxxa.cmd"
            made.write_text("\n".join(["@echo off", *lines]), encoding="ascii")
            return bl.card_answer(made, limit)

    def test_it_asks_with_voxxas_own_word_an_empty_folder_and_a_file_that_is_not_there(self):
        self.assertEqual(self.ask(f'if not "%1"=="{WORD}" exit 9', 'if not exist "%~2\\" exit 8', 'if exist "%~2\\%3" exit 7',
                                  'if "%3"=="ggml-tiny.bin" exit 3'), 3)

    def test_its_input_stays_open_and_it_is_ended_at_the_limit(self):
        # voxxa's helper ends itself when its input closes. This one waits for a word that never comes.
        self.assertIsNone(self.ask("set /p word=", "exit 3", limit=2))


class OnlyTheProgram(MadeUpPc):
    """What build.yml asks after its own build: no other check, no build, on any PC."""
    def look(self, exe, *more):
        path = self.write("elsewhere/voxxa.exe", exe)
        with mock.patch.object(sys, "platform", "linux"):
            why, out = self.run_it("--program", str(path), *more, now=datetime.datetime(2027, 1, 10, 9, 0))
        self.assertEqual((self.asked, self.shown), ([], []))
        self.assertFalse((self.root / "release").exists())
        return why, out

    def test_a_good_one(self):
        why, out = self.look(program(["KERNEL32.dll", "MSVCP140.dll"]))
        self.assertIsNone(why)
        self.assertIn("14.44", out)

    def test_one_that_must_not_go_out(self):
        self.assertIn("strange.dll", self.look(program(["KERNEL32.dll", "Strange.dll"]))[0])
        why = self.look(program(["KERNEL32.dll"], linker=(14, 50)))[0]
        self.assertTrue("14.50" in why and "14.44" in why and "cxx-library.nsh" in why, why)
        self.assertIn("not a 64-bit Windows program", self.look(b"<html>")[0])

    def test_the_drivers_dll_only_when_first_used_and_only_in_the_build_with_the_card(self):
        late, first = program(["KERNEL32.dll"], late=["vulkan-1.dll"]), program(["KERNEL32.dll", "vulkan-1.dll"])
        self.assertIsNone(self.look(late, "--card")[0])
        self.assertIn("vulkan-1.dll", self.look(late)[0])
        # Asked for at the start, voxxa would not even open on a PC without a graphics driver.
        for more in ((), ("--card",)):
            self.assertIn("vulkan-1.dll", self.look(first, *more)[0])
        self.assertIn("vulkan-1.dll", self.look(program(["vulkan-1.dll"], late=["vulkan-1.dll"]), "--card")[0])
        self.assertIn("strange.dll", self.look(program(["KERNEL32.dll"], late=["vulkan-1.dll", "Strange.dll"]), "--card")[0])
        self.assertIn("without the graphics card", self.look(program(["KERNEL32.dll"]), "--card")[0])

    def test_no_file(self):
        why, _ = self.run_it("--program", str(self.root / "nothing.exe"))
        self.assertIn("nothing.exe", why)


class Program(unittest.TestCase):
    def test_who_linked_it_and_what_it_asks_for(self):
        self.assertEqual(bl.program(program(["KERNEL32.dll", "kernel32.dll", "MSVCP140.dll"], late=["Dxgi.dll"])),
                         ("14.44", {"kernel32.dll", "msvcp140.dll"}, {"dxgi.dll"}))
        self.assertEqual(bl.program(program([], linker=(14, 5))), ("14.5", set(), set()))

    def test_something_else(self):
        for data in (b"", b"<html>" * 100, program(["a.dll"], kind=0x10B), program(["a.dll"])[:0x40A]):
            with self.assertRaises(SystemExit):
                bl.program(data)

    @unittest.skipUnless(sys.platform == "win32", "Python itself is a Windows program there")
    def test_a_real_program(self):
        linker, names, _ = bl.program(Path(sys.executable).read_bytes())
        self.assertRegex(linker, r"^14\.\d+$")
        self.assertIn("kernel32.dll", names)

    def test_the_list_names_microsofts_library_and_nothing_twice(self):
        self.assertLessEqual({"msvcp140.dll", "msvcp140_1.dll"}, bl.DLLS)
        self.assertTrue(all(name == name.lower() and name.endswith(".dll") for name in bl.DLLS))
        self.assertNotIn("vulkan-1.dll", bl.DLLS, "not every PC has it")


class Script(unittest.TestCase):
    def test_a_stand_in_takes_the_place_of_every_program_it_starts(self):
        source = (ROOT / "scripts/release/build_local.py").read_text(encoding="utf-8")
        self.assertEqual(len(re.findall(r"subprocess\.\w+\(", source)), 3, "one in asked, one in shown, one in card_answer")
        self.assertNotRegex(source, r"(?i)\bgh\b|urllib\.request|http\.client|signer|upload\(")

    def test_the_page_for_people_says_what_the_script_and_the_setup_file_say(self):
        page = (ROOT / "docs/RELEASING.md").read_text(encoding="utf-8")
        source = (ROOT / "scripts/release/build_local.py").read_text(encoding="utf-8")
        for number in set(re.findall(r"RELEASING\.md, section (\d)", source)):
            self.assertIn(f"\n## {number}. ", page)
        for command in ("build_local.py --check`", "build_local.py`", "build_local.py --try`", "build_local.py --card`"):
            self.assertIn(f"python -I scripts/release/{command}", page)
        hook = (ROOT / "src-tauri/installer/cxx-library.nsh").read_text(encoding="utf-8")
        for words in ("voxxa needs a free helper file from Microsoft", "I couldn't get the helper file from Microsoft. Check the internet, then open this file again."):
            self.assertIn(words, page)
            self.assertIn(words, hook)
        self.assertIn(f"`{bl.SDK_FILE}`", page)
        self.assertIn(bl.SDK_SHA256, page)
        lowest = re.search(r"VOXXA_LOWEST_MINOR (\d+)", hook)[1]
        self.assertIn(f"shows 14.{lowest} or higher", page)
        # winget alone brings the newest LLVM, and the build stops with that one.
        self.assertIn(f"\nwinget install -e --id LLVM.LLVM --version {bl.LLVM}\n", page)
        self.assertLess(int(bl.LLVM.split(".")[0]), bl.LLVM_TOO_NEW)

    def test_git_does_not_see_the_folder_it_makes(self):
        self.assertIn("\n/release/\n", (ROOT / ".gitignore").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
