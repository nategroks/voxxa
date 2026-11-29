# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""V3e FreeShow probe (numbers only). Booth PC, weekday, FreeShow's output NOT on the projector or the stream.
  VOXXA_FS_KEY=<env only, never an argument or file> uv run --no-project freeshow_probe.py [--port 5505]
  [--show-id ID --layout-id ID] [--record DIR] [--pause S] | --self-test
Fixed sequence to 127.0.0.1 only (no proxy, no redirect), a --pause between moves, then exit. Prints status, ms and, for getters, key names plus slide.id/layout/index;
every other value shows as its type and length (redacted at the parse step: no text, name, path, lyrics, words or
value field is ever printed, recorded or logged). The key goes in Authorization only."""
import argparse, http.client, io, json, os, re, statistics, sys, time
from contextlib import redirect_stdout

KEEP = {"slide.id", "slide.layout", "slide.index"}   # the only values that may be shown
NAME, ID = re.compile(r"^[A-Za-z_][A-Za-z0-9_]{0,31}$"), re.compile(r"^[A-Za-z0-9_-]{1,40}$")


def shape(v, path=""):
    """Key names and types only; the KEEP paths keep their value. A leading `data.` (the reply wrapper) is ignored."""
    if path.removeprefix("data.") in KEEP and (isinstance(v, int) or (isinstance(v, str) and ID.match(v))):
        return v
    if isinstance(v, dict):
        return f"dict:{len(v)}" if len(v) > 12 else {(k if NAME.match(k) else "<key>"): shape(x, f"{path}.{k}".lstrip(".")) for k, x in v.items()}
    if isinstance(v, list):
        return f"list:{len(v)}" + (f" of {shape(v[0], path)}" if v and isinstance(v[0], (dict, list)) else "")
    return type(v).__name__ + (f":{len(v)}" if isinstance(v, str) else "")


def dig(d, *path):
    for k in path:
        d = d.get(k) if isinstance(d, dict) else None
    return d


def post(port, key, body, timeout=3.0):
    """One POST to 127.0.0.1 only: http.client uses no proxy and follows no redirect, so the key cannot leave the PC.
    Returns (status, ms, parsed JSON or None). The key goes in Authorization only."""
    h = {"Content-Type": "application/json", **({"Authorization": "Bearer " + key} if key else {})}
    t, c = time.perf_counter(), http.client.HTTPConnection("127.0.0.1", port, timeout=timeout)
    try:
        c.request("POST", "/", json.dumps(body).encode(), h)
        r = c.getresponse()
        code, raw, ms = r.status, r.read(), round((time.perf_counter() - t) * 1000)
    except Exception as e:                                  # timeout, refused: the type name only
        return type(e).__name__, round((time.perf_counter() - t) * 1000), None
    try:
        return code, ms, json.loads(raw) if raw else None
    except ValueError:
        return code, ms, None


def run(a):
    key, rec, ms_out = os.environ.get(a.auth_env, ""), [], []
    key or sys.exit(f"set {a.auth_env} in the environment first (the key is never an argument)")

    def step(label, body, k=key, getter=False, want=None):
        code, ms, rep = post(a.port, k, body)
        row = {"step": label, "status": code, "ms": ms}
        if getter:
            row["reply"] = shape(rep) if rep is not None else None
            if body["action"] == "get_output":               # the verify latency is get_output's alone
                i = dig(rep, "data", "slide", "index")
                row["slide_index"] = i if type(i) is int else None   # an int or nothing, never a reply string
                ms_out.append(ms)
        if want is not None:
            row["match"] = row["slide_index"] == want
        rec.append(row)
        print(json.dumps(row))
        return rep if getter else code

    code = step("no_auth", {"action": "get_shows"}, k=None)
    if code != 401:                                          # FA-55 (a): refuse an API without a password
        sys.exit(f"stopped: the no-key request got {code}, not 401 (not reachable, or no API password set in FreeShow)")
    shows = step("get_shows", {"action": "get_shows"}, getter=True)
    cur = dig(step("get_output", {"action": "get_output"}, getter=True), "data", "slide")
    ids = {"showId": a.show_id, "layoutId": a.layout_id} if a.show_id or a.layout_id else {"showId": dig(cur, "id"), "layoutId": dig(cur, "layout")}
    if not all(isinstance(v, str) and ID.match(v) for v in ids.values()):
        sys.exit("no show on the output: put the test show's first slide on the output, or pass --show-id and --layout-id")

    def move(label, body, want=None):
        step(label, body)
        step(label + "+get_output", {"action": "get_output"}, getter=True, want=want)
        time.sleep(a.pause)                                  # time to check the booth monitor by eye (FS5)

    for i in (1, 2, 3):
        move(f"A_index_{i}", {"action": "index_select_slide", **ids, "index": i}, want=i - 1)
    move("B_nested_index_2", {"action": "index_select_slide", "data": {"index": 2}})
    move("index_0", {"action": "index_select_slide", **ids, "index": 0})
    move("group_chorus", {"action": "id_select_group", "id": "chorus"})
    move("group_verse_1", {"action": "id_select_group", "id": "verse 1"})
    for act in ("next_slide", "previous_slide", "restore_output"):
        move(act, {"action": act})
    sm = sorted(ms_out)
    rec.append({"summary": True, "get_output_calls": len(sm), "median_ms": statistics.median(sm),
                "p95_ms": sm[min(len(sm) - 1, int(len(sm) * 0.95))], "shows": shape(dig(shows, "data"))})
    print(json.dumps(rec[-1]))
    if a.record:
        os.makedirs(a.record, exist_ok=True)
        open(os.path.join(a.record, "probe.jsonl"), "w").writelines(json.dumps(r) + "\n" for r in rec)


def self_test():
    import http.server, tempfile, threading
    SECRET, WORD = "selftest-token-9x", "zorblax-sentinel"   # made up: the fake's key and its text fields
    st = {"i": 0, "seen": []}

    class Fake(http.server.BaseHTTPRequestHandler):
        def log_message(self, *x): pass
        def reply(self, code, obj=None):
            self.send_response(code)
            self.end_headers()
            obj is None or self.wfile.write(json.dumps(obj).encode())
        def do_POST(self):
            raw = self.rfile.read(int(self.headers.get("Content-Length", 0)))
            st["seen"].append((self.path + raw.decode(), self.headers.get("Authorization")))
            if self.headers.get("Authorization") != "Bearer " + SECRET:
                return self.reply(401, {"status": 401, "error": "Unauthorized"})
            b = json.loads(raw)
            if b["action"] == "get_shows":
                return self.reply(200, {"action": "get_shows", "data": [{"id": "s1", "name": WORD}]})
            if b["action"] == "get_output":
                return self.reply(200, {"action": "get_output", "data": {"slide": {"id": "s1", "layout": "l1", "index": st["i"], "text": WORD},
                                                                         "background": {"path": WORD}, WORD: 1}})
            if b["action"] == "index_select_slide" and b.get("showId") and b.get("index", 0) >= 1:
                st["i"] = b["index"] - 1
            self.reply(204)

    srv = http.server.HTTPServer(("127.0.0.1", 0), Fake)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    os.environ["VOXXA_FS_KEY"], os.environ["HTTP_PROXY"], d, buf = SECRET, "http://proxy.invalid:9", tempfile.mkdtemp(), io.StringIO()
    with redirect_stdout(buf):                               # a set proxy must not be used (the run would stop)
        run(argparse.Namespace(port=srv.server_address[1], auth_env="VOXXA_FS_KEY", show_id=None, layout_id=None, record=d, pause=0))
    srv.shutdown()
    rec = open(os.path.join(d, "probe.jsonl")).read()
    rows = list(map(json.loads, rec.splitlines()))
    assert WORD not in buf.getvalue() + rec and SECRET not in buf.getvalue() + rec, "a text field or the key leaked"
    assert rows[0]["step"] == "no_auth" and rows[0]["status"] == 401, "a 401 must be reported as such"
    assert [r["match"] for r in rows if r.get("step", "").startswith("A_index") and "match" in r] == [True] * 3, "shape A must move"
    assert next(r for r in rows if r.get("step") == "B_nested_index_2+get_output")["slide_index"] == 2, "shape B must not move"
    assert all(a == "Bearer " + SECRET for _, a in st["seen"][1:]) and not any(SECRET in p for p, _ in st["seen"]), "key only in Authorization"
    print("freeshow_probe self-test ok")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, default=5505), ap.add_argument("--auth-env", default="VOXXA_FS_KEY")
    ap.add_argument("--show-id"), ap.add_argument("--layout-id"), ap.add_argument("--record")
    ap.add_argument("--pause", type=float, default=3.0), ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    self_test() if a.self_test else run(a)
