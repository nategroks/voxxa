// Simple mode in a browser with a mocked backend (ADR-017 § 6, GUI testing way (a)).
// Serves the built dist/ with tests/gui/mock-tauri.js injected (never shipped), drives
// headless Edge or Chrome over the DevTools protocol, checks the default view, the
// status light, the Advanced move and the first-run flow including the 20-second test,
// and saves screenshots. Listen and the 20-second test run only here, against the mock.
//
//   npm run build && node tests/gui/e2e.mjs [screenshot dir]
// Browser: $BROWSER, else Edge or Chrome at their usual Windows, macOS or Linux paths.
// It stops the browser and the server it starts. Node 22+ (fetch, WebSocket). Mock data
// uses placeholder words only.
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { spawn } from "node:child_process";

const ROOT = path.resolve(import.meta.dirname, "../..");
const DIST = path.join(ROOT, "dist");
const OUT = path.resolve(process.argv[2] || path.join(os.tmpdir(), "voxxa-gui-e2e"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const results = [];
const check = (name, pass, detail = "") => {
  results.push({ name, pass: !!pass, detail });
  console.log(`${pass ? "PASS" : "FAIL"} ${name}${detail ? " :: " + detail : ""}`);
};

// --- the shipped bundle must not contain the shim ---
const bundle = fs.readdirSync(path.join(DIST, "assets")).map((f) => fs.readFileSync(path.join(DIST, "assets", f), "utf8")).join("\n");
check("shipped bundle has no mock", !bundle.includes("__mock") && !fs.readFileSync(path.join(DIST, "index.html"), "utf8").includes("mock-tauri"));

// --- static server with the shim injected ---
// Every page is served with the app's own CSP (ADR-020 § 4), read from tauri.conf.json, so an
// inline style or script the CSP would block in the app fails here too (counted below).
const CSP = JSON.parse(fs.readFileSync(path.join(ROOT, "src-tauri/tauri.conf.json"), "utf8")).app.security.csp;
check("tauri.conf.json has a CSP", typeof CSP === "string" && /default-src 'self'/.test(CSP), String(CSP));
const MIME = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".png": "image/png", ".svg": "image/svg+xml", ".ico": "image/x-icon" };
const server = http.createServer((req, res) => {
  const url = new URL(req.url, "http://x").pathname;
  if (url === "/__mock/mock-tauri.js") {
    res.writeHead(200, { "Content-Type": MIME[".js"] });
    return res.end(fs.readFileSync(path.join(ROOT, "tests/gui/mock-tauri.js")));
  }
  // The V10 Run-screen mock and the V19a overhaul mock (tests/gui/run-mock/, tests/gui/overhaul-mock/, never shipped),
  // under the same CSP; their pages load ../mock-tauri.js (and the overhaul page ../run-mock/run-mock.js).
  const mockDir = url.match(/^\/__mock\/(run-mock|overhaul-mock)\//);
  if (mockDir) {
    const dir = path.join(ROOT, "tests/gui", mockDir[1]);
    const file = path.join(dir, url.slice(mockDir[0].length));
    if (!file.startsWith(dir) || !fs.existsSync(file)) { res.writeHead(404); return res.end(); }
    res.writeHead(200, { "Content-Type": MIME[path.extname(file)] || "application/octet-stream", ...(file.endsWith(".html") ? { "Content-Security-Policy": CSP } : {}) });
    return res.end(fs.readFileSync(file));
  }
  const file = path.join(DIST, url === "/" ? "index.html" : url);
  if (!file.startsWith(DIST) || !fs.existsSync(file)) { res.writeHead(404); return res.end(); }
  let body = fs.readFileSync(file);
  const html = file.endsWith(".html");
  if (html) body = body.toString().replace("<head>", '<head><script src="/__mock/mock-tauri.js"></script>');
  res.writeHead(200, { "Content-Type": MIME[path.extname(file)] || "application/octet-stream", ...(html ? { "Content-Security-Policy": CSP } : {}) });
  res.end(body);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const APP = `http://127.0.0.1:${server.address().port}/`;

// --- browser ---
const candidates = [process.env.BROWSER,
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe", "C:/Program Files/Microsoft/Edge/Application/msedge.exe",
  "C:/Program Files/Google/Chrome/Application/chrome.exe", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser", "/usr/bin/microsoft-edge"].filter(Boolean);
const exe = candidates.find((p) => fs.existsSync(p));
if (!exe) { console.error("no Edge or Chrome found; set BROWSER"); server.close(); process.exit(2); }
const profile = fs.mkdtempSync(path.join(os.tmpdir(), "voxxa-e2e-profile-"));
const browser = spawn(exe, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--window-size=420,600",
  "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--disable-gpu", "about:blank"], { stdio: "ignore" });
console.log(`browser pid ${browser.pid}, server ${APP}`);

let ws;
async function shutdown(code) {
  try { ws && ws.close(); } catch {}
  try {
    const port = fs.readFileSync(path.join(profile, "DevToolsActivePort"), "utf8").split("\n")[0];
    const v = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
    const b = new WebSocket(v.webSocketDebuggerUrl);
    await new Promise((r) => (b.onopen = r));
    b.send(JSON.stringify({ id: 1, method: "Browser.close" }));
    await sleep(1000);
  } catch {}
  if (browser.exitCode === null) browser.kill();
  server.close();
  // Edge's helper processes can hold the profile for a few seconds after the browser exits.
  for (let i = 0; i < 20 && fs.existsSync(profile); i++) { try { fs.rmSync(profile, { recursive: true, force: true }); } catch { await sleep(1000); } }
  if (fs.existsSync(profile)) console.log(`could not delete the browser profile ${profile}`);
  process.exit(code);
}

try {
  let port;
  for (let i = 0; i < 50 && !port; i++) {
    try { port = fs.readFileSync(path.join(profile, "DevToolsActivePort"), "utf8").split("\n")[0]; } catch { await sleep(200); }
  }
  const page = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === "page");
  ws = new WebSocket(page.webSocketDebuggerUrl);
  let id = 0;
  const pending = new Map();
  // CSP violations on every page this run loads: the browser's own security log entries and the
  // mock's securitypolicyviolation listener (console.error "CSP violation: ...").
  const csp = [];
  const cspText = (t) => /Content Security Policy|CSP violation/i.test(t || "");
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.method === "Log.entryAdded" && cspText(msg.params.entry.text)) csp.push(msg.params.entry.text);
    if (msg.method === "Runtime.consoleAPICalled") { const t = (msg.params.args || []).map((a) => a.value).join(" "); if (cspText(t)) csp.push(t); }
    if (msg.id && pending.has(msg.id)) { pending.get(msg.id)(msg); pending.delete(msg.id); }
  };
  await new Promise((r) => (ws.onopen = r));
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (expr) => {
    const r = await send("Runtime.evaluate", { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true });
    if (r.result && r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description || "evaluate failed");
    return r.result.result.value;
  };
  const waitFor = async (expr, ms = 5000) => { const end = Date.now() + ms; while (Date.now() < end) { const v = await ev(expr); if (v) return v; await sleep(100); } return false; };
  fs.mkdirSync(OUT, { recursive: true });
  const shot = async (name) => {
    const r = await send("Page.captureScreenshot", { format: "png" });
    fs.writeFileSync(path.join(OUT, `${name}.png`), Buffer.from(r.result.data, "base64"));
  };
  const load = async () => { await send("Page.navigate", { url: APP }); await waitFor(`return !!document.getElementById("simple") && !!window.__mock`); await sleep(300); };
  const sentence = () => ev(`return document.querySelector("#s-light").className.split(" ")[1] + " | " + document.getElementById("s-sentence").textContent`);
  // The colour a volunteer sees, not only the class: grey and amber are fixed, green and red
  // are main.css's --ok and --danger as the browser resolves them; all four differ.
  const COLOURS = `(() => { const probe = (c) => { const e = document.createElement("i"); e.style.color = c; document.body.appendChild(e); const v = getComputedStyle(e).color; e.remove(); return v; };
    return { grey: "rgb(107, 114, 128)", amber: "rgb(245, 158, 11)", green: probe("var(--ok)"), red: probe("var(--danger)") }; })()`;
  const light = async (want, name, re) => {
    const ok = await waitFor(`const c = ${COLOURS}; return new Set(Object.values(c)).size === 4 && document.querySelector("#s-light").classList.contains(${JSON.stringify(want)})
      && getComputedStyle(document.getElementById("s-light")).backgroundColor === c[${JSON.stringify(want)}] && ${re}.test(document.getElementById("s-sentence").textContent)`, 3000);
    check(`light ${name}`, ok, `${await sentence()} | ${await ev(`return getComputedStyle(document.getElementById("s-light")).backgroundColor`)}`);
  };
  // The "What to do" link under the sentence (ADR-018 § 7): shown on the runbook rows only;
  // a click asks the backend to open that runbook (the mock records the name).
  const runbook = async (row, want) => {
    const shown = await waitFor(`return document.getElementById("s-runbook").checkVisibility() === ${!!want}`, 2000);
    if (!want) return check(`${row}: no "What to do" link`, shown);
    await click("#s-runbook");
    check(`${row}: "What to do" opens ${want}`, shown && (await waitFor(`return __mock.st.runbooks.at(-1) === ${JSON.stringify(want)}`, 2000)), await ev(`return JSON.stringify(__mock.st.runbooks)`));
  };
  // What a user can see: not hidden, transparent or invisible, and inside the window.
  const SEEN = `const seen = (e) => { if (!e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return false;
    const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && r.top >= 0 && r.left >= 0 && r.bottom <= innerHeight && r.right <= innerWidth; };
    const scroll = (e) => { for (let p = e.parentElement; p && p !== document.body; p = p.parentElement) { const o = getComputedStyle(p).overflowY;
      if ((o === "auto" || o === "scroll") && p.scrollHeight > p.clientHeight) { const a = p.getBoundingClientRect(), r = e.getBoundingClientRect(); p.scrollTop += Math.ceil(Math.max(0, r.bottom - a.bottom)) - Math.ceil(Math.max(0, a.top - r.top)); } } };`;
  // Whole pixels, rounded up (V14 review): scrollTop takes whole pixels, so a control on a fractional edge (784.375 with the
  // 14 px key hints) stayed 0.375 px below the window and read as out of reach.
  // Clicks only what a user could click: element.click() also works on hidden, transparent or
  // off-screen elements, so a hidden Skip, Help or Advanced control would otherwise pass
  // unnoticed. An element below the fold of a scrolling panel is scrolled to, as a user would.
  const PRESS = `${SEEN} const press = (e, what) => { if (!e) throw new Error("no element: " + what); if (!seen(e)) scroll(e); if (!seen(e)) throw new Error("not visible, a user could not click it (scrolling its panel included): " + what); e.click(); return true; };`;
  const click = (sel) => ev(`${PRESS} return press(document.querySelector(${JSON.stringify(sel)}), ${JSON.stringify(sel)});`);
  const clickButton = (container, re) => ev(`${PRESS} return press([...document.querySelectorAll(${JSON.stringify(container + " button")})].find((b) => ${re}.test(b.textContent)), ${JSON.stringify(container + " " + re)});`);
  // Songs opens the health check first (ADR-034 § 4): choose Songs, wait for the check, press Start Songs.
  const checkOpen = () => waitFor(`return document.getElementById("health").checkVisibility() && !document.getElementById("h-start").disabled`, 4000);
  const songs = async () => { await click('[data-mode="songs"]'); check("Songs opens the health check", await checkOpen()); await click("#h-start"); };
  // Off while singing was heard in the last 5 minutes asks first (V14): answer Turn off when the confirm shows.
  const off = async () => { await click('[data-mode="off"]'); if (await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 400)) await click("#off-go"); };
  // Simple mode shows nothing else: no visible control outside #simple (one clipped below the
  // fold by body{overflow:hidden} is still in the focus order), and nothing else on screen.
  const leaks = () => ev(`const simple = document.getElementById("simple"); const name = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + (e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\\s+/).join(".") : "");
    const toast = (e) => !!e.closest("#toast-container, #flags"); // the window's notices sit over every page (T-33)
    const controls = [...document.querySelectorAll("button, a, input, select, textarea, [tabindex]")].filter((e) => e.checkVisibility() && !simple.contains(e) && !toast(e)).map(name);
    const onScreen = [...document.body.querySelectorAll("*")].filter((e) => { if (simple.contains(e) || e.contains(simple) || toast(e) || !e.checkVisibility()) return false;
      const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && r.bottom > 0 && r.right > 0 && r.top < innerHeight && r.left < innerWidth; }).map(name);
    return [...new Set([...controls, ...onScreen])];`);
  const onlySimple = async (when) => { const l = await leaks(); check(`only Simple mode is shown (${when})`, l.length === 0, JSON.stringify(l)); };
  const visible = (sel) => ev(`const e = document.querySelector(${JSON.stringify(sel)}); return !!e && e.checkVisibility();`);
  const calls = (cmd) => ev(`return __mock.calls.filter((c) => c.cmd === ${JSON.stringify(cmd)}).length`);
  // A real Space key press on a focused element, as the operator's keyboard sends it.
  const space = async (sel) => {
    await ev(`document.querySelector(${JSON.stringify(sel)}).focus(); return true`);
    const key = { key: " ", code: "Space", windowsVirtualKeyCode: 32, nativeVirtualKeyCode: 32 };
    await send("Input.dispatchKeyEvent", { type: "keyDown", text: " ", ...key });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...key });
  };
  // A key pressed while nothing has focus (the page body), as when the guide opens or after a step clears its buttons.
  const keyOnBody = async (k) => {
    check(`focus on the page before "${k}"`, await ev(`if (document.activeElement) document.activeElement.blur(); return document.activeElement === document.body`));
    const key = k === " " ? { key: " ", code: "Space", windowsVirtualKeyCode: 32, nativeVirtualKeyCode: 32 } : { key: k, code: "Key" + k.toUpperCase(), windowsVirtualKeyCode: k.toUpperCase().charCodeAt(0), nativeVirtualKeyCode: k.toUpperCase().charCodeAt(0) };
    await send("Input.dispatchKeyEvent", { type: "keyDown", text: k, ...key });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...key });
  };
  await send("Page.enable");
  await send("Runtime.enable");
  await send("Log.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 420, height: 600, deviceScaleFactor: 1, mobile: false });

  // 1. Fresh profile: the first-run flow opens over Simple mode.
  await load();
  check("first run opens on a fresh profile", await visible("#firstrun"));
  check("first run step 1 is the microphone", (await ev(`return document.getElementById("fr-title").textContent`)) === "Which microphone?");
  check("Skip is visible on step 1", await visible("#fr-skip"));
  await shot("01-first-run-device");
  await click("#fr-skip");
  check("Skip closes it", !(await visible("#firstrun")));
  check("Skip is remembered", (await ev(`return localStorage.getItem("voxxa.firstLaunchDone")`)) === "1");
  const stageAfterSkip = await calls("toggle_stage_display");
  await keyOnBody("s");
  await new Promise((r) => setTimeout(r, 300));
  check("guide closed: s reaches main.js again", (await calls("toggle_stage_display")) === stageAfterSkip + 1);
  await keyOnBody("s"); // close the stage window again

  // 2. The default view: three controls, the light, the song line.
  const controls = await ev(`${SEEN} return [...document.querySelectorAll("#simple button, #simple a, #simple input, #simple select")]
    .filter(seen).map((e) => e.closest(".s-switch") ? "mode switch" : e.textContent.trim())
    .filter((v, i, a) => a.indexOf(v) === i)`);
  check("default view shows exactly three controls", JSON.stringify(controls) === JSON.stringify(["mode switch", "Call for help", "Advanced"]), JSON.stringify(controls));
  check("mode switch has Off, Songs, Songs + Scripture", (await ev(`return [...document.querySelectorAll(".s-switch button")].map((b) => b.textContent + (b.disabled ? " (disabled)" : "")).join(", ")`)) === "Off, Songs, Songs + Scripture (disabled)");
  check("old panels are hidden", !(await visible("#app")) && !(await visible("#diag-overlay")));
  await onlySimple("first view");
  check("Off is selected", (await ev(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked")`)) === "true");
  await light("grey", "row 2 (no songs)", /Load this week's songs/);
  check("song line before any song", (await ev(`return document.getElementById("s-song").textContent`)) === "No song on screen yet");
  await shot("02-simple-no-songs");
  await songs();
  check("Songs without songs: start refused, switch back on Off", await waitFor(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked") === "true" && __mock.calls.filter((c) => c.cmd === "start_listening").length === 1`, 4000));
  check("the refusal is shown", await waitFor(`return [...document.querySelectorAll(".toast")].some((t) => /No setlist/.test(t.textContent))`, 2000));
  await shot("03-simple-songs-refused");
  await click('[data-mode="scripture"]');
  check("Songs + Scripture does nothing", (await calls("start_listening")) === 1);

  // 3. Reload: the first run stays closed; re-open it from Advanced.
  await load();
  check("first run remembered after reload", !(await visible("#firstrun")));
  await onlySimple("after a reload");
  await click("#s-advanced");
  check("Advanced: one click shows the old window", (await visible("#app")) && !(await visible("#simple")));
  await click("#s-guide");
  check("Set-up guide re-opens the first run", await visible("#firstrun"));

  // The guide stops main.js's shortcut keys wherever focus is (ADR-017 § 1, Q8-10).
  const stageBefore = await calls("toggle_stage_display");
  const startsBeforeBody = await calls("start_listening");
  await keyOnBody(" ");
  await keyOnBody("s");
  await new Promise((r) => setTimeout(r, 300));
  check("guide open, focus on the page: Space starts nothing", (await calls("start_listening")) === startsBeforeBody && !(await ev(`return __mock.st.running`)));
  check("guide open, focus on the page: s opens no stage window", (await calls("toggle_stage_display")) === stageBefore);

  // 4. First-run flow: microphone.
  check("devices listed, Default first", (await waitFor(`return [...document.querySelectorAll("#fr-device option")].map((o) => o.textContent).join("|")`)) === "Default|Desk USB input|Laptop microphone");
  await ev(`document.getElementById("fr-device").value = "Desk USB input"; return true`);
  const startsBeforeSpace = await calls("start_listening");
  await space("#fr-next"); // Space presses Next; it must not reach main.js's Listen shortcut
  check("Space on Next: step 2", await waitFor(`return document.getElementById("fr-step").textContent === "Step 2 of 4"`));
  check("Skip is visible on step 2", await visible("#fr-skip"));
  check("Space on Next: no start_listening", (await calls("start_listening")) === startsBeforeSpace && !(await ev(`return __mock.st.running`)));
  check("device saved for Settings", (await waitFor(`return localStorage.getItem("voxxa.audioDevice")`)) === '"Desk USB input"');
  check("select_audio_device called with it", await ev(`return __mock.calls.some((c) => c.cmd === "select_audio_device" && c.args.device === "Desk USB input")`));

  // Presenter: nothing found first, then the mock app.
  check("presenter step: nothing found says keystrokes", await waitFor(`return /arrow keys/.test(document.getElementById("fr-msg").textContent)`, 3000));
  await shot("04-first-run-no-presenter");
  await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "127.0.0.1", port: 1025, name: "ProPresenter on this computer", source: "localhost" }]; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("presenter step: app found", await waitFor(`return !!document.querySelector("#fr-extra .discovered-row")`, 3000));
  await shot("05-first-run-presenter-found");
  await click("#fr-extra .discovered-row");
  check("connect_presenter called with the found app", await waitFor(`return __mock.calls.some((c) => c.cmd === "connect_presenter" && c.args.args.port === 1025)`));
  check("presenter form saved for Settings", JSON.parse(await ev(`return localStorage.getItem("voxxa.presenterForm")`) || "{}").kind === "pro_presenter7_rest");
  await click("#fr-next");

  // Model: download Tiny with progress.
  check("Skip is visible on step 3", await visible("#fr-skip"));
  check("model step offers the download", await waitFor(`return /Tiny \\(75MB\\)/.test(document.getElementById("fr-msg").textContent)`));
  await clickButton("#fr-extra", /^Download$/);
  check("progress bar shown", await waitFor(`return !!document.querySelector("#fr-extra progress")`));
  check("model ready after download", await waitFor(`return /ready: Tiny/.test(document.getElementById("fr-msg").textContent)`, 3000));
  check("download_model called for Tiny", await ev(`return __mock.calls.some((c) => c.cmd === "download_model" && c.args.modelName === "Tiny")`));
  await shot("06-first-run-model-ready");
  await click("#fr-next");

  // Test: songs first, then a silent test (fail), then a test with sound and words (pass).
  check("Skip is visible on step 4", await visible("#fr-skip"));
  check("test step asks for songs first", await waitFor(`return /Load this Sunday's songs/.test(document.getElementById("fr-msg").textContent)`));
  await shot("07-first-run-needs-songs");
  const setlist = { setlist: [
    { title: "Alpha Hymn", slides: [{ id: 0, text: "alpha bravo" }, { id: 1, text: "charlie delta" }] },
    { title: "Bravo Hymn", slides: [{ id: 2, text: "echo foxtrot" }, { id: 3, text: "golf hotel" }, { id: 4, text: "india juliet" }] },
    { title: "Charlie Hymn", slides: [{ id: 5, text: "kilo lima" }] },
  ] };
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`);
  await ev(`const input = document.getElementById("file-input"); const dt = new DataTransfer();
    dt.items.add(new File([${JSON.stringify(JSON.stringify(setlist))}], "placeholder.json", { type: "application/json" }));
    input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  check("songs loaded through the existing file input", await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000));
  check("keystroke users are told to click into their presentation app", /If Voxxa presses keys for you, click into your presentation app right after you start\.$/.test(await ev(`return document.getElementById("fr-msg").textContent`)));
  await ev(`__mock.st.presenter = { kind: "pro_presenter7_rest", display_name: "ProPresenter 7.9+ (REST API)", connected: true }; return true`);
  await clickButton("#fr-extra", /20-second/);
  check("test starts listening through the Listen button", await waitFor(`return __mock.st.running`, 2000));
  await shot("08-first-run-test-running");
  const stopsDuringTest = await calls("stop_listening");
  const stageDuringTest = await calls("toggle_stage_display");
  await keyOnBody(" ");
  await keyOnBody("s");
  await new Promise((r) => setTimeout(r, 300));
  check("20-second test, focus on the page: Space does not stop it", (await ev(`return __mock.st.running`)) && (await calls("stop_listening")) === stopsDuringTest);
  check("20-second test, focus on the page: s opens no stage window", (await calls("toggle_stage_display")) === stageDuringTest);
  check("silent test fails", await waitFor(`return document.getElementById("firstrun").dataset.verdict === "fail"`, 25000), await ev(`return document.getElementById("fr-msg").textContent`));
  check("test stopped listening", !(await ev(`return __mock.st.running`)) && (await calls("stop_listening")) === 1);
  await shot("09-first-run-test-silent-fail");
  // A start that is refused after a while (the device is busy): "didn't start", nothing listening.
  await ev(`__mock.st.startDelay = 1600; __mock.st.startError = "mock: the device is busy"; return true`);
  await clickButton("#fr-extra", /^Try again$/);
  check("slow refused start: didn't start", await waitFor(`return document.getElementById("firstrun").dataset.verdict === "fail" && /didn't start/.test(document.getElementById("fr-msg").textContent)`, 8000), await ev(`return document.getElementById("fr-msg").textContent`));
  await sleep(1000);
  check("slow refused start: nothing listening", !(await ev(`return __mock.st.running`)) && !(await ev(`return document.getElementById("listen-btn").classList.contains("active")`)));
  // A start slower than a second (some USB or Bluetooth inputs): the test waits for it, runs,
  // and stops it; nothing is left listening after the verdict.
  await ev(`__mock.st.startError = null; delete document.getElementById("firstrun").dataset.verdict; return true`);
  const stopsBeforeSlow = await calls("stop_listening");
  await clickButton("#fr-extra", /^Try again$/);
  check("slow start: the test waits for it", await waitFor(`return document.getElementById("firstrun").dataset.verdict === "fail"`, 30000) && !/didn't start/.test(await ev(`return document.getElementById("fr-msg").textContent`)), await ev(`return document.getElementById("fr-msg").textContent`));
  await sleep(2500);
  check("slow start: nothing listening after the verdict", !(await ev(`return __mock.st.running`)) && !(await ev(`return document.getElementById("listen-btn").classList.contains("active")`)) && (await calls("stop_listening")) === stopsBeforeSlow + 1);
  await ev(`__mock.st.startDelay = 300; return true`);
  await clickButton("#fr-extra", /^Try again$/);
  await waitFor(`return __mock.st.running`, 2000);
  // Sound, words, and the conductor's slide change reaching the presenter (slide-advanced).
  for (let i = 0; i < 6; i++) { await sleep(1500); await ev(`__mock.hear(0.2, "alpha bravo"); ${i === 3 ? "__mock.goto(0); " : ""}return true`); }
  check("test with sound and words passes", await waitFor(`return document.getElementById("firstrun").dataset.verdict === "pass"`, 25000), await ev(`return document.getElementById("fr-msg").textContent`));
  check("no heard text shown in the verdict", !(await ev(`return document.getElementById("firstrun").textContent.includes("alpha bravo")`)));
  await shot("10-first-run-test-pass");
  await click("#fr-next");
  check("Finish closes the first run", !(await visible("#firstrun")) && (await ev(`return localStorage.getItem("voxxa.firstLaunchDone")`)) === "1");
  check("Finish lets Tab back into Simple mode (V19b slice 2)", !(await ev(`return document.getElementById("simple").inert`)));
  await click("#s-simple");

  // 5. The status light, row by row, through the real events.
  await light("grey", "row 4 (ready, off)", /Choose Songs/);
  await shot("11-simple-off-ready");
  await songs();
  await light("amber", "row 10 (listening)", /Waiting for a song/);
  check("Songs selected while listening", (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  await shot("12-simple-amber-listening");
  // The status is aria-live: a poll that changes nothing must not rewrite its text.
  await ev(`window.__writes = 0; new MutationObserver((m) => (window.__writes += m.length)).observe(document.querySelector(".s-status"), { childList: true, characterData: true, subtree: true }); return true`);
  await sleep(2500);
  check("an unchanged status is not rewritten each second", (await ev(`return window.__writes`)) === 0, `${await ev(`return window.__writes`)} writes`);
  await ev(`__mock.goto(3); return true`);
  await light("green", "row 9 (following)", /Following Bravo Hymn, slide 2 of 3/);
  check("song and slide shown", (await ev(`return document.getElementById("s-song").textContent + " / " + document.getElementById("s-slide").textContent`)) === "Song 2 of 3 · Bravo Hymn / Slide 2 of 3");
  await onlySimple("following a song");
  check("the first line of the current and next slide only, this window only (FA-21)", await ev(`const t = document.getElementById("simple").textContent; return t.includes("golf hotel") && t.includes("india juliet") && !t.includes("echo foxtrot") && !t.includes("alpha bravo")`), await ev(`return document.getElementById("run-now-line").textContent + " | " + document.getElementById("run-next-line").textContent`));
  await shot("13-simple-green-following");
  await runbook("row 9 (green)", null);
  await ev(`__mock.machine("blank_hold", true); return true`);
  await light("amber", "row 7 (talking)", /talking/);
  await shot("14-simple-amber-talking");
  await runbook("row 7 (amber)", null);
  // V21 review, T-06 (FD-28): no voice heard this session (get_status.heard_voice false): the row says so, with the
  // mic runbook, in the blank hold and while a slide is held up (singing) alike.
  await ev(`__mock.st.heardVoice = false; return true`);
  await light("amber", "row 7 (T-06: nothing heard yet)", /^No audio source detected yet\.$/);
  await runbook("row 7 (T-06: nothing heard yet)", "no-audio-device");
  await ev(`__mock.machine("singing", false); return true`);
  await light("amber", "row 7 (T-06: nothing heard yet, a slide held up)", /^No audio source detected yet\.$/);
  await ev(`__mock.machine("blank_hold", true); return true`);
  await ev(`__mock.st.heardVoice = true; return true`);
  await light("amber", "row 7 (V21: talking again once a voice is heard)", /^Hearing talking, not a song\./);
  await ev(`__mock.machine("singing", true); return true`);
  await light("amber", "row 8 (blanked)", /screen is blank/);
  // The keystroke driver's refusal while Voxxa has the focus (src-tauri/src/dispatch.rs:24).
  await ev(`__mock.presenterError("focus your presentation app: Voxxa's own window has the keyboard"); return true`);
  await light("red", "row 5 (presenter error, with the reason)", /ProPresenter 7\.9\+ didn't take the last slide change: focus your presentation app: Voxxa's own window has the keyboard\.$/);
  await shot("15-simple-red-presenter-error");
  await runbook("row 5 (red)", "presentation-app-not-reachable");
  await ev(`__mock.goto(4); return true`);
  await light("green", "a delivered slide clears row 5", /slide 3 of 3/);
  await ev(`__mock.st.presenter.connected = false; return true`);
  await light("red", "row 6 (presenter not found)", /not found/);
  await runbook("row 6 (red)", "presentation-app-not-reachable");
  await ev(`__mock.st.presenter.connected = true; return true`);
  await ev(`__mock.micLost(); return true`);
  await light("red", "row 1 (mic lost)", /Can't hear the mic/);
  check("mic lost: switch back on Off", await waitFor(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked") === "true"`));
  await shot("16-simple-red-mic-lost");
  await runbook("row 1 (red)", "no-audio-device");
  await songs();
  await light("amber", "starting again clears row 1", /Waiting for a song/);
  await off();
  await light("grey", "Off stops listening", /Choose Songs/);
  check("Off called stop_listening", (await calls("stop_listening")) === 4 && !(await ev(`return __mock.st.running`)));
  // One toggle at a time (start_listening takes 300 ms in the mock): two clicks on Songs
  // in one tick start once; Off clicked 150 ms after Songs still ends stopped.
  const starts = await calls("start_listening");
  await ev(`const b = document.querySelector('[data-mode="songs"]'); b.click(); b.click(); return true`);
  check("two clicks on Songs: the health check opens, Songs shown", (await checkOpen()) && (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  await ev(`const b = document.getElementById("h-start"); b.click(); b.click(); return true`);
  check("Songs shows at once while starting", (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  await light("amber", "two clicks on Songs: listening", /Waiting for a song/);
  check("two clicks on Songs: one start_listening", (await calls("start_listening")) === starts + 1);
  await off();
  check("two clicks on Songs, then Off: stopped", await waitFor(`return !__mock.st.running && document.querySelector('[data-mode="off"]').getAttribute("aria-checked") === "true"`, 4000));
  await sleep(1500);
  check("two clicks on Songs, then Off: one start_listening, still stopped", (await calls("start_listening")) === starts + 1 && !(await ev(`return __mock.st.running`)));
  await click('[data-mode="songs"]');
  check("Off 150 ms after Songs: the check opens first", await checkOpen());
  await ev(`document.getElementById("h-start").click(); setTimeout(() => document.querySelector('[data-mode="off"]').click(), 150); return true`);
  check("Off 150 ms after Songs: stopped", await waitFor(`return __mock.calls.filter((c) => c.cmd === "stop_listening").length === 6 && !__mock.st.running`, 4000));
  await sleep(1500);
  check("Off 150 ms after Songs: still stopped, switch on Off", !(await ev(`return __mock.st.running`)) && (await calls("start_listening")) === starts + 2 && (await ev(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked")`)) === "true");
  await light("grey", "Off 150 ms after Songs: grey", /Choose Songs/);
  await runbook("row 4 (grey)", null);
  // Row 3, the voice model missing (grey, not red): its link is the model runbook (ADR-018 § 7).
  await ev(`__mock.models.forEach((m) => (m.loaded = false)); return true`);
  await light("grey", "row 3 (no model)", /Download the voice model/);
  await runbook("row 3 (grey)", "model-missing");
  await shot("17-simple-grey-model-missing");
  await ev(`__mock.models[0].loaded = true; return true`);
  await light("grey", "model back: row 4", /Choose Songs/);

  // 6. Call for help (ADR-018): every file is shown before anything is written; Save writes
  // the zip (without the words file when its box is unchecked), then opens the e-mail draft.
  const helpShown = () => ev(`return document.getElementById("help").checkVisibility()`);
  const helpFiles = () => ev(`return [...document.querySelectorAll("#help-files summary")].map((s) => s.textContent.split(" (")[0]).join("|")`);
  const helpMsg = () => ev(`return document.getElementById("help-msg").textContent`);
  const helpReady = (n) => waitFor(`return !document.getElementById("help-save").disabled && document.querySelectorAll("#help-files li").length === ${n}`);
  const ALL = "diagnostic-report.json|operator-settings.json|words-last-2-minutes.txt";
  const startsBeforeHelp = await calls("start_listening");
  await space("#s-help"); // Space presses Call for help; it must not reach the Listen shortcut
  check("Space on Call for help opens the review screen", await waitFor(`return document.getElementById("help").checkVisibility()`));
  check("Space on Call for help: no start_listening", (await calls("start_listening")) === startsBeforeHelp && !(await ev(`return __mock.st.running`)));
  check("Save waits for the files", await ev(`return document.getElementById("help-save").disabled`));
  // Tab cannot reach Simple mode's switch behind the review, so Enter on it cannot start listening.
  check("review open: Simple mode behind it is inert", await ev(`return document.getElementById("simple").inert`));
  const tab = { key: "Tab", code: "Tab", windowsVirtualKeyCode: 9, nativeVirtualKeyCode: 9 };
  // One Tab press; a stop's name (its id, data attribute, summary text or label) and whether the 2 px accent ring shows on it (T-11);
  // a walk of n presses, "body" being the browser's own stop between the page's last element and its first (V19b slice 2).
  const tabKey = async () => { await send("Input.dispatchKeyEvent", { type: "keyDown", ...tab }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...tab }); };
  const STOP = `const stopName = (e) => !e || e === document.body ? "body" : e.id || e.dataset.mode || e.dataset.tab || (e.tagName === "SUMMARY" ? "summary " + e.textContent.split(" (")[0].trim() : e.textContent.trim());
    const ringOk = (e) => { const cs = getComputedStyle(e); return cs.outlineWidth === "2px" && cs.outlineStyle === "solid" && cs.outlineColor === "rgb(9, 194, 199)" && cs.outlineOffset === "2px"; };`;
  const walk = async (n) => { const stops = []; for (let i = 0; i < n; i++) { await tabKey(); stops.push(await ev(`${STOP} const e = document.activeElement; return stopName(e) + (e === document.body || ringOk(e) ? "" : " (no ring)")`)); } return stops; };
  const walkIs = async (screen, want, n = want.length) => { const got = (await walk(n)).filter((s) => s !== "body"); check(`Tab order, ${screen} (T-11)`, JSON.stringify(got.slice(0, want.length)) === JSON.stringify(want), got.join(" > ")); };
  // A walk from the top of the page: a blur alone leaves Chrome's Tab starting point at the last focused element (hidden or not),
  // so a click on the page's top-left corner (padding, no control there on any screen) puts it at the document's start.
  const reset = async () => {
    await ev(`if (document.activeElement) document.activeElement.blur(); return true`);
    for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x: 2, y: 2, button: "left", clickCount: 1 });
  };
  let tabbedIn = 0;
  for (let i = 1; i <= 8 && !tabbedIn; i++) {
    await send("Input.dispatchKeyEvent", { type: "keyDown", ...tab });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...tab });
    if (await ev(`return document.getElementById("simple").contains(document.activeElement)`)) tabbedIn = i;
  }
  check("review open: Tab never reaches Simple mode", !tabbedIn, tabbedIn ? `after ${tabbedIn} Tab presses` : "");
  check("the review screen lists every file", (await helpReady(3)) && (await helpFiles()) === ALL, await helpFiles());
  check("each file shows its size", await ev(`return [...document.querySelectorAll("#help-files summary")].every((s) => / [(][0-9]+[.][0-9] KB[)]$/.test(s.textContent))`));
  check("the words file's content is shown", await ev(`const d = document.querySelectorAll("#help-files details")[2]; return d.open && d.querySelector("pre").checkVisibility() && /alpha bravo charlie delta/.test(d.querySelector("pre").textContent)`));
  check("the other files' content is one click away", await ev(`const d = document.querySelectorAll("#help-files details"); return !d[0].open && !d[1].open && d[0].querySelector("pre").textContent.includes("voxxa_version")`));
  check("the words box: on by default, the agreed label", await ev(`const b = document.getElementById("help-words"); return b.checked && b.closest("label").textContent.trim() === "Include the last 2 minutes of words the app heard"`));
  check("the review says nothing is sent", /Nothing is sent/.test(await helpMsg()), await helpMsg());
  check("the operator's localStorage goes to the preview", await ev(`const s = __mock.st.help.storage; return !!s && s["voxxa.firstLaunchDone"] === "1" && s["voxxa.audioDevice"] === '"Desk USB input"'`));
  check("nothing written before Save", (await calls("write_help_bundle")) === 0 && (await calls("open_help_email")) === 0);
  await shot("18-help-review");
  // The dialog stops main.js's shortcut keys wherever focus is, like the guide (Q8-10).
  const stageBeforeHelpKeys = await calls("toggle_stage_display");
  await keyOnBody(" ");
  await keyOnBody("s");
  await sleep(300);
  check("review open, focus on the page: Space starts nothing", (await calls("start_listening")) === startsBeforeHelp && !(await ev(`return __mock.st.running`)));
  check("review open, focus on the page: s opens no stage window", (await calls("toggle_stage_display")) === stageBeforeHelpKeys);
  await click("#help-cancel");
  check("Cancel closes the review and writes nothing", !(await helpShown()) && !(await ev(`return document.getElementById("simple").inert`)) && (await calls("write_help_bundle")) === 0 && (await calls("open_help_email")) === 0);
  await onlySimple("after Cancel");
  await click("#s-help");
  await helpReady(3);
  await ev(`document.activeElement.blur(); return true`);
  const esc = { key: "Escape", code: "Escape", windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27 };
  await send("Input.dispatchKeyEvent", { type: "keyDown", ...esc });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...esc });
  check("Escape closes the review and writes nothing", (await waitFor(`return !document.getElementById("help").checkVisibility()`, 2000)) && (await calls("write_help_bundle")) === 0);

  // Unchecked: the words file is left out of the zip; a slow save cannot be pressed twice.
  await click("#s-help");
  await helpReady(3);
  await click("#help-words");
  check("unchecked: the words file is marked as left out", await ev(`return !document.getElementById("help-words").checked && document.getElementById("help-words").closest("li").classList.contains("off")`));
  await shot("19-help-words-unchecked");
  await ev(`__mock.st.help.writeDelay = 1200; return true`);
  await click("#help-save");
  await sleep(200);
  check("saving: Save is disabled", await ev(`return document.getElementById("help-save").disabled`));
  await ev(`document.getElementById("help-save").click(); return true`); // a second press while it saves
  check("unchecked: the zip has no words file", (await waitFor(`return __mock.st.help.written.length === 1`, 4000)) && (await ev(`return __mock.st.help.written[0].join("|")`)) === "diagnostic-report.json|operator-settings.json", await ev(`return JSON.stringify(__mock.st.help.written)`));
  check("Save is sent once and asks for no words", (await calls("write_help_bundle")) === 1 && (await ev(`return __mock.calls.find((c) => c.cmd === "write_help_bundle").args.includeWords`)) === false);
  check("after saving: the e-mail draft and folder are opened once", (await waitFor(`return __mock.st.help.opened === 1`)) && (await ev(`const c = __mock.calls.map((c) => c.cmd); return c.lastIndexOf("open_help_email") > c.lastIndexOf("write_help_bundle")`)));
  check("after saving: the path and what to do next are shown (FA-83 S3, word for word)", /^Saved .+\.zip\. Your e-mail program opens now\. Type your tech lead's address, drag the file in, and send it\.$/.test(await helpMsg()), await helpMsg());
  check("after saving: only Close is left", !(await visible("#help-save")) && (await ev(`return document.getElementById("help-cancel").textContent`)) === "Close" && (await helpFiles()) === "");
  await shot("20-help-saved");
  await click("#help-cancel");
  await ev(`__mock.st.help.writeDelay = 200; return true`);

  // Checked (the default): the zip has the words file.
  await click("#s-help");
  await helpReady(3);
  await click("#help-save");
  check("checked: the zip has all three files", (await waitFor(`return __mock.st.help.written.length === 2`, 3000)) && (await ev(`return __mock.st.help.written[1].join("|")`)) === ALL);
  check("checked: Save asks for the words", (await ev(`return __mock.calls.filter((c) => c.cmd === "write_help_bundle")[1].args.includeWords`)) === true);
  await waitFor(`return __mock.st.help.opened === 2`);
  await click("#help-cancel");

  // A refused save: the reason is shown, Save works again, and no e-mail is opened.
  await ev(`__mock.st.help.writeError = "No Desktop folder"; return true`);
  await click("#s-help");
  await helpReady(3);
  await click("#help-save");
  check("refused save: the reason is shown", await waitFor(`return /couldn't save the file: No Desktop folder/.test(document.getElementById("help-msg").textContent)`, 3000), await helpMsg());
  check("refused save: Save works again, no e-mail", !(await ev(`return document.getElementById("help-save").disabled`)) && (await ev(`return __mock.st.help.opened`)) === 2);
  await ev(`__mock.st.help.writeError = null; return true`);
  await click("#help-cancel");

  // The e-mail step fails: the backend opens the folder first, so the message says the folder is
  // open unless the error starts with "folder: " (ADR-018 § 5).
  for (const [err, want] of [["no mail program", /^Saved .+\.zip\. Its folder is open, but Voxxa couldn't open your e-mail program\. Send that file to your tech lead yourself\.$/],
    ["folder: no Explorer", /^Saved .+\.zip\. Voxxa couldn't open its folder\. Send that file to your tech lead yourself\.$/]]) {
    await ev(`__mock.st.help.openError = ${JSON.stringify(err)}; return true`);
    await click("#s-help");
    await helpReady(3);
    await click("#help-save");
    check(`e-mail step fails (${err}): the message says what is open (FA-83 S4, word for word)`, await waitFor(`return ${want}.test(document.getElementById("help-msg").textContent)`, 3000), await helpMsg());
    check(`e-mail step fails (${err}): the error's text stays off the card (T-09)`, !(await helpMsg()).includes(err));
    await click("#help-cancel");
  }
  await ev(`__mock.st.help.openError = null; return true`);

  // No session log: no words file, no checkbox, and the review says so.
  await ev(`__mock.st.help.words = null; return true`);
  await click("#s-help");
  await helpReady(2);
  check("no session log: two files and no words box", (await helpFiles()) === "diagnostic-report.json|operator-settings.json" && !(await ev(`return !!document.getElementById("help-words")`)));
  check("no session log: the review says so", /no record of words it heard/.test(await helpMsg()), await helpMsg());
  await shot("21-help-no-words");
  await click("#help-cancel");
  check("Call for help never writes without Save", (await calls("write_help_bundle")) === 5 && (await ev(`return __mock.st.help.written.length`)) === 4);
  await onlySimple("after Call for help");

  // 7. Advanced: every old panel, unchanged, one click away.
  await click("#s-advanced");
  check("Slides panel shown", await visible("#section-home"));
  for (const [sel, what] of [["#slide-view", "slide previews"], ["#listen-btn", "Listen"], ["#stage-btn", "stage display"], ["#blank-btn", "Blank"], ["#export-setlist-btn", "setlist export"]]) {
    check(`Advanced → Slides: ${what}`, await visible(sel));
  }
  await ev(`__mock.emit("song-detection", { rows: [{ song_title: "Alpha Hymn", probability: 0.7 }] }); return true`);
  check("Advanced → Slides: confidence bars", await waitFor(`return document.getElementById("detect-section").checkVisibility()`));
  await shot("22-advanced-slides");
  await click('.tab[data-tab="models"]');
  check("Advanced → Models: model list", await waitFor(`return document.querySelectorAll("#model-list .model-item").length === 3`));
  await shot("23-advanced-models");
  await click('.tab[data-tab="settings"]');
  for (const [sel, what] of [["#select-presenter", "presenter connection"], ["#discover-btn", "auto-detect"], ["#select-device", "audio device"], ["#select-language", "language"], ["#smart-silence", "smart blanking"], ["#privacy-card", "privacy counter"], ["#http-api-toggle", "HTTP API"], ["#diag-btn", "diagnostics"]]) {
    check(`Advanced → Settings: ${what}`, await visible(sel));
  }
  check("Settings shows the device chosen in the first run", await waitFor(`return document.getElementById("select-device").value === "Desk USB input"`));
  await shot("24-advanced-settings");
  await click("#diag-btn");
  check("diagnostic modal opens outside #app", await waitFor(`return document.getElementById("diag-overlay").checkVisibility()`));
  await click("#diag-close");
  await click('.tab[data-tab="home"]');
  // The setlist loader with its import paths, once no setlist is loaded. The reload also
  // reconnects the presenter chosen in the first run (the mock starts on the keystroke driver).
  await load();
  check("reload reconnects the saved presenter", await waitFor(`return __mock.calls.some((c) => c.cmd === "connect_presenter" && c.args.args.kind === "pro_presenter7_rest" && c.args.args.port === 1025) && __mock.st.presenter.kind === "pro_presenter7_rest"`));
  await click("#s-advanced");
  for (const [sel, what] of [["#setlist-loader", "imports"], ["#hymnary-section", "Hymnary"], ["#pco-section", "Planning Center"], ["#recent-section", "recent setlists"]]) {
    check(`Advanced → Slides: ${what}`, await visible(sel));
  }
  await shot("25-advanced-loader");
  await click("#s-simple");
  check("Simple mode link goes back", (await visible("#simple")) && !(await visible("#app")));
  await onlySimple("back from Advanced");

  // 8. A webview reload mid-song: the backend keeps its setlist and keeps following, the
  // page has lost its song list. Row 9 has no position then: "Following the song."
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.st.running = true; __mock.st.machine = "listening"; return true`);
  await light("amber", "after a reload mid-song: listening", /Waiting for a song/);
  await ev(`__mock.goto(3); return true`);
  await light("green", "row 9 after a reload: no position", /^Following the song\.$/);
  check("after a reload: the song's title, no slide count", (await ev(`return document.getElementById("s-song").textContent + " / " + document.getElementById("s-slide").textContent`)) === "Bravo Hymn / ");
  await shot("26-simple-reload-mid-song");

  // 9. WorshipTools Presenter (ADR-019): found by its process, used at once in step 2, the two
  // amber asks word for word, no blank, and its key profile reconnected after a restart.
  // The mock presses no key; titles are placeholders.
  const WT = { kind: "keystroke", keystroke_profile: "worship_tools_presenter", host: "", port: 0, name: "WorshipTools Presenter", source: "process" };
  const WT_SAYS = "Found WorshipTools Presenter. It has no remote control, so Voxxa presses its keys for you. Keep WorshipTools Presenter in front during the service.";
  const wtConnects = () => ev(`return __mock.calls.filter((c) => c.cmd === "connect_presenter" && c.args.args.kind === "keystroke" && c.args.args.keystroke_profile === "worship_tools_presenter" && !("host" in c.args.args)).length`);
  // T-03: Connect is refused while voxxa follows, so section 8's session ends before the guide connects.
  await ev(`__mock.st.running = false; __mock.st.found = [${JSON.stringify(WT)}]; return true`);
  await click("#s-advanced");
  await click("#s-guide");
  await click("#fr-next");
  check("WorshipTools: step 2 names it in plain words", await waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(WT_SAYS)}`, 3000), await ev(`return document.getElementById("fr-msg").textContent`));
  check("WorshipTools: used at once with its key profile, no host", (await wtConnects()) === 1 && (await ev(`return __mock.st.presenter.capabilities.can_blank`)) === false);
  check("WorshipTools: saved for the next start", JSON.stringify(JSON.parse(await ev(`return localStorage.getItem("voxxa.presenterForm")`))) === JSON.stringify({ kind: "keystroke", keystroke_profile: "worship_tools_presenter" }));
  await shot("27-first-run-worshiptools-found");
  // Found next to a network app: a pick, its button without host:port, and the same sentence.
  await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "127.0.0.1", port: 1025, name: "ProPresenter on this computer", source: "localhost" }, ${JSON.stringify(WT)}]; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("WorshipTools next to another app: a pick", (await waitFor(`return [...document.querySelectorAll("#fr-extra .discovered-row")].map((b) => b.textContent).join("|")`, 3000)) === "ProPresenter on this computer · 127.0.0.1:1025|WorshipTools Presenter");
  await clickButton("#fr-extra", /^WorshipTools Presenter$/);
  check("WorshipTools picked: the same sentence", await waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(WT_SAYS)}`, 2000) && (await wtConnects()) === 2);
  await click("#fr-skip");
  await click("#s-simple");
  // The page has no song list since the reload in section 8, so row 9 has no position.
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.st.running = true; __mock.goto(0); return true`);
  await light("green", "WorshipTools: following", /^Following the song\.$/);
  await ev(`__mock.presenterError("Bring WorshipTools Presenter to the front."); return true`);
  await light("amber", "WorshipTools: the guard's sentence, word for word", /^Bring WorshipTools Presenter to the front\.$/);
  await runbook("WorshipTools guard (amber)", null);
  // No red toast anywhere: the class main.js gives an error toast is "toast-error".
  const noRedToast = async (after) => check(`WorshipTools: no red toast after ${after}`, await ev(`return document.querySelectorAll(".toast.toast-error").length === 0`),
    await ev(`return [...document.querySelectorAll(".toast")].map((t) => t.className + ": " + t.textContent).join(" | ")`));
  await noRedToast("the guard's sentence");
  await shot("28-simple-amber-bring-to-front");
  await ev(`__mock.goto(1); return true`);
  await light("green", "a delivered slide clears the guard's sentence", /^Following the song\.$/);
  // A song change, as commands::dispatch now sends it: the new song's first slide recorded and
  // told (slide-advanced), then the ask. The light shows the ask; the song line moves on.
  await ev(`__mock.goto(2); __mock.presenterError('Put "Bravo Hymn" live in Presenter.'); return true`);
  await light("amber", "WorshipTools: the song-change ask, word for word", /^Put "Bravo Hymn" live in Presenter\.$/);
  check("WorshipTools: the song line follows the new song with the ask", await waitFor(`return document.getElementById("s-song").textContent === "Bravo Hymn"`, 2000), await ev(`return document.getElementById("s-song").textContent`));
  await noRedToast("the song-change ask");
  await runbook("WorshipTools song change (amber)", null);
  check("WorshipTools: the asks' toasts are not error toasts", await ev(`const t = [...document.querySelectorAll(".toast")].filter((e) => /^(Bring WorshipTools|Put ")/.test(e.textContent));
    return t.length === 2 && t.every((e) => e.classList.contains("toast-info") && !e.classList.contains("toast-error"))`));
  await shot("29-simple-amber-put-song-live");
  await ev(`__mock.goto(3); return true`);
  await light("green", "the next slide inside the song clears the ask", /^Following the song\.$/);
  // A prayer: the backend skips the blank (no presenter-error); the light says the screen stays.
  await ev(`__mock.machine("blank_hold", true); return true`);
  await light("amber", "WorshipTools: can't clear the screen", /^Hearing talking, not a song\. Voxxa can't clear WorshipTools Presenter's screen, so the slide stays up\.$/);
  await shot("30-simple-amber-cannot-blank");
  // Advanced, the operator's song chip and Next with WorshipTools: the backend's ask and the guard's
  // sentence come back as the command's error. Shown bare as info, never "Failed to jump: …".
  await click("#s-advanced");
  await ev(`const input = document.getElementById("file-input"); const dt = new DataTransfer();
    dt.items.add(new File([${JSON.stringify(JSON.stringify(setlist))}], "placeholder.json", { type: "application/json" }));
    input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  check("Advanced: the song strip shows the three songs", await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 3`, 3000));
  await ev(`__mock.st.askOnSongChange = true; return true`);
  await click('#song-strip .song-chip[data-song-idx="2"]');
  const toastIs = (text) => ev(`const t = [...document.querySelectorAll(".toast")].filter((e) => e.textContent === ${JSON.stringify(text)}); return t.length > 0 && t.every((e) => e.classList.contains("toast-info"))`);
  check("song chip: the ask is an info toast, word for word", await waitFor(`return [...document.querySelectorAll(".toast")].some((e) => e.textContent === 'Put "Charlie Hymn" live in Presenter.')`, 2000) && (await toastIs('Put "Charlie Hymn" live in Presenter.')));
  check("song chip: the strip follows the new song with the ask", await waitFor(`const a = document.querySelector("#song-strip .song-chip.active"); return !!a && a.dataset.songIdx === "2"`, 2000));
  await ev(`__mock.st.stepError = "Bring WorshipTools Presenter to the front."; return true`);
  await click("#next-btn");
  check("Next: the guard's sentence is an info toast, word for word", await waitFor(`return [...document.querySelectorAll(".toast")].some((e) => e.textContent === "Bring WorshipTools Presenter to the front.")`, 2000) && (await toastIs("Bring WorshipTools Presenter to the front.")));
  check("song chip and Next: no \"failed\" toast", await ev(`return ![...document.querySelectorAll(".toast")].some((e) => /Failed to jump|slide failed/.test(e.textContent))`));
  await noRedToast("the song chip and Next");
  await shot("31-advanced-worshiptools-asks-as-info");
  await ev(`__mock.st.stepError = null; __mock.st.askOnSongChange = false; return true`);
  await click("#s-simple");
  // A restart: the saved WorshipTools profile is reconnected (the backend starts on universal keys).
  await load();
  check("restart: the WorshipTools profile is reconnected", (await waitFor(`return __mock.calls.some((c) => c.cmd === "connect_presenter" && c.args.args.keystroke_profile === "worship_tools_presenter")`)) && (await ev(`return __mock.st.presenter.capabilities.can_blank`)) === false);
  // The universal keystroke form is not: the backend already starts on it.
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "keystroke", keystroke_profile: "universal" })); return true`);
  await load();
  await sleep(500);
  check("restart: a universal keystroke form is not reconnected", (await calls("connect_presenter")) === 0);
  // Advanced → Auto-detect: the WorshipTools row sets the keystroke driver and its own key
  // profile (main.js useDiscovered), so Connect never sends universal keys with no guard.
  // The selects start elsewhere, so only the row's click can set them.
  await ev(`__mock.st.found = [${JSON.stringify(WT)}]; return true`);
  await click("#s-advanced");
  await click('.tab[data-tab="settings"]');
  await ev(`const p = document.getElementById("select-presenter"); p.value = "pro_presenter7_rest"; p.dispatchEvent(new Event("change"));
    document.getElementById("select-keystroke-profile").value = "universal"; return true`);
  await click("#discover-btn");
  check("Advanced → Auto-detect: the WorshipTools row, no host:port for a process", (await waitFor(`return [...document.querySelectorAll("#discovered-list .discovered-row")].map((b) => b.querySelector(".discovered-meta").textContent).join("|")`, 3000)) === "process");
  await clickButton("#discovered-list", /^WorshipTools Presenter/);
  const advSelects = () => ev(`return document.getElementById("select-presenter").value + "/" + document.getElementById("select-keystroke-profile").value`);
  check("Advanced → Auto-detect row: keystroke with the WorshipTools key profile", (await advSelects()) === "keystroke/worship_tools_presenter", await advSelects());
  await click("#connect-presenter-btn");
  check("Advanced → Connect sends the WorshipTools key profile", await waitFor(`return __mock.calls.some((c) => c.cmd === "connect_presenter" && c.args.args.kind === "keystroke" && c.args.args.keystroke_profile === "worship_tools_presenter")`, 2000),
    await ev(`return JSON.stringify(__mock.calls.filter((c) => c.cmd === "connect_presenter").map((c) => c.args.args))`));
  await shot("32-advanced-autodetect-worshiptools");
  // T-03: while voxxa follows, Connect is refused before anything connects, and Settings shows the refusal as it is.
  await ev(`__mock.st.running = true; __mock.st.following = 0; return true`);
  await click("#connect-presenter-btn");
  const refusal = await waitFor(`const t = document.getElementById("presenter-status").textContent; return t !== "Connecting..." && t`, 2000);
  check("T-03: Connect while following shows the refusal word for word", refusal === "Stop following first, then connect.", refusal);
  await ev(`__mock.st.running = false; return true`);
  await sleep(1200); // Simple mode's 1 s status poll sees the session gone
  await click("#s-simple");

  // Check for updates (ADR-020 § 1): only in Advanced > Settings, never by itself; every state
  // comes from a scripted answer (the mock makes no network call).
  check("no update check without a click (since this load, Settings opened above)", (await calls("check_for_update")) === 0 && (await calls("install_update")) === 0);
  check("Simple mode shows no update control", !(await visible("#update-check")));
  await click("#s-advanced");
  await click('.tab[data-tab="settings"]');
  const upd = () => ev(`return document.getElementById("update-text").textContent`);
  const updButtons = () => ev(`return [...document.querySelectorAll("#update-actions button")].map((b) => b.textContent).join("|")`);
  const updIs = (text, ms = 3000) => waitFor(`return document.getElementById("update-text").textContent === ${JSON.stringify(text)}`, ms);
  const LISTENING = "Stop listening first. Voxxa never checks for updates while it is listening.";
  check("Updates: idle says when Voxxa checks", /only when you press Check for updates/.test(await upd()) && (await updButtons()) === "Check for updates", await upd());
  await shot("33-updates-idle");
  await ev(`__mock.st.update.delay = 800; return true`);
  await click("#update-check");
  check("Updates: checking, with no button to press twice", await waitFor(`return document.getElementById("update-text").textContent === "Checking for updates…" && !document.querySelector("#update-actions button")`, 1000));
  await shot("34-updates-checking");
  check("Updates: up to date", await updIs("Voxxa 0.1.0 is up to date."), await upd());
  await shot("35-updates-up-to-date");
  await ev(`__mock.st.update.delay = 100; __mock.st.update.check = { status: "listening" }; return true`);
  await click("#update-check");
  check("Updates: refused while listening, word for word", await updIs(LISTENING), await upd());
  check("Updates: the refusal is not shown as an error", !(await ev(`return document.getElementById("update-text").classList.contains("update-error")`)));
  await shot("36-updates-refused-listening");
  await ev(`__mock.st.update.error = "Could not check for updates: error sending request"; return true`);
  await click("#update-check");
  check("Updates: a network error says what to do", await updIs("Could not check for updates: error sending request. Check the internet connection and try again."), await upd());
  check("Updates: the error is red", await ev(`return document.getElementById("update-text").classList.contains("update-error")`));
  await shot("37-updates-error");
  await ev(`__mock.st.update.error = null; __mock.st.update.check = { status: "available", current: "0.1.0", version: "0.2.0" }; return true`);
  await click("#update-check");
  check("Updates: available, with Install", (await updIs("Voxxa 0.2.0 is available. You have 0.1.0.")) && (await updButtons()) === "Install 0.2.0…|Check for updates", await updButtons());
  await shot("38-updates-available");
  await click("#update-install");
  check("Updates: install asks first and says Voxxa will restart", (await upd()) === "Install Voxxa 0.2.0 now? Voxxa will close, install the update and start again." && (await updButtons()) === "Install and restart|Not now", await upd());
  check("Updates: asking installs nothing", (await calls("install_update")) === 0);
  await shot("39-updates-confirm");
  await click("#update-cancel");
  check("Updates: Not now goes back, nothing installed", (await upd()) === "Voxxa 0.2.0 is available. You have 0.1.0." && (await calls("install_update")) === 0);
  await ev(`__mock.st.update.delay = 800; return true`);
  await click("#update-install");
  await click("#update-confirm");
  check("Updates: installing, with no button", await waitFor(`return /^Downloading and installing Voxxa 0\\.2\\.0\\. Voxxa will start again by itself\\.$/.test(document.getElementById("update-text").textContent) && !document.querySelector("#update-actions button")`, 1000));
  check("Updates: install_update gets the confirmed version", await waitFor(`return __mock.calls.some((c) => c.cmd === "install_update" && c.args.version === "0.2.0")`, 2000));
  check("Updates: install refused once listening started", await updIs(LISTENING), await upd());
  check("Updates: one check per click, no more", (await calls("check_for_update")) === 4, String(await calls("check_for_update")));
  await click("#s-simple");

  // 12. V19b slice 1 (ADR-037; spec § 3.3 items 1-7; tickets T-01, T-02, T-05, T-06, T-11, T-13, T-14): the shipped look on
  // tokens v2 with the ring teal (FA-81), read from computed styles on a fresh load. Screenshots per state at 420 px and
  // at 200 % (210 CSS px at scale 2), titles only (ADR-011): the stage gets no slide text.
  const ACCENT = "rgb(9, 194, 199)", ON_ACCENT = "rgb(8, 13, 14)", DANGER = "rgb(239, 68, 68)";
  const NAME = `const name = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + (e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\\s+/).join(".") : "");`;
  // Every visible element painting --danger as text, fill, border or ring, by name: red is only for stop and problems.
  const reds = () => ev(`${NAME} return [...document.querySelectorAll("*")].filter((e) => e.checkVisibility()).filter((e) => { const cs = getComputedStyle(e);
    return [cs.color, cs.backgroundColor, cs.borderTopColor, cs.outlineColor].includes(${JSON.stringify(DANGER)}); }).map(name);`);
  // Every element in the scope whose transition or animation runs (a duration above 0), by name.
  const movingIn = (scope) => ev(`${NAME} const runs = (v) => v.split(",").some((d) => parseFloat(d) > 0);
    return [...document.querySelectorAll(${JSON.stringify(scope)})].filter((e) => { const cs = getComputedStyle(e); return runs(cs.transitionDuration) || (cs.animationName !== "none" && runs(cs.animationDuration)); }).map(name);`);
  const style = (sel, prop) => ev(`return getComputedStyle(document.querySelector(${JSON.stringify(sel)})).${prop}`);
  // STOP FOLLOWING is the one red control (FA-102, T-05): it paints --danger whenever the Run card shows (V14).
  const noRed = async (when) => { const r = (await reds()).filter((n) => !/\.toast-error|^button#run-stop\b/.test(n)); check(`V19b ${when}: no red outside the red rows`, r.length === 0, JSON.stringify(r)); };
  const metrics = (w, h, scale) => send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: scale, mobile: false });
  const shots = async (name) => { await shot(`v19b-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`v19b-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  // The diagnostic report's textarea keeps its monospace on purpose (a report to paste); every other control is in the page's font.
  const uaFont = await ev(`${NAME} const f = getComputedStyle(document.body).fontFamily; return [...document.querySelectorAll("button, input, select, textarea")].filter((e) => !e.classList.contains("modal-text") && getComputedStyle(e).fontFamily !== f).map(name)`);
  check("every control uses the body's font (T-14)", uaFont.length === 0, JSON.stringify(uaFont));
  await light("grey", "V19b: ready, grey (the four light colours unchanged)", /Choose Songs/);
  await noRed("grey");
  check("V19b: the selected mode is the accent with dark text (T-01)", (await style('[data-mode="off"]', "backgroundColor")) === ACCENT && (await style('[data-mode="off"]', "color")) === ON_ACCENT, `${await style('[data-mode="off"]', "backgroundColor")} ${await style('[data-mode="off"]', "color")}`);
  check("V19b: Call for help is secondary, not red (T-05)", (await style("#s-help", "borderTopColor")) === "rgba(255, 255, 255, 0.4)", await style("#s-help", "borderTopColor"));
  check("V19b: the switch's corners are concentric (T-13)", (await style(".s-switch", "borderTopLeftRadius")) === "12px" && (await style('[data-mode="off"]', "borderTopLeftRadius")) === "7px", `${await style(".s-switch", "borderTopLeftRadius")} ${await style('[data-mode="off"]', "borderTopLeftRadius")}`);
  check("V19b: nothing in Simple mode moves (the constant tier)", (await movingIn("#simple, #simple *")).length === 0, JSON.stringify(await movingIn("#simple, #simple *")));
  await shots("01-simple-grey-ready");
  // T-11: a keyboard focus stop shows the 2 px ring in the accent, 2 px out.
  await ev(`if (document.activeElement) document.activeElement.blur(); return true`);
  await send("Input.dispatchKeyEvent", { type: "keyDown", ...tab });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...tab });
  const ring = await ev(`const e = document.activeElement, cs = getComputedStyle(e); return { on: e.id || e.textContent.trim(), width: cs.outlineWidth, style: cs.outlineStyle, color: cs.outlineColor, offset: cs.outlineOffset }`);
  check("V19b: a Tab stop shows the 2 px accent ring (T-11)", ring.width === "2px" && ring.style === "solid" && ring.color === ACCENT && ring.offset === "2px", JSON.stringify(ring));
  await ev(`document.activeElement.blur(); return true`);
  await songs();
  await light("amber", "V19b: listening, amber", /Waiting for a song/);
  check("V19b: Songs selected is the accent with dark text", (await style('[data-mode="songs"]', "backgroundColor")) === ACCENT && (await style('[data-mode="songs"]', "color")) === ON_ACCENT);
  await noRed("amber");
  await shots("02-simple-amber-listening");
  await ev(`__mock.goto(3); return true`);
  await light("green", "V19b: following, green", /^Following the song\.$/);
  await noRed("green");
  await shots("03-simple-green-following");
  // Advanced while listening: the badge and the Listen button are the accent with its word, not red (T-05).
  await click("#s-advanced");
  // The name and the status pill keep main's separation (review transaction: 0 px once `.logo img`'s margin went).
  const pillGap = await ev(`return document.getElementById("status-badge").getBoundingClientRect().left - document.querySelector("#app .logo").getBoundingClientRect().right`);
  check("V19b: the name and the status pill are 12 px apart, not touching", pillGap >= 12, `${pillGap} px`);
  // The badge carries the machine state's word while listening ("Singing" here); its look is the accent, never red.
  check("V19b: the listening badge is the accent with dark text", (await ev(`return document.getElementById("status-badge").classList.contains("listening")`)) && (await style("#status-badge", "backgroundColor")) === ACCENT && (await style("#status-badge", "color")) === ON_ACCENT, `${await style("#status-badge", "backgroundColor")} ${await style("#status-badge", "color")} ${await ev(`return document.getElementById("status-badge").className`)}`);
  check("V19b: the Listen button while listening is the accent, still", (await style("#listen-btn", "backgroundColor")) === ACCENT && (await style("#listen-btn", "color")) === ON_ACCENT && (await style("#listen-btn", "animationName")) === "none");
  // FA-102: a hold reads amber in Advanced as on the stage (the badge and the stage chip carry the same words); dark text (--on-status).
  for (const [state, blank] of [["inter_verse_silence", false], ["blank_hold", true]]) {
    await ev(`__mock.machine(${JSON.stringify(state)}, ${blank}); return true`);
    const b = { fill: await style("#status-badge", "backgroundColor"), ink: await style("#status-badge", "color"), word: await ev(`return document.getElementById("status-badge").textContent`) };
    check(`V19b: the Advanced badge in ${state} is amber with dark text`, b.fill === "rgb(245, 158, 11)" && b.ink === "rgb(8, 13, 14)", JSON.stringify(b));
  }
  await ev(`__mock.machine("singing", false); return true`);
  check("V19b: following again, the badge is the accent again", (await style("#status-badge", "backgroundColor")) === ACCENT);
  await noRed("Advanced, listening");
  const movers = await movingIn("*");
  check("V19b: only toasts and the edit hint may animate (spec § 7)", movers.every((n) => /\.toast|\.edit-hint/.test(n)), JSON.stringify(movers));
  await click('.tab[data-tab="settings"]');
  await shots("04-advanced-settings-listening");
  await click('.tab[data-tab="models"]');
  await shots("05-advanced-models");
  await click('.tab[data-tab="home"]');
  await click("#s-simple");
  await ev(`__mock.machine("blank_hold", true); return true`); // the microphone goes during a hold
  await ev(`__mock.micLost(); return true`);
  await light("red", "V19b: mic lost, red", /Can't hear the mic/);
  check("V19b: a stop during a hold leaves the badge Ready on ok, not amber", (await ev(`return document.getElementById("status-badge").className`)) === "status-badge ready" && (await style("#status-badge", "backgroundColor")) === "rgb(34, 197, 94)", await ev(`return document.getElementById("status-badge").className`));
  // The lost microphone is a problem: the light and main.js's error toast are the only reds.
  const redRow = await reds();
  check("V19b red row: the light (and the problem's toast) are the only reds", redRow.includes("span#s-light.s-light.red") && redRow.every((n) => /^span#s-light\.|\.toast-error/.test(n)), JSON.stringify(redRow));
  await shots("06-simple-red-mic-lost");
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  check("V19b: under reduced motion nothing on the main page moves (T-02)", (await movingIn("*")).length === 0, JSON.stringify(await movingIn("*")));
  await send("Emulation.setEmulatedMedia", { features: [] });
  // The overlay cards (Call for help, the first run) on surface 3 over the scrim; the review without a words record,
  // so the screenshot carries titles and file names only.
  await ev(`__mock.st.help.words = null; return true`);
  await click("#s-help");
  await helpReady(2);
  check("V19b: the review is an overlay card on the scrim", (await style("#help", "backgroundColor")) === "rgba(8, 13, 14, 0.92)" && (await style("#help .fr-card", "backgroundColor")) === "rgb(29, 39, 40)", `${await style("#help", "backgroundColor")} ${await style("#help .fr-card", "backgroundColor")}`);
  await shots("07-help-review");
  await click("#help-cancel");
  await click("#s-advanced");
  await click("#s-guide");
  await shots("08-first-run-device");
  await click("#fr-skip");
  await load();
  await click("#s-advanced");
  await shots("09-advanced-loader");
  await click("#s-simple");

  // The stage window's page under the same CSP (main window and Simple mode ran above): tokens v2, no red, no motion,
  // each state's chip as the leader sees it (singing ok, a pause and a blank hold amber, listening the accent, dark text
  // on all), the BLANK pill static and high-contrast. Titles only: the slide text stays empty.
  await send("Page.navigate", { url: APP + "stage.html" });
  // stage.js is a module script, so it can run after the markup and the mock exist; its get_status call comes after
  // its first listen() (both synchronous in the mock), so wait for that call before the first event (a CI race lost it).
  check("stage page loads under the CSP", await waitFor(`return !!document.getElementById("stage-current-text") && !!window.__mock && __mock.calls.some((c) => c.cmd === "get_status")`, 5000));
  await ev(`__mock.emit("slide-advanced", { slide_index: 1, total_slides: 3, slide_text: "", next_slide_text: "", song_title: "Bravo Hymn" }); return true`);
  const chip = async (state, blank, fill, label) => {
    await ev(`__mock.machine(${JSON.stringify(state)}, ${blank}); return true`);
    const got = { fill: await style("#stage-state", "backgroundColor"), ink: await style("#stage-state", "color"), pill: await visible("#stage-blank-pill"), reds: await reds() };
    check(`stage ${state}: the chip is ${label} with dark text, no red`, got.fill === fill && got.ink === "rgb(4, 6, 7)" && got.pill === blank && got.reds.length === 0, JSON.stringify(got));
  };
  await chip("singing", false, "rgb(34, 197, 94)", "green");
  await shots("10-stage-singing");
  await chip("inter_verse_silence", false, "rgb(245, 158, 11)", "amber");
  await shots("11-stage-pause-amber");
  await chip("blank_hold", true, "rgb(245, 158, 11)", "amber, with the BLANK pill");
  check("stage: the BLANK pill is static and high-contrast", (await style("#stage-blank-pill", "backgroundColor")) === "rgb(241, 246, 247)" && (await style("#stage-blank-pill", "color")) === "rgb(4, 6, 7)" && (await style("#stage-blank-pill", "animationName")) === "none");
  await shots("12-stage-blank-hold");
  // T-06 § 7 (FD-35), with V21's heard_voice (get_status, read by the 1 s poll): each conductor state's label, and
  // with nothing heard yet every held state says "Holding (no signal)", singing included (round 4).
  const stageHeard = async (heard, state, blank, want) => {
    await ev(`__mock.st.heardVoice = ${heard}; return true`);
    await sleep(1300);
    await ev(`__mock.machine(${JSON.stringify(state)}, ${blank}); return true`);
    check(`stage (T-06): heard_voice ${heard}, ${state}: the chip says ${want}`, await waitFor(`return document.getElementById("stage-state").textContent === ${JSON.stringify(want)}`, 2000), await ev(`return document.getElementById("stage-state").textContent`));
  };
  await stageHeard(false, "blank_hold", true, "Holding (no signal)");
  await shots("12b-stage-nothing-heard");
  await stageHeard(false, "singing", false, "Holding (no signal)");
  await stageHeard(true, "singing", false, "Following");
  await stageHeard(true, "inter_verse_silence", false, "Holding (no signal)");
  await stageHeard(true, "listening", false, "Listening");
  await stageHeard(true, "blank_hold", true, "Holding (interpreting signal)");
  // T-06 § 7: at 200 % in the stage's own 520 × 480 the longest label wraps inside its chip, never clipped or past the edge.
  await metrics(260, 240, 2);
  await sleep(200);
  const fits = await ev(`const e = document.getElementById("stage-state"), r = e.getBoundingClientRect(); return [e.scrollWidth <= e.clientWidth, r.right <= innerWidth, r.left >= 0]`);
  check("stage (T-06): at 200 % the longest label fits its chip and the window", fits.every(Boolean), JSON.stringify(fits));
  await shot("12c-stage-longest-label-200pct");
  await metrics(420, 600, 1);
  await sleep(200);
  await chip("listening", false, ACCENT, "the accent");
  check("stage: nothing moves (the constant tier)", (await movingIn("*")).length === 0, JSON.stringify(await movingIn("*")));
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  check("stage: under reduced motion nothing moves (T-02)", (await movingIn("*")).length === 0);
  await send("Emulation.setEmulatedMedia", { features: [] });
  const stageTexts = await ev(`return [document.getElementById("stage-current-text").textContent, document.getElementById("stage-song").textContent]`);
  check("stage: titles only on the page", stageTexts[0] === "—" && stageTexts[1] === "Bravo Hymn", JSON.stringify(stageTexts));
  await sleep(500);
  await shot("40-stage-under-csp");

  // 10. The V10 Run-screen mock (tests/gui/run-mock/; plan V10, Phase 3): the page loads under the mocked backend
  // and the app's CSP, its stylesheet's copied tokens equal the shipped ones, and the walkthrough reaches every
  // scripted state with the words the record lists (reviews/2026-11-28-v10-run-mock.md); a screenshot per state.
  // Since V19b slice 1 the shipped :root is the V19a overhaul mock's tokens v2 (ADR-037): every shipped token the mock also
  // names has the mock's value (the shipped --surface and --text-dim stand for its --surface-1 and --text-muted, spec § 3.3
  // item 1; the stage's --stage-bg and --stage-text included). The V10 run mock keeps its own copy of V10's tokens: it shows
  // V10's look and words, not the shipped look.
  const tokensOf = (file) => Object.fromEntries([...fs.readFileSync(path.join(ROOT, file), "utf8").match(/:root\s*\{([^}]*)\}/)[1].replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/(--[a-z0-9-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
  const shippedTokens = { ...tokensOf("src/styles/main.css"), ...tokensOf("src/styles/stage.css") }, mockTokens = tokensOf("tests/gui/overhaul-mock/overhaul.css");
  const alias = { "--surface": "--surface-1", "--text-dim": "--text-muted" };
  const shared = Object.keys(shippedTokens).filter((k) => (alias[k] || k) in mockTokens);
  const tokenDiff = shared.filter((k) => mockTokens[alias[k] || k] !== shippedTokens[k]);
  check("overhaul mock: the shipped tokens equal the mock's (V19b slice 1)", shared.length >= 30 && tokenDiff.length === 0, `${shared.length} shared; differ: ${tokenDiff.join(" ")}`);
  await send("Emulation.setDeviceMetricsOverride", { width: 1120, height: 900, deviceScaleFactor: 1, mobile: false });
  await send("Page.navigate", { url: APP + "__mock/run-mock/index.html" });
  check("run mock loads under the mocked backend", await waitFor(`return !!window.__runMock && !!window.__mock && document.body.dataset.step === "0"`, 5000));
  const nStates = await ev(`return window.__runMock.steps.length`);
  check("run mock: 24 scripted states (FA-109: no shadow state)", nStates === 24, String(nStates));
  const seenText = () => ev(`return document.getElementById("rm-window").innerText + "\\n" + document.getElementById("stage-strip").innerText`);
  const probe = (sel, prop) => ev(`return getComputedStyle(document.querySelector(${JSON.stringify(sel)})).${prop}`);
  for (let i = 0; i < nStates; i++) {
    const st = await ev(`const st = window.__runMock.steps[${i}]; return { id: st.id, expect: st.expect, hidden: st.hidden || [], nextIs: st.nextIs ?? null, holdPressed: st.holdPressed ?? null, noFocus: !!st.noFocus, startDisabled: st.startDisabled ?? null, strip: st.strip ?? null }`);
    if (i > 0) await click("#rm-next");
    const reached = await waitFor(`return document.body.dataset.step === "${i}"`, 3000);
    const text = await seenText();
    const detail = [...st.expect.filter((t) => !text.includes(t)).map((t) => "missing: " + t), ...st.hidden.filter((t) => text.includes(t)).map((t) => "shown: " + t)];
    if (st.nextIs !== null && (await ev(`return document.getElementById("run-next-pos").textContent`)) !== st.nextIs) detail.push(`NEXT is not ${st.nextIs}`);
    if (st.holdPressed !== null && (await ev(`return document.getElementById("run-hold").getAttribute("aria-pressed")`)) !== String(st.holdPressed)) detail.push(`HOLD pressed is not ${st.holdPressed}`);
    if (st.noFocus && !(await ev(`return document.activeElement === document.body`))) detail.push("a card button has focus (S-14: no default)");
    if (st.startDisabled !== null && (await ev(`return document.getElementById("health-start").disabled`)) !== st.startDisabled) detail.push(`Start Songs disabled is not ${st.startDisabled}`);
    if (st.strip !== null && (await ev(`return document.getElementById("stage-chip").textContent`)) !== st.strip) detail.push(`strip is not ${st.strip}`);
    check(`run mock state ${i + 1} (${st.id})`, reached && detail.length === 0, detail.join(" | "));
    await shot(`run-mock-${String(i + 1).padStart(2, "0")}-${st.id}`);
  }
  // 44 F8: dark text on the amber and green chips, white 20 px bold on red; the two new tokens at their corrected values.
  await ev(`await window.__runMock.go(0); return true`);
  check("run mock: the green chip is dark text on --success", (await probe("#run-badge", "backgroundColor")) === "rgb(34, 197, 94)" && (await probe("#run-badge", "color")) === "rgb(10, 10, 15)");
  check("run mock: STOP FOLLOWING is white 20 px bold on --danger", (await probe("#run-stop", "backgroundColor")) === "rgb(239, 68, 68)" && (await probe("#run-stop", "color")) === "rgb(255, 255, 255)" && (await probe("#run-stop", "fontSize")) === "20px" && Number(await probe("#run-stop", "fontWeight")) >= 700);
  check("run mock: the selected mode uses the corrected --accent-strong", (await probe('[data-mode="songs"]', "backgroundColor")) === "rgb(84, 87, 232)");
  check("run mock: the live controls are at least 44 px tall", await ev(`return ["run-hold", "run-back", "run-next-btn", "run-stop"].every((id) => document.getElementById(id).getBoundingClientRect().height >= 44)`));
  check("run mock: the window is 420 px wide", (await ev(`return document.getElementById("rm-window").getBoundingClientRect().width`)) === 420);
  await ev(`await window.__runMock.go(2); return true`);
  check("run mock: the amber chip is dark text on amber", (await probe("#run-badge", "backgroundColor")) === "rgb(245, 158, 11)" && (await probe("#run-badge", "color")) === "rgb(10, 10, 15)");
  await ev(`await window.__runMock.go(12); return true`);
  check("run mock: the Resume card's field uses the corrected --field-border", (await probe("#resume-a-n", "borderTopColor")) === "rgb(102, 102, 128)");
  const badges = await ev(`const seen = new Set(); for (let i = 0; i < window.__runMock.steps.length; i++) { await window.__runMock.go(i); seen.add(document.getElementById("run-badge-word").textContent); } return [...seen].sort()`);
  check("run mock: the badge phrases are exactly the three (FA-61)", JSON.stringify(badges) === JSON.stringify(["You move it", "voxxa moves it", "voxxa suggests"]), badges.join(" | "));
  check("run mock: no \"AI\" anywhere on the page (FA-70)", !(await ev(`return /\\bAI\\b/.test(document.body.innerText)`)));

  // 11. The V19a overhaul mock (tests/gui/overhaul-mock/; .10x/specs/2026-11-30-interface-overhaul.md): V10's page and
  // script on tokens v2. The same states with the same words under the CSP; nothing in the window or the strip moves
  // (the constant tier, override 5), also under prefers-reduced-motion; "slide n of m" is tabular; every control in the
  // window is at least 44 px; each accent candidate draws its colour (FA-81); a screenshot per state, per candidate
  // and at 200 %.
  await send("Page.navigate", { url: APP + "__mock/overhaul-mock/index.html" });
  check("overhaul mock loads under the mocked backend", await waitFor(`return !!window.__runMock && !!window.__overhaul && document.body.dataset.step === "0"`, 5000));
  const moving = `return [...document.querySelectorAll("#rm-window, #rm-window *, #stage-strip, #stage-strip *")].filter((e) => { const cs = getComputedStyle(e);
    return cs.transitionDuration.split(",").some((d) => parseFloat(d) > 0) || cs.animationName !== "none"; }).length`;
  const small = `return [...document.querySelectorAll("#rm-window button, #rm-window input, #rm-window [tabindex]")].filter((e) => e.checkVisibility())
    .map((e) => e.getBoundingClientRect()).filter((r) => Math.min(r.width, r.height) < 44).length`;
  for (let i = 0; i < nStates; i++) {
    const st = await ev(`await window.__runMock.go(${i}); const st = window.__runMock.steps[${i}]; return { id: st.id, expect: st.expect, hidden: st.hidden || [] }`);
    const text = await seenText();
    const detail = [...st.expect.filter((t) => !text.includes(t)).map((t) => "missing: " + t), ...st.hidden.filter((t) => text.includes(t)).map((t) => "shown: " + t)];
    const [still, tiny] = [await ev(moving), await ev(small)];
    check(`overhaul mock state ${i + 1} (${st.id}): V10's words, nothing moves, controls >= 44 px`, detail.length === 0 && still === 0 && tiny === 0, [...detail, `moving ${still}`, `under 44 px ${tiny}`].join(" | "));
    await shot(`overhaul-${String(i + 1).padStart(2, "0")}-${st.id}`);
  }
  await ev(`await window.__runMock.go(0); return true`);
  check("overhaul mock: slide n of m is tabular", await ev(`return ["s-sentence", "run-now-pos", "run-next-pos", "stage-pos"].every((id) => getComputedStyle(document.getElementById(id)).fontVariantNumeric.includes("tabular-nums"))`));
  check("overhaul mock: Call for help is not red (red is STOP and a red light)", (await probe("#s-help", "borderTopColor")) === "rgba(255, 255, 255, 0.4)");
  for (const [k, fill, ink] of [["a", "rgb(76, 219, 227)", "rgb(8, 13, 14)"], ["c", "rgb(1, 126, 136)", "rgb(255, 255, 255)"], ["b", "rgb(9, 194, 199)", "rgb(8, 13, 14)"]]) {
    await ev(`window.__overhaul.setAccent("${k}"); await window.__runMock.go(0); return true`);
    check(`overhaul mock: accent ${k.toUpperCase()} fills the selected mode with its own text colour`, (await probe('[data-mode="songs"]', "backgroundColor")) === fill && (await probe('[data-mode="songs"]', "color")) === ink);
    await shot(`overhaul-accent-${k}-01-following`);
    await ev(`await window.__runMock.go(20); return true`);
    await shot(`overhaul-accent-${k}-21-health-ready`);
  }
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await ev(`await window.__runMock.go(14); return true`);
  check("overhaul mock: under prefers-reduced-motion nothing moves and the page has no transition", (await ev(moving)) === 0 && (await ev(`return [...document.querySelectorAll("*")].every((e) => getComputedStyle(e).transitionDuration.split(",").every((d) => parseFloat(d) === 0))`)));
  await send("Emulation.setEmulatedMedia", { features: [] });
  await send("Emulation.setDeviceMetricsOverride", { width: 560, height: 450, deviceScaleFactor: 2, mobile: false });
  for (const i of [0, 14, 20]) { await ev(`await window.__runMock.go(${i}); return true`); await shot(`overhaul-200pct-${String(i + 1).padStart(2, "0")}`); }
  await send("Emulation.setDeviceMetricsOverride", { width: 420, height: 600, deviceScaleFactor: 1, mobile: false });

  // 12. The health check page (V13s, ADR-034 § 4; src/health/): opens from Simple mode when Songs is chosen, before
  // listening starts; its codes come from the mocked check_ready and its words from src/health/logic.js (pinned word
  // for word in tests/gui/health_logic.test.mjs). Three colours from scripted codes, the HOLD test through the operator
  // trace, Start Songs disabled only on a red Slides-app row, Not now and Esc back to Off; screenshots at 420 px and
  // at 200 % (210 CSS px at scale 2); titles only, no slide text, no shadow line (FA-109).
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  const hText = () => ev(`return document.getElementById("health").innerText`);
  const hRows = () => ev(`return [...document.querySelectorAll("#h-rows li")].map((li) => li.querySelector(".h-dot").dataset.colour + " | " + li.querySelector(".h-name").textContent + " | " + li.querySelector(".h-text").textContent)`);
  const hStyle = (sel, prop) => ev(`return getComputedStyle(document.querySelector(${JSON.stringify(sel)})).${prop}`);
  const hShots = async (name) => { await shot(`health-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`health-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const setHealth = (rows, today) => ev(`__mock.st.health.result.rows = ${JSON.stringify(rows)}; __mock.st.health.result.today = ${JSON.stringify(today)}; return true`);
  // Green needs the HOLD test: the page opens with the grey "not yet" row (a note), so the top line is "with a note" first.
  await setHealth([[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [5, 0, 0], [0, 1, 0]], { moves: 5, suggests: 0 });
  await click('[data-mode="songs"]');
  check("health: Songs opens the page before listening, nothing started", (await checkOpen()) && !(await ev(`return __mock.st.running`)) && (await calls("check_ready")) >= 1 && (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  check("health: no default focus on a button (S-14)", await ev(`return !document.activeElement || document.activeElement.tagName !== "BUTTON"`));
  check("health: the grey HOLD row is a note", (await ev(`return document.getElementById("h-top-line").textContent`)) === "Good to go, with a note" && (await hRows()).includes("grey | HOLD test | Press HOLD once now."), (await hRows()).join(" || "));
  check("health: the amber band is dark text on --warn (a hold is amber)", (await hStyle("#h-top", "backgroundColor")) === "rgb(245, 158, 11)" && (await hStyle("#h-top", "color")) === ON_ACCENT, `${await hStyle("#h-top", "backgroundColor")} ${await hStyle("#h-top", "color")}`);
  await hShots("01-amber-hold-not-yet");
  // A real F15 (or /pause): the operator trace 1 then 2 turns the row green, and with it the page.
  await ev(`__mock.hold(1); return true`);
  check("health: one HOLD press alone is not the test", (await hRows()).includes("grey | HOLD test | Press HOLD once now."));
  await ev(`__mock.hold(2); return true`);
  check("health: HOLD then Resume: green", await waitFor(`return document.getElementById("h-top-line").textContent === "Good to go" && [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent === "HOLD works.")`, 2000), (await hRows()).join(" || "));
  check("health: the green band is dark text on --ok", (await hStyle("#h-top", "backgroundColor")) === "rgb(34, 197, 94)" && (await hStyle("#h-top", "color")) === ON_ACCENT);
  check("health: the six rows, the words of the list", JSON.stringify(await hRows()) === JSON.stringify(["green | Sound | Hearing the singers' mic loud and clear.", "green | Slides app | FreeShow is open and answering.", "green | Songs | 5 songs loaded for today.", "green | Practice | Learned yesterday.", "green | HOLD test | HOLD works.", "green | Log | I can save my log."]), (await hRows()).join(" || "));
  check("health: the today line", (await ev(`return document.getElementById("h-today").textContent`)) === "Today I'll move all 5 songs.");
  // V21 (ADR-034 amendment 2): the last session's pass p95: no line before a session this run, green within the slow
  // threshold, red past it with the thing to do; a red pass line never blocks Start (only the Slides-app row does).
  check("health (V21): no pass line before a session", !(await ev(`return document.getElementById("h-pass").checkVisibility()`)));
  await ev(`__mock.st.health.result.pass_p95 = 2300; return true`);
  await click("#h-again");
  check("health (V21): the pass line, green", await waitFor(`const p = document.getElementById("h-pass"); return p.checkVisibility() && p.dataset.colour === "green" && p.textContent === "My passes take 2.3 s on this PC."`, 2000), await ev(`return document.getElementById("h-pass").textContent`));
  await ev(`__mock.st.health.result.pass_p95 = 9185; return true`);
  await click("#h-again");
  check("health (V21): the pass line, red past slow, with what to do", await waitFor(`const p = document.getElementById("h-pass"); return p.dataset.colour === "red" && p.textContent === "My passes take 9.2 s on this PC; I'll be late. What to do: close other apps, pick the tiny model."`, 2000), await ev(`return document.getElementById("h-pass").textContent`));
  check("health (V21): a red pass line does not block Start", !(await ev(`return document.getElementById("h-start").disabled`)));
  await hShots("02b-pass-red");
  await ev(`__mock.st.health.result.pass_p95 = null; return true`);
  // V21: FreeShow configured (the saved form) while a keystroke driver is the active presenter (a failed reconnect's
  // fallback, booth session 5 cause 1): the Slides-app row goes red with what to do and Start Songs is refused.
  const savedForm = await ev(`return localStorage.getItem("voxxa.presenterForm")`);
  const savedPresenter = await ev(`return JSON.stringify(__mock.st.presenter)`);
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show" })); __mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`);
  await click("#h-again");
  check("health (V21): FreeShow configured but keystroke active: the Slides-app row is red and Start is refused", await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("I'm set to type keystrokes, but you've set up FreeShow. What to do: connect FreeShow in Advanced.")) && document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Not ready yet"`, 2000), (await hRows()).join(" || "));
  await hShots("02c-presenter-mismatch");
  await ev(`${savedForm === null ? 'localStorage.removeItem("voxxa.presenterForm")' : `localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(savedForm)})`}; __mock.st.presenter = ${savedPresenter}; return true`);
  await click("#h-again");
  check("health (V21): the saved form and presenter restored: green again, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Good to go" && !document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  check("health: the tech lead's rows are collapsed, numbers only", !(await ev(`return document.getElementById("h-tech").open`)) && (await ev(`return document.getElementById("h-hidden").textContent`)).includes("not measured"));
  check("health: no AI, no shadow, no slide text on the page", !/\bAI\b|shadow|echo foxtrot|golf hotel/i.test(await hText()));
  check("health: the live controls are at least 44 px tall", await ev(`return ["h-start", "h-again", "h-close"].every((id) => document.getElementById(id).getBoundingClientRect().height >= 44)`));
  check("health: nothing on the page moves (the constant tier)", (await movingIn("#health, #health *")).length === 0, JSON.stringify(await movingIn("#health, #health *")));
  await hShots("02-green");
  // Amber: songs not rehearsed and an old practice; Start is allowed ("with a note" may start).
  await setHealth([[1, -30, 0], [1, 1, 0], [1, 5, 2], [1, 21, 1], [0, 0, 0], [0, 1, 0]], { moves: 3, suggests: 2 });
  await click("#h-again");
  check("health: amber rows, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Good to go, with a note" && !document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  check("health: the amber words", JSON.stringify(await hRows()) === JSON.stringify(["amber | Sound | The mic is quiet. Ask the sound desk to turn up my feed.", "amber | Slides app | Presenter is open. Keep it in front all service.", "amber | Songs | 2 of 5 songs aren't rehearsed. I'll suggest on those; you move them.", "amber | Practice | Learned 3 weeks ago, and 1 song's words changed. I'll suggest on that one.", "green | HOLD test | HOLD works.", "green | Log | I can save my log."]), (await hRows()).join(" || "));
  check("health: the today line with suggestions", (await ev(`return document.getElementById("h-today").textContent`)) === "Today I'll move 3 songs and suggest on 2.");
  check("health: no red on an amber page", (await reds()).filter((n) => /#health|\.h-/.test(n)).length === 0, JSON.stringify(await reds()));
  await hShots("03-amber");
  // Red: the mic and the slides app; only the red Slides-app row disables Start; the red rows link their runbooks.
  await setHealth([[3, -70, 0], [3, 0, 0], [0, 5, 0], [2, 0, 0], [0, 0, 0], [3, 0, 0]], null);
  await click("#h-again");
  check("health: red, Start Songs disabled", await waitFor(`return document.getElementById("h-top-line").textContent === "Not ready yet" && document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  check("health: the red words", JSON.stringify(await hRows()) === JSON.stringify(["red | Sound | I can't hear the mic. Check the cable, then press Check again. What to do", "red | Slides app | FreeShow isn't answering. Open it, then press Check again. What to do", "green | Songs | 5 songs loaded for today.", "amber | Practice | No rehearsal on record yet. I'll suggest on every song today.", "green | HOLD test | HOLD works.", "red | Log | I can't save my log (disk full?). I'll still follow. Tell the tech lead."]), (await hRows()).join(" || "));
  check("health: the red band is white text on --danger", (await hStyle("#h-top", "backgroundColor")) === DANGER && (await hStyle("#h-top", "color")) === "rgb(255, 255, 255)");
  const runbooksBefore = await ev(`return __mock.st.runbooks.length`);
  await ev(`${PRESS} return press([...document.querySelectorAll("#h-rows .h-link")][1], "the Slides-app What to do");`);
  check("health: a red row's What to do opens its runbook", await waitFor(`return __mock.st.runbooks.length === ${runbooksBefore + 1} && __mock.st.runbooks.at(-1) === "presentation-app-not-reachable"`, 2000), await ev(`return JSON.stringify(__mock.st.runbooks)`));
  check("review: a What to do link inside a health sentence keeps the sentence's line height (no 44 px box in the text)", await ev(`const l = [...document.querySelectorAll("#h-rows .h-link")].filter((e) => e.checkVisibility()); return l.length === 2 && l.every((e) => e.getBoundingClientRect().height < 30)`), await ev(`return JSON.stringify([...document.querySelectorAll("#h-rows .h-link")].map((e) => Math.round(e.getBoundingClientRect().height)))`));
  await hShots("04-red");
  // A red mic alone does not block: only the Slides-app row does.
  await setHealth([[3, -70, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]], null);
  await click("#h-again");
  check("health: a red mic row alone leaves Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Not ready yet" && !document.getElementById("h-start").disabled`, 2000));
  // V17a (ADR-038): the Songs row's three red codes against FreeShow (6 missing, 7 changed, 8 over 3 lines), each
  // with its count and the "Refresh from FreeShow" link; the link re-slices the set (the mock hands the songs
  // back), the window applies them, and the check runs again. The words are pinned in health_logic.test.mjs.
  check("health: no Refresh link on a page without a set row", !(await ev(`return !!document.getElementById("h-refresh")`)));
  await setHealth([[0, -12, 0], [0, 1, 0], [7, 2, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]], null);
  await click("#h-again");
  check("health: FreeShow changed 2 songs: a red Songs row with the Refresh link, Start allowed", await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("FreeShow changed 2 songs since I built the set. What to do: Refresh from FreeShow.")) && !!document.getElementById("h-refresh") && !document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Not ready yet"`, 2000), (await hRows()).join(" || "));
  check("health: the Refresh link keeps the sentence's line height", await ev(`return document.getElementById("h-refresh").getBoundingClientRect().height < 30`));
  await hShots("05a-set-changed"); // the V17a review: each of the three red states at the default window and at 200 %
  const refreshesBefore = await calls("refresh_set_from_freeshow");
  const checksBefore = await calls("check_ready");
  const startsBeforeRefresh = await calls("start_listening");
  await ev(`__mock.st.health.result.rows[2] = [0, 5, 0]; return true`);
  await ev(`${PRESS} return press(document.getElementById("h-refresh"), "Refresh from FreeShow");`);
  check("health: Refresh from FreeShow re-slices the set once and runs the check again, the row green", await waitFor(`return __mock.calls.filter((c) => c.cmd === "refresh_set_from_freeshow").length === ${refreshesBefore + 1} && __mock.calls.filter((c) => c.cmd === "check_ready").length === ${checksBefore + 1} && [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent === "5 songs loaded for today.") && !document.getElementById("h-refresh")`, 3000), (await hRows()).join(" || "));
  check("health: the refreshed songs reach the window (the title line as a load writes it, one chip per song)", (await ev(`const s = __mock.st.songs; return document.getElementById("song-title").textContent === s.length + " songs · starting " + s[s.length - 1].title && document.querySelectorAll("#song-strip > *").length === s.length`)) && (await calls("start_listening")) === startsBeforeRefresh, await ev(`return document.getElementById("song-title").textContent + " / " + document.querySelectorAll("#song-strip > *").length + " of " + __mock.st.songs.length`));
  await setHealth([[0, -12, 0], [0, 1, 0], [6, 1, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]], null);
  await click("#h-again");
  check("health: a song FreeShow lacks: the red words and the link", await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("I can't find 1 of your songs in FreeShow. What to do: check the title in FreeShow matches the plan.")) && !!document.getElementById("h-refresh")`, 2000), (await hRows()).join(" || "));
  await hShots("05b-set-missing");
  await setHealth([[0, -12, 0], [0, 1, 0], [8, 3, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]], null);
  await click("#h-again");
  check("health: slides over 3 lines: the red words and the link", await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("3 slides are longer than 3 lines, so I'd fall behind on them. What to do: run the formatter, then Refresh.")) && !!document.getElementById("h-refresh")`, 2000), (await hRows()).join(" || "));
  check("health: no red on the set rows but the row and the band", (await reds()).filter((n) => /#health|\.h-/.test(n)).every((n) => /h-top|h-dot/.test(n)), JSON.stringify(await reds()));
  await hShots("05-set-rows");
  // The V17a review (lens 4): the Refresh link is a Tab stop in the row's reading order, before Start Songs, with the 2 px accent ring (T-11).
  await reset();
  const setStops = await walk(12);
  check("health: Tab reaches Refresh from FreeShow before Start Songs, with the accent ring", setStops.includes("h-refresh") && setStops.includes("h-start") && setStops.indexOf("h-refresh") < setStops.indexOf("h-start"), setStops.join(" > "));
  await reset();
  await walk(setStops.indexOf("h-refresh") + 1);
  await hShots("05c-set-refresh-focused");
  // A red tech-lead row (a remote session) is red at the top, as /state reads it; its section opens; Start stays allowed.
  await setHealth([[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]], null);
  await ev(`__mock.st.health.result.hidden[0] = ["remote_session", 3, 1]; return true`);
  await click("#h-again");
  check("health: a red tech-lead row turns the top red and opens its section, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Not ready yet" && document.getElementById("h-tech").open && !document.getElementById("h-start").disabled && document.getElementById("h-hidden").textContent.includes("Remote session")`, 2000), await hText());
  await ev(`__mock.st.health.result.hidden[0] = ["remote_session", 0, 0]; return true`);
  // Not now: back to Off, nothing started; Esc the same; Off while the page is open closes it.
  const startsBeforeHealth = await calls("start_listening");
  await click("#h-close");
  check("health: Not now closes the page, Off selected, nothing started", !(await visible("#health")) && (await ev(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked")`)) === "true" && (await calls("start_listening")) === startsBeforeHealth);
  await click('[data-mode="songs"]');
  await checkOpen();
  await send("Input.dispatchKeyEvent", { type: "keyDown", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27 });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27 });
  check("health: Esc closes the page, nothing started", await waitFor(`return !document.getElementById("health").checkVisibility() && document.querySelector('[data-mode="off"]').getAttribute("aria-checked") === "true"`, 2000) && (await calls("start_listening")) === startsBeforeHealth);
  await click('[data-mode="songs"]');
  await checkOpen();
  await click('[data-mode="off"]');
  check("health: Off while the page is open closes it, nothing started", await waitFor(`return !document.getElementById("health").checkVisibility()`, 2000) && (await calls("start_listening")) === startsBeforeHealth);
  // The check itself failing: a red top line, one sentence, Start disabled; Check again recovers.
  await ev(`__mock.st.health.error = "no setlist"; return true`);
  await click('[data-mode="songs"]');
  check("health: a failed check is red with one sentence and no Start", await waitFor(`return document.getElementById("health").checkVisibility() && document.getElementById("h-top-line").textContent === "Not ready yet" && document.getElementById("h-start").disabled && document.getElementById("h-rows").innerText.includes("I couldn't run the check. Press Check again.")`, 3000), await hText());
  await ev(`__mock.st.health.error = null; return true`);
  await click("#h-again");
  check("health: Check again recovers", await checkOpen());
  await click("#h-start");
  check("health: Start Songs starts listening", await waitFor(`return __mock.st.running && !document.getElementById("health").checkVisibility()`, 4000));
  await light("amber", "health: listening after Start Songs", /Waiting for a song/);
  await off();
  await light("grey", "health: Off after the page", /Choose Songs/);

  // 13. The Run card (V14; src/run/; ADR-017 § 1 as amended by V14; 44 § 2.1; FA-21, FA-58, FA-61, FA-110): what Simple
  // mode's "Now showing" lines become while Songs is on. The words come from src/run/logic.js and src/health/logic.js
  // (pinned word for word in run_logic.test.mjs and health_logic.test.mjs); the states from scripted events and the
  // mock's three commands (follow, step_manual, confirm_position); a screenshot per state at 420 px and at 200 %;
  // nothing in the window moves; the first line of a slide (FA-21) is the setlist's placeholder text.
  const runSet = { setlist: [
    { title: "Alpha Hymn", slides: [{ id: 0, text: "alpha bravo\ncharlie" }, { id: 1, text: "delta echo" }], sections: [{ kind: "verse", slides: [0] }, { kind: "chorus", slides: [1] }] },
    { title: "Bravo Hymn", slides: [{ id: 2, text: "foxtrot golf" }, { id: 3, text: "hotel india" }, { id: 4, text: "juliet kilo" }], sections: [{ kind: "verse", slides: [0, 1] }, { kind: "chorus", slides: [2] }] },
    { title: "Charlie Hymn", slides: [{ id: 5, text: "lima mike" }] },
  ] };
  const rText = (id) => ev(`return document.getElementById(${JSON.stringify(id)}).textContent`);
  const rShots = async (name) => { await shot(`run-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`run-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const pressed = () => ev(`return document.getElementById("run-hold").getAttribute("aria-pressed")`);
  const cardIs = async (name, want) => {
    const got = { song: await rText("run-song"), badge: await rText("run-badge-word"), now: await rText("run-now-pos"), next: await rText("run-next-pos"), nowLine: await rText("run-now-line"), nextLine: await rText("run-next-line") };
    const bad = Object.keys(want).filter((k) => got[k] !== want[k]);
    check(`run ${name}: ${Object.keys(want).join(", ")}`, bad.length === 0, JSON.stringify(got));
  };
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show" })); return true`);
  await load();
  await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await ev(`const input = document.getElementById("file-input"); const dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify(runSet))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  check("run: the songs are loaded", await waitFor(`return __mock.st.songs && __mock.st.songs.length === 3`, 3000));
  check("run: the card is hidden while Off", !(await visible("#run-card")) && (await visible("#s-song")));
  await songs();
  check("run: the card shows while Songs is on, in place of the Now showing lines", await waitFor(`return document.getElementById("run-card").checkVisibility() && !document.getElementById("s-song").checkVisibility()`, 4000));
  await onlySimple("the Run card");
  await light("amber", "run: before a song, Simple mode's row 10 stands", /Listening\. Waiting for a song/);
  await cardIs("before a song", { song: "No song on screen yet", badge: "voxxa moves it", now: "—", next: "?", nowLine: "", nextLine: "" });
  check("run: before a move the reason line is hidden, HOLD is up, STOP is live, no keys note on an API app", !(await visible("#run-reason")) && (await pressed()) === "false" && !(await ev(`return document.getElementById("run-stop").disabled`)) && !(await visible("#run-keys-note")));
  await rShots("01-waiting");
  await ev(`__mock.goto(2); return true`);
  await light("green", "run: a move by the words", /^Following Bravo Hymn, slide 1 of 3\.$/);
  await cardIs("following", { song: "Song 2 of 3 · Bravo Hymn", badge: "voxxa moves it", now: "V1 · slide 1 of 3", next: "?", nowLine: "foxtrot golf", nextLine: "hotel india" });
  check("run: the reason line, heard the words, seconds ago", /^Last move: heard the words, \d\.\d s ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  check("run: the green chip is dark text on --ok", (await style("#run-badge", "backgroundColor")) === "rgb(34, 197, 94)" && (await style("#run-badge", "color")) === ON_ACCENT, `${await style("#run-badge", "backgroundColor")} ${await style("#run-badge", "color")}`);
  check("run: STOP FOLLOWING is white 20 px bold on --danger", (await style("#run-stop", "backgroundColor")) === DANGER && (await style("#run-stop", "color")) === "rgb(255, 255, 255)" && (await style("#run-stop", "fontSize")) === "20px" && Number(await style("#run-stop", "fontWeight")) >= 700);
  // V14 review: `font: … inherit` named `inherit` as a family, so the whole rule fell away and the hints took the
  // button's size; the longhands hold the record's 14 px.
  check("run: the key hints are 14 px", await ev(`return [...document.querySelectorAll("#run-card kbd")].every((k) => getComputedStyle(k).fontSize === "14px")`), await ev(`return [...document.querySelectorAll("#run-card kbd")].map((k) => getComputedStyle(k).fontSize).join(" ")`));
  check("run: the live controls are at least 44 px tall", await ev(`return ["run-hold", "run-back", "run-next-btn", "run-stop"].every((id) => document.getElementById(id).getBoundingClientRect().height >= 44)`));
  check("run: only STOP paints red while following", JSON.stringify((await reds()).filter((n) => !/\.toast-error/.test(n))) === JSON.stringify(["button#run-stop.run-stop"]), JSON.stringify(await reds()));
  check("run: nothing in Simple mode moves (the constant tier)", (await movingIn("#simple, #simple *")).length === 0, JSON.stringify(await movingIn("#simple, #simple *")));
  check("run: no AI, no shadow, no heard word in the window", !/\bAI\b|shadow|Hearing the|alpha bravo charlie/i.test(await ev(`return document.getElementById("simple").innerText`)));
  // Tab order in DOM order with the ring at every stop (task 2; V19b slice 2 adds the stops before and after the card on the
  // merged DOM): Off → Songs → NOW → HOLD → Back → Next → STOP → Check → Call for help → Advanced.
  await reset();
  await walkIs("Simple mode, Songs on: Off → Songs → NOW → HOLD → Back → Next → STOP → Check → Call for help → Advanced", ["off", "songs", "run-now", "run-hold", "run-back", "run-next-btn", "run-stop", "run-check", "s-help", "s-advanced"]);
  await ev(`document.activeElement.blur(); return true`);
  // The Check link's box (left, top, width, height at 420 × 600): V19b slice 3's .s-link change reaches it (V19B234-02), so the
  // number is recorded here, before and after.
  check("run: the Check link's rect (left top width height)", true, await ev(`const r = document.getElementById("run-check").getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map((n) => Math.round(n * 10) / 10).join(" ")`));
  await rShots("02-following");
  // HOLD: the button, then Space on the page (in place of main.js's start / stop while Songs is on).
  const follows = await calls("follow");
  await click("#run-hold");
  await light("amber", "run: HOLD", /^Holding slide 1 of 3\. Press HOLD again when you want me to move\.$/);
  check("run: HOLD shows pressed, the badge keeps its word on the amber chip, NEXT is ?", (await pressed()) === "true" && (await rText("run-badge-word")) === "voxxa moves it" && (await style("#run-badge", "backgroundColor")) === "rgb(245, 158, 11)" && (await style("#run-badge", "color")) === ON_ACCENT && (await rText("run-next-pos")) === "?");
  await runbook("run: HOLD", null);
  await rShots("03-holding");
  await click("#run-hold");
  await light("green", "run: HOLD again releases", /^Following Bravo Hymn, slide 1 of 3\.$/);
  const [startsBefore, stopsBefore] = [await calls("start_listening"), await calls("stop_listening")];
  await keyOnBody(" ");
  await light("amber", "run: Space on the page is HOLD", /^Holding slide 1 of 3\./);
  await keyOnBody(" ");
  await light("green", "run: Space again releases", /^Following Bravo Hymn/);
  check("run: Space neither started nor stopped listening; four follow calls", (await calls("start_listening")) === startsBefore && (await calls("stop_listening")) === stopsBefore && (await calls("follow")) === follows + 4 && (await ev(`return __mock.st.running`)));
  // Next and Back one re-anchor without demoting (FA-61): the badge stays, the sentence says so, the reason names the press.
  await click("#run-next-btn");
  await light("green", "run: Next", /^Got it\. Following from here\.$/);
  await cardIs("after Next", { badge: "voxxa moves it", now: "V1 · slide 2 of 3", next: "?", nowLine: "hotel india", nextLine: "juliet kilo" });
  check("run: the reason line names the press", /^Last move: you pressed Next, \d\.\d s ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  check("run: Next went through step_manual", await ev(`return __mock.calls.some((c) => c.cmd === "step_manual" && c.args.delta === 1)`));
  await rShots("04-manual-next");
  await click("#run-back");
  await cardIs("after Back one", { badge: "voxxa moves it", now: "V1 · slide 1 of 3" });
  check("run: Back one's reason", /^Last move: you pressed Back, \d\.\d s ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  // A refused step shows the backend's sentence under the buttons and moves nothing.
  await ev(`__mock.st.stepError = "focus your presentation app: Voxxa's own window has the keyboard"; return true`);
  await click("#run-next-btn");
  check("run: a refused step says why and moves nothing", await waitFor(`return document.getElementById("run-refused").checkVisibility() && /focus your presentation app/.test(document.getElementById("run-refused").textContent)`, 2000) && (await rText("run-now-pos")) === "V1 · slide 1 of 3");
  await ev(`__mock.st.stepError = null; return true`);
  // The watchdog's hold (ADR-034 § 3), read from its trace: the amber sentence with its runbook; HOLD is not pressed.
  await ev(`__mock.watchdog(1); return true`);
  await light("amber", "run: the watchdog's hold", /^I'm running slow\. Holding slide 1 of 3 until I catch up\.$/);
  check("run: the watchdog's hold is not the person's HOLD", (await pressed()) === "false");
  await runbook("run: watchdog", "watchdog-tripped");
  await rShots("05-watchdog");
  await ev(`__mock.watchdog(0); return true`);
  await light("green", "run: the watchdog clears", /^Following Bravo Hymn/);
  // V21 (ADR-034 amendment 2): the watchdog names its reason. From the trace: 2 decoder_stall, 1 audio_gap, 4 sound_no_words
  // (3 slow is the row above); the Simple sentence and the Run card carry the same words; the chip stays amber, not the person's HOLD.
  await ev(`__mock.watchdog(1, 2); return true`);
  await light("amber", "run (V21): the watchdog names decoder_stall", /^I can't make out the singing\. Holding slide 1 of 3 until I hear it clearly\.$/);
  check("run (V21): a named watchdog hold is not the person's HOLD, amber chip", (await pressed()) === "false" && (await style("#run-badge", "backgroundColor")) === "rgb(245, 158, 11)");
  await ev(`__mock.watchdog(1, 1); return true`);
  await light("amber", "run (V21): the watchdog names audio_gap", /^I've lost the sound feed\. Holding slide 1 of 3 until it's back\.$/);
  await ev(`__mock.watchdog(1, 4); return true`);
  await light("amber", "run (V21): the watchdog names sound_no_words", /^I'm hearing sound but no singing\. Holding slide 1 of 3 until a song starts\.$/);
  await rShots("05b-watchdog-named");
  await ev(`__mock.watchdog(0, 4); return true`);
  await light("green", "run (V21): the named hold clears", /^Following Bravo Hymn/);
  // The poll is the authority after a reload: get_status.hold_reason 4 with following 1 names the hold with no trace at all.
  await sleep(1600);
  await ev(`__mock.st.following = 1; __mock.st.holdReason = 4; return true`);
  await light("amber", "run (V21): hold_reason from the poll names the hold", /^I can't make out the singing\. Holding slide 1 of 3 until I hear it clearly\.$/);
  await ev(`__mock.st.following = 0; __mock.st.holdReason = 0; return true`);
  await light("green", "run (V21): the poll clears it", /^Following Bravo Hymn/);
  // The follower's line (V11, numbers only): not sure after two windows (hysteresis), lost, the pace reason, a predicted NEXT.
  const follow = (why, certainty, next) => ev(`__mock.emit("trace", { kind: "follow", t: Date.now(), why: ${why}, certainty: ${certainty}${next === undefined ? "" : `, next: ${next}`} }); return true`);
  await follow(1, 1);
  await light("green", "run: one not-sure window changes nothing (hysteresis)", /^Following Bravo Hymn/);
  await follow(1, 1);
  await light("amber", "run: two not-sure windows: the hold", /^Not sure where we are\. Holding slide 1 of 3\. Press Next if the band moved on\.$/);
  check("run: not sure keeps the badge's word on the amber chip", (await rText("run-badge-word")) === "voxxa moves it" && (await style("#run-badge", "backgroundColor")) === "rgb(245, 158, 11)");
  await rShots("06-not-sure");
  await follow(1, 0);
  await follow(1, 0);
  await light("amber", "run: lost", /^I've lost the place\. Holding slide 1 of 3\. Press Next or Back to put me right\.$/);
  await rShots("07-lost");
  await follow(2, 2);
  await follow(2, 2);
  await ev(`__mock.goto(3); return true`);
  await light("green", "run: sure again, a move by pace", /^Following Bravo Hymn, slide 2 of 3\.$/);
  check("run: the pace reason", /^Last move: kept pace \(words unclear\), \d\.\d s ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  await follow(1, 2, 4);
  check("run: NEXT says likely with the follower's prediction, one candidate, with its first line", await waitFor(`return document.getElementById("run-next-pos").textContent === "C · slide 3 of 3 · likely" && document.getElementById("run-next-line").textContent === "juliet kilo"`, 2000), `${await rText("run-next-pos")} | ${await rText("run-next-line")}`);
  await rShots("08-next-likely");
  // STOP FOLLOWING: no confirm; red; You move it; STOP disabled; listening goes on.
  await click("#run-stop");
  await light("red", "run: STOP FOLLOWING", /^Stopped\. You're driving for the rest of the service\. I'll keep listening and logging\.$/);
  check("run: stopped: You move it on the grey chip, NEXT ?, STOP disabled, still listening", (await rText("run-badge-word")) === "You move it" && (await style("#run-badge", "backgroundColor")) === "rgb(21, 29, 30)" && (await rText("run-next-pos")) === "?" && (await ev(`return document.getElementById("run-stop").disabled`)) && (await ev(`return __mock.st.running`)));
  await runbook("run: stopped", "panic-pressed");
  check("run: red is the light and STOP only", JSON.stringify((await reds()).filter((n) => !/\.toast-error/.test(n)).sort()) === JSON.stringify(["button#run-stop.run-stop", "span#s-light.s-light.red"]), JSON.stringify(await reds()));
  await rShots("09-stopped");
  // Off while singing was heard in the last 5 minutes: the confirm, Keep following focused (task 1).
  await click('[data-mode="off"]');
  check("run: Off asks first, with Keep following focused", await waitFor(`return document.getElementById("off-confirm").checkVisibility() && document.getElementById("off-q").textContent === "I heard singing in the last 5 minutes. Turn me off?" && document.activeElement && document.activeElement.id === "off-keep"`, 2000));
  await rShots("10-off-confirm");
  await click("#off-keep");
  check("run: Keep following keeps listening", !(await visible("#off-confirm")) && (await ev(`return __mock.st.running`)));
  await click('[data-mode="off"]');
  await click("#off-go");
  await light("grey", "run: Turn off stops", /Choose Songs/);
  check("run: the card hides when Off", await waitFor(`return !document.getElementById("run-card").checkVisibility() && document.getElementById("s-song").checkVisibility()`, 2000));
  // A keys-only app (Tier B): the keys note under the buttons; an uncertain position asks the Resume card (FA-21 form B).
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true, capabilities: { can_blank: false, can_goto_slide: false, can_query_state: false } }; localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "keystroke", keystroke_profile: "universal" })); return true`);
  await songs();
  check("run: the keys-only note on Presenter", await waitFor(`return document.getElementById("run-keys-note").checkVisibility()`, 4000) && (await rText("run-keys-note")) === "Use the pedal or Stream Deck while Presenter is in front. If you click here, click back into Presenter after.");
  await ev(`__mock.goto(2); return true`);
  await light("green", "run: following on keys", /^Following Bravo Hymn, slide 1 of 3\.$/);
  await rShots("11-keys-only");
  // A key failed part-way (tests/dispatch.rs): voxxa's count (slide 1) trails the conductor's slide (2). The card asks
  // about the counted slide, the one its answer corrects (V14 review, finding 1).
  await ev(`__mock.st.sent = 1; __mock.st.uncertain = true; return true`);
  check("run: an uncertain position: the hold, You move it, the Resume card with the counted slide's first line, nothing focused", await waitFor(`return document.getElementById("resume").checkVisibility() && document.getElementById("resume-line").textContent === "delta echo" && document.getElementById("run-badge-word").textContent === "You move it" && /^Not sure where we are\\. Holding slide 1 of 3\\./.test(document.getElementById("s-sentence").textContent) && (!document.activeElement || document.activeElement.tagName !== "BUTTON")`, 3000), await sentence());
  check("run: the Resume card's words", (await rText("resume-q")) === "Is this line on the screen right now?" && JSON.stringify(await ev(`return [...document.querySelectorAll("#resume button")].map((b) => b.textContent)`)) === JSON.stringify(["Yes", "No, it's behind", "No, it's ahead"]));
  await rShots("12-resume");
  await click("#resume-behind");
  check("run: No, it's behind goes to confirm_position(-1); the card closes; the flag clears; the count moves one back", await waitFor(`return __mock.calls.some((c) => c.cmd === "confirm_position" && c.args.delta === -1) && !document.getElementById("resume").checkVisibility() && !__mock.st.uncertain && __mock.st.sent === 0`, 2000));
  check("run: the Resume card stays closed once answered", !(await visible("#resume")) && (await ev(`return __mock.calls.filter((c) => c.cmd === "confirm_position").length`)) === 1);
  await ev(`__mock.st.sent = undefined; return true`);
  await light("green", "run: confirmed, following again", /^Following Bravo Hymn/);
  check("run: the badge after the confirm", await waitFor(`return document.getElementById("run-badge-word").textContent === "voxxa moves it"`, 2000));
  // The suggestion card between items (ADR-024 § 5): raised by the suggestion event; Not now closes it; Put it live jumps.
  await ev(`__mock.emit("suggestion", { song: 2 }); return true`);
  check("run: the suggestion card, nothing focused", await waitFor(`return document.getElementById("suggest").checkVisibility() && document.getElementById("suggest-q").textContent === "Charlie Hymn is next (song 3 of 3). Put it live?" && (!document.activeElement || document.activeElement.tagName !== "BUTTON")`, 2000));
  await rShots("13-suggestion");
  await click("#suggest-no");
  check("run: Not now closes it", !(await visible("#suggest")));
  await ev(`__mock.emit("suggestion", { song: 2 }); return true`);
  await click("#suggest-yes");
  check("run: Put it live is the song jump", await waitFor(`return __mock.calls.some((c) => c.cmd === "jump_to_song" && c.args.songIndex === 2) && !document.getElementById("suggest").checkVisibility()`, 2000));
  // The Check link opens the health page mid-session: nothing to start, Back returns; the link's dot takes the check's colour.
  const startsAtCheck = await calls("start_listening");
  await click("#run-check");
  check("run: Check opens the page with no Start Songs and a Back link", await waitFor(`return document.getElementById("health").checkVisibility() && !document.getElementById("h-start").checkVisibility() && document.getElementById("h-close").textContent === "Back"`, 4000));
  await click("#h-close");
  check("run: Back closes the page, still listening, nothing started", await waitFor(`return !document.getElementById("health").checkVisibility() && __mock.st.running`, 2000) && (await calls("start_listening")) === startsAtCheck);
  check("run: the Check link's dot shows the last check's colour", await waitFor(`return document.getElementById("run-check-dot").dataset.colour === "amber"`, 2500), await ev(`return document.getElementById("run-check-dot").dataset.colour`));
  await click('[data-mode="off"]');
  await click("#off-go");
  await light("grey", "run: Off after the keys-only run", /Choose Songs/);

  // 14. The stage strip (V14 task 1f; 44 § 2.4; FA-60): voxxa's own stage window at its own size (520 × 480), the three
  // states from the trace and the status, no heard words (the transcription event has no listener), nothing moves,
  // dark text on every chip; screenshots at 520 × 480 and at 200 %.
  await metrics(520, 480, 1);
  await send("Page.navigate", { url: APP + "stage.html" });
  check("stage strip: the page loads", await waitFor(`return !!document.getElementById("stage-strip") && !!window.__mock && __mock.calls.some((c) => c.cmd === "get_status")`, 5000));
  await ev(`__mock.emit("slide-advanced", { slide_index: 3, total_slides: 6, slide_text: "", next_slide_text: "", song_title: "Bravo Hymn" }); return true`);
  // Off (the mock starts Off): You're driving, from get_status (V14 review, finding 6); then Songs on.
  check("stage strip: Off is You're driving", await waitFor(`return document.getElementById("stage-strip").dataset.state === "driving" && document.getElementById("stage-chip").textContent === "✋ You're driving"`, 3000));
  await ev(`__mock.st.running = true; return true`);
  const stripIs = async (name, state, words, fill) => check(`stage strip: ${name}`, await waitFor(`return document.getElementById("stage-strip").dataset.state === ${JSON.stringify(state)} && document.getElementById("stage-chip").textContent === ${JSON.stringify(words)}`, 2000) && (await style("#stage-chip", "backgroundColor")) === fill && (await style("#stage-chip", "color")) === "rgb(4, 6, 7)", `${await rText("stage-chip")} ${await style("#stage-chip", "backgroundColor")} ${await style("#stage-chip", "color")}`);
  await stripIs("following, green", "following", "▶ voxxa following", "rgb(34, 197, 94)");
  check("stage strip: the position is the title and numbers only", (await rText("stage-pos")) === "Bravo Hymn · 4 of 6", await rText("stage-pos"));
  const stageShots = async (name) => { await shot(`stage-520-${name}`); await metrics(260, 240, 2); await sleep(200); await shot(`stage-200pct-${name}`); await metrics(520, 480, 1); await sleep(200); };
  await stageShots("01-following");
  await ev(`__mock.follow(1); return true`);
  await stripIs("HOLD, amber", "holding", "‖ voxxa holding", "rgb(245, 158, 11)");
  await stageShots("02-holding");
  await ev(`__mock.follow(2); return true`);
  await stripIs("released", "following", "▶ voxxa following", "rgb(34, 197, 94)");
  await ev(`__mock.watchdog(1); return true`);
  await stripIs("the watchdog's hold, amber", "holding", "‖ voxxa holding", "rgb(245, 158, 11)");
  await ev(`__mock.watchdog(0); __mock.follow(3, 0); return true`);
  await stripIs("STOP FOLLOWING: You're driving, grey", "driving", "✋ You're driving", "rgb(157, 175, 177)");
  await stageShots("03-driving");
  // The re-arm, then a position that turns uncertain with no trace (a key failed part-way): the poll reaches the strip
  // within 2.5 s (V14 review, finding 6); the minder's confirm clears it; Off is driving again.
  await ev(`__mock.follow(4); return true`);
  await stripIs("re-armed, green", "following", "▶ voxxa following", "rgb(34, 197, 94)");
  await ev(`__mock.st.uncertain = true; return true`);
  check("stage strip: an uncertain position with no trace reaches the strip: You're driving", await waitFor(`return document.getElementById("stage-strip").dataset.state === "driving"`, 3500));
  await ev(`__mock.st.uncertain = false; return true`);
  check("stage strip: the position confirmed: following again", await waitFor(`return document.getElementById("stage-strip").dataset.state === "following"`, 3500));
  await ev(`__mock.st.running = false; return true`);
  check("stage strip: Off mid-page: You're driving", await waitFor(`return document.getElementById("stage-strip").dataset.state === "driving"`, 3500));
  await ev(`__mock.hear(0.5, "alpha bravo charlie"); return true`);
  await sleep(200);
  check("stage strip: heard words never reach the page (FA-60)", !/alpha bravo charlie/.test(await ev(`return document.body.innerText`)));
  check("stage strip: the chip is at least 16 px and never wraps", parseFloat(await style("#stage-chip", "fontSize")) >= 16 && (await style("#stage-chip", "whiteSpace")) === "nowrap", `${await style("#stage-chip", "fontSize")} ${await style("#stage-chip", "whiteSpace")}`);
  check("stage strip: nothing moves (the constant tier)", (await movingIn("*")).length === 0, JSON.stringify(await movingIn("*")));
  check("stage strip: no red on the stage", (await reds()).length === 0, JSON.stringify(await reds()));
  await metrics(420, 600, 1);

  // 15. V19b slice 2 (keyboard and focus order; T-10, T-11's order half; ADR-037): on every shown screen each button, link, summary
  // and role=button has an accessible name with a letter in it (from its text, aria-label or aria-labelledby; a title does not
  // count); the Tab walk per screen lands on the stops in DOM order, the reading order, with the 2 px ring at every stop; the first
  // run and Call for help keep Tab inside their card (Simple mode behind them is inert); Escape is blocked on the first run and
  // closes Call for help and the health page. Screenshots with a stop focused at 420 px and at 200 %, titles only.
  const unnamed = () => ev(`${NAME} const text = (e) => (e.getAttribute("aria-labelledby") || "").split(/\\s+/).filter(Boolean).map((id) => (document.getElementById(id) || {}).textContent || "").join(" ") || e.getAttribute("aria-label") || e.textContent;
    return [...document.querySelectorAll("button, a, summary, [role=button]")].filter((e) => e.checkVisibility() && !/\\p{L}/u.test(text(e))).map(name);`);
  const named = async (screen) => { const u = await unnamed(); check(`names: every control on ${screen} has a name with a letter (T-10)`, u.length === 0, JSON.stringify(u)); };
  const shots2 = async (name) => { await shot(`v19b2-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`v19b2-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const escape = async () => { await send("Input.dispatchKeyEvent", { type: "keyDown", ...esc }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...esc }); };
  const loadSetlist = () => ev(`const input = document.getElementById("file-input"); const dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify(setlist))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await light("grey", "slice 2: ready, grey", /Choose Songs/);
  await named("Simple mode, Off");
  await reset();
  await walkIs("Simple mode, Off: Off → Songs → Call for help → Advanced (Songs + Scripture is disabled; the status is not a stop)", ["off", "songs", "s-help", "s-advanced"]);
  await shots2("01-simple-off");
  await songs();
  await light("amber", "slice 2: listening", /Waiting for a song/);
  await named("Simple mode, Songs on (the Run card)");
  await reset();
  await walk(4); // Off → Songs → NOW → HOLD (the full order is section 13's row)
  await shots2("02-simple-songs-on");
  await ev(`__mock.micLost(); return true`);
  await light("red", "slice 2: mic lost, the red row with What to do", /Can't hear the mic/);
  await reset();
  await walkIs("Simple mode, a red row: Off → Songs → What to do → Call for help → Advanced", ["off", "songs", "s-runbook", "s-help", "s-advanced"]);
  // The first run on a fresh profile (no key of the three steps either, since T-17 resumes at the first unfinished step): Simple
  // mode behind it is inert (2e), so Tab goes round the card: device → Skip → Next → device.
  const freshProfile = () => ev(`for (const k of ["voxxa.firstLaunchDone", "voxxa.audioDevice", "voxxa.presenterForm", "voxxa.lastModel"]) localStorage.removeItem(k); return true`);
  await freshProfile();
  await load();
  check("the first run makes Simple mode inert (V19b slice 2)", (await visible("#firstrun")) && (await ev(`return document.getElementById("simple").inert`)));
  await named("the first run, step 1");
  await reset();
  const fr = (await walk(8)).filter((s) => s !== "body");
  check("Tab order, the first run step 1: device → Skip → Next, then round again; never Simple mode (T-11)", JSON.stringify(fr.slice(0, 3)) === JSON.stringify(["fr-device", "fr-skip", "fr-next"]) && fr.length >= 6 && fr.every((s) => ["fr-device", "fr-skip", "fr-next"].includes(s)), fr.join(" > "));
  await shots2("03-first-run-step-1");
  await escape();
  check("the first run: Escape does not close it (spec § 8)", await visible("#firstrun"));
  await click("#fr-skip");
  check("Skip lets Tab back into Simple mode (V19b slice 2)", !(await visible("#firstrun")) && !(await ev(`return document.getElementById("simple").inert`)));
  // Call for help: the files in order with the words box in its row, Cancel, then Save; Escape closes it.
  await click("#s-help");
  await helpReady(3);
  await reset();
  await walkIs("Call for help: the files in order → the words box → Cancel → Save", ["summary diagnostic-report.json", "summary operator-settings.json", "help-words", "summary words-last-2-minutes.txt", "help-cancel", "help-save"]);
  await escape();
  check("Call for help: Escape closes it (V19b slice 2)", await waitFor(`return !document.getElementById("help").checkVisibility()`, 2000));
  await ev(`__mock.st.help.words = null; return true`); // the shot without the words record: titles and file names only
  await click("#s-help");
  await helpReady(2);
  await reset();
  await walk(3); // Cancel focused
  await shots2("04-help");
  await click("#help-cancel");
  // Advanced: the header links, the tabs, then the shown panel's first stop (Slides with a setlist, Models, Settings, the loader with
  // both details open); the diagnostic modal's controls are named, and Tab leaves the modal after Copy (V19B234-09).
  await load();
  await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await loadSetlist();
  await click("#s-advanced");
  check("Advanced, Slides: the setlist is on screen", await waitFor(`return document.getElementById("slide-view").checkVisibility()`, 3000));
  await named("Advanced, Slides");
  await reset();
  await walkIs("Advanced, Slides: Set-up guide → Simple mode → the tabs → Export", ["s-guide", "s-simple", "home", "models", "settings", "export-setlist-btn"]);
  await shots2("05-advanced-slides");
  await click('.tab[data-tab="models"]');
  await named("Advanced, Models");
  await reset();
  await walkIs("Advanced, Models: … → the first live model button (In use is disabled)", ["s-guide", "s-simple", "home", "models", "settings", "Download"]);
  await click('.tab[data-tab="settings"]');
  await named("Advanced, Settings");
  await reset();
  await walkIs("Advanced, Settings: … → the first field", ["s-guide", "s-simple", "home", "models", "settings", "select-presenter"]);
  await click("#diag-btn");
  await waitFor(`return document.getElementById("diag-overlay").checkVisibility()`);
  await named("the diagnostic modal");
  await ev(`document.getElementById("diag-close").focus(); return true`);
  const dm = (await walk(4)).filter((s) => s !== "body");
  check("the diagnostic modal: Close → the report → Copy, then Tab leaves the modal (no trap; V19B234-09)", JSON.stringify(dm.slice(0, 2)) === JSON.stringify(["diag-text", "diag-copy"]) && dm.length >= 3 && !["diag-close", "diag-text", "diag-copy"].includes(dm[2]), dm.join(" > "));
  await click("#diag-close");
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`); // the loader without its recent list, so the walk is the same on every run
  await load();
  await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await click("#s-advanced");
  await ev(`document.getElementById("hymnary-section").open = document.getElementById("pco-section").open = true; return true`);
  await named("Advanced, the loader with both details open");
  await reset();
  await walkIs("Advanced, the loader: … → Choose files (a button since V19b 4, V19B234-01) → the first summary → its field", ["s-guide", "s-simple", "home", "models", "settings", "file-btn", "summary Or search Hymnary.org for a public-domain hymn", "hymnary-q", "hymnary-search-btn", "summary Or import from Planning Center"]);
  await click("#s-simple");
  // The health page opened by Songs: its focus starts on the page; a red row's What to do, the tech lead's summary, Start Songs,
  // Check again, Not now; the Tab after Not now wraps to the switch under the page (V19B234-07); Escape closes it.
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; __mock.st.health.result.rows = [[3, -70, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]; return true`);
  await click('[data-mode="songs"]');
  check("the health page opens for the walk", await checkOpen());
  await named("the health page");
  await walkIs("the health page: What to do → For the tech lead → Start Songs → Check again → Not now", ["What to do", "summary For the tech lead", "h-start", "h-again", "h-close"]);
  await shots2("06-health");
  const past = (await walk(2)).filter((s) => s !== "body");
  check("the health page: the Tab after Not now wraps to the switch under the page (V19B234-07)", past[0] === "off", past.join(" > "));
  await ev(`document.getElementById("h-close").focus(); return true`); // Escape reaches the page's own listener only from a stop inside it (V19B234-07)
  await escape();
  check("the health page: Escape closes it (V19b slice 2)", await waitFor(`return !document.getElementById("health").checkVisibility()`, 2000));

  // 16. V19b slice 3 (Simple mode, the first run and Call for help; T-03, T-04 and T-15's Simple shares, FA-83 S3 / S4, V19B1-01):
  // every control on the three screens is at least 44 px tall, a checkbox by its label row, except the shared button classes
  // slice 4 grows (.primary-btn, .secondary-btn, .discovered-row; the bridge drops that exception) and the Run card's own
  // (#run-card *); a mouse held down on Call for help and on the Advanced link paints the pressed colour within a frame (rule 16);
  // at 200 % (210 × 300 CSS px) the first-run and help cards scroll inside the window, so Next, Skip, the 20-second test and
  // Cancel pass the click guard; the longest 6-second toast is measured against the status, STOP and HOLD (V19B1-09, slice 4's
  // 4j reads the numbers). Screenshots S-01 … S-03 at 420 px and 200 %, titles and the mock's made-up words only.
  const shots3 = async (name) => { await shot(`v19b3-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`v19b3-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const under44 = () => ev(`${NAME} const row = (e) => (e.type === "checkbox" && e.closest("label")) || e;
    return [...document.querySelectorAll("#simple button, #simple input, #simple select, #simple summary, #firstrun button, #firstrun input, #firstrun select, #help button, #help input, #help summary")]
      .filter((e) => e.checkVisibility() && !e.matches("#run-card *"))
      .map((e) => [name(e), Math.round(row(e).getBoundingClientRect().height)]).filter(([, h]) => h < 44);`);
  // The bridge (V19b 4) dropped the .primary-btn, .secondary-btn, .discovered-row exception slice 3 carried until slice 4's base grew them.
  const tall = async (screen) => { const u = await under44(); check(`44 px: every control on ${screen} is at least 44 px tall, a checkbox by its label row, except #run-card * (T-04)`, u.length === 0, JSON.stringify(u)); };
  const held = async (sel, what, want) => {
    const p = await ev(`const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) }`);
    await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: p.x, y: p.y });
    await send("Input.dispatchMouseEvent", { type: "mousePressed", x: p.x, y: p.y, button: "left", clickCount: 1 });
    await sleep(20); // one frame
    const got = { active: await ev(`return document.querySelector(${JSON.stringify(sel)}).matches(":active")`), fill: await style(sel, "backgroundColor"), ink: await style(sel, "color") };
    check(`pressed: ${what} held down is :active with its pressed colour within a frame (rule 16, override 17)`, got.active && (got.fill === want || got.ink === want), JSON.stringify(got));
  };
  const release = async () => { for (const type of ["mouseMoved", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x: 2, y: 2, button: "left", clickCount: 1 }); }; // released off the button: no click
  const reachable = (sel) => ev(`${SEEN} const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return false; if (!seen(e)) scroll(e); return seen(e);`);
  const clearToasts = async () => { await ev(`document.querySelectorAll(".toast").forEach((t) => t.click()); return true`); await sleep(400); };
  // The longest 6-second toast (the WorshipTools ask, through main.js's Next and a refused step) over Simple mode: its box and
  // whether it crosses the status, STOP or HOLD (numbers for 4j; the row asserts that the toast showed).
  const toastOver = async (when) => {
    await ev(`__mock.st.stepError = "Bring WorshipTools Presenter to the front."; document.getElementById("next-btn").click(); return true`);
    const got = await waitFor(`const t = [...document.querySelectorAll(".toast")].at(-1); if (!t) return false;
      const box = (e) => { if (!e || !e.checkVisibility()) return null; const b = e.getBoundingClientRect(); return [b.left, b.top, b.right, b.bottom].map(Math.round); };
      const hits = (a, b) => !!(a && b) && a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
      const s = box(document.querySelector(".s-status")), stop = box(document.getElementById("run-stop")), hold = box(document.getElementById("run-hold")), toast = box(t);
      return JSON.stringify({ toast, status: s, stop, hold, overStatus: hits(toast, s), overStop: hits(toast, stop), overHold: hits(toast, hold) });`, 2000);
    check(`toast over Simple mode, ${when}: its box against the status, STOP and HOLD (V19B1-09, 4j's measurement)`, !!got, String(got));
    await ev(`__mock.st.stepError = null; return true`);
  };
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await light("grey", "slice 3: ready, grey", /Choose Songs/);
  await tall("Simple mode, Off");
  check("slice 3: the status sentence is 17 px, the links 14 px, nothing in Simple mode under 14 px (T-15)", (await style(".s-status", "fontSize")) === "17px" && (await style("#s-advanced", "fontSize")) === "14px" && (await ev(`return [...document.querySelectorAll("#simple *")].every((e) => parseFloat(getComputedStyle(e).fontSize) >= 14)`)), `${await style(".s-status", "fontSize")} ${await style("#s-advanced", "fontSize")}`);
  await shots3("S-01-off");
  await toastOver("Songs off, 420 × 600");
  await shot("v19b3-420-S-01-toast-off");
  await clearToasts();
  await metrics(210, 300, 2);
  await toastOver("Songs off, 210 × 300");
  await shot("v19b3-200pct-S-01-toast-off");
  await clearToasts();
  await metrics(420, 600, 1);
  await held("#s-help", "Call for help", "rgb(29, 39, 40)"); // --surface-3
  await shot("v19b3-420-S-01-pressed-help");
  await release();
  await held("#s-advanced", "the Advanced link", "rgb(229, 237, 238)"); // --text
  await shot("v19b3-420-S-01-pressed-link");
  await release();
  await songs();
  await light("amber", "slice 3: listening, the Run card", /Waiting for a song/);
  await tall("Simple mode, Songs on");
  check("slice 3: the Check link's rect after the .s-link change (left top width height; V19B234-02)", true, await ev(`const r = document.getElementById("run-check").getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map((n) => Math.round(n * 10) / 10).join(" ")`));
  await shots3("S-01-songs-on-run-card");
  await toastOver("Songs on, 420 × 600");
  await shot("v19b3-420-S-01-toast-on");
  await clearToasts();
  await metrics(210, 300, 2);
  await toastOver("Songs on, 210 × 300");
  await shot("v19b3-200pct-S-01-toast-on");
  await clearToasts();
  await metrics(420, 600, 1);
  await ev(`__mock.micLost(); return true`);
  await light("red", "slice 3: the red row with What to do", /Can't hear the mic/);
  await tall("Simple mode, a red row with What to do");
  await shots3("S-01-red-what-to-do");
  // The first run, every step, at 420 px and at 200 % (two shots at 200 %: the card's top and its actions row); Next at 200 % on
  // steps 1 and 2 and Skip at the end pass the click guard; the 20-second test button is reachable by scrolling the card.
  const frShots = async (name) => { await shot(`v19b3-420-${name}`); await metrics(210, 300, 2); await sleep(200); await ev(`document.querySelector("#firstrun .fr-card").scrollTop = 0; return true`); await shot(`v19b3-200pct-${name}-top`); await ev(`document.querySelector("#firstrun .fr-card").scrollTop = 1e4; return true`); await shot(`v19b3-200pct-${name}-actions`); await metrics(420, 600, 1); await sleep(200); };
  const frStep = (n) => waitFor(`return document.getElementById("fr-step").textContent === "Step ${n} of 4"`, 3000);
  await freshProfile();
  await load();
  await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "localhost", port: 1025, name: "ProPresenter on this computer", source: "localhost" }]; return true`);
  await waitFor(`return document.querySelectorAll("#fr-device option").length === 3`);
  await tall("the first run, step 1");
  // 3f (V19B1-05): the lockup on a light tile above the heading, the first open's device step only; no sentence (override 10).
  check("3f: the lockup tile shows on the first open's device step, on the light tile", (await visible("#fr-lockup")) && (await style("#fr-lockup", "backgroundColor")) === "rgb(229, 237, 238)" && (await ev(`return document.getElementById("fr-lockup").naturalWidth`)) === 480, `${await style("#fr-lockup", "backgroundColor")} ${await ev(`return document.getElementById("fr-lockup").naturalWidth`)}`);
  check("3f: the tile sits above the step line and the heading", await ev(`const t = document.getElementById("fr-lockup").getBoundingClientRect(), s = document.getElementById("fr-step").getBoundingClientRect(); return t.bottom <= s.top`));
  await frShots("S-02-step-1");
  await metrics(210, 300, 2);
  await click("#fr-next");
  check("200 %: Next on step 1 passes the click guard, step 2 shows (T-03)", await frStep(2));
  await metrics(420, 600, 1);
  check("the first run, step 2: the found app", await waitFor(`return !!document.querySelector("#fr-extra .discovered-row")`, 4000));
  check("3f: the tile is gone on step 2", !(await visible("#fr-lockup")));
  await tall("the first run, step 2");
  await frShots("S-02-step-2");
  await click("#fr-extra .discovered-row");
  await metrics(210, 300, 2);
  await click("#fr-next");
  check("200 %: Next on step 2 passes the click guard, step 3 shows (T-03)", await frStep(3));
  await metrics(420, 600, 1);
  await waitFor(`return /Tiny \\(75MB\\)/.test(document.getElementById("fr-msg").textContent)`);
  await tall("the first run, step 3");
  await frShots("S-02-step-3");
  await clickButton("#fr-extra", /^Download$/);
  check("the first run, step 3: the model downloads", await waitFor(`return /ready: Tiny/.test(document.getElementById("fr-msg").textContent)`, 4000));
  await click("#fr-next");
  check("the first run, step 4 asks for songs", await frStep(4) && (await waitFor(`return /Load this Sunday's songs/.test(document.getElementById("fr-msg").textContent)`)));
  await loadSetlist();
  check("the first run, step 4: the 20-second test button", await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000));
  await tall("the first run, step 4");
  await frShots("S-02-step-4");
  await metrics(210, 300, 2);
  check("200 %: the 20-second test button is reachable by scrolling the card (T-03)", await reachable("#fr-extra .primary-btn"));
  check("200 %: the actions row wraps inside the card, Next at the right edge (T-03)", await ev(`const c = document.querySelector("#firstrun .fr-card").getBoundingClientRect(), n = document.getElementById("fr-next").getBoundingClientRect(), b = document.getElementById("fr-back").getBoundingClientRect(); return n.right <= c.right && n.top >= b.bottom`));
  await click("#fr-skip");
  check("200 %: Skip passes the click guard and closes the guide (T-03)", !(await visible("#firstrun")));
  await metrics(420, 600, 1);
  // Call for help: loading, ready with the words box, Save disabled while saving, saved (S3), the e-mail failure (S4), at 420 px and
  // at 200 % (the card and the list each scroll); Cancel at 200 % passes the click guard.
  await ev(`__mock.st.help.previewDelay = 600; return true`);
  await click("#s-help");
  await shot("v19b3-420-S-03-loading");
  check("Call for help: Save waits while the files load", await ev(`return document.getElementById("help-save").disabled && /Getting the files ready/.test(document.getElementById("help-msg").textContent)`));
  await helpReady(3);
  check("review: Call for help's Save sits at the right edge of its actions row, as the first run's Next does", await ev(`const a = document.querySelector("#help .fr-actions").getBoundingClientRect(), s = document.getElementById("help-save").getBoundingClientRect(); return Math.abs(a.right - s.right) < 1`), await ev(`return Math.round(document.querySelector("#help .fr-actions").getBoundingClientRect().right) + " / " + Math.round(document.getElementById("help-save").getBoundingClientRect().right)`));
  await ev(`__mock.st.help.previewDelay = 200; return true`);
  await tall("Call for help, ready");
  await shots3("S-03-ready");
  await ev(`__mock.st.help.writeDelay = 1500; return true`);
  await click("#help-save");
  await sleep(200);
  await shot("v19b3-420-S-03-saving");
  check("Call for help: a save in flight disables Save", await ev(`return document.getElementById("help-save").disabled`));
  check("Call for help: saved, S3 word for word", await waitFor(`return /^Saved .+\\.zip\\. Your e-mail program opens now\\. Type your tech lead's address, drag the file in, and send it\\.$/.test(document.getElementById("help-msg").textContent)`, 4000), await helpMsg());
  await ev(`__mock.st.help.writeDelay = 200; return true`);
  await tall("Call for help, saved");
  await shots3("S-03-saved");
  await click("#help-cancel");
  await ev(`__mock.st.help.openError = "no mail program"; return true`);
  await click("#s-help");
  await helpReady(3);
  await click("#help-save");
  check("Call for help: the e-mail failure, S4 word for word, no error text on the card", await waitFor(`return /^Saved .+\\.zip\\. Its folder is open, but Voxxa couldn't open your e-mail program\\. Send that file to your tech lead yourself\\.$/.test(document.getElementById("help-msg").textContent)`, 4000), await helpMsg());
  await shots3("S-03-email-failed");
  await ev(`__mock.st.help.openError = null; return true`);
  await metrics(210, 300, 2);
  await click("#help-cancel");
  check("200 %: Cancel passes the click guard and closes Call for help (T-03)", !(await helpShown()));
  await metrics(420, 600, 1);
  // T-17 (3e): a relaunch with the device and the app saved and the guide unfinished reopens at step 3 (the first step whose key
  // was never written); Back on steps 2-4 runs the step before again; step 1 has no Back; the Set-up guide link opens at step 1;
  // the step-2 Tab walk is the step's own button → Back → Skip → Next.
  await ev(`localStorage.removeItem("voxxa.firstLaunchDone"); localStorage.removeItem("voxxa.lastModel"); return true`);
  await load();
  check("T-17: a relaunch with the device and the app saved reopens at step 3", (await visible("#firstrun")) && (await frStep(3)) && (await ev(`return localStorage.getItem("voxxa.audioDevice") !== null && localStorage.getItem("voxxa.presenterForm") !== null`)), await ev(`return document.getElementById("fr-step").textContent`));
  check("T-17: step 3 shows Back", await visible("#fr-back"));
  await click("#fr-back");
  check("T-17: Back from step 3 shows step 2, which searches again", (await frStep(2)) && (await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /^Search again$/.test(b.textContent))`, 4000)));
  await reset();
  await walkIs("the first run step 2: the step's button → Back → Skip → Next (T-17)", ["Search again", "fr-back", "fr-skip", "fr-next"]);
  await click("#fr-back");
  check("T-17: Back from step 2 shows step 1, which has no Back", (await frStep(1)) && !(await visible("#fr-back")));
  await click("#fr-skip");
  await click("#s-advanced");
  await click("#s-guide");
  check("T-17: the Set-up guide link opens at step 1 after setup", (await visible("#firstrun")) && (await frStep(1)));
  check("3f: no tile for a returning tech lead (the guide link after setup)", !(await visible("#fr-lockup")));
  await click("#fr-skip");
  await click("#s-simple");

  // 17. V19b slice 4 (Advanced: T-03's header wrap, T-04, T-07, T-13, T-15, V19B1-01, V19B1-06's badge half, V19B1-08; 4j was
  // measured in section 16 and ships nothing): one button base with five looks (pressed by a held mouse, the hover only where a
  // pointer hovers), every Advanced control at least 44 px tall (a slider by its own box or its label row, a checkbox by its label
  // row), the current-slide card's first two lines at 420 × 600 with the controls still on screen, the header wrapping and the
  // badge holding one line at 210 CSS px, nothing a tech lead reads under 14 px but the diagnostic report, the shadow token on the
  // toast and the modal, the Models heading (S7). Screenshots S-04 … S-07 and the button states sheet at 420 px and 200 %, titles
  // and the mock's made-up words only.
  const shots4 = async (name) => { await shot(`v19b4-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`v19b4-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const advUnder44 = () => ev(`${NAME} const row = (e) => { const r = e.getBoundingClientRect().height; if (r >= 44 || !["checkbox", "range"].includes(e.type)) return r;
      const l = e.closest("label") || (e.id && document.querySelector('label[for="' + e.id + '"]')); return l ? Math.max(r, l.getBoundingClientRect().height) : r; };
    return [...document.querySelectorAll("#app button, #app input, #app select, #app textarea, #app summary, #app a, #diag-overlay button, #diag-overlay textarea")]
      .filter((e) => e.checkVisibility()).map((e) => [name(e), Math.round(row(e))]).filter(([, h]) => h < 44);`);
  const advTall = async (screen) => { const u = await advUnder44(); check(`44 px: every control on ${screen} is at least 44 px tall, a slider or a checkbox by its label row where its own box is not (T-04)`, u.length === 0, JSON.stringify(u)); };
  const smallText = () => ev(`${NAME} return [...document.querySelectorAll("#app *, #diag-overlay *")].filter((e) => e.checkVisibility() && parseFloat(getComputedStyle(e).fontSize) < 14).map((e) => name(e) + " " + getComputedStyle(e).fontSize);`);
  const hoverAt = async (sel) => { const p = await ev(`const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) }`); await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: p.x, y: p.y }); await sleep(20); };
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`);
  await load();
  await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await loadSetlist();
  await click("#s-advanced");
  check("slice 4: the setlist is on the Slides tab", await waitFor(`return document.getElementById("slide-view").checkVisibility()`, 3000));
  await ev(`__mock.emit("song-detection", { rows: [{ song_title: "Alpha Hymn", probability: 0.7 }] }); return true`);
  await waitFor(`return document.getElementById("detect-section").checkVisibility()`);
  // T-07 (4e): the current card keeps room for two lines of its 18 px text; the meter and detection rows shrink first, so the
  // controls under them stay inside the 600 px window.
  const slide = await ev(`const r = (sel) => document.querySelector(sel).getBoundingClientRect(); const c = r("#current-slide"), t = r("#current-slide-text");
    return { card: Math.round(c.height), textTop: Math.round(t.top - c.top), firstLineIn: t.top + 27 <= c.bottom, listenBottom: Math.round(r("#listen-btn").bottom), nextBottom: Math.round(r("#next-btn").bottom), blankBottom: Math.round(r("#blank-btn").bottom), helpBottom: Math.round(r("#help-btn").bottom), heard: Math.round(r(".heard-section").height), detect: Math.round(r("#detect-section").height) }`);
  check("T-07: at 420 × 600 the current card is at least 105 px with its first line inside it, and every control stays on screen", slide.card >= 105 && slide.textTop >= 0 && slide.firstLineIn && slide.listenBottom <= 600 && slide.nextBottom <= 600 && slide.blankBottom <= 600 && slide.helpBottom <= 600, JSON.stringify(slide));
  const strip = await ev(`const s = document.getElementById("song-strip").getBoundingClientRect(), c = [...document.querySelectorAll("#song-strip .song-chip")];
    return { strip: Math.round(s.height), chips: c.length, whole: c.every((e) => { const r = e.getBoundingClientRect(); return r.top >= s.top - 0.5 && r.bottom <= s.bottom + 0.5; }) }`);
  check("review: at 420 × 600 with detection shown the song strip shows every chip whole (the strip never shrinks under its 44 px chips)", strip.chips === 3 && strip.whole, JSON.stringify(strip));
  await advTall("Advanced, Slides");
  const smallSlides = await smallText();
  check("4f (T-15): nothing on the Slides tab is under 14 px", smallSlides.length === 0, JSON.stringify(smallSlides));
  await shots4("S-04-slides");
  // 4a / 4b on the Slides tab: Listen rests as the outline pill, hovers to surface-2, presses to surface-3; the song chips and
  // Export are 44 px boxes in the same rows as before.
  check("4a: Listen rests as the outline pill (accent border and text on the surface)", (await style("#listen-btn", "borderTopColor")) === ACCENT && (await style("#listen-btn", "color")) === ACCENT && (await style("#listen-btn", "backgroundColor")) === "rgb(15, 21, 22)" && (await style("#listen-btn", "minHeight")) === "44px", `${await style("#listen-btn", "borderTopColor")} ${await style("#listen-btn", "backgroundColor")}`);
  await hoverAt("#listen-btn");
  check("4b: the Listen hover lifts to surface-2 and never paints the accent (hover: hover)", (await style("#listen-btn", "backgroundColor")) === "rgb(21, 29, 30)" && (await style("#listen-btn", "color")) === ACCENT, await style("#listen-btn", "backgroundColor"));
  await held("#listen-btn", "Listen (the outline pill)", "rgb(29, 39, 40)");
  await shot("v19b4-420-states-pressed-listen");
  await release();
  check("4d: Export and the song chips are 44 px boxes", await ev(`return document.getElementById("export-setlist-btn").getBoundingClientRect().height >= 44 && [...document.querySelectorAll("#song-strip .song-chip")].every((c) => c.getBoundingClientRect().height >= 44)`));
  // 4c: the badge in its longest state and the header at 210 CSS px: the links wrap under the name and the badge, the badge holds
  // one line; the width of the longest state is reported (V19B1-02 stays open with the founder's cell).
  await click("#listen-btn");
  check("slice 4: listening from Advanced", await waitFor(`return __mock.st.running`, 3000));
  await held("#listen-btn", "Listen while listening", "rgb(29, 39, 40)");
  check("review: the pressed Listen keeps a readable label while listening (--text on surface-3)", (await style("#listen-btn", "color")) === "rgb(229, 237, 238)", await style("#listen-btn", "color"));
  await release();
  await ev(`__mock.machine("blank_hold", true); return true`);
  check("4c: the badge's longest state", await waitFor(`return document.getElementById("status-badge").textContent === "Blank (no match) · BLANK"`, 2000), await ev(`return document.getElementById("status-badge").textContent`));
  await metrics(210, 300, 2);
  await sleep(200);
  const header = await ev(`const h = document.querySelector("#app .header"), b = document.getElementById("status-badge").getBoundingClientRect(), g = document.getElementById("s-guide").getBoundingClientRect();
    return { scroll: h.scrollWidth, client: h.clientWidth, badgeWidth: Math.round(b.width), badgeLines: Math.round(b.height / 20), linksUnder: g.top >= b.bottom - 1, nowrap: getComputedStyle(document.getElementById("status-badge")).whiteSpace }`);
  check("4c: at 210 CSS px the links wrap under the badge and the badge holds one line (its width reported for V19B1-02)", header.linksUnder && header.badgeLines === 1 && header.nowrap === "nowrap", JSON.stringify(header));
  await shot("v19b4-200pct-S-04-header-longest-badge");
  const wide = await ev(`const sec = document.querySelector(".slide-section"), tabs = document.querySelector(".tabs"), n = document.getElementById("next-btn").getBoundingClientRect(), s = document.querySelector('.tab[data-tab="settings"]').getBoundingClientRect();
    return { section: sec.scrollWidth - sec.clientWidth, tabs: tabs.scrollWidth - tabs.clientWidth, nextRight: Math.round(n.right), nextWidth: Math.round(n.width), settingsRight: Math.round(s.right) }`);
  check("review: at 210 CSS px the tabs and the Slides controls wrap: no sideways overflow, Settings and Next inside the window, Next keeps 44 px (T-03)", wide.section <= 0 && wide.tabs <= 0 && wide.nextRight <= 210 && wide.settingsRight <= 210 && wide.nextWidth >= 44, JSON.stringify(wide));
  await click("#s-simple");
  check("200 %: Simple mode passes the click guard in the wrapped header (T-03)", await visible("#simple"));
  await click("#s-advanced");
  await click("#s-guide");
  check("200 %: Set-up guide passes the click guard in the wrapped header (T-03)", await visible("#firstrun"));
  await click("#fr-skip");
  await ev(`__mock.machine("listening", false); return true`);
  await sleep(100);
  const headerListening = await ev(`const h = document.querySelector("#app .header"); return { scroll: h.scrollWidth, client: h.clientWidth }`);
  check("4c: at 210 CSS px the header with the Listening badge has no horizontal overflow", headerListening.scroll <= headerListening.client, JSON.stringify(headerListening));
  await metrics(420, 600, 1);
  await click("#listen-btn");
  await waitFor(`return !__mock.st.running`, 3000);
  // Models (S-06): the download button idle, downloading with its bar, and the downloaded model's In use at full opacity.
  await click('.tab[data-tab="models"]');
  await advTall("Advanced, Models");
  check("4a: the In use button keeps its green outline at full opacity (no shared :disabled)", (await style(".download-btn.downloaded", "opacity")) === "1" && (await style(".download-btn.downloaded", "borderTopColor")) === "rgb(34, 197, 94)" && (await ev(`return document.querySelector(".download-btn.downloaded").disabled`)));
  await held("#model-list .download-btn:not(.downloaded)", "a model's Download button", "rgb(29, 39, 40)");
  check("review: a pressed Download keeps a readable label under the pointer (--text on surface-3, never the hover's dark ink)", (await style("#model-list .download-btn:not(.downloaded)", "color")) === "rgb(229, 237, 238)", await style("#model-list .download-btn:not(.downloaded)", "color"));
  await shot("v19b4-420-states-pressed-download");
  await release();
  await shots4("S-06-models-idle");
  await clickButton("#model-list", /^Download$/);
  await sleep(150);
  await shot("v19b4-420-S-06-models-downloading");
  check("S-06: the download shows its bar", await ev(`return [...document.querySelectorAll("#model-list .progress-bar")].some((b) => b.checkVisibility())`));
  await waitFor(`return __mock.models.filter((m) => m.downloaded).length === 2`, 3000);
  await sleep(300);
  await shots4("S-06-models-downloaded");
  // Settings (S-05) and the button states sheet: default, hover (a pointer), pressed (held), disabled, per look.
  await click('.tab[data-tab="settings"]');
  await advTall("Advanced, Settings");
  const smallSettings = await smallText();
  check("4f (T-15): nothing on the Settings tab is under 14 px", smallSettings.length === 0, JSON.stringify(smallSettings));
  check("4d: the sliders and the checkbox rows are 44 px targets", await ev(`const h = (id) => document.getElementById(id).getBoundingClientRect().height; return h("input-threshold") >= 44 && h("smart-silence") >= 44 && document.getElementById("toggle-vad").closest("label").getBoundingClientRect().height >= 44 && document.getElementById("http-api-toggle").closest("label").getBoundingClientRect().height >= 44`));
  await shots4("S-05-settings");
  check("4a: the primary and secondary looks (Connect, Auto-detect)", (await style("#connect-presenter-btn", "backgroundColor")) === ACCENT && (await style("#connect-presenter-btn", "color")) === ON_ACCENT && (await style("#discover-btn", "backgroundColor")) === "rgb(21, 29, 30)" && (await style("#discover-btn", "borderTopColor")) === "rgba(255, 255, 255, 0.4)" && (await style("#connect-presenter-btn", "minHeight")) === "44px");
  await hoverAt("#discover-btn");
  check("4b: the secondary hover is one surface up (hover: hover)", (await style("#discover-btn", "backgroundColor")) === "rgb(29, 39, 40)", await style("#discover-btn", "backgroundColor"));
  await shot("v19b4-420-states-hover-secondary");
  await held("#connect-presenter-btn", "Connect (primary)", "rgb(6, 173, 178)"); // --accent-hover
  await shot("v19b4-420-states-pressed-primary");
  await release();
  await held("#discover-btn", "Auto-detect (secondary)", "rgb(29, 39, 40)");
  await shot("v19b4-420-states-pressed-secondary");
  await release();
  await ev(`document.getElementById("discover-btn").disabled = true; document.getElementById("connect-presenter-btn").disabled = true; return true`);
  check("4a: a disabled primary or secondary dims to 0.5", (await style("#discover-btn", "opacity")) === "0.5" && (await style("#connect-presenter-btn", "opacity")) === "0.5");
  await shot("v19b4-420-states-disabled");
  await ev(`document.getElementById("discover-btn").disabled = false; document.getElementById("connect-presenter-btn").disabled = false; return true`);
  check("4b: no transition on any button (press and hover are instant colour changes)", (await movingIn("#app button")).length === 0, JSON.stringify(await movingIn("#app button")));
  // The diagnostic modal (S-07): Close at 44 × 44, the report's monospace at 11 px as the one kept size, the modal's shadow token.
  await click("#diag-btn");
  await waitFor(`return document.getElementById("diag-overlay").checkVisibility()`);
  await advTall("the diagnostic modal");
  const smallModal = (await smallText()).filter((n) => !/^textarea#diag-text/.test(n));
  check("4f (T-15): in the modal only the diagnostic report is under 14 px (11 px, kept on purpose)", smallModal.length === 0 && (await style("#diag-text", "fontSize")) === "11px", JSON.stringify(smallModal));
  check("4i: the modal card carries --shadow-overlay; 4d: Close is 44 × 44", (await style(".modal-card", "boxShadow")).includes("rgba(8, 13, 14, 0.5)") && (await ev(`const r = document.getElementById("diag-close").getBoundingClientRect(); return r.width >= 44 && r.height >= 44`)), await style(".modal-card", "boxShadow"));
  await shots4("S-07-diag-modal");
  await click("#diag-close");
  // The loader (S-07): the file picker is a button with a name and a Tab stop (4h, V19B234-01), Hymnary and Planning Center open.
  await load();
  await click("#s-advanced");
  await ev(`document.getElementById("hymnary-section").open = document.getElementById("pco-section").open = true; return true`);
  check("4h: Choose files is a button (not a label) with a name, and the file input sits beside it, hidden", await ev(`const b = document.getElementById("file-btn"); return !!b && b.tagName === "BUTTON" && b.textContent.trim() === "Choose files" && b.nextElementSibling === document.getElementById("file-input") && document.getElementById("file-input").hidden`));
  check("4h: the file picker's button opens the native picker through the input (click counted, never pressed here)", await ev(`let n = 0; const i = document.getElementById("file-input"); const orig = i.click; i.click = () => { n += 1; }; document.getElementById("file-btn").click(); i.click = orig; return n === 1`));
  await advTall("Advanced, the loader with both details open");
  await held("#file-btn", "Choose files (the file look)", "rgb(6, 173, 178)");
  await shot("v19b4-420-states-pressed-file");
  await release();
  await shots4("S-07-loader");
  check("4k: the Models heading reads Voice models (FA-83 S7)", (await ev(`return document.querySelector("#section-models h2").textContent`)) === "Voice models");
  // The toast (4i, 4f): --shadow-overlay in place of the raw black shadow, body size; 44 px tall (it takes a click).
  await ev(`__mock.st.stepError = "Bring WorshipTools Presenter to the front."; document.getElementById("next-btn").click(); return true`);
  check("4i: the toast carries --shadow-overlay at body size and 44 px", await waitFor(`const t = document.querySelector(".toast"); return !!t && getComputedStyle(t).boxShadow.includes("rgba(8, 13, 14, 0.5)") && getComputedStyle(t).fontSize === "16px" && t.getBoundingClientRect().height >= 44`, 2000));
  await ev(`__mock.st.stepError = null; return true`);
  await clearToasts();
  await click("#s-simple");

  // 18. V22: the Planning Center pair saved once (voxxa.pcoForm, restored at launch, Forget clears it), today's set at launch
  // (with FreeShow saved, load_setlist with no JSON once the reconnect settles; nothing sent), and Songs' re-sliced set (the
  // set-refreshed event) taken by the window as a load. Placeholder titles, words and keys only.
  const formBefore = await ev(`return localStorage.getItem("voxxa.presenterForm")`);
  await load();
  await click("#s-advanced");
  await ev(`document.getElementById("pco-section").open = true; return true`);
  check("V22: no pair saved, no Forget link", !(await visible("#pco-forget")));
  await ev(`document.getElementById("pco-app-id").value = "app-placeholder"; document.getElementById("pco-secret").value = "secret-placeholder"; return true`);
  await click("#pco-connect-btn");
  check("V22: a pair that connects is saved once", await waitFor(`const f = JSON.parse(localStorage.getItem("voxxa.pcoForm") || "null"); return !!f && f.appId === "app-placeholder" && f.secret === "secret-placeholder"`, 2000));
  check("V22: the Forget link shows once a pair is saved", await visible("#pco-forget"));
  await load();
  await click("#s-advanced");
  await ev(`document.getElementById("pco-section").open = true; return true`);
  check("V22: the saved pair is back after a restart", (await ev(`return document.getElementById("pco-app-id").value + "/" + document.getElementById("pco-secret").value`)) === "app-placeholder/secret-placeholder" && (await visible("#pco-forget")));
  await advTall("Advanced, the loader with a saved Planning Center pair");
  await ev(`document.getElementById("pco-forget").scrollIntoView({ block: "center" }); return true`);
  await shot("v22-pco-saved");
  await click("#pco-forget");
  check("V22: Forget clears the saved pair and the fields", (await ev(`return localStorage.getItem("voxxa.pcoForm") === null && document.getElementById("pco-app-id").value === "" && document.getElementById("pco-secret").value === ""`)) && !(await visible("#pco-forget")));
  const today = [{ title: "Delta Hymn", slides: [{ id: 0, text: "mike november" }, { id: 1, text: "oscar papa" }] }, { title: "Echo Hymn", slides: [{ id: 2, text: "quebec romeo" }] }];
  const seed = (songs, form) => ev(`localStorage.setItem("__mock.today", ${JSON.stringify(JSON.stringify(songs))}); localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(JSON.stringify(form))}); return true`);
  const loaded = `!document.getElementById("slide-view").hidden && document.getElementById("setlist-loader").hidden`;
  await seed(today, { kind: "free_show" });
  await load();
  check("V22: with FreeShow saved, today's set is asked for (no JSON) after the reconnect settles", await waitFor(`const c = __mock.calls.map((x) => x.cmd), r = c.indexOf("connect_presenter"), l = c.indexOf("load_setlist"); return r >= 0 && l > r && __mock.calls[l].args.setlistJson === undefined`, 3000),
    await ev(`return __mock.calls.map((c) => c.cmd).join(",")`));
  check("V22: the window takes today's songs as a load, and nothing is sent", (await waitFor(`return ${loaded} && __mock.st.songs.length === 2`, 2000)) && !(await ev(`return __mock.calls.some((c) => ["step_manual", "jump_to_song", "blank_manual", "start_listening"].includes(c.cmd))`)));
  await click("#s-advanced");
  await shot("v22-todays-set-at-launch");
  await click("#s-simple");
  await seed([], { kind: "free_show" });
  await load();
  check("V22: no set built today: nothing loads and the loader stays", (await waitFor(`return __mock.calls.some((c) => c.cmd === "load_setlist")`, 3000)) && (await ev(`return __mock.st.songs === null && document.getElementById("slide-view").hidden`)));
  await seed(today, { kind: "keystroke", keystroke_profile: "worship_tools_presenter" });
  await load();
  await sleep(500);
  check("V22: with another app saved, no set is read at launch", (await ev(`return __mock.calls.filter((c) => c.cmd === "load_setlist").length`)) === 0);
  await ev(`__mock.emit("set-refreshed", ${JSON.stringify(today)}); return true`);
  check("V22: Songs' re-sliced set (set-refreshed) reaches the window as a load", await waitFor(`return ${loaded}`, 2000));
  await ev(`localStorage.removeItem("__mock.today"); ${formBefore === null ? 'localStorage.removeItem("voxxa.presenterForm")' : `localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(formBefore)})`}; return true`);
  await load();

  // 19. T-33: the top-right flags (src/flags/; API-37; spec § 6, TS-33-3 to TS-33-8), raised through the mock's `flag`
  // event. Placeholder words only: flags.rs owns the real ones, and TS-33-1 holds them to their lengths.
  // The window is in front, as the operator's is when they press a flag: the flags move focus only while it is.
  await send("Emulation.setFocusEmulationEnabled", { enabled: true });
  check("flags: the page has focus", await ev(`return document.hasFocus()`));
  const F = {
    lost: { kind: "presenter_lost", cause: "frozen", text: "Lost alpha. Bravo charlie.", detail: "Delta echo foxtrot." },
    back: { kind: "presenter_back", text: "Golf is back.", detail: "Hotel india.", action: "listen" },
    manual: { kind: "manual", cause: "stop", text: "Manual: juliet kilo.", detail: "Lima mike.", action: "listen" },
    audio: { kind: "audio_input_changed", text: "Audio november.", detail: "Oscar papa.", action: "open_check" },
    ready: { kind: "gate_verdict", cause: "ready", text: "Quebec romeo.", detail: "Sierra." },
    notReady: { kind: "gate_verdict", cause: "not_ready", text: "Tango uniform.", detail: "Victor.", action: "open_check" },
  };
  const raise = (f) => ev(`__mock.emit("flag", ${JSON.stringify(f)}); return true`);
  const flagCount = () => ev(`return [...document.querySelectorAll("#flags .flag:not(.leaving)")].filter((f) => f.checkVisibility()).length`);
  const SHOWN = `[...document.querySelectorAll("#flags .flag:not(.leaving), #flags .flag-more")].filter((f) => f.checkVisibility())`;
  const shownNow = () => ev(`return ${SHOWN}.map((e) => e.className + " " + Math.round(e.getBoundingClientRect().top) + "+" + Math.round(e.getBoundingClientRect().height) + "px: " + e.textContent.slice(0, 24)).join(" | ")`);
  const dismissAll = async () => { await ev(`for (const x of document.querySelectorAll("#flags .flag-x")) x.click(); return true`); await waitFor(`return !document.querySelector("#flags .flag")`, 1000); };
  // Where every shown flag, and the bar, sits: 16 px from the right edge (as #app), 8 px under the visible page's lowest
  // anchor, over none of its controls (the anchors, the control rows, the header's badge and links).
  const COVERS = "#status-badge, .header .s-back, [data-flag-anchor], [data-flag-floor]";
  const placed = () => ev(`const r = (e) => e.getBoundingClientRect(), hit = (a, b) => a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5;
    const fs = ${SHOWN}; if (!fs.length) return "no flag shown";
    const out = [], low = Math.max(-Infinity, ...[...document.querySelectorAll("[data-flag-anchor]")].filter((e) => e.getClientRects().length).map((e) => r(e).bottom));
    for (const f of fs) { const b = r(f);
      if (Math.abs(innerWidth - b.right - 16) > 1) out.push("right edge " + (innerWidth - b.right));
      if (b.top < low + 7.5) out.push("above the anchor");
      if (b.bottom > innerHeight + 0.5) out.push("past the window");
      for (const e of document.querySelectorAll(${JSON.stringify(COVERS)})) if (e.checkVisibility() && hit(b, r(e))) out.push("covers " + (e.id || e.className)); }
    return out.join("; ") || "ok";`);
  const flagsOn = async (page) => { await raise(F.lost); await waitFor(`return ${SHOWN}.length`, 2000); await sleep(250);
    const at = await placed(); check(`flags (TS-33-3): ${page}: at the right edge, under the anchor, over no control`, at === "ok", at); await shot(`t33-${page.replace(/\W+/g, "-")}`);
    await dismissAll(); };
  // The control rows stay pressable: each button scrolled into view is the element under its centre and under the points a tenth
  // in from either end, never a flag or the bar; and the layer ends inside the window. A button the page cannot
  // bring into view is listed, not failed.
  const clear = async (sel) => {
    const out = [], away = [], n = await ev(`return document.querySelectorAll(${JSON.stringify(sel)}).length`);
    for (let i = 0; i < n; i++) {
      const b = `document.querySelectorAll(${JSON.stringify(sel)})[${i}]`;
      await ev(`${b}.scrollIntoView({ block: "nearest" }); return true`);
      await sleep(250); // the layer re-places on the next frame after a scroll
      const r = await ev(`const b = ${b}; if (!b.checkVisibility()) return ""; const r = b.getBoundingClientRect(), y = (r.top + r.bottom) / 2;
        if (y < 0 || y > innerHeight) return "away:" + (b.id || b.textContent);
        return [0.1, 0.5, 0.9].every((f) => b.contains(document.elementFromPoint(r.left + f * r.width, y))) ? "" : "covered: " + (b.id || b.textContent);`);
      (r.startsWith("away:") ? away : out).push(r);
    }
    out.push(await ev(`return document.getElementById("flags").getBoundingClientRect().bottom > innerHeight + 0.5 ? "past the window" : ""`));
    return (out.filter(Boolean).join("; ") || "ok") + (away.length ? ` (out of the page's reach: ${away.join(", ")})` : "");
  };
  const RUN_ROW = "#run-hold, #run-back, #run-next-btn, #run-stop", HOME_ROW = "#prev-btn, #listen-btn, #next-btn, #blank-btn";
  // Every button of a page's control rows and anchors (the re-check's floors on every action row): with three flags up,
  // each one takes a press.
  const ROWS = "button[data-flag-floor], [data-flag-floor] button, [data-flag-floor] summary, [data-flag-anchor] button";
  const rowsOn = async (page, sel = ROWS) => {
    for (const f of [F.lost, F.manual, F.audio]) await raise(f);
    await sleep(300);
    const at = await clear(sel); check(`flags: ${page}: three flags up, every button of its control rows takes a press`, at.startsWith("ok"), at);
    await dismissAll(); };
  const winCalls = () => ev(`return __mock.calls.filter((c) => /plugin:window|focus|unminimi|attention|always_on_top/i.test(c.cmd)).length`);
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show" })); return true`);
  await load();
  await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await ev(`const input = document.getElementById("file-input"); const dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify(runSet))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  check("flags: the songs are loaded", await waitFor(`return __mock.st.songs && __mock.st.songs.length === 3`, 3000));
  // Each page's own controls are named too, so a row that lost its attribute is still pressed.
  const TAB_ROWS = { home: "#export-setlist-btn, #song-strip button, .controls button", models: "#model-list button", settings: "#connect-presenter-btn, #discover-btn, #diag-btn" };
  await flagsOn("Simple mode");
  await rowsOn("Simple mode", `${ROWS}, .s-switch button, #s-help, #s-advanced`);
  await click("#s-advanced");
  for (const tab of ["home", "models", "settings"]) { await click(`.tab[data-tab="${tab}"]`); await flagsOn(`Advanced, the ${tab} tab`); await rowsOn(`Advanced, the ${tab} tab`, `${ROWS}, ${TAB_ROWS[tab]}`); }
  await click('.tab[data-tab="home"]');
  // A page that changes under the flags with no scroll and no new flag (a tab switch) re-places them on the 500 ms tick.
  for (const f of [F.lost, F.manual, F.audio]) await raise(f);
  await sleep(300);
  await ev(`document.querySelector('.tab[data-tab="models"]').click(); return true`);
  let moved = await placed();
  for (let t = 0; t < 8 && moved !== "ok"; t++) { await sleep(150); moved = await placed(); }
  check("flags: a tab switch with no scroll re-places the flags within a tick, over no control", moved === "ok", moved);
  await ev(`document.querySelector('.tab[data-tab="home"]').click(); return true`);
  await sleep(600);
  await dismissAll();
  await click("#s-simple");
  // Red Sound and Slides-app rows, so the check page has rows with a What to do button; then back to the check as it was.
  const healthWas = await ev(`return JSON.stringify(__mock.st.health.result)`);
  await ev(`__mock.st.health.result.rows = [[3, -70, 0], [3, 0, 0], [0, 5, 0], [2, 0, 0], [0, 0, 0], [3, 0, 0]]; return true`);
  await click('[data-mode="songs"]');
  check("flags: the check page opens, its Sound and Slides-app rows red with What to do", await waitFor(`return document.getElementById("health").checkVisibility() && document.querySelectorAll("#h-rows .h-link").length === 2`, 4000));
  await flagsOn("the check page");
  await rowsOn("the check page", "#health button[data-flag-floor], #health [data-flag-floor] button, #h-start, #h-again, #h-close, #h-rows button"); // the page covers Simple mode's own rows
  await ev(`__mock.st.health.result = ${healthWas}; return true`);
  await click("#h-again");
  check("flags: the check page, green again", await waitFor(`return !document.getElementById("h-start").disabled`, 2000));
  await click("#h-start");
  check("flags: Start Songs starts listening", await waitFor(`return __mock.st.running && document.getElementById("run-card").checkVisibility()`, 4000));
  await flagsOn("the Run card");
  await rowsOn("the Run card", `${ROWS}, ${RUN_ROW}, #run-check`);
  await ev(`__mock.emit("suggestion", { song: 2 }); return true`);
  check("flags: the Run overlay (the suggestion card) shows", await waitFor(`return document.getElementById("suggest").checkVisibility()`, 2000));
  await flagsOn("the Run overlay");
  await rowsOn("the Run overlay", "#suggest .card-buttons button");
  for (const f of [F.lost, F.manual, F.audio]) await raise(f);
  await metrics(210, 300, 2);
  await sleep(300);
  const sug = await clear("#suggest .card-buttons button");
  check("flags: the Run overlay at 200 %: three flags up, its buttons take a press", sug.startsWith("ok"), sug);
  await metrics(420, 600, 1);
  await sleep(300); // a small window draws one flag; back at 420 × 600 the other two get their elements on the resize
  await dismissAll();
  check("flags: every flag dismissed", await ev(`return !document.querySelector("#flags .flag")`));
  await click("#suggest-no");
  // The layer reads the page's layout at most once a frame, however many scrolls arrive in it.
  const reads = await ev(`await new Promise(requestAnimationFrame); let n = 0; const g = Element.prototype.getBoundingClientRect;
    Element.prototype.getBoundingClientRect = function () { if (this.matches("[data-flag-anchor]")) n += 1; return g.call(this); };
    for (let i = 0; i < 10; i++) dispatchEvent(new Event("scroll")); await new Promise(requestAnimationFrame); await new Promise(requestAnimationFrame);
    Element.prototype.getBoundingClientRect = g; return n;`);
  check("flags: ten scrolls in one frame make one read of the page's layout (two at most, with the 500 ms tick)", reads >= 1 && reads <= 2, `${reads} reads of the anchor`);

  // TS-33-4: no flag takes focus or calls a window API. TS-33-5: each is read once, assertive for a lost app and a
  // verdict that is not ready, polite for the rest; the same flag twice is not read again.
  await ev(`document.getElementById("run-now").focus(); return true`);
  const winBefore = await winCalls();
  for (const name of ["lost", "back", "manual", "ready", "audio", "notReady"]) { // the ready one before audio: it clears it
    const f = F[name];
    await raise(f);
    await sleep(150);
    const loud = name === "lost" || name === "notReady";
    check(`flags (TS-33-4): ${name} leaves focus where it was`, await ev(`return document.activeElement === document.getElementById("run-now")`));
    const said = await ev(`return document.querySelector('#flags [role="${loud ? "alert" : "status"}"]').textContent`);
    check(`flags (TS-33-5): ${name} is read once, ${loud ? "assertive" : "polite"}`, said === `${f.text} ${f.detail}`, said);
  }
  check("flags (TS-33-4): no window API was called", (await winCalls()) === winBefore);
  await ev(`document.querySelector('#flags [role="alert"]').textContent = ""; return true`);
  await raise(F.notReady);
  await sleep(150);
  check("flags (TS-33-5): the same flag twice is not read again", (await ev(`return document.querySelector('#flags [role="alert"]').textContent`)) === "");
  // lost, then back in its place; manual; ready, then not_ready in its place; audio newest: four, newest first. Three are
  // in the view; as many as fit above the Run card's buttons show, the rest go under "+N more".
  const FLAGS = `[...document.querySelectorAll("#flags .flag:not(.leaving)")].filter((f) => f.checkVisibility())`;
  // focus() calls on the flags and the anchors (founder review 2: only an operator's own act moves focus, never to an anchor).
  const countFocus = () => ev(`if (!window.__fc) { const f = HTMLElement.prototype.focus; window.__fc = { n: 0 };
      HTMLElement.prototype.focus = function (...a) { if (this.closest("#flags, [data-flag-anchor]")) window.__fc.n += 1; return f.apply(this, a); }; }
    window.__fc.n = 0; return true`);
  const focusCalls = () => ev(`return window.__fc ? window.__fc.n : -1`);
  const active = () => ev(`const a = document.activeElement; return a ? a.tagName + "#" + a.id + "." + a.className : "none"`);
  // A real press: the pointer goes down on the element's centre and comes up there (focus moves as a user's press moves it).
  const pointerAt = (sel) => ev(`const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }`);
  const mouse = (type, p) => send("Input.dispatchMouseEvent", { type, x: p.x, y: p.y, button: "left", clickCount: 1 });
  const order = () => ev(`return [...document.querySelectorAll("#flags .flag:not(.leaving)")].map((f) => f.className.replace("flag flag-", "")).join(" ")`);
  const moreText = () => ev(`const m = document.querySelector("#flags .flag-more"); return m.checkVisibility() ? m.textContent : ""`);
  const fitted = await flagCount();
  check("flags: one per slot, a replacement in place, newest on top; those that fit show, the rest under +N more", (await order()) === "audio-input-changed gate-verdict manual"
    && fitted >= 1 && (await moreText()) === `+${4 - fitted} more`, `${await order()}; ${fitted} shown; ${await moreText()}`);
  await shot("t33-stack");
  check("flags: the closed layer never scrolls", await ev(`const l = document.getElementById("flags"); return getComputedStyle(l).overflowY === "visible" && l.scrollHeight <= l.clientHeight + 1`),
    await ev(`const l = document.getElementById("flags"); return getComputedStyle(l).overflowY + " " + l.scrollHeight + "/" + l.clientHeight`));
  let at = await clear(RUN_ROW);
  check("flags: four flags up, the Run card's controls stay pressable at 420 × 600", at.startsWith("ok"), at);
  // Founder review 1: a dismissed flag fades for 250 ms; while it does it takes no room and no press, so the flags that
  // move up into the view never push the stack over the control row.
  const ghost = await ev(`const top = ${FLAGS}[0], was = top.getBoundingClientRect(); top.querySelector(".flag-x").click(); await new Promise(requestAnimationFrame); await new Promise(requestAnimationFrame);
    if (!top.isConnected || !top.classList.contains("leaving")) return "the dismissed flag already gone: nothing measured";
    const out = [], hit = (a, b) => a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5;
    for (const b of document.querySelectorAll(${JSON.stringify(RUN_ROW)})) { const r = b.getBoundingClientRect(), y = (r.top + r.bottom) / 2;
      if (![0.1, 0.5, 0.9].every((f) => b.contains(document.elementFromPoint(r.left + f * r.width, y)))) out.push("covered: " + b.id); }
    for (const f of ${SHOWN}) for (const row of document.querySelectorAll("[data-flag-floor]")) if (row.checkVisibility() && hit(f.getBoundingClientRect(), row.getBoundingClientRect())) out.push(f.className + " over a control row");
    const now = top.getBoundingClientRect(); if (Math.abs(now.top - was.top) > 1 || Math.abs(now.width - was.width) > 1) out.push("the leaving flag moved: " + Math.round(was.top) + "→" + Math.round(now.top) + ", " + Math.round(was.width) + "→" + Math.round(now.width) + " wide");
    const q = top.getBoundingClientRect(); if (top.contains(document.elementFromPoint((q.left + q.right) / 2, (q.top + q.bottom) / 2))) out.push("the leaving flag takes a press");
    return out.join("; ") || "ok";`);
  check("flags (review 1): right after a dismiss, while the flag fades, every control of the Run card takes a press", ghost === "ok", ghost);
  await sleep(300);
  await raise(F.audio); // the four again
  check("flags: four flags again", await waitFor(`return document.querySelectorAll("#flags .flag:not(.leaving)").length === 3 && !document.querySelector("#flags .flag-more").hidden`, 1000));
  // The bar (the re-check's sliver): where not one whole flag fits under the anchor, the flags fold into one 44 px bar,
  // "N notices · Show", its words whole, in the first gap that holds it; where no gap holds it, nothing of the layer shows.
  await metrics(210, 300, 2);
  await ev(`document.getElementById("run-hold").scrollIntoView({ block: "start" }); return true`);
  await sleep(300);
  check("flags: at 200 % with the Run card's rows filling the window, nothing of the layer shows over them", (await ev(`return ${SHOWN}.length`)) === 0, await placed());
  // T33-12, accepted: the layer waits there, and a scroll that opens room brings the notices back, over no control.
  await ev(`document.getElementById("run-hold").scrollIntoView({ block: "end" }); return true`);
  check("flags (T33-12): a scroll that opens room above the Run card's rows brings the bar or a whole flag back, over no control",
    (await waitFor(`return ${SHOWN}.length >= 1`, 1000)) && (await placed()) === "ok", `${await shownNow()}; ${await placed()}`);
  await ev(`document.getElementById("run-hold").scrollIntoView({ block: "start" }); return true`);
  await sleep(300);
  at = await clear(`${RUN_ROW}, #run-check`);
  check("flags: four flags up, the Run card's controls and its Check link stay pressable at 200 %", at.startsWith("ok"), at);
  await shot("t33-stack-200pct");
  await metrics(420, 600, 1);
  await click("#s-advanced");
  at = await clear(HOME_ROW);
  check("flags: four flags up, the Advanced home's controls stay pressable at 420 × 600", at.startsWith("ok"), at);
  await metrics(210, 300, 2);
  at = await clear(HOME_ROW);
  check("flags: four flags up, the Advanced home's controls stay pressable at 200 %", at.startsWith("ok"), at);
  // A focused flag that no longer fits hands focus on: the newest flag shows at the top of Settings at 420 × 600; scrolled
  // so the Connect row sits right under the tab bar, no flag fits above it and the bar goes directly under the row.
  const isBar = () => ev(`const m = document.querySelector("#flags .flag-more"), r = m.getBoundingClientRect();
    return ${SHOWN}.length === 1 && m.checkVisibility() && m.textContent === "4 notices · Show" && r.height >= 43.5 && r.height <= 44.5 && m.scrollWidth <= m.clientWidth`);
  // Scrolls the Connect row's own scroller so the row's top sits `gap` px under the tab bar.
  const rowUnderTabs = (gap) => ev(`const row = document.getElementById("connect-presenter-btn").parentElement, tabs = document.querySelector("nav.tabs").getBoundingClientRect();
    let p = row.parentElement; while (p && !(p.scrollHeight > p.clientHeight && /auto|scroll/.test(getComputedStyle(p).overflowY))) p = p.parentElement;
    (p || document.scrollingElement).scrollTop += row.getBoundingClientRect().top - (tabs.bottom + ${gap}); return Math.round(row.getBoundingClientRect().top - tabs.bottom)`);
  await metrics(420, 600, 1);
  await click('.tab[data-tab="settings"]');
  check("flags: at the top of Settings at 420 × 600 the newest flag shows", await waitFor(`return ${FLAGS}.length >= 1`, 1000), await placed());
  await ev(`${FLAGS}[0]?.querySelector(".flag-x").focus(); return true`);
  await countFocus();
  const sat = await rowUnderTabs(0);
  await sleep(300);
  check("flags: a scrolled page with the control row near the top gives the bar, 4 notices · Show, directly under the row", (await isBar())
    && (await ev(`return document.querySelector("#flags .flag-more").getBoundingClientRect().top >= document.getElementById("connect-presenter-btn").getBoundingClientRect().bottom`)), `row ${sat} px under the tabs; ${await shownNow()}`);
  check("flags (review 2): a focused flag folded into the bar is no operator's act: no focus() call, focus drops to body",
    (await focusCalls()) === 0 && (await ev(`return document.activeElement === document.body`)), `${await focusCalls()} calls; ${await active()}`);
  check("flags: the bar sits at the right edge, under the anchor, over no control", (await placed()) === "ok", await placed());
  at = await clear("#connect-presenter-btn, #discover-btn");
  check("flags: with the bar, the control row takes a press", at.startsWith("ok"), at);
  await shot("t33-bar-420");
  // The re-check's sliver: at 200 %, a room under the tab bar too small for a whole flag gives the bar there.
  await metrics(210, 300, 2);
  await sleep(300);
  const s200 = await rowUnderTabs(64);
  await sleep(300);
  check("flags: a scrolled page at 200 % with too little room under the anchor gives the bar there, 4 notices · Show", await isBar(), `row ${s200} px under the tabs; ${await shownNow()}`);
  check("flags: at 200 % the bar sits at the right edge, under the anchor, over no control", (await placed()) === "ok", await placed());
  at = await clear("#connect-presenter-btn, #discover-btn");
  check("flags: with the bar at 200 %, the control row takes a press", at.startsWith("ok"), at);
  await rowUnderTabs(64); // pressing scrolled the row up to the tabs, where the bar has no gap; back to the sliver
  check("flags: the bar again", await waitFor(`return document.querySelector("#flags .flag-more").checkVisibility()`, 1000), await shownNow());
  await shot("t33-bar-200pct");
  // Show opens the whole stack over the page, the operator having asked for it; Esc or × closes it, and focus goes back to
  // the control it came from when that is a visible control outside the flags and no anchor, else to body (review 2).
  const pressEsc = async () => { await send("Input.dispatchKeyEvent", { type: "keyDown", ...esc }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...esc }); };
  const isOpen = (n) => waitFor(`const l = document.getElementById("flags"); return l.classList.contains("open") && document.activeElement === l.querySelector(".flag-close") && ${FLAGS}.length === ${n} && l.getBoundingClientRect().bottom <= innerHeight + 0.5`, 1000);
  const isShut = (to = "") => waitFor(`const a = document.activeElement; return !document.getElementById("flags").classList.contains("open")
    && ${to ? `a === ${to}` : `!document.getElementById("flags").contains(a) && !a.closest("[data-flag-anchor]")`}`, 1000);
  const CONNECT = `document.getElementById("connect-presenter-btn")`;
  await ev(`${CONNECT}.focus({ preventScroll: true }); document.querySelector("#flags .flag-more").focus(); document.activeElement.click(); return true`);
  check("flags: Show opens the whole stack over the page, inside the window, its × focused", await isOpen(4));
  await shot("t33-open-200pct");
  check("flags: every flag of the open stack scrolls into view inside the window, and its dismiss takes a press", await ev(`return ${FLAGS}.every((f) => {
      const x = f.querySelector(".flag-x"); x.scrollIntoView({ block: "nearest" }); const r = x.getBoundingClientRect();
      return r.top >= 0 && r.bottom <= innerHeight + 0.5 && x.contains(document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2)); })`));
  await pressEsc();
  check("flags: Esc closes the stack and focus goes back to the control it came from", await isShut(CONNECT), await active());
  await ev(`document.querySelector("#flags .flag-more").click(); return true`);
  check("flags: Show again", await isOpen(4));
  await ev(`document.querySelector("#flags .flag-close")?.click(); return true`);
  check("flags: × closes the stack and focus goes back to the control it came from", await isShut(CONNECT), await active());
  await metrics(420, 600, 1);
  await click('.tab[data-tab="home"]');
  await click("#s-simple");
  await sleep(300);
  await ev(`document.querySelector(".s-switch button").focus(); document.querySelector("#flags .flag-more").focus(); return true`);
  await click("#flags .flag-more");
  check("flags: +N more opens every flag over the page, inside the window", await isOpen(4));
  await shot("t33-stack-open");
  check("flags: the open stack's flags cast no shadow the stack would clip", await ev(`return ${FLAGS}.every((f) => getComputedStyle(f).boxShadow === "none")`));
  check("flags: a press between two flags of the open stack lands on the stack, not the page under it", await ev(`const l = document.getElementById("flags"), [a, b] = ${FLAGS}, r = l.getBoundingClientRect();
    return l.contains(document.elementFromPoint((r.left + r.right) / 2, (a.getBoundingClientRect().bottom + b.getBoundingClientRect().top) / 2))`));
  check("flags: the newest shows its detail; an older one keeps it behind Details", await ev(`const [a, b] = document.querySelectorAll("#flags .flag"); return a.querySelector(".flag-detail").checkVisibility() && !b.querySelector(".flag-detail").checkVisibility() && b.querySelector(".flag-more-detail").getAttribute("aria-expanded") === "false"`));
  await ev(`document.querySelectorAll("#flags .flag")[1].querySelector(".flag-more-detail").click(); return true`);
  check("flags: Details shows an older flag's detail", await ev(`const b = document.querySelectorAll("#flags .flag")[1]; return b.querySelector(".flag-detail").checkVisibility() && b.querySelector(".flag-more-detail").getAttribute("aria-expanded") === "true"`));
  const flagUnder44 = await ev(`return [...document.querySelectorAll("#flags button")].filter((b) => b.checkVisibility()).map((b) => { const r = b.getBoundingClientRect(); return r.width < 44 || r.height < 44 ? b.textContent + " " + Math.round(r.width) + "×" + Math.round(r.height) : ""; }).filter(Boolean).join("; ")`);
  check("flags: every button on a flag, Less included, and the stack's × are at least 44 × 44", flagUnder44 === "", flagUnder44);
  await pressEsc();
  check("flags (review 2): Esc closes the stack opened from an anchor's control, and focus goes to body, never the anchor", await isShut("document.body"), await active());
  // Opened from Call for help, closed from the newest flag (which stays in view) after Call for help has gone from view.
  await ev(`document.getElementById("s-help").focus({ preventScroll: true }); const m = document.querySelector("#flags .flag-more"); m.focus(); m.click(); return true`);
  check("flags: +N more opens the stack again", await isOpen(4));
  await ev(`${FLAGS}[0].querySelector(".flag-x").focus(); document.getElementById("s-help").style.display = "none"; return true`);
  await pressEsc();
  check("flags (review 2): Esc closes the stack whose control has gone from view, and focus goes to body, not to a flag", await isShut("document.body"), `${await active()}; ${await shownNow()}`);
  await ev(`document.getElementById("s-help").style.display = ""; return true`);
  await ev(`${FLAGS}[0]?.querySelector(".flag-x").focus(); return true`);
  await pressEsc();
  check("flags: Esc dismisses the focused flag and focus goes to the next flag's dismiss", await waitFor(`return document.querySelectorAll("#flags .flag:not(.leaving)").length === 3 && document.activeElement && document.activeElement.classList.contains("flag-x") && document.activeElement.checkVisibility()`, 1000));

  // Off, every flag dismissed, then the four a session start clears.
  await off();
  check("flags: Off stops listening", await waitFor(`return !__mock.st.running`, 3000));
  await ev(`for (const x of document.querySelectorAll("#flags .flag-x")) x.click(); return true`);
  check("flags: × dismisses each flag", await waitFor(`return !document.querySelector("#flags .flag")`, 1000));
  for (const f of [F.notReady, F.audio, F.back, F.manual]) await raise(f);
  check("flags: four flags before the session, the manual one on top", (await waitFor(`return document.querySelectorAll("#flags .flag:not(.leaving)").length === 3 && !document.querySelector("#flags .flag-more").hidden && document.querySelector("#flags .flag-manual").checkVisibility()`, 1000)) !== false, await order());

  // TS-33-6: Start Listening on a flag makes the same calls as the button between ◀ and ▶; a refused start keeps the
  // flag and lets it be pressed again; a session start clears the flags it should.
  await ev(`__mock.st.startError = "Placeholder refusal"; return true`);
  const callsAt = await ev(`return __mock.calls.length`);
  // While the start runs the button looks as a disabled button does (main.css .secondary-btn:disabled).
  const look = await ev(`const b = document.querySelector("#flags .flag-manual .flag-act"); b.click(); const d = Object.assign(document.createElement("button"), { className: "secondary-btn", disabled: true });
    document.body.append(d); const s = getComputedStyle(b), t = getComputedStyle(d), out = [s.opacity, s.cursor].join(" ") + (b.getAttribute("aria-disabled") === "true" ? "" : " not aria-disabled") + " / " + [t.opacity, t.cursor].join(" ");
    d.remove(); b.click(); return out`);
  check("flags: a Start Listening that is running looks disabled, as a disabled button", look.split(" / ")[0] === look.split(" / ")[1], look);
  check("flags (TS-33-6): a refused start keeps the flag and the button comes back", await waitFor(`const m = document.querySelector("#flags .flag-manual"); return !!m && m.querySelector(".flag-act").getAttribute("aria-disabled") !== "true" && __mock.calls.some((c) => c.cmd === "start_listening")`, 3000));
  await sleep(1000); // the same 1 s window the main button gets below
  check("flags (TS-33-6): a second press while the start runs sends nothing", (await ev(`return __mock.calls.slice(${callsAt}).filter((c) => c.cmd === "start_listening").length`)) === 1);
  // The commands each press sends, in order, once each: Simple mode's status poll repeats get_status in either window.
  const flagCalls = await ev(`return [...new Set(__mock.calls.slice(${callsAt}).map((c) => c.cmd))].join(",")`);
  const mainAt = await ev(`return __mock.calls.length`);
  await ev(`document.getElementById("listen-btn").click(); return true`);
  await sleep(1000);
  check("flags (TS-33-6): the flag's Start Listening makes the same calls as the main button", (await ev(`return [...new Set(__mock.calls.slice(${mainAt}).map((c) => c.cmd))].join(",")`)) === flagCalls, flagCalls);
  // Founder review 3: the flag's Start Listening only ever starts. A start that succeeded re-enables it (the badge's class
  // changes) before the session's clear arrives (the probe's session-started, held back here by the mock's clearLag, as
  // a slow task start could); a second press in that gap leaves voxxa listening.
  await countFocus();
  const twiceAt = await ev(`return __mock.calls.length`);
  const pressedTwice = await ev(`__mock.st.startError = null; __mock.st.clearLag = 400; const b = document.querySelector("#flags .flag-manual .flag-act"); b.focus(); window.__fc.n = 0; b.click();
    for (let i = 0; i < 300 && !document.getElementById("listen-btn").classList.contains("active"); i++) await new Promise((r) => setTimeout(r, 10));
    await new Promise((r) => setTimeout(r, 20)); const again = document.querySelector("#flags .flag-manual:not(.leaving) .flag-act");
    if (!again || again.getAttribute("aria-disabled") === "true") return "no second press possible: " + (again ? "still aria-disabled" : "the flag gone");
    again.click(); return "pressed";`);
  check("flags (review 3): after a start that succeeded, the flag's Start Listening takes a second press before the flag clears", pressedTwice === "pressed", pressedTwice);
  check("flags: a session start clears presenter_back, manual, audio and the verdict that is not ready", await waitFor(`return !document.querySelector("#flags .flag:not(.leaving)")`, 4000), await order());
  await ev(`__mock.st.clearLag = 0; return true`);
  await sleep(500);
  check("flags (review 3): and voxxa is still listening, no stop sent", await ev(`return __mock.st.running && !__mock.calls.slice(${twiceAt}).some((c) => c.cmd === "stop_listening")`),
    await ev(`return __mock.calls.slice(${twiceAt}).map((c) => c.cmd).join(",")`));
  // Founder review 2: a session start is no operator's act: clearing the focused flag calls no focus(), focus drops to body.
  check("flags (review 2): a session-start clear of the focused flag calls no focus(), and focus drops to body", (await focusCalls()) === 0 && (await ev(`return document.activeElement === document.body`)),
    `${await focusCalls()} calls; ${await active()}`);
  // And with a flag the session keeps (a ready verdict; T-03 drops presenter_lost on a session start): focus leaves the
  // cleared flag at once, and goes to no other flag. The session starts as the backend's does: running, then the probe's
  // session-started.
  await ev(`__mock.st.running = false; return true`);
  await sleep(1300);
  await raise(F.ready);
  await raise(F.manual);
  await waitFor(`return !!document.querySelector("#flags .flag-manual:not(.leaving)")?.checkVisibility() && !!document.querySelector("#flags .flag-gate-verdict:not(.leaving)")?.checkVisibility()`, 1000);
  await ev(`document.querySelector("#flags .flag-manual .flag-x").focus(); return true`);
  await countFocus();
  const kept = await ev(`__mock.st.running = true; __mock.emit("session-started");
    for (let i = 0; i < 300 && !document.querySelector("#flags .flag-manual.leaving"); i++) await new Promise((r) => setTimeout(r, 10));
    if (!document.querySelector("#flags .flag-manual.leaving")) return "manual never cleared";
    const a = document.activeElement; return a === document.body ? "body" : a.tagName + "." + a.className;`);
  await sleep(400);
  check("flags (review 2): a session start that clears the focused flag and keeps another drops focus to body at once, no focus() call",
    kept === "body" && (await focusCalls()) === 0 && (await ev(`return document.activeElement === document.body && !!document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`)),
    `${kept}; ${await focusCalls()} calls; ${await active()}`);
  await dismissAll();
  // T-03 (FD-44): a presenter_lost flag up, then Off, then Songs: once the session starts the flag is gone, since voxxa
  // follows again (an app still lost is flagged again by the new session's probe).
  await off();
  await waitFor(`return !__mock.st.running`, 3000);
  await raise(F.lost);
  await waitFor(`return !!document.querySelector("#flags .flag-presenter-lost:not(.leaving)")?.checkVisibility()`, 1000);
  await ev(`document.getElementById("listen-btn").click(); return true`);
  check("flags (T-03): a session start clears presenter_lost", await waitFor(`return __mock.st.running && !document.querySelector("#flags .flag-presenter-lost:not(.leaving)")`, 4000), await order());
  // T-03 review: the new session's probe can flag an app still lost before Simple mode's status poll first sees the
  // session (a slow get_status). The session's clear comes before the probe's flag, never after it: the flag stays up.
  await off();
  await waitFor(`return !__mock.st.running`, 3000);
  await sleep(1300); // Simple mode's poll sees the session gone
  await dismissAll();
  const lateClear = await ev(`document.getElementById("listen-btn").click();
    for (let i = 0; i < 1000 && !__mock.st.running; i++) await new Promise((r) => setTimeout(r, 2));
    __mock.emit("flag", ${JSON.stringify(F.lost)}); await new Promise((r) => setTimeout(r, 2500));
    return !!document.querySelector("#flags .flag-presenter-lost:not(.leaving)")?.checkVisibility() || "cleared: " + [...document.querySelectorAll("#flags .flag")].map((f) => f.className).join(" ")`);
  check("flags (T-03 review): a presenter_lost the new session raises before the poll sees the session stays up", lateClear === true, String(lateClear));
  await dismissAll();
  await raise(F.audio);
  await ev(`document.querySelector("#flags .flag-audio-input-changed .flag-act").click(); return true`);
  check("flags (TS-33-6): Open the check opens the check page", await waitFor(`return document.getElementById("health").checkVisibility()`, 3000));
  await click("#h-close");
  await raise(F.ready);
  check("flags: a ready verdict clears the audio flag", await waitFor(`return !document.querySelector("#flags .flag-audio-input-changed:not(.leaving)")`, 1000));
  check("flags: a ready verdict clears itself after 6 s", await waitFor(`return !document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`, 8000));
  await raise({ ...F.ready, text: "Quebec romeo two." });
  await ev(`document.querySelector("#flags .flag-gate-verdict .flag-x").focus(); return true`);
  await sleep(7000);
  check("flags: a ready verdict stays while focus is inside it (WCAG 2.2.1)", await ev(`return !!document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`));
  // Founder review 4: focus still inside it, the window losing focus (document.hasFocus() false) restarts the 6 s.
  await ev(`Object.defineProperty(document, "hasFocus", { value: () => false, configurable: true }); dispatchEvent(new Event("blur")); return true`);
  check("flags (review 4): and clears 6 s after the window loses focus, focus still inside it", await waitFor(`return !document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`, 8000));
  // Founder review 2: with the window not in front, not even the operator's dismiss moves focus.
  await raise(F.lost);
  await raise(F.manual);
  await waitFor(`return ${FLAGS}.length === 2`, 1000);
  await ev(`document.querySelector("#flags .flag-manual .flag-x").focus(); return true`);
  await countFocus();
  await pressEsc();
  check("flags (review 2): with the window not in front, Esc dismisses with no focus() call, focus on body",
    await waitFor(`return !document.querySelector("#flags .flag-manual:not(.leaving)") && document.activeElement === document.body`, 1000) && (await focusCalls()) === 0, `${await focusCalls()} calls; ${await active()}`);
  await ev(`delete document.hasFocus; return true`);
  await dismissAll();
  await raise({ ...F.ready, text: "Quebec romeo three." });
  await ev(`document.querySelector("#flags .flag-gate-verdict .flag-x").focus(); return true`);
  await sleep(300);
  await ev(`document.activeElement.blur(); return true`);
  check("flags: and clears 6 s after focus leaves", await waitFor(`return !document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`, 8000));

  // Founder review 2, in Simple mode at 420 × 600: dismissing a flag by a real press hands focus to the next flag's
  // dismiss; dismissing the last, focus having been nowhere before the flags, leaves focus on body, never on Off.
  await load();
  await ev(`document.activeElement.blur(); return true`);
  await raise(F.lost);
  await raise(F.manual);
  await waitFor(`return ${FLAGS}.length === 2`, 1000);
  const stood = await ev(`const r = document.querySelector("#flags .flag-presenter-lost").getBoundingClientRect(); return { top: r.top, width: r.width }`);
  let p = await pointerAt("#flags .flag-presenter-lost .flag-x");
  await mouse("mousePressed", p);
  await mouse("mouseReleased", p);
  const fade = await ev(`await new Promise(requestAnimationFrame); await new Promise(requestAnimationFrame); const g = document.querySelector("#flags .flag-presenter-lost.leaving");
    if (!g) return null; const r = g.getBoundingClientRect(); return { top: r.top, width: r.width }`);
  check("flags (review 1): a flag dismissed under another fades where it stood", !!fade && Math.abs(fade.top - stood.top) <= 1 && Math.abs(fade.width - stood.width) <= 1, `${JSON.stringify(fade)} vs ${JSON.stringify(stood)}`);
  check("flags (review 2): dismissing a flag by a press hands focus to the next flag's dismiss, else the one before it",
    await waitFor(`return document.activeElement === document.querySelector("#flags .flag-manual:not(.leaving) .flag-x")`, 1000), await active());
  p = await pointerAt("#flags .flag-manual .flag-x");
  await mouse("mousePressed", p);
  await mouse("mouseReleased", p);
  await sleep(400);
  check("flags (review 2): dismissing the only flag by a press leaves focus on body, never an anchor", await ev(`return !document.querySelector("#flags .flag") && document.activeElement === document.body`), await active());
  // Founder review 5: a press that began on a flag and ends after a replacement in its slot does nothing to the new one,
  // on its dismiss and on its action.
  await raise(F.lost);
  await waitFor(`return ${FLAGS}.length === 1`, 1000);
  p = await pointerAt("#flags .flag-presenter-lost .flag-x");
  await mouse("mousePressed", p);
  await raise({ ...F.lost, cause: "closed", text: "Lost alpha two." });
  await sleep(150);
  await mouse("mouseReleased", p);
  await sleep(300);
  check("flags (review 5): a dismiss pressed on a flag replaced before the release leaves the new flag up", await ev(`const f = document.querySelector("#flags .flag-presenter-lost:not(.leaving)"); return !!f && f.querySelector(".flag-text").textContent === "Lost alpha two."`));
  // A press dragged off the dismiss ends with no click; a keyboard press after a replacement still dismisses the new flag.
  p = await pointerAt("#flags .flag-presenter-lost .flag-x");
  const aside = await pointerAt("#flags .flag-presenter-lost .flag-text");
  await mouse("mousePressed", p);
  await mouse("mouseMoved", aside);
  await mouse("mouseReleased", aside);
  await raise({ ...F.lost, cause: "moved", text: "Lost alpha three." });
  await sleep(150);
  await ev(`document.querySelector("#flags .flag-presenter-lost .flag-x").focus(); return true`);
  const enter = { key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, nativeVirtualKeyCode: 13 };
  await send("Input.dispatchKeyEvent", { type: "keyDown", ...enter, text: "\r" });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...enter });
  check("flags (review 5): Enter on a dismiss after a press dragged off it dismisses the flag shown now", await waitFor(`return !document.querySelector("#flags .flag-presenter-lost:not(.leaving)")`, 1000));
  await dismissAll();
  await raise(F.audio);
  await waitFor(`return ${FLAGS}.length === 1`, 1000);
  p = await pointerAt("#flags .flag-audio-input-changed .flag-act");
  await mouse("mousePressed", p);
  await raise({ ...F.audio, text: "Audio november two." });
  await sleep(150);
  await mouse("mouseReleased", p);
  await sleep(300);
  check("flags (review 5): an action pressed on a flag replaced before the release does nothing", !(await ev(`return !!document.getElementById("health")?.checkVisibility()`)));
  await dismissAll();
  await ev(`document.activeElement.blur(); return true`);
  const longFlag = { kind: "presenter_lost", cause: "closed", text: "Alpha bravo charlie delta echo foxtrot ".repeat(5).slice(0, 160), detail: "Golf hotel india juliet kilo lima mike ".repeat(7).slice(0, 240) };
  await raise(F.manual);
  await raise(longFlag);
  const whole = () => ev(`const out = []; for (const f of ${FLAGS}) { const b = f.getBoundingClientRect(), cs = getComputedStyle(f);
      if (b.left < 0 || b.right > innerWidth + 0.5) out.push("outside the window");
      if (f.scrollHeight > f.clientHeight + 1 && !/auto|scroll/.test(cs.overflowY)) out.push("cut at the bottom");
      for (const p of f.querySelectorAll(".flag-text, .flag-detail")) { const s = getComputedStyle(p); if (!p.checkVisibility()) continue;
        if (p.scrollWidth > p.clientWidth + 1 || s.textOverflow === "ellipsis" || s.webkitLineClamp !== "none") out.push("cut: " + p.className);
        const q = p.getBoundingClientRect(); if (q.left < b.left - 0.5 || q.right > b.right + 0.5) out.push("wider than the flag: " + p.className); } }
    return out.join("; ") || "ok";`);
  check("flags (TS-33-7): 160 and 240 characters, the long flag shown whole at 420 × 600", (await ev(`return document.querySelector("#flags .flag-presenter-lost").checkVisibility()`)) && (await whole()) === "ok", `${await whole()}; ${await shownNow()}`);
  await shot("t33-long-420");
  // Simple mode's own rows are floors: a third flag would carry the stack down over Call for help and Advanced.
  await raise(F.audio);
  await sleep(300);
  const tallRows = await clear("#s-help, #s-advanced");
  check("flags: Simple mode, three tall flags up: Call for help and Advanced take a press", tallRows.startsWith("ok"), `${tallRows}; ${await shownNow()}; help at ${await ev(`const r = document.getElementById("s-help").getBoundingClientRect(); return Math.round(r.top) + "-" + Math.round(r.bottom)`)}`);
  await shot("t33-tall-420");
  await ev(`document.querySelector("#flags .flag-audio-input-changed .flag-x").click(); return true`);
  await waitFor(`return !document.querySelector("#flags .flag-audio-input-changed")`, 1000);
  await metrics(210, 300, 2);
  await sleep(300);
  check("flags (TS-33-7): at 200 % the long flag does not fit under the anchor, and the bar shows, 2 notices · Show", (await flagCount()) === 0 && (await moreText()) === "2 notices · Show", `${await flagCount()} shown; ${await moreText()}`);
  await click("#flags .flag-more");
  check("flags (TS-33-7): at 200 % Show opens both whole, inside the window, every detail behind Details", (await isOpen(2)) && (await whole()) === "ok" && (await ev(`return ${FLAGS}.every((f) => !f.querySelector(".flag-detail").checkVisibility())`)), await whole());
  await shot("t33-long-200pct");
  check("flags: at 200 % the long flag's dismiss, scrolled to inside the stack, takes a press", await ev(`const x = document.querySelector("#flags .flag-presenter-lost .flag-x"); x.scrollIntoView({ block: "nearest" }); const r = x.getBoundingClientRect();
    return r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth && x.contains(document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2))`));
  await pressEsc();
  check("flags: Esc closes the stack at 200 %", await isShut());
  await metrics(420, 600, 1);
  await sleep(300);
  // A focused flag that leaves the view hands focus on: two flags at 420 × 600, the lower one focused; at 200 % only one
  // is in the view.
  await dismissAll();
  await raise(F.audio);
  await raise(F.manual);
  check("flags: two short flags both show at 420 × 600", await waitFor(`return ${FLAGS}.length === 2`, 1000), String(await flagCount()));
  await ev(`${FLAGS}[1]?.querySelector(".flag-x").focus(); return true`);
  await countFocus();
  await metrics(210, 300, 2);
  check("flags (review 2): a focused flag pushed out of the view is no operator's act: no focus() call, focus drops to body",
    await waitFor(`return !document.querySelector("#flags .flag-audio-input-changed:not(.leaving)") && document.activeElement === document.body`, 1000) && (await focusCalls()) === 0,
    `${await focusCalls()} calls; ${await active()}`);
  await metrics(420, 600, 1);
  await sleep(300);

  // TS-33-8: under reduced motion a flag does not move.
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await raise(F.audio);
  check("flags (TS-33-8): under reduced motion a flag's animation takes 0 s", (await waitFor(`const f = document.querySelector("#flags .flag-audio-input-changed"); return !!f && getComputedStyle(f).animationDuration === "0s"`, 1000)) !== false);
  await send("Emulation.setEmulatedMedia", { features: [] });
  check("flags: a malformed payload is dropped with one warning", await ev(`const n = document.querySelectorAll("#flags .flag").length, warn = console.warn; let warned = 0;
    console.warn = (...a) => { warned += 1; warn(...a); }; __mock.emit("flag", { kind: "weather", text: "Whiskey." }); console.warn = warn;
    return document.querySelectorAll("#flags .flag").length === n && warned === 1`));
  await load();

  // The detector bites: a planted inline style is refused and counted, then left out of the total.
  const before = csp.length;
  await ev(`document.body.insertAdjacentHTML("beforeend", '<div id="planted" style="color: rgb(255, 0, 0)"></div>'); return true`);
  await sleep(500);
  check("CSP detector: a planted inline style is refused and seen", (await ev(`return getComputedStyle(document.getElementById("planted")).color !== "rgb(255, 0, 0)"`)) && csp.length > before, csp.slice(before).join(" | "));
  csp.splice(before);
  check("CSP: zero violations on every page of this run", csp.length === 0, csp.join(" | "));
} catch (err) {
  check("e2e ran to the end", false, String(err && err.stack || err));
}

const failed = results.filter((r) => !r.pass).length;
fs.writeFileSync(path.join(OUT, "results.json"), JSON.stringify(results, null, 2));
console.log(`\n${results.length - failed} passed, ${failed} failed; screenshots in ${OUT}`);
await shutdown(failed ? 1 : 0);
