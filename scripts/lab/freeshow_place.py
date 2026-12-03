# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""W5 FreeShow placer (counts only): the weekly Canva pull into the two FreeShow shows of the service project.
  uv run --no-project freeshow_place.py --data <Documents/FreeShow> --appdata <%APPDATA%/FreeShow> --project <id>
    --media <the pull's Sunday folder> [--rotation-section "ANNOUNCEMENTS ROTATION"] [--announce-section "ANNOUNCEMENTS"]
    [--seconds 8] [--media-folder-name Canva] | --self-test
Refuses while a FreeShow.exe process exists (FreeShow's quit-time save would overwrite the files; --force-no-process-check is
for the self-test only). Backs up every file it touches to <data>/../FreeShow-backup-<date>/. Rebuilds the rotation show
(the show the rotation section points at, else a new one placed under that section): one slide per file of <media>/rotation/
in filename order, pictures with nextTimer = --seconds, videos with actions.nextAfterMedia (no timer, loop off), end: true on
the last so the rotation loops; rebuilds the Announcements show (one slide per file of <media>/announcements/, no timer, no
nextAfterMedia) and places it under the announcements section once; show ids are reused (the section's show, the show named
Announcements), slide and media ids derive from the show id and the file path, so a second run changes only the modified
stamps; adds the pull's parent folder to mediaFolders once. Shapes as FreeShow 1.6.7 reads them (src/types/Show.ts:372-398,
453-462; freeshow_configure_v11.py of the 2026-12-02 booth run). An empty rotation folder is refused before any write."""
import argparse, hashlib, io, json, os, shutil, subprocess, sys, time

IMAGE = {"jpg", "jpeg", "png", "gif", "bmp", "svg", "webp", "tiff", "tif", "jfif", "avif", "heic"}   # FreeShow 1.6.7's lists, the ones getMediaType
VIDEO = {"mp4", "webm", "ogv", "mov", "m4v", "3gp", "3g2", "avi", "mkv", "flv", "mpeg", "mpg", "wmv"}   # reads (src/frontend/values/extensions.ts:2-3)
ROTATION_NAME, ANNOUNCE_NAME = "Announcements Rotation", "Announcements"


def freeshow_running():
    """tasklist from Python: under the Bash tool /FI and /NH are path-converted and the check passes (session record 12-01 § 2)."""
    r = subprocess.run(["tasklist", "/FI", "IMAGENAME eq FreeShow.exe", "/NH"], capture_output=True, text=True)
    return r.returncode != 0 or any(l.startswith("FreeShow.exe") for l in r.stdout.splitlines())   # a failed tasklist reads as running


def load(p):
    with io.open(p, encoding="utf-8") as f: return json.load(f)


def save(p, data):
    tmp = p + ".voxxa-tmp"
    with io.open(tmp, "w", encoding="utf-8", newline="\n") as f: json.dump(data, f, indent="\t", ensure_ascii=False)
    os.replace(tmp, p)


def hid(*parts): return hashlib.sha1(":".join(map(str, parts)).encode()).hexdigest()[:11]   # FreeShow ids are 11 characters


def media_files(folder):
    """(stem, absolute path, "image" | "video") in filename order; any other extension is skipped (manifest.json among them)."""
    out = []
    for n in sorted(os.listdir(folder), key=str.lower) if os.path.isdir(folder) else []:
        stem, ext = os.path.splitext(n)[0], os.path.splitext(n)[1].lower().lstrip(".")
        typ = "image" if ext in IMAGE else "video" if ext in VIDEO else None
        if typ: out.append((stem, os.path.abspath(os.path.join(folder, n)), typ))
    return out


def build(sid, old, name, items, seconds, rotation, now):
    """The show dict: one layout, one slide per file. A rotation advances (timer or media end) and loops; the other does not."""
    old, slides, media, layout = old or {}, {}, {}, []
    lid = old.get("settings", {}).get("activeLayout") or hid(sid, "layout")
    for i, (stem, path, typ) in enumerate(items):
        slide_id, mid = hid(sid, "slide", path), hid(sid, "media", path)
        slides[slide_id] = {"group": f"Announcement {i + 1}", "color": None, "settings": {}, "notes": "", "items": []}
        media[mid] = {"name": stem, "path": path, "type": typ, **({"loop": False} if typ == "video" else {})}
        ref = {"id": slide_id, "background": mid}
        if rotation: ref.update({"actions": {"nextAfterMedia": True}} if typ == "video" else {"nextTimer": seconds})
        layout.append(ref)
    if rotation and layout: layout[-1]["end"] = True
    ts = {"created": old.get("timestamps", {}).get("created") or now, "modified": now, "used": old.get("timestamps", {}).get("used")}
    return {"name": name, "category": old.get("category"), "settings": {"activeLayout": lid, "template": None}, "timestamps": ts,
            "quickAccess": old.get("quickAccess", {}), "meta": old.get("meta", {}), "slides": slides,
            "layouts": {lid: {"name": "Default", "notes": "", "slides": layout}}, "media": media}


def place(a):
    if not a.force_no_process_check and freeshow_running(): print("FreeShow is running; nothing written."); sys.exit(2)
    rot_items, ann_items = media_files(os.path.join(a.media, "rotation")), media_files(os.path.join(a.media, "announcements"))
    rot_items or sys.exit("the pull folder has no rotation pictures or videos; nothing written")
    now, n = int(time.time() * 1000), {"project_items_added": 0, "media_folder_added": 0, "backups": 0}
    stamp = time.strftime("%H%M%S") + "%03d" % (now % 1000)    # one backup set per run, two runs in one second included
    index_p, settings_p = os.path.join(a.appdata, "shows.json"), os.path.join(a.appdata, "settings.json")
    projects_p, shows_dir = os.path.join(a.data, "Config", "projects.json"), os.path.join(a.data, "Shows")
    index, settings, projects = load(index_p), load(settings_p), load(projects_p)
    pr = projects.get("projects", {}).get(a.project) or sys.exit("the project id is not in projects.json; nothing written")
    items = pr["shows"]

    def section(name):
        return next((i for i, it in enumerate(items) if it.get("type") == "section" and (it.get("name") or "").strip().upper() == name.strip().upper()), None)

    rot_sec = section(a.rotation_section)
    rot_sec is None and sys.exit("the project has no section named as --rotation-section; nothing written")
    rid = None                                                 # the show the rotation section points at: its first show item
    for it in items[rot_sec + 1:]:
        if it.get("type") == "section": break
        if it.get("type", "show") == "show" and it.get("id") in index: rid = it["id"]; break
    named = lambda n: next((k for k, v in index.items() if (v.get("name") or "").strip().lower() == n.lower()), None)   # one show per file name
    rid = rid or named(ROTATION_NAME) or hid("rotation", a.project, a.rotation_section)   # FreeShow keys its index on the file name
    aid = named(ANNOUNCE_NAME) or hid("announcements", a.project)                          # (src/electron/utils/files.ts:1190-1193)
    rot_name, ann_name = index.get(rid, {}).get("name") or ROTATION_NAME, index.get(aid, {}).get("name") or ANNOUNCE_NAME
    rot_p, ann_p = os.path.join(shows_dir, rot_name + ".show"), os.path.join(shows_dir, ann_name + ".show")
    bdir = os.path.join(os.path.dirname(os.path.abspath(a.data)), "FreeShow-backup-" + time.strftime("%Y-%m-%d"))
    os.makedirs(bdir, exist_ok=True), os.makedirs(shows_dir, exist_ok=True)
    for p in (index_p, settings_p, projects_p, rot_p, ann_p):   # every file this run may touch, before the first write
        if os.path.exists(p): shutil.copy2(p, os.path.join(bdir, f"{os.path.basename(p)}.{stamp}")); n["backups"] += 1
    for sid, path, name, files, rotation in ((rid, rot_p, rot_name, rot_items, True), (aid, ann_p, ann_name, ann_items, False)):
        old = load(path)[1] if os.path.exists(path) else None
        show = build(sid, old, name, files, a.seconds, rotation, now)
        save(path, [sid, show])
        index[sid] = {**index.get(sid, {}), "name": name, "category": show["category"], "timestamps": show["timestamps"], "quickAccess": show["quickAccess"]}
        if not any(it.get("id") == sid for it in items):
            sec = section(a.rotation_section if rotation else a.announce_section)
            if sec is None:                                    # no such section yet: one at the end, the show under it
                items.append({"id": hid("section", a.project, a.announce_section), "type": "section", "name": a.announce_section, "notes": ""}); sec = len(items) - 1
            items.insert(sec + 1, {"id": sid, "type": "show"}); n["project_items_added"] += 1
    pr["modified"] = now
    root, folders = os.path.dirname(os.path.abspath(a.media)), settings.setdefault("mediaFolders", {})
    if not any(os.path.normcase(v.get("path", "")) == os.path.normcase(root) for v in folders.values()):
        folders[hid("mediaFolder", root)] = {"name": a.media_folder_name, "icon": "folder", "path": root}; n["media_folder_added"] = 1
    save(index_p, index), save(projects_p, projects), save(settings_p, settings)
    n.update(rotation_slides=len(rot_items), rotation_videos=sum(t == "video" for *_, t in rot_items), announcement_slides=len(ann_items), rotation_id=rid, announcements_id=aid)
    print(json.dumps({k: v for k, v in n.items() if not k.endswith("_id")}))
    return n


def self_test():
    import tempfile
    from contextlib import redirect_stdout
    global freeshow_running
    WORD = "zorblax"                                           # made up: a filename stem that must never be printed
    d = tempfile.mkdtemp()
    data, app, pull = (os.path.join(d, x) for x in ("FreeShow", "AppData", "Canva"))
    sunday = os.path.join(pull, "2026-12-06")
    for sub in ("rotation", "announcements"): os.makedirs(os.path.join(sunday, sub))
    for sub in ("Config", "Shows"): os.makedirs(os.path.join(data, sub))
    os.makedirs(app)
    for name in (f"a-{WORD}.png", "b-clip.webm", "c-last.PNG", "manifest.json", "notes.txt"): open(os.path.join(sunday, "rotation", name), "wb").write(b"x")
    for name in ("x-one.png", "y-two.mov"): open(os.path.join(sunday, "announcements", name), "wb").write(b"x")
    # the real shapes (freeshow_configure_v11.py, booth 2026-12-02), made-up ids: a rotation show with one picture slide, its index
    # entry, a second show, the service project with the two sections, no media folder
    old = {"name": "Rotation", "category": None, "settings": {"activeLayout": "lay1", "template": None}, "timestamps": {"created": 5, "modified": 5, "used": 6},
           "quickAccess": {}, "meta": {}, "slides": {"sl1": {"group": "Announcement 1", "color": None, "settings": {}, "notes": "", "items": []}},
           "layouts": {"lay1": {"name": "Default", "notes": "", "slides": [{"id": "sl1", "background": "me1", "nextTimer": 8, "end": True}]}},
           "media": {"me1": {"name": "old", "path": os.path.join(d, "old.png"), "type": "image"}}}
    save(os.path.join(data, "Shows", "Rotation.show"), ["rot00000001", old])
    save(os.path.join(app, "shows.json"), {"rot00000001": {"name": "Rotation", "category": None, "timestamps": old["timestamps"], "quickAccess": {}},
                                           "wel00000001": {"name": "Welcome", "category": None, "timestamps": {"created": 1, "modified": 1, "used": None}, "quickAccess": {}}})
    save(os.path.join(app, "settings.json"), {"autoOutput": True, "mediaFolders": {}})
    sections = [{"id": "sec1", "type": "section", "name": "Announcements Rotation", "notes": ""}, {"id": "rot00000001"},
                {"id": "sec2", "type": "section", "name": "WORSHIP", "notes": ""}, {"id": "wel00000001"}, {"id": "sec3", "type": "section", "name": "Announcements", "notes": ""}]
    save(os.path.join(data, "Config", "projects.json"), {"projects": {"prj00000001": {"name": "Service", "created": 1, "parent": "/", "shows": sections},
                                                                       "prj00000002": {"name": "Empty", "created": 1, "parent": "/", "shows": [dict(sections[0]), dict(sections[2])]},
                                                                       "prj00000003": {"name": "Next", "created": 1, "parent": "/", "shows": [dict(sections[0])]}}, "folders": {}})
    args = lambda **kw: argparse.Namespace(**{**dict(data=data, appdata=app, project="prj00000001", media=sunday, rotation_section="ANNOUNCEMENTS ROTATION",
                                                     announce_section="ANNOUNCEMENTS", seconds=8, media_folder_name="Canva", force_no_process_check=True), **kw})
    buf, paths = io.StringIO(), [os.path.join(app, "shows.json"), os.path.join(app, "settings.json"), os.path.join(data, "Config", "projects.json")]
    with redirect_stdout(buf):
        r1 = place(args())
        first = load(os.path.join(data, "Shows", "Rotation.show"))
        r2 = place(args())
    sid, rot = load(os.path.join(data, "Shows", "Rotation.show"))
    assert sid == "rot00000001" == r1["rotation_id"] == r2["rotation_id"] and rot["settings"]["activeLayout"] == "lay1", "the section's show and its layout id are reused"
    lay = rot["layouts"]["lay1"]["slides"]
    assert [rot["media"][s["background"]]["name"] for s in lay] == [f"a-{WORD}", "b-clip", "c-last"], "filename order; .json and .txt skipped"
    assert [rot["media"][s["background"]]["type"] for s in lay] == ["image", "video", "image"] and rot["media"][lay[1]["background"]]["loop"] is False
    assert [s.get("nextTimer") for s in lay] == [8, None, 8] and [s.get("actions") for s in lay] == [None, {"nextAfterMedia": True}, None]
    assert [s.get("end") for s in lay] == [None, None, True] and all(os.path.isabs(m["path"]) for m in rot["media"].values())
    assert "sl1" not in rot["slides"] and "me1" not in rot["media"] and len(rot["slides"]) == 3 == len(rot["media"]), "rebuilt, not appended"
    assert rot["timestamps"]["created"] == 5 and rot["timestamps"]["used"] == 6 and rot["timestamps"]["modified"] > 5
    aid, ann = load(os.path.join(data, "Shows", "Announcements.show"))
    alay = ann["layouts"][ann["settings"]["activeLayout"]]["slides"]
    assert aid == r1["announcements_id"] == r2["announcements_id"] and len(alay) == 2 and all(set(s) == {"id", "background"} for s in alay), "no timer, no action, no end"
    assert [ann["media"][s["background"]]["type"] for s in alay] == ["image", "video"] and ann["name"] == "Announcements"
    index = load(paths[0])
    assert set(index) == {"rot00000001", "wel00000001", aid} and index[aid]["name"] == "Announcements" and index[sid]["timestamps"] == rot["timestamps"]
    items = load(paths[2])["projects"]["prj00000001"]["shows"]
    assert [it.get("id") for it in items] == ["sec1", "rot00000001", "sec2", "wel00000001", "sec3", aid], "placed once, under its section"
    folders = load(paths[1])["mediaFolders"]
    assert [(v["name"], v["icon"], v["path"]) for v in folders.values()] == [("Canva", "folder", pull)], "the pull's parent, once"
    assert (r1["project_items_added"], r2["project_items_added"], r1["media_folder_added"], r2["media_folder_added"]) == (1, 0, 1, 0)
    assert (r1["rotation_slides"], r1["rotation_videos"], r1["announcement_slides"], r1["backups"], r2["backups"]) == (3, 1, 2, 4, 5)
    assert len(os.listdir(os.path.join(d, "FreeShow-backup-" + time.strftime("%Y-%m-%d")))) == 9, "every touched file backed up on each run"
    first[1]["timestamps"]["modified"] = rot["timestamps"]["modified"]
    assert first == [sid, rot], "a second run changes only the modified stamp"
    with redirect_stdout(buf): r3 = place(args(project="prj00000002"))   # a project with an empty rotation section and no announcements section
    items2 = load(paths[2])["projects"]["prj00000002"]["shows"]
    assert items2[1] == {"id": r3["rotation_id"], "type": "show"} and r3["rotation_id"] != sid, items2
    assert items2[3]["type"] == "section" and items2[3]["name"] == "ANNOUNCEMENTS" and items2[4] == {"id": aid, "type": "show"}, items2
    assert os.path.exists(os.path.join(data, "Shows", ROTATION_NAME + ".show")) and r3["project_items_added"] == 2 and len(items2) == 5
    with redirect_stdout(buf): r4 = place(args(project="prj00000003"))   # the next empty project: the show of that name is reused, not overwritten
    assert r4["rotation_id"] == r3["rotation_id"] == load(os.path.join(data, "Shows", ROTATION_NAME + ".show"))[0] and sum(v["name"] == ROTATION_NAME for v in load(paths[0]).values()) == 1
    run0, subprocess.run = subprocess.run, lambda *x, **k: subprocess.CompletedProcess(x, 1, "", "ERROR")   # tasklist itself fails
    assert freeshow_running(), "a failed tasklist must read as running"; subprocess.run = run0
    before, freeshow_running = {p: open(p, "rb").read() for p in paths}, lambda: True
    try:
        with redirect_stdout(buf): place(args(force_no_process_check=False))
        raise AssertionError("must refuse while FreeShow runs")
    except SystemExit as e: assert e.code == 2
    assert before == {p: open(p, "rb").read() for p in paths}, "nothing written while FreeShow runs"
    assert WORD not in buf.getvalue() and d not in buf.getvalue() and sid not in buf.getvalue(), "a filename, path or id leaked"
    print("freeshow_place self-test ok")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for k in ("--data", "--appdata", "--project", "--media"): ap.add_argument(k)
    ap.add_argument("--rotation-section", default="ANNOUNCEMENTS ROTATION"), ap.add_argument("--announce-section", default="ANNOUNCEMENTS")
    ap.add_argument("--seconds", type=float, default=8), ap.add_argument("--media-folder-name", default="Canva")
    ap.add_argument("--force-no-process-check", action="store_true", help="the self-test only"), ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test: return self_test()
    all((a.data, a.appdata, a.project, a.media)) or ap.error("--data, --appdata, --project and --media are required")
    a.seconds = int(a.seconds) if a.seconds == int(a.seconds) else a.seconds
    place(a)


if __name__ == "__main__":
    sys.exit(main())
