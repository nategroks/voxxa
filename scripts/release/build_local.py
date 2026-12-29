#!/usr/bin/env python3
"""Make voxxa's setup file for Windows on this PC. docs/RELEASING.md, section 8, says what to do before and after.

  python -I scripts/release/build_local.py --check    only look whether this PC can make it: seconds
  python -I scripts/release/build_local.py            make it: about an hour, and the PC is busy all that time
  python -I scripts/release/build_local.py --try      the same from a commit that is not on main yet: to try, not to hand on
  python -I scripts/release/build_local.py --card     the voxxa that can use a graphics card, from any commit: to try, not to hand on
  python -I scripts/release/build_local.py --program FILE    only look at a voxxa.exe that is made already, as build.yml does

It ends with a folder release/VERSION: the setup file, its SHA-256, the licence texts of others and a text for the release
page. It uploads nothing, signs nothing and never asks for a key. Standard library only.
"""
import argparse
import datetime
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/release"))  # -I leaves this folder out
from winget_manifest import fill, sha256_of  # noqa: E402

TARGET = "x86_64-pc-windows-msvc"
OPTIMISED = "-MD -O2 -Ob2 -DNDEBUG"  # as in build.yml; docs/RELEASING.md, section 7

# The LLVM that whisper.cpp was built with here. With 23.1.4 the bindings came out empty: whisper-rs-sys reads the headers with an
# older bindgen, and the build then stops with some sixty errors that do not name the reason.
LLVM, LLVM_TOO_NEW = "20.1.8", 23

# Every DLL that voxxa.exe asks Windows for when it starts. One that a church's PC does not have, and voxxa does not start
# there, while it does on this PC. So a new name stops the build. Before you add it: is it part of Windows (since which
# version?), or does our setup file bring it?
DLLS = set("""
    advapi32.dll bcrypt.dll bcryptprimitives.dll combase.dll comctl32.dll crypt32.dll d3d12.dll dbghelp.dll directml.dll
    dwmapi.dll dxcore.dll dxgi.dll gdi32.dll imm32.dll iphlpapi.dll kernel32.dll ntdll.dll ole32.dll oleaut32.dll
    setupapi.dll shell32.dll shlwapi.dll user32.dll ws2_32.dll
    api-ms-win-core-path-l1-1-0.dll api-ms-win-core-synch-l1-2-0.dll api-ms-win-core-winrt-error-l1-1-0.dll
    api-ms-win-crt-convert-l1-1-0.dll api-ms-win-crt-environment-l1-1-0.dll api-ms-win-crt-filesystem-l1-1-0.dll
    api-ms-win-crt-heap-l1-1-0.dll api-ms-win-crt-locale-l1-1-0.dll api-ms-win-crt-math-l1-1-0.dll
    api-ms-win-crt-runtime-l1-1-0.dll api-ms-win-crt-stdio-l1-1-0.dll api-ms-win-crt-string-l1-1-0.dll
    api-ms-win-crt-time-l1-1-0.dll api-ms-win-crt-utility-l1-1-0.dll
    msvcp140.dll msvcp140_1.dll
""".split())  # the last line is Microsoft's C++ library: the setup file gets it (src-tauri/installer/cxx-library.nsh)
# It comes with the driver of a graphics card, so not every PC has it. voxxa may ask for it later, when it tries the card, and
# only in the build that can use one; never at the start.
CARD_DLL = "vulkan-1.dll"

# The kit for that build, the Vulkan SDK, as LunarG's own list names it (https://vulkan.lunarg.com/sdk/files.json).
SDK = "1.4.363.0"
SDK_FILE, SDK_SHA256 = f"vulkansdk-windows-X64-{SDK}.exe", "94a82d378f7a5e3e54c9db7d2fb7016af136e14ac0a18dbf0f2f67a36352d141"
# What it puts into voxxa: the compiler of the card's programs, and the names in the driver's DLL. SHA-256 of both once installed.
SDK_PARTS = {
    "Bin/glslc.exe": "644fe20877b3f54bc8ec7b421632db56f04555f3251bd053919d87e157ad856f",
    "Lib/vulkan-1.lib": "02caa31b8665a79f327cbfe97286fd7d0017c0b1f9b39eb78687b7a509de52b3",
}

# Settings of this PC that would make another program than the one from GitHub, or that hold a key.
NOT_OURS = re.compile(
    r"(CMAKE|WHISPER|GGML|ORT|TAURI|VITE|AZURE|SIGNPATH|RUSTC|CARGO_(BUILD|TARGET|PROFILE|ENCODED))_.*"
    r"|((HOST|TARGET)_)?(CC|CXX|AR|CFLAGS|CXXFLAGS|ARFLAGS)(_.*)?"
    r"|RUSTC|RUSTFLAGS|_?(CL|LINK)_?|STATIC_VCRUNTIME|NODE_(ENV|OPTIONS)")


def asked(*command):
    """(whether it went well, what it said), of a program that only answers."""
    try:
        done = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, encoding="utf-8", errors="replace")
    except OSError:  # there is no such program
        return False, ""
    return done.returncode == 0, (done.stdout if done.returncode == 0 else done.stdout + done.stderr).strip()


def shown(command, env):
    """Whether it went well, of a program that takes long: you see what it writes."""
    # which: npm is npm.cmd, and Windows does not find that by the short name.
    return subprocess.run([shutil.which(command[0]), *command[1:]], cwd=ROOT, env=env).returncode == 0


def read(name):
    return (ROOT / name).read_text(encoding="utf-8")


# --- before the build ---

def bash():
    """Git's own bash. The one that Windows finds by its name may be Linux's (WSL), and that one sees other paths."""
    return Path(asked("git", "--exec-path")[1]).parents[2] / "bin/bash.exe"


def check_tools():
    for tool, name in {"git": "Git for Windows", "cargo": "Rust", "npm": "Node.js", "cmake": "CMake"}.items():
        if not shutil.which(tool):
            sys.exit(f"{tool} is not there: install {name}, then open a new window.")
    if not bash().is_file():
        sys.exit("Git's bash is not there: install Git for Windows with its usual settings.")
    # One more program for the C++ inside voxxa: it reads the headers for Rust.
    standard = Path(os.environ.get("ProgramFiles", "")) / "LLVM/bin/libclang.dll"
    named = os.environ.get("LIBCLANG_PATH")
    if not (named or shutil.which("clang") or standard.is_file()):
        sys.exit(f"clang is not there: install LLVM {LLVM}, or name the folder of libclang.dll in LIBCLANG_PATH.")
    check_llvm(Path(named or standard))
    pinned = re.search(r"toolchain: (\S+)", read(".github/workflows/build.yml"))[1]
    has = asked("cargo", "--version")[1]
    if not has.startswith(f"cargo {pinned} "):
        sys.exit(f"voxxa is built with Rust {pinned}, and here is {has or 'none'}: rustup default {pinned}")
    vswhere = Path(os.environ.get("ProgramFiles(x86)", "")) / "Microsoft Visual Studio/Installer/vswhere.exe"
    place = asked(str(vswhere), "-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                  "-property", "installationPath")[1]
    if not place:
        sys.exit("Microsoft's C++ build tools are not there: install the Build Tools for Visual Studio 2022 with "
                 "\"Desktop development with C++\".")
    check_library((Path(place) / "VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt").read_text().strip(), "This PC's C++ build tools are")


def check_llvm(library):
    """The clang beside the libclang.dll that the build takes, or else the one that Windows finds, says which LLVM it is."""
    folder = library.parent if library.suffix.lower() == ".dll" else library
    for clang in str(folder / "clang.exe"), "clang":
        fine, says = asked(clang, "--version")
        version = re.search(r"clang version (\d+)\S*", says) if fine else None
        if version:
            break
    if version and int(version[1]) >= LLVM_TOO_NEW:
        sys.exit(f"{version[0]} is too new, and the build would stop: take LLVM off this PC, then "
                 f"winget install -e --id LLVM.LLVM --version {LLVM}")


def check_library(tools, who):
    """The library that the setup file asks for must not be older than the build tools: the reason is in cxx-library.nsh."""
    lowest = int(re.search(r"!define VOXXA_LOWEST_MINOR (\d+)", read("src-tauri/installer/cxx-library.nsh"))[1])
    if tuple(map(int, tools.split(".")[:2])) > (14, lowest):
        sys.exit(f"{who} {tools}, and the setup file is content with a C++ library of 14.{lowest}, which is older: "
                 "raise the number in src-tauri/installer/cxx-library.nsh and cxx-library.wxs first.")


def sdk():
    return Path(os.environ.get("VULKAN_SDK") or f"C:/VulkanSDK/{SDK}")


def check_sdk():
    for name, sha in SDK_PARTS.items():
        part = sdk() / name
        if sdk().name != SDK or not part.is_file() or sha256_of(part).lower() != sha:
            sys.exit(f"{part} is not the one of the Vulkan SDK {SDK}: get {SDK_FILE} from https://vulkan.lunarg.com/sdk/home, "
                     f"look whether its SHA-256 is {SDK_SHA256}, and open it.")


def check_packages():
    """node_modules is what package-lock.json says. npm ci makes it so, but it deletes the folder first: that is for you to do."""
    lock = json.loads(read("package-lock.json"))["packages"]
    try:
        there = json.loads(read("node_modules/.package-lock.json"))["packages"]
    except FileNotFoundError:
        there = {}
    for name, package in lock.items():
        # Packages for other systems are optional, and npm leaves them out.
        if name and (package["version"] != there[name]["version"] if name in there else not package.get("optional")):
            sys.exit(f"{name} is not the one of package-lock.json: npm.cmd ci")


def check_tree(when=""):
    fine, changed = asked("git", "status", "--porcelain")
    if not fine:
        sys.exit(f"git gave no answer: {changed}")
    if changed:
        names = [line.split(maxsplit=1)[1] for line in changed.splitlines()]
        sys.exit(f"The setup file is made from a commit, and these files differ from it{when}: {', '.join(names)}")
    # Git says nothing about a file that .gitignore names, but the build takes it: Vite copies all of public into voxxa.
    fine, ignored = asked("git", "status", "--ignored", "--porcelain", "--", "public", "src", "src-tauri", "index.html", "stage.html", ".env*")
    if not fine:
        sys.exit(f"git gave no answer: {ignored}")
    # The plugin that paints the setup is not in git either, but every build makes it new.
    names = [line[3:] for line in ignored.splitlines() if line[3:] not in ("src-tauri/target/", "src-tauri/installer/look/voxxalook.dll")]
    if names:
        sys.exit(f"Git ignores these files, but they could get into the setup file{when}: {', '.join(names)}. "
                 "Move them out of the repository.")


def as_read(version):
    """A version as people read it (docs/RELEASING.md, section 2): 101.2.0 is R101.2, and one before 101 stays as it is."""
    return "R" + version.removesuffix(".0") if int(version.split(".")[0]) >= 101 else version


def check_commit(commit, version):
    # voxxa is under the GPL: who gets the program can get its source, and main on GitHub is where it is.
    if not asked("git", "merge-base", "--is-ancestor", commit, "origin/main")[0]:
        sys.exit(f"The commit {commit[:9]} is not on main on GitHub: merge it, then git pull; or make a file only to try, with --try.")
    fine, out = asked("git", "rev-parse", "-q", "--verify", f"refs/tags/v{version}^{{commit}}")
    if fine and out != commit:
        sys.exit(f"voxxa {version} is out already, from another commit: raise the version first (docs/RELEASING.md, section 2).")


def first_checks(now, only_try, card):
    """(version, commit), or the first thing that is wrong, in one sentence."""
    if sys.platform != "win32":
        sys.exit("This makes the setup file for Windows, and only on Windows.")
    # On a Sunday morning a PC may be needed for a service, and a build takes about an hour.
    if now.weekday() == 6 and 5 <= now.hour < 13:
        sys.exit("It is Sunday morning, and a PC may be needed for a service: start again after 13:00.")
    check_tools()
    if card:
        check_sdk()
    check_packages()
    check_tree()
    commit = asked("git", "rev-parse", "HEAD")[1]
    version = json.loads(read("src-tauri/tauri.conf.json"))["version"]
    if not only_try:
        check_commit(commit, version)
    if not asked(sys.executable, "-I", "scripts/release/test_version.py")[0]:
        sys.exit("The files do not all name the same version: python -I scripts/release/test_version.py")
    fine, why = asked(sys.executable, "-I", "scripts/release/third_party_notices.py", "--check")
    if not fine:
        sys.exit(why)
    return version, commit


# --- the build ---

def environment(mine, card=False):
    """The environment of the build: this PC's, without what is not ours, and with build.yml's settings for whisper.cpp."""
    env = {name: value for name, value in mine.items() if not NOT_OURS.fullmatch(name)}
    if card:
        env["VULKAN_SDK"] = str(sdk())
    return {
        **env,
        "CMAKE_C_FLAGS_RELEASE": OPTIMISED,
        "CMAKE_CXX_FLAGS_RELEASE": OPTIMISED,
        # For every processor with AVX2, not for this PC's. The card's file brings the same along.
        "CMAKE_PROJECT_INCLUDE": f"{ROOT.as_posix()}/src-tauri/cmake/{'gpu-vulkan' if card else 'ggml-portable'}.cmake",
        "CARGO_TARGET_DIR": str(ROOT / "src-tauri/target"),
        # Empty, not absent: cargo takes it instead of the rustflags in its settings file, where target-cpu=native may stand.
        "CARGO_ENCODED_RUSTFLAGS": "",
    }


def release_folder():
    return ROOT / "src-tauri/target" / TARGET / "release"


def whisper_caches():
    return list(release_folder().glob("build/whisper-rs-sys-*/out/build/CMakeCache.txt"))


def whisper_trouble(card):
    """Why the whisper.cpp that is built here must not go to a church, or ""."""
    caches = whisper_caches()
    if len(caches) != 1:
        return f"there are {len(caches)} builds of whisper.cpp, and one was expected"
    settings = caches[0].read_text(encoding="utf-8", errors="replace")
    if not re.search(r"^GGML_NATIVE:BOOL=OFF$", settings, re.M):
        return "whisper.cpp is built for the processor of this PC (GGML_NATIVE)"
    if bool(re.search(r"^GGML_VULKAN:\w+=ON$", settings, re.M)) != card:
        return f"whisper.cpp is built {'without' if card else 'with'} the graphics card"
    projects = "\n".join(p.read_text(encoding="utf-8", errors="replace") for p in caches[0].parent.rglob("*.vcxproj"))
    kinds = set(re.findall(r"<EnableEnhancedInstructionSet>(.*?)<", projects)) | set(re.findall(r"[-/](?:arch:|march=)[\w.-]+", projects))
    if kinds != {"AdvancedVectorExtensions2"}:
        return f"whisper.cpp is built for {', '.join(sorted(kinds)) or 'no kind of processor'}, not for AVX2 alone"
    fine, says = asked(str(bash()), "scripts/ci/check-msvc-release-flags.sh", release_folder().relative_to(ROOT).as_posix())
    return "" if fine else f"whisper.cpp is slow: {says}"


def program(data):
    """(version of the linker, DLLs asked for at the start, DLLs asked for later, when first used) of a 64-bit Windows program.

    https://learn.microsoft.com/en-us/windows/win32/debug/pe-format has the numbers."""
    def number(at, size=4):
        if at + size > len(data):
            raise ValueError
        return int.from_bytes(data[at:at + size], "little")

    try:
        start = number(0x3C)
        head = start + 24
        if data[start:start + 4] != b"PE\0\0" or number(start + 4, 2) != 0x8664 or number(head, 2) != 0x20B or number(head + 108) < 14:
            raise ValueError
        rows = head + number(start + 20, 2)
        sections = [(number(at + 12), number(at + 16), number(at + 20)) for at in range(rows, rows + 40 * number(start + 6, 2), 40)]

        def place(address):
            return next(address - first + there for first, size, there in sections if first <= address < first + size)

        first, late = set(), set()
        for names, table, row, name in (first, 1, 20, 12), (late, 13, 32, 4):
            address = number(head + 112 + 8 * table)
            at = place(address) if address else 0
            while at and number(at + name):
                text = place(number(at + name))
                names.add(data[text:data.index(b"\0", text)].decode("ascii").lower())
                at += row
    except (ValueError, StopIteration):
        sys.exit("voxxa.exe is not a 64-bit Windows program.")
    return f"{data[head + 2]}.{data[head + 3]}", first, late


def check_program(path, card=False):
    """Would this voxxa.exe start on a church's PC, with the C++ library that the setup file asks for? The linker's version."""
    if not path.is_file():
        sys.exit(f"There is no {path}.")
    linker, first, late = program(path.read_bytes())
    check_library(linker, "voxxa.exe is linked with C++ build tools")
    strange = first - DLLS | late - DLLS - ({CARD_DLL} if card else set())
    if strange:
        sys.exit(f"voxxa.exe asks for a DLL that nobody has looked at: {', '.join(sorted(strange))} (DLLS in scripts/release/build_local.py)")
    if card and CARD_DLL not in late:
        sys.exit(f"voxxa.exe is built without the graphics card: it never asks for {CARD_DLL}.")
    return linker


def card_answer(voxxa, limit=60):
    """voxxa's own question to the graphics card, with a file that is not there. Its exit code, or None after `limit` seconds."""
    # Its input stays open meanwhile: when that closes, voxxa's helper takes it that voxxa itself is gone, and ends.
    with tempfile.TemporaryDirectory() as empty, subprocess.Popen(
            [voxxa, "--gpu-listen", empty, "ggml-tiny.bin"], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            creationflags=subprocess.CREATE_NO_WINDOW) as helper:
        try:
            return helper.wait(limit)
        except subprocess.TimeoutExpired:
            helper.kill()


def check_result(card):
    trouble = whisper_trouble(card)
    if trouble:
        sys.exit(f"The setup file is not good: {trouble}.")
    voxxa = release_folder() / "voxxa.exe"
    check_program(voxxa, card)
    if card:
        code = card_answer(voxxa)
        if code != 3:  # "that did not work", said in good order
            sys.exit(f"voxxa.exe --gpu-listen should end with 3 when its file is not there, and it "
                     f"{'did not end' if code is None else f'ended with {code}'}.")


def put_back():
    """The build writes these files again, with other line ends, and for git that is a change."""
    asked("git", "checkout", "--", "src-tauri/gen/schemas")
    # A person writes in this one. When its words changed meanwhile it stays, and check_tree stops at it.
    if asked("git", "diff", "--quiet", "--", "src-tauri/Cargo.toml")[0]:
        asked("git", "checkout", "--", "src-tauri/Cargo.toml")


def build(commit, card):
    """Build, look at what came out, and return the setup file."""
    env = environment(os.environ, card)
    if whisper_caches() and whisper_trouble(card):
        # cargo does not build whisper.cpp again when only its settings change.
        if not shown(["cargo", "clean", "--manifest-path", "src-tauri/Cargo.toml", "--release", "--target", TARGET, "-p", "whisper-rs-sys"], env):
            sys.exit("cargo could not throw away the old whisper.cpp.")
    if not shown([sys.executable, "-I", "scripts/release/setup_look.py"], env):
        sys.exit("The plugin that paints the setup's pages did not compile (scripts/release/setup_look.py): the reason is above.")
    # An older setup file is never taken for the new one.
    setups = release_folder() / "bundle/nsis"
    for old in setups.glob("*-setup.exe"):
        old.unlink()
    try:
        built = shown(["npm", "run", "tauri", "--", "build", "--target", TARGET, "--bundles", "nsis", "--ci", "--no-sign",
                       *["--features", "gpu-vulkan"] * card], env)
    finally:
        put_back()
    if not built:
        sys.exit("The build stopped: the reason is above.")
    check_tree(" since the build began")
    if asked("git", "rev-parse", "HEAD")[1] != commit:
        sys.exit("The repository went to another commit during the build: start again.")
    check_result(card)
    made = list(setups.glob("*-setup.exe"))
    if len(made) != 1:
        sys.exit(f"There are {len(made)} setup files in {setups}, and one was expected.")
    return made[0]


def main(args, now=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    p.add_argument("--check", action="store_true", help="only the first checks; make nothing")
    p.add_argument("--try", action="store_true", dest="only_try", help="from a commit that is not on main yet; not to hand on")
    p.add_argument("--program", type=Path, metavar="FILE", help="only look at this voxxa.exe: its linker and its DLLs")
    p.add_argument("--card", action="store_true", help="the voxxa that can use a graphics card; from any commit, not to hand on")
    a = p.parse_args(args)
    if a.program:
        print(f"{a.program}: linked with {check_program(a.program, a.card)}, and it asks for no DLL that nobody has looked at.")
        return
    only_try = a.only_try or a.card
    version, commit = first_checks(now or datetime.datetime.now(), only_try, a.card)
    folder = ROOT / "release" / (version + ("-card" if a.card else "-try" if a.only_try else ""))
    if folder.exists():
        sys.exit(f"{folder} is there already: move it away or delete it.")
    print(f"voxxa {version} from {commit[:9]}: this PC can make it.", flush=True)
    if a.check:
        return

    setup = build(commit, a.card)
    sha = sha256_of(setup)
    text = fill(read("docs/releases/setup-file-body.md"), {"__VERSION__": as_read(version), "__FILE__": setup.name, "__SHA256__": sha, "__COMMIT__": commit})
    folder.mkdir(parents=True)
    shutil.copy2(setup, folder)
    shutil.copy2(ROOT / "THIRD-PARTY-NOTICES.txt", folder)
    (folder / f"{setup.name}.sha256").write_bytes(f"{sha}  {setup.name}\n".encode())
    if only_try:
        print(f"\n{folder}\nThis one is only to try. Do not hand it on.")
        return
    (folder / "release-text.md").write_bytes(text.encode("utf-8"))
    print(f"\n{folder}\nNow try the setup file on a clean PC: docs/RELEASING.md, section 9.")


if __name__ == "__main__":
    main(sys.argv[1:])
