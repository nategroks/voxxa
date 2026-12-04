# /// script
# requires-python = ">=3.9"
# dependencies = []
# ///
"""W8 shadow-Sunday observer: a read-only log of what FreeShow's output shows (ids, indices and ms only), the operator's truth while
voxxad runs `--shadow` beside it and moves nothing. Needs freeshow_probe.py beside it (its loopback-only `post`).
  VOXXA_FS_KEY=<env only, never an argument or a file> python -I freeshow_observe.py [--out observed.jsonl] [--port 5506] [--every-ms 250]
  python -I freeshow_observe.py --fixture <dir> --set <sets\\<date>-<fnv1a>.json> [--observed <jsonl> (--log <session.jsonl> | --t0-ms N)]
  python -I freeshow_observe.py --self-test
Observe: `get_output` every --every-ms; one line per change `{t_ms, show_id, layout_id, index}` (Unix ms of the poll that first saw it,
so the press was up to every_ms + the reply earlier; three nulls while the output is cleared) between `start` and `stop` lines (counts),
appended to --out; Ctrl-C stops it cleanly, a first poll that is not 200 stops it with a sentence; stdout holds counts only. Fixture:
`setlist.json` from the set file (ADR-038: every FreeShow entry one voxxa slide, so voxxad's song/slide are the observer's show/index),
for `voxxad --shadow --setlist` and the eval, and, with the observer file, `truth.jsonl` (ADR-015 § 5) for `voxxa-eval --actions
<session.jsonl> <dir>`: t_ms relative to voxxad's t = 0, the shadow log's creation time (read it in place) unless --t0-ms names it."""
import argparse, itertools, json, os, statistics, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))          # python -I keeps the script's folder off sys.path
from freeshow_probe import ID, dig, post                               # V3e's proven loopback-only POST (the key in Authorization only)

POST = post                                                              # the self-test swaps in a poll that raises KeyboardInterrupt


def now_ms():
    return int(time.time() * 1000)


def state(port, key, timeout):
    """((show_id, layout_id, index) | three Nones while cleared | None on a non-200), the reply ms, the status; ids must pass ID."""
    code, ms, rep = POST(port, key, {"action": "get_output"}, timeout)
    if code != 200:
        return None, ms, code
    s = dig(rep, "data", "slide")
    if not isinstance(s, dict):
        return (None, None, None), ms, code
    ok = lambda v: v if isinstance(v, str) and ID.match(v) else None
    return (ok(s.get("id")), ok(s.get("layout")), s.get("index") if type(s.get("index")) is int else None), ms, code


def observe(a, key):
    out, last, n, ms_all = open(a.out, "a", encoding="utf-8"), "unseen", {"polls": 0, "changes": 0, "errors": 0}, []
    def line(t, **kw):
        out.write(json.dumps({"t_ms": t, **kw}) + "\n"), out.flush()      # flushed per line: a killed process loses nothing
    line(now_ms(), event="start", port=a.port, every_ms=a.every_ms)
    try:
        while True:
            t0, t = time.perf_counter(), now_ms()
            st, ms, code = state(a.port, key, a.timeout)
            n["polls"] += 1
            ms_all.append(ms)
            if st is None and n["polls"] == 1:                           # never a silent hour of 401s or refused connections
                sys.exit(f"stopped: the first get_output got {code}, not 200 (no FreeShow API on this PC's port {a.port}, or the key is wrong)")
            if st is None:
                n["errors"] += 1
            elif st != last:
                last = st
                n["changes"] += 1
                line(t, show_id=st[0], layout_id=st[1], index=st[2])
            time.sleep(max(0.0, a.every_ms / 1000 - (time.perf_counter() - t0)))
    except KeyboardInterrupt:
        pass
    finally:
        line(now_ms(), event="stop", median_ms=round(statistics.median(ms_all)) if ms_all else None, **n)
        out.close()
    print(json.dumps(n))
    return n


def fixture(a):
    """`<dir>/setlist.json` from the set file and, with --observed, `<dir>/truth.jsonl`; counts on stdout. A show the set does not
    name is `other_show`, an index past the song `out_of_range`, a change before voxxad's t = 0 `before_start`, a cleared output a blank."""
    if a.observed and a.log is None and a.t0_ms is None:
        sys.exit("--observed needs --log (voxxad's shadow log, read in place) or --t0-ms")
    songs, gid = json.load(open(a.set, encoding="utf-8"))["songs"], itertools.count()
    os.makedirs(a.fixture, exist_ok=True)
    setlist = [{"title": g["title"], "slides": [{"id": next(gid), "text": s["text"]} for s in g["slides"]],
                **({"sections": g["sections"]} if g.get("sections") else {})} for g in songs]
    with open(os.path.join(a.fixture, "setlist.json"), "w", encoding="utf-8") as f:
        json.dump({"setlist": setlist}, f, ensure_ascii=False)
    n = {"songs": len(songs), "slides": next(gid), "with_show": sum(1 for g in songs if g.get("app"))}
    if a.observed:
        by_show = {g["app"]["show_id"]: (i, len(g["slides"])) for i, g in enumerate(songs) if g.get("app")}
        st = None if a.t0_ms is not None else os.stat(a.log)
        t0 = a.t0_ms if st is None else int((getattr(st, "st_birthtime", None) or st.st_ctime) * 1000)   # Windows: creation time
        rows = []
        n.update(rows=0, blank=0, other_show=0, out_of_range=0, before_start=0, t0_ms=t0)
        for o in map(json.loads, filter(str.strip, open(a.observed, encoding="utf-8"))):
            t, show, i = o["t_ms"] - t0, o.get("show_id"), o.get("index")
            if "event" in o:
                continue
            if t < 0:
                n["before_start"] += 1
            elif show is None:
                rows.append({"t_ms": t, "blank": True})
                n["blank"] += 1
            elif show not in by_show:
                n["other_show"] += 1
            elif not (type(i) is int and 0 <= i < by_show[show][1]):
                n["out_of_range"] += 1
            else:
                rows.append({"t_ms": t, "song": by_show[show][0], "slide": i})
                n["rows"] += 1
        with open(os.path.join(a.fixture, "truth.jsonl"), "w", encoding="utf-8") as f:
            f.writelines(json.dumps(r) + "\n" for r in rows)
    print(json.dumps(n))
    return n


def self_test():
    import http.server, io, socket, tempfile, threading
    from contextlib import redirect_stdout
    global POST
    KEY, WORD = "selftest-token-9x", "zorblax-sentinel"                  # made up: the fake's key and its text fields
    plan = {3: ("s1", "l1", 1), 5: None, 7: ("s2", "l2", 0), 9: ("s2", "l2", 2)}   # from poll N on, the output shows this
    st = {"out": ("s1", "l1", 0), "polls": 0}

    class Fake(http.server.BaseHTTPRequestHandler):
        def log_message(self, *x): pass
        def do_POST(self):
            json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            if self.headers.get("Authorization") != "Bearer " + KEY:
                return self.reply(401, {"error": "Unauthorized"})
            st["polls"] += 1
            o = st["out"] = plan.get(st["polls"], st["out"])
            slide = {"id": o[0], "layout": o[1], "index": o[2], "line": 0, "text": WORD, "name": WORD} if o else None
            self.reply(200, {"action": "get_output", "data": {"slide": slide, "background": {"path": WORD}} if o else None})
        def reply(self, code, obj=None):
            self.send_response(code), self.end_headers()
            obj is None or self.wfile.write(json.dumps(obj).encode())

    srv = http.server.ThreadingHTTPServer((socket.gethostbyname("localhost"), 0), Fake)   # the IPv4 loopback post() dials
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    os.environ["VOXXA_FS_KEY"], d, buf, real = KEY, tempfile.mkdtemp(), io.StringIO(), POST
    args = lambda **kw: argparse.Namespace(**{"port": srv.server_address[1], "every_ms": 50, "timeout": 0.5, **kw})

    def ten_polls_then_ctrl_c(*x):                                        # the eleventh poll is the operator's Ctrl-C
        if st["polls"] >= 10:
            raise KeyboardInterrupt
        return real(*x)
    POST, obs, began = ten_polls_then_ctrl_c, os.path.join(d, "observed.jsonl"), time.perf_counter()
    with redirect_stdout(buf): n = observe(args(out=obs), KEY)
    took, lines = time.perf_counter() - began, [json.loads(l) for l in open(obs, encoding="utf-8")]
    assert n == {"polls": 10, "changes": 5, "errors": 0}, n
    assert [l.get("event") for l in lines] == ["start"] + [None] * 5 + ["stop"], lines
    assert [(l["show_id"], l["layout_id"], l["index"]) for l in lines[1:-1]] == [("s1", "l1", 0), ("s1", "l1", 1), (None, None, None), ("s2", "l2", 0), ("s2", "l2", 2)], lines
    assert all(x["t_ms"] <= y["t_ms"] for x, y in zip(lines, lines[1:])) and lines[0]["t_ms"] <= now_ms(), "t_ms must not go back"
    assert 0.45 <= took < 3.0 and lines[-1]["median_ms"] is not None, took    # 10 polls at 50 ms: the cadence, not a spin
    POST, stopped, wrong = real, None, os.path.join(d, "wrong.jsonl")
    try:
        with redirect_stdout(buf): observe(args(out=wrong), "wrong-key-for-the-test")
    except SystemExit as e:
        stopped = str(e)
    assert stopped and "401" in stopped and len(open(wrong, encoding="utf-8").readlines()) == 2, stopped   # start, stop; nothing else
    srv.shutdown()
    sec = [{"kind": "verse", "slides": [0, 1]}]
    songs = [{"title": "P1", "app": {"show_id": "s1", "layout_id": "l1"}, "sections": sec,
              "slides": [{"app_index": 0, "text": WORD + " a"}, {"app_index": 1, "text": WORD + " b"}]},
             {"title": "P2", "app": None, "slides": [{"app_index": 0, "text": WORD}], "sections": []},
             {"title": "P3", "app": {"show_id": "s2", "layout_id": "l2"}, "slides": [{"app_index": i, "text": WORD} for i in range(3)]}]
    set_file, fx = os.path.join(d, "set.json"), os.path.join(d, "fixture")
    json.dump({"v": 1, "built_at": "2026-12-06 09:30", "presenter": "freeshow", "songs": songs}, open(set_file, "w"))
    seen = [(500, "s1", "l1", 0), (1000, "s1", "l1", 0), (3500, "s1", "l1", 1), (6000, None, None, None), (8000, "s2", "l2", 2),
            (9000, "s2", "l2", 5), (9500, "s9", "l9", 0), (10000, "s1", "l1", 1)]
    with open(obs, "w", encoding="utf-8") as f:
        f.write(json.dumps({"t_ms": 400, "event": "start", "port": 1, "every_ms": 250}) + "\n")
        f.writelines(json.dumps(dict(zip(("t_ms", "show_id", "layout_id", "index"), s))) + "\n" for s in seen)
    with redirect_stdout(buf): n = fixture(args(fixture=fx, set=set_file, observed=obs, log=None, t0_ms=1000))
    assert n == {"songs": 3, "slides": 6, "with_show": 2, "rows": 4, "blank": 1, "other_show": 1, "out_of_range": 1, "before_start": 1, "t0_ms": 1000}, n
    sl = json.load(open(os.path.join(fx, "setlist.json"), encoding="utf-8"))["setlist"]
    assert [s["title"] for s in sl] == ["P1", "P2", "P3"] and [x["id"] for s in sl for x in s["slides"]] == list(range(6)), sl
    assert sl[0]["sections"] == sec and "sections" not in sl[1] and sl[2]["slides"][2]["text"] == WORD, sl
    truth = [json.loads(l) for l in open(os.path.join(fx, "truth.jsonl"), encoding="utf-8")]
    assert truth == [{"t_ms": 0, "song": 0, "slide": 0}, {"t_ms": 2500, "song": 0, "slide": 1}, {"t_ms": 5000, "blank": True},
                     {"t_ms": 7000, "song": 2, "slide": 2}, {"t_ms": 9000, "song": 0, "slide": 1}], truth
    log, before = os.path.join(d, "session.jsonl"), now_ms()
    open(log, "w").close()                                                 # voxxad creates its log at t = 0: the anchor
    with open(obs, "w", encoding="utf-8") as f:
        f.write(json.dumps({"t_ms": now_ms() + 100000, "show_id": "s2", "layout_id": "l2", "index": 1}) + "\n")
    with redirect_stdout(buf): n = fixture(args(fixture=fx, set=set_file, observed=obs, log=log, t0_ms=None))
    t = json.loads(open(os.path.join(fx, "truth.jsonl"), encoding="utf-8").read())["t_ms"]
    assert n["rows"] == 1 and before - 2000 <= n["t0_ms"] <= now_ms() and 90000 <= t <= 102000, (n, t)
    assert WORD not in buf.getvalue() + open(obs, encoding="utf-8").read() and KEY not in buf.getvalue(), "a text field or the key leaked"
    print("freeshow_observe self-test ok")


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", default=time.strftime("observed-%Y%m%d-%H%M.jsonl")), ap.add_argument("--port", type=int, default=5506)
    ap.add_argument("--every-ms", type=int, default=250), ap.add_argument("--timeout", type=float, default=0.75)
    ap.add_argument("--fixture"), ap.add_argument("--set"), ap.add_argument("--observed"), ap.add_argument("--log")
    ap.add_argument("--t0-ms", type=int), ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        self_test()
    elif a.fixture or a.set:
        fixture(a) if a.fixture and a.set else ap.error("--fixture <dir> and --set <set.json> go together")
    else:
        observe(a, os.environ.get("VOXXA_FS_KEY") or sys.exit("set VOXXA_FS_KEY in the environment first (never an argument or a file)"))
