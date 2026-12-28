"""The sample songs hold exactly what made_up_songs.py draws from its seed, so there is no other text behind them."""
import re
import subprocess
import sys
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[1] / "fixtures" / "made_up_songs.py"
sys.path.insert(0, str(TOOL.parent))
import made_up_songs  # noqa: E402


class MadeUpSongs(unittest.TestCase):
    def test_every_sample_file_is_what_the_rule_draws(self):
        done = subprocess.run([sys.executable, "-I", str(TOOL)], capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(len(made_up_songs.files()), 12)

    def test_a_changed_sample_is_named(self):
        name = "examples/song-a.txt"
        want = made_up_songs.files() | {name: "another text"}
        kept, made_up_songs.files = made_up_songs.files, lambda: want
        self.addCleanup(setattr, made_up_songs, "files", kept)
        with self.assertRaises(SystemExit) as refused:
            made_up_songs.main([])
        self.assertIn(name, str(refused.exception))

    def test_the_freeshow_stub_shows_drawn_lines_only(self):
        songs, _ = made_up_songs.draw()
        drawn = {line for song in songs for slide in song for line in slide}
        stub = (TOOL.parents[2] / "src-tauri/tests/common/freeshow_stub.rs").read_text(encoding="utf-8")
        shows = stub[stub.index("const SONG_A") : stub.index("\n];", stub.index("const SONG_C"))]
        lines = [line for line in re.findall(r'"([^"\n]+)"', shows) if len(line.split()) > 3]
        self.assertGreater(len(lines), 20)
        self.assertEqual([line for line in lines if line not in drawn], [])

    def test_the_seed_alone_makes_the_songs(self):
        songs, _ = made_up_songs.draw()
        self.assertEqual(songs, made_up_songs.draw()[0])
        self.addCleanup(setattr, made_up_songs, "SEED", made_up_songs.SEED)
        made_up_songs.SEED += 1
        others, _ = made_up_songs.draw()
        self.assertFalse([line for song in songs for slide in song for line in slide if line in str(others)])

    def test_no_two_words_can_be_taken_for_each_other(self):
        songs, words = made_up_songs.draw()
        self.assertEqual(len(words.all), len(set(words.all)))
        for i, a in enumerate(words.all):
            self.assertLess(max((made_up_songs.alike(a, b) for b in words.all[:i]), default=0), 0.65, a)
        used = {w for w in re.findall(r"[a-z]+", str(songs).lower()) if len(w) > 1}
        self.assertLessEqual(used, set(words.all))

    def test_a_draw_ends_when_no_short_word_is_left(self):
        words = made_up_songs.Words(made_up_songs.Rule(1))
        drawn = [words.new(3) for _ in range(60)]
        self.assertGreater(max(map(len, drawn)), 3)


if __name__ == "__main__":
    unittest.main()
