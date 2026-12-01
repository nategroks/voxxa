# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""Build a FreeShow .project file from a plain-text service order (the church runs this; lyrics stay on its PC).

Order file, one item per line, fields split by " | " (a line starting with # is a comment):
  header | <title>                      a section (the headers Presenter shows between items)
  media  | <title> | <image or video>   a rotation slide; the path is relative to the order file
  blank  | [title]                      a black slide
  song   | <title> | <song .txt>        kit song format: title line, then blank-line-separated parts, each headed
                                        by a label (Verse 1, Chorus, Bridge, ...); one part = one slide; the layout
                                        lists every slide once (FA-56), so the layout index is voxxa's slide index
  text   | <title> | <notes .txt>       sermon notes or a reading: one slide per blank-line-separated block
Output: --out <file>.project, the JSON FreeShow imports (drag it onto FreeShow or File > Import). Prints counts only.
"""
import argparse, json, re, sys, time, uuid
from pathlib import Path

LABEL = re.compile(r"^(verse|chorus|pre[- ]?chorus|bridge|tag|intro|outro|ending|interlude|refrain)\b", re.I)
KEY = {"pre chorus": "pre_chorus", "pre-chorus": "pre_chorus", "ending": "outro", "refrain": "chorus"}
BOX = "top:120px;left:50px;height:840px;width:1820px;"
MEDIA = {".png": "image", ".jpg": "image", ".jpeg": "image", ".gif": "image", ".webp": "image",
         ".mp4": "video", ".mov": "video", ".mkv": "video", ".webm": "video"}


def blocks(text):
    """Blank-line-separated blocks as lists of stripped, non-empty lines."""
    out, cur = [], []
    for line in text.splitlines():
        if line.strip():
            cur.append(line.strip())
        elif cur:
            out.append(cur); cur = []
    return out + ([cur] if cur else [])


def slide(group, lines, key=None):
    text = [{"align": "", "text": [{"value": line, "style": ""}]} for line in lines]
    items = [{"type": "text", "lines": text, "style": BOX, "align": ""}] if lines else []
    s = {"group": group, "color": None, "settings": {}, "notes": "", "items": items}
    if key:
        s["globalGroup"] = key
    return s


def show(name, slides, now):
    ids = [uuid.uuid4().hex[:11] for _ in slides]
    layout = uuid.uuid4().hex[:11]
    return {"name": name, "category": None, "settings": {"activeLayout": layout, "template": None},
            "timestamps": {"created": now, "modified": now, "used": None}, "meta": {"title": name},
            "slides": dict(zip(ids, slides)),
            "layouts": {layout: {"name": "Default", "notes": "", "slides": [{"id": i} for i in ids]}}, "media": {}}


def song_slides(text):
    """Kit format (title line, then labelled parts) or Presenter's lyric export (a label alone on a line, a blank
    line, then the part). One part = one slide; a label-only block names the block after it."""
    parts = blocks(text)
    if not parts:
        raise SystemExit("song file is empty")
    title = parts[0][0] if len(parts[0]) == 1 and not LABEL.match(parts[0][0]) else None
    body = parts[1:] if title else parts
    out, pending = [], None
    for part in body:
        if part[0].lower().startswith("credit:"):
            continue
        if len(part) == 1 and LABEL.match(part[0]):
            pending = part[0]
            continue
        if pending:
            label, lines, pending = pending, part, None
        elif LABEL.match(part[0]) and len(part) > 1:
            label, lines = part[0], part[1:]
        else:
            label, lines = "Verse", part
        label = label.title() if label.isupper() else label
        word = re.sub(r"\s*\d+$", "", label).strip().lower()
        out.append(slide(label, lines, KEY.get(word, word.replace(" ", "_"))))
    return title, out


def build(order_text, base, name, now=None):
    now = now or int(time.time() * 1000)
    items, shows, counts = [], {}, []
    for n, raw in enumerate(order_text.splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        f = [x.strip() for x in line.split("|")]
        kind, title = f[0].lower(), (f[1] if len(f) > 1 else "")
        src = (base / f[2]) if len(f) > 2 else None
        if kind == "header":
            items.append({"id": uuid.uuid4().hex[:11], "type": "section", "name": title, "notes": ""})
        elif kind == "media":
            typ = MEDIA.get(src.suffix.lower()) if src else None
            if not typ or not src.is_file():
                raise SystemExit(f"line {n}: media file missing or not an image/video")
            items.append({"id": str(src.resolve()), "type": typ, "name": title or src.stem})
        elif kind in ("blank", "song", "text"):
            if kind == "blank":
                slides, title = [slide("Blank", [])], title or "[blank]"
            elif not src or not src.is_file():
                raise SystemExit(f"line {n}: {kind} file missing")
            elif kind == "song":
                t, slides = song_slides(src.read_text(encoding="utf-8"))
                title = title or t or src.stem
            else:
                slides = [slide("Notes", b) for b in blocks(src.read_text(encoding="utf-8"))]
                title = title or src.stem
            sid = uuid.uuid4().hex[:11]
            shows[sid] = show(title, slides, now)
            items.append({"id": sid})
            counts.append((kind, len(slides)))
        else:
            raise SystemExit(f"line {n}: unknown item kind {kind!r}")
    project = {"project": {"name": name, "created": now, "modified": now, "parent": "/", "shows": items},
               "shows": shows}
    return project, counts


def self_test():
    song = "Lantern Song\n\nVerse 1\nZeloma tarven\nBrindel varo\n\nChorus\nOllu ollu\n\nVerse 2\nQuorra delin\n\n" \
           "Chorus\nOllu ollu\n\nCredit: made up, CC0\n"
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        base = Path(d)
        (base / "s.txt").write_text(song, encoding="utf-8")
        (base / "n.txt").write_text("Point one\nline\n\nPoint two\n", encoding="utf-8")
        (base / "m.png").write_bytes(b"\x89PNG")
        order = "header | Worship\nmedia | Logo | m.png\nblank\nsong | | s.txt\ntext | Notes | n.txt\n"
        p, counts = build(order, base, "t", now=1)
    kinds = [i.get("type", "show") for i in p["project"]["shows"]]
    assert kinds == ["section", "image", "show", "show", "show"], kinds
    assert counts == [("blank", 1), ("song", 4), ("text", 2)], counts
    sh = p["shows"][p["project"]["shows"][3]["id"]]
    assert sh["name"] == "Lantern Song"
    groups = [s["group"] for s in sh["slides"].values()]
    assert groups == ["Verse 1", "Chorus", "Verse 2", "Chorus"], groups
    assert [s["globalGroup"] for s in sh["slides"].values()] == ["verse", "chorus", "verse", "chorus"]
    layout = sh["layouts"][sh["settings"]["activeLayout"]]["slides"]
    assert len(layout) == 4 and len({c["id"] for c in layout}) == 4, "every slide once"
    assert "Zeloma" not in json.dumps(counts)
    # Presenter's lyric export: a label alone, a blank line, then the part; no title line.
    t, s = song_slides("VERSE 1\n\nZeloma tarven\nBrindel varo\n\nCHORUS 1\n\nOllu ollu\n\nOUTRO\n\nPelor ammit\n")
    assert t is None and [x["group"] for x in s] == ["Verse 1", "Chorus 1", "Outro"], s
    assert [x["globalGroup"] for x in s] == ["verse", "chorus", "outro"]
    assert len(s[0]["items"][0]["lines"]) == 2
    print("freeshow_project self-test ok")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("order", nargs="?", help="the order file")
    ap.add_argument("--out", help="the .project file to write (default: beside the order file)")
    ap.add_argument("--name", help="project name (default: the order file's stem)")
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not a.order:
        ap.error("an order file is required")
    order = Path(a.order)
    name = a.name or order.stem
    project, counts = build(order.read_text(encoding="utf-8"), order.parent, name)
    out = Path(a.out) if a.out else order.with_suffix(".project")
    out.write_text(json.dumps(project, indent=1), encoding="utf-8")
    sections = sum(1 for i in project["project"]["shows"] if i.get("type") == "section")
    media = sum(1 for i in project["project"]["shows"] if i.get("type") in ("image", "video"))
    print(f"wrote {out.name}: {sections} sections, {media} media, {len(counts)} shows "
          f"(slides per show: {' '.join(str(c) for _, c in counts)})")


if __name__ == "__main__":
    sys.exit(main())
