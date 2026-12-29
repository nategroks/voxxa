"""THIRD-PARTY-NOTICES.txt names everything that is inside voxxa. The made-up crates here stand in a temporary folder.

  python -m unittest discover -s scripts/release -v
"""
import json
import re
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import third_party_notices as notices  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
LOCK = (ROOT / "src-tauri/Cargo.lock").read_text(encoding="utf-8")
WHOLE = notices.WHOLE


def unnamed(lock, text):
    """The crates of a Cargo.lock that the notices do not name, as "name version"."""
    return sorted({" ".join(crate) for crate in notices.locked(lock)} - {" ".join(line.split(" ", 2)[:2]) for line in text.split("\n")})


class TheFile(unittest.TestCase):
    def setUp(self):
        self.text = notices.NOTICES.read_text(encoding="utf-8")

    def test_it_names_every_crate_of_cargo_lock(self):
        self.assertGreater(len(notices.locked(LOCK)), 600)
        self.assertEqual(unnamed(LOCK, self.text), [], "Cargo.lock changed: python -I scripts/release/third_party_notices.py")

    def test_a_new_crate_or_version_is_missed(self):
        more = LOCK + '\n[[package]]\nname = "made-up"\nversion = "1.2.3"\n\n[[package]]\nname = "serde"\nversion = "99.0.0"\n'
        self.assertEqual(unnamed(more, self.text), ["made-up 1.2.3", "serde 99.0.0"])

    def test_it_names_what_is_no_crate(self):
        for what in ("whisper.cpp and ggml", "ONNX Runtime", "Silero VAD", "Whisper speech models", "SQLite", "Rust standard library",
                     "WebView2", "Vulkan headers", "Fonts and pictures"):
            self.assertRegex(self.text, rf"(?m)^{re.escape(what)}")
        for name in ("onnxruntime.txt", "onnxruntime-third-party.txt", "silero-vad.txt", "openai-whisper.txt", "vulkan-headers.txt"):
            words = " ".join((notices.STORE / name).read_text(encoding="utf-8").split())
            self.assertIn(words, " ".join(self.text.split()), name)

    def test_every_number_leads_to_a_text_and_no_text_stands_twice(self):
        head, *texts = re.split(r"\n=+ Text (\d+) =+\n", self.text)
        numbers, bodies = texts[::2], [" ".join(body.split()) for body in texts[1::2]]
        self.assertEqual(numbers, [str(n + 1) for n in range(len(numbers))])
        self.assertEqual(len(set(bodies)), len(bodies))
        used = {n for line in re.findall(r"(?m)\btexts? ([\d, ]+)$", head) for n in line.split(", ")}
        self.assertEqual(used, set(numbers))

    def test_it_is_as_cargo_says_today(self):
        try:
            crates = notices.shipped()
        except notices.NoAnswer as why:
            self.skipTest(f"cargo does not know every crate without the network: {why}")
        self.assertEqual(notices.render(crates, LOCK), self.text, "run python -I scripts/release/third_party_notices.py")

    def test_it_looks_at_every_system_that_gets_an_installer(self):
        build = (ROOT / ".github/workflows/build.yml").read_text(encoding="utf-8")
        self.assertEqual(set(re.findall(r"targets?: ([\w-]+)$", build, re.M)), set(notices.TARGETS))

    def test_installers_carry_it(self):
        conf = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text(encoding="utf-8"))
        self.assertEqual(conf["bundle"]["resources"]["../THIRD-PARTY-NOTICES.txt"], "THIRD-PARTY-NOTICES.txt")


class MadeUpCrates(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for name, value in (("PARTS", ()), ("STORED", {"https://there.example/one": "one.txt"}), ("STORE", self.root),
                            ("WHOLE", 0)):  # the texts here are short
            patch = mock.patch.object(notices, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        (self.root / "one.txt").write_text("Kept by us", encoding="utf-8")

    def crate(self, name, repository=None, **files):
        for path, text in files.items():
            path = self.root / name / path.replace("__", "/").replace("_", "-")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        (self.root / name).mkdir(exist_ok=True)
        return {"name": name, "version": "1.0.0", "license": "MIT", "repository": repository, "manifest_path": str(self.root / name / "Cargo.toml")}

    def test_equal_texts_stand_once(self):
        text = notices.render([self.crate("a", LICENSE="Do as  you\nlike"), self.crate("b", LICENSE="Do as you like\n", NOTICE="B")], "")
        self.assertIn("\na 1.0.0 (MIT): text 1\nb 1.0.0 (MIT): texts 1, 2\n", text)
        self.assertEqual(text.count("Do as"), 1)

    def test_a_crate_without_a_text_stops_it_by_name(self):
        for files in ({}, {"README": "MIT"}, {"NOTICE": "By us"}, {"tests__LICENSE": "a font"}):
            with self.subTest(files), self.assertRaises(SystemExit) as stop:
                notices.render([self.crate("good", LICENSE="x"), self.crate("bare" + str(len(files)), **files)], "")
            self.assertRegex(str(stop.exception), r"^bare\d 1\.0\.0: no licence text")

    def test_a_text_kept_here_stands_in_only_where_the_crate_has_none(self):
        text = notices.render([self.crate("bare", "https://there.example/one")], "")
        self.assertIn("Kept by us", text)
        text = notices.render([self.crate("own", "https://there.example/one", LICENSE="Its own")], "")
        self.assertNotIn("Kept by us", text)

    def test_a_file_that_only_points_to_a_licence_is_no_text(self):
        pointer, whole = "By A. Uthor. Under the MIT licence, see LICENSE-MIT.", "Permission is hereby granted. " * 30
        with mock.patch.object(notices, "WHOLE", WHOLE):
            with self.assertRaises(SystemExit) as stop:
                notices.render([self.crate("points", COPYING=pointer)], "")
            self.assertRegex(str(stop.exception), r"^points 1\.0\.0: no licence text")
            text = notices.render([self.crate("points", "https://there.example/one", COPYING=pointer)], "")
            self.assertIn("points 1.0.0 (MIT): texts 1, 2", text)
            self.assertIn("Kept by us", text)
            self.assertIn(pointer, text, "it names the author")
            notices.render([self.crate("both", COPYING=pointer, LICENSE_MIT=whole)], "")

    def test_code_of_others_inside_a_crate_brings_its_own_text(self):
        text = notices.render([self.crate("a", LICENSE="Mine", inner__LICENSE="Theirs", vendor__x__COPYING="Not built")], "")
        self.assertIn("Theirs", text)
        self.assertNotIn("Not built", text)

    def test_a_crate_that_is_only_used_while_building_is_named_too(self):
        lock = '[[package]]\nname = "a"\nversion = "1.0.0"\n\n[[package]]\nname = "tool"\nversion = "2.0.0"\n'
        text = notices.render([self.crate("a", LICENSE="x")], lock)
        self.assertEqual(unnamed(lock, text), [])
        self.assertGreater(text.index("\ntool 2.0.0"), text.index("not part of voxxa"))


if __name__ == "__main__":
    unittest.main()
