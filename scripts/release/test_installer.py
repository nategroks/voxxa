"""The setup file's look for Microsoft's C++ library, before it copies anything. No setup file is ever started here.

The rule is read out of the two files that carry it and tried on made-up versions. On a PC where Tauri has put its tools,
the files are compiled too, into a temporary folder.

  python -m unittest discover -s scripts/release -v
"""
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TAURI = ROOT / "src-tauri"
NSIS = TAURI / "installer" / "cxx-library.nsh"
MSI = TAURI / "installer" / "cxx-library.wxs"
TOOLS = Path(os.environ.get("LOCALAPPDATA", "")) / "tauri"
MAKENSIS = TOOLS / "NSIS" / "makensis.exe"
WIX = TOOLS / "WixTools314"

START = "Function VoxxaCxxLibrary"
BEFORE = "voxxa needs a free part from Microsoft. I'll get it now. Windows will ask if that's OK. Press “Yes”."
FAILED = "I couldn't get the part from Microsoft. Check the internet, then open this file again."

# What Windows says is there: (Installed, Major, Minor), None for a value that is missing; and may the setup go on?
VERSIONS = [
    ("none", (None, None, None), False),
    ("taken off again", (0, 14, 44), False),
    ("14.0", (1, 14, 0), False),
    ("14.29", (1, 14, 29), False),
    ("14.39", (1, 14, 39), False),
    ("14.40", (1, 14, 40), False),
    ("14.43", (1, 14, 43), False),
    ("14.44", (1, 14, 44), True),
    ("14.50", (1, 14, 50), True),
    ("no Major", (1, None, 44), False),
    ("no Minor", (1, 14, None), False),
]


def code(path):
    """The lines that do something: no comments, no empty lines."""
    lines = (line.strip() for line in path.read_text(encoding="utf-8").splitlines())
    return [line for line in lines if line and not line.startswith(";")]


def asks_for_the_library(values):
    """Runs the first lines of the NSIS function: read three numbers, compare. "" counts as 0, as it does in NSIS."""
    lines = code(NSIS)
    names = dict(re.findall(r'^!define (\w+) "?([^"]+)"?$', "\n".join(lines), re.M))
    lines = [re.sub(r"\$\{(\w+)\}", lambda m: names.get(m[1], m[0]), line) for line in lines]
    there, box = dict(zip(("Installed", "Major", "Minor"), values)), {}
    for line in lines[lines.index(START) + 1:]:
        read = re.fullmatch(r'ReadRegDWORD (\$\d) HKLM "SOFTWARE\\Microsoft\\VisualStudio\\14.0\\VC\\Runtimes\\X64" "(\w+)"', line)
        test = re.fullmatch(r"\$\{(?:If|OrIf)\} (\$\d) (<>|<) (\d+)", line)
        if read:
            box[read[1]] = there[read[2]] or 0
        elif test:
            if box[test[1]] != int(test[3]) if test[2] == "<>" else box[test[1]] < int(test[3]):
                return True
        elif line != "SetRegView 64":
            return False
    raise AssertionError("the function has no end")


def msi_goes_on(values):
    """The MSI's condition: Windows Installer compares two texts letter by letter, and a missing one is empty."""
    lowest = re.search(r'<!\[CDATA\[Installed OR VOXXACXXLIBRARY >= "(v[\d.]+)"\]\]>', MSI.read_text(encoding="utf-8"))[1]
    installed, major, minor = values
    return (f"v{major}.{minor}.35211.00" if installed and None not in values else "") >= lowest


class CxxLibrary(unittest.TestCase):
    def test_which_versions_are_good_enough(self):
        for name, values, good in VERSIONS:
            with self.subTest(name):
                self.assertEqual(asks_for_the_library(values), not good)
                self.assertEqual(msi_goes_on(values), good)

    def test_look_get_check_start_and_only_then_go_on(self):
        text = "\n".join(code(NSIS))
        order = [START, "SetRegView 64", "ReadRegDWORD", BEFORE.split(".")[0], "Banner::show", "URLDownloadToFileW", "Get-AuthenticodeSignature",
                 "ExecWait", "voxxa_no_library:", "Quit", "voxxa_has_library:", "StrCpy $VoxxaLibraryIsThere 1", "FunctionEnd"]
        found = [text.index(part) for part in order]
        self.assertEqual(found, sorted(found))
        self.assertNotRegex(text, r"(?m)^(File|WriteReg|WriteUninstaller|CreateShortcut)", "nothing of voxxa is written here")

    def test_it_looks_before_the_first_page_and_a_silent_setup_before_the_first_file(self):
        # One of Tauri's pages takes an older voxxa off. A church must not lose that one when the library then does not come.
        lines = code(NSIS)
        self.assertIn(f"!define MUI_CUSTOMFUNCTION_GUIINIT {START.split()[1]}", lines)
        self.assertEqual(lines[lines.index("!macro NSIS_HOOK_PREINSTALL"):], [
            "!macro NSIS_HOOK_PREINSTALL", "${If} $VoxxaLibraryIsThere <> 1", f"Call {START.split()[1]}", "SetOutPath $INSTDIR", "${EndIf}", "!macroend"])
        look = lines[lines.index(START):lines.index("FunctionEnd")]
        self.assertNotIn("SetOutPath $INSTDIR", look, "it would make voxxa's folder before a person has chosen one")
        self.assertEqual(look[-2:], ["${EndIf}", "StrCpy $VoxxaLibraryIsThere 1"], "who has said yes once is not asked again")

    def test_it_comes_from_microsoft_over_https_and_restarts_nothing(self):
        text = "\n".join(code(NSIS))
        self.assertEqual(re.findall(r"\w+://[^\"]+", text), ["https://aka.ms/vc14/vc_redist.x64.exe"])
        self.assertNotIn("NSISdl", text, "it speaks plain HTTP, also when the address says https")
        self.assertIn('/install $3 /norestart', text)

    def test_every_step_that_fails_ends_the_setup(self):
        lines = code(NSIS)
        steps = [i for i, line in enumerate(lines) if re.match(r"System::Call 'urlmon|nsExec::Exec|ExecWait", line)]
        self.assertEqual(len(steps), 3)
        for i in steps[:2]:
            after = [line for line in lines[i + 1:i + 3] if line != "Pop $0"][0]
            self.assertEqual(after, "StrCmp $0 0 0 voxxa_no_library", lines[i])
        after = lines[steps[2] - 1:lines.index("voxxa_has_library:") + 1]
        self.assertEqual([after[0], *after[2:]], [
            "ClearErrors", "IfErrors voxxa_no_library",
            "StrCmp $0 0 voxxa_has_library", "StrCmp $0 1638 voxxa_has_library", "StrCmp $0 3010 voxxa_has_library",
            "voxxa_no_library:", "Banner::destroy", "SetOutPath $TEMP", "RMDir $INSTDIR", after[10], "SetErrorLevel 2", "Quit", "voxxa_has_library:"])
        self.assertTrue(after[10].startswith("MessageBox"))

    def test_what_it_says_and_that_a_silent_setup_says_nothing(self):
        text = NSIS.read_text(encoding="utf-8")
        self.assertTrue(text.isascii(), "NSIS reads the quotes wrong when they are typed in")
        text = text.replace("${U+201C}", "“").replace("${U+201D}", "”")
        boxes = re.findall(r'MessageBox \S+ "([^"]+)"(.*)', text)
        self.assertEqual(boxes, [(BEFORE, " /SD IDOK"), (FAILED, " /SD IDOK")])
        self.assertRegex(text, r"\$\{If\} \$\{Silent\}\s+StrCpy \$3 /quiet")
        self.assertRegex(text, r"\$\{IfNot\} \$\{Silent\}\s+Banner::show")

    def test_tauri_puts_both_files_in(self):
        windows = json.loads((TAURI / "tauri.conf.json").read_text(encoding="utf-8"))["bundle"]["windows"]
        self.assertEqual(TAURI / windows["nsis"]["installerHooks"], NSIS)
        self.assertEqual([TAURI / path for path in windows["wix"]["fragmentPaths"]], [MSI])
        for name in windows["wix"]["componentGroupRefs"]:
            self.assertIn(f'<ComponentGroup Id="{name}"', MSI.read_text(encoding="utf-8"))

    def test_the_msi_names_microsofts_page(self):
        message = re.search(r'<Condition Message="([^"]+)"', MSI.read_text(encoding="utf-8"))[1]
        self.assertIn("https://aka.ms/vc14/vc_redist.x64.exe", message)


@unittest.skipUnless(sys.platform == "win32", "Windows checks the signature")
class Signature(unittest.TestCase):
    def says(self, body, **more):
        """The exit code of the macro's own command, for a file with these bytes, on a PC with `more` in its environment (in capitals)."""
        lines = code(NSIS)
        line = next(line for line in lines if line.startswith("nsExec::Exec"))
        # What the setup takes out of its environment before that, its PowerShell does not get.
        gone = re.findall(r"""^System::Call 'kernel32::SetEnvironmentVariableW\(w "(\w+)", p 0\)'$""", "\n".join(lines[:lines.index(line)]), re.M)
        env = {name: value for name, value in {**os.environ, **more}.items() if name not in map(str.upper, gone)}
        command = line[line.index("`") + 1:line.rindex("`")].replace("$$", "$")
        command = command.replace("$SYSDIR", str(Path(os.environ["SystemRoot"]) / "SysWOW64"))
        with tempfile.TemporaryDirectory() as folder:
            if body is not None:
                (Path(folder) / "vc_redist.x64.exe").write_bytes(body)
            return subprocess.run(command, cwd=folder, env=env, capture_output=True).returncode

    def signed(self):
        edge = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft/Edge/Application/msedge.exe"
        if not edge.is_file():
            self.skipTest("no file signed by Microsoft Corporation at hand")
        return edge.read_bytes()

    def test_a_setup_started_from_powershell_7(self):
        # That one hands the folders of its own modules on, and Windows' PowerShell takes the module from there and cannot load it.
        with tempfile.TemporaryDirectory() as folder:
            module = Path(folder) / "Microsoft.PowerShell.Security"
            module.mkdir()
            (module / f"{module.name}.psd1").write_text(
                "@{ ModuleVersion = '7.0.0.0'; CompatiblePSEditions = 'Core'; PowerShellVersion = '3.0'; "
                "CmdletsToExport = 'Get-AuthenticodeSignature'; RequiredAssemblies = 'Microsoft.PowerShell.Security.dll' }", encoding="ascii")
            ours = str(Path(os.environ["SystemRoot"]) / "system32/WindowsPowerShell/v1.0/Modules")
            self.assertEqual(self.says(self.signed(), PSMODULEPATH=f"{folder};{ours}"), 0)

    def test_only_a_whole_file_from_microsoft_is_good(self):
        signed = self.signed()
        self.assertEqual(self.says(signed), 0)
        self.assertEqual(self.says(signed[:5000] + b"?" + signed[5001:]), 1, "one byte is different")
        self.assertEqual(self.says(b"<html>Sign in to the guest network</html>"), 1)
        self.assertEqual(self.says(None), 1, "no file")
        self.assertEqual(self.says(Path(sys.executable).read_bytes()), 1, "signed by somebody else, or by nobody")


class Compiled(unittest.TestCase):
    @unittest.skipUnless(MAKENSIS.is_file(), "no makensis: Tauri gets it with the first setup file it builds")
    def test_makensis_takes_the_macro(self):
        said = self.makensis("!insertmacro NSIS_HOOK_PREINSTALL")
        for sentence in (BEFORE, FAILED):
            self.assertIn(f': "{sentence}"', said)
        # A function that nothing calls is a warning, and -WX makes that an error: without the macro, only the start is left to call it.
        self.makensis("")

    def makensis(self, hook):
        """What makensis says about a setup file with this line in its section."""
        with tempfile.TemporaryDirectory() as folder:
            script = Path(folder) / "setup.nsi"
            # As in Tauri's own script: these includes, then the hook, the pages, and the macro after SetOutPath in the section Install.
            # It is compiled into nothing (NUL). A file that is all download and no program looks like a virus to Windows
            # Defender, and it raised an alarm for one.
            script.write_text(f"""Unicode true
SetCompress off
!include MUI2.nsh
!include x64.nsh
!include "{NSIS}"
Name "voxxa"
OutFile "NUL"
InstallDir "$LOCALAPPDATA\\voxxa"
RequestExecutionLevel user
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Section Install
  SetOutPath $INSTDIR
  {hook}
  File "{script}"
SectionEnd
""", encoding="utf-8")
            done = subprocess.run([str(MAKENSIS), "-WX", "-V4", "-INPUTCHARSET", "UTF8", "-OUTPUTCHARSET", "UTF8", str(script)],
                                  cwd=folder, capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            self.assertEqual([p.name for p in Path(folder).iterdir()], ["setup.nsi"])
            return done.stdout

    @unittest.skipUnless((WIX / "candle.exe").is_file(), "no WiX: Tauri gets it with the first MSI it builds")
    def test_wix_takes_the_condition(self):
        with tempfile.TemporaryDirectory() as folder:
            main = Path(folder) / "main.wxs"
            main.write_text("""<Wix xmlns="http://schemas.microsoft.com/wix/2006/wi">
  <Product Id="*" Name="voxxa" Language="1033" Manufacturer="voxxa" Version="0.0.1" UpgradeCode="0d2c1f0e-7a53-4a9e-9d0c-3f1b8c6f5a11">
    <Package InstallerVersion="450" Compressed="yes" InstallScope="perMachine" />
    <Directory Id="TARGETDIR" Name="SourceDir" />
    <Feature Id="External" Level="1"><ComponentGroupRef Id="VoxxaCxxLibrary" /></Feature>
  </Product>
</Wix>
""", encoding="utf-8")
            for command in ([WIX / "candle.exe", "-nologo", "-arch", "x64", main, MSI],
                            [WIX / "light.exe", "-nologo", "-sval", "-o", "never-started.msi", "main.wixobj", "cxx-library.wixobj"]):
                done = subprocess.run([str(part) for part in command], cwd=folder, capture_output=True, text=True)
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            msi = (Path(folder) / "never-started.msi").read_bytes()
            self.assertIn(b'Installed OR VOXXACXXLIBRARY >= "v14.44"', msi)
            # WiX writes this list only for a property that is on it, and this small MSI has no other.
            self.assertIn(b"SecureCustomProperties", msi, "what the MSI finds must reach the half that runs as an administrator")


if __name__ == "__main__":
    unittest.main()
