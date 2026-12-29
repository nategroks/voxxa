"""One version, in every file that names it. src-tauri/tauri.conf.json is the one that counts: the installers carry its number.

  python -m unittest discover -s scripts/release -v
"""
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# The other files, and how the version stands there. The number after each is how often.
PLACES = {
    "src-tauri/Cargo.toml": (r'^\[package\]\nname = "voxxa"\nversion = "(.+)"$', 1),
    "src-tauri/Cargo.lock": (r'^name = "voxxa"\nversion = "(.+)"$', 1),
    "package.json": (r'^  "version": "(.+)",$', 1),
    "package-lock.json": (r'"name": "voxxa",\n +"version": "(.+)",$', 2),
    "docs/releases/voxxad-cli-preview.md": (r"^\*\*Version:\*\* the crate version, (.+)\.$", 1),
    "docs/RELEASING.md": (r"both build (.+?)\. The workflow", 1),
}


class Version(unittest.TestCase):
    def setUp(self):
        self.version = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text(encoding="utf-8"))["version"]

    def test_every_file_names_the_same(self):
        for name, (place, times) in PLACES.items():
            with self.subTest(name):
                self.assertEqual(re.findall(place, (ROOT / name).read_text(encoding="utf-8"), re.M), [self.version] * times)

    def test_it_is_a_full_version_from_101_2_0_on(self):
        self.assertRegex(self.version, r"^\d+\.\d+\.\d+$")
        first, second, third = map(int, self.version.split("."))
        self.assertGreaterEqual((first, second, third), (101, 2, 0), "the first full release, and the numbers only go up")
        # https://learn.microsoft.com/windows/win32/msi/productversion
        self.assertTrue(first <= 255 and second <= 255 and third <= 65535, "an MSI takes no more")

    def test_the_title_and_the_text_of_a_release_say_r101_2(self):
        def read(name):
            return (ROOT / name).read_text(encoding="utf-8")

        build, text = read(".github/workflows/build.yml"), read("docs/releases/release-body.md")
        self.assertIn('name="R${VERSION%.0}"', build)
        self.assertIn('--title "voxxa $name${TAG#"v$VERSION"}"', build)
        self.assertIn('sed "s/__VERSION__/$name/g" docs/releases/release-body.md > "$RUNNER_TEMP/release-text.md"', build)
        self.assertIn('--notes-file "$RUNNER_TEMP/release-text.md"', build)
        self.assertTrue(text.startswith("## voxxa __VERSION__ "), text[:60])
        way = read("docs/RELEASING.md")
        self.assertIn("$name = 'R' + ($v -replace '\\.0$')", way)
        self.assertIn('--title "voxxa $name"', way)


if __name__ == "__main__":
    unittest.main()
