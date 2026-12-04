# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""W6 FreeShow rotation builder (counts only): the auto-advancing announcements rotation from the plan media FreeShow imported.
  uv run --no-project freeshow_rotation.py --data <Documents/FreeShow> --appdata <%APPDATA%/FreeShow> (--project <id> |
    --project-name <text>) [--anchor "Slides Rotation Start"] [--until "Announcements"] [--show-name "Announcements rotation"]
    [--seconds 8] | --self-test
FreeShow's Planning Center sync turns a plan into a project keyed on the plan id and named by the plan's title or its ISO date
(src/electron/contentProviders/planningCenter/request.ts:1010-1025; src/frontend/IPC/responsesMain.ts:509-523 replaces the
project's item list on every sync), a plan header into {type: "section", name} (request.ts:998-1008) and a media item into
{type: "image" | "video", name, id: <the downloaded file's path>} (request.ts:983-989: "video" when the PCO media has a length;
the file lands under <data>/Planning Center/<service type>/, src/electron/utils/files.ts:347, 379-383). Those items do not
rotate by themselves. This script reads the project only: the media items after the anchor (a section, or a plain plan item's
show ref named in shows.json) up to the next section (or an item or show ref named --until), in plan order, become one show
with one slide per file (pictures nextTimer = --seconds, videos actions.nextAfterMedia with loop: false and no timer, end: true
on the last so it loops), placed right after the anchor once as {id, type: "show"}; the plan's own media items stay. The show id is reused by name (any case) across runs and
Sundays; a new one is a hash of the name. Media type from the file extension against FreeShow's own lists (imported from
freeshow_place, src/frontend/values/extensions.ts:2-3); another extension is skipped and counted. Refuses while a FreeShow.exe
process exists (its quit-time save would overwrite the files; --force-no-process-check is for the self-test only), when the
anchor is missing, when the range holds no media, or when a file is not on disk yet (FreeShow queues the download:
src/electron/data/downloadMedia.ts:71). Backs up every file it touches to <data>/../FreeShow-backup-<date>/ before the first
write; atomic saves; counts only on stdout, never a title or a path. Run it after every FreeShow sync of the plan.
startup_sync 1 in the counts: Planning Center's "auto sync on startup" is on (FreeShow's default; settings.json, read only), so the
next launch syncs (src/frontend/utils/startup.ts:80, 154-171) and replaces the project's items, this show's place with them
(src/frontend/components/helpers/historyActions.ts:152-153); the show itself stays. Turn it off and use "Sync now" instead."""
import argparse, io, json, os, shutil, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))          # python -I keeps the script's folder off sys.path
from freeshow_place import IMAGE, VIDEO, build, freeshow_running, hid, load, save   # W5's proven shapes and helpers


def same(a, b): return (a or "").strip().lower() == (b or "").strip().lower()


def pick_project(projects, pid, text):
    """(id, project): by id, else the newest (created, then used) project whose name contains the text, any case."""
    if pid: return pid, (projects.get(pid) or sys.exit("the project id is not in projects.json; nothing written"))
    hits = [(k, v) for k, v in projects.items() if text and text.lower() in (v.get("name") or "").lower()]
    hits or sys.exit("no project name contains --project-name; nothing written")
    return max(hits, key=lambda kv: (kv[1].get("created") or 0, kv[1].get("used") or 0))


def label(it, index):
    """A section's or media item's own name; a show ref's name from shows.json (a plain plan item comes in as a nameless show
    ref, request.ts:959-967, its show named by the item's title, request.ts:1069, 1084)."""
    return it.get("name") if it.get("type", "show") != "show" else index.get(it.get("id"), {}).get("name")


def media_range(items, anchor, until, index, sid):
    """(anchor index, [(stem, path, type)], skipped, missing): the media items after the anchor (a section, or a plain item's
    show ref) up to the next section or an item named --until (a show ref too), in plan order; another show between them is
    passed over, the rotation's own ref too; an extension outside both lists is skipped."""
    sec = next((i for i, it in enumerate(items) if it.get("type", "show") in ("section", "show") and it.get("id") != sid
                and same(label(it, index), anchor)), None)
    out, skipped, missing = [], 0, 0
    for j, it in enumerate(items[sec + 1:] if sec is not None else [], (sec or 0) + 1):
        if it.get("id") == sid and j == sec + 1: continue       # the ref a run placed; elsewhere it is a plan item FreeShow mapped
        if it.get("type") == "section" or (until and same(label(it, index), until)): break   # onto the show by name (responsesMain.ts:437-451)
        if it.get("type") not in ("image", "video") or not it.get("id"): continue
        path = os.path.abspath(it["id"]); stem, ext = os.path.splitext(os.path.basename(path))
        typ = "image" if ext.lower().lstrip(".") in IMAGE else "video" if ext.lower().lstrip(".") in VIDEO else None
        if not typ: skipped += 1; continue
        missing += not os.path.isfile(path)
        out.append((stem, path, typ))
    return sec, out, skipped, missing


def rotate(a):
    if not a.force_no_process_check and freeshow_running(): print("FreeShow is running; nothing written."); sys.exit(2)
    index_p, projects_p = os.path.join(a.appdata, "shows.json"), os.path.join(a.data, "Config", "projects.json")
    index, projects = load(index_p), load(projects_p)
    st_p = os.path.join(a.appdata, "settings.json")                     # read only: Planning Center's "auto sync on startup" (on unless
    pco = ((load(st_p) if os.path.exists(st_p) else {}).get("contentProviderData") or {}).get("planningcenter") or {}   # autoSync is false)
    pid, pr = pick_project(projects.get("projects", {}), a.project, a.project_name)
    items = pr.setdefault("shows", [])
    sid = next((k for k, v in index.items() if same(v.get("name"), a.show_name)), None) or hid("rotation", a.show_name.strip().lower())
    sec, files, skipped, missing = media_range(items, a.anchor, a.until, index, sid)
    sec is None and sys.exit("the project has no section or plan item named as --anchor; nothing written")
    files or sys.exit("no picture or video between the anchor and the next section; nothing written")
    missing and sys.exit("%d media file(s) of the plan are not on disk (FreeShow still downloading?); nothing written" % missing)
    name = index.get(sid, {}).get("name") or a.show_name.strip()        # FreeShow keys its index on the file name
    show_p = os.path.join(a.data, "Shows", name + ".show")              # (src/electron/utils/files.ts:1190-1193)
    old = load(show_p)[1] if os.path.exists(show_p) else None
    lay = ((old or {}).get("layouts") or {}).get(((old or {}).get("settings") or {}).get("activeLayout"), {}).get("slides") or []
    rotates = lambda s: s.get("nextTimer") or s.get("end") or (s.get("actions") or {}).get("nextAfterMedia")
    lay and not any(map(rotates, lay)) and sys.exit("the show named as --show-name is a manual show (nothing advances); nothing written")
    now = int(time.time() * 1000); stamp = time.strftime("%H%M%S") + "%03d" % (now % 1000)
    bdir = os.path.join(os.path.dirname(os.path.abspath(a.data)), "FreeShow-backup-" + time.strftime("%Y-%m-%d"))
    os.makedirs(bdir, exist_ok=True), os.makedirs(os.path.dirname(show_p), exist_ok=True)
    n = {"backups": 0, "project_items_added": 0}
    for p in (index_p, projects_p, show_p):                             # every file this run may touch, before the first write
        if os.path.exists(p): shutil.copy2(p, os.path.join(bdir, "%s.%s" % (os.path.basename(p), stamp))); n["backups"] += 1
    show = build(sid, old, name, files, a.seconds, True, now)
    save(show_p, [sid, show])
    index[sid] = {**index.get(sid, {}), "name": name, "category": show["category"], "timestamps": show["timestamps"], "quickAccess": show["quickAccess"]}
    if items[sec + 1].get("id") != sid: items.insert(sec + 1, {"id": sid, "type": "show"}); n["project_items_added"] = 1   # once, right after
    pr["modified"] = now
    save(index_p, index), save(projects_p, projects)
    n.update(slides=len(files), videos=sum(t == "video" for *_, t in files), skipped=skipped, startup_sync=int(pco.get("autoSync") is not False))
    print(json.dumps(n))
    return dict(n, show_id=sid, project_id=pid)


def self_test():
    import tempfile
    from contextlib import redirect_stdout
    global freeshow_running
    WORD = "quxlor"                                            # made up: a filename stem that must never be printed
    d = tempfile.mkdtemp(); tag = os.path.basename(d)              # a path in JSON or repr has its backslashes doubled; its last part does not
    data, app, pc = (os.path.join(d, x) for x in ("FreeShow", "AppData", "pc"))
    for sub in ("Config", "Shows"): os.makedirs(os.path.join(data, sub))
    os.makedirs(app), os.makedirs(pc)
    f = {}                                                     # name -> path, the files FreeShow's download would have left
    for name in ("one-%s.png" % WORD, "two.webm", "three.PNG", "four.pdf", "five.jpg", "six.mov", "seven.gif"):
        f[name] = os.path.join(pc, name); open(f[name], "wb").write(b"x")
    # the import's shapes (request.ts:983-1008), made-up ids: a header, a media item whose id is the file's path, a song show
    sec = lambda i, n: {"type": "section", "id": "sec%d" % i, "name": n, "scheduleLength": 0, "notes": ""}
    med = lambda name, typ: {"name": os.path.splitext(name)[0], "scheduleLength": 0, "type": typ, "id": f[name]}
    plan = [sec(1, "Pre-service"), med("five.jpg", "image"), sec(2, "Slides Rotation Start"), med("one-%s.png" % WORD, "image"),
            {"type": "show", "id": "pcosong_1", "scheduleLength": 240}, med("two.webm", "video"), med("three.PNG", "image"),
            med("four.pdf", "image"), sec(3, "Announcements"), med("six.mov", "video"), sec(4, "Worship")]
    plan2 = [sec(5, "slides rotation start"), med("seven.gif", "image"), dict(med("six.mov", "video"), name="Announcements"), med("five.jpg", "image")]
    gone = dict(med("five.jpg", "image"), id=os.path.join(pc, "nothere.png"))
    projects = {"p1": {"name": "Service 2026-12-06", "created": 1, "used": 9, "parent": "st1", "shows": plan2, "origin": "pco"},
                "p2": {"name": "Service 2026-12-13", "created": 2, "used": 3, "parent": "st1", "shows": plan, "origin": "pco"},
                "p3": {"name": "Other", "created": 3, "parent": "/", "shows": [sec(6, "Worship"), med("five.jpg", "image")]},
                "p4": {"name": "Empty", "created": 4, "parent": "/", "shows": [sec(7, "Slides Rotation Start"), sec(8, "Announcements")]},
                "p5": {"name": "Pending", "created": 5, "parent": "/", "shows": [sec(9, "Slides Rotation Start"), gone]},
                "p6": {"name": "Plain", "created": 6, "parent": "/", "shows": [{"type": "show", "id": "pcosong_9"}, med("seven.gif", "image"),
                                                                               {"type": "show", "id": "pcosong_10"}, med("five.jpg", "image"), sec(10, "Worship")]}}
    save(os.path.join(data, "Config", "projects.json"), {"projects": projects, "folders": {"st1": {"name": "Sunday", "parent": "/"}}})
    old = {"name": "Announcements Rotation", "category": None, "settings": {"activeLayout": "lay1", "template": None},
           "timestamps": {"created": 5, "modified": 5, "used": 6}, "quickAccess": {}, "meta": {}, "media": {"me1": {"name": "old", "path": f["five.jpg"], "type": "image"}},
           "slides": {"sl1": {"group": "Announcement 1", "color": None, "settings": {}, "notes": "", "items": []}},
           "layouts": {"lay1": {"name": "Default", "notes": "", "slides": [{"id": "sl1", "background": "me1", "nextTimer": 8, "end": True}]}}}
    save(os.path.join(data, "Shows", "Announcements Rotation.show"), ["rot00000001", old])
    save(os.path.join(app, "shows.json"), {"rot00000001": {"name": "Announcements Rotation", "category": None, "timestamps": old["timestamps"], "quickAccess": {}},
                                           "pcosong_1": {"name": "Song", "category": "pco", "timestamps": {"created": 1, "modified": 1, "used": None}, "quickAccess": {}},
                                           "pcosong_9": {"name": "Slides Rotation Start", "category": "planning_center_generic", "quickAccess": {}},
                                           "pcosong_10": {"name": "Announcements", "category": "planning_center_generic", "quickAccess": {}},
                                           "wel00000001": {"name": "Welcome", "category": None, "quickAccess": {}}})
    manual = {**old, "name": "Welcome", "layouts": {"lay1": {"name": "Default", "notes": "", "slides": [{"id": "sl1", "background": "me1"}]}}}
    save(os.path.join(data, "Shows", "Welcome.show"), ["wel00000001", manual])   # a manual show: no timer, no media advance, no end
    st_p = os.path.join(app, "settings.json")                  # FreeShow's default (defaults.ts:80-83): no autoSync key, so auto sync on
    save(st_p, {"mediaFolders": {}, "contentProviderData": {"planningcenter": {"localAlways": False}}}); st0 = open(st_p, "rb").read()
    args = lambda **kw: argparse.Namespace(**{**dict(data=data, appdata=app, project=None, project_name="service", anchor="Slides Rotation Start",
                                                     until="Announcements", show_name="Announcements rotation", seconds=8, force_no_process_check=True), **kw})
    buf, paths = io.StringIO(), [os.path.join(app, "shows.json"), os.path.join(data, "Config", "projects.json"), os.path.join(data, "Shows", "Announcements Rotation.show")]
    snap, bd = lambda: {p: open(p, "rb").read() for p in paths}, os.path.join(d, "FreeShow-backup-" + time.strftime("%Y-%m-%d"))
    nbk, orig = lambda: len(os.listdir(bd)) if os.path.isdir(bd) else 0, snap()

    def refuses(code=None, **kw):
        before, nb = snap(), nbk()
        try:
            with redirect_stdout(buf): rotate(args(**kw))
            raise AssertionError("must refuse: %s" % kw)
        except SystemExit as e: assert (code is None or e.code == code) and WORD not in str(e.code) and tag not in str(e.code), e.code
        assert before == snap() and nb == nbk(), "nothing written and no backup on a refusal: %s" % kw

    with redirect_stdout(buf):
        r1 = rotate(args())
        first = load(paths[2])
        r2 = rotate(args())
    sid, rot = load(paths[2])
    assert r1["project_id"] == r2["project_id"] == "p2", "the newest project whose name contains the text"
    assert sid == "rot00000001" == r1["show_id"] == r2["show_id"] and rot["settings"]["activeLayout"] == "lay1" and rot["name"] == "Announcements Rotation", "reused by name, any case"
    lay = rot["layouts"]["lay1"]["slides"]
    assert [rot["media"][s["background"]]["name"] for s in lay] == ["one-%s" % WORD, "two", "three"], "plan order; the song passed over; .pdf skipped; the Announcements section ends the range"
    assert [rot["media"][s["background"]]["type"] for s in lay] == ["image", "video", "image"] and rot["media"][lay[1]["background"]]["loop"] is False
    assert [s.get("nextTimer") for s in lay] == [8, None, 8] and [s.get("actions") for s in lay] == [None, {"nextAfterMedia": True}, None]
    assert [s.get("end") for s in lay] == [None, None, True] and all(os.path.isabs(m["path"]) for m in rot["media"].values())
    assert "sl1" not in rot["slides"] and "me1" not in rot["media"] and len(rot["slides"]) == 3 == len(rot["media"]), "rebuilt, not appended"
    assert rot["timestamps"]["created"] == 5 and rot["timestamps"]["used"] == 6 and rot["timestamps"]["modified"] > 5
    index = load(paths[0])
    assert set(index) == {"rot00000001", "pcosong_1", "pcosong_9", "pcosong_10", "wel00000001"} and index[sid]["name"] == rot["name"] and index[sid]["timestamps"] == rot["timestamps"]
    items = load(paths[1])["projects"]["p2"]["shows"]
    assert [it.get("id") for it in items] == ["sec1", f["five.jpg"], "sec2", sid, f["one-%s.png" % WORD], "pcosong_1", f["two.webm"], f["three.PNG"], f["four.pdf"], "sec3", f["six.mov"], "sec4"], "placed once, right after the anchor; the plan's media left in place"
    assert items[3] == {"id": sid, "type": "show"} and load(paths[1])["projects"]["p2"]["modified"] > 0
    assert (r1["project_items_added"], r2["project_items_added"], r1["slides"], r1["videos"], r1["skipped"], r1["backups"], r2["backups"]) == (1, 0, 3, 1, 1, 3, 3)
    assert (r1["startup_sync"], r2["startup_sync"]) == (1, 1) and open(st_p, "rb").read() == st0, "auto sync on startup reported; settings.json untouched"
    assert len(os.listdir(os.path.join(d, "FreeShow-backup-" + time.strftime("%Y-%m-%d")))) == 6, "every touched file backed up on each run"
    oldest = {p: min(x for x in os.listdir(bd) if x.startswith(os.path.basename(p) + ".")) for p in paths}
    assert all(open(os.path.join(bd, oldest[p]), "rb").read() == orig[p] for p in paths), "the backups hold the files as they were before the first write"
    first[1]["timestamps"]["modified"] = rot["timestamps"]["modified"]
    assert first == [sid, rot], "a second run changes only the modified stamp"
    with redirect_stdout(buf): r3 = rotate(args(project="p1"))        # by id: the anchor any case; an item named --until ends the range
    sid3, rot3 = load(paths[2]); lay3 = rot3["layouts"]["lay1"]["slides"]
    assert sid3 == sid == r3["show_id"] and r3["project_id"] == "p1" and (r3["slides"], r3["videos"], r3["skipped"]) == (1, 0, 0), "one show for every Sunday"
    assert [rot3["media"][s["background"]]["name"] for s in lay3] == ["seven"] and lay3[0].get("end") is True and lay3[0].get("nextTimer") == 8
    assert [it.get("id") for it in load(paths[1])["projects"]["p1"]["shows"]][:3] == ["sec5", sid, f["seven.gif"]] and r3["project_items_added"] == 1
    cfg = load(st_p); cfg["contentProviderData"]["planningcenter"]["autoSync"] = False; save(st_p, cfg)
    with redirect_stdout(buf): r4 = rotate(args(project="p1"))
    assert (r4["startup_sync"], r4["project_items_added"]) == (0, 0), "auto sync off: the show's place survives the next launch"
    with redirect_stdout(buf): r6 = rotate(args(project="p6")); r6b = rotate(args(project="p6"))   # the anchor and Announcements as plain
    items6 = [it.get("id") for it in load(paths[1])["projects"]["p6"]["shows"]]           # plan items: show refs named in shows.json (request.ts:959-967)
    assert (r6["slides"], r6["project_items_added"], r6b["project_items_added"]) == (1, 1, 0) and items6 == ["pcosong_9", sid, f["seven.gif"], "pcosong_10", f["five.jpg"], "sec10"], items6
    # the booth's first run: --show-name "Announcements" reuses the show of that name; a plain "Announcements" plan item is mapped onto
    # that local show at sync (responsesMain.ts:437-451), so its ref sits at the Announcements position and must end the range there
    ix = load(paths[0]); ix["ann00000001"] = dict(ix.pop("pcosong_10"), category=None); save(paths[0], ix)
    save(os.path.join(data, "Shows", "Announcements.show"), ["ann00000001", dict(old, name="Announcements")])
    p7 = [sec(11, "Slides Rotation Start"), med("one-%s.png" % WORD, "image"), {"type": "show", "id": "ann00000001", "scheduleLength": 0}, med("six.mov", "video"), sec(12, "Worship")]
    pj = load(paths[1]); pj["projects"]["p7"] = {"name": "Mapped", "created": 7, "parent": "/", "shows": p7}; save(paths[1], pj)
    with redirect_stdout(buf): r7 = rotate(args(project="p7", show_name="Announcements")); r7b = rotate(args(project="p7", show_name="Announcements"))
    items7 = [it.get("id") for it in load(paths[1])["projects"]["p7"]["shows"]]
    assert (r7["show_id"], r7["slides"], r7["project_items_added"], r7b["project_items_added"]) == ("ann00000001", 1, 1, 0), (r7, r7b)
    assert items7 == ["sec11", "ann00000001", f["one-%s.png" % WORD], "ann00000001", f["six.mov"], "sec12"], items7
    assert sum(same(v.get("name"), "announcements") for v in load(paths[0]).values()) == 1 and load(os.path.join(data, "Shows", "Announcements.show"))[0] == "ann00000001", "refreshed, not doubled"
    refuses(project="p3")                                              # no anchor section
    refuses(project="p4")                                              # the anchor, then the next section: no media
    refuses(project="p5")                                              # a media file FreeShow has not downloaded
    refuses(project="p9")                                              # an unknown id
    refuses(project_name="nobody")                                     # no name contains the text
    w0 = open(os.path.join(data, "Shows", "Welcome.show"), "rb").read()
    refuses(show_name="welcome")                                       # the show of that name is a manual one: never rebuilt
    assert open(os.path.join(data, "Shows", "Welcome.show"), "rb").read() == w0, "a manual show left as it was"
    freeshow_running = lambda: True
    refuses(code=2, force_no_process_check=False)                      # FreeShow runs
    out = buf.getvalue()
    assert WORD not in out and tag not in out and sid not in out and "Service" not in out, "a filename, path, id or title leaked"
    assert all(l.startswith("FreeShow is running") or json.loads(l) for l in out.splitlines()), "counts only"
    assert "ann00000001" not in out and not [x for _, _, fs in os.walk(d) for x in fs if x.endswith(".voxxa-tmp")], "an id leaked, or a save left its temp file"
    shutil.rmtree(d)
    print("freeshow_rotation self-test ok")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for k in ("--data", "--appdata", "--project", "--project-name"): ap.add_argument(k)
    ap.add_argument("--anchor", default="Slides Rotation Start"), ap.add_argument("--until", default="Announcements")
    ap.add_argument("--show-name", default="Announcements rotation"), ap.add_argument("--seconds", type=float, default=8)
    ap.add_argument("--force-no-process-check", action="store_true", help="the self-test only"), ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test: return self_test()
    all((a.data, a.appdata, a.project or a.project_name)) or ap.error("--data, --appdata and --project or --project-name are required")
    a.seconds = int(a.seconds) if a.seconds == int(a.seconds) else a.seconds
    rotate(a)


if __name__ == "__main__":
    sys.exit(main())
