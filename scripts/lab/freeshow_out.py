# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""V3e verify helper for the lab: move FreeShow's output to a slide and read it back. Needs freeshow_probe.py beside it.
  from freeshow_out import FreeShowOut; out = FreeShowOut("http://127.0.0.1:5505"); ok, how = out.goto(3)
`goto(index)`: voxxa's 0-based index, sent 1-based as `index_select_slide` shape A (top-level fields, showId and
layoutId from the first get_output or select_show; never one without the other), then get_output is polled every 50 ms
for up to timeout_s: (True, "verified") | (False, "mismatch" | "timeout" | "no_target" | "send_failed": the jump got no
204). Never retries the jump; logs only ids, indices and ms; reads no other reply field. Key from the environment only."""
import os, sys, time, urllib.parse
from freeshow_probe import ID, dig, post


class FreeShowOut:
    def __init__(self, base_url, key_env="VOXXA_FS_KEY", timeout_s=0.75, log=print):
        u = urllib.parse.urlparse(base_url)
        if u.hostname != "127.0.0.1":
            raise ValueError("127.0.0.1 only")
        self.port, self.timeout_s, self.log = u.port or 5505, timeout_s, log
        self.key = os.environ.get(key_env) or sys.exit(f"set {key_env} in the environment first")
        self.show = self.layout = None

    def _out(self):
        code, ms, rep = post(self.port, self.key, {"action": "get_output"}, self.timeout_s)
        s = dig(rep, "data", "slide") if code == 200 else None
        if not isinstance(s, dict):
            return None, ms
        ok = lambda v: v if isinstance(v, str) and ID.match(v) else None
        return (ok(s.get("id")), ok(s.get("layout")), s.get("index") if isinstance(s.get("index"), int) else None), ms

    def select_show(self, show_id, layout_id):
        if not (ID.match(show_id) and ID.match(layout_id)):
            raise ValueError("a show id and a layout id")
        self.show, self.layout = show_id, layout_id

    def goto(self, index):
        if self.show is None:                       # first call: aim at whatever show is on the output
            self.show, self.layout = (self._out()[0] or (None, None))[:2]
        if not (self.show and self.layout): return self._done(index, False, "no_target", 0)
        body = {"action": "index_select_slide", "showId": self.show, "layoutId": self.layout, "index": index + 1}
        t, got = time.perf_counter(), None
        if post(self.port, self.key, body, self.timeout_s)[0] != 204: return self._done(index, False, "send_failed", t)
        while time.perf_counter() - t < self.timeout_s:
            got = self._out()[0] or got
            if got == (self.show, self.layout, index):
                return self._done(index, True, "verified", t)
            time.sleep(0.05)
        return self._done(index, False, "mismatch" if got else "timeout", t)

    def _done(self, index, ok, how, t):
        ms = round((time.perf_counter() - t) * 1000) if t else 0
        self.log(f"goto index={index} how={how} ms={ms} show={self.show} layout={self.layout}")
        return ok, how


def self_test():
    import http.server, io, json, threading
    from contextlib import redirect_stdout
    KEY, WORD, st = "selftest-token-9x", "zorblax-sentinel", {"i": 0, "stuck": False, "slow": 0}

    class Fake(http.server.BaseHTTPRequestHandler):
        def log_message(self, *x): pass
        def do_POST(self):
            b = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            if self.headers.get("Authorization") != "Bearer " + KEY:
                return self.reply(401, {"error": "Unauthorized"})
            if b["action"] == "get_output":
                time.sleep(st["slow"])
                return self.reply(200, {"data": {"slide": {"id": "s1", "layout": "l1", "index": st["i"], "text": WORD}}})
            if b["action"] == "index_select_slide" and not st["stuck"] and b.get("showId") == "s1":
                st["i"] = b["index"] - 1
            self.reply(204)
        def reply(self, code, obj=None):
            self.send_response(code), self.end_headers()
            obj is None or self.wfile.write(json.dumps(obj).encode())

    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Fake)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    os.environ["VOXXA_FS_KEY"], buf = KEY, io.StringIO()
    out = FreeShowOut(f"http://127.0.0.1:{srv.server_address[1]}", timeout_s=0.3)
    with redirect_stdout(buf):
        res = [out.goto(2), out.goto(0)]
        st["stuck"] = True
        res.append(out.goto(4))
        st["stuck"], st["slow"] = False, 1.0
        res.append(out.goto(1))
        out.key = "wrong-key-for-the-test"               # the jump gets 401, not 204
        res.append(out.goto(3))
    srv.shutdown()
    assert res == [(True, "verified"), (True, "verified"), (False, "mismatch"), (False, "timeout"), (False, "send_failed")], res
    assert WORD not in buf.getvalue() and KEY not in buf.getvalue(), "a text field or the key leaked"
    try:
        FreeShowOut("http://localhost:5505") and sys.exit("a non-loopback host was accepted")
    except ValueError:
        print("freeshow_out self-test ok")


if __name__ == "__main__":
    self_test() if sys.argv[1:] == ["--self-test"] else sys.exit("usage: freeshow_out.py --self-test (import FreeShowOut from the lab helper)")
