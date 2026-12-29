"""The pictures of the round mark: in the app, in the setup, as icons and on the project page.

  python -m unittest discover -s scripts/release -v
"""
import struct
import unittest
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ICONS = ROOT / "src-tauri/icons"
BRAND = ROOT / "docs/brand"
LOOK = ROOT / "src-tauri/installer/look"
# What the setup and the light window load. Together they stay small, because the setup carries them.
NEW = {ROOT / "public/voxxa-mark.png": (256, 256), ROOT / "public/voxxa-lockup.png": (480, 398),
       LOOK / "header.bmp": (150, 57), LOOK / "side.bmp": (164, 314)}


def png(data):
    """Width, height and the pixels of a PNG, each as (red, green, blue, see-through or not 0 to 255)."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
    parts, at = {}, 8
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at:at + 8])
        parts[kind] = parts.get(kind, b"") + data[at + 8:at + 8 + size]
        at += size + 12
    wide, high, depth, colour, _, _, woven = struct.unpack(">IIBBBBB", parts[b"IHDR"])
    assert depth == 8 and not woven and colour in (2, 3, 6), "a kind of PNG that this test does not read"
    each = {2: 3, 3: 1, 6: 4}[colour]
    raw, row, rows = zlib.decompress(parts[b"IDAT"]), bytearray(wide * each), []
    for y in range(high):
        start = y * (wide * each + 1)
        way, above, row = raw[start], row, bytearray(raw[start + 1:start + 1 + wide * each])
        for i in range(len(row)):
            left, up, corner = (row[i - each] if i >= each else 0), above[i], (above[i - each] if i >= each else 0)
            if way == 4:
                guess = left + up - corner
                far = abs(guess - left), abs(guess - up), abs(guess - corner)
                add = left if far[0] <= far[1] and far[0] <= far[2] else up if far[1] <= far[2] else corner
            else:
                add = (0, left, up, (left + up) // 2)[way]
            row[i] = (row[i] + add) & 255
        rows.append(row)
    if colour == 3:
        table, clear = parts[b"PLTE"], parts.get(b"tRNS", b"")
        ink = [tuple(table[i * 3:i * 3 + 3]) + ((clear[i] if i < len(clear) else 255),) for i in range(len(table) // 3)]
        return wide, high, [ink[i] for row in rows for i in row]
    return wide, high, [tuple(row[i:i + each]) + ((255,) if each == 3 else ()) for row in rows for i in range(0, len(row), each)]


def bmp(data):
    assert data[:2] == b"BM" and struct.unpack("<HI", data[28:34]) == (24, 0), "not a plain BMP of 24 bits"
    return struct.unpack("<ii", data[18:26])


def ico(data):
    """The pictures of an .ico in their order, each as its size and its pixels. The small ones are plain bitmaps."""
    found = []
    for i in range(struct.unpack("<H", data[4:6])[0]):
        wide, _, _, _, _, bits, size, at = struct.unpack("<BBBBHHII", data[6 + i * 16:22 + i * 16])
        assert bits == 32, "an icon without soft edges"
        one = data[at:at + size]
        found.append((wide or 256, png(one)[2] if wide == 0 else [
            (one[j + 2], one[j + 1], one[j], one[j + 3]) for j in range(40, 40 + wide * wide * 4, 4)]))
    return found


class Pictures(unittest.TestCase):
    def see_through(self, wide, high, dots):
        """Nothing in the corners, and the mark itself is there."""
        corners = [dots[0], dots[wide - 1], dots[-wide], dots[-1]]
        self.assertEqual([dot[3] for dot in corners], [0, 0, 0, 0])
        self.assertGreater(sum(dot[3] > 250 for dot in dots), wide * high // 5)

    def test_the_four_pictures_have_their_sizes_and_stay_small(self):
        for path, size in NEW.items():
            with self.subTest(path.name):
                data = path.read_bytes()
                if path.suffix == ".bmp":
                    self.assertEqual(bmp(data), size)
                else:
                    wide, high, dots = png(data)
                    self.assertEqual((wide, high), size)
                    self.see_through(wide, high, dots)
        self.assertLessEqual(sum(path.stat().st_size for path in NEW), 300 * 1024)

    def test_every_icon_is_round_and_in_every_size_windows_asks_for(self):
        for name, size in {"32x32": 32, "128x128": 128, "128x128@2x": 256, "icon": 512, "tray": 32}.items():
            with self.subTest(name):
                wide, high, dots = png((ICONS / f"{name}.png").read_bytes())
                self.assertEqual((wide, high), (size, size))
                self.see_through(wide, high, dots)
        pictures = ico((ICONS / "icon.ico").read_bytes())
        # Tauri takes the first one for the window, and that one is 32.
        self.assertEqual([size for size, _ in pictures], [32, 16, 20, 24, 40, 48, 64, 256])
        for size, dots in pictures:
            with self.subTest(f"icon.ico {size}"):
                self.assertEqual(len(dots), size * size)
                self.see_through(size, size, dots)

    def test_the_old_red_mark_is_nowhere(self):
        for path in [*BRAND.glob("*.png"), ROOT / "docs/favicon.png", *(ROOT / "public").glob("*.png"), *ICONS.glob("*.png")]:
            with self.subTest(path.name):
                _, _, dots = png(path.read_bytes())
                self.assertEqual(sum(a > 128 and r > 200 and g < 90 and b < 90 for r, g, b, a in dots), 0)


if __name__ == "__main__":
    unittest.main()
