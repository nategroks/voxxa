// Simple mode in a browser with a mocked backend (GUI testing way (a)).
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
import { HOLD } from "../../src/health/logic.js";
import { STRIP } from "../../src/run/logic.js";
import { shown } from "../../src/updates-logic.js";
import advancedRows from "./advanced_rows.mjs";
import cardRows from "./card_rows.mjs";
import checkRows from "./check_rows.mjs";
import * as setup from "./setup_rows.mjs";
import * as graphics from "./graphics_rows.mjs";
import songsRows from "./songs_rows.mjs";
import rehearsalRows from "./rehearsal_rows.mjs";
import stateRows from "./state_rows.mjs";
import lookRows from "./look_rows.mjs";
import walkRows, { walker } from "./walk_rows.mjs";

// Manual's words, read from the modules, not pinned here.
const STRIP_MANUAL = STRIP.manual;
const STOPPED_WORDS = new RegExp(`^${HOLD.stopped()[2].replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$`);

// The row of the pedal or key as the health page draws it, "colour | name | sentence", with the button's word at its end.
const KEY_ROW = (code) => ({
  0: "green | Pedal or key | It works. Press it any time to stop me.",
  2: "green | Pedal or key | That's fine. The “STOP” button does the same. We do have one",
  5: "grey | Pedal or key | Did someone show you a pedal or key that stops me? Press it now to test it. No, or not sure",
})[code];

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
// Every page is served with the app's own CSP, read from tauri.conf.json, so an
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
  "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--disable-gpu",
  "--force-device-scale-factor=2", // letters at their true width: a PC without font smoothing (Remote Desktop) rounds each to whole pixels, and text comes out narrower than people see it
  "about:blank"], { stdio: "ignore" });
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
  const csp = [], unloaded = []; // unloaded: the Settings tab that could not fill itself in (main.js, loadSettings)
  const cspText = (t) => /Content Security Policy|CSP violation/i.test(t || "");
  ws.onmessage = (m) => {
    const msg = JSON.parse(m.data);
    if (msg.method === "Log.entryAdded" && cspText(msg.params.entry.text)) csp.push(msg.params.entry.text);
    if (msg.method === "Runtime.consoleAPICalled") { const t = (msg.params.args || []).map((a) => a.value).join(" "); if (cspText(t)) csp.push(t); if (t.startsWith("Failed to load settings")) unloaded.push(t); }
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
  // How wide letters are drawn here, for the log: a red row about a width is read with it.
  const letters = () => ev(`const e = document.body.appendChild(document.createElement("span")); e.textContent = "Advanced mode"; e.style.cssText = "position: fixed; font-size: 14px";
    const wide = ["400", "600", "700"].map((w) => { e.style.fontWeight = w; return w + ": " + e.getBoundingClientRect().width.toFixed(2); }); e.remove(); return wide.join(", ") + "; " + navigator.userAgent.replace(/^.*(Chrome|Edg)/, "$1")`);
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
  // The "What to do" link under the sentence: shown on the runbook rows only;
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
  // Whole pixels, rounded up: scrollTop takes whole pixels, so a control on a fractional edge (784.375 with the
  // 14 px key hints) stayed 0.375 px below the window and read as out of reach.
  // Clicks only what a user could click: element.click() also works on hidden, transparent or
  // off-screen elements, so a hidden Skip, Help or Advanced control would otherwise pass
  // unnoticed. An element below the fold of a scrolling panel is scrolled to, as a user would.
  const PRESS = `${SEEN} const press = (e, what) => { if (!e) throw new Error("no element: " + what); if (!seen(e)) scroll(e); if (!seen(e)) throw new Error("not visible, a user could not click it (scrolling its panel included): " + what); e.click(); return true; };`;
  const click = (sel) => ev(`${PRESS} return press(document.querySelector(${JSON.stringify(sel)}), ${JSON.stringify(sel)});`);
  const clickButton = (container, re) => ev(`${PRESS} return press([...document.querySelectorAll(${JSON.stringify(container + " button")})].find((b) => ${re}.test(b.textContent)), ${JSON.stringify(container + " " + re)});`);
  // Songs opens the health check first: choose Songs, wait for the check, press its big button.
  const checkOpen = () => waitFor(`return !!document.getElementById("health")?.checkVisibility() && !document.getElementById("h-start").disabled`, 4000);
  const songs = async () => { await click('[data-mode="songs"]'); check("Songs opens the health check", await checkOpen()); await click("#h-start"); };
  // Off while singing was heard in the last 5 minutes asks first: answer Turn off when the confirm shows.
  const off = async () => { await click('[data-mode="off"]'); if (await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 400)) await click("#off-go"); };
  // Simple mode shows nothing else: no visible control outside #simple (one clipped below the
  // fold by body{overflow:hidden} is still in the focus order), and nothing else on screen.
  const leaks = () => ev(`const simple = document.getElementById("simple"); const name = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + (e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\\s+/).join(".") : "");
    const toast = (e) => !!e.closest("#toast-container, #flags"); // the window's notices sit over every page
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
  // Space with focus on the page body does nothing in any state, on #app or #simple: no start, no
  // stop, no STOP (follow), no check, and nothing scrolls (the page and the Slides column).
  const spaceDoesNothing = async (where) => {
    const counts = () => ev(`return ["start_listening", "stop_listening", "follow", "check_ready"].map((c) => __mock.calls.filter((x) => x.cmd === c).length).join(",")`);
    const tops = () => ev(`const c = document.querySelector(".slide-section"); return [document.scrollingElement.scrollTop, c ? c.scrollTop : 0].join(",")`);
    const [before, at] = [await counts(), await tops()];
    await keyOnBody(" ");
    await sleep(300);
    const [after, now] = [await counts(), await tops()];
    check(`Space on ${where} does nothing (start, stop, follow, check calls; page and Slides column scroll)`, after === before && now === at, `${before} -> ${after}; ${at} -> ${now}`);
  };
  // A key pressed with `sel` focused, as the operator's keyboard sends it.
  const keyOn = async (sel, key, code, vk) => {
    await ev(`document.querySelector(${JSON.stringify(sel)}).focus(); return true`);
    const k = { key, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk };
    await send("Input.dispatchKeyEvent", { type: "keyDown", text: key.length === 1 ? key : undefined, ...k });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
  };
  // What the rows in files of their own work with (setup_rows.mjs, walk_rows.mjs, advanced_rows.mjs, card_rows.mjs, check_rows.mjs).
  const kit = { ev, click, clickButton, waitFor, load, shot, sleep, send, check, visible, calls, checkOpen, songs, light, onlySimple, space, keyOnBody,
    look: (name) => ev(`if (${JSON.stringify(name)} === "day") document.documentElement.dataset.theme = "day"; else delete document.documentElement.dataset.theme; return true`),
    // A token of the look in front, as the browser draws it.
    token: (name) => ev(`const p = document.body.appendChild(document.createElement("i")); p.className = "token-probe"; p.style.setProperty("color", "var(${name})"); const c = getComputedStyle(p).color; p.remove(); return c`),
  };
  await send("Page.enable");
  // The rows look at a PC that chose the dark look, until one asks for the light one. "__e2e.anyLook" lets a row see what a PC gets by itself.
  await send("Page.addScriptToEvaluateOnNewDocument", { source: `try { if (!localStorage.getItem("__e2e.anyLook") && !localStorage.getItem("voxxa.theme")) localStorage.setItem("voxxa.theme", '"dark"'); } catch {}` });
  await send("Runtime.enable");
  await send("Log.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 420, height: 600, deviceScaleFactor: 1, mobile: false });
  // The baseline is motion on: a Windows with its animations off is what headless Edge reports as prefers-reduced-motion:
  // reduce and which zeroed every duration, so the motion rows proved nothing. The reduced-motion rows set "reduce" themselves.
  const MOTION_ON = { features: [{ name: "prefers-reduced-motion", value: "no-preference" }] };
  await send("Emulation.setEmulatedMedia", MOTION_ON);
  const motion = (value) => send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value }] });

  // 1. Fresh profile: the first-run flow opens over Simple mode.
  await setup.firstOpen(kit);

  // 2. The default view: the three controls, the songs button in the song card, the light, the song line.
  const controls = await ev(`${SEEN} return [...document.querySelectorAll("#simple button, #simple a, #simple input, #simple select")]
    .filter(seen).map((e) => e.closest(".s-switch") ? "mode switch" : e.textContent.trim())
    .filter((v, i, a) => a.indexOf(v) === i)`);
  check("default view shows the three controls and the songs button", JSON.stringify(controls) === JSON.stringify(["Make a help file", "Advanced mode", "mode switch", "Choose today's songs"]), JSON.stringify(controls));
  check("the dark look is the page without data-theme on <html>", await ev(`return !document.documentElement.hasAttribute("data-theme")`));
  // The status card: the big word beside the light, the live region holding the
  // title row and the sentence only, the light in a well of --surface-3, the Run card's reason line inside the card.
  const bigWord = () => ev(`return document.getElementById("s-word").textContent`);
  check("big word: off", (await bigWord()) === "I'm off", await bigWord());
  check("the live region holds only the word and the sentence", await ev(`const l = document.getElementById("s-live"); return l.getAttribute("role") === "status" && l.getAttribute("aria-atomic") === "true" && l.contains(document.getElementById("s-word")) && l.contains(document.getElementById("s-sentence")) && !l.contains(document.getElementById("run-reason")) && !l.contains(document.querySelector(".s-corner")) && !l.contains(document.querySelector(".s-bar-audio")) && document.querySelector(".s-status").contains(document.getElementById("run-reason"))`));
  check("the light sits in a 48 px well of --surface-3, 40 px itself", await ev(`const w = document.querySelector(".s-well"), l = document.getElementById("s-light"), probe = document.createElement("i"); probe.style.color = "var(--surface-3)"; document.body.appendChild(probe); const want = getComputedStyle(probe).color; probe.remove(); return w.contains(l) && getComputedStyle(w).backgroundColor === want && Math.round(w.getBoundingClientRect().width) === 48 && Math.round(l.getBoundingClientRect().width) === 40`));
  check("the state word is 26 px bold", await ev(`const cs = getComputedStyle(document.getElementById("s-word")); return cs.fontSize === "26px" && Number(cs.fontWeight) >= 700`), await ev(`const cs = getComputedStyle(document.getElementById("s-word")); return cs.fontSize + " " + cs.fontWeight`));
  check("mode switch has Off, Songs, Songs + Scripture", (await ev(`return [...document.querySelectorAll(".s-switch button")].map((b) => b.textContent + (b.disabled ? " (disabled)" : "")).join(", ")`)) === "Off, Songs, Songs + Scripture (disabled)");
  check("old panels are hidden", !(await visible("#app")) && !(await visible("#diag-overlay")));
  await onlySimple("first view");
  check("Off is selected", (await ev(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked")`)) === "true");
  await light("grey", "row 2 (no songs)", /^I don't have today's songs yet\. Press “Choose today's songs”\.$/);
  check("song line before any song", (await ev(`return document.getElementById("s-song").textContent`)) === "No song on screen yet");
  await shot("02-simple-no-songs");
  await songs();
  check("Songs without songs: start refused, and the check is back with the button the refusal names", await waitFor(`return document.getElementById("health").checkVisibility() && !document.getElementById("h-start").disabled && __mock.calls.filter((c) => c.cmd === "start_listening").length === 1`, 4000));
  check("the refusal is shown", await waitFor(`return [...document.querySelectorAll(".toast")].some((t) => /No setlist/.test(t.textContent))`, 2000));
  await shot("03-simple-songs-refused");
  await click("#h-close");
  check("Not now: the switch back on Off", await waitFor(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked") === "true"`, 2000));
  await click('[data-mode="scripture"]');
  check("Songs + Scripture does nothing", (await calls("start_listening")) === 1);

  // 3, 4. Reload, then the first-run flow from the microphone to the 20-second test, on the songs the later rows use too.
  const setlist = { setlist: [
    { title: "Alpha Hymn", slides: [{ id: 0, text: "alpha bravo" }, { id: 1, text: "charlie delta" }] },
    { title: "Bravo Hymn", slides: [{ id: 2, text: "echo foxtrot" }, { id: 3, text: "golf hotel" }, { id: 4, text: "india juliet" }] },
    { title: "Charlie Hymn", slides: [{ id: 5, text: "kilo lima" }] },
  ] };
  await setup.guide({ ...kit, setlist });

  // 5. The status light, row by row, through the real events.
  await light("grey", "row 4 (ready, off)", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);
  await shot("11-simple-off-ready");
  await songs();
  await light("amber", "row 10 (listening)", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
  check("Songs selected while listening", (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  await shot("12-simple-amber-listening");
  // The status is aria-live: a poll that changes nothing must not rewrite its text.
  await ev(`window.__writes = 0; new MutationObserver((m) => (window.__writes += m.length)).observe(document.querySelector(".s-status"), { childList: true, characterData: true, subtree: true }); return true`);
  await sleep(2500);
  check("an unchanged status is not rewritten each second", (await ev(`return window.__writes`)) === 0, `${await ev(`return window.__writes`)} writes`);
  await ev(`__mock.goto(3); return true`);
  await light("green", "row 9 (following)", /^Bravo Hymn, slide 2 of 3$/);
  check("song and slide shown", (await ev(`return document.getElementById("s-song").textContent + " / " + document.getElementById("s-slide").textContent`)) === "Song 2 of 3 · Bravo Hymn / Slide 2 of 3");
  await onlySimple("following a song");
  check("the first line of the current and next slide only, this window only", await ev(`const t = document.getElementById("simple").textContent; return t.includes("golf hotel") && t.includes("india juliet") && !t.includes("echo foxtrot") && !t.includes("alpha bravo")`), await ev(`return document.getElementById("run-now-line").textContent + " | " + document.getElementById("run-next-line").textContent`));
  await shot("13-simple-green-following");
  await runbook("row 9 (green)", null);
  await ev(`__mock.machine("blank_hold", true); return true`);
  await light("amber", "row 7 (talking)", /^The big screen stays empty/);
  await shot("14-simple-amber-talking");
  await runbook("row 7 (amber)", null);
  // No voice heard this session (get_status.heard_voice false): the row says so, with the
  // mic runbook, in the blank hold and while a slide is held up (singing) alike.
  await ev(`__mock.st.heardVoice = false; return true`);
  await light("amber", "row 7 (nothing heard yet)", /^That's fine until they sing\. If they're singing now, tell your sound person\.$/);
  await runbook("row 7 (nothing heard yet)", "no-audio-device");
  await ev(`__mock.machine("singing", false); return true`);
  await light("amber", "row 7 (nothing heard yet, a slide held up)", /^That's fine until they sing\. If they're singing now, tell your sound person\.$/);
  await ev(`__mock.machine("blank_hold", true); return true`);
  await ev(`__mock.st.heardVoice = true; return true`);
  await light("amber", "row 7 (talking again once a voice is heard)", /^The big screen stays empty until I hear one of today's songs\. That's normal\.$/);
  await ev(`__mock.machine("singing", true); return true`);
  await light("amber", "row 8 (blanked)", /^The big screen is empty\. The words come back when they sing\.$/);
  // The keystroke driver's refusal while voxxa has the focus (src-tauri/src/dispatch.rs:24).
  await ev(`__mock.presenterError("Click your slides app first. I can only change its slides while its window is in front."); return true`);
  await light("red", "row 5 (presenter error)", /^ProPresenter 7\.9\+ didn't change the slide\. If it's open, use “Next” or “Back one”\.$/);
  await shot("15-simple-red-presenter-error");
  await runbook("row 5 (red)", "presentation-app-not-reachable");
  await ev(`__mock.goto(4); return true`);
  await light("green", "a delivered slide clears row 5", /slide 3 of 3/);
  await ev(`__mock.st.presenter.connected = false; return true`);
  await light("red", "row 6 (presenter not found)", /^I can't reach ProPresenter 7\.9\+, so I can't change slides\. Is it open\?$/);
  await runbook("row 6 (red)", "presentation-app-not-reachable");
  await ev(`__mock.st.presenter.connected = true; return true`);
  await ev(`__mock.micLost(); return true`);
  await light("red", "row 1 (mic lost)", /^I lost the sound, so you're in charge now\. Tell your sound person, then press “Songs”\.$/);
  check("mic lost: switch back on Off", await waitFor(`return document.querySelector('[data-mode="off"]').getAttribute("aria-checked") === "true"`));
  await shot("16-simple-red-mic-lost");
  await runbook("row 1 (red)", "no-audio-device");
  await songs();
  await light("amber", "starting again clears row 1", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
  await off();
  await light("grey", "Off stops listening", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);
  check("Off called stop_listening", (await calls("stop_listening")) === 5 && !(await ev(`return __mock.st.running`)));
  // One toggle at a time (start_listening takes 300 ms in the mock): two clicks on Songs
  // in one tick start once; Off clicked 150 ms after Songs still ends stopped.
  const starts = await calls("start_listening");
  await ev(`const b = document.querySelector('[data-mode="songs"]'); b.click(); b.click(); return true`);
  check("two clicks on Songs: the health check opens, Songs shown", (await checkOpen()) && (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  await ev(`const b = document.getElementById("h-start"); b.click(); b.click(); return true`);
  check("Songs shows at once while starting", (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  await light("amber", "two clicks on Songs: listening", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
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
  await light("grey", "Off 150 ms after Songs: grey", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);
  await runbook("row 4 (grey)", null);
  // Row 3, the voice model missing (grey, not red): its link is the model runbook.
  await ev(`__mock.models.forEach((m) => (m.loaded = false)); return true`);
  await light("grey", "row 3 (no model)", /^I need one file first\. Press “Advanced mode”, then “Set-up”, and do step 3\.$/);
  await runbook("row 3 (grey)", "model-missing");
  await shot("17-simple-grey-model-missing");
  await ev(`__mock.models[0].loaded = true; return true`);
  await light("grey", "model back: row 4", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);

  // 6. Make a help file: every file is shown before anything is written; Save writes
  // the zip (without the words file when its box is unchecked), then opens the e-mail draft.
  const helpShown = () => ev(`return document.getElementById("help").checkVisibility()`);
  const helpFiles = () => ev(`return [...document.querySelectorAll("#help-files summary")].map((s) => s.textContent.split(" (")[0]).join("|")`);
  const helpMsg = () => ev(`return document.getElementById("help-msg").textContent`);
  const helpReady = (n) => waitFor(`return !document.getElementById("help-save").disabled && document.querySelectorAll("#help-files li").length === ${n}`);
  const ALL = "diagnostic-report.json|operator-settings.json|words-last-2-minutes.txt";
  const startsBeforeHelp = await calls("start_listening");
  await space("#s-help"); // Space presses Make a help file; it must not reach the Listen shortcut
  check("Space on Make a help file opens the review screen", await waitFor(`return document.getElementById("help").checkVisibility()`));
  check("Space on Make a help file: no start_listening", (await calls("start_listening")) === startsBeforeHelp && !(await ev(`return __mock.st.running`)));
  check("Save waits for the files", await ev(`return document.getElementById("help-save").disabled`));
  // Tab cannot reach Simple mode's switch behind the review, so Enter on it cannot start listening.
  check("review open: Simple mode behind it is inert", await ev(`return document.getElementById("simple").inert`));
  const { tab, walk, walkIs, reset } = walker(kit);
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
  // The dialog stops main.js's shortcut keys wherever focus is, like the guide.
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
  check("after saving: the path and what to do are shown, word for word", /^Saved .+\.zip\. Your e-mail program opens now\. Type your tech lead's address, drag the file in, and send it\.$/.test(await helpMsg()), await helpMsg());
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
  // open unless the error starts with "folder: ".
  for (const [err, want] of [["no mail program", /^Saved .+\.zip\. Its folder is open, but voxxa couldn't open your e-mail program\. Send that file to your tech lead yourself\.$/],
    ["folder: no Explorer", /^Saved .+\.zip\. voxxa couldn't open its folder\. Send that file to your tech lead yourself\.$/]]) {
    await ev(`__mock.st.help.openError = ${JSON.stringify(err)}; return true`);
    await click("#s-help");
    await helpReady(3);
    await click("#help-save");
    check(`e-mail step fails (${err}): the message says what is open, word for word`, await waitFor(`return ${want}.test(document.getElementById("help-msg").textContent)`, 3000), await helpMsg());
    check(`e-mail step fails (${err}): the error's text stays off the card`, !(await helpMsg()).includes(err));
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
  check("Make a help file never writes without Save", (await calls("write_help_bundle")) === 5 && (await ev(`return __mock.st.help.written.length`)) === 4);
  await onlySimple("after Make a help file");

  // 7. Advanced: every old panel, unchanged, one click away.
  await click("#s-advanced");
  check("Slides panel shown", await visible("#section-home"));
  for (const [sel, what] of [["#slide-view", "slide previews"], ["#listen-btn", "Listen"], ["#stage-btn", "stage display"], ["#blank-btn", "Blank"], ["#export-setlist-btn", "setlist export"]]) {
    check(`Advanced → Slides: ${what}`, await visible(sel));
  }
  await ev(`__mock.emit("song-detection", { rows: [{ song_title: "Alpha Hymn", probability: 0.7 }] }); return true`);
  check("Advanced → Slides: confidence bars", await waitFor(`return document.getElementById("detect-section").checkVisibility()`));
  await shot("22-advanced-slides");
  // On #app while Off, Space does nothing; with a button focused (not the pill) B still blanks and → still
  // steps, since the button skip sits inside Space's case only.
  await spaceDoesNothing("#app, Off");
  const [blanks, steps] = [await calls("blank_manual"), await calls("step_manual")];
  await keyOn("#stage-btn", "b", "KeyB", 66);
  await keyOn("#stage-btn", "ArrowRight", "ArrowRight", 39);
  check("With a button focused, B sends 1 blank_manual and → sends 1 step_manual", (await waitFor(`return __mock.calls.filter((c) => c.cmd === "blank_manual").length === ${blanks + 1} && __mock.calls.filter((c) => c.cmd === "step_manual").length === ${steps + 1}`, 2000)), `${await calls("blank_manual")} ${await calls("step_manual")}`);
  await ev(`document.activeElement.blur(); return true`);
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
  // page has lost its song list. Row 9 has no position then: the title alone.
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.st.running = true; __mock.st.machine = "listening"; return true`);
  await light("amber", "after a reload mid-song: listening", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
  await ev(`__mock.goto(3); return true`);
  await light("green", "row 9 after a reload: no position", /^Bravo Hymn$/);
  check("after a reload: the song's title, no slide count", (await ev(`return document.getElementById("s-song").textContent + " / " + document.getElementById("s-slide").textContent`)) === "Bravo Hymn / ");
  await shot("26-simple-reload-mid-song");

  // 9. WorshipTools Presenter: found by its process, used at once in step 2, the two
  // amber asks word for word, no blank, and its key profile reconnected after a restart.
  // The mock presses no key; titles are placeholders.
  const WT = { kind: "keystroke", keystroke_profile: "worship_tools_presenter", host: "", port: 0, name: "WorshipTools Presenter", source: "process" };
  await setup.worshipToolsFound({ ...kit, WT });
  await click("#s-simple");
  // The page has no song list since the reload in section 8, so row 9 has no position.
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.st.running = true; __mock.goto(0); return true`);
  await light("green", "WorshipTools: following", /^Alpha Hymn$/);
  await ev(`__mock.presenterError("Bring WorshipTools Presenter to the front."); return true`);
  await light("amber", "WorshipTools: the guard's sentence, word for word", /^Bring WorshipTools Presenter to the front\.$/);
  await runbook("WorshipTools guard (amber)", null);
  // No red toast anywhere: the class main.js gives an error toast is "toast-error".
  const noRedToast = async (after) => check(`WorshipTools: no red toast after ${after}`, await ev(`return document.querySelectorAll(".toast.toast-error").length === 0`),
    await ev(`return [...document.querySelectorAll(".toast")].map((t) => t.className + ": " + t.textContent).join(" | ")`));
  await noRedToast("the guard's sentence");
  await shot("28-simple-amber-bring-to-front");
  await ev(`__mock.goto(1); return true`);
  await light("green", "a delivered slide clears the guard's sentence", /^Alpha Hymn$/);
  // A song change, as commands::dispatch now sends it: the new song's first slide recorded and
  // told (slide-advanced), then the ask. The light shows the ask; the song line moves on.
  await ev(`__mock.goto(2); __mock.presenterError('Put "Bravo Hymn" live in Presenter.'); return true`);
  await light("amber", "WorshipTools: the song-change ask, word for word", /^Put "Bravo Hymn" live in Presenter\.$/);
  check("WorshipTools: the song line follows the new song with the ask", await waitFor(`return document.getElementById("s-song").textContent === "Bravo Hymn"`, 2000), await ev(`return document.getElementById("s-song").textContent`));
  await noRedToast("the song-change ask");
  await runbook("WorshipTools song change (amber)", null);
  check("WorshipTools: the light says the asks, so no toast repeats them", await ev(`return document.querySelectorAll(".toast").length === 0`));
  await shot("29-simple-amber-put-song-live");
  await ev(`__mock.goto(3); return true`);
  await light("green", "the next slide inside the song clears the ask", /^Bravo Hymn$/);
  // A prayer: the backend skips the blank (no presenter-error); the light says the screen stays.
  await ev(`__mock.machine("blank_hold", true); return true`);
  await light("amber", "WorshipTools: can't clear the screen", /^I can't empty the screen in WorshipTools Presenter, so the last slide stays up\.$/);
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
  // While voxxa follows, Connect is refused before anything connects, and Settings shows the refusal as it is.
  await ev(`__mock.st.running = true; __mock.st.following = 0; return true`);
  await click("#connect-presenter-btn");
  const refusal = await waitFor(`const t = document.getElementById("presenter-status").textContent; return t !== "Connecting..." && t`, 2000);
  check("Connect while following shows the refusal word for word", refusal === "Stop following first, then connect.", refusal);
  await ev(`__mock.st.running = false; return true`);
  await sleep(1200); // Simple mode's 1 s status poll sees the session gone
  await click("#s-simple");

  // Check for updates: only in Advanced > Settings, never by itself; every state
  // comes from a scripted answer (the mock makes no network call).
  check("no update check without a click (since this load, Settings opened above)", (await calls("check_for_update")) === 0 && (await calls("install_update")) === 0);
  check("Simple mode shows no update control", !(await visible("#update-check")));
  await click("#s-advanced");
  await click('.tab[data-tab="settings"]');
  const upd = () => ev(`return document.getElementById("update-text").textContent`);
  const updButtons = () => ev(`return [...document.querySelectorAll("#update-actions button")].map((b) => b.textContent).join("|")`);
  const updIs = (text, ms = 3000) => waitFor(`return document.getElementById("update-text").textContent === ${JSON.stringify(text)}`, ms);
  const LISTENING = "Stop listening first. voxxa never checks for updates while it is listening.";
  const OWN = `voxxa ${shown(JSON.parse(fs.readFileSync(path.join(ROOT, "package.json"), "utf8")).version)}`;
  check("Updates: idle says when voxxa checks", /only when you press Check for updates/.test(await upd()) && (await updButtons()) === "Check for updates", await upd());
  check("Updates: the window says which version it is, before anybody asks for one", (await ev(`return document.querySelector("#update-actions .helper-sub").textContent`)) === OWN, OWN);
  await shot("33-updates-idle");
  await ev(`__mock.st.update.delay = 800; return true`);
  await click("#update-check");
  check("Updates: checking, with no button to press twice", await waitFor(`return document.getElementById("update-text").textContent === "Checking for updates…" && !document.querySelector("#update-actions button")`, 1000));
  await shot("34-updates-checking");
  check("Updates: up to date", await updIs("voxxa 0.1.0 is up to date."), await upd());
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
  check("Updates: available, with Install", (await updIs("voxxa 0.2.0 is available. You have 0.1.0.")) && (await updButtons()) === "Install 0.2.0…|Check for updates", await updButtons());
  await shot("38-updates-available");
  await click("#update-install");
  check("Updates: install asks first and says voxxa will restart", (await upd()) === "Install voxxa 0.2.0 now? voxxa will close, install the update and start again." && (await updButtons()) === "Install and restart|Not now", await upd());
  check("Updates: asking installs nothing", (await calls("install_update")) === 0);
  await shot("39-updates-confirm");
  await click("#update-cancel");
  check("Updates: Not now goes back, nothing installed", (await upd()) === "voxxa 0.2.0 is available. You have 0.1.0." && (await calls("install_update")) === 0);
  await ev(`__mock.st.update.delay = 800; return true`);
  await click("#update-install");
  await click("#update-confirm");
  check("Updates: installing, with no button", await waitFor(`return /^Downloading and installing voxxa 0\\.2\\.0\\. voxxa will start again by itself\\.$/.test(document.getElementById("update-text").textContent) && !document.querySelector("#update-actions button")`, 1000));
  check("Updates: install_update gets the confirmed version", await waitFor(`return __mock.calls.some((c) => c.cmd === "install_update" && c.args.version === "0.2.0")`, 2000));
  check("Updates: install refused once listening started", await updIs(LISTENING), await upd());
  check("Updates: one check per click, no more", (await calls("check_for_update")) === 4, String(await calls("check_for_update")));
  await click("#s-simple");

  // 12. The shipped look on
  // tokens v2 with the ring teal, read from computed styles on a fresh load. Screenshots per state at 420 px and
  // at 200 % (210 CSS px at scale 2), titles only: the stage gets no slide text.
  const ACCENT = "rgb(9, 194, 199)", ON_ACCENT = "rgb(8, 13, 14)", DANGER = "rgb(239, 68, 68)";
  const NAME = `const name = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + (e.className && typeof e.className === "string" ? "." + e.className.trim().split(/\\s+/).join(".") : "");`;
  // Every visible element painting --danger as text, fill, border or ring, by name: red is only for stop and problems.
  const reds = () => ev(`${NAME} return [...document.querySelectorAll("*")].filter((e) => e.checkVisibility()).filter((e) => { const cs = getComputedStyle(e);
    return [cs.color, cs.backgroundColor, cs.borderTopColor, cs.outlineColor].includes(${JSON.stringify(DANGER)}); }).map(name);`);
  // Every element in the scope whose transition or animation runs (a duration above 0), by name.
  const movingIn = (scope) => ev(`${NAME} const runs = (v) => v.split(",").some((d) => parseFloat(d) > 0);
    return [...document.querySelectorAll(${JSON.stringify(scope)})].filter((e) => !e.matches(".s-mark-working") && e.checkVisibility()).filter((e) => { const cs = getComputedStyle(e); return runs(cs.transitionDuration) || (cs.animationName !== "none" && runs(cs.animationDuration)); }).map(name);`);
  // The one allowed loop: the working mark, .s-mark-working, which movingIn leaves out; animating() counts
  // every element in #simple whose animation is running now (a hidden mark has none), so the mark's rule is proven on its own.
  const animating = () => ev(`return [...document.querySelectorAll("#simple, #simple *")].filter((e) => e.getAnimations().length > 0).length`);
  const style = (sel, prop) => ev(`return getComputedStyle(document.querySelector(${JSON.stringify(sel)})).${prop}`);
  // STOP FOLLOWING is the one red control: it paints --danger whenever the Run card shows.
  const noRed = async (when) => { const r = (await reds()).filter((n) => !/\.toast-error|^button#run-stop\b|^button#listen-btn\b.*\.active/.test(n)); check(`${when}: no red outside the red rows`, r.length === 0, JSON.stringify(r)); };
  const metrics = (w, h, scale) => send("Emulation.setDeviceMetricsOverride", { width: w, height: h, deviceScaleFactor: scale, mobile: false });
  const shots = async (name) => { await shot(`420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  // The diagnostic report's textarea keeps its monospace on purpose (a report to paste); every other control is in the page's font.
  const uaFont = await ev(`${NAME} const f = getComputedStyle(document.body).fontFamily; return [...document.querySelectorAll("button, input, select, textarea")].filter((e) => !e.classList.contains("modal-text") && getComputedStyle(e).fontFamily !== f).map(name)`);
  check("every control uses the body's font", uaFont.length === 0, JSON.stringify(uaFont));
  await light("grey", "Ready, grey (the four light colours unchanged)", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);
  await noRed("grey");
  check("The selected mode is the accent with dark text", (await style('[data-mode="off"]', "backgroundColor")) === ACCENT && (await style('[data-mode="off"]', "color")) === ON_ACCENT, `${await style('[data-mode="off"]', "backgroundColor")} ${await style('[data-mode="off"]', "color")}`);
  check("Make a help file is secondary, not red", (await style("#s-help", "borderTopColor")) === "rgba(255, 255, 255, 0.4)", await style("#s-help", "borderTopColor"));
  check("The switch's corners are concentric", (await style(".s-switch", "borderTopLeftRadius")) === "12px" && (await style('[data-mode="off"]', "borderTopLeftRadius")) === "7px", `${await style(".s-switch", "borderTopLeftRadius")} ${await style('[data-mode="off"]', "borderTopLeftRadius")}`);
  await sleep(1300); // the hero's one settle (500 ms + 3 × 140 ms) is over by now, and its class with it
  check("Nothing in Simple mode moves (the constant tier)", (await movingIn("#simple, #simple *")).length === 0, JSON.stringify(await movingIn("#simple, #simple *")));
  check("the opening is over and leaves no animation (1.2 s after launch)", (await movingIn(".s-mark")).length === 0 && (await animating()) === 0 && !(await ev(`return !!document.querySelector(".s-enter")`)), JSON.stringify(await movingIn(".s-mark")));
  // The header: one row of at most 56 px, the mark alone under 640 px, two labelled circle tools reading
  // the agreed labels; the switch stays the flags' anchor; at 210 px the help tool keeps its name as aria-label only, and "Advanced mode", which sentences name, stays as text.
  check("the header is one row, at most 56 px, with the mark and two labelled tools", await ev(`const h = document.querySelector(".s-head").getBoundingClientRect(); return h.height <= 56 && !!document.querySelector(".s-head .s-tool .s-label") && document.getElementById("s-advanced").textContent.trim() === "Advanced mode" && getComputedStyle(document.querySelector(".s-wordmark")).display === "none" && document.querySelector(".s-head img").getAttribute("alt") === "voxxa"`), await ev(`return document.querySelector(".s-head").getBoundingClientRect().height`));
  check("the strip and the rule are gone; the hero shows while Off, under 320 px", await ev(`const m = document.querySelector(".s-mark"); return !document.querySelector(".s-strip") && !document.querySelector(".s-rule") && m.checkVisibility() && m.getBoundingClientRect().height <= 320 && m.getBoundingClientRect().height > 100`), await ev(`return document.querySelector(".s-mark").getBoundingClientRect().height`));
  check("the switch is the flags' anchor", await ev(`return document.querySelector(".s-switch").hasAttribute("data-flag-anchor") && !document.querySelector(".s-rule") && !document.querySelector("#simple [data-flag-anchor]:not(.s-switch)")`));
  await metrics(210, 300, 2); await sleep(200);
  check("at 210 the help label hides, “Advanced mode” stays, and the tools keep their names", await ev(`return document.getElementById("s-help").innerText.trim() === "" && document.getElementById("s-advanced").innerText.trim() === "Advanced mode" && document.getElementById("s-advanced").getBoundingClientRect().height >= 44 && document.getElementById("s-advanced").getAttribute("aria-label") === "Advanced mode" && document.getElementById("s-help").getAttribute("aria-label") === "Make a help file" && document.querySelector(".s-head").getBoundingClientRect().height <= 56`), await ev(`return document.querySelector(".s-head").getBoundingClientRect().height`));
  await metrics(420, 600, 1); await sleep(200);
  // The switch: first after the header, 44 px radios in a switch of 52 plus its border, ArrowRight moves focus to
  // Songs and chooses nothing, the disabled third radio explains itself to assistive tech.
  check("the switch follows the header and precedes the status card", await ev(`const kids = [...document.getElementById("simple").children].filter((e) => !e.hidden && !e.matches(".s-grain")); return kids[0].matches(".s-head") && kids[1].matches(".s-switch")`), await ev(`return [...document.getElementById("simple").children].map((e) => e.className || e.id).join(" > ")`));
  check("the radios are 44 px and the switch 52 plus its border", await ev(`const r = document.querySelector(".s-switch").getBoundingClientRect(), b = document.querySelector("[data-mode=songs]").getBoundingClientRect(); return Math.round(b.height) === 44 && Math.round(r.height) >= 52 && Math.round(r.height) <= 55`), await ev(`return [document.querySelector(".s-switch").getBoundingClientRect().height, document.querySelector("[data-mode=songs]").getBoundingClientRect().height].join(" ")`));
  const startsBeforeArrow = await calls("start_listening");
  await ev(`document.querySelector('[data-mode="off"]').focus(); return true`);
  for (const type of ["keyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key: "ArrowRight", code: "ArrowRight", windowsVirtualKeyCode: 39, nativeVirtualKeyCode: 39 });
  check("ArrowRight moves focus to Songs and starts nothing", (await ev(`return document.activeElement.dataset.mode === "songs"`)) && (await calls("start_listening")) === startsBeforeArrow && !(await visible("#health")), await ev(`return document.activeElement.dataset.mode`));
  for (const type of ["keyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key: "ArrowRight", code: "ArrowRight", windowsVirtualKeyCode: 39, nativeVirtualKeyCode: 39 });
  check("ArrowRight from Songs skips the disabled radio and wraps to Off", await ev(`return document.activeElement.dataset.mode === "off"`), await ev(`return document.activeElement.dataset.mode`));
  check("the third radio explains itself to assistive tech", await ev(`const b = document.querySelector("[data-mode=scripture]"); return b.disabled && document.getElementById(b.getAttribute("aria-describedby")).textContent === "Scripture is not built yet"`));
  await ev(`document.activeElement.blur(); return true`);
  await shots("01-simple-grey-ready");
  // A keyboard focus stop shows the 2 px ring in the accent, 2 px out.
  await ev(`if (document.activeElement) document.activeElement.blur(); return true`);
  await send("Input.dispatchKeyEvent", { type: "keyDown", ...tab });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...tab });
  const ring = await ev(`const e = document.activeElement, cs = getComputedStyle(e); return { on: e.id || e.textContent.trim(), width: cs.outlineWidth, style: cs.outlineStyle, color: cs.outlineColor, offset: cs.outlineOffset }`);
  check("A Tab stop shows the 2 px accent ring", ring.width === "2px" && ring.style === "solid" && ring.color === ACCENT && ring.offset === "2px", JSON.stringify(ring));
  await ev(`document.activeElement.blur(); return true`);
  await songs();
  await light("amber", "Listening, amber", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
  check("Songs selected is the accent with dark text", (await style('[data-mode="songs"]', "backgroundColor")) === ACCENT && (await style('[data-mode="songs"]', "color")) === ON_ACCENT);
  await noRed("amber");
  await shots("02-simple-amber-listening");
  await ev(`__mock.goto(3); return true`);
  await light("green", "Following, green", /^Bravo Hymn$/);
  await noRed("green");
  await shots("03-simple-green-following");
  // Advanced while listening: the badge is the accent with its word; the one control is the red STOP.
  await click("#s-advanced");
  // The name and the status pill keep main's separation (0 px once `.logo img`'s margin went).
  const pillGap = await ev(`return document.getElementById("status-badge").getBoundingClientRect().left - document.querySelector("#app .logo").getBoundingClientRect().right`);
  check("The name and the status pill are 12 px apart, not touching", pillGap >= 12, `${pillGap} px`);
  // The badge carries the agreed word while following ("Following" here); its look is the accent, never red.
  check("The listening badge is the accent with dark text", (await ev(`return document.getElementById("status-badge").classList.contains("listening")`)) && (await style("#status-badge", "backgroundColor")) === ACCENT && (await style("#status-badge", "color")) === ON_ACCENT, `${await style("#status-badge", "backgroundColor")} ${await style("#status-badge", "color")} ${await ev(`return document.getElementById("status-badge").className`)}`);
  check("The control while following is STOP, red with white text, still", (await style("#listen-btn", "backgroundColor")) === "rgb(239, 68, 68)" && (await style("#listen-btn", "color")) === "rgb(255, 255, 255)" && (await style("#listen-btn", "animationName")) === "none");
  // A hold reads amber in Advanced as on the stage (the badge and the stage chip carry the same words); dark text (--on-status).
  for (const [state, blank] of [["inter_verse_silence", false], ["blank_hold", true]]) {
    await ev(`__mock.machine(${JSON.stringify(state)}, ${blank}); return true`);
    const b = { fill: await style("#status-badge", "backgroundColor"), ink: await style("#status-badge", "color"), word: await ev(`return document.getElementById("status-badge").textContent`) };
    check(`The Advanced badge in ${state} is amber with dark text`, b.fill === "rgb(245, 158, 11)" && b.ink === "rgb(8, 13, 14)", JSON.stringify(b));
  }
  await ev(`__mock.machine("singing", false); return true`);
  check("Following again, the badge is the accent again", (await style("#status-badge", "backgroundColor")) === ACCENT);
  await noRed("Advanced, listening");
  const movers = await movingIn("*");
  check("Only toasts and the edit hint may animate", movers.every((n) => /\.toast|\.edit-hint/.test(n)), JSON.stringify(movers));
  await click('.tab[data-tab="settings"]');
  await shots("04-advanced-settings-listening");
  await click('.tab[data-tab="models"]');
  await shots("05-advanced-models");
  await click('.tab[data-tab="home"]');
  await click("#s-simple");
  await ev(`__mock.machine("blank_hold", true); return true`); // the microphone goes during a hold
  await ev(`__mock.micLost(); return true`);
  await light("red", "Mic lost, red", /^I lost the sound, so you're in charge now\. Tell your sound person, then press “Songs”\.$/);
  check("A stop during a hold leaves the badge Off on ok, not amber", (await ev(`return document.getElementById("status-badge").className`)) === "status-badge ready" && (await style("#status-badge", "backgroundColor")) === "rgb(34, 197, 94)", await ev(`return document.getElementById("status-badge").className`));
  // The lost microphone is a problem: the light and main.js's error toast are the only reds.
  const redRow = await reds();
  check("red row: the light (and the problem's toast) are the only reds", redRow.includes("span#s-light.s-light.red") && redRow.every((n) => /^span#s-light\.|\.toast-error/.test(n)), JSON.stringify(redRow));
  check("What to do takes the corner on a red row", await ev(`const b = document.getElementById("s-runbook"), c = document.querySelector(".s-status"); return b.checkVisibility() && c.contains(b) && getComputedStyle(b).position === "absolute" && b.getBoundingClientRect().height >= 44`));
  await shots("06-simple-red-mic-lost");
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  check("Under reduced motion nothing on the main page moves", (await movingIn("*")).length === 0, JSON.stringify(await movingIn("*")));
  await send("Emulation.setEmulatedMedia", MOTION_ON);
  // The overlay cards (Make a help file, the first run) on surface 3 over the scrim; the review without a words record,
  // so the screenshot carries titles and file names only.
  await ev(`__mock.st.help.words = null; return true`);
  await click("#s-help");
  await helpReady(2);
  check("The review is an overlay card on the scrim", (await style("#help", "backgroundColor")) === "rgba(8, 13, 14, 0.92)" && (await style("#help .fr-card", "backgroundColor")) === "rgb(29, 39, 40)", `${await style("#help", "backgroundColor")} ${await style("#help .fr-card", "backgroundColor")}`);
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
  // With heard_voice (get_status, read by the 1 s poll): each conductor state's label, and
  // with nothing heard yet every held state says "Holding (no signal)", singing included.
  const stageHeard = async (heard, state, blank, want) => {
    await ev(`__mock.st.heardVoice = ${heard}; return true`);
    await sleep(1300);
    await ev(`__mock.machine(${JSON.stringify(state)}, ${blank}); return true`);
    check(`stage: heard_voice ${heard}, ${state}: the chip says ${want}`, await waitFor(`return document.getElementById("stage-state").textContent === ${JSON.stringify(want)}`, 2000), await ev(`return document.getElementById("stage-state").textContent`));
  };
  await stageHeard(false, "blank_hold", true, "Holding (no signal)");
  await shots("12b-stage-nothing-heard");
  await stageHeard(false, "singing", false, "Holding (no signal)");
  await stageHeard(true, "singing", false, "Following");
  await stageHeard(true, "inter_verse_silence", false, "Holding (no signal)");
  await stageHeard(true, "listening", false, "Listening");
  await stageHeard(true, "blank_hold", true, "Holding (interpreting signal)");
  // At 200 % in the stage's own 520 × 480 the longest label wraps inside its chip, never clipped or past the edge.
  await metrics(260, 240, 2);
  await sleep(200);
  const fits = await ev(`const e = document.getElementById("stage-state"), r = e.getBoundingClientRect(); return [e.scrollWidth <= e.clientWidth, r.right <= innerWidth, r.left >= 0]`);
  check("stage: at 200 % the longest label fits its chip and the window", fits.every(Boolean), JSON.stringify(fits));
  await shot("12c-stage-longest-label-200pct");
  await metrics(420, 600, 1);
  await sleep(200);
  await chip("listening", false, ACCENT, "the accent");
  check("stage: nothing moves (the constant tier)", (await movingIn("*")).length === 0, JSON.stringify(await movingIn("*")));
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  check("stage: under reduced motion nothing moves", (await movingIn("*")).length === 0);
  await send("Emulation.setEmulatedMedia", MOTION_ON);
  const stageTexts = await ev(`return [document.getElementById("stage-current-text").textContent, document.getElementById("stage-song").textContent]`);
  check("stage: titles only on the page", stageTexts[0] === "—" && stageTexts[1] === "Bravo Hymn", JSON.stringify(stageTexts));
  await sleep(500);
  await shot("40-stage-under-csp");

  await send("Emulation.setDeviceMetricsOverride", { width: 420, height: 600, deviceScaleFactor: 1, mobile: false });

  // 12. The health check page (src/health/): opens from Simple mode when Songs is chosen, before
  // listening starts; its codes come from the mocked check_ready and its words from src/health/logic.js (pinned word
  // for word in tests/gui/health_logic.test.mjs). Three colours from scripted codes, the STOP key test through the operator
  // trace, Start Songs disabled only on a red Slides-app row, Not now and Esc back to Off; screenshots at 420 px and
  // at 200 % (210 CSS px at scale 2); titles only, no slide text, no shadow line.
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  const hText = () => ev(`return document.getElementById("health").innerText`);
  const hRows = () => ev(`return [...document.querySelectorAll("#h-rows > li")].map((li) => li.querySelector(".h-dot").dataset.colour + " | " + li.querySelector(".h-name").textContent + " | " + li.querySelector(".h-text").textContent)`);
  const hStyle = (sel, prop) => ev(`return getComputedStyle(document.querySelector(${JSON.stringify(sel)})).${prop}`);
  const hShots = async (name) => { await shot(`health-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`health-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const setHealth = (rows, fresh = [], part = []) => ev(`Object.assign(__mock.st.health.result, ${JSON.stringify({ rows, new: fresh, part })}); return true`);
  const hAfter = () => ev(`return [...document.querySelectorAll("#h-rows p.h-songs")].map((p) => p.textContent).join(" || ")`);
  const hSongs = () => ev(`return [...document.querySelectorAll("#h-rows .h-songs li")].map((li) => li.textContent)`);
  // The window holds the songs, and FreeShow is connected: the page names both, the check knows neither.
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: __mock.st.songs })); __mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; localStorage.removeItem("voxxa.presenterForm"); return true`); // no other app saved, which Check again would go back to
  // Green needs the STOP key test (the HOLD test's row): the page opens with the grey "not yet" row (a note),
  // so the top line is "with a note" first.
  await setHealth([[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [5, 0, 0], [0, 1, 0]]);
  await click('[data-mode="songs"]');
  check("health: Songs opens the page before listening, nothing started", (await checkOpen()) && !(await ev(`return __mock.st.running`)) && (await calls("check_ready")) >= 1 && (await ev(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked")`)) === "true");
  check("health: no default focus on a button", await ev(`return !document.activeElement || document.activeElement.tagName !== "BUTTON"`));
  check("health: the grey key test row is a note", (await ev(`return document.getElementById("h-top-line").textContent`)) === "Read these lines first. Then you're ready." && (await hRows()).includes(KEY_ROW(5)), (await hRows()).join(" || "));
  check("health: the amber band is dark text on --warn (a hold is amber)", (await hStyle("#h-top", "backgroundColor")) === "rgb(245, 158, 11)" && (await hStyle("#h-top", "color")) === ON_ACCENT, `${await hStyle("#h-top", "backgroundColor")} ${await hStyle("#h-top", "color")}`);
  await hShots("01-amber-key-not-yet");
  // A PC without a pedal or key: one press, by keyboard here, and this PC remembers it; the answer can be taken back.
  const key = async (k, vk, text) => { const e = { key: k, code: k, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk }; await send("Input.dispatchKeyEvent", { type: "keyDown", text, ...e }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...e }); };
  const stopKey = async (code, top) => ({ row: (await hRows())[code === 5 ? 0 : 4] === KEY_ROW(code), // the question stands first
    top: (await ev(`return document.getElementById("h-top-line").textContent`)) === top, focus: await ev(`return document.activeElement.id`), kept: await ev(`return localStorage.getItem("voxxa.noStopKey")`) });
  const same = (got, want) => JSON.stringify(got) === JSON.stringify(want);
  await ev(`document.getElementById("h-stop").focus(); return true`);
  await key("Enter", 13, "\r");
  let sk = await stopKey(2, "Everything's ready.");
  check("health: No, or not sure: the row is green, the top line drops its note, the focus is on We do have one", same(sk, { row: true, top: true, focus: "h-stop", kept: "true" }), `${JSON.stringify(sk)} ${(await hRows())[4]}`);
  check("health: a screen reader hears the row's sentence with the button", await ev(`const b = document.getElementById("h-stop"), d = document.getElementById(b.getAttribute("aria-describedby")); return b.tagName === "BUTTON" && !!d && d.textContent.startsWith("That's fine.")`));
  await hShots("01b-no-stop-key");
  await click("#h-close");
  await click('[data-mode="songs"]');
  await checkOpen();
  check("health: this PC remembers it: the next check does not ask", (await hRows())[4] === KEY_ROW(2), (await hRows())[4]);
  await ev(`document.getElementById("h-stop").focus(); return true`);
  await key("Enter", 13, "\r");
  sk = await stopKey(5, "Read these lines first. Then you're ready.");
  check("health: We do have one: the row asks again and nothing is kept, the focus stays on the button", same(sk, { row: true, top: true, focus: "h-stop", kept: null }), `${JSON.stringify(sk)} ${(await hRows())[4]}`);
  await click("#h-stop");
  await ev(`__mock.hold(3, 0); return true`);
  await waitFor(`return document.getElementById("h-rows").textContent.includes("STOP works.")`, 2000);
  sk = await stopKey(0, "Everything's ready.");
  check("health: a STOP key pressed after all: the row says that it works, and nothing is kept", sk.row && sk.top && sk.kept === null, `${JSON.stringify(sk)} ${(await hRows())[4]}`);
  await click("#h-close");
  await click('[data-mode="songs"]');
  await checkOpen();
  // The row tests the STOP key. HOLD's traces (1, 2) and a STOP from the screen (source 2) or the HTTP
  // API (source 1) leave it as it was; only the operator trace 3 from a key (source 0, F20) turns it green.
  await ev(`__mock.hold(1); __mock.hold(2); __mock.hold(3, 2); __mock.hold(3, 1); return true`);
  await sleep(300);
  check("health: HOLD's codes and a STOP from the screen or HTTP are not the key test", (await hRows()).includes(KEY_ROW(5)), (await hRows()).join(" || "));
  await ev(`__mock.hold(3, 0); return true`);
  check("health: F20 (trace 3, source 0): green", await waitFor(`return document.getElementById("h-top-line").textContent === "Everything's ready."`, 2000) && (await hRows()).includes(KEY_ROW(0)), (await hRows()).join(" || "));
  check("health: the green band is dark text on --ok", (await hStyle("#h-top", "backgroundColor")) === "rgb(34, 197, 94)" && (await hStyle("#h-top", "color")) === ON_ACCENT);
  check("health: the six rows, the words of the list", JSON.stringify(await hRows()) === JSON.stringify(["green | Sound | I can hear the sound well.", "green | Slides app | FreeShow, your slides app, is ready.", "green | Songs | I have 5 songs. The first one is Alpha Hymn.", "green | Songs I know | I know all of today's songs.", KEY_ROW(0), "green | Saving | I can save my notes from today."]), (await hRows()).join(" || "));
  check("health: every song learned: no title under Songs I know", (await hSongs()).length === 0, (await hSongs()).join());
  // The last session's pass p95: no line before a session this run, green to 1,000 ms, a note
  // past it, which the top line counts; it never blocks Start.
  check("health: no pass line before a session", !(await ev(`return document.getElementById("h-pass").checkVisibility()`)));
  await ev(`__mock.st.health.result.pass_p95 = 800; return true`);
  await click("#h-again");
  check("health: the pass line, green", await waitFor(`const p = document.getElementById("h-pass"); return p.checkVisibility() && p.dataset.colour === "green" && p.textContent === "This PC is fast enough." && document.getElementById("h-top-line").textContent === "Everything's ready."`, 2000), await ev(`return document.getElementById("h-pass").textContent`));
  await ev(`__mock.st.health.result.pass_p95 = 2300; return true`);
  await click("#h-again");
  check("health: a slow PC is a note in the line and at the top", await waitFor(`const p = document.getElementById("h-pass"); return p.dataset.colour === "amber" && p.textContent === "This PC is slow, so I may change slides late. Keep an eye on the screen while they sing." && document.getElementById("h-top-line").textContent === "Read these lines first. Then you're ready."`, 2000), await ev(`return document.getElementById("h-pass").textContent`));
  check("health: it does not block Start", !(await ev(`return document.getElementById("h-start").disabled`)));
  await hShots("02b-pass-slow");
  await ev(`__mock.st.health.result.pass_p95 = null; return true`);
  // FreeShow configured (the saved form) while a keystroke driver is the active presenter (what a failed reconnect
  // falls back to): the Slides-app row goes red with what to do and Start Songs is refused.
  const savedForm = await ev(`return localStorage.getItem("voxxa.presenterForm")`);
  const savedPresenter = await ev(`return JSON.stringify(__mock.st.presenter)`);
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show" })); __mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; __mock.st.connectError = "not open"; return true`);
  await click("#h-again");
  check("health: FreeShow configured but keystroke active: the Slides-app row is red and Start is refused", await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("I can't find FreeShow, your slides app. Open it, then press “Check again”.")) && document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Not ready yet. Fix the first line, then press “Check again”."`, 2000), (await hRows()).join(" || "));
  await hShots("02c-presenter-mismatch");
  // The same for another app with a connection, by its own name: the keys that stand in for it go to any window, so Start is off.
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "pro_presenter7_rest", host: "127.0.0.1", port: 1025 })); return true`);
  await click("#h-again");
  check("health: another app that did not reconnect is named in the row, and Start is refused", await waitFor(`return document.querySelector("#h-rows .h-text").textContent.startsWith("I can't find ProPresenter 7.9+, your slides app. Open it, then press “Check again”.") && document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Not ready yet. Fix the first line, then press “Check again”."`, 2000), (await hRows()).join(" || "));
  await ev(`__mock.st.connectError = null; return true`);
  // Every other thing the row can say, each with the app's own name: what the driver is, the saved key profile, the check's code.
  const appRow = async (presenter, profile, code) => {
    await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "${presenter.kind}", keystroke_profile: ${JSON.stringify(profile)} })); __mock.st.presenter = ${JSON.stringify({ connected: true, ...presenter })}; return true`);
    await setHealth([[0, -12, 0], [code, 0, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
    const before = await calls("check_ready");
    await click("#h-again");
    await waitFor(`return __mock.calls.filter((c) => c.cmd === "check_ready").length > ${before} && document.getElementById("h-top").dataset.colour !== "idle"`, 2000);
    return (await hRows()).find((r) => r.includes("| Slides app |"));
  };
  const typing = { kind: "keystroke", display_name: "Keystroke (any app)" }, openSong = { kind: "open_song", display_name: "OpenSong (Automation API)" };
  for (const [presenter, profile, code, want] of [
    [openSong, null, 0, "green | Slides app | OpenSong, your slides app, is ready."],
    [openSong, null, 3, "red | Slides app | I can't find OpenSong, your slides app. Open it, then press “Check again”. What to do"],
    [typing, "worship_tools_presenter", 1, "amber | Slides app | WorshipTools Presenter is open. I can only change slides while its window is in front. After any click here, click the top of its window."],
    [typing, "worship_tools_presenter", 3, "red | Slides app | I can't find WorshipTools Presenter, your slides app. Open it, then press “Check again”. What to do"],
    [typing, "easy_worship", 5, "amber | Slides app | Is EasyWorship open? I can only change slides while its window is in front. After any click here, click the top of its window."],
    [typing, "universal", 5, "amber | Slides app | Is your slides app open? I can only change slides while its window is in front. After any click here, click the top of its window."],
  ]) { const got = await appRow(presenter, profile, code); check(`health: the Slides app row: ${want}`, got === want, got); }
  await setHealth([[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await ev(`${savedForm === null ? 'localStorage.removeItem("voxxa.presenterForm")' : `localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(savedForm)})`}; __mock.st.presenter = ${savedPresenter}; return true`);
  await click("#h-again");
  check("health: the saved form and presenter restored: green again, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Everything's ready." && !document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  check("health: the tech lead's rows are collapsed, numbers only", !(await ev(`return document.getElementById("h-tech").open`)) && (await ev(`return document.getElementById("h-hidden").textContent`)).includes("not measured"));
  check("health: no AI, no shadow, no slide text on the page", !/\bAI\b|shadow|echo foxtrot|golf hotel/i.test(await hText()));
  check("health: the live controls are at least 44 px tall", await ev(`return ["h-start", "h-again", "h-close"].every((id) => document.getElementById(id).getBoundingClientRect().height >= 44)`));
  check("health: nothing on the page moves (the constant tier)", (await movingIn("#health, #health *")).length === 0, JSON.stringify(await movingIn("#health, #health *")));
  await hShots("02-green");
  await metrics(210, 300, 2);
  await sleep(200);
  const band = await ev(`const t = document.getElementById("h-top-line"), b = document.getElementById("h-top"), r = document.createRange(); r.selectNodeContents(t); return [r.getBoundingClientRect().right, b.getBoundingClientRect().right - parseFloat(getComputedStyle(b).paddingRight)].map(Math.round)`);
  check("health: at 200 % the top line's longest word stays inside the band's own edge", band[0] <= band[1], band.join(" of "));
  await metrics(420, 600, 1);
  await sleep(200);
  await setHealth([[5, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await click("#h-again");
  check("health: the input Default is a note, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Read these lines first. Then you're ready." && !document.getElementById("h-start").disabled && document.querySelector("#h-rows .h-text").textContent === "I may be using the wrong microphone. Ask your sound person which one is right. Then press “Open Settings” and choose it. Open Settings"`, 2000), (await hRows()).join(" || "));
  // Amber: a quiet mic and two songs that voxxa does not know well yet, named under the sentence, of one of which it heard a part;
  // Start is allowed ("with a note" may start).
  await setHealth([[1, -30, 0], [1, 1, 0], [0, 3, 0], [1, 2, 3], [0, 0, 0], [0, 1, 0]], [0, 2], [2]);
  await click("#h-again");
  check("health: amber rows, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Read these lines first. Then you're ready." && !document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  check("health: the amber words", JSON.stringify(await hRows()) === JSON.stringify(["amber | Sound | The sound is very quiet. That's fine if nobody is singing yet. If they are, ask your sound person to turn it up.", "amber | Slides app | FreeShow is open. I can only change slides while its window is in front. After any click here, click the top of its window.", "amber | Songs I know | I don't know 2 songs well yet, so I may miss a slide. Keep an eye on the screen during these:", "green | Songs | I have 3 songs. The first one is Alpha Hymn.", KEY_ROW(0), "green | Saving | I can save my notes from today."]), (await hRows()).join(" || "));
  check("health: their titles stand under it, each with how much voxxa knows, and no word of a slide", JSON.stringify(await hSongs()) === JSON.stringify(["Alpha Hymn · Not heard yet", "Charlie Hymn · I know part of it"]) && !/alpha bravo|kilo lima/.test(await hText()), (await hSongs()).join());
  check("health: under them, once, what to do when a slide is missed, and that a rehearsal helps", (await hAfter()) === "Wrong slide? Take over with “Next” or “Back one”. Wrong song? Choose it in FreeShow. || I can learn these songs first. Press “Start rehearsal” and have the singers sing each one once.", await hAfter());
  check("health: nothing on the page says that voxxa only suggests", !/suggest|rehearsed|Today I'll/i.test(await hText()), await hText());
  check("health: no red on an amber page", (await reds()).filter((n) => /#health|\.h-/.test(n)).length === 0, JSON.stringify(await reds()));
  await hShots("03-amber");
  // The same line for an app that only gets key presses.
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`);
  await setHealth([[0, -12, 0], [1, 1, 0], [0, 3, 0], [1, 3, 3], [0, 0, 0], [0, 1, 0]], [0, 1, 2]);
  await click("#h-again");
  check("health: every song new, and an app that only gets key presses", await waitFor(`return document.querySelector("#h-rows > li:nth-child(2) .h-text").textContent === "I don't know today's songs well yet, so I may miss a slide. Keep an eye on the screen while they sing."`, 2000) && (await hSongs()).length === 3, (await hRows()).join(" || "));
  check("health: and there the pedal, never a button of this window", (await hAfter()).startsWith("Wrong slide? Take over with your pedal. || "), await hAfter());
  await hShots("03b-all-new-keys");
  // A long page keeps Start in the window (420 × 600), and a control with the focus is not under it; at 200 % they scroll together.
  await setHealth([[3, -70, 0], [1, 1, 0], [6, 2, 0], [1, 3, 3], [0, 0, 0], [3, 0, 0]], [0, 1, 2]);
  await click("#h-again");
  await waitFor(`return document.getElementById("h-rows").textContent.includes("I can't find the words to 2 songs")`, 2000);
  const foot = `const p = document.getElementById("health"), a = p.querySelector(".h-actions").getBoundingClientRect();`;
  check("health: with more rows than the window holds, Start is still in it", await ev(`${foot} p.scrollTop = 0; const s = document.getElementById("h-start").getBoundingClientRect(); return p.scrollHeight > p.clientHeight && s.top >= 0 && s.bottom <= innerHeight`), await ev(`${foot} return [p.scrollHeight, p.clientHeight, a.top, a.bottom].join(" ")`));
  check("health: a control with the focus is never under the buttons", await ev(`document.getElementById("health").scrollTop = 0; const e = document.querySelector("#h-tech summary"); e.focus(); await new Promise((r) => setTimeout(r, 100)); ${foot} const r = e.getBoundingClientRect(); return r.top >= 0 && r.bottom <= a.top`));
  await hShots("03c-long-page");
  await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; return true`);
  // Red: the mic and the slides app; only the red Slides-app row disables Start; the red rows link their runbooks.
  await setHealth([[3, -70, 0], [3, 0, 0], [3, 0, 0], [2, 0, 0], [0, 0, 0], [3, 0, 0]]);
  await click("#h-again");
  check("health: red, Start Songs disabled; the lines to fix are counted", await waitFor(`return document.getElementById("h-top-line").textContent === "Not ready yet. Fix the first 2 lines, then press “Check again”." && document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  check("health: the red words", JSON.stringify(await hRows()) === JSON.stringify(["red | Slides app | I can't find FreeShow, your slides app. Open it, then press “Check again”. What to do", "red | Songs | I don't have today's songs yet. Press “Choose today's songs”. Choose today's songs", "red | Sound | No sound is reaching me, so I can't change slides. Ask your sound person to check the cable to this PC. What to do", "red | Saving | The slides will work, but this PC may be full. After the service, tell the person who looks after it.", "amber | Songs I know | I'll look when I have today's songs.", KEY_ROW(0)]), (await hRows()).join(" || "));
  check("health: the red band has the same dark text as the amber one (5.2:1; white is 3.8:1)", (await hStyle("#h-top", "backgroundColor")) === DANGER && (await hStyle("#h-top", "color")) === "rgb(8, 13, 14)", await hStyle("#h-top", "color"));
  const runbooksBefore = await ev(`return __mock.st.runbooks.length`);
  await ev(`${PRESS} return press(document.getElementById("do-presentation-app-not-reachable"), "the Slides-app What to do");`);
  check("health: a red row's What to do opens its runbook", await waitFor(`return __mock.st.runbooks.length === ${runbooksBefore + 1} && __mock.st.runbooks.at(-1) === "presentation-app-not-reachable"`, 2000), await ev(`return JSON.stringify(__mock.st.runbooks)`));
  check("A What to do link inside a health sentence keeps the sentence's line height (no 44 px box in the text)", await ev(`const l = [...document.querySelectorAll("#h-rows .h-link")].filter((e) => e.checkVisibility()); return l.length === 3 && l.every((e) => e.getBoundingClientRect().height < 30)`), await ev(`return JSON.stringify([...document.querySelectorAll("#h-rows .h-link")].map((e) => Math.round(e.getBoundingClientRect().height)))`));
  await hShots("04-red");
  // A red mic alone does not block: only the Slides-app row does.
  await setHealth([[3, -70, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await click("#h-again");
  check("health: a red mic row alone leaves Start allowed, and the top line says so", await waitFor(`return document.getElementById("h-top-line").textContent === "Fix the first line if you can. You can still start." && !document.getElementById("h-start").disabled`, 2000));
  // The Songs row's codes against FreeShow. 6 missing and 7 changed are red, each with its count and the
  // "Refresh from FreeShow" link; the link re-slices the set (the mock hands the songs back), the window applies them, and
  // the check runs again. 8, slides over 3 lines, is a note. The words are pinned in health_logic.test.mjs.
  check("health: no Refresh link on a page without a set row", !(await ev(`return !!document.getElementById("h-refresh")`)));
  await setHealth([[0, -12, 0], [0, 1, 0], [7, 2, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await click("#h-again");
  check("health: FreeShow changed 2 songs: a red Songs row with the Refresh link, Start disabled (it blocks)", await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("2 songs were changed in FreeShow. Press “Refresh from FreeShow” to get the new words.")) && !!document.getElementById("h-refresh") && document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Not ready yet. Fix the first line, then press “Check again”."`, 2000), (await hRows()).join(" || "));
  check("health: the Refresh link keeps the sentence's line height", await ev(`return document.getElementById("h-refresh").getBoundingClientRect().height < 30`));
  await hShots("05a-set-changed"); // each of the set's states at the default window and at 200 %
  const refreshesBefore = await calls("refresh_set_from_freeshow");
  const checksBefore = await calls("check_ready");
  const startsBeforeRefresh = await calls("start_listening");
  await ev(`__mock.st.health.result.rows[2] = [0, 5, 0]; return true`);
  await ev(`${PRESS} return press(document.getElementById("h-refresh"), "Refresh from FreeShow");`);
  check("health: Refresh from FreeShow re-slices the set once and runs the check again, the row green", await waitFor(`return __mock.calls.filter((c) => c.cmd === "refresh_set_from_freeshow").length === ${refreshesBefore + 1} && __mock.calls.filter((c) => c.cmd === "check_ready").length === ${checksBefore + 1} && [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent === "I have 5 songs. The first one is Alpha Hymn.") && !document.getElementById("h-refresh")`, 3000), (await hRows()).join(" || "));
  check("health: the refreshed songs reach the window (the title line as a load writes it, one chip per song)", (await ev(`const s = __mock.st.songs; return document.getElementById("song-title").textContent === s.length + " songs · starting " + s[0].title && document.querySelectorAll("#song-strip > *").length === s.length`)) && (await calls("start_listening")) === startsBeforeRefresh, await ev(`return document.getElementById("song-title").textContent + " / " + document.querySelectorAll("#song-strip > *").length + " of " + __mock.st.songs.length`));
  await setHealth([[0, -12, 0], [0, 1, 0], [6, 1, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await click("#h-again");
  check("health: a song FreeShow lacks: the red words and the link", await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("I can't find the words to this song in FreeShow. Ask the person who adds songs.")) && !!document.getElementById("h-refresh")`, 2000), (await hRows()).join(" || "));
  check("health: no red on the set rows but the row and the band", (await reds()).filter((n) => /#health|\.h-/.test(n)).every((n) => /h-top|h-dot/.test(n)), JSON.stringify(await reds()));
  await hShots("05b-set-missing");
  // The Refresh link is a Tab stop in the row's reading order, before Start Songs, with the 2 px accent ring.
  await reset();
  const setStops = await walk(12);
  check("health: Tab reaches Refresh from FreeShow, with the accent ring; Start, disabled on a red Songs row, is no stop", setStops.includes("h-refresh") && !setStops.includes("h-start"), setStops.join(" > "));
  await reset();
  await walk(setStops.indexOf("h-refresh") + 1);
  await hShots("05c-set-refresh-focused");
  // A slide with more than 3 lines never blocks Start: a note, with no link and nothing to do.
  await setHealth([[0, -12, 0], [0, 1, 0], [8, 3, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await click("#h-again");
  check("health: slides with more than 3 lines: a note without a link, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Read these lines first. Then you're ready." && [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent === "3 slides have more than 3 lines. That's fine for today, but 2 or 3 lines work best.") && !document.getElementById("h-refresh") && !document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  await hShots("05-long-slides");
  // A red tech-lead row (a remote session) is red at the top, as /state reads it; its section opens; Start stays allowed.
  await setHealth([[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await ev(`__mock.st.health.result.hidden[0] = ["remote_session", 3, 1]; return true`);
  await click("#h-again");
  check("health: a red tech-lead row turns the top red and opens its section, Start allowed", await waitFor(`return document.getElementById("h-top-line").textContent === "Not ready yet. You can still start." && document.getElementById("h-tech").open && !document.getElementById("h-start").disabled && document.getElementById("h-hidden").textContent.includes("Remote session")`, 2000), await hText());
  await ev(`__mock.st.health.result.hidden[0] = ["remote_session", 0, 0]; return true`);
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`); // as the rows before the check had it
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
  check("health: a failed check is red with one sentence and no Start", await waitFor(`return document.getElementById("health").checkVisibility() && document.getElementById("h-top-line").textContent === "Not ready yet." && document.getElementById("h-start").disabled && document.getElementById("h-rows").innerText.includes("The check didn't finish. Press “Check again”.")`, 3000), await hText());
  await ev(`__mock.st.health.error = null; return true`);
  await click("#h-again");
  check("health: Check again recovers", await checkOpen());
  await click("#h-start");
  check("health: Start Songs starts listening", await waitFor(`return __mock.st.running && !document.getElementById("health").checkVisibility()`, 4000));
  await light("amber", "health: listening after Start Songs", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
  await off();
  await light("grey", "health: Off after the page", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);

  // 12a. The graphics card: while it is tried nothing says Ready and Start is off; then what the ears run
  // on is a note, and a model that was too big is not tried again until somebody asks.
  const earsRowNow = async () => (await hRows()).find((r) => r.includes("| Understanding |")) || null;
  await ev(`__mock.st.gettingReady = 1500; return true`);
  await light("grey", "ears: the status line while the card is tried", /^I'm getting ready\.$/);
  await click('[data-mode="songs"]');
  check("ears: the check gives no verdict and Start is off meanwhile", await waitFor(`return document.getElementById("h-rows").innerText.includes("I'm getting ready. One moment.") && document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Not ready yet."`, 3000), (await hRows()).join(" || "));
  check("ears: that band is the checking one, not red", (await ev(`return document.getElementById("h-top").dataset.colour`)) === "idle");
  await hShots("06-ears-getting-ready");
  await ev(`__mock.st.gettingReady = 12000; return true`);
  check("ears: past 10 s the line says how long it takes", await waitFor(`return document.getElementById("h-rows").innerText.includes("I'm getting ready for this PC. This takes about 30 seconds, only once.")`, 3000), (await hRows()).join(" || "));
  await hShots("07-ears-30-s");
  // Small was chosen and the card runs Base.
  await ev(`localStorage.setItem("voxxa.lastModel", JSON.stringify("Small")); localStorage.setItem("voxxa.tooBig", JSON.stringify({ model: "Small", fits: "Base" })); __mock.st.health.result.ears = { model: "Base", backend: "vulkan" }; __mock.st.gettingReady = null; return true`);
  check("ears: when it ends the check runs again by itself: a note, Start allowed", await waitFor(`return document.getElementById("h-rows").innerText.includes("This PC can't run the listening file you chose, so I'm using a smaller one. I may miss more words.") && [...document.querySelectorAll("#h-hidden .h-text")].some((e) => e.textContent === "Small did not run on the graphics card. Base does.") && !document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Read these lines first. Then you're ready."`, 4000), (await hRows()).join(" || "));
  await hShots("08-ears-smaller-model");
  await ev(`__mock.st.health.result.ears = { model: "Tiny", backend: "cpu" }; return true`);
  await click("#h-again");
  check("ears: Tiny on the processor has the sentence of every model", await waitFor(`return document.getElementById("h-rows").innerText.includes("I can't use this PC's graphics card, so I'll be late. Tell the person who looks after this PC.") && !document.getElementById("h-start").disabled`, 3000), (await hRows()).join(" || "));
  await ev(`__mock.st.health.result.ears = false; return true`);
  await click("#h-again");
  check("ears: with no model the check is red and Start is off", await waitFor(`return document.getElementById("h-rows").innerText.includes("I need one file first. Press “Not now”, then “Advanced mode”, then “Set-up”, and do step 3.") && document.getElementById("h-start").disabled && document.getElementById("h-top-line").textContent === "Not ready yet. Fix the first line, then press “Check again”."`, 3000), (await hRows()).join(" || "));
  // A model downloaded and never tried is the choice, but nobody may call it too big.
  await ev(`localStorage.removeItem("voxxa.tooBig"); __mock.st.health.result.ears = { model: "Base", backend: "vulkan" }; return true`);
  await click("#h-again");
  check("ears: a choice that was never tried is not called too big", (await waitFor(`return !document.getElementById("h-start").disabled`, 3000)) && (await earsRowNow()) === null, (await hRows()).join(" || "));
  await ev(`delete __mock.st.health.result.ears; return true`);
  await click("#h-again");
  check("ears: a build without the card has no such row", (await checkOpen()) && (await earsRowNow()) === null, (await hRows()).join(" || "));
  await click("#h-close");
  // The model tab: Use on Small, the card runs Base.
  await ev(`for (const m of __mock.models) m.downloaded = true; __mock.st.fits = "Base"; document.querySelector('[data-tab="models"]')?.click(); return true`);
  const modelRow = (name) => ev(`const el = [...document.querySelectorAll(".model-item")].find((e) => e.querySelector(".model-name").textContent.startsWith("${name}")); return el ? el.querySelector(".model-status").textContent + " | " + el.querySelector("button").textContent + (el.querySelector("button").disabled ? " (off)" : "") : null`);
  const press = (name) => ev(`[...document.querySelectorAll(".model-item")].find((e) => e.querySelector(".model-name").textContent.startsWith("${name}")).querySelector("button").click(); return true`);
  await waitFor(`return document.querySelectorAll(".model-item").length === 3`, 3000);
  await press("Small");
  await sleep(300);
  check("ears: the model tab says which model is too big, with Try again", (await modelRow("Small")) === "Too big for this graphics card | Try again" && (await modelRow("Base")) === "In use | In use (off)", `${await modelRow("Small")} ; ${await modelRow("Base")}`);
  // One time on the processor says nothing about size: the next launch must not try Small again.
  await ev(`__mock.st.fits = "Tiny"; __mock.st.backend = "cpu"; return true`);
  await press("Small");
  await sleep(300);
  check("ears: a load that ended on the processor keeps what the card said before", (await ev(`return localStorage.getItem("voxxa.tooBig")`)) === '{"model":"Small","fits":"Base"}' && (await modelRow("Tiny")) === "In use | In use (off)", await ev(`return localStorage.getItem("voxxa.tooBig")`));
  await ev(`__mock.st.fits = "Base"; delete __mock.st.backend; return true`);
  await press("Small");
  await sleep(300);
  await ev(`__mock.st.gettingReady = 500; return true`);
  check("ears: no other model can be picked while the card is tried", await waitFor(`return [...document.querySelectorAll(".model-item button")].every((b) => b.disabled)`, 3000), `${await modelRow("Small")} ; ${await modelRow("Tiny")}`);
  await ev(`__mock.st.gettingReady = null; return true`);
  await waitFor(`return [...document.querySelectorAll(".model-item button")].some((b) => !b.disabled)`, 3000);
  // The next launch: straight to Base, and Small stays the choice.
  await ev(`localStorage.setItem("__mock.downloaded", JSON.stringify(["Small", "Base"])); return true`);
  await load();
  const launched = await ev(`return __mock.calls.filter((c) => c.cmd === "load_model").map((c) => c.args.modelName).join()`);
  check("ears: the next launch goes straight to the model that fitted; the choice stays", launched === "Base" && (await ev(`return localStorage.getItem("voxxa.lastModel")`)) === '"Small"', launched);
  await ev(`localStorage.setItem("__mock.downloaded", JSON.stringify(["Small"])); localStorage.setItem("voxxa.tooBig", JSON.stringify({ model: "Small", fits: "Base" })); return true`);
  await load();
  const fellBack = await ev(`return __mock.calls.filter((c) => c.cmd === "load_model").map((c) => c.args.modelName).join()`);
  check("ears: the model that fitted is gone: the launch takes the choice, not nothing", fellBack === "Base,Small" && (await ev(`return __mock.models.find((m) => m.name === "Small").loaded`)), fellBack);
  await setup.cardBeingTried(kit);
  await ev(`for (const k of ["voxxa.lastModel", "voxxa.tooBig", "__mock.downloaded"]) localStorage.removeItem(k); return true`);
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; __mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; return true`);

  // 12b. Start follows the backend's `can_start` (the gate's one blocking list), and the
  // page answers the Companion's start. The mock emits `gate-check` as the backend does; the page answers its
  // ticket once with `gate-verdict` (recorded by the mock) and never starts listening itself: the backend starts.
  const verdicts = () => ev(`return (__mock.st.emitted || []).filter((e) => e.event === "gate-verdict").map((e) => e.payload)`);
  const gateCheck = async (ticket) => { await ev(`__mock.st.emitted = []; __mock.emit("gate-check", { ticket: ${ticket} }); return true`); };
  const answered = (ticket, want) => waitFor(`const v = (__mock.st.emitted || []).filter((e) => e.event === "gate-verdict").map((e) => e.payload); const w = ${JSON.stringify(want)}; return v.length === 1 && v[0].ticket === ${ticket} && Object.keys(w).every((k) => v[0][k] === w[k])`, 3000);
  const green = [[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]];
  const appRed = [[0, -12, 0], [3, 0, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]];
  // A red Songs row (6) disables Start; a red Log row does not.
  await setHealth([[0, -12, 0], [0, 1, 0], [6, 1, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await click('[data-mode="songs"]');
  check("A red Songs row (6) disables Start", await waitFor(`return document.getElementById("health").checkVisibility() && document.getElementById("h-rows").textContent.includes("I can't find the words to this song in FreeShow.") && document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  await setHealth([[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [3, 1, 0]]);
  await click("#h-again");
  check("A red Log row leaves Start enabled", await waitFor(`return document.getElementById("h-rows").textContent.includes("The slides will work, but this PC may be full.") && !document.getElementById("h-start").disabled`, 2000), (await hRows()).join(" || "));
  await click("#h-close");
  // Ready answers the ticket once and closes the page; the page starts nothing.
  await setHealth(green);
  const startsBeforeTicket = await calls("start_listening");
  await gateCheck(7);
  check("gate-check runs the check; a Ready answers its ticket once and closes the page", (await answered(7, { ready: true })) && (await waitFor(`return !document.getElementById("health").checkVisibility()`, 2000)), JSON.stringify(await verdicts()));
  check("The page started nothing (the backend starts)", (await calls("start_listening")) === startsBeforeTicket);
  // Not ready: the blocking row's sentence; the page stays open, Start disabled; Check again answers nothing more.
  await setHealth(appRed);
  await gateCheck(8);
  check("A Not ready answers with the Slides app's sentence and stays open, Start disabled", (await answered(8, { ready: false, closed: false, sentence: "I can't find FreeShow, your slides app. Open it, then press “Check again”." })) && (await visible("#health")) && (await ev(`return document.getElementById("h-start").disabled`)), JSON.stringify(await verdicts()));
  await click("#h-again");
  await sleep(300);
  check("Check again sends no second verdict", (await verdicts()).length === 1, JSON.stringify(await verdicts()));
  await click("#h-close");
  check("Closing an answered page sends nothing more", (await verdicts()).length === 1, JSON.stringify(await verdicts()));
  // The page closed with its ticket unanswered (the check still running): it answers that somebody closed it.
  await ev(`__mock.st.health.delay = 1500; return true`);
  await gateCheck(9);
  await waitFor(`return document.getElementById("health").checkVisibility()`, 2000);
  await click("#h-close");
  check("Closed with its ticket unanswered: says so", await answered(9, { ready: false, closed: true, sentence: "Someone closed the check on the PC, so I didn't start." }), JSON.stringify(await verdicts()));
  await sleep(1600);
  check("The late result answers nothing more", (await verdicts()).length === 1, JSON.stringify(await verdicts()));
  // A ticket while the operator's own check runs attaches to it: one check, one verdict, nothing started by the page.
  await setHealth(green);
  const checksBeforeAttach = await calls("check_ready");
  await click('[data-mode="songs"]');
  await sleep(300);
  await gateCheck(10);
  check("A ticket attaches to the check in progress: one check, its Ready answers, the page starts nothing", (await answered(10, { ready: true })) && (await waitFor(`return !document.getElementById("health").checkVisibility()`, 2000)) && (await calls("check_ready")) === checksBeforeAttach + 1 && (await calls("start_listening")) === startsBeforeTicket, JSON.stringify(await verdicts()));
  await ev(`__mock.st.health.delay = 50; return true`);
  // A check past its 20 s: the ticket is answered timed out, and the page says so.
  await ev(`__mock.st.health.error = "check_timed_out"; return true`);
  await gateCheck(11);
  check("A check past 20 s answers timed out and the page shows the time-out sentence", (await answered(11, { ready: false, timed_out: true, sentence: "The check didn't finish. Press “Check again”." })) && (await ev(`return document.getElementById("h-rows").textContent.includes("The check didn't finish.")`)), JSON.stringify(await verdicts()));
  await ev(`__mock.st.health.error = null; return true`);
  await click("#h-close");
  // From Advanced the check opens on the page in front, not behind it.
  await click("#s-advanced");
  await setHealth(appRed);
  await gateCheck(12);
  check("From Advanced the check opens on the page in front", (await answered(12, { ready: false })) && (await ev(`const p = document.getElementById("health"); return p.checkVisibility() && p.parentElement.id === "app"`)), JSON.stringify(await verdicts()));
  await click("#h-close");
  // With the set-up guide open the ticket is answered refused and the check does not open over the guide.
  await click("#s-guide");
  await gateCheck(13);
  check("With the set-up guide open the ticket is refused and the check stays shut", (await answered(13, { ready: false, closed: true, sentence: "Finish the set-up guide first. Then press “Let voxxa change slides”." })) && !(await visible("#health")), JSON.stringify(await verdicts()));
  await click("#fr-skip");
  await click("#s-simple");
  await setHealth(green);

  // 13. The Run card (src/run/): what Simple
  // mode's "Now showing" lines become while Songs is on. The words come from src/run/logic.js and src/health/logic.js
  // (pinned word for word in run_logic.test.mjs and health_logic.test.mjs); the states from scripted events and the
  // mock's three commands (follow, step_manual, confirm_position); a screenshot per state at 420 px and at 200 %;
  // nothing in the window moves; the first line of a slide is the setlist's placeholder text.
  const runSet = { setlist: [
    { title: "Alpha Hymn", slides: [{ id: 0, text: "alpha bravo\ncharlie" }, { id: 1, text: "delta echo" }], sections: [{ kind: "verse", slides: [0] }, { kind: "chorus", slides: [1] }] },
    { title: "Bravo Hymn", slides: [{ id: 2, text: "foxtrot golf" }, { id: 3, text: "hotel india" }, { id: 4, text: "juliet kilo" }], sections: [{ kind: "verse", slides: [0, 1] }, { kind: "chorus", slides: [2] }] },
    { title: "Charlie Hymn", slides: [{ id: 5, text: "lima mike" }] },
  ] };
  const rText = (id) => ev(`return document.getElementById(${JSON.stringify(id)}).textContent`);
  const rShots = async (name) => { await shot(`run-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`run-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  // The Run card has no HOLD control any more, on any page.
  const noHold = () => ev(`return !document.getElementById("run-hold") && ![...document.querySelectorAll("#run-card button")].some((b) => /HOLD/.test(b.textContent))`);
  const cardIs = async (name, want) => {
    const got = { now: await rText("run-now-pos"), next: await rText("run-next-pos"), nowLine: await rText("run-now-line"), nextLine: await rText("run-next-line") };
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
  await light("amber", "run: before a song, Simple mode's row 10 stands", /^When they sing one of today's songs, I'll change the slides\.$/);
  check("big word: waiting for a song", (await bigWord()) === "I'm ready", await bigWord());
  check("the hero is Off only: hidden while Songs is on", !(await ev(`return document.querySelector(".s-mark").checkVisibility()`)));
  check("the working mark is still while the room is quiet", (await ev(`return document.getElementById("s-working").hasAttribute("hidden")`)) === true && (await animating()) === 0);
  await ev(`__mock.hear(0.05); return true`);
  const markState = () => ev(`const e = document.getElementById("s-working"), cs = getComputedStyle(e); return ["hidden attr " + e.hasAttribute("hidden"), cs.display, cs.animationName, cs.animationDuration, e.getAnimations().length + " animations", "reduced-motion " + matchMedia("(prefers-reduced-motion: reduce)").matches, "--dur-loop " + getComputedStyle(document.documentElement).getPropertyValue("--dur-loop").trim(), __mock.st.running, document.getElementById("s-word").textContent].join(" | ")`);
  check("the working mark is the one mover while sound is heard before a song", (await waitFor(`return document.getElementById("s-working").getAnimations().length === 1`, 1500)) !== false && (await animating()) === 1 && (await movingIn("#simple, #simple *")).length === 0, `${await animating()} animating; mark ${await markState()}; movingIn ${JSON.stringify(await movingIn("#simple, #simple *"))}`);
  await sleep(1500);
  check("the mark still moves 1.5 s after the last sound", (await animating()) === 1, await markState());
  await sleep(650);
  check("the mark rests 2 s after the last sound (by 2.15 s, not at the next poll)", (await ev(`return document.getElementById("s-working").hasAttribute("hidden")`)) === true && (await animating()) === 0, await markState());
  await cardIs("before a song", { now: "NOW · I haven't heard a song yet", nowLine: "", nextLine: "" });
  check("run before a song: no NEXT line", !(await visible("#run-next")));
  check("run: before a move the reason line is hidden, no HOLD control, STOP is live, no keys note on an API app", !(await visible("#run-reason")) && (await noHold()) && !(await ev(`return document.getElementById("run-stop").disabled`)) && !(await visible("#run-keys-note")));
  await rShots("01-waiting");
  await ev(`__mock.hear(0.05); __mock.goto(2); return true`);
  await light("green", "run: a move by the words", /^Bravo Hymn, slide 1 of 3$/);
  check("no mover while Following, sound or not", (await animating()) === 0 && (await ev(`return document.getElementById("s-working").hasAttribute("hidden")`)) === true, await markState());
  check("big word: following", (await bigWord()) === "I'm changing slides", await bigWord());
  const liveBefore = await ev(`return document.getElementById("s-live").textContent`);
  await sleep(1100);
  check("the live region is unchanged across two polls while Following (the reason line is outside it)", liveBefore === (await ev(`return document.getElementById("s-live").textContent`)) && /Last change: I heard the words/.test(await rText("run-reason")), liveBefore);
  await cardIs("following", { now: "NOW · V1 · slide 1 of 3", next: "NEXT · maybe", nowLine: "foxtrot golf", nextLine: "hotel india" });
  // A 60-character title keeps the status sentence to 3 lines (-webkit-line-clamp), so a fourth never pushes the fold.
  const longSet = JSON.parse(JSON.stringify(runSet.setlist)); longSet[1].title = "Alpha Bravo Charlie Delta Echo Foxtrot Golf Hotel India Juliet Kilo Lima Mike November Oscar Papa Quebec Romeo Sierra Tango Uniform Victor Whiskey Xray Yankee Zulu Alpha Bravo Charlie Delta Echo Foxtrot Golf Hotel India Juliet Kilo Lima Mike November Oscar Papa"; // about 230 characters: five lines at 352 px
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: ${JSON.stringify(longSet)} })); return true`);
  check("a title worth five lines is clamped to three", await waitFor(`const s = document.getElementById("s-sentence"); return /Quebec Romeo Sierra/.test(s.textContent) && s.getBoundingClientRect().height <= 72 && s.scrollHeight > s.clientHeight + 20 && getComputedStyle(s).webkitLineClamp === "3"`, 2500), await ev(`const s = document.getElementById("s-sentence"); return s.getBoundingClientRect().height + " of " + s.scrollHeight + " clamp " + getComputedStyle(s).webkitLineClamp + " | " + s.textContent.slice(0, 60)`));
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: ${JSON.stringify(runSet.setlist)} })); return true`);
  check("#run-bottom is #simple's last in-flow child and sticky", await ev(`const b = document.getElementById("run-bottom"); const flow = [...document.getElementById("simple").children].filter((e) => !["fixed", "absolute"].includes(getComputedStyle(e).position)); return b.parentElement.id === "simple" && flow.at(-1) === b && getComputedStyle(b).position === "sticky" && b.contains(document.getElementById("run-stop")) && b.contains(document.getElementById("run-back"))`), await ev(`return [...document.getElementById("simple").children].map((e) => e.id || e.getAttribute("class")).join(" > ")`));
  check("#run-check is 44 px, says Check, and sits in the status card's corner", await ev(`const c = document.getElementById("run-check"), r = c.getBoundingClientRect(); return c.textContent === "Check" && r.height >= 44 && document.querySelector(".s-status").contains(c) && getComputedStyle(c).position === "absolute"`), await ev(`return document.getElementById("run-check").getBoundingClientRect().height`));
  check("the slot reads STOP F20 in red while following, 56 px", (await rText("run-stop")).replace(/\s+/g, " ").trim() === "■ STOP F20" && (await style("#run-stop", "backgroundColor")) === DANGER && (await ev(`return document.getElementById("run-stop").getBoundingClientRect().height >= 56 && document.getElementById("run-stop").dataset.face === "stop"`)), `${await rText("run-stop")} | ${await style("#run-stop", "backgroundColor")}`);
  check("the Now/Next card has no badge row and two-line blocks", await waitFor(`return !document.getElementById("run-badge") && !document.getElementById("run-song") && document.querySelectorAll("#run-card .run-box-label").length === 0 && Math.round(document.getElementById("run-now").getBoundingClientRect().height) <= 40 && document.getElementById("run-now-pos").textContent === "NOW · V1 · slide 1 of 3"`, 2500), await ev(`return document.getElementById("run-now").getBoundingClientRect().height + " | " + document.getElementById("run-now-pos").textContent`));
  check("run: the reason line, heard the words, seconds ago", /^Last change: I heard the words, \d\.\d seconds ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  check("run: the position lines are tabular and 17 px at line-height 1.2", (await style("#run-now-pos", "fontVariantNumeric")) === "tabular-nums" && (await style("#run-now-pos", "fontSize")) === "17px" && (await style("#run-now-pos", "lineHeight")) === "20.4px", `${await style("#run-now-pos", "fontVariantNumeric")} ${await style("#run-now-pos", "lineHeight")}`);
  check("run: STOP FOLLOWING is white 20 px bold on --danger", (await style("#run-stop", "backgroundColor")) === DANGER && (await style("#run-stop", "color")) === "rgb(255, 255, 255)" && (await style("#run-stop", "fontSize")) === "20px" && Number(await style("#run-stop", "fontWeight")) >= 700);
  // `font: … inherit` named `inherit` as a family, so the whole rule fell away and the hints took the
  // button's size; the longhands hold the record's 14 px.
  check("run: the key hints are 14 px", await ev(`return [...document.querySelectorAll("#run-card kbd")].every((k) => getComputedStyle(k).fontSize === "14px")`), await ev(`return [...document.querySelectorAll("#run-card kbd")].map((k) => getComputedStyle(k).fontSize).join(" ")`));
  check("run: the live controls are at least 44 px tall", await ev(`return ["run-back", "run-next-btn", "run-stop"].every((id) => document.getElementById(id).getBoundingClientRect().height >= 44)`));
  check("run: only STOP paints red while following", JSON.stringify((await reds()).filter((n) => !/\.toast-error/.test(n))) === JSON.stringify(["button#run-stop.run-stop"]), JSON.stringify(await reds()));
  check("run: nothing in Simple mode moves (the constant tier)", (await movingIn("#simple, #simple *")).length === 0, JSON.stringify(await movingIn("#simple, #simple *")));
  check("run: no AI, no shadow, no heard word in the window", !/\bAI\b|shadow|Hearing the|alpha bravo charlie/i.test(await ev(`return document.getElementById("simple").innerText`)));
  // Tab order in DOM order with the ring at every stop (the stops before and after the card too): Off → Songs → NOW → Back → Next → STOP → Check → Make a help file → Advanced.
  await reset();
  await walkIs("Simple mode, Songs on: Make a help file → Advanced → Off → Songs → Check → NOW → Back → Next → STOP", ["s-help", "s-advanced", "off", "songs", "run-check", "run-now", "run-back", "run-next-btn", "run-stop"]);
  await ev(`document.activeElement.blur(); return true`);
  // The Check link's box (left, top, width, height at 420 × 600): a change of .s-link reaches it, so the
  // number is recorded here, before and after.
  check("run: the Check link's rect (left top width height)", true, await ev(`const r = document.getElementById("run-check").getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map((n) => Math.round(n * 10) / 10).join(" ")`));
  await rShots("02-following");
  // Space on the page while following does nothing: no start, no stop, no STOP, the light unchanged.
  const [startsBefore, stopsBefore, follows] = [await calls("start_listening"), await calls("stop_listening"), await calls("follow")];
  await keyOnBody(" ");
  await sleep(300);
  await light("green", "run: Space on the page moves nothing", /^Bravo Hymn, slide 1 of 3$/);
  check("run: Space while following: 0 start, 0 stop, 0 follow", (await calls("start_listening")) === startsBefore && (await calls("stop_listening")) === stopsBefore && (await calls("follow")) === follows && (await ev(`return __mock.st.running && !__mock.st.following`)));
  // Next and Back one re-anchor without demoting: the badge stays, the sentence says so, the reason names the press.
  await click("#run-next-btn");
  await light("green", "run: Next", /^Got it\. I'll go on from here\.$/);
  await cardIs("after Next", { now: "NOW · V1 · slide 2 of 3", next: "NEXT · maybe", nowLine: "hotel india", nextLine: "juliet kilo" });
  check("run: the reason line names the press", /^Last change: you pressed “Next”, \d\.\d seconds ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  check("run: Next went through step_manual", await ev(`return __mock.calls.some((c) => c.cmd === "step_manual" && c.args.delta === 1)`));
  await rShots("04-manual-next");
  await click("#run-back");
  await cardIs("after Back one", { now: "NOW · V1 · slide 1 of 3" });
  check("run: Back one's reason", /^Last change: you pressed “Back one”, \d\.\d seconds ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  // A refused step is said by the light, without the app's own words, and moves nothing.
  await ev(`__mock.st.stepError = "connection refused"; return true`);
  await click("#run-next-btn");
  await light("red", "run: a refused step", /didn't change the slide\. If it's open, use “Next” or “Back one”\.$/);
  check("run: a refused step moves nothing", (await rText("run-now-pos")) === "NOW · V1 · slide 1 of 3", await rText("run-now-pos"));
  await ev(`__mock.st.stepError = null; __mock.goto(__mock.st.current); return true`); // a slide that went out clears it
  // The watchdog's hold, read from its trace: the amber sentence with its runbook; the badge keeps its word on
  // the amber chip and NEXT is maybe.
  await ev(`__mock.watchdog(1); return true`);
  await light("amber", "run: the watchdog's hold", /^This PC is slow right now\. If the slide is wrong, take over with “Next”\.$/);
  check("run: a hold: its own big word, NEXT is maybe", (await bigWord()) === "I'm behind" && (await rText("run-next-pos")) === "NEXT · maybe", `${await bigWord()} | ${await rText("run-next-pos")}`);
  await runbook("run: watchdog", "watchdog-tripped");
  await rShots("05-watchdog");
  await ev(`__mock.watchdog(0); return true`);
  await light("green", "run: the watchdog clears", /^Bravo Hymn, slide/);
  // The watchdog names its reason. From the trace: 2 decoder_stall, 1 audio_gap, 4 sound_no_words
  // (3 slow is the row above); the Simple sentence and the Run card carry the same words; the chip stays amber.
  await ev(`__mock.watchdog(1, 2); return true`);
  await light("amber", "run: the watchdog names decoder_stall", /^If the slide is wrong, take over with “Next” or “Back one”\.$/);
  check("run: a named watchdog hold: the light is amber", (await style("#s-light", "backgroundColor")) === "rgb(245, 158, 11)", await style("#s-light", "backgroundColor"));
  await ev(`__mock.watchdog(1, 1); return true`);
  check("big word: the sound is gone", (await waitFor(`return document.getElementById("s-word").textContent === "I can't hear"`, 2000)) !== false, await bigWord());
  await light("amber", "run: the watchdog names audio_gap", /^The slide stays up\. If they're singing, take over with “Next” and tell your sound person\.$/);
  await ev(`__mock.watchdog(1, 4); return true`);
  await light("amber", "run: the watchdog names sound_no_words", /^I'm staying on slide 1 of 3\. When they sing again, please wait about 10 seconds for me\.$/);
  await rShots("05b-watchdog-named");
  await ev(`__mock.watchdog(0, 4); return true`);
  await light("green", "run: the named hold clears", /^Bravo Hymn, slide/);
  // The poll is the authority after a reload: get_status.hold_reason 4 with following 1 names the hold with no trace at all.
  await sleep(1600);
  await ev(`__mock.st.following = 1; __mock.st.holdReason = 4; return true`);
  await light("amber", "run: hold_reason from the poll names the hold", /^If the slide is wrong, take over with “Next” or “Back one”\.$/);
  await ev(`__mock.st.following = 0; __mock.st.holdReason = 0; return true`);
  await light("green", "run: the poll clears it", /^Bravo Hymn, slide/);
  // The follower's line (numbers only): not sure after two windows (hysteresis), lost, the pace reason, a predicted NEXT.
  const follow = (why, certainty, next) => ev(`__mock.emit("trace", { kind: "follow", t: Date.now(), why: ${why}, certainty: ${certainty}${next === undefined ? "" : `, next: ${next}`} }); return true`);
  await follow(1, 1);
  await light("green", "run: one not-sure window changes nothing (hysteresis)", /^Bravo Hymn, slide/);
  await follow(1, 1);
  await light("amber", "run: two not-sure windows: the hold", /^This slide may be wrong, so I've stopped\. Press “Next” or “Back one” when it needs to change\.$/);
  check("run: not sure: the light is amber and the big word asks the person to take over", (await style("#s-light", "backgroundColor")) === "rgb(245, 158, 11)" && (await bigWord()) === "Please take over", `${await style("#s-light", "backgroundColor")} | ${await bigWord()}`);
  await rShots("06-not-sure");
  await follow(1, 0);
  await follow(1, 0);
  await light("amber", "run: lost", /^I've lost my place, so I've stopped\. Use “Next” and “Back one”\.$/);
  await rShots("07-lost");
  await follow(2, 2);
  await follow(2, 2);
  await ev(`__mock.goto(3); return true`);
  await light("green", "run: sure again, a move by pace", /^Bravo Hymn, slide 2 of 3$/);
  check("run: the pace reason", /^Last change: kept pace \(words unclear\), \d\.\d seconds ago\.$/.test(await rText("run-reason")), await rText("run-reason"));
  await follow(1, 2, 4);
  check("run: NEXT says likely with the follower's prediction, one candidate, with its first line", await waitFor(`return document.getElementById("run-next-pos").textContent === "NEXT · C · slide 3 of 3 · likely" && document.getElementById("run-next-line").textContent === "juliet kilo"`, 2000), `${await rText("run-next-pos")} | ${await rText("run-next-line")}`);
  await rShots("08-next-likely");
  // STOP FOLLOWING: no confirm; red; You move it; STOP disabled; listening goes on.
  const [followsBeforeStop, checksBeforeStop] = [await calls("follow"), await calls("check_ready")];
  await click("#run-stop");
  await sleep(200);
  await ev(`document.getElementById("run-stop").click(); return true`); // The face flips to the big button's within milliseconds of STOP; a second press must not re-arm
  await sleep(400);
  check("a second press on the slot 200 ms after STOP starts nothing: 1 follow, 0 check_ready, still Manual", (await calls("follow")) - followsBeforeStop === 1 && (await calls("check_ready")) - checksBeforeStop === 0 && (await ev(`return __mock.st.following === 2`)), `follow +${(await calls("follow")) - followsBeforeStop}, check_ready +${(await calls("check_ready")) - checksBeforeStop}, following ${await ev(`return __mock.st.following`)}`);
  await light("red", "run: STOP: Manual", STOPPED_WORDS);
  check("big word: STOP", (await bigWord()) === "You're in charge", await bigWord());
  check("run: stopped: the big word, the slot reads Let voxxa change slides in the accent, red is the light only, still listening", (await bigWord()) === "You're in charge" && (await rText("run-stop")) === "▶ Let voxxa change slides" && (await style("#run-stop", "backgroundColor")) === ACCENT && JSON.stringify((await reds()).filter((n) => !/\.toast-error/.test(n))) === JSON.stringify(["span#s-light.s-light.red"]) && (await rText("run-next-pos")) === "NEXT · maybe" && !(await ev(`return document.getElementById("run-stop").disabled`)) && (await ev(`return __mock.st.running`)), `${await bigWord()} | ${await rText("run-stop")} | ${await style("#run-stop", "backgroundColor")} | ${JSON.stringify(await reds())}`);
  await runbook("run: stopped", "panic-pressed");
  check("run: in Manual red is the light only (the slot is the accent)", JSON.stringify((await reds()).filter((n) => !/\.toast-error/.test(n)).sort()) === JSON.stringify(["span#s-light.s-light.red"]), JSON.stringify(await reds()));
  await rShots("09-stopped");
  // Off while singing was heard in the last 5 minutes: the confirm, Keep following focused.
  await click('[data-mode="off"]');
  check("run: Off asks first, with Keep following focused", await waitFor(`return document.getElementById("off-confirm").checkVisibility() && document.getElementById("off-q").textContent === "I heard singing a few minutes ago. Turn me off anyway?" && document.activeElement && document.activeElement.id === "off-keep"`, 2000));
  await rShots("10-off-confirm");
  await click("#off-keep");
  check("run: Keep following keeps listening", !(await visible("#off-confirm")) && (await ev(`return __mock.st.running`)));
  await click('[data-mode="off"]');
  await click("#off-go");
  await light("grey", "run: Turn off stops", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);
  check("run: the card hides when Off", await waitFor(`return !document.getElementById("run-card").checkVisibility() && document.getElementById("s-song").checkVisibility()`, 2000));
  // A keys-only app (Tier B): the keys note under the buttons; an uncertain position asks the Resume card.
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true, capabilities: { can_blank: false, can_goto_slide: false, can_query_state: false } }; localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "keystroke", keystroke_profile: "universal" })); return true`);
  await songs();
  check("run: the keys-only note on Presenter", await waitFor(`return document.getElementById("run-keys-note").checkVisibility()`, 4000) && (await rText("run-keys-note")) === "“Next” here doesn't work with your slides app. Use your pedal. After any click here, click the top of its window.");
  await ev(`__mock.goto(2); return true`);
  await light("green", "run: following on keys", /^Bravo Hymn, slide 1 of 3$/);
  await rShots("11-keys-only");
  // A key failed part-way (tests/dispatch.rs): voxxa's count (slide 1) trails the conductor's slide (2). The card asks
  // about the counted slide, the one its answer corrects.
  await ev(`__mock.st.sent = 1; __mock.st.uncertain = true; return true`);
  check("run: an uncertain position: the hold, the Resume card with the counted slide's first line, nothing focused", await waitFor(`return document.getElementById("resume").checkVisibility() && document.getElementById("resume-line").textContent === "delta echo" && /^This slide may be wrong, so I've stopped\\./.test(document.getElementById("s-sentence").textContent) && (!document.activeElement || document.activeElement.tagName !== "BUTTON")`, 3000), await sentence());
  // The overlays are fixed over the window whatever the page's scroll, down to the group with STOP, Next and Back
  // one: at 210 × 300, scrolled to the foot, the Resume card still ends where the group begins; no card or page element carries
  // a transform that could trap it. What the group does under a card: card_rows.mjs.
  await metrics(210, 300, 2); await sleep(200);
  await ev(`document.getElementById("simple").scrollTop = 1e4; return true`);
  check("the Resume card covers the window down to STOP, Next and Back one, whatever the scroll", await ev(`const r = document.getElementById("resume").getBoundingClientRect(), g = document.getElementById("run-bottom").getBoundingClientRect(); return r.top === 0 && r.left === 0 && Math.abs(r.bottom - g.top) <= 1 && g.top > 0 && Math.round(g.bottom) === innerHeight && Math.round(r.width) === innerWidth && getComputedStyle(document.getElementById("resume")).position === "fixed"`), await ev(`const r = document.getElementById("resume").getBoundingClientRect(), g = document.getElementById("run-bottom").getBoundingClientRect(); return [r.top, r.left, r.width, r.bottom, g.top, g.bottom, innerWidth, innerHeight].join(" ")`));
  await ev(`document.getElementById("simple").scrollTop = 0; return true`);
  await metrics(420, 600, 1); await sleep(200);
  check("no transform on the cards or the page", await ev(`return [".s-status", ".s-now", "#run-card", "#simple"].every((s) => getComputedStyle(document.querySelector(s)).transform === "none")`));
  check("the Resume card's words", (await rText("resume-q")) === "Is this line on the screen right now?" && JSON.stringify(await ev(`return [...document.querySelectorAll("#resume button")].map((b) => b.textContent)`)) === JSON.stringify(["Yes", "No, it's behind", "No, it's ahead"]));
  await rShots("12-resume");
  await click("#resume-behind");
  check("run: No, it's behind goes to confirm_position(1, -1), the slide the card asked about and the answer; the card closes; the flag clears; the count moves one back", await waitFor(`return __mock.calls.some((c) => c.cmd === "confirm_position" && c.args.slide === 1 && c.args.delta === -1) && !document.getElementById("resume").checkVisibility() && !__mock.st.uncertain && __mock.st.sent === 0`, 2000));
  check("run: the Resume card stays closed once answered", !(await visible("#resume")) && (await ev(`return __mock.calls.filter((c) => c.cmd === "confirm_position").length`)) === 1);
  // OpenSong and OpenLP take only Next and Back too, and nothing there says which slide is up: the same ask. An app that takes a slide's number has none.
  const unsure = (kind, goto) => ev(`__mock.st.presenter = { kind: "${kind}", display_name: "Stand-in", connected: true, capabilities: { can_blank: true, can_goto_slide: ${goto}, can_query_state: ${goto} } }; __mock.st.sent = 1; __mock.st.uncertain = true; return true`);
  await unsure("free_show", true); await sleep(1500); // a poll later
  check("run: an app that takes a slide's number asks nothing", !(await visible("#resume")));
  await unsure("open_song", false);
  check("run: an app that takes only Next and Back asks which line is up", await waitFor(`return document.getElementById("resume").checkVisibility()`, 3000));
  await click("#resume-yes");
  // After a key that was answered too late only "Yes" ends the doubt. Each other answer moves the count by one line, and the card
  // asks about that one; past the last line of the set it has none to show, and its answers still count.
  const asks = (line) => waitFor(`return document.getElementById("resume").checkVisibility() && document.getElementById("resume-line").textContent === ${JSON.stringify(line)}`, 5000);
  await ev(`__mock.st.sent = 4; __mock.st.uncertain = __mock.st.lateKey = true; return true`);
  check("run: a key answered too late: the card asks about the counted line", await asks("juliet kilo"), await rText("resume-line"));
  await click("#resume-ahead");
  check("run: No, it's ahead: the card asks again, about the next line", await asks("lima mike"), await rText("resume-line"));
  await click("#resume-ahead");
  check("run: past the last line the card asks without one", await asks(""), await rText("resume-line"));
  await rShots("12b-resume-no-line");
  await click("#resume-behind");
  check("run: and No, it's behind goes back to the last line", await asks("lima mike"), await rText("resume-line"));
  await click("#resume-yes");
  await sleep(3000); // two polls later
  check("run: only Yes ends it", !(await visible("#resume")) && (await ev(`return !__mock.st.uncertain && __mock.st.sent === 5`)));
  // The answer belongs to the slide the card asked about. voxxa's count goes on under the card (a Next that was on its way), so the
  // answer changes nothing, and the card asks again, about the count of now.
  await ev(`__mock.st.sent = 2; __mock.st.uncertain = true; return true`);
  check("run: the card asks about the third line", await asks("foxtrot golf"), await rText("resume-line"));
  await ev(`__mock.st.sent = 3; return true`);
  await sleep(1500); // a poll later
  check("run: the count goes on, and the card keeps the line it asked about", (await visible("#resume")) && (await rText("resume-line")) === "foxtrot golf", await rText("resume-line"));
  await click("#resume-yes");
  check("run: its answer names that slide", await ev(`const { slide, delta } = __mock.calls.findLast((c) => c.cmd === "confirm_position").args; return slide === 2 && delta === 0`), await ev(`return JSON.stringify(__mock.calls.findLast((c) => c.cmd === "confirm_position").args)`));
  check("run: it changes nothing, and the card asks about the count of now", (await asks("hotel india")) && (await ev(`return __mock.st.uncertain && __mock.st.sent === 3`)), await rText("resume-line"));
  await click("#resume-yes");
  check("run: which Yes ends", await waitFor(`return !__mock.st.uncertain && __mock.st.sent === 3 && !document.getElementById("resume").checkVisibility()`, 2000));
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true, capabilities: { can_blank: false, can_goto_slide: false, can_query_state: false } }; __mock.st.uncertain = false; return true`);
  await ev(`__mock.st.sent = undefined; return true`);
  await light("green", "run: confirmed, following again", /^Bravo Hymn, slide/);
  check("run: the light is green again after the confirm", await waitFor(`return document.getElementById("s-light").classList.contains("green")`, 2000), await sentence());
  // The suggestion card between items: raised by the suggestion event; Not now closes it; Show it jumps.
  await ev(`__mock.emit("suggestion", { song: 2 }); return true`);
  check("run: the suggestion card, nothing focused", await waitFor(`return document.getElementById("suggest").checkVisibility() && document.getElementById("suggest-q").textContent === "Charlie Hymn is next. Show it now?" && (!document.activeElement || document.activeElement.tagName !== "BUTTON")`, 2000));
  await rShots("13-suggestion");
  await click("#suggest-no");
  check("run: Not now closes it", !(await visible("#suggest")));
  await ev(`__mock.emit("suggestion", { song: 2 }); return true`);
  check("run: its button says what it does", (await rText("suggest-yes")) === "Show it", await rText("suggest-yes"));
  await click("#suggest-yes");
  check("run: Show it is the song jump", await waitFor(`return __mock.calls.some((c) => c.cmd === "jump_to_song" && c.args.songIndex === 2) && !document.getElementById("suggest").checkVisibility()`, 2000));
  // The Check link opens the health page mid-session: nothing to start, Back returns; the link's dot takes the check's colour.
  const startsAtCheck = await calls("start_listening");
  await click("#run-check");
  check("run: Check opens the page with no Start Songs and a Back link", await waitFor(`return document.getElementById("health").checkVisibility() && !document.getElementById("h-start").checkVisibility() && document.getElementById("h-close").textContent === "Back"`, 4000));
  check("run: the page asks for no press of the STOP key while voxxa follows", await waitFor(`return document.getElementById("h-again").getAttribute("aria-disabled") !== "true"`, 3000) && same(await ev(`return [...document.querySelectorAll("#h-rows .h-name")].map((e) => e.textContent)`), ["Sound", "Slides app", "Songs", "Songs I know", "Saving"]), (await hRows()).join(" || "));
  await click("#h-close");
  check("run: Back closes the page, still listening, nothing started", await waitFor(`return !document.getElementById("health").checkVisibility() && __mock.st.running`, 2000) && (await calls("start_listening")) === startsAtCheck);
  check("run: the Check link has no dot and reads Check (the word does the work)", await ev(`return !document.getElementById("run-check-dot") && document.getElementById("run-check").textContent === "Check"`));
  await click('[data-mode="off"]');
  await click("#off-go");
  await light("grey", "run: Off after the keys-only run", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);

  // 14. The stage strip: voxxa's own stage window at its own size (520 × 480), the three
  // states from the trace and the status, no heard words (the transcription event has no listener), nothing moves,
  // dark text on every chip; screenshots at 520 × 480 and at 200 %.
  await metrics(520, 480, 1);
  await send("Page.navigate", { url: APP + "stage.html" });
  check("stage strip: the page loads", await waitFor(`return !!document.getElementById("stage-strip") && !!window.__mock && __mock.calls.some((c) => c.cmd === "get_status")`, 5000));
  await ev(`__mock.emit("slide-advanced", { slide_index: 3, total_slides: 6, slide_text: "", next_slide_text: "", song_title: "Bravo Hymn" }); return true`);
  // Off (the mock starts Off): You're in charge, from get_status; then Songs on.
  check("stage strip: Off is You're in charge", await waitFor(`return document.getElementById("stage-strip").dataset.state === "driving" && document.getElementById("stage-chip").textContent === "✋ You're in charge"`, 3000));
  await ev(`__mock.st.running = true; return true`);
  const stripIs = async (name, state, words, fill) => check(`stage strip: ${name}`, await waitFor(`return document.getElementById("stage-strip").dataset.state === ${JSON.stringify(state)} && document.getElementById("stage-chip").textContent === ${JSON.stringify(words)}`, 2000) && (await style("#stage-chip", "backgroundColor")) === fill && (await style("#stage-chip", "color")) === "rgb(4, 6, 7)", `${await rText("stage-chip")} ${await style("#stage-chip", "backgroundColor")} ${await style("#stage-chip", "color")}`);
  await stripIs("following, green", "following", "▶ voxxa changes slides", "rgb(34, 197, 94)");
  check("stage strip: the position is the title and numbers only", (await rText("stage-pos")) === "Bravo Hymn · 4 of 6", await rText("stage-pos"));
  const stageShots = async (name) => { await shot(`stage-520-${name}`); await metrics(260, 240, 2); await sleep(200); await shot(`stage-200pct-${name}`); await metrics(520, 480, 1); await sleep(200); };
  await stageShots("01-following");
  await ev(`__mock.watchdog(1); return true`);
  await stripIs("the watchdog's hold, amber", "holding", "‖ voxxa is waiting", "rgb(245, 158, 11)");
  await stageShots("02-holding");
  await ev(`__mock.watchdog(0); __mock.follow(3, 0); return true`);
  // STOP in a session is Manual, its own state (draft words, read from the module), on the grey chip.
  await stripIs("STOP: Manual, grey", "manual", STRIP_MANUAL, "rgb(157, 175, 177)");
  await stageShots("03-manual");
  // The re-arm, then a position that turns uncertain with no trace (a key failed part-way): the poll reaches the strip
  // within 2.5 s; the minder's confirm clears it; Off is driving again.
  await ev(`__mock.follow(4); return true`);
  await stripIs("re-armed, green", "following", "▶ voxxa changes slides", "rgb(34, 197, 94)");
  await ev(`__mock.st.uncertain = true; return true`);
  check("stage strip: an uncertain position with no trace reaches the strip: You're in charge", await waitFor(`return document.getElementById("stage-strip").dataset.state === "driving"`, 3500));
  await ev(`__mock.st.uncertain = false; return true`);
  check("stage strip: the position confirmed: following again", await waitFor(`return document.getElementById("stage-strip").dataset.state === "following"`, 3500));
  await ev(`__mock.st.running = false; return true`);
  check("stage strip: Off mid-page: You're in charge", await waitFor(`return document.getElementById("stage-strip").dataset.state === "driving"`, 3500));
  await ev(`__mock.hear(0.5, "alpha bravo charlie"); return true`);
  await sleep(200);
  check("stage strip: heard words never reach the page", !/alpha bravo charlie/.test(await ev(`return document.body.innerText`)));
  check("stage strip: the chip is at least 16 px and never wraps", parseFloat(await style("#stage-chip", "fontSize")) >= 16 && (await style("#stage-chip", "whiteSpace")) === "nowrap", `${await style("#stage-chip", "fontSize")} ${await style("#stage-chip", "whiteSpace")}`);
  check("stage strip: nothing moves (the constant tier)", (await movingIn("*")).length === 0, JSON.stringify(await movingIn("*")));
  check("stage strip: no red on the stage", (await reds()).length === 0, JSON.stringify(await reds()));
  await metrics(420, 600, 1);

  // 15. Keyboard and focus order, on every shown screen.
  const loadSetlist = () => ev(`const input = document.getElementById("file-input"); const dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify(setlist))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  const freshProfile = () => ev(`for (const k of ["voxxa.firstLaunchDone", "voxxa.audioDevice", "voxxa.presenterForm", "voxxa.lastModel"]) localStorage.removeItem(k); return true`);
  await walkRows({ ...kit, walk, walkIs, reset, setlist, loadSetlist, freshProfile, metrics, helpReady, NAME, esc });

  // 16. Simple mode, the first run and Make a help file:
  // every control on the three screens is at least 44 px tall, a checkbox by its label row, except the Run card's own
  // (#run-card *); a mouse held down on Make a help file and on the Advanced link paints the pressed colour within a frame;
  // at 200 % (210 × 300 CSS px) the first-run and help cards scroll inside the window, so Next, Skip, the 20-second test and
  // Cancel pass the click guard; the longest 6-second toast is measured against the status and STOP (the
  // numbers are printed). Screenshots at 420 px and 200 %, titles and the mock's made-up words only.
  const shots3 = async (name) => { await shot(`simple-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`simple-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const under44 = () => ev(`${NAME} const row = (e) => (e.type === "checkbox" && e.closest("label")) || e;
    return [...document.querySelectorAll("#simple button, #simple input, #simple select, #simple summary, #firstrun button, #firstrun input, #firstrun select, #help button, #help input, #help summary")]
      .filter((e) => e.checkVisibility() && !e.matches("#run-card *"))
      .map((e) => [name(e), Math.round(row(e).getBoundingClientRect().height)]).filter(([, h]) => h < 44);`);
  // No exception for .primary-btn, .secondary-btn and .discovered-row.
  const tall = async (screen) => { const u = await under44(); check(`44 px: every control on ${screen} is at least 44 px tall, a checkbox by its label row, except #run-card *`, u.length === 0, JSON.stringify(u)); };
  const held = async (sel, what, want) => {
    const p = await ev(`const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) }`);
    await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: p.x, y: p.y });
    await send("Input.dispatchMouseEvent", { type: "mousePressed", x: p.x, y: p.y, button: "left", clickCount: 1 });
    await sleep(20); // one frame
    const got = { active: await ev(`return document.querySelector(${JSON.stringify(sel)}).matches(":active")`), fill: await style(sel, "backgroundColor"), ink: await style(sel, "color") };
    check(`pressed: ${what} held down is :active with its pressed colour within a frame`, got.active && (got.fill === want || got.ink === want), JSON.stringify(got));
  };
  const release = async () => { for (const type of ["mouseMoved", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x: 2, y: 2, button: "left", clickCount: 1 }); }; // released off the button: no click
  const reachable = (sel) => ev(`${SEEN} const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return false; if (!seen(e)) scroll(e); return seen(e);`);
  const clearToasts = async () => { await ev(`document.querySelectorAll(".toast").forEach((t) => t.click()); return true`); await sleep(400); };
  // The longest 6-second toast (what voxxa says about a held key, through main.js's Next) over Simple mode: its box and
  // whether it crosses the status or STOP (numbers to read; the row asserts that the toast showed).
  const toastOver = async (when) => {
    await ev(`__mock.st.stepError = "let go of Shift, Ctrl, Alt and Win, then press the key again"; document.getElementById("next-btn").click(); return true`);
    const got = await waitFor(`const t = [...document.querySelectorAll(".toast")].at(-1); if (!t) return false;
      const box = (e) => { if (!e || !e.checkVisibility()) return null; const b = e.getBoundingClientRect(); return [b.left, b.top, b.right, b.bottom].map(Math.round); };
      const hits = (a, b) => !!(a && b) && a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
      const s = box(document.querySelector(".s-status")), stop = box(document.getElementById("run-stop")), toast = box(t);
      return JSON.stringify({ toast, status: s, stop, overStatus: hits(toast, s), overStop: hits(toast, stop) });`, 2000);
    check(`toast over Simple mode, ${when}: its box against the status and STOP`, !!got, String(got));
    await ev(`__mock.st.stepError = null; return true`);
  };
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await light("grey", "ready, grey", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);
  await spaceDoesNothing("#simple, Off");
  await tall("Simple mode, Off");
  check("The status sentence is 17 px, the links 14 px, nothing in Simple mode under 14 px", (await style(".s-status", "fontSize")) === "17px" && (await style("#s-advanced", "fontSize")) === "14px" && (await ev(`return [...document.querySelectorAll("#simple *")].every((e) => parseFloat(getComputedStyle(e).fontSize) >= 14)`)), `${await style(".s-status", "fontSize")} ${await style("#s-advanced", "fontSize")}`);
  await shots3("off");
  await toastOver("Songs off, 420 × 600");
  await shot("simple-420-toast-off");
  await clearToasts();
  await metrics(210, 300, 2);
  await toastOver("Songs off, 210 × 300");
  await shot("simple-200pct-toast-off");
  await clearToasts();
  await metrics(420, 600, 1);
  await held("#s-help", "Make a help file", "rgb(29, 39, 40)"); // --surface-3
  await shot("simple-420-pressed-help");
  await release();
  await held("#s-advanced", "the Advanced link", "rgb(229, 237, 238)"); // --text
  await shot("simple-420-pressed-link");
  await release();
  await songs();
  await light("amber", "listening, the Run card", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
  await tall("Simple mode, Songs on");
  check("The Check link's rect after the .s-link change (left top width height)", true, await ev(`const r = document.getElementById("run-check").getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map((n) => Math.round(n * 10) / 10).join(" ")`));
  await shots3("songs-on-run-card");
  await toastOver("Songs on, 420 × 600");
  await shot("simple-420-toast-on");
  await clearToasts();
  await metrics(210, 300, 2);
  await toastOver("Songs on, 210 × 300");
  await shot("simple-200pct-toast-on");
  await clearToasts();
  await metrics(420, 600, 1);
  await ev(`__mock.micLost(); return true`);
  await light("red", "the red row with What to do", /^I lost the sound, so you're in charge now\. Tell your sound person, then press “Songs”\.$/);
  await tall("Simple mode, a red row with What to do");
  await shots3("red-what-to-do");
  await setup.sizes({ ...kit, style, metrics, tall, reachable, freshProfile, loadSetlist });
  // Make a help file: loading, ready with the words box, Save disabled while saving, saved, the e-mail failure, at 420 px and
  // at 200 % (the card and the list each scroll); Cancel at 200 % passes the click guard.
  await ev(`__mock.st.help.previewDelay = 600; return true`);
  await click("#s-help");
  await shot("simple-420-loading");
  check("Make a help file: Save waits while the files load", await ev(`return document.getElementById("help-save").disabled && /Getting the files ready/.test(document.getElementById("help-msg").textContent)`));
  await helpReady(3);
  check("Make a help file's Save sits at the right edge of its actions row, as the first run's Next does", await ev(`const a = document.querySelector("#help .fr-actions").getBoundingClientRect(), s = document.getElementById("help-save").getBoundingClientRect(); return Math.abs(a.right - s.right) < 1`), await ev(`return Math.round(document.querySelector("#help .fr-actions").getBoundingClientRect().right) + " / " + Math.round(document.getElementById("help-save").getBoundingClientRect().right)`));
  await ev(`__mock.st.help.previewDelay = 200; return true`);
  await tall("Make a help file, ready");
  await shots3("ready");
  await ev(`__mock.st.help.writeDelay = 1500; return true`);
  await click("#help-save");
  await sleep(200);
  await shot("simple-420-saving");
  check("Make a help file: a save in flight disables Save", await ev(`return document.getElementById("help-save").disabled`));
  check("Make a help file: saved, word for word", await waitFor(`return /^Saved .+\\.zip\\. Your e-mail program opens now\\. Type your tech lead's address, drag the file in, and send it\\.$/.test(document.getElementById("help-msg").textContent)`, 4000), await helpMsg());
  await ev(`__mock.st.help.writeDelay = 200; return true`);
  await tall("Make a help file, saved");
  await shots3("saved");
  await click("#help-cancel");
  await ev(`__mock.st.help.openError = "no mail program"; return true`);
  await click("#s-help");
  await helpReady(3);
  await click("#help-save");
  check("Make a help file: the e-mail failure, word for word, no error text on the card", await waitFor(`return /^Saved .+\\.zip\\. Its folder is open, but voxxa couldn't open your e-mail program\\. Send that file to your tech lead yourself\\.$/.test(document.getElementById("help-msg").textContent)`, 4000), await helpMsg());
  await shots3("email-failed");
  await ev(`__mock.st.help.openError = null; return true`);
  await metrics(210, 300, 2);
  await click("#help-cancel");
  check("200 %: Cancel passes the click guard and closes Make a help file", !(await helpShown()));
  await metrics(420, 600, 1);
  await setup.resumes({ ...kit, reset, walkIs });

  // 17. Advanced mode: one button base with five looks (pressed by a held mouse, the hover only where a
  // pointer hovers), every Advanced control at least 44 px tall (a slider by its own box or its label row, a checkbox by its label
  // row), the current-slide card's first two lines at 420 × 600 with the controls still on screen, the header wrapping and the
  // badge holding one line at 210 CSS px, nothing a tech lead reads under 14 px but the diagnostic report, the shadow token on the
  // toast and the modal, the Models heading. Screenshots and the button states sheet at 420 px and 200 %, titles
  // and the mock's made-up words only.
  const shots4 = async (name) => { await shot(`advanced-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`advanced-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const advUnder44 = () => ev(`${NAME} const row = (e) => { const r = e.getBoundingClientRect().height; if (r >= 44 || !["checkbox", "range"].includes(e.type)) return r;
      const l = e.closest("label") || (e.id && document.querySelector('label[for="' + e.id + '"]')); return l ? Math.max(r, l.getBoundingClientRect().height) : r; };
    return [...document.querySelectorAll("#app button, #app input, #app select, #app textarea, #app summary, #app a, #diag-overlay button, #diag-overlay textarea")]
      .filter((e) => e.checkVisibility()).map((e) => [name(e), Math.round(row(e))]).filter(([, h]) => h < 44);`);
  const advTall = async (screen) => { const u = await advUnder44(); check(`44 px: every control on ${screen} is at least 44 px tall, a slider or a checkbox by its label row where its own box is not`, u.length === 0, JSON.stringify(u)); };
  const smallText = () => ev(`${NAME} return [...document.querySelectorAll("#app *, #diag-overlay *")].filter((e) => e.checkVisibility() && parseFloat(getComputedStyle(e).fontSize) < 14).map((e) => name(e) + " " + getComputedStyle(e).fontSize);`);
  const hoverAt = async (sel) => { const p = await ev(`const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) }`); await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: p.x, y: p.y }); await sleep(20); };
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`);
  await load();
  await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await loadSetlist();
  await click("#s-advanced");
  check("The setlist is on the Slides tab", await waitFor(`return document.getElementById("slide-view").checkVisibility()`, 3000));
  await ev(`__mock.emit("song-detection", { rows: [{ song_title: "Alpha Hymn", probability: 0.7 }] }); return true`);
  await waitFor(`return document.getElementById("detect-section").checkVisibility()`);
  // The current card keeps room for two lines of its 18 px text, the Hearing row is whole, and
  // Detection comes after the controls, so they stay inside the 600 px window.
  const slide = await ev(`const r = (sel) => document.querySelector(sel).getBoundingClientRect(); const c = r("#current-slide"), t = r("#current-slide-text");
    return { card: Math.round(c.height), text: Math.round(t.height), textTop: Math.round(t.top - c.top), firstLineIn: t.top + 27 <= c.bottom, listenBottom: Math.round(r("#listen-btn").bottom), nextBottom: Math.round(r("#next-btn").bottom), blankBottom: Math.round(r("#blank-btn").bottom), helpBottom: Math.round(r("#help-btn").bottom), heard: Math.round(r(".heard-section").height), detect: Math.round(r("#detect-section").height) }`);
  check("At 420 × 600 the current card has room for two lines, the Hearing row is whole, and every control stays on screen", slide.text >= 54 && slide.heard >= 27 && slide.detect >= 60 && slide.textTop >= 0 && slide.firstLineIn && slide.listenBottom <= 600 && slide.nextBottom <= 600 && slide.blankBottom <= 600 && slide.helpBottom <= 600, JSON.stringify(slide));
  const strip = await ev(`const s = document.getElementById("song-strip").getBoundingClientRect(), c = [...document.querySelectorAll("#song-strip .song-chip")];
    return { strip: Math.round(s.height), chips: c.length, whole: c.every((e) => { const r = e.getBoundingClientRect(); return r.top >= s.top - 0.5 && r.bottom <= s.bottom + 0.5; }) }`);
  check("At 420 × 600 with detection shown the song strip shows every chip whole (the strip never shrinks under its 44 px chips)", strip.chips === 3 && strip.whole, JSON.stringify(strip));
  await advTall("Advanced, Slides");
  const smallSlides = await smallText();
  check("Nothing on the Slides tab is under 14 px", smallSlides.length === 0, JSON.stringify(smallSlides));
  await shots4("slides");
  // The Slides tab: Listen rests as the outline pill, hovers to surface-2, presses to surface-3; the song chips and
  // Export are 44 px boxes in the same rows as before.
  check("Listen rests as the outline pill (accent border and text on the surface)", (await style("#listen-btn", "borderTopColor")) === ACCENT && (await style("#listen-btn", "color")) === ACCENT && (await style("#listen-btn", "backgroundColor")) === "rgb(15, 21, 22)" && (await style("#listen-btn", "minHeight")) === "44px", `${await style("#listen-btn", "borderTopColor")} ${await style("#listen-btn", "backgroundColor")}`);
  await hoverAt("#listen-btn");
  check("The Listen hover lifts to surface-2 and never paints the accent (hover: hover)", (await style("#listen-btn", "backgroundColor")) === "rgb(21, 29, 30)" && (await style("#listen-btn", "color")) === ACCENT, await style("#listen-btn", "backgroundColor"));
  await held("#listen-btn", "Listen (the outline pill)", "rgb(29, 39, 40)");
  await shot("advanced-420-states-pressed-listen");
  await release();
  check("Export and the song chips are 44 px boxes", await ev(`return document.getElementById("export-setlist-btn").getBoundingClientRect().height >= 44 && [...document.querySelectorAll("#song-strip .song-chip")].every((c) => c.getBoundingClientRect().height >= 44)`));
  // The badge in its longest state and the header at 210 CSS px: the links wrap under the name and the badge, the badge holds
  // one line; the width of the longest state is reported.
  await click("#listen-btn"); // While Off the pill opens the check, and its big button starts
  await checkOpen();
  await click("#h-start");
  check("Listening from Advanced", await waitFor(`return __mock.st.running`, 3000));
  await held("#listen-btn", "Listen while listening", "rgb(29, 39, 40)");
  check("The pressed Listen keeps a readable label while listening (--text on surface-3)", (await style("#listen-btn", "color")) === "rgb(229, 237, 238)", await style("#listen-btn", "color"));
  await release();
  await ev(`__mock.machine("blank_hold", true); return true`);
  check("The badge's longest state", await waitFor(`return document.getElementById("status-badge").textContent === "Holding (interpreting signal)"`, 2000), await ev(`return document.getElementById("status-badge").textContent`));
  await metrics(210, 300, 2);
  await sleep(200);
  const header = await ev(`const h = document.querySelector("#app .header"), b = document.getElementById("status-badge").getBoundingClientRect(), g = document.getElementById("s-guide").getBoundingClientRect();
    return { scroll: h.scrollWidth, client: h.clientWidth, badgeWidth: Math.round(b.width), badgeLines: Math.round(b.height / 20), linksUnder: g.top >= b.bottom - 1, nowrap: getComputedStyle(document.getElementById("status-badge")).whiteSpace }`);
  check("At 210 CSS px the links wrap under the badge and the badge holds one line", header.linksUnder && header.badgeLines === 1 && header.nowrap === "nowrap", JSON.stringify(header));
  await shot("advanced-200pct-header-longest-badge");
  const wide = await ev(`const sec = document.querySelector(".slide-section"), tabs = document.querySelector(".tabs"), n = document.getElementById("next-btn").getBoundingClientRect(), s = document.querySelector('.tab[data-tab="settings"]').getBoundingClientRect();
    return { section: sec.scrollWidth - sec.clientWidth, tabs: tabs.scrollWidth - tabs.clientWidth, nextRight: Math.round(n.right), nextWidth: Math.round(n.width), settingsRight: Math.round(s.right) }`);
  check("At 210 CSS px the tabs and the Slides controls wrap: no sideways overflow, Settings and Next inside the window, Next keeps 44 px", wide.section <= 0 && wide.tabs <= 0 && wide.nextRight <= 210 && wide.settingsRight <= 210 && wide.nextWidth >= 44, JSON.stringify(wide));
  await click("#s-simple");
  check("200 %: Simple mode passes the click guard in the wrapped header", await visible("#simple"));
  await click("#s-advanced");
  await click("#s-guide");
  check("200 %: Set-up passes the click guard in the wrapped header", await visible("#firstrun"));
  await click("#fr-skip");
  await ev(`__mock.machine("listening", false); return true`);
  await sleep(100);
  const headerListening = await ev(`const h = document.querySelector("#app .header"); return { scroll: h.scrollWidth, client: h.clientWidth }`);
  check("At 210 CSS px the header with the Listening badge has no horizontal overflow", headerListening.scroll <= headerListening.client, JSON.stringify(headerListening));
  await metrics(420, 600, 1);
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-off")); return true`); // The pill is STOP; Off ends a session
  await waitFor(`return !__mock.st.running`, 3000);
  // Models: the download button idle, downloading with its bar, and the downloaded model's In use at full opacity.
  await click('.tab[data-tab="models"]');
  await advTall("Advanced, Models");
  check("The In use button keeps its green outline at full opacity (no shared :disabled)", (await style(".download-btn.downloaded", "opacity")) === "1" && (await style(".download-btn.downloaded", "borderTopColor")) === "rgb(34, 197, 94)" && (await ev(`return document.querySelector(".download-btn.downloaded").disabled`)));
  await held("#model-list .download-btn:not(.downloaded)", "a model's Download button", "rgb(29, 39, 40)");
  check("A pressed Download keeps a readable label under the pointer (--text on surface-3, never the hover's dark ink)", (await style("#model-list .download-btn:not(.downloaded)", "color")) === "rgb(229, 237, 238)", await style("#model-list .download-btn:not(.downloaded)", "color"));
  await shot("advanced-420-states-pressed-download");
  await release();
  await shots4("models-idle");
  await clickButton("#model-list", /^Download$/);
  await sleep(150);
  await shot("advanced-420-models-downloading");
  check("The download shows its bar", await ev(`return [...document.querySelectorAll("#model-list .progress-bar")].some((b) => b.checkVisibility())`));
  await waitFor(`return __mock.models.filter((m) => m.downloaded).length === 2`, 3000);
  await sleep(300);
  await shots4("models-downloaded");
  // Settings and the button states sheet: default, hover (a pointer), pressed (held), disabled, per look.
  await click('.tab[data-tab="settings"]');
  await advTall("Advanced, Settings");
  const smallSettings = await smallText();
  check("Nothing on the Settings tab is under 14 px", smallSettings.length === 0, JSON.stringify(smallSettings));
  check("The sliders and the checkbox rows are 44 px targets", await ev(`const h = (id) => document.getElementById(id).getBoundingClientRect().height; return h("smart-silence") >= 44 && h("smart-dwell") >= 44 && document.getElementById("http-api-toggle").closest("label").getBoundingClientRect().height >= 44`));
  await shots4("settings");
  check("The primary and secondary looks (Connect, Auto-detect)", (await style("#connect-presenter-btn", "backgroundColor")) === ACCENT && (await style("#connect-presenter-btn", "color")) === ON_ACCENT && (await style("#discover-btn", "backgroundColor")) === "rgb(21, 29, 30)" && (await style("#discover-btn", "borderTopColor")) === "rgba(255, 255, 255, 0.4)" && (await style("#connect-presenter-btn", "minHeight")) === "44px");
  await hoverAt("#discover-btn");
  check("The secondary hover is one surface up (hover: hover)", (await style("#discover-btn", "backgroundColor")) === "rgb(29, 39, 40)", await style("#discover-btn", "backgroundColor"));
  await shot("advanced-420-states-hover-secondary");
  await held("#connect-presenter-btn", "Connect (primary)", "rgb(6, 173, 178)"); // --accent-hover
  await shot("advanced-420-states-pressed-primary");
  await release();
  await held("#discover-btn", "Auto-detect (secondary)", "rgb(29, 39, 40)");
  await shot("advanced-420-states-pressed-secondary");
  await release();
  await ev(`document.getElementById("discover-btn").disabled = true; document.getElementById("connect-presenter-btn").disabled = true; return true`);
  check("A disabled primary or secondary dims to 0.5", (await style("#discover-btn", "opacity")) === "0.5" && (await style("#connect-presenter-btn", "opacity")) === "0.5");
  await shot("advanced-420-states-disabled");
  await ev(`document.getElementById("discover-btn").disabled = false; document.getElementById("connect-presenter-btn").disabled = false; return true`);
  check("No transition on any button (press and hover are instant colour changes)", (await movingIn("#app button")).length === 0, JSON.stringify(await movingIn("#app button")));
  // The diagnostic modal: Close at 44 × 44, the report's monospace at 11 px as the one kept size, the modal's shadow token.
  await click("#diag-btn");
  await waitFor(`return document.getElementById("diag-overlay").checkVisibility()`);
  await advTall("the diagnostic modal");
  const smallModal = (await smallText()).filter((n) => !/^textarea#diag-text/.test(n));
  check("In the modal only the diagnostic report is under 14 px (11 px, kept on purpose)", smallModal.length === 0 && (await style("#diag-text", "fontSize")) === "11px", JSON.stringify(smallModal));
  check("The modal card carries --shadow-overlay; Close is 44 × 44", (await style(".modal-card", "boxShadow")).includes("rgba(8, 13, 14, 0.5)") && (await ev(`const r = document.getElementById("diag-close").getBoundingClientRect(); return r.width >= 44 && r.height >= 44`)), await style(".modal-card", "boxShadow"));
  await shots4("diag-modal");
  await click("#diag-close");
  // The loader: the file picker is a button with a name and a Tab stop, Hymnary and Planning Center open.
  await load();
  await click("#s-advanced");
  await ev(`document.getElementById("hymnary-section").open = document.getElementById("pco-section").open = true; return true`);
  check("Choose files is a button (not a label) with a name, and the file input sits beside it, hidden", await ev(`const b = document.getElementById("file-btn"); return !!b && b.tagName === "BUTTON" && b.textContent.trim() === "Choose files" && b.nextElementSibling === document.getElementById("file-input") && document.getElementById("file-input").hidden`));
  check("The file picker's button opens the native picker through the input (click counted, never pressed here)", await ev(`let n = 0; const i = document.getElementById("file-input"); const orig = i.click; i.click = () => { n += 1; }; document.getElementById("file-btn").click(); i.click = orig; return n === 1`));
  await advTall("Advanced, the loader with both details open");
  await held("#file-btn", "Choose files (the file look)", "rgb(6, 173, 178)");
  await shot("advanced-420-states-pressed-file");
  await release();
  await shots4("loader");
  check("The Models heading reads Voice models", (await ev(`return document.querySelector("#section-models h2").textContent`)) === "Voice models");
  // The toast: --shadow-overlay in place of the raw black shadow, body size; 44 px tall (it takes a click).
  await ev(`__mock.st.stepError = "Bring WorshipTools Presenter to the front."; document.getElementById("next-btn").click(); return true`);
  check("The toast carries --shadow-overlay at body size and 44 px", await waitFor(`const t = document.querySelector(".toast"); return !!t && getComputedStyle(t).boxShadow.includes("rgba(8, 13, 14, 0.5)") && getComputedStyle(t).fontSize === "16px" && t.getBoundingClientRect().height >= 44`, 2000));
  await ev(`__mock.st.stepError = null; return true`);
  await clearToasts();
  await click("#s-simple");

  // 18. The Planning Center pair saved once (voxxa.pcoForm, restored at launch, Forget clears it), today's set at launch
  // (with FreeShow saved, load_setlist with no JSON once the reconnect settles; nothing sent), and Songs' re-sliced set (the
  // set-refreshed event) taken by the window as a load. Placeholder titles, words and keys only.
  const formBefore = await ev(`return localStorage.getItem("voxxa.presenterForm")`);
  await load();
  await click("#s-advanced");
  await ev(`document.getElementById("pco-section").open = true; return true`);
  check("No pair saved, no Forget link", !(await visible("#pco-forget")));
  await ev(`document.getElementById("pco-app-id").value = "app-placeholder"; document.getElementById("pco-secret").value = "secret-placeholder"; return true`);
  await click("#pco-connect-btn");
  check("A pair that connects is saved once", await waitFor(`const f = JSON.parse(localStorage.getItem("voxxa.pcoForm") || "null"); return !!f && f.appId === "app-placeholder" && f.secret === "secret-placeholder"`, 2000));
  check("The Forget link shows once a pair is saved", await visible("#pco-forget"));
  await load();
  await click("#s-advanced");
  await ev(`document.getElementById("pco-section").open = true; return true`);
  check("The saved pair is back after a restart", (await ev(`return document.getElementById("pco-app-id").value + "/" + document.getElementById("pco-secret").value`)) === "app-placeholder/secret-placeholder" && (await visible("#pco-forget")));
  await advTall("Advanced, the loader with a saved Planning Center pair");
  await ev(`document.getElementById("pco-forget").scrollIntoView({ block: "center" }); return true`);
  await shot("pco-saved");
  await click("#pco-forget");
  check("Forget clears the saved pair and the fields", (await ev(`return localStorage.getItem("voxxa.pcoForm") === null && document.getElementById("pco-app-id").value === "" && document.getElementById("pco-secret").value === ""`)) && !(await visible("#pco-forget")));
  const today = [{ title: "Delta Hymn", slides: [{ id: 0, text: "mike november" }, { id: 1, text: "oscar papa" }] }, { title: "Echo Hymn", slides: [{ id: 2, text: "quebec romeo" }] }];
  const seed = (songs, form) => ev(`localStorage.setItem("__mock.today", ${JSON.stringify(JSON.stringify(songs))}); localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(JSON.stringify(form))}); return true`);
  const loaded = `!document.getElementById("slide-view").hidden && document.getElementById("setlist-loader").hidden`;
  await seed(today, { kind: "free_show" });
  await load();
  check("With FreeShow saved, today's set is asked for (no JSON) after the reconnect settles", await waitFor(`const c = __mock.calls.map((x) => x.cmd), r = c.indexOf("connect_presenter"), l = c.indexOf("load_setlist"); return r >= 0 && l > r && __mock.calls[l].args.setlistJson === undefined`, 3000),
    await ev(`return __mock.calls.map((c) => c.cmd).join(",")`));
  check("The window takes today's songs as a load, and nothing is sent", (await waitFor(`return ${loaded} && __mock.st.songs.length === 2`, 2000)) && !(await ev(`return __mock.calls.some((c) => ["step_manual", "jump_to_song", "blank_manual", "start_listening"].includes(c.cmd))`)));
  await click("#s-advanced");
  await shot("todays-set-at-launch");
  await click("#s-simple");
  await seed([], { kind: "free_show" });
  await load();
  check("No set built today: nothing loads and the loader stays", (await waitFor(`return __mock.calls.some((c) => c.cmd === "load_setlist")`, 3000)) && (await ev(`return __mock.st.songs === null && document.getElementById("slide-view").hidden`)));
  await seed(today, { kind: "keystroke", keystroke_profile: "worship_tools_presenter" });
  await load();
  await sleep(500);
  check("With another app saved, no set is read at launch", (await ev(`return __mock.calls.filter((c) => c.cmd === "load_setlist").length`)) === 0);
  await ev(`__mock.emit("set-refreshed", ${JSON.stringify(today)}); return true`);
  check("Songs' re-sliced set (set-refreshed) reaches the window as a load", await waitFor(`return ${loaded}`, 2000));
  await ev(`localStorage.removeItem("__mock.today"); ${formBefore === null ? 'localStorage.removeItem("voxxa.presenterForm")' : `localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(formBefore)})`}; return true`);
  await load();

  // 19. The top-right flags (src/flags/), raised through the mock's `flag`
  // event. Placeholder words only: flags.rs owns the real ones, and its tests hold them to their lengths.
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
  const COVERS = "#status-badge, .header .s-back, [data-flag-anchor], [data-flag-floor], #run-stop-note";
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
    const at = await placed(); check(`flags: ${page}: at the right edge, under the anchor, over no control`, at === "ok", at); await shot(`t33-${page.replace(/\W+/g, "-")}`);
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
  const RUN_ROW = "#run-back, #run-next-btn, #run-stop", HOME_ROW = "#prev-btn, #listen-btn, #next-btn, #blank-btn";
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
  check("flags: the check page opens, its Sound and Slides-app rows red with What to do", await waitFor(`return document.getElementById("health").checkVisibility() && document.querySelectorAll("#h-rows [id^=do-]").length === 2`, 4000));
  await flagsOn("the check page");
  await rowsOn("the check page", "#health button[data-flag-floor], #health [data-flag-floor] button, #h-start, #h-again, #h-close, #h-rows button"); // the page covers Simple mode's own rows
  await ev(`__mock.st.health.result = ${healthWas}; return true`);
  await click("#h-again");
  check("flags: the check page, green again", await waitFor(`return !document.getElementById("h-start").disabled`, 2000));
  await click("#h-start");
  check("flags: Start Songs starts listening", await waitFor(`return __mock.st.running && document.getElementById("run-card").checkVisibility()`, 4000));
  await flagsOn("the Run card");
  await rowsOn("the Run card", `${ROWS}, ${RUN_ROW}`); // the Check link sits in the status card's corner, under the flags like the rest of the card (the floors are the tools and the control rows)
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

  // No flag takes focus or calls a window API. Each is read once, assertive for a lost app and a
  // verdict that is not ready, polite for the rest; the same flag twice is not read again.
  await ev(`document.getElementById("run-now").focus(); return true`);
  const winBefore = await winCalls();
  for (const name of ["lost", "back", "manual", "ready", "audio", "notReady"]) { // the ready one before audio: it clears it
    const f = F[name];
    await raise(f);
    await sleep(150);
    const loud = name === "lost" || name === "notReady";
    check(`flags: ${name} leaves focus where it was`, await ev(`return document.activeElement === document.getElementById("run-now")`));
    const said = await ev(`return document.querySelector('#flags [role="${loud ? "alert" : "status"}"]').textContent`);
    check(`flags: ${name} is read once, ${loud ? "assertive" : "polite"}`, said === `${f.text} ${f.detail}`, said);
  }
  check("flags: no window API was called", (await winCalls()) === winBefore);
  await ev(`document.querySelector('#flags [role="alert"]').textContent = ""; return true`);
  await raise(F.notReady);
  await sleep(150);
  check("flags: the same flag twice is not read again", (await ev(`return document.querySelector('#flags [role="alert"]').textContent`)) === "");
  // lost, then back in its place; manual; ready, then not_ready in its place; audio newest: four, newest first. Three are
  // in the view; as many as fit above the Run card's buttons show, the rest go under "+N more".
  const FLAGS = `[...document.querySelectorAll("#flags .flag:not(.leaving)")].filter((f) => f.checkVisibility())`;
  // focus() calls on the flags and the anchors (only an operator's own act moves focus, never to an anchor).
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
  // A dismissed flag fades for 250 ms; while it does it takes no room and no press, so the flags that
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
  check("flags: right after a dismiss, while the flag fades, every control of the Run card takes a press", ghost === "ok", ghost);
  await sleep(300);
  await raise(F.audio); // the four again
  check("flags: four flags again", await waitFor(`return document.querySelectorAll("#flags .flag:not(.leaving)").length === 3 && !document.querySelector("#flags .flag-more").hidden`, 1000));
  // The bar (the re-check's sliver): where not one whole flag fits under the anchor, the flags fold into one 44 px bar,
  // "N notices · Show", its words whole, in the first gap that holds it; where no gap holds it, nothing of the layer shows.
  await metrics(210, 300, 2);
  await ev(`document.getElementById("run-back").scrollIntoView({ block: "start" }); return true`);
  await sleep(300);
  check("flags: at 200 % with the sticky group at the foot, what shows of the layer sits above the group, never over its controls", (await ev(`const g = document.getElementById("run-bottom").getBoundingClientRect(); return ${SHOWN}.every((f) => f.getBoundingClientRect().bottom <= g.top + 0.5)`)) && (await clear(RUN_ROW)).startsWith("ok"), `${await placed()}; ${await clear(RUN_ROW)}`);
  // The layer waits there, and a scroll that opens room brings the notices back, over no control.
  await ev(`document.getElementById("run-back").scrollIntoView({ block: "end" }); return true`);
  check("flags: a scroll that opens room above the Run card's rows brings the bar or a whole flag back, over no control",
    (await waitFor(`return ${SHOWN}.length >= 1`, 1000)) && (await placed()) === "ok", `${await shownNow()}; ${await placed()}`);
  await ev(`document.getElementById("run-back").scrollIntoView({ block: "start" }); return true`);
  await sleep(300);
  at = await clear(RUN_ROW);
  check("flags: four flags up, the Run card's control rows stay pressable at 200 %", at.startsWith("ok"), at);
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
  // Settings keeps the scroll its rows' pass above left: its last button, Diagnostics, in view, where the Updates row sits
  // 165 px under the tab bar, too little for the newest flag with its detail and "+3 more", so the bar shows there (as it
  // should). The top of Settings is its scroller at 0. The newest flag shows with its detail, 8 px under the tab bar: the
  // layer placed for this page, not a frame left from the one before.
  await ev(`document.getElementById("section-settings").scrollTop = 0; return true`);
  check("flags: at the top of Settings at 420 × 600 the newest flag shows", await waitFor(`const f = ${FLAGS}[0], top = document.querySelector("nav.tabs").getBoundingClientRect().bottom + 8;
    return !!f?.matches(".flag-audio-input-changed") && f.querySelector(".flag-detail").checkVisibility() && Math.abs(document.getElementById("flags").getBoundingClientRect().top - top) < 1`, 1000), await placed());
  await ev(`${FLAGS}[0]?.querySelector(".flag-x").focus(); return true`);
  await countFocus();
  const sat = await rowUnderTabs(0);
  await sleep(300);
  check("flags: a scrolled page with the control row near the top gives the bar, 4 notices · Show, directly under the row", (await isBar())
    && (await ev(`return document.querySelector("#flags .flag-more").getBoundingClientRect().top >= document.getElementById("connect-presenter-btn").getBoundingClientRect().bottom`)), `row ${sat} px under the tabs; ${await shownNow()}`);
  check("flags: a focused flag folded into the bar is no operator's act: no focus() call, focus drops to body",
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
  // the control it came from when that is a visible control outside the flags and no anchor, else to body.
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
  // 43.99, not 44: Chromium lays out in 1/64 px, so anything between is float noise in the rect ("44.00" failed once).
  const flagUnder44 = await ev(`return [...document.querySelectorAll("#flags button")].filter((b) => b.checkVisibility()).map((b) => { const r = b.getBoundingClientRect(); return r.width < 43.99 || r.height < 43.99 ? b.textContent + " " + r.width.toFixed(2) + "×" + r.height.toFixed(2) : ""; }).filter(Boolean).join("; ")`);
  check("flags: every button on a flag, Less included, and the stack's × are at least 44 × 44", flagUnder44 === "", flagUnder44);
  await pressEsc();
  check("flags: Esc closes the stack opened from an anchor's control, and focus goes to body, never the anchor", await isShut("document.body"), await active());
  // Opened from Make a help file, closed from the newest flag (which stays in view) after Make a help file has gone from view.
  await ev(`document.getElementById("s-help").focus({ preventScroll: true }); const m = document.querySelector("#flags .flag-more"); m.focus(); m.click(); return true`);
  check("flags: +N more opens the stack again", await isOpen(4));
  await ev(`${FLAGS}[0].querySelector(".flag-x").focus(); document.getElementById("s-help").style.display = "none"; return true`);
  await pressEsc();
  check("flags: Esc closes the stack whose control has gone from view, and focus goes to body, not to a flag", await isShut("document.body"), `${await active()}; ${await shownNow()}`);
  await ev(`document.getElementById("s-help").style.display = ""; return true`);
  await ev(`${FLAGS}[0]?.querySelector(".flag-x").focus(); return true`);
  await pressEsc();
  check("flags: Esc dismisses the focused flag and focus goes to the next flag's dismiss", await waitFor(`return document.querySelectorAll("#flags .flag:not(.leaving)").length === 3 && document.activeElement && document.activeElement.classList.contains("flag-x") && document.activeElement.checkVisibility()`, 1000));

  // Manual (STOP in a session), every flag dismissed, then the four a session start or a re-arm in place clears.
  await ev(`__mock.follow(3, 2); return true`);
  check("flags: STOP puts voxxa in Manual", await waitFor(`return __mock.st.running && __mock.st.following === 2`, 3000));
  await sleep(1300); // Simple mode's poll sees Manual
  await ev(`for (const x of document.querySelectorAll("#flags .flag-x")) x.click(); return true`);
  check("flags: × dismisses each flag", await waitFor(`return !document.querySelector("#flags .flag")`, 1000));
  for (const f of [F.notReady, F.audio, F.back, F.manual]) await raise(f);
  // In Manual the Run card shows, so how many flags fit under the anchor depends on when its rows land (the 1 s poll):
  // the stack is read from the model's side, three flags with the manual one first and the fourth counted.
  check("flags: four flags in Manual, the manual one on top", (await waitFor(`const fs = [...document.querySelectorAll("#flags .flag:not(.leaving)")];
    return fs.length === 3 && fs[0].classList.contains("flag-manual") && /^(\\+[1-3] more|4 notices · Show)$/.test(document.querySelector("#flags .flag-more").textContent)`, 2000)) !== false,
    `${await order()} | ${await ev(`return document.querySelector("#flags .flag-more").textContent`)}`);

  // The big button on a flag takes the pill's path (voxxa-listen), so it makes the same calls as
  // the button between ◀ and ▶: in Manual the check without the page, then the re-arm. A refused start keeps the flag and
  // lets it be pressed again (a refusal in Manual opens the check page on that result); a re-arm clears the flags.
  await ev(`__mock.st.startError = "Placeholder refusal"; return true`);
  const callsAt = await ev(`return __mock.calls.length`);
  // While the start runs the button looks as a disabled button does (main.css .secondary-btn:disabled).
  const look = await ev(`const b = document.querySelector("#flags .flag-manual .flag-act"); b.click(); const d = Object.assign(document.createElement("button"), { className: "secondary-btn", disabled: true });
    document.body.append(d); const s = getComputedStyle(b), t = getComputedStyle(d), out = [s.opacity, s.cursor].join(" ") + (b.getAttribute("aria-disabled") === "true" ? "" : " not aria-disabled") + " / " + [t.opacity, t.cursor].join(" ");
    d.remove(); b.click(); return out`);
  check("flags: a big button that is running looks disabled, as a disabled button", look.split(" / ")[0] === look.split(" / ")[1], look);
  check("flags: a refused start keeps the flag and the button comes back", await waitFor(`const m = document.querySelector("#flags .flag-manual"); return !!m && m.querySelector(".flag-act").getAttribute("aria-disabled") !== "true" && __mock.calls.some((c) => c.cmd === "start_listening")`, 3000));
  await sleep(1000); // the same 1 s window the main button gets below
  check("flags: a second press while the start runs sends nothing", (await ev(`return __mock.calls.slice(${callsAt}).filter((c) => c.cmd === "start_listening").length`)) === 1);
  if (await visible("#health")) await click("#h-close");
  // The commands each press sends, in order: Simple mode's poll asks get_status and get_presenter_info every second in
  // either window, at times of its own, so those two are left out of the comparison.
  const pressCalls = (from) => ev(`return __mock.calls.slice(${from}).map((c) => c.cmd).filter((c) => !["get_status", "get_presenter_info"].includes(c)).join(",")`);
  const flagCalls = await pressCalls(callsAt);
  const mainAt = await ev(`return __mock.calls.length`);
  await ev(`document.getElementById("listen-btn").click(); return true`);
  await sleep(1000);
  if (await visible("#health")) await click("#h-close"); // as after the flag's press: the refusal in Manual opened the check page
  check("flags: the flag's big button makes the same calls as the main button", (await pressCalls(mainAt)) === flagCalls, `${flagCalls} | ${await pressCalls(mainAt)}`);
  // The flag's big button only ever starts. A re-arm that succeeded re-enables it (the badge's class
  // changes) before Simple mode's poll sees it and clears the flags (a re-arm in place sends no
  // session-started); a second press in that gap finds voxxa following and sends nothing.
  await countFocus();
  const twiceAt = await ev(`return __mock.calls.length`);
  const pressedTwice = await ev(`__mock.st.startError = null; const b = document.querySelector("#flags .flag-manual .flag-act"); b.focus(); window.__fc.n = 0; b.click();
    for (let i = 0; i < 300 && !document.getElementById("listen-btn").classList.contains("active"); i++) await new Promise((r) => setTimeout(r, 10));
    await new Promise((r) => setTimeout(r, 20)); const again = document.querySelector("#flags .flag-manual:not(.leaving) .flag-act");
    if (!again || again.getAttribute("aria-disabled") === "true") return "no second press possible: " + (again ? "still aria-disabled" : "the flag gone");
    again.click(); return "pressed";`);
  check("flags: after a re-arm that succeeded, the flag's big button takes a second press before the flag clears", pressedTwice === "pressed", pressedTwice);
  check("flags: a re-arm in place clears presenter_back, manual, audio and the verdict that is not ready", await waitFor(`return !document.querySelector("#flags .flag:not(.leaving)")`, 4000), await order());
  await ev(`__mock.st.clearLag = 0; return true`);
  await sleep(500);
  check("flags: and voxxa is still following, no stop sent, one start", await ev(`return __mock.st.running && !__mock.st.following && !__mock.calls.slice(${twiceAt}).some((c) => c.cmd === "stop_listening") && __mock.calls.slice(${twiceAt}).filter((c) => c.cmd === "start_listening").length === 1`),
    await ev(`return __mock.calls.slice(${twiceAt}).map((c) => c.cmd).join(",")`));
  // A session start is no operator's act: clearing the focused flag calls no focus(), focus drops to body.
  check("flags: a session-start clear of the focused flag calls no focus(), and focus drops to body", (await focusCalls()) === 0 && (await ev(`return document.activeElement === document.body`)),
    `${await focusCalls()} calls; ${await active()}`);
  // And with a flag the session keeps (a ready verdict; a session start drops presenter_lost): focus leaves the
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
  check("flags: a session start that clears the focused flag and keeps another drops focus to body at once, no focus() call",
    kept === "body" && (await focusCalls()) === 0 && (await ev(`return document.activeElement === document.body && !!document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`)),
    `${kept}; ${await focusCalls()} calls; ${await active()}`);
  await dismissAll();
  await waitFor(`return document.getElementById("run-stop").checkVisibility()`, 3000); // the window looks once a second: before it knows of this session, Off is what it shows already
  // A presenter_lost flag up, then Off, then Songs: once the session starts the flag is gone, since voxxa
  // follows again (an app still lost is flagged again by the new session's probe).
  await waitFor(`return document.querySelector('[data-mode="songs"]').getAttribute("aria-checked") === "true"`, 3000); // the mock began that session by itself: before Simple mode's poll sees it, Off has nothing to end
  await off();
  await waitFor(`return !__mock.st.running`, 3000);
  await raise(F.lost);
  await waitFor(`return !!document.querySelector("#flags .flag-presenter-lost:not(.leaving)")?.checkVisibility()`, 1000);
  await songs();
  check("flags: a session start clears presenter_lost", await waitFor(`return __mock.st.running && !document.querySelector("#flags .flag-presenter-lost:not(.leaving)")`, 4000), await order());
  // The new session's probe can flag an app still lost before Simple mode's status poll first sees the
  // session (a slow get_status). The session's clear comes before the probe's flag, never after it: the flag stays up.
  await off();
  await waitFor(`return !__mock.st.running`, 3000);
  await sleep(1300); // Simple mode's poll sees the session gone
  await dismissAll();
  const lateClear = await ev(`document.dispatchEvent(new CustomEvent("voxxa-start")); // the start itself, as after Songs' check
    for (let i = 0; i < 1000 && !__mock.st.running; i++) await new Promise((r) => setTimeout(r, 2));
    __mock.emit("flag", ${JSON.stringify(F.lost)}); await new Promise((r) => setTimeout(r, 2500));
    return !!document.querySelector("#flags .flag-presenter-lost:not(.leaving)")?.checkVisibility() || "cleared: " + [...document.querySelectorAll("#flags .flag")].map((f) => f.className).join(" ")`);
  check("flags: a presenter_lost the new session raises before the poll sees the session stays up", lateClear === true, String(lateClear));
  await dismissAll();
  await raise(F.audio);
  await ev(`document.querySelector("#flags .flag-audio-input-changed .flag-act").click(); return true`);
  check("flags: Open the check opens the check page", await waitFor(`return document.getElementById("health").checkVisibility()`, 3000));
  await click("#h-close");
  await raise(F.ready);
  check("flags: a ready verdict clears the audio flag", await waitFor(`return !document.querySelector("#flags .flag-audio-input-changed:not(.leaving)")`, 1000));
  check("flags: a ready verdict clears itself after 6 s", await waitFor(`return !document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`, 8000));
  await raise({ ...F.ready, text: "Quebec romeo two." });
  await ev(`document.querySelector("#flags .flag-gate-verdict .flag-x").focus(); return true`);
  await sleep(7000);
  check("flags: a ready verdict stays while focus is inside it (WCAG 2.2.1)", await ev(`return !!document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`));
  // Focus still inside it, the window losing focus (document.hasFocus() false) restarts the 6 s.
  await ev(`Object.defineProperty(document, "hasFocus", { value: () => false, configurable: true }); dispatchEvent(new Event("blur")); return true`);
  check("flags: and clears 6 s after the window loses focus, focus still inside it", await waitFor(`return !document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`, 8000));
  // With the window not in front, not even the operator's dismiss moves focus.
  await raise(F.lost);
  await raise(F.manual);
  await waitFor(`return ${FLAGS}.length === 2`, 1000);
  await ev(`document.querySelector("#flags .flag-manual .flag-x").focus(); return true`);
  await countFocus();
  await pressEsc();
  check("flags: with the window not in front, Esc dismisses with no focus() call, focus on body",
    await waitFor(`return !document.querySelector("#flags .flag-manual:not(.leaving)") && document.activeElement === document.body`, 1000) && (await focusCalls()) === 0, `${await focusCalls()} calls; ${await active()}`);
  await ev(`delete document.hasFocus; return true`);
  await dismissAll();
  await raise({ ...F.ready, text: "Quebec romeo three." });
  await ev(`document.querySelector("#flags .flag-gate-verdict .flag-x").focus(); return true`);
  await sleep(300);
  await ev(`document.activeElement.blur(); return true`);
  check("flags: and clears 6 s after focus leaves", await waitFor(`return !document.querySelector("#flags .flag-gate-verdict:not(.leaving)")`, 8000));

  // In Simple mode at 420 × 600: dismissing a flag by a real press hands focus to the next flag's
  // dismiss; dismissing the last, focus having been nowhere before the flags, leaves focus on body, never on Off.
  await load();
  await ev(`document.activeElement.blur(); return true`);
  await raise(F.lost);
  await raise(F.manual);
  await waitFor(`return ${FLAGS}.length === 2`, 1000);
  await sleep(300); // the entrance (--dur-base) and the stack's placing are over: "stood" is where the flag rests, not where it is arriving
  const stood = await ev(`const r = document.querySelector("#flags .flag-presenter-lost").getBoundingClientRect(); return { top: r.top, width: r.width }`);
  let p = await pointerAt("#flags .flag-presenter-lost .flag-x");
  await mouse("mousePressed", p);
  await mouse("mouseReleased", p);
  const fade = await ev(`await new Promise(requestAnimationFrame); await new Promise(requestAnimationFrame); const g = document.querySelector("#flags .flag-presenter-lost.leaving");
    if (!g) return null; const r = g.getBoundingClientRect(); return { top: r.top, width: r.width }`);
  check("flags: a flag dismissed under another fades where it stood", !!fade && Math.abs(fade.top - stood.top) <= 1 && Math.abs(fade.width - stood.width) <= 1, `${JSON.stringify(fade)} vs ${JSON.stringify(stood)}; ${await ev(`const l = document.getElementById("flags"), g = document.querySelector("#flags .flag-presenter-lost"); return "layer top " + l.getBoundingClientRect().top + " style " + l.style.top + " | leaving style.top " + (g && g.style.top) + " offsetTop " + (g && g.offsetTop) + " | children " + [...l.children].map((c) => c.className.replace("flag ", "") + (c.hidden ? "(hidden)" : "")).join(" > ")`)}`);
  check("flags: dismissing a flag by a press hands focus to the next flag's dismiss, else the one before it",
    await waitFor(`return document.activeElement === document.querySelector("#flags .flag-manual:not(.leaving) .flag-x")`, 1000), await active());
  p = await pointerAt("#flags .flag-manual .flag-x");
  await mouse("mousePressed", p);
  await mouse("mouseReleased", p);
  await sleep(400);
  check("flags: dismissing the only flag by a press leaves focus on body, never an anchor", await ev(`return !document.querySelector("#flags .flag") && document.activeElement === document.body`), await active());
  // A press that began on a flag and ends after a replacement in its slot does nothing to the new one,
  // on its dismiss and on its action.
  await raise(F.lost);
  await waitFor(`return ${FLAGS}.length === 1`, 1000);
  p = await pointerAt("#flags .flag-presenter-lost .flag-x");
  await mouse("mousePressed", p);
  await raise({ ...F.lost, cause: "closed", text: "Lost alpha two." });
  await sleep(150);
  await mouse("mouseReleased", p);
  await sleep(300);
  check("flags: a dismiss pressed on a flag replaced before the release leaves the new flag up", await ev(`const f = document.querySelector("#flags .flag-presenter-lost:not(.leaving)"); return !!f && f.querySelector(".flag-text").textContent === "Lost alpha two."`));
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
  check("flags: Enter on a dismiss after a press dragged off it dismisses the flag shown now", await waitFor(`return !document.querySelector("#flags .flag-presenter-lost:not(.leaving)")`, 1000));
  await dismissAll();
  await raise(F.audio);
  await waitFor(`return ${FLAGS}.length === 1`, 1000);
  p = await pointerAt("#flags .flag-audio-input-changed .flag-act");
  await mouse("mousePressed", p);
  await raise({ ...F.audio, text: "Audio november two." });
  await sleep(150);
  await mouse("mouseReleased", p);
  await sleep(300);
  check("flags: an action pressed on a flag replaced before the release does nothing", !(await ev(`return !!document.getElementById("health")?.checkVisibility()`)));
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
  check("flags: 160 and 240 characters, the long flag shown whole at 420 × 600", (await ev(`return document.querySelector("#flags .flag-presenter-lost").checkVisibility()`)) && (await whole()) === "ok", `${await whole()}; ${await shownNow()}`);
  await shot("t33-long-420");
  // Simple mode's own rows are floors: a third flag would carry the stack down over Make a help file and Advanced.
  await raise(F.audio);
  await sleep(300);
  const tallRows = await clear("#s-help, #s-advanced");
  check("flags: Simple mode, three tall flags up: Make a help file and Advanced take a press", tallRows.startsWith("ok"), `${tallRows}; ${await shownNow()}; help at ${await ev(`const r = document.getElementById("s-help").getBoundingClientRect(); return Math.round(r.top) + "-" + Math.round(r.bottom)`)}`);
  await shot("t33-tall-420");
  await ev(`document.querySelector("#flags .flag-audio-input-changed .flag-x").click(); return true`);
  await waitFor(`return !document.querySelector("#flags .flag-audio-input-changed")`, 1000);
  await metrics(210, 300, 2);
  await sleep(300);
  check("flags: at 200 % the long flag does not fit under the anchor, and the bar shows, 2 notices · Show", (await flagCount()) === 0 && (await moreText()) === "2 notices · Show", `${await flagCount()} shown; ${await moreText()}`);
  await click("#flags .flag-more");
  check("flags: at 200 % Show opens both whole, inside the window, every detail behind Details", (await isOpen(2)) && (await whole()) === "ok" && (await ev(`return ${FLAGS}.every((f) => !f.querySelector(".flag-detail").checkVisibility())`)), await whole());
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
  check("flags: a focused flag pushed out of the view is no operator's act: no focus() call, focus drops to body",
    await waitFor(`return !document.querySelector("#flags .flag-audio-input-changed:not(.leaving)") && document.activeElement === document.body`, 1000) && (await focusCalls()) === 0,
    `${await focusCalls()} calls; ${await active()}`);
  await metrics(420, 600, 1);
  await sleep(300);

  // Under reduced motion a flag does not move.
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  await raise(F.audio);
  check("flags: under reduced motion a flag's animation takes 0 s", (await waitFor(`const f = document.querySelector("#flags .flag-audio-input-changed"); return !!f && getComputedStyle(f).animationDuration === "0s"`, 1000)) !== false);
  await send("Emulation.setEmulatedMedia", MOTION_ON);
  check("flags: a malformed payload is dropped with one warning", await ev(`const n = document.querySelectorAll("#flags .flag").length, warn = console.warn; let warned = 0;
    console.warn = (...a) => { warned += 1; warn(...a); }; __mock.emit("flag", { kind: "weather", text: "Whiskey." }); console.warn = warn;
    return document.querySelectorAll("#flags .flag").length === n && warned === 1`));
  await load();

  // 15. Every window way in goes through the check. The mock's
  // start_listening answers as the backend does (following refuses; Manual re-arms in place; a STOP since the press
  // refuses; after a mic change a new session begins), and each check counts the commands the press made. No check
  // here reads the words.
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; __mock.st.health.delay = 50; return true`);
  const GREEN = [[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]];
  const rows = (r) => ev(`__mock.st.health.result.rows = ${JSON.stringify(r)}; return true`);
  const tally = () => ev(`const n = (c) => __mock.calls.filter((x) => x.cmd === c).length; return { check: n("check_ready"), start: n("start_listening"), stop: n("stop_listening"), follow: n("follow") }`);
  const delta = async (a) => { const b = await tally(); return JSON.stringify(Object.fromEntries(Object.keys(a).map((k) => [k, b[k] - a[k]]))); };
  const counts = (check, start, stop, follow) => JSON.stringify({ check, start, stop, follow });
  // The face the control shows: both are in the page, one is visible.
  const FACE = `[...document.querySelectorAll("#listen-btn .face")].find((f) => f.checkVisibility({ visibilityProperty: true })).textContent.trim()`;
  const pill = () => ev(`return (document.getElementById("listen-btn").classList.contains("active") ? "STOP state" : "start state") + ": " + ${FACE}`);
  const mode = (running, following) => ev(`Object.assign(__mock.st, { running: ${running}, following: ${following}, micChanged: false, startError: null }); return true`);
  const polled = () => sleep(1300); // Simple mode's poll (every second) brings the backend's state to the pill
  const pageUp = () => visible("#health");
  const following = (f) => waitFor(`return __mock.st.running && __mock.st.following === ${f}`, 3000);
  const toasted = (re) => ev(`return [...document.querySelectorAll(".toast")].some((t) => ${re}.test(t.textContent))`);
  const clearToasts5 = () => ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); return true`);
  await rows(GREEN);
  await loadSetlist(); // the Slides controls (the pill among them) show once a set is loaded
  await click("#s-advanced");
  await waitFor(`return document.getElementById("listen-btn").checkVisibility()`, 2000);
  // The pill on #app while Off.
  await mode(false, 0);
  await polled();
  check("Off: the pill reads Let voxxa change slides", (await pill()) === "start state: Let voxxa change slides", await pill());
  at = await tally(); // `at` is the section-13 counter's, reused for command tallies here
  await click("#listen-btn");
  check("The pill while Off opens the check, and nothing starts", (await checkOpen()) && (await delta(at)) === counts(1, 0, 0, 0), await delta(at));
  await click("#h-close");
  check("The check closed with Not now: 0 starts", (await waitFor(`return !document.getElementById("health").checkVisibility()`, 2000)) && (await delta(at)) === counts(1, 0, 0, 0), await delta(at));
  await rows([[0, -12, 0], [0, 1, 0], [6, 1, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await click("#listen-btn");
  check("A Songs 6 result disables the check's big button; 0 starts", (await waitFor(`return document.getElementById("health").checkVisibility() && document.getElementById("h-rows").textContent.includes("I can't find") && document.getElementById("h-start").disabled`, 3000)) && JSON.parse(await delta(at)).start === 0, await delta(at));
  await click("#h-close");
  await rows(GREEN);
  at = await tally();
  await click("#listen-btn");
  await checkOpen();
  await click("#h-start");
  check("The big button on Ready: exactly 1 start_listening", (await following(0)) && (await sleep(400), (await delta(at)) === counts(1, 1, 0, 0)), await delta(at));
  check("Then the pill shows its STOP state", (await pill()) === "STOP state: ■ STOP F20", await pill());
  // While Off: the tray's big button opens the check (0 starts until its button); its STOP is a STOP.
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-off")); return true`);
  await waitFor(`return !__mock.st.running`, 3000);
  await polled();
  at = await tally();
  await ev(`__mock.emit("tray-listen"); return true`);
  check("Tray start while Off: the check opens, 0 starts", (await checkOpen()) && JSON.parse(await delta(at)).start === 0, await delta(at));
  await click("#h-close");
  at = await tally();
  await ev(`__mock.emit("tray-stop"); return true`);
  await sleep(500);
  check("Tray STOP while Off: 1 follow, and voxxa stays off", (await delta(at)) === counts(0, 0, 0, 1) && !(await ev(`return __mock.st.running`)), await delta(at));
  await click("#listen-btn");
  await checkOpen();
  await click("#h-start");
  await following(0);
  // Off in Simple mode while following ends the session with 1 stop_listening and no STOP.
  await click("#s-simple");
  await polled();
  at = await tally();
  await off();
  check("Off while following: 1 stop_listening, 0 follow", (await waitFor(`return !__mock.st.running`, 3000)) && (await delta(at)) === counts(0, 0, 1, 0), await delta(at));
  // Simple mode's Songs: one check, then exactly 1 start_listening, and no second check page.
  await polled();
  at = await tally();
  await songs();
  await following(0);
  await sleep(600);
  check("Songs: one check, then exactly 1 start_listening, no second page", (await delta(at)) === counts(1, 1, 0, 0) && !(await pageUp()), await delta(at));
  // The tray while following: its start makes no call; STOP sends 1 follow and no stop_listening.
  at = await tally();
  await ev(`__mock.emit("tray-listen"); return true`);
  await sleep(500);
  check("Tray start while following: 0 checks, 0 starts, no page", (await delta(at)) === counts(0, 0, 0, 0) && !(await pageUp()), await delta(at));
  await ev(`__mock.emit("tray-stop"); return true`);
  check("Tray STOP while following: 1 follow, 0 stop_listening", (await following(2)) && (await delta(at)) === counts(0, 0, 0, 1), await delta(at));
  // Manual: the Run card and the badge carry data-state manual (the stage strip in section 14).
  await polled();
  check("Manual: the Run card's state is manual", await waitFor(`return document.getElementById("run-card").dataset.state === "manual"`, 2000), await ev(`return document.getElementById("run-card").dataset.state`));
  check("Manual: the badge carries data-state manual", await ev(`return document.getElementById("status-badge").dataset.state === "manual"`));
  // A flag's big button in Manual takes the pill's path (voxxa-listen): the check without the page, then the
  // re-arm; the manual flag clears once Simple mode's poll sees the re-arm in place.
  await raise(F.manual);
  await waitFor(`return !!document.querySelector("#flags .flag-manual:not(.leaving)")?.checkVisibility()`, 1000);
  at = await tally();
  await ev(`document.querySelector("#flags .flag-manual .flag-act").click(); return true`);
  check("A flag's big button in Manual: 1 check_ready, 1 start_listening, no page", (await following(0)) && (await sleep(400), (await delta(at)) === counts(1, 1, 0, 0)) && !(await pageUp()), await delta(at));
  check("The manual flag clears after the re-arm in place", await waitFor(`return !document.querySelector("#flags .flag-manual:not(.leaving)")`, 3000));
  await raise(F.manual);
  await waitFor(`return !!document.querySelector("#flags .flag-manual:not(.leaving)")?.checkVisibility()`, 1000);
  at = await tally();
  await ev(`document.querySelector("#flags .flag-manual .flag-act").click(); return true`);
  await sleep(600);
  check("While following a flag's big button makes no call", (await delta(at)) === counts(0, 0, 0, 0), await delta(at));
  await dismissAll();
  await raise(F.audio);
  await waitFor(`return !!document.querySelector("#flags .flag-audio-input-changed:not(.leaving)")?.checkVisibility()`, 1000);
  at = await tally();
  await ev(`document.querySelector("#flags .flag-audio-input-changed .flag-act").click(); return true`);
  check("A flag's Open the check in a session opens the check on the visible page, 0 starts", (await waitFor(`return document.getElementById("health").checkVisibility() && !!document.querySelector("#simple #health")`, 3000)) && JSON.parse(await delta(at)).start === 0, await delta(at));
  await click("#h-close");
  await dismissAll();
  // Manual on #app: the pill reads Let voxxa change slides; one press re-arms within 1 s with no page.
  await click("#s-advanced");
  await ev(`__mock.follow(3, 2); return true`);
  await polled();
  check("Manual: the pill reads Let voxxa change slides", (await pill()) === "start state: Let voxxa change slides", await pill());
  await sleep(1100); // a press within a second of the flip to Manual was meant for STOP, as on the Run card's slot
  at = await tally();
  const pressedAt = Date.now();
  await click("#listen-btn");
  const back = await following(0);
  const took = Date.now() - pressedAt;
  await sleep(400);
  check("One press in Manual: 1 check_ready, then 1 start_listening, no page, following within 1 s", back && took < 1000 && (await delta(at)) === counts(1, 1, 0, 0) && !(await pageUp()), `${await delta(at)} ${took} ms`);
  check("Then the pill shows its STOP state", (await pill()) === "STOP state: ■ STOP F20", await pill());
  // A session the page did not start (an HTTP start): the pill shows its STOP state; pressing it is STOP, no check.
  await mode(true, 0);
  await polled();
  check("A session the page did not start: the pill shows its STOP state", (await pill()).startsWith("STOP state"), await pill());
  at = await tally();
  await click("#listen-btn");
  check("Pressing it: 1 follow, no check, no page", (await following(2)) && (await delta(at)) === counts(0, 0, 0, 1) && !(await pageUp()), await delta(at));
  // The tray's big button in Manual: the same calls as the pill's.
  await polled();
  at = await tally();
  await ev(`__mock.emit("tray-listen"); return true`);
  check("Tray start in Manual: 1 check_ready, 1 start_listening, no page", (await following(0)) && (await sleep(400), (await delta(at)) === counts(1, 1, 0, 0)) && !(await pageUp()), await delta(at));
  // Not ready in Manual: no start; the page opens on that result, and the check is not run twice.
  await click("#listen-btn"); // following: the pill is STOP
  await following(2);
  await rows([[0, -12, 0], [3, 0, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]);
  await polled();
  at = await tally();
  await click("#listen-btn");
  check("Not ready in Manual: the page opens on that result, 0 starts", await waitFor(`return document.getElementById("health").checkVisibility() && document.getElementById("h-start").disabled`, 3000), await delta(at));
  await sleep(500);
  check("Not ready in Manual: check_ready ran once, not twice", (await delta(at)) === counts(1, 0, 0, 0), await delta(at));
  await click("#h-close");
  await rows(GREEN);
  // Two presses 100 ms apart join one re-arm.
  await polled();
  at = await tally();
  await ev(`const b = document.getElementById("listen-btn"); b.click(); setTimeout(() => b.click(), 100); return true`);
  await following(0);
  await sleep(600);
  check("Two presses 100 ms apart: 1 check_ready and 1 start_listening", (await delta(at)) === counts(1, 1, 0, 0), await delta(at));
  // The Companion's start wins the same second: refused with FOLLOWING_MSG while following, the toast only.
  await click("#listen-btn");
  await following(2);
  await polled();
  await clearToasts5();
  await ev(`__mock.st.startError = "I'm already following."; return true`);
  at = await tally();
  await click("#listen-btn");
  await sleep(150);
  await ev(`__mock.st.following = 0; return true`); // the Companion's start
  await sleep(900);
  check("Refused with FOLLOWING_MSG while following: the toast, no page, the pill in its STOP state", (await toasted(/^I couldn't start\. I'm already following\. Press “Let voxxa change slides” to try again\.$/)) && !(await pageUp()) && (await pill()).startsWith("STOP state"), `${await pill()} ${await delta(at)}`);
  await ev(`__mock.st.startError = null; return true`);
  // STOP while the re-arm is in flight wins: the tray's STOP, then the Run card's.
  await click("#listen-btn");
  await following(2);
  await ev(`__mock.st.health.delay = 1500; return true`);
  await polled();
  at = await tally();
  await click("#listen-btn");
  await sleep(300);
  await ev(`__mock.emit("tray-stop"); return true`);
  await sleep(2200);
  check("The tray's STOP during the re-arm: 1 follow, the re-arm refused, Manual, the pill Let voxxa change slides", JSON.parse(await delta(at)).follow === 1 && (await ev(`return __mock.st.following === 2`)) && (await pill()) === "start state: Let voxxa change slides", `${await delta(at)} ${await pill()}`);
  if (await pageUp()) await click("#h-close");
  await click("#s-simple");
  await polled();
  at = await tally();
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-listen")); return true`);
  check("#run-stop is enabled and takes the STOP face within 300 ms of the re-arm starting", await waitFor(`return !document.getElementById("run-stop").disabled && document.getElementById("run-stop").dataset.face === "stop"`, 300), await ev(`return document.getElementById("run-stop").dataset.face`));
  await click("#run-stop");
  await sleep(2200);
  check("#run-stop during the re-arm: 1 follow, the re-arm refused, Manual", JSON.parse(await delta(at)).follow === 1 && (await ev(`return __mock.st.following === 2`)), await delta(at));
  if (await pageUp()) await click("#h-close");
  await ev(`__mock.st.health.delay = 50; return true`);
  // Manual after a mic change: the page runs the full check, and its big button
  // begins the new session with no stop_listening of the page's own; the old loop's listening-stopped (before or after
  // the start returns) shows no device-loss toast, and the pill ends in its STOP state.
  await click("#s-advanced");
  for (const [device, after] of [["Laptop microphone", false], ["Desk USB input", true]]) {
    await click('.tab[data-tab="settings"]');
    await waitFor(`return [...document.getElementById("select-device").options].some((o) => o.value === ${JSON.stringify(device)})`, 2000);
    await ev(`const s = document.getElementById("select-device"); s.value = ${JSON.stringify(device)}; s.dispatchEvent(new Event("change")); return true`);
    await sleep(300);
    await click('.tab[data-tab="home"]');
    await clearToasts5();
    await ev(`__mock.st.handbackStop = ${JSON.stringify(after ? "after" : "before")}; return true`);
    at = await tally();
    await click("#listen-btn");
    check(`listening-stopped ${after ? "after" : "before"} the reply: after a mic change the check page runs the full check`, (await checkOpen()) && JSON.parse(await delta(at)).start === 0, await delta(at));
    // Every label the pill shows from here, with its time: the old loop's listening-stopped is not read as Off.
    await ev(`window.__labels = []; new MutationObserver(() => window.__labels.push([Date.now(), ${FACE}])).observe(document.getElementById("listen-btn"), { attributes: true, attributeFilter: ["class"] }); return true`);
    await click("#h-start");
    await following(0);
    await sleep(600);
    check(`${after ? "after" : "before"} the reply: 1 start_listening, 0 stop_listening, no device-loss toast, the pill in its STOP state`, JSON.parse(await delta(at)).start === 1 && JSON.parse(await delta(at)).stop === 0 && !(await toasted(/I lost the sound/)) && (await pill()).startsWith("STOP state"), `${await delta(at)} ${await pill()}`);
    if (after) check("The old loop's listening-stopped after the reply leaves the pill in its STOP state, without the button's own face between", await ev(`return window.__labels.every(([t, s]) => t < __mock.st.stoppedAt || s !== "Let voxxa change slides")`), await ev(`return JSON.stringify(window.__labels) + " stopped at " + __mock.st.stoppedAt`));
    await click("#listen-btn");
    await following(2);
    await polled();
  }
  // The same hand-back refused at its read: no stop_listening, the toast, Manual kept.
  await click('.tab[data-tab="settings"]');
  await ev(`const s = document.getElementById("select-device"); s.value = "Laptop microphone"; s.dispatchEvent(new Event("change")); return true`);
  await sleep(300);
  await click('.tab[data-tab="home"]');
  await clearToasts5();
  await ev(`__mock.st.startError = "I can't see which slide is up in FreeShow. Press “Let voxxa change slides” to try again."; return true`);
  at = await tally();
  await click("#listen-btn");
  await checkOpen();
  await click("#h-start");
  await sleep(900);
  check("A hand-back refused at its read: 0 stop_listening, the toast, the pill Let voxxa change slides, the badge manual", JSON.parse(await delta(at)).stop === 0 && (await toasted(/^I couldn't start\. I can't see which slide is up in FreeShow\. Press “Let voxxa change slides” to try again\.$/)) && (await pill()) === "start state: Let voxxa change slides" && (await ev(`return document.getElementById("status-badge").dataset.state === "manual"`)), `${await delta(at)} ${await pill()}`);
  await ev(`__mock.st.startError = null; __mock.st.micChanged = false; return true`);
  // STOP while the hand-back's start is in flight wins, as in the re-arm: the tray's
  // STOP on #app, then #run-stop on Simple mode's Run card (enabled through it). Each sends 1 follow, the mocked start
  // is refused ("STOP came first"), and the old session runs on in Manual with the new mic still pending.
  await ev(`__mock.st.startDelay = 1500; return true`);
  for (const [device, way] of [["Desk USB input", "tray"], ["Laptop microphone", "run-stop"]]) {
    await click('.tab[data-tab="settings"]');
    await ev(`const s = document.getElementById("select-device"); s.value = ${JSON.stringify(device)}; s.dispatchEvent(new Event("change")); return true`);
    await sleep(300);
    await click('.tab[data-tab="home"]');
    if (way === "run-stop") await click("#s-simple");
    await polled();
    at = await tally();
    if (way === "tray") await click("#listen-btn"); else await ev(`document.dispatchEvent(new CustomEvent("voxxa-listen")); return true`);
    await checkOpen();
    await click("#h-start");
    if (way === "tray") {
      await sleep(300);
      await ev(`__mock.emit("tray-stop"); return true`);
    } else {
      check("#run-stop is enabled and takes the STOP face within 300 ms of the hand-back starting", await waitFor(`return !document.getElementById("run-stop").disabled && document.getElementById("run-stop").dataset.face === "stop"`, 300), await ev(`return document.getElementById("run-stop").dataset.face`));
      await click("#run-stop");
    }
    await sleep(1800);
    check(`${way === "tray" ? "the tray's STOP" : "#run-stop"} during the hand-back: 1 start_listening and 1 follow, the start refused, the old session on in Manual`,
      JSON.parse(await delta(at)).start === 1 && JSON.parse(await delta(at)).follow === 1 && (await ev(`return __mock.st.running && __mock.st.following === 2 && __mock.st.micChanged`)), `${await delta(at)} ${await ev(`return [__mock.st.running, __mock.st.following, __mock.st.micChanged].join(" ")`)}`);
    if (way === "tray") check("Then the pill reads Let voxxa change slides", (await pill()) === "start state: Let voxxa change slides", await pill());
    if (await pageUp()) await click("#h-close");
    await ev(`if (!__mock.st.running || __mock.st.following !== 2) Object.assign(__mock.st, { running: true, following: 2 }); return true`);
    if (way === "run-stop") await click("#s-advanced");
  }
  await ev(`__mock.st.startDelay = 300; __mock.st.micChanged = false; return true`);
  // Off in Manual: 1 stop_listening, and no check or start.
  await click("#s-simple");
  await polled();
  at = await tally();
  await off();
  check("Off in Manual: 1 stop_listening, 0 check_ready, 0 start_listening", (await waitFor(`return !__mock.st.running`, 3000)) && (await delta(at)) === counts(0, 0, 1, 0), await delta(at));
  await polled();
  check("Off: the Run card's state is driving and the badge is in its Off state", await waitFor(`return document.getElementById("run-card").dataset.state === "driving" && document.getElementById("status-badge").dataset.state === "ready"`, 2000),
    await ev(`return document.getElementById("run-card").dataset.state + " " + document.getElementById("status-badge").dataset.state`));
  // A flag's big button (voxxa-listen) while Off: the check opens, 0 starts until its button.
  await click("#s-advanced");
  await polled();
  at = await tally();
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-listen")); return true`);
  check("voxxa-listen while Off opens the check, 0 starts", (await checkOpen()) && JSON.parse(await delta(at)).start === 0, await delta(at));
  // A Ready 60 s old or more: the button checks again, and voxxa starts by itself on the new Ready.
  await ev(`window.__realNow = Date.now; Date.now = () => window.__realNow() + 61000; return true`);
  at = await tally();
  await ev(`__mock.st.startDelay = 1500; __mock.st.health.delay = 700; return true`);
  await click("#h-start");
  await sleep(300);
  check("A press on a Ready 61 s old checks again, 0 starts meanwhile", (await pageUp()) && (await delta(at)) === counts(1, 0, 0, 0), await delta(at));
  await waitFor(`return __mock.calls.filter((c) => c.cmd === "start_listening").length > ${at.start}`, 3000);
  check("The new Ready starts voxxa, once", (await following(0)) && JSON.parse(await delta(at)).start === 1, await delta(at));
  await ev(`delete __mock.st.health.delay; __mock.st.startDelay = 300; Date.now = window.__realNow; return true`);
  check("The pill sent no stop_listening in any state (the three are the three Offs)", (await ev(`return __mock.calls.filter((c) => c.cmd === "stop_listening").length`)) === 3);
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-off")); return true`);
  await load();

  // The Look setting: Day sets data-theme="day" and persists as
  // voxxa.theme; a reload keeps it and the select shows it; a garbage value leaves the dark set on.
  await click("#s-advanced");
  await click('.tab[data-tab="settings"]');
  await ev(`const s = document.getElementById("select-theme"); s.value = "day"; s.dispatchEvent(new Event("change", { bubbles: true })); return true`);
  check("Look: Day sets the attribute and persists", await ev(`return document.documentElement.dataset.theme === "day" && JSON.parse(localStorage.getItem("voxxa.theme")) === "day"`));
  // Advanced mode keeps the dark set, whichever look is on, and the sentence beside the choice says so.
  const inFront = async () => [await style("#app", "backgroundColor"), await style("#app", "color"), await style(".tab.active", "backgroundColor"), await style("#select-theme", "backgroundColor")].join(" ");
  check("Look: Advanced mode stays dark", (await inFront()) === "rgb(8, 13, 14) rgb(229, 237, 238) rgb(9, 194, 199) rgb(21, 29, 30)", await inFront());
  check("Look: the Settings hint says that Advanced mode stays dark", (await ev(`return document.getElementById("select-theme").nextElementSibling.textContent`)).endsWith(" Advanced mode stays dark."));
  await shot("look-day-advanced-settings");
  await click("#s-simple");
  check("Look: Day reaches the Simple page", (await style("body", "backgroundColor")) === "rgb(244, 242, 236)" && (await style('[data-mode="off"]', "backgroundColor")) === "rgb(18, 122, 114)", await style('[data-mode="off"]', "backgroundColor"));
  await load();
  check("Look: Day survives a reload and the select shows it", await ev(`return document.documentElement.dataset.theme === "day" && document.getElementById("select-theme").value === "day"`));
  await ev(`localStorage.setItem("voxxa.theme", JSON.stringify("light")); return true`);
  await load();
  check("Look: a garbage value leaves the dark set on and the select on Dark", await ev(`return !document.documentElement.hasAttribute("data-theme") && document.getElementById("select-theme").value === "dark"`));
  await ev(`localStorage.removeItem("voxxa.theme"); return true`);
  await load();

  // A double press on the Start face runs one check_ready (main.js's listenPress dedupes); the face is the
  // big button's in Manual with no re-arm in flight, and the slot is never disabled.
  await ev(`__mock.st.songs = ${JSON.stringify(runSet.setlist)}; __mock.st.running = true; __mock.st.following = 2; __mock.st.machine = "listening"; return true`);
  check("Manual on a fresh page: the slot shows the Start face, enabled", await waitFor(`const b = document.getElementById("run-stop"); return b.checkVisibility() && b.dataset.face === "start" && !b.disabled && document.getElementById("s-word").textContent === "You're in charge"`, 4000), await ev(`return document.getElementById("run-stop").dataset.face + " " + document.getElementById("s-word").textContent`));
  await sleep(1100); // the slot ignores presses for 1 s after its face flips (the same rule): the two presses come after that
  const startFaceChecks = await calls("check_ready");
  await ev(`const b = document.getElementById("run-stop"); b.click(); b.click(); return true`);
  await sleep(900);
  check("the big button sends one check for two presses", (await calls("check_ready")) - startFaceChecks === 1, `check_ready +${(await calls("check_ready")) - startFaceChecks}`);
  await ev(`__mock.st.following = 0; __mock.st.running = false; return true`);
  await load();

  // Simple mode fits the window (the fold budget): off, waiting, following, in two holds, in a red
  // row and Manual, at 420 × 600 nothing scrolls and STOP (either face), the switch, a 56 px header and a sentence of at most 3
  // lines are all inside the window; at 210 × 300 (Windows 200 %) and at 390 × 500 STOP stays in view without a
  // scroll, and a focused control scrolled into view clears the sticky group (WCAG 2.4.11). A screenshot per state and size.
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show" })); return true`);
  await load();
  await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; __mock.models[0].downloaded = __mock.models[0].loaded = true; __mock.st.songs = ${JSON.stringify(runSet.setlist)}; return true`);
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: ${JSON.stringify(runSet.setlist)} })); return true`);
  await sleep(1400); // the hero's settle, and the poll
  const fitsDetail = () => ev(`const p = document.getElementById("simple"), stop = document.getElementById("run-stop"), sw = document.querySelector(".s-switch"); return "scroll " + p.scrollHeight + "/" + p.clientHeight + " | width " + p.scrollWidth + "/" + p.clientWidth + " | stop " + (stop.checkVisibility() ? Math.round(stop.getBoundingClientRect().bottom) : "hidden") + " | switch " + Math.round(sw.getBoundingClientRect().bottom) + " | head " + document.querySelector(".s-head").getBoundingClientRect().height + " | sentence " + document.getElementById("s-sentence").getBoundingClientRect().height + " | " + document.getElementById("s-word").textContent + " | " + document.getElementById("s-sentence").textContent`);
  const stopInView = () => ev(`const e = document.getElementById("run-stop"), p = document.getElementById("simple"); if (p.scrollWidth > p.clientWidth) return false; if (!e.checkVisibility()) return true; const r = e.getBoundingClientRect(); return r.top >= 0 && r.bottom <= innerHeight`); // and never a sideways scroll
  const fitsAt = async (state, maxSentence = 72) => {
    await metrics(420, 600, 1); await sleep(300);
    check(`Simple mode fits the window: ${state}`, await ev(`const p = document.getElementById("simple"); const stop = document.getElementById("run-stop"); const stopOk = !stop.checkVisibility() || (stop.getBoundingClientRect().top >= 0 && stop.getBoundingClientRect().bottom <= innerHeight); return p.scrollHeight <= p.clientHeight && p.scrollWidth <= p.clientWidth && document.scrollingElement.scrollTop === 0 && stopOk && document.querySelector(".s-switch").getBoundingClientRect().bottom <= innerHeight && document.querySelector(".s-head").getBoundingClientRect().height <= 56 && document.getElementById("s-sentence").getBoundingClientRect().height <= ${maxSentence}`), await fitsDetail());
    await shot(`fits-420-${state}`);
    await metrics(210, 300, 2); await sleep(300);
    check(`STOP in view at 210 × 300 without a scroll: ${state}`, await stopInView(), await fitsDetail());
    check(`the whole sentence can be read at 210 × 300: ${state}`, await ev(`const s = document.getElementById("s-sentence"); return s.scrollHeight <= s.clientHeight + 1`), await ev(`const s = document.getElementById("s-sentence"); return s.scrollHeight + " in " + s.clientHeight + " | " + s.textContent`));
    if (state === "following") {
      await ev(`document.getElementById("run-now").focus(); return true`); await sleep(150);
      check("a focused NOW block clears the sticky group at 210 × 300 (2.4.11)", await ev(`const g = document.getElementById("run-bottom").getBoundingClientRect(), r = document.activeElement.getBoundingClientRect(); return document.activeElement.id === "run-now" && r.bottom <= g.top`), await ev(`return document.activeElement.id + " " + document.activeElement.getBoundingClientRect().bottom + " vs group top " + document.getElementById("run-bottom").getBoundingClientRect().top`));
      await ev(`document.getElementById("run-check").focus(); return true`); await sleep(150);
      check("the focused Check link clears the sticky group at 210 × 300 (2.4.11)", await ev(`const g = document.getElementById("run-bottom").getBoundingClientRect(), r = document.activeElement.getBoundingClientRect(); return document.activeElement.id === "run-check" && r.bottom <= g.top`), await ev(`return document.activeElement.id + " " + document.activeElement.getBoundingClientRect().bottom + " vs group top " + document.getElementById("run-bottom").getBoundingClientRect().top`));
      await ev(`document.activeElement.blur(); document.getElementById("simple").scrollTop = 0; return true`);
    }
    await shot(`fits-210-${state}`);
    await metrics(390, 500, 1); await sleep(300);
    check(`STOP in view at 390 × 500 without a scroll: ${state}`, await stopInView(), await fitsDetail());
    for (const [w, h, s] of [[336, 480, 1.25], [280, 400, 1.5]]) { // Windows 125 % and a window the operator narrowed
      await metrics(w, h, s); await sleep(300);
      check(`STOP in view and no sideways scroll at ${w} × ${h}: ${state}`, await stopInView(), await fitsDetail());
    }
    await metrics(420, 600, 1); await sleep(300);
  };
  await fitsAt("Off");
  await ev(`__mock.st.running = true; __mock.st.machine = "listening"; __mock.st.isBlank = true; return true`);
  check("fits: waiting reached", await waitFor(`return document.getElementById("s-word").textContent === "I'm ready" && document.getElementById("run-card").checkVisibility()`, 4000), await fitsDetail());
  await fitsAt("waiting");
  await ev(`__mock.goto(2); return true`);
  check("fits: following reached", await waitFor(`return document.getElementById("s-word").textContent === "I'm changing slides" && /Last change/.test(document.getElementById("run-reason").textContent)`, 4000), await fitsDetail());
  await fitsAt("following");
  await ev(`__mock.watchdog(1, 1); return true`);
  check("fits: the sound is gone reached", await waitFor(`return document.getElementById("s-word").textContent === "I can't hear"`, 4000), await fitsDetail());
  await fitsAt("sound-gone");
  await ev(`__mock.watchdog(0, 1); __mock.machine("blank_hold", true); return true`);
  check("fits: talking reached", await waitFor(`return document.getElementById("s-word").textContent === "No song right now"`, 4000), await fitsDetail());
  await fitsAt("talking");
  await ev(`__mock.machine("singing", false); __mock.presenterError("refused"); __mock.presenterError("let go of Shift, Ctrl, Alt and Win, then press the key again"); return true`); // the first makes the row red, the second has a toast
  check("fits: a red row while following reached", await waitFor(`return document.getElementById("s-light").classList.contains("red") && document.getElementById("s-runbook").checkVisibility()`, 4000), await fitsDetail());
  // The presenter-error's 6-second toast sits in the window's foot band; it must never take STOP's click.
  const underStop = () => ev(`const r = document.getElementById("run-stop").getBoundingClientRect(), hit = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2); return (hit ? hit.tagName.toLowerCase() + "#" + hit.id + "." + hit.className : "none") + " | toasts " + document.querySelectorAll("#toast-container .toast").length + " | stop bottom " + Math.round(r.bottom)`);
  for (const [w, h, s] of [[420, 600, 1], [210, 300, 2], [390, 500, 1]]) {
    await metrics(w, h, s); await sleep(250);
    check(`a toast never covers STOP at ${w} × ${h}`, await ev(`const r = document.getElementById("run-stop").getBoundingClientRect(), hit = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2); return !!document.querySelector("#toast-container .toast") && !!hit && !!hit.closest("#run-stop")`), await underStop());
  }
  await metrics(420, 600, 1); await sleep(250);
  await fitsAt("red-row");
  await ev(`__mock.emit("slide-advanced", { slide_index: 2, total_slides: 6, slide_text: "", next_slide_text: "", song_title: "Bravo Hymn" }); return true`);
  await click("#run-stop");
  check("fits: Manual reached", await waitFor(`return document.getElementById("s-word").textContent === "You're in charge" && document.getElementById("run-stop").dataset.face === "start"`, 4000), await fitsDetail());
  await fitsAt("Manual", 48);
  await ev(`__mock.st.running = false; __mock.st.following = 0; return true`);
  await load();

  // Advanced mode on #app, in its own file so the page can be tested alone.
  await advancedRows({ ...kit, metrics });
  // The Run card's cards leave STOP, Next and Back one in sight and working, the same way.
  await cardRows({ ...kit, metrics });
  // The check page while its check runs, and the cards in the Day look, the same way.
  await checkRows({ ...kit, metrics });
  // Changing the songs, on both pages, the same way.
  await songsRows({ ...kit, metrics, setlist, walkIs, reset, esc });
  // The rehearsal: its button on the check page and its card, the same way.
  await rehearsalRows({ ...kit, metrics });
  // The main window has one voice, the same way.
  console.log(`letters: ${await letters()}`);
  await stateRows({ ...kit, metrics });
  // Every state a person can meet, at 420 px and at 200 % text, for a person to look at; the same way.
  await lookRows({ ...kit, metrics });
  await setup.looks(kit);
  await setup.inputs({ ...kit, walkIs, reset });
  await setup.appList(kit);
  await setup.freeShow({ ...kit, walkIs, reset });
  await setup.download(kit);
  await setup.waves({ ...kit, metrics, motion });
  await setup.opening({ ...kit, metrics, motion });
  await setup.firstLook(kit);
  await graphics.cardStep({ ...kit, metrics });
  await graphics.fileOnItsWay({ ...kit, metrics });
  await graphics.noCard(kit);
  await graphics.fromCheck(kit);
  await setup.oneFilled(kit);
  await ev(`localStorage.clear(); return true`);
  await load();

  // The detector bites: a planted inline style is refused and counted, then left out of the total.
  const before = csp.length;
  await ev(`document.body.insertAdjacentHTML("beforeend", '<div id="planted" style="color: rgb(255, 0, 0)"></div>'); return true`);
  await sleep(500);
  check("CSP detector: a planted inline style is refused and seen", (await ev(`return getComputedStyle(document.getElementById("planted")).color !== "rgb(255, 0, 0)"`)) && csp.length > before, csp.slice(before).join(" | "));
  csp.splice(before);
  check("CSP: zero violations on every page of this run", csp.length === 0, csp.join(" | "));
  check("the Settings tab filled itself in each time", unloaded.length === 0, `${unloaded.length} times not`);
} catch (err) {
  check("e2e ran to the end", false, String(err && err.stack || err));
}

const failed = results.filter((r) => !r.pass).length;
fs.writeFileSync(path.join(OUT, "results.json"), JSON.stringify(results, null, 2));
console.log(`\n${results.length - failed} passed, ${failed} failed; screenshots in ${OUT}`);
await shutdown(failed ? 1 : 0);
