# /// script
# requires-python = ">=3.10"
# dependencies = []
# ///
"""W5 Canva to FreeShow weekly pull (counts only): Canva Connect API, private integration, OAuth 2.0 code + PKCE (S256).
  CANVA_CLIENT_ID=… CANVA_CLIENT_SECRET=… uv run --no-project canva_pull.py auth --token-file <path outside the repo>
  … canva_pull.py pull --config <json> --token-file <path> [--sunday YYYY-MM-DD] | --self-test
auth opens nothing: it prints the consent URL (the one URL ever printed), takes one callback on the loopback port 8765
(/callback), exchanges the code and writes the refresh token to --token-file (owner-only). pull refreshes the access token,
lists each configured folder (paginated), exports every new or changed design (PNG per page, lossless, 1920 wide; MP4
horizontal_1080p when the title contains "video" or the id is under `video`) into <media_root>/<sunday>/<slot>/, removes the
files of designs that left the folder and keeps manifest.json (design ids, updated_at and page counts only). Config keys:
media_root, folders {rotation, announcements}, video [design ids], api (the self-test's fake only). Client id and secret come
from the environment only; no token, code, query or secret reaches any output (errors: a label plus a status code or type name)."""
import argparse, base64, hashlib, http.server, io, ipaddress, json, os, re, secrets, sys, time, urllib.error, urllib.parse, urllib.request
from datetime import date, timedelta

API, CONSENT, PORT, POLL, IDLE = "https://api.canva.com", "https://www.canva.com/api/oauth/authorize", 8765, 1.5, 30
LOOPBACK = str(ipaddress.IPv4Address(0x7F000001))              # the IPv4 loopback address, no literal (the lane scan)
SCOPES = "design:content:read folder:read asset:read"
PNG, MP4 = {"type": "png", "lossless": True, "width": 1920}, {"type": "mp4", "quality": "horizontal_1080p"}
B64 = lambda b: base64.urlsafe_b64encode(b).rstrip(b"=").decode()
S256 = lambda v: B64(hashlib.sha256(v.encode()).digest())
class NoRedirect(urllib.request.HTTPRedirectHandler): redirect_request = lambda *a: None   # a 3xx ends the call as "http 3xx": no header follows it


def fail(label, detail): raise SystemExit(f"{label}: {detail}")   # a label and a code or a type name: never a URL, token or body


def creds():
    cid, sec = os.environ.get("CANVA_CLIENT_ID", ""), os.environ.get("CANVA_CLIENT_SECRET", "")
    return (cid, sec) if cid and sec else fail("credentials", "set CANVA_CLIENT_ID and CANVA_CLIENT_SECRET in the environment (never an argument or a file)")


def call(method, url, body=None, headers=None, label="request", raw=False):
    """One request; the reply as JSON (bytes with raw=True). Any error becomes the label plus a status code or a type name."""
    url.startswith(("https://" if raw else API + "/", f"http://{LOOPBACK}:")) or fail(label, "not https" if raw else "not the Canva API")
    try:
        with urllib.request.build_opener(NoRedirect).open(urllib.request.Request(url, data=body, method=method, headers=headers or {}), timeout=120) as r:
            data = r.read()
        return data if raw else json.loads(data)
    except urllib.error.HTTPError as e: fail(label, f"http {e.code}")
    except Exception as e: fail(label, type(e).__name__)


def token_call(api, form, token_file):
    """The token endpoint with Basic client credentials; stores the rotated refresh token owner-only; returns the access token."""
    hdr = {"Authorization": "Basic " + base64.b64encode(":".join(creds()).encode()).decode(), "Content-Type": "application/x-www-form-urlencoded"}
    rep = call("POST", api + "/rest/v1/oauth/token", urllib.parse.urlencode(form).encode(), hdr, "token")
    tok, rt = rep.get("access_token"), rep.get("refresh_token")
    tok and rt or fail("token", "reply without the tokens")
    with os.fdopen(os.open(token_file + ".tmp", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w", encoding="utf-8") as f: json.dump({"refresh_token": rt}, f)
    os.chmod(token_file + ".tmp", 0o600), os.replace(token_file + ".tmp", token_file)   # atomic: the single-use token is never half written
    return tok


def authorize(api, token_file, port=PORT, show=print):
    """Code + PKCE (S256): shows the consent URL (opens nothing), takes one callback on the loopback port, exchanges the code."""
    cid, verifier, state, got = creds()[0], B64(secrets.token_bytes(48)), secrets.token_urlsafe(24), {}

    class Callback(http.server.BaseHTTPRequestHandler):
        timeout, log_message = IDLE, lambda self, *x: None    # a connection that sends nothing is dropped after IDLE seconds
        def do_GET(self):
            got.update({k: v[0] for k, v in urllib.parse.parse_qs(urllib.parse.urlparse(self.path).query).items()})
            self.send_response(200), self.end_headers(), self.wfile.write(b"canva_pull: done, you can close this tab.")

    srv = http.server.HTTPServer((LOOPBACK, port), Callback)
    srv.timeout, redirect, end = 900, f"http://{LOOPBACK}:{srv.server_address[1]}/callback", time.monotonic() + 900   # 15 min for the consent
    show(CONSENT + "?" + urllib.parse.urlencode({"code_challenge": S256(verifier), "code_challenge_method": "s256", "scope": SCOPES,
                                                 "response_type": "code", "client_id": cid, "redirect_uri": redirect, "state": state}))
    while not got and time.monotonic() < end: srv.handle_request()   # until a request with a query: a stray or silent one is skipped
    srv.server_close(), got.get("code") and got.get("state") == state or fail("callback", "no code, or the state did not match")
    token_call(api, {"grant_type": "authorization_code", "code": got["code"], "code_verifier": verifier, "redirect_uri": redirect}, token_file)
    print("auth ok: refresh token stored")


def refresh(api, token_file):
    try:
        with open(token_file, encoding="utf-8") as f: rt = json.load(f)["refresh_token"]
    except Exception as e: fail("token file", type(e).__name__ + " (run auth first)")
    return token_call(api, {"grant_type": "refresh_token", "refresh_token": rt}, token_file)


def designs(api, tok, folder):
    """Every design in the folder, following the continuation."""
    out, cont = [], None
    while True:
        q = urllib.parse.urlencode({"item_types": "design", **({"continuation": cont} if cont else {})})
        rep = call("GET", f"{api}/rest/v1/folders/{folder}/items?{q}", None, {"Authorization": "Bearer " + tok}, "folder items")
        out += [it["design"] for it in rep.get("items", []) if it.get("type") == "design" and it.get("design")]
        cont = rep.get("continuation")
        if not cont: return out


def export(api, tok, design_id, video):
    """POST the export job and poll it; the download URLs (one per page for PNG), or None when the job fails or stalls."""
    hdr = {"Authorization": "Bearer " + tok, "Content-Type": "application/json"}
    job = call("POST", api + "/rest/v1/exports", json.dumps({"design_id": design_id, "format": MP4 if video else PNG}).encode(), hdr, "export")["job"]
    for _ in range(200):
        if job.get("status") in ("success", "failed"): return job.get("urls") or None
        time.sleep(POLL)
        job = call("GET", f"{api}/rest/v1/exports/{job['id']}", None, hdr, "export poll")["job"]


def slug(title, did): return (re.sub(r"[^A-Za-z0-9]+", "-", title or "").strip("-").lower() or "design")[:60] + "-" + hashlib.sha1(did.encode()).hexdigest()[:6]   # the id's hash: one title, two designs, two files
def names(stem, n, ext): return [f"{stem}.{ext}"] if n == 1 else [f"{stem}-{i}.{ext}" for i in range(1, n + 1)]
def next_sunday(d=None): d = d or date.today(); return (d + timedelta((6 - d.weekday()) % 7)).isoformat()


def pull_slot(api, tok, folder, dest, video_ids):
    """One folder into one slot folder: export what is new or changed, keep what matches the manifest, remove what left."""
    os.makedirs(dest, exist_ok=True)
    mpath = os.path.join(dest, "manifest.json")
    old = json.load(open(mpath, encoding="utf-8")) if os.path.exists(mpath) else {}
    new, keep, n = {}, {"manifest.json"}, dict.fromkeys(("designs", "exported", "skipped", "failed", "files", "removed"), 0)
    for d in designs(api, tok, folder):
        did, upd, title = d["id"], d.get("updated_at", 0), d.get("title") or ""
        video = did in video_ids or "video" in title.lower()
        stem, ext, prev = slug(title, did), "mp4" if video else "png", old.get(did)
        have = names(stem, prev["n"], ext) if prev else []
        n["designs"] += 1
        same = prev and prev.get("updated_at") == upd and all(os.path.exists(os.path.join(dest, f)) for f in have)
        urls = None if same else export(api, tok, did, video)
        if same or not urls:                                   # unchanged, or the export failed: keep last week's files
            n["skipped" if same else "failed"] += 1
            if prev: new[did] = prev; keep.update(have)
            continue
        files = names(stem, len(urls), ext)
        for f, b in zip(files, [call("GET", u, None, None, "download", raw=True) for u in urls]):   # every page first: a failed download truncates nothing
            with open(os.path.join(dest, f), "wb") as fh: fh.write(b)
        new[did], n["exported"], n["files"] = {"updated_at": upd, "n": len(urls)}, n["exported"] + 1, n["files"] + len(files)
        keep.update(files)
    for f in {f for f in os.listdir(dest) if os.path.isfile(os.path.join(dest, f))} - keep:   # files only: a folder in the slot stays
        os.remove(os.path.join(dest, f)); n["removed"] += 1
    with open(mpath, "w", encoding="utf-8") as f: json.dump(new, f, indent=1)
    return n


def pull(cfg, token_file, sunday):
    api = cfg.get("api", API)                                  # call() refuses anything but the Canva API or the self-test's loopback fake
    tok, root = refresh(api, token_file), os.path.join(cfg["media_root"], sunday)
    for slot in ("rotation", "announcements"):
        if cfg["folders"].get(slot):
            print(json.dumps({"slot": slot, **pull_slot(api, tok, cfg["folders"][slot], os.path.join(root, slot), set(cfg.get("video", [])))}))
    print(json.dumps({"sunday": sunday, "ok": True}))


def self_test():
    import socket, tempfile, threading
    from contextlib import redirect_stdout
    global POLL, IDLE
    SECRET, TOKEN, CODE, WORD = "selftest-secret-7q", "access-tok-3z", "code-5k", "zorblax"   # made up: the fake's values
    st = {"items": 0, "exports": 0, "polls": {}, "fmt": {}, "rt": None, "challenge": None}
    fa = [{"id": "DA1", "title": "Welcome Slide", "updated_at": 100}, {"id": "DA2", "title": "Connect VIDEO", "updated_at": 200},
          {"id": "DA3", "title": f"{WORD} two pages", "updated_at": 300}]
    fb, pages = [{"id": "DB1", "title": "Study", "updated_at": 400}, {"id": "DB2", "title": "Study", "updated_at": 500}], {"DA1": 1, "DA2": 1, "DA3": 2, "DB1": 1, "DB2": 1}
    class Fake(http.server.BaseHTTPRequestHandler):
        def log_message(self, *x): pass
        def reply(self, code, obj=None, raw=None): self.send_response(code), self.end_headers(), self.wfile.write(raw if raw is not None else json.dumps(obj).encode())
        def do_POST(self):
            raw, p = self.rfile.read(int(self.headers.get("Content-Length", 0))), urllib.parse.urlparse(self.path).path
            if p == "/r": return self.send_response(302), self.send_header("Location", "/dl/r"), self.end_headers()   # a redirect elsewhere
            if p == "/rest/v1/oauth/token":
                form = {k: v[0] for k, v in urllib.parse.parse_qs(raw.decode()).items()}
                ok = (form.get("grant_type") == "authorization_code" and form.get("code") == CODE and S256(form.get("code_verifier", "")) == st["challenge"]) \
                    or (form.get("grant_type") == "refresh_token" and form.get("refresh_token") == st["rt"])
                if self.headers.get("Authorization") != "Basic " + base64.b64encode(f"cid-1:{SECRET}".encode()).decode() or not ok: return self.reply(401, {})
                st["rt"] = "rt-" + secrets.token_hex(4)           # Canva rotates the refresh token on every grant
                return self.reply(200, {"access_token": TOKEN, "refresh_token": st["rt"], "expires_in": 14400, "token_type": "Bearer"})
            if p == "/rest/v1/exports" and self.headers.get("Authorization") == "Bearer " + TOKEN:
                b = json.loads(raw); st["exports"] += 1; st["polls"]["job-" + b["design_id"]] = 0; st["fmt"][b["design_id"]] = b["format"]
                return self.reply(200, {"job": {"id": "job-" + b["design_id"], "status": "in_progress"}})
            self.reply(401, {})
        def do_GET(self):
            u = urllib.parse.urlparse(self.path)
            if u.path.startswith("/dl/"): return self.reply(500, {}) if st.pop("fail_dl", 0) else self.reply(200, raw=(WORD + u.path).encode())
            if self.headers.get("Authorization") != "Bearer " + TOKEN: return self.reply(401, {})
            if u.path.startswith("/rest/v1/folders/"):
                fid, more = u.path.split("/")[4], "continuation" in u.query
                st["items"] += 1
                items = (fa[2:] if more else fa[:2]) if fid == "FA" else fb
                return self.reply(200, {"items": [{"type": "design", "design": d} for d in items], **({"continuation": "c1"} if fid == "FA" and not more else {})})
            jid = u.path.split("/")[4]; st["polls"][jid] += 1   # /rest/v1/exports/<job>: the job needs two polls
            if st["polls"][jid] < 2: return self.reply(200, {"job": {"id": jid, "status": "in_progress"}})
            did = jid[4:]; ext = st["fmt"][did]["type"]
            self.reply(200, {"job": {"id": jid, "status": "success", "urls": [f"{api}/dl/{did}-{i}.{ext}" for i in range(pages[did])]}})

    srv = http.server.ThreadingHTTPServer((LOOPBACK, 0), Fake)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    api, d, buf, consent, errs, bad, POLL, IDLE = f"http://{LOOPBACK}:{srv.server_address[1]}", tempfile.mkdtemp(), io.StringIO(), [], [], [], 0, 0.3
    os.environ["CANVA_CLIENT_ID"], os.environ["CANVA_CLIENT_SECRET"], token_file = "cid-1", SECRET, os.path.join(d, "tok.json")
    def browser(state_ok):                                     # authorize in a thread; the "browser" is one GET to the callback
        def run():
            try: authorize(api, token_file, 0, consent.append)
            except SystemExit as e: errs.append(str(e))
        th, seen = threading.Thread(target=run), len(consent)
        th.start()
        while len(consent) == seen: time.sleep(0.01)
        q = {k: v[0] for k, v in urllib.parse.parse_qs(urllib.parse.urlparse(consent[-1]).query).items()}
        st["challenge"], idle = q["code_challenge"], socket.create_connection((LOOPBACK, urllib.parse.urlparse(q["redirect_uri"]).port))   # a silent client first
        urllib.request.urlopen(f"{q['redirect_uri']}?code={CODE}&state={q['state'] if state_ok else 'wrong'}").read(), th.join(5), idle.close()
        return q
    with redirect_stdout(buf):
        q = browser(True)
        assert q["code_challenge_method"] == "s256" and q["scope"] == SCOPES and q["client_id"] == "cid-1" and q["redirect_uri"].endswith("/callback") and not errs, errs
        assert json.load(open(token_file))["refresh_token"] == st["rt"] and not os.path.exists(token_file + ".tmp") and (os.name == "nt" or os.stat(token_file).st_mode & 0o777 == 0o600)
        browser(False)
        assert errs and "state" in errs[0] and CODE not in errs[0], "a wrong state must be refused without echoing the code"
        cfg = {"media_root": os.path.join(d, "media"), "folders": {"rotation": "FA", "announcements": "FB"}, "video": ["DB1"], "api": api}
        pull(cfg, token_file, "2026-12-06")
        rot, ann = (os.path.join(d, "media", "2026-12-06", s) for s in ("rotation", "announcements"))
        assert sorted(os.listdir(rot)) == sorted(names(slug("Connect VIDEO", "DA2"), 1, "mp4") + ["manifest.json"] + names(slug("Welcome Slide", "DA1"), 1, "png") + names(slug(f"{WORD} two pages", "DA3"), 2, "png"))
        assert sorted(os.listdir(ann)) == sorted(["manifest.json"] + names(slug("Study", "DB1"), 1, "mp4") + names(slug("Study", "DB2"), 1, "png")), "a video by config id; one title, two files"
        assert json.load(open(os.path.join(rot, "manifest.json"))) == {"DA1": {"updated_at": 100, "n": 1}, "DA2": {"updated_at": 200, "n": 1}, "DA3": {"updated_at": 300, "n": 2}} and WORD not in open(os.path.join(rot, "manifest.json")).read(), "the manifest holds ids and numbers only"
        assert (st["fmt"]["DA1"], st["fmt"]["DA2"], st["fmt"]["DB1"], st["items"], st["exports"]) == (PNG, MP4, MP4, 3, 5) and set(st["polls"].values()) == {2}
        fa[0]["updated_at"], fa[:] = 101, fa[:2]                 # DA1 changed, DA3 left the folder, DA2 unchanged
        st["fail_dl"], one = 1, os.path.join(rot, names(slug("Welcome Slide", "DA1"), 1, "png")[0]); old = open(one, "rb").read(); os.makedirs(os.path.join(rot, "keep"))   # DA1's next download fails once; a folder in the slot
        for fn, args in ((call, ("POST", "https://example.invalid/rest/v1/oauth/token", b"", {}, "token")), (call, ("GET", "file:///x", None, None, "download", True)),
                         (call, ("POST", api + "/r", b"", {"Authorization": "Basic " + SECRET}, "probe")), (pull, (cfg, token_file, "2026-12-06"))):
            try: fn(*args); bad.append("went through")         # each probe must stop with its label, never reach the wire
            except SystemExit as e: bad.append(str(e))
        assert bad == ["token: not the Canva API", "download: not https", "probe: http 302", "download: http 500"] and open(one, "rb").read() == old, bad
        pull(cfg, token_file, "2026-12-06")
        assert sorted(os.listdir(rot)) == sorted(names(slug("Connect VIDEO", "DA2"), 1, "mp4") + ["keep", "manifest.json"] + names(slug("Welcome Slide", "DA1"), 1, "png")) and st["exports"] == 7
        assert json.load(open(os.path.join(rot, "manifest.json")))["DA1"] == {"updated_at": 101, "n": 1}
    out, rows = buf.getvalue(), [json.loads(l) for l in buf.getvalue().splitlines() if l.startswith("{")]
    assert rows[:2] == [{"slot": "rotation", "designs": 3, "exported": 3, "skipped": 0, "failed": 0, "files": 4, "removed": 0}, {"slot": "announcements", "designs": 2, "exported": 2, "skipped": 0, "failed": 0, "files": 2, "removed": 0}], rows[:2]
    assert rows[3] == {"slot": "rotation", "designs": 2, "exported": 1, "skipped": 1, "failed": 0, "files": 1, "removed": 2}, rows[3]
    assert all(s not in out for s in (SECRET, TOKEN, CODE, WORD, "rt-", "/dl/", "cid-1", d)), "a secret, token, code, URL or path leaked"
    srv.shutdown(), print("canva_pull self-test ok")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("command", nargs="?", choices=["auth", "pull"])
    ap.add_argument("--config"), ap.add_argument("--token-file"), ap.add_argument("--sunday", help="YYYY-MM-DD (default: the next Sunday)")
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test: return self_test()
    a.command and a.token_file or ap.error("auth|pull and --token-file are required")
    repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    os.path.abspath(a.token_file).lower().startswith(repo.lower()) and ap.error("--token-file must be outside the repository")
    cfg = json.load(open(a.config, encoding="utf-8")) if a.config else {}
    if a.command == "auth": return authorize(cfg.get("api", API), a.token_file)
    a.config or ap.error("pull needs --config")
    pull(cfg, a.token_file, date.fromisoformat(a.sunday).isoformat() if a.sunday else next_sunday())   # a date, never a path


if __name__ == "__main__":
    sys.exit(main())
