#!/usr/bin/env python3
"""Compile the plugin that gives voxxa's setup its look: src-tauri/installer/look/voxxalook.c. It takes seconds.

  python -I scripts/release/setup_look.py            voxxalook.dll beside its source, where look.nsh finds it
  python -I scripts/release/setup_look.py --trial FILE    one for pictures of a trial setup, never for a church: the variable
                                                     VOXXALOOK_TRIAL says what Windows would (moving, still, contrast)

The tools are Microsoft's C++ build tools, as for voxxa itself. Standard library only.
"""
import argparse
import os
import subprocess
import sys
import tempfile
from pathlib import Path

LOOK = Path(__file__).resolve().parents[2] / "src-tauri/installer/look"
PLUGIN = LOOK / "voxxalook.dll"
# Windows' own: a PC that has nothing else has these.
LIBRARIES = "kernel32.lib user32.lib gdi32.lib comctl32.lib gdiplus.lib shlwapi.lib".split()


def tools():
    """The settings under which the compiler makes 32-bit programs, or None when it is not on this PC."""
    vswhere = Path(os.environ.get("ProgramFiles(x86)", "")) / "Microsoft Visual Studio/Installer/vswhere.exe"
    if not vswhere.is_file():
        return None
    place = subprocess.run([str(vswhere), "-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                            "-property", "installationPath"], stdout=subprocess.PIPE, encoding="utf-8").stdout.strip()
    ready = Path(place) / "VC/Auxiliary/Build/vcvarsamd64_x86.bat"
    if not place or not ready.is_file():
        return None
    says = subprocess.run(f'cmd /d /s /c ""{ready}" >nul && set"', stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, encoding="oem").stdout
    return dict(line.split("=", 1) for line in says.splitlines() if "=" in line[1:])


def run(env, folder, *command):
    done = subprocess.run(command, cwd=folder, env=env, shell=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="oem")
    if done.returncode:
        sys.exit(f"{command[0]} stopped: {done.stdout}")


def make(into, env, trial=False):
    with tempfile.TemporaryDirectory() as folder:
        # /MT puts Microsoft's library inside: the PC may be the one that lacks it.
        run(env, folder, "cl", "/nologo", "/c", "/O2", "/MT", "/W4", "/WX", "/wd4100", "/Brepro", *["/DTRIAL"] * trial, str(LOOK / "voxxalook.c"))
        run(env, folder, "rc", "/nologo", "/fo", "voxxalook.res", str(LOOK / "voxxalook.rc"))
        run(env, folder, "link", "/nologo", "/DLL", "/Brepro", "/MANIFEST:NO", "/OUT:voxxalook.dll", "voxxalook.obj", "voxxalook.res", *LIBRARIES)
        Path(into).write_bytes((Path(folder) / "voxxalook.dll").read_bytes())


def main(args):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    p.add_argument("--trial", type=Path, metavar="FILE", help="for pictures of a trial setup only")
    a = p.parse_args(args)
    env = tools()
    if not env:
        sys.exit("Microsoft's C++ build tools are not there: install the Build Tools for Visual Studio 2022 with "
                 "\"Desktop development with C++\".")
    made = a.trial or PLUGIN
    made.unlink(missing_ok=True)  # an older one is never taken for the new one
    make(made, env, bool(a.trial))
    print(made)


if __name__ == "__main__":
    main(sys.argv[1:])
