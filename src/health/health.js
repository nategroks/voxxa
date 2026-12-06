// The Sunday health check page (ADR-034 § 4; src/health/, its own row). Simple mode opens it when
// Songs is chosen, before listening starts; Start Songs on the page is the one way on. It reads one
// command (check_ready) and the operator trace event for the HOLD test, and starts nothing itself.
// Tokens v2 (ADR-037); nothing animates; no slide text, no heard words, no shadow line (FA-109).
import "./health.css";
import { healthState, todayLine, techColour, TECH, CHECK_FAILED, passLine } from "./logic.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const put = (el, t) => { if (el.textContent !== t) el.textContent = t; };

const page = document.createElement("section");
page.id = "health";
page.hidden = true;
page.tabIndex = -1;
page.setAttribute("aria-label", "Health check");
page.innerHTML = `
  <div class="h-top" id="h-top"><span class="h-top-dot" aria-hidden="true"></span><span id="h-top-line" role="status" aria-live="polite"></span></div>
  <ul class="h-rows" id="h-rows"></ul>
  <p class="h-pass" id="h-pass" hidden></p>
  <p class="h-today" id="h-today" hidden></p>
  <details class="h-tech" id="h-tech"><summary>For the tech lead</summary><ul id="h-hidden"></ul></details>
  <div class="h-actions" data-flag-floor>
    <button class="h-start" id="h-start">Start Songs</button>
    <button class="h-again" id="h-again">Check again</button>
  </div>
  <button class="s-link h-close" id="h-close" data-flag-floor>Not now</button>`;
// The page's own elements; it joins #simple when it first opens (this module loads before Simple mode's root exists).
const $ = (id) => page.querySelector(`#${id}`);

// What the page knows: the last check's answer, whether the check itself failed, the HOLD test's code
// (5 not yet, 1 asked again, 0 seen: a press then a release through the real key or /pause), the loaded
// songs Simple mode hands over, and the promise of the open page with its resolver.
let result = null, failed = false, hold = 5, pressed = false, songs = [], done = null, finish = null, shown = 0, mismatch = false;
// The saved choices the check needs (firstrun.js writes them): the device by name, the presenter's key profile.
const saved = (k) => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
const LEVEL = { green: "ok", amber: "a note", red: "a problem", grey: "not yet" };

function render() {
  // V21: a keystroke driver active while FreeShow is configured forces the Slides-app row red (code 9).
  const rows = result ? result.rows.map((r, i) => (i === 4 ? [hold] : i === 1 && mismatch ? [9] : r)) : [];
  const hidden = (result && result.hidden) || [];
  const h = healthState(rows, hidden);
  $("h-top").dataset.colour = failed ? "red" : h.colour;
  shown = failed ? 3 : result ? h.health : 0; // what the Run card's Check link shows (V14)
  put($("h-top-line"), failed ? "Not ready yet" : h.top);
  $("h-rows").replaceChildren(...(failed ? [line("grey", "Check", CHECK_FAILED)] : h.rows.map((r) => line(r.colour, r.name, r.sentence, r.runbook, r.refresh))));
  // V21: the last session's pass p95, red past the slow threshold.
  const pass = result ? passLine(result.pass_p95, result.pass_slow_ms) : null;
  $("h-pass").hidden = !pass;
  if (pass) { $("h-pass").dataset.colour = pass[0]; put($("h-pass"), pass[1]); }
  $("h-tech").hidden = hidden.length === 0;
  // A red tech-lead row is why the top line is red: its section opens so the reason shows.
  if (hidden.some(([, code]) => techColour(code) === "red")) $("h-tech").open = true;
  $("h-hidden").replaceChildren(...hidden.map(([name, code, value]) => line(techColour(code), TECH[name] || name, value === null ? "not measured" : String(value))));
  const today = result && result.today;
  $("h-today").hidden = !today;
  put($("h-today"), today ? todayLine(today) : "");
  $("h-start").disabled = failed || !result || !h.canStart;
}

// One row: a colour dot with its level as the label, the name, the sentence, and "What to do" on a red row with a
// runbook, or "Refresh from FreeShow" on a Songs row whose fix is the set re-sliced (ADR-038).
function line(colour, name, text, runbook, refresh) {
  const li = document.createElement("li");
  const dot = document.createElement("span"), label = document.createElement("span"), body = document.createElement("span");
  dot.className = "h-dot"; dot.dataset.colour = colour; dot.setAttribute("role", "img"); dot.setAttribute("aria-label", LEVEL[colour]);
  label.className = "h-name"; label.textContent = name;
  body.className = "h-text"; body.textContent = text;
  li.append(dot, label, body);
  if (runbook || refresh) { li.dataset.flagFloor = ""; // a row with a button is a control row the flags stay above (T-33)
    const link = document.createElement("button");
    link.className = "s-link h-link";
    if (runbook) { link.textContent = "What to do"; link.dataset.runbook = runbook; link.onclick = () => invoke("open_runbook", { name: runbook }).catch((err) => console.error("open_runbook:", err)); }
    else { link.textContent = "Refresh from FreeShow"; link.id = "h-refresh"; link.onclick = refreshSet; }
    body.append(document.createTextNode(" "), link);
  }
  return li;
}

// Refresh from FreeShow (ADR-038): the loaded order re-sliced from FreeShow's slides now, the songs handed to the
// window (main.js applies them as a load does: the strip, Simple mode, the recent snapshot), then the check again.
async function refreshSet() {
  $("h-refresh").disabled = true;
  try {
    songs = (await invoke("refresh_set_from_freeshow")) || [];
    document.dispatchEvent(new CustomEvent("voxxa-set-refreshed", { detail: songs }));
  } catch (err) { console.error("refresh_set_from_freeshow:", err); }
  run();
}

async function run() {
  $("h-start").disabled = true;
  const form = saved("voxxa.presenterForm") || {};
  const args = { device: saved("voxxa.audioDevice") || null, profile: form.keystroke_profile || null, songs };
  try { result = await invoke("check_ready", args); failed = false; } catch (err) { failed = true; console.error("check_ready:", err); }
  // V21: FreeShow configured but a keystroke driver active (a failed reconnect fell back): refuse Songs.
  const info = form.kind === "free_show" ? await invoke("get_presenter_info").catch(() => null) : null;
  mismatch = !!(info && info.kind !== "free_show");
  render();
}

// Close the page and answer `openHealth`: true for Start Songs, false for Not now or Esc. The keys bound
// for the HOLD test are released unless Songs starts (which binds them itself).
function leave(go) {
  const f = finish;
  done = finish = null;
  page.hidden = true;
  if (!go) invoke("release_hotkeys").catch((err) => console.error("release_hotkeys:", err));
  if (f) f(go);
}

export const healthOpen = () => !page.hidden;
// The last check's colour as the page showed it (0 none yet, 1 green, 2 amber, 3 red): the Run card's Check link.
export const lastHealth = () => shown;
// Off while the page is open: the page closes and nothing starts.
export const closeHealth = () => leave(false);

// Open the page and run the check on `list` (the loaded songs, as Simple mode has them). Opening it again
// while it is open re-runs the check and returns the same promise. From the Run card's Check link a session is
// `running` already: nothing to start, so Start Songs is hidden and the link reads Back (V14).
export function openHealth(list, running = false) {
  songs = list || [];
  if (!done) {
    if (!page.isConnected) document.getElementById("simple").append(page);
    hold = 5; pressed = false; result = null; failed = false;
    page.hidden = false;
    $("h-start").hidden = running;
    put($("h-close"), running ? "Back" : "Not now");
    render();
    page.focus();
    done = new Promise((resolve) => (finish = resolve));
  }
  run();
  return done;
}

$("h-start").onclick = () => leave(true);
$("h-close").onclick = () => leave(false);
$("h-again").onclick = () => { if (hold === 5) hold = 1; run(); };
page.addEventListener("keydown", (e) => { if (e.key === "Escape") leave(false); });
// The HOLD test (ADR-034 § 4): a real F15 or /pause shows as the operator trace 1 (on), then 2 (off).
listen("trace", (e) => {
  const p = e.payload || {};
  if (page.hidden || p.kind !== "operator") return;
  if (p.kind_code === 1) pressed = true;
  if (p.kind_code === 2 && pressed) hold = 0;
  render();
});
