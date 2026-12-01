# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""Build a FreeShow .project file from a plain-text service order (the church runs this; lyrics stay on its PC).

Order file, one item per line, fields split by " | " (a line starting with # is a comment):
  header   | <title>                      a section (the headers Presenter shows between items)
  rotation | <title> | <seconds>          one show that plays the media lines after it as slides, each advancing
                                          after <seconds> and looping back to the first (announcement rotation)
  media    | <title> | <image or video>   a rotation slide when it follows a rotation line, else a loose media item;
                                          the path is relative to the order file
  blank    | [title]                      a black slide
  song     | <title> | <song .txt>        kit song format (title line, then labelled parts) or Presenter's lyric
                                          export (a label alone on a line, a blank line, then the part); one part =
                                          one slide, split into child slides of --max-lines lines (default 3) like
                                          Presenter; the layout lists every slide once (FA-56)
  text     | <title> | <notes .txt>       sermon notes or a reading: one slide per blank-line-separated block
Output: --out <file>.project, the JSON FreeShow imports (drag it onto FreeShow or File > Import). Prints counts only.
"""
import argparse, json, re, sys, time, uuid
from pathlib import Path

LABEL = re.compile(r"^(verse|chorus|pre[- ]?chorus|bridge|tag|intro|outro|ending|interlude|refrain)\b", re.I)
KEY = {"pre chorus": "pre_chorus", "pre-chorus": "pre_chorus", "ending": "outro", "refrain": "chorus"}
BOX = "top:120px;left:50px;height:840px;width:1820px;"
MEDIA = {".png": "image", ".jpg": "image", ".jpeg": "image", ".gif": "image", ".webp": "image",
         ".mp4": "video", ".mov": "video", ".mkv": "video", ".webm": "video"}
nid = lambda: uuid.uuid4().hex[:11]


def blocks(text):
    """Blank-line-separated blocks as lists of stripped, non-empty lines."""
    out, cur = [], []
    for line in text.splitlines():
        if line.strip():
            cur.append(line.strip())
        elif cur:
            out.append(cur); cur = []
    return out + ([cur] if cur else [])


def slide(group, lines, key=None, children=(), layout=None):
    """A slide dict; `children` are child slide dicts (group None), `layout` extra fields for its layout entry."""
    text = [{"align": "", "text": [{"value": line, "style": ""}]} for line in lines]
    items = [{"type": "text", "lines": text, "style": BOX, "align": ""}] if lines else []
    s = {"group": group, "color": None, "settings": {}, "notes": "", "items": items}
    if key:
        s["globalGroup"] = key
    s["_children"], s["_layout"] = list(children), dict(layout or {})
    return s


def show(name, slides, now, media=None):
    """Assign ids; children go in the parent's `children` list and the layout lists parents only (FreeShow's
    output index counts parents and children in order, so it stays voxxa's slide index)."""
    all_slides, layout = {}, []
    for parent in slides:
        pid, kids = nid(), parent.pop("_children")
        entry = {"id": pid, **parent.pop("_layout")}
        if kids:
            parent["children"] = []
            for kid in kids:
                kid.pop("_children", None); kid.pop("_layout", None)
                cid = nid(); parent["children"].append(cid); all_slides[cid] = kid
        all_slides[pid] = parent; layout.append(entry)
    lid = nid()
    return {"name": name, "category": None, "settings": {"activeLayout": lid, "template": None},
            "timestamps": {"created": now, "modified": now, "used": None}, "meta": {"title": name},
            "slides": all_slides, "layouts": {lid: {"name": "Default", "notes": "", "slides": layout}},
            "media": media or {}}


def song_slides(text, max_lines=3):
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
        chunks = [lines[i:i + max_lines] for i in range(0, len(lines), max_lines)] if max_lines else [lines]
        kids = [slide(None, c) for c in chunks[1:]]
        out.append(slide(label, chunks[0], KEY.get(word, word.replace(" ", "_")), kids))
    return title, out


def build(order_text, base, name, now=None, max_lines=3):
    now = now or int(time.time() * 1000)
    items, shows, counts, rot = [], {}, [], None

    def add(kind, title, slides, media=None):
        sid = nid(); shows[sid] = show(title, slides, now, media)
        items.append({"id": sid}); counts.append((kind, len(shows[sid]["slides"])))

    def flush():
        nonlocal rot
        if rot and rot[3]:
            rot[3][-1]["_layout"]["end"] = True
            add("rotation", rot[0], rot[3], rot[2])
        rot = None

    for n, raw in enumerate(order_text.splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        f = [x.strip() for x in line.split("|")]
        kind, title = f[0].lower(), (f[1] if len(f) > 1 else "")
        src = (base / f[2]) if len(f) > 2 else None
        if kind != "media":
            flush()
        if kind == "header":
            items.append({"id": nid(), "type": "section", "name": title, "notes": ""})
        elif kind == "rotation":
            try:
                secs = float(f[2]) if len(f) > 2 else 8.0
            except ValueError:
                raise SystemExit(f"line {n}: rotation seconds must be a number")
            rot = (title or "Rotation", secs, {}, [])
        elif kind == "media":
            typ = MEDIA.get(src.suffix.lower()) if src else None
            if not typ or not src.is_file():
                raise SystemExit(f"line {n}: media file missing or not an image/video")
            path = str(src.resolve())
            if rot:
                mid = nid(); rot[2][mid] = {"path": path, "name": title or src.stem, "type": typ}
                rot[3].append(slide(title or src.stem, [], layout={"background": mid, "nextTimer": rot[1]}))
            else:
                items.append({"id": path, "type": typ, "name": title or src.stem})
        elif kind == "blank":
            add(kind, title or "[blank]", [slide("Blank", [])])
        elif kind in ("song", "text"):
            if not src or not src.is_file():
                raise SystemExit(f"line {n}: {kind} file missing")
            text = src.read_text(encoding="utf-8-sig")
            if kind == "song":
                t, slides = song_slides(text, max_lines)
                add(kind, title or t or src.stem, slides)
            else:
                add(kind, title or src.stem, [slide("Notes", b) for b in blocks(text)])
        else:
            raise SystemExit(f"line {n}: unknown item kind {kind!r}")
    flush()
    project = {"project": {"name": name, "created": now, "modified": now, "parent": "/", "shows": items},
               "shows": shows}
    return project, counts


def self_test():
    import tempfile
    song = "Lantern Song\n\nVerse 1\nZeloma tarven\nBrindel varo\n\nChorus\nOllu ollu\n\nVerse 2\nQuorra delin\n\n" \
           "Chorus\nOllu ollu\n\nCredit: made up, CC0\n"
    with tempfile.TemporaryDirectory() as d:
        base = Path(d)
        (base / "s.txt").write_text(song, encoding="utf-8")
        (base / "n.txt").write_text("Point one\nline\n\nPoint two\n", encoding="utf-8")
        for m in ("m.png", "a.png", "b.png"):
            (base / m).write_bytes(b"\x89PNG")
        order = ("header | Rotation\nrotation | Announcements | 8\nmedia | A | a.png\nmedia | B | b.png\n"
                 "header | Worship\nmedia | Logo | m.png\nblank\nsong | | s.txt\ntext | Notes | n.txt\n")
        p, counts = build(order, base, "t", now=1)
    kinds = [i.get("type", "show") for i in p["project"]["shows"]]
    assert kinds == ["section", "show", "section", "image", "show", "show", "show"], kinds
    assert counts == [("rotation", 2), ("blank", 1), ("song", 4), ("text", 2)], counts
    rot = p["shows"][p["project"]["shows"][1]["id"]]
    cues = rot["layouts"][rot["settings"]["activeLayout"]]["slides"]
    assert [c["nextTimer"] for c in cues] == [8.0, 8.0] and cues[-1]["end"] is True and "end" not in cues[0]
    assert all(c["background"] in rot["media"] for c in cues) and len(rot["media"]) == 2
    sh = p["shows"][p["project"]["shows"][5]["id"]]
    assert sh["name"] == "Lantern Song"
    groups = [sh["slides"][c["id"]]["group"] for c in sh["layouts"][sh["settings"]["activeLayout"]]["slides"]]
    assert groups == ["Verse 1", "Chorus", "Verse 2", "Chorus"], groups
    assert {s["globalGroup"] for s in sh["slides"].values()} == {"verse", "chorus"}
    assert "Zeloma" not in json.dumps(counts)
    # Presenter's lyric export, and an 8-line part split into a parent and two children at 3 lines.
    t, s = song_slides("VERSE 1\n\n" + "\n".join(f"line {i}" for i in range(8)) + "\n\nCHORUS 1\n\nOllu ollu\n\nOUTRO\n\nPelor\n")
    assert t is None and [x["group"] for x in s] == ["Verse 1", "Chorus 1", "Outro"], s
    assert [x["globalGroup"] for x in s] == ["verse", "chorus", "outro"]
    assert [len(x["items"][0]["lines"]) for x in [s[0]] + s[0]["_children"]] == [3, 3, 2]
    built = show("x", s, 1)
    parent = next(v for v in built["slides"].values() if v["group"] == "Verse 1")
    assert len(parent["children"]) == 2 and len(built["slides"]) == 5
    assert len(built["layouts"][built["settings"]["activeLayout"]]["slides"]) == 3, "layout lists parents"
    assert all(built["slides"][c]["group"] is None for c in parent["children"])
    print("freeshow_project self-test ok")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("order", nargs="?", help="the order file")
    ap.add_argument("--out", help="the .project file to write (default: beside the order file)")
    ap.add_argument("--name", help="project name (default: the order file's stem)")
    ap.add_argument("--max-lines", type=int, default=3, help="lines per song slide (0 = one slide per part)")
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not a.order:
        ap.error("an order file is required")
    order = Path(a.order)
    name = a.name or order.stem
    project, counts = build(order.read_text(encoding="utf-8-sig"), order.parent, name, max_lines=a.max_lines)
    out = Path(a.out) if a.out else order.with_suffix(".project")
    out.write_text(json.dumps(project, indent=1), encoding="utf-8")
    sections = sum(1 for i in project["project"]["shows"] if i.get("type") == "section")
    media = sum(1 for i in project["project"]["shows"] if i.get("type") in ("image", "video"))
    print(f"wrote {out.name}: {sections} sections, {media} loose media, {len(counts)} shows "
          f"({', '.join(f'{k} {c}' for k, c in counts)} slides)")


if __name__ == "__main__":
    sys.exit(main())
