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

    def test_it_is_a_full_version_after_0_1_0(self):
        self.assertRegex(self.version, r"^\d+\.\d+\.\d+$")
        self.assertGreater(tuple(map(int, self.version.split("."))), (0, 1, 0))


if __name__ == "__main__":
    unittest.main()
