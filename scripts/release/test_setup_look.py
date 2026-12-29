"""The plugin that paints voxxa's setup: what it needs of a PC, and whether its bar tells the truth.

  python -m unittest discover -s scripts/release -v

No setup is started and no window is seen. Microsoft's C++ build tools must be there; else these tests are left out.
"""
import os
import re
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import setup_look  # noqa: E402

ENV = setup_look.tools() if sys.platform == "win32" else None
# Part of Windows 10 and 11, every one. A name that is not here is one that a church's PC may lack.
WINDOWS_OWN = {"kernel32.dll", "user32.dll", "gdi32.dll", "comctl32.dll", "gdiplus.dll", "shlwapi.dll"}


def bmp(path):
    data = path.read_bytes()
    wide, high, _, bits = struct.unpack("<iiHH", data[18:30])
    line = (wide * bits // 8 + 3) // 4 * 4
    rows = range(-high) if high < 0 else reversed(range(high))
    dots = [struct.unpack_from("<BBB", data, 54 + y * line + x * bits // 8) for y in rows for x in range(wide)]  # blue, green, red
    return wide, abs(high), dots


@unittest.skipUnless(ENV, "Microsoft's C++ build tools are not on this PC")
class TheLook(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.folder.cleanup)
        at = cls.at = Path(cls.folder.name)
        setup_look.make(at / "voxxalook.dll", ENV)
        setup_look.make(at / "trial.dll", ENV, trial=True)
        setup_look.run(ENV, at, "cl", "/nologo", "/MT", "/W3", "/D_CRT_SECURE_NO_WARNINGS", str(HERE / "look_paints.c"),
                       "user32.lib", "gdi32.lib", "comctl32.lib", "ole32.lib", "oleacc.lib", "oleaut32.lib")

    def paint(self, says):
        done = subprocess.run([str(self.at / "look_paints.exe"), str(self.at / "trial.dll"), str(self.at)], stdout=subprocess.PIPE,
                              encoding="utf-8", env={**os.environ, "VOXXALOOK_TRIAL": says}, timeout=60)
        self.assertEqual(done.returncode, 0, done.stdout)
        return done.stdout.splitlines()

    def test_a_pc_with_nothing_but_windows_can_load_it(self):
        says = subprocess.run(["dumpbin", "/nologo", "/headers", "/dependents", str(self.at / "voxxalook.dll")], shell=True, env=ENV,
                              stdout=subprocess.PIPE, encoding="oem").stdout
        self.assertIn("14C machine (x86)", says)  # NSIS is 32-bit, and loads nothing else
        needs = {name.lower() for name in re.findall(r"^\s+(\S+\.dll)$", says, re.M | re.I)}
        self.assertIn("kernel32.dll", needs)
        self.assertEqual(needs - WINDOWS_OWN, set())

    def test_the_one_for_a_church_has_no_switch_for_trials(self):
        word = "VOXXALOOK_TRIAL".encode("utf-16-le")
        self.assertIn(word, (self.at / "trial.dll").read_bytes())
        self.assertNotIn(word, (self.at / "voxxalook.dll").read_bytes())

    def test_the_colour_ends_where_the_number_is(self):
        for motion in "still", "moving":
            says = self.paint(motion)
            self.assertEqual(says[:3], [f"{scale} error=0 name=Installing voxxa" for scale in (100, 150, 200)])
            for scale in 100, 150, 200:
                for percent in 0, 37, 100:
                    with self.subTest(f"{scale} %, {motion}, {percent} % done"):
                        wide, high, dots = bmp(self.at / f"bar-{scale}-{percent}-1.bmp")
                        self.assertAlmostEqual(wide, 455 * scale / 100, delta=wide * .06)
                        row = dots[wide * (high // 2):wide * (high // 2 + 1)]
                        ends = high // 8  # the outline at both ends
                        # The ink line is the only dark thing inside the bar.
                        dark = [x for x in range(ends, wide - ends) if max(row[x]) < 90]
                        paper = [x for x in range(ends, wide - ends) if row[x][2] > 200 and row[x][2] - row[x][0] < 40]
                        if percent == 37:
                            self.assertTrue(dark, "no line at the edge")
                            self.assertAlmostEqual(sum(dark) / len(dark) + .5, wide * .37, delta=1)
                            self.assertTrue(all(x in paper for x in range(dark[-1] + 3, wide - ends)), "colour beyond the number")
                        else:
                            self.assertEqual(dark, [])
                            if percent == 0:
                                self.assertEqual(len(paper), wide - 2 * ends)

    def test_without_animations_the_same_number_is_the_same_picture(self):
        self.paint("still")
        for scale in 100, 150, 200:
            for percent in 0, 37, 100:
                one, two = [(self.at / f"bar-{scale}-{percent}-{n}.bmp").read_bytes() for n in (1, 2)]
                self.assertEqual(one, two)
        self.paint("moving")
        self.assertNotEqual(*[(self.at / f"bar-100-100-{n}.bmp").read_bytes() for n in (1, 2)])

    def test_when_it_cannot_dress_a_page_it_says_so(self):
        self.assertEqual(self.paint("still")[3], "nothing there: error=1")

    def test_the_end_is_seen_however_soon_it_comes(self):
        # What NSIS says at the end may be why it had to stop.
        for motion in "still", "moving":
            self.assertEqual(self.paint(motion)[4:6], ["Installing voxxa..., then NSIS's last line"] * 2, motion)

    def test_on_a_screen_of_another_scale_the_paint_goes_along(self):
        says = self.paint("still")[6:8]
        for scale in 150, 100:
            wide, high, dots = bmp(self.at / f"folder-{scale}.bmp")
            painted = [(i % wide * 497 / wide, i // wide * 314 / high) for i, dot in enumerate(dots) if min(dot) < 240]  # as at 100 %
            for what, place in ("mark", (21, 13, 137, 109)), ("strip", (21, 182, 476, 211)):  # above the folder, and below it
                with self.subTest(f"the {what}, now at {scale} %"):
                    xs, ys = zip(*[at for at in painted if (at[1] < 140) == (what == "mark")])
                    for seen, there in zip((min(xs), min(ys), max(xs), max(ys)), place):
                        self.assertAlmostEqual(seen, there, delta=2)
        # And the page after it writes in letters of the new size.
        self.assertEqual(says, ["from 100 to 150: error=0 letters=18", "from 150 to 100: error=0 letters=12"])

    def test_the_side_of_the_last_page_is_our_picture_and_sharp_at_every_scale(self):
        ours_wide, ours_high, ours = bmp(setup_look.LOOK / "side.bmp")
        self.assertEqual(self.paint("moving")[8:], [f"the last page at {scale}: error=0" for scale in (100, 150, 200)])
        # "-moved" is what stands in the window after it came from a screen of another scale: 150 from 100, 200 from 150, 100 from 200.
        for name in "100", "150", "200", "100-moved", "150-moved", "200-moved":
            with self.subTest(name):
                wide, high, dots = bmp(self.at / f"side-{name}.bmp")
                scale = high / ours_high
                self.assertAlmostEqual(scale, int(name[:3]) / 100, delta=.09)
                # The same picture: it says at each of its dots what side.bmp says there. Windows makes a page a little wider than
                # its scale, so both are held against each other from the middle outwards.
                off = []
                for y in range(ours_high):
                    for x in range(4, ours_wide - 4):
                        at_x, at_y = int(wide / 2 + (x + .5 - ours_wide / 2) * scale), int((y + .5) * scale)
                        off.append(max(abs(a - b) for a, b in zip(dots[at_y * wide + at_x], ours[y * ours_wide + x])))
                self.assertLess(sum(off) / len(off), 2 if name == "100" else 8)  # of 255; the paper lines in the ring fall between dots
                # The ring is round and in its place.
                ring = [(i % wide, i // wide) for i in range(wide * int(180 * scale)) if dots[i][2] < 200]
                xs, ys = zip(*ring)
                for seen, there in (min(xs) - wide / 2, -57), (max(xs) + 1 - wide / 2, 57), (min(ys), 44), (max(ys) + 1, 158):
                    self.assertAlmostEqual(seen / scale, there, delta=1.5)
                self.assertAlmostEqual(xs.count(min(xs)), xs.count(max(xs)), delta=2)  # an edge between two dots would be cut flat
                self.assertAlmostEqual(ys.count(min(ys)), ys.count(max(ys)), delta=4)
                # Sharp: a picture that Windows stretched shows the same row or column twice. Here none is like the one before it.
                rows = [dots[y * wide:(y + 1) * wide] for y in range(min(ys), max(ys) + 1)]
                self.assertEqual([y for y in range(1, len(rows)) if rows[y] == rows[y - 1]], [])
                columns = list(zip(*rows))[min(xs):max(xs) + 1]
                self.assertEqual([x for x in range(1, len(columns)) if columns[x] == columns[x - 1]], [])

    def test_in_high_contrast_the_page_stays_windows_own(self):
        says = self.paint("contrast")
        self.assertEqual(says[:3], [f"{scale} error=1 name=" for scale in (100, 150, 200)])
        self.assertEqual(says[8:], [f"the last page at {scale}: error=1" for scale in (100, 150, 200)])


if __name__ == "__main__":
    unittest.main()
