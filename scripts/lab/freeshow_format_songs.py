# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""W7 FreeShow song formatter (counts only): Planning Center song imports cut into slides of at most --max-lines lines, labels and filler out.
  uv run --no-project freeshow_format_songs.py --data <Documents/FreeShow> --appdata <%APPDATA%/FreeShow> (--all-pco | --show-name <text>)
    [--max-lines 3] [--dry-run] [--force] [--force-no-process-check] | --self-test
FreeShow 1.6.7's Planning Center import writes one slide per arrangement section with every line of it, one text item {style, lines: [{align: "", text:
[{style: "", value}]}]}, group and globalGroup from the section label, {id} in the layout (src/electron/contentProviders/planningCenter/request.ts:1028-1065,
getShow); the show and its shows.json entry carry origin "pco" (src/frontend/IPC/responsesMain.ts:372, 475; components/helpers/show.ts:270). The import
removes only its own things: COLUMN_BREAK / TRANSPOSE lines (songKeywords.ts:5-12), chord lines, bare or [bracketed] section headers (request.ts:109; no
REPEAT or MISC, no parentheses) and "//" repeat delimiters, expanded (request.ts:649-673, 897-935); "(REPEAT)", "MISC 1", "(VAMP)", "x2" and filler lines
reach the slide, so nothing here undoes the import. Per selected show, on the active layout, in order: a line that is only a label (REPEAT, MISC, VAMP,
PRE-CHORUS, TAG, ENDING, INTERLUDE, INSTRUMENTAL, TURNAROUND, INTRO, OUTRO; bare, (parenthesized) or [bracketed], numbered or not, any case) or only a
repeat mark (x2, 2x, (x2)) goes; such a mark, or a parenthesized label, is stripped from the end of a line that keeps words; a line whose letters are only
filler (oh, ooh, yeah, yea, whoa, woah, hey, ah, la, na, mm, hmm, any repetition) or without a letter goes. The slide's lines (its children's folded in) are
cut into the most even chunks of at most --max-lines (10 → 3/3/2/2, 7 → 3/2/2): the first stays on the parent (group, id, layout ref kept), each further
chunk is a child as FreeShow's own split makes one (src/frontend/components/helpers/historyActions.ts:655-683, splitToMaxLines: the parent copied, group and
color null, no globalGroup, items with only lines replaced, a fresh id, parent.children = [ids]; src/types/Show.ts:102, :376); a slide left without a line
leaves the layout with its children. Stamp meta.voxxaFormat = {v: 1, hash: sha256 of the slide lines in layout order}: no stamp → format (a re-sync
re-imports without one; a local copy survives a sync only with Song origin "local", responsesMain.ts:430, :442); the stamp equal to the current hash →
skip; another → hand-edited since, skip unless --force (which formats every selected show). Refuses while FreeShow.exe runs (its quit-time save would
overwrite the files); backs up every file it touches to <data>/../FreeShow-backup-<date>/ before the first write; atomic saves; shows.json keeps its names
and ids (timestamps follow the show); counts only on stdout, never a title, a line or a path. Run after every sync, before Sunday, FreeShow closed, --dry-run first."""
import argparse, hashlib, io, json, os, re, shutil, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))          # python -I keeps the script's folder off sys.path
from freeshow_place import freeshow_running, hid, load, save            # W5's proven helpers (hid: 11 characters, like FreeShow's uid())

LABEL = r"(?:REPEAT|MISC|VAMP|PRE[- ]?CHORUS|TAG|ENDING|INTERLUDE|INSTRUMENTAL|TURNAROUND|INTRO|OUTRO)(?:\s*\d+)?"
MARK = r"(?:\bx\s*\d+\b|\b\d+\s*x\b)"                                   # x2, 2x; the word boundary keeps "box 2" whole
WRAP = lambda body: r"(?:[\(\[]\s*" + body + r"\s*[\)\]]|" + body + ")"   # (body), [body] or bare
LABEL_LINE = re.compile(r"^" + WRAP(LABEL + r"(?:\s+" + MARK + ")?") + r":?$", re.I)
MARK_LINE = re.compile(r"^" + WRAP(MARK) + r"$", re.I)
TRAIL = re.compile(r"\s*(?:[\(\[]\s*(?:" + LABEL + r"(?:\s+" + MARK + ")?|" + MARK + r")\s*[\)\]]|" + MARK + r")$", re.I)   # the label line's body
FILLER = {"oh", "yeah", "yea", "whoa", "woah", "hey", "ah", "la", "na", "m", "hm"}   # with doubled letters collapsed: ooh → oh, hmm → hm
LETTERS = re.compile(r"[^\W\d_]+")


def text_of(line): return "".join(str(r.get("value", "")) for r in line.get("text") or [])


def clean(s):
    """The kept text of one line, or None: a label or mark line, a filler-only line or one without a letter goes."""
    s = s.strip()
    if LABEL_LINE.match(s) or MARK_LINE.match(s): return None
    for _ in range(3): s = TRAIL.sub("", s).strip()                     # "(REPEAT) x2" takes two passes
    words = [re.sub(r"(.)\1+", r"\1", w) for w in LETTERS.findall(s.lower())]
    return s if words and not all(w in FILLER for w in words) else None


def sizes(n, mx):
    """The most even cut of n lines into chunks of at most mx: 10 → [3, 3, 2, 2], 7 → [3, 2, 2], 5 → [3, 2], 4 → [2, 2]."""
    k = -(-n // mx)
    return [n // k + (i < n % k) for i in range(k)]


def text_items(slide): return [j for j, it in enumerate(slide.get("items") or []) if isinstance(it.get("lines"), list)]


def units(slides, ref): return [ref["id"]] + [c for c in (slides.get(ref["id"]) or {}).get("children") or [] if c in slides]


def digest(slides, refs):
    """sha256 of every slide's line texts, children after their parent, in layout order: the stamp and the hand-edit check."""
    h = hashlib.sha256()
    for ref in refs:
        for sid in units(slides, ref):
            s = slides.get(sid) or {}
            h.update(("\n".join(text_of(l) for j in text_items(s) for l in s["items"][j]["lines"]) + "\x1f").encode("utf-8"))
        h.update(b"\x1e")
    return h.hexdigest()


def layout_id(show):                                                    # the active layout, else the first (formatTextEditor.ts:95-98)
    lid = (show.get("settings") or {}).get("activeLayout"); return lid if lid in (show.get("layouts") or {}) else next(iter(show.get("layouts") or {}), None)


def reformat(show, lid, mx):
    """Cleans and re-chunks every slide of the layout in place: [lines dropped, slides before, slides after] (children counted)."""
    layout, slides, refs, n = show["layouts"][lid], show["slides"], [], [0, 0, 0]
    for ref in layout.get("slides") or []:
        pid, kids = ref["id"], units(slides, ref)[1:]
        par = slides.get(pid); tis = text_items(par or {})
        if par is None or not tis:                                      # a dangling ref, or a slide without a text box: left as it is
            refs.append(ref); n[1] += len(kids) + (par is not None); n[2] += len(kids) + (par is not None); continue
        n[1] += 1 + len(kids)
        cols, src = [], [par] + [slides[c] for c in kids]              # per text item: the kept lines of the parent then its children
        for j in tis:
            kept = []
            for l in [l for s in src for it in (s.get("items") or [])[j:j + 1] for l in it.get("lines") or []]:
                t = clean(text_of(l))
                if t is None: n[0] += 1; continue
                kept.append(l if t == text_of(l) else dict(l, text=[dict((l.get("text") or [{}])[0], value=t)]))   # the first run's style
            cols.append(kept)
        for c in kids: del slides[c]
        par.pop("children", None)
        total = max(len(c) for c in cols)
        if not total: del slides[pid]; continue                        # nothing left: the slide and its children leave the layout
        ids, at = [], 0
        for k, m in enumerate(sizes(total, mx)):
            items = [dict(it) for it in par["items"]]
            for j, col in zip(tis, cols): items[j]["lines"] = col[at:at + m]
            if k == 0: par["items"] = items
            else:
                cid = hid(pid, "child", k); ids.append(cid)             # the same id on every run for the same parent and position
                slides[cid] = dict({kk: v for kk, v in par.items() if kk not in ("globalGroup", "children", "id")}, group=None, color=None, items=items)
            at += m
        if ids: par["children"] = ids
        cm = {c: v for c, v in (ref.get("children") or {}).items() if c in ids}   # a child's layout data survives only for an id that
        ref.pop("children", None)                                                # still exists (an import has none)
        if cm: ref["children"] = cm
        refs.append(ref); n[2] += 1 + len(ids)
    layout["slides"] = refs
    return n


def same(a, b): return (a or "").strip().lower() == (b or "").strip().lower()


def fmt(a):
    if not a.force_no_process_check and freeshow_running(): print("FreeShow is running; nothing written."); sys.exit(2)
    index_p, shows_dir = os.path.join(a.appdata, "shows.json"), os.path.join(a.data, "Shows")   # checked first: a traceback would print the path
    os.path.isfile(index_p) and os.path.isdir(shows_dir) or sys.exit("no shows.json under --appdata or no Shows folder under --data; nothing written"); index, picked = load(index_p), []
    for name in sorted(os.listdir(shows_dir)):                          # a show file is [id, show], named after the show (save.ts:85)
        try: sid, show = load(os.path.join(shows_dir, name)) if name.lower().endswith(".show") else (None, None)
        except (ValueError, TypeError): continue
        if not isinstance(show, dict) or not isinstance(show.get("slides"), dict) or layout_id(show) is None: continue
        pco = show.get("origin") == "pco" or (index.get(sid) or {}).get("origin") == "pco"
        if same(show.get("name"), a.show_name) if a.show_name else pco: picked.append((os.path.join(shows_dir, name), sid, show))
    picked or sys.exit("no show selected (no show of origin pco, or none of that name); nothing written")
    n = dict.fromkeys(("shows", "formatted", "skipped_unchanged", "skipped_hand_edited", "lines_dropped", "slides_before", "slides_after", "backups"), 0)
    now, writes = int(time.time() * 1000), []
    for p, sid, show in picked:
        n["shows"] += 1
        lid, stamp = layout_id(show), (show.get("meta") or {}).get("voxxaFormat") or {}
        if stamp and not a.force:
            n["skipped_unchanged" if isinstance(stamp, dict) and stamp.get("hash") == digest(show["slides"], show["layouts"][lid].get("slides") or []) else "skipped_hand_edited"] += 1; continue
        d, b, af = reformat(show, lid, a.max_lines)
        n["lines_dropped"] += d; n["slides_before"] += b; n["slides_after"] += af; n["formatted"] += 1
        show.setdefault("meta", {})["voxxaFormat"] = {"v": 1, "hash": digest(show["slides"], show["layouts"][lid]["slides"])}
        show.setdefault("timestamps", {})["modified"] = now
        writes.append((p, sid, show))
    if a.dry_run or not writes: print(json.dumps(n)); return n
    bdir = os.path.join(os.path.dirname(os.path.abspath(a.data)), "FreeShow-backup-" + time.strftime("%Y-%m-%d"))
    os.makedirs(bdir, exist_ok=True); tag = time.strftime("%H%M%S") + "%03d" % (now % 1000)
    for p in [index_p] + [w[0] for w in writes]:                        # every file this run touches, before the first write
        shutil.copy2(p, os.path.join(bdir, "%s.%s" % (os.path.basename(p), tag))); n["backups"] += 1
    for p, sid, show in writes:
        save(p, [sid, show])
        if sid in index: index[sid]["timestamps"] = show["timestamps"]  # the index follows the show; names and ids untouched
    save(index_p, index)
    print(json.dumps(n)); return n


def self_test():
    import tempfile
    from contextlib import redirect_stdout
    global freeshow_running
    WORD = "zorblax"                                                    # made up: a word of a slide line that must never be printed
    d = tempfile.mkdtemp(); tag, esc = os.path.basename(d), d.replace("\\", "\\\\")   # a Windows path in JSON has doubled backslashes
    data, app = os.path.join(d, "FreeShow"), os.path.join(d, "AppData"); os.makedirs(os.path.join(data, "Shows")), os.makedirs(app)
    STYLE, L = "left:50px;top:120px;width:1820px;height:840px;", lambda v, st="": {"align": "", "text": [{"style": st, "value": v}]}   # request.ts:1028, 1046-1052
    R = lambda *runs: {"align": "center", "text": [{"style": s, "value": v} for s, v in runs]}   # below: public-domain hymn lines (Newton 1779; Wade, 18th c.)
    verse = [L("(REPEAT)"), L("Amazing grace how sweet the sound"), R(("", "That saved a "), ("color:red;", "wretch like me")), L("MISC 1"), L("I once was lost but now am found"),
             R(("font-size:80px;", "Was blind but "), ("", "now I see x2")), L("Oh"), L("Yeah, yeah!"), L("(PRE-CHORUS)"), L("Oh how sweet the sound"), L("(Vamp)"), L("Ooh ooh"), L("Whoa-oh-oh"),
             L(""), L("Tag"), L("repeat 2"), L("[Intro]"), L("Instrumental"), L("2x"), L("(x2)"), L("Turnaround 3"), L("La la la"), L("Hmm, mmm"), L("%s quivven (REPEAT)" % WORD),
             L("Fendrel woll [x2]"), L("Outro:"), L("pre chorus"), L("Interlude 2 x4"), L("---"), L("O come all ye faithful"), L("Ending")]
    chorus, sixteen = [L(w) for w in ("Brimwell tarn", "Soffle keen", "Dovram lith", "Quenby stour")], [L("Line %d marrow" % i) for i in range(16)]

    def pco(x, groups, origin="pco", **extra):                          # the import's show (request.ts:1028-1102), made-up ids
        slides = {"s%d%s" % (i, x): {"group": g, "globalGroup": g.lower(), "color": None, "settings": {}, "notes": "", "items": [{"style": STYLE, "lines": ls}]} for i, (g, ls) in enumerate(groups)}
        return dict({"name": "Song " + x.upper(), "category": "planning_center", "timestamps": {"created": 1, "modified": 2, "used": None}, "settings": {"activeLayout": "lay" + x, "template": None},
                     "meta": {"title": "Song " + x.upper(), "author": "", "publisher": "", "copyright": "", "CCLI": "", "key": "", "BPM": ""}, "slides": slides, "media": {},
                     "layouts": {"lay" + x: {"name": "Default", "notes": "", "slides": [{"id": s} for s in slides]}}}, **({"origin": origin} if origin else {}), **extra)
    A = pco("a", [("Verse 1", verse), ("Chorus", chorus), ("Bridge", [L("(REPEAT)"), L("Oh oh oh")]), ("Verse 2", chorus[:3]), ("Ending", chorus[:1])])
    A["slides"]["s1a"]["items"].append({"style": "left:0px;", "type": "media", "src": "pic.png"}); A["layouts"]["laya"]["slides"][4] = {"id": "s4a", "nextTimer": 5, "color": "#ff0000"}
    B, C = pco("b", [("Verse 1", sixteen), ("Chorus", chorus[:3])]), pco("c", [("Verse 1", chorus[:2])], origin=None)   # C: origin only in the index
    D = pco("d", [("Verse 1", [L("(REPEAT)"), L("Pellam dor"), L("Hask veyl"), L("Oh"), L("Grint sabe x2")])], origin=None, name="Not Pco", category=None)
    ids, index = {"a": "pcosong_1", "b": "pcosong_2", "c": "pcosong_3", "d": "loc00000001"}, {"wel00000001": {"name": "Welcome", "category": None, "quickAccess": {}}}
    for k, show in zip("abcd", (A, B, C, D)):
        save(os.path.join(data, "Shows", show["name"] + ".show"), [ids[k], show])
        index[ids[k]] = dict({"name": show["name"], "category": show["category"], "timestamps": show["timestamps"], "quickAccess": {}}, **({"origin": "pco"} if k != "d" else {}))
    save(os.path.join(data, "Shows", "junk.show"), {}); open(os.path.join(data, "Shows", "notes.txt"), "w").write("x"); save(os.path.join(app, "shows.json"), index)
    args = lambda **kw: argparse.Namespace(**{**dict(data=data, appdata=app, show_name=None, all_pco=True, max_lines=3, dry_run=False, force=False, force_no_process_check=True), **kw})
    P = lambda name: os.path.join(data, "Shows", name + ".show"); paths = [os.path.join(app, "shows.json")] + [P(s["name"]) for s in (A, B, C, D)]
    snap, bd = lambda: {p: open(p, "rb").read() for p in paths}, os.path.join(d, "FreeShow-backup-" + time.strftime("%Y-%m-%d"))
    nbk, texts, buf = lambda: len(os.listdir(bd)) if os.path.isdir(bd) else 0, lambda s: [text_of(l) for l in s["items"][0]["lines"]], io.StringIO()

    def run(**kw):
        with redirect_stdout(buf): return fmt(args(**kw))

    assert [sizes(n, 3) for n in range(1, 17)] == [[1], [2], [3], [2, 2], [3, 2], [3, 3], [3, 2, 2], [3, 3, 2], [3, 3, 3], [3, 3, 2, 2], [3, 3, 3, 2], [3, 3, 3, 3], [3, 3, 3, 2, 2],
                                                   [3, 3, 3, 3, 2], [3, 3, 3, 3, 3], [3, 3, 3, 3, 2, 2]] and sizes(5, 2) == [2, 2, 1] and sizes(0, 3) == [], "the most even cut"
    assert clean("Repeat the sounding joy") == "Repeat the sounding joy" and clean("box 2") == "box 2" and clean("Introduce") == "Introduce" and clean("O") == "O", "whole lines only; word boundaries"
    assert clean("Holy, holy, holy (REPEAT) x2") == "Holy, holy, holy" and clean("Holy, holy, holy [Repeat 2x]") == "Holy, holy, holy" and clean("(REPEAT) x2") is None and clean("Oh yeah x2") is None and clean(" \t") is None
    orig = snap(); r0 = run(dry_run=True)
    assert snap() == orig and nbk() == 0, "a dry run writes nothing and takes no backup"; r1 = run()
    assert r1 == {"shows": 3, "formatted": 3, "skipped_unchanged": 0, "skipped_hand_edited": 0, "lines_dropped": 25, "slides_before": 8, "slides_after": 15, "backups": 4}, r1
    assert r0 == dict(r1, backups=0) and nbk() == 4 and all(open(os.path.join(bd, x), "rb").read() == orig[p] for p in paths[:4] for x in os.listdir(bd) if x.startswith(os.path.basename(p) + ".")), "backups hold the files as they were"
    sidA, a = load(P("Song A")); lay = a["layouts"]["laya"]["slides"]; v = a["slides"]["s0a"]; kids = v["children"]; ch = a["slides"]["s1a"]; cc = a["slides"][ch["children"][0]]
    assert sidA == "pcosong_1" and [r["id"] for r in lay] == ["s0a", "s1a", "s3a", "s4a"] and "s2a" not in a["slides"], "the empty slide left the layout; the others kept their ids"
    assert kids == [hid("s0a", "child", 1), hid("s0a", "child", 2)] and all(len(k) == 11 and k not in [r["id"] for r in lay] for k in kids), "children: fresh 11-character ids, no layout ref"
    assert texts(v) == ["Amazing grace how sweet the sound", "That saved a wretch like me", "I once was lost but now am found"], "3 of 8 on the parent"
    assert texts(a["slides"][kids[0]]) == ["Was blind but now I see", "Oh how sweet the sound", "%s quivven" % WORD] and texts(a["slides"][kids[1]]) == ["Fendrel woll", "O come all ye faithful"], "3/3/2"
    assert v["items"][0]["lines"][1]["text"] == [{"style": "", "value": "That saved a "}, {"style": "color:red;", "value": "wretch like me"}], "an unchanged line keeps its runs"
    assert a["slides"][kids[0]]["items"][0]["lines"][0] == {"align": "center", "text": [{"style": "font-size:80px;", "value": "Was blind but now I see"}]}, "a rebuilt line: one run, the first run's style"
    assert all(c["group"] is None and c["color"] is None and "globalGroup" not in c and "children" not in c and c["settings"] == {} and c["notes"] == "" and c["items"][0]["style"] == STYLE for c in map(a["slides"].get, kids))
    assert v["group"] == "Verse 1" and v["globalGroup"] == "verse 1" and len(ch["children"]) == 1 and texts(ch) + texts(cc) == [text_of(l) for l in chorus] and [it.get("type") for it in cc["items"]] == [None, "media"], "the group once; 2/2; the media item copied"
    assert lay[3] == {"id": "s4a", "nextTimer": 5, "color": "#ff0000"} and "children" not in a["slides"]["s3a"] and texts(a["slides"]["s3a"]) == texts(ch) + texts(cc)[:1], "layout data kept; a 3-line slide untouched"
    b = load(P("Song B"))[1]; bk = b["slides"]["s0b"]["children"]
    assert [len(texts(b["slides"][s])) for s in ["s0b"] + bk] == [3, 3, 3, 3, 2, 2] and [t for s in ["s0b"] + bk for t in texts(b["slides"][s])] == [text_of(l) for l in sixteen] and "children" not in b["slides"]["s1b"], "16 → 3/3/3/3/2/2 in order"
    st, ix = a["meta"]["voxxaFormat"], load(paths[0])
    assert st["v"] == 1 and len(st["hash"]) == 64 and st["hash"] == digest(a["slides"], lay) and a["meta"]["title"] == "Song A" and load(P("Song C"))[1]["meta"]["voxxaFormat"]["v"] == 1, "stamped; the meta kept"
    assert set(ix) == set(index) and all(ix[k]["name"] == index[k]["name"] for k in ix) and ix[sidA]["timestamps"] == a["timestamps"] and a["timestamps"]["modified"] > 2 and ix["loc00000001"] == index["loc00000001"], "the index: names and ids kept"
    assert open(P("Not Pco"), "rb").read() == orig[P("Not Pco")], "a show without origin pco untouched by --all-pco"; first = snap(); r2 = run()
    assert r2 == {"shows": 3, "formatted": 0, "skipped_unchanged": 3, "skipped_hand_edited": 0, "lines_dropped": 0, "slides_before": 0, "slides_after": 0, "backups": 0} and snap() == first and nbk() == 4, "idempotent: no write, no backup"
    a["slides"][kids[1]]["items"][0]["lines"][0]["text"][0]["value"] = "Fendrel wollen"; save(P("Song A"), [sidA, a])   # the founder's hand edit
    c = load(P("Song C")); c[1]["meta"]["voxxaFormat"] = "[object Object]"; save(P("Song C"), c); r3 = run(); r4 = run(force=True); a4 = load(P("Song A"))[1]   # C: typed over
    assert (r3["skipped_hand_edited"], r3["skipped_unchanged"], r3["formatted"], r3["backups"]) == (2, 1, 0, 0) and isinstance(load(P("Song C"))[1]["meta"]["voxxaFormat"], dict) and (r4["formatted"], r4["slides_before"], r4["slides_after"], r4["lines_dropped"], r4["backups"]) == (3, 15, 15, 0, 4) and nbk() == 8
    assert a4["slides"]["s0a"]["children"] == kids and texts(a4["slides"][kids[1]]) == ["Fendrel wollen", "O come all ye faithful"] and a4["meta"]["voxxaFormat"]["hash"] != st["hash"], "--force re-chunks the edited text, same ids"
    r5 = run(show_name="song b", max_lines=2, force=True); b5 = load(P("Song B"))[1]; r6 = run(show_name="not pco"); d6 = load(P("Not Pco"))[1]
    assert (r5["shows"], r5["formatted"], r5["slides_before"], r5["slides_after"]) == (1, 1, 7, 10) and [len(texts(b5["slides"][s])) for s in ["s0b"] + b5["slides"]["s0b"]["children"]] == [2] * 8, "a new --max-lines with --force"
    assert r6 == {"shows": 1, "formatted": 1, "skipped_unchanged": 0, "skipped_hand_edited": 0, "lines_dropped": 2, "slides_before": 1, "slides_after": 1, "backups": 2}, r6
    assert texts(d6["slides"]["s0d"]) == ["Pellam dor", "Hask veyl", "Grint sabe"] and "children" not in d6["slides"]["s0d"] and "origin" not in d6, "one show by name, any case"; before, nb = snap(), nbk()
    for kw, code in ((dict(show_name=WORD), str), (dict(data=os.path.join(d, "nope")), str), (dict(force_no_process_check=False), 2)):   # no such show; no folder; FreeShow runs
        freeshow_running = lambda: True
        try: run(**kw); raise AssertionError("must refuse: %s" % kw)
        except SystemExit as e: assert (isinstance(e.code, str) and WORD not in e.code and tag not in e.code) if code is str else e.code == code, e.code
        assert before == snap() and nb == nbk(), "nothing written and no backup on a refusal"
    out = buf.getvalue(); assert WORD not in out and tag not in out and esc not in out and d not in out and "Song" not in out and "Amazing" not in out and "pcosong" not in out, "a word, title, path or id leaked"
    assert all(l.startswith("FreeShow is running") or json.loads(l) for l in out.splitlines()) and not [x for _, _, fs in os.walk(d) for x in fs if x.endswith(".voxxa-tmp")], "counts only; no temp file left"
    shutil.rmtree(d); print("freeshow_format_songs self-test ok")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for k in ("--data", "--appdata", "--show-name"): ap.add_argument(k)
    ap.add_argument("--all-pco", action="store_true", help="every show FreeShow imported from Planning Center (origin pco)")
    ap.add_argument("--max-lines", type=int, default=3), ap.add_argument("--dry-run", action="store_true"), ap.add_argument("--force", action="store_true")
    ap.add_argument("--force-no-process-check", action="store_true", help="the self-test only"), ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test: return self_test()
    all((a.data, a.appdata)) and bool(a.show_name) != a.all_pco or ap.error("--data, --appdata and one of --all-pco or --show-name are required")
    a.max_lines >= 1 or ap.error("--max-lines must be 1 or more")
    fmt(a)


if __name__ == "__main__":
    sys.exit(main())
