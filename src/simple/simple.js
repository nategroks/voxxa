// Simple mode (ADR-017): the default view, in front of the existing panels (#app,
// "Advanced"). It reads existing commands and events only and starts or stops
// listening through the existing Listen button, so main.js stays in step.
import "./simple.css";
import { statusLight, songPosition, appName } from "./logic.js";
import { openFirstRun, maybeFirstRun, applySavedDevice, reconnectPresenter, loadTodaysSet, savedPresenter } from "./firstrun.js";
import { openHelp } from "./help.js";
import { openHealth, healthOpen, closeHealth } from "../health/health.js";
import * as run from "../run/run.js";
import { sessionStarted } from "../flags/flags.js"; // loads the top-right flags (T-33) on every page

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const advanced = $("app");

const root = document.createElement("main");
root.id = "simple";
// The page (2026-12-16 refresh): the header row, the hero, the Run card, the Now card, the pill switch, the readiness strip.
// Still three controls and one light (ADR-017): Call for help and Advanced are the header circles. The flags' anchor (T-33)
// is the rule under the header, so they start high on the page; the switch is a floor they never cover.
const MIC = '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z"/><path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z"/></svg>';
const RING = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="4"/><path d="M9.2 9.2 5.6 5.6M14.8 9.2l3.6-3.6M9.2 14.8l-3.6 3.6M14.8 14.8l3.6 3.6"/></svg>';
const DIALS = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 7h10M18 7h2M4 12h2M10 12h10M4 17h8M16 17h4"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="12" r="2"/><circle cx="14" cy="17" r="2"/></svg>';
// The hero (2026-12-16, founder's second mock-up): a hand-drawn ring around a paper-cut disc, drawn inline so the page's
// reduced-motion rule reaches its layers. Each paper layer is placed on the page at load, then bobs on its string (day.css).
const F = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif";
const HERO = `<svg class="s-mark" viewBox="0 0 400 400" aria-hidden="true" focusable="false"><defs><clipPath id="s-disc"><circle cx="200" cy="200" r="150"/></clipPath><filter id="s-cut" x="-10%" y="-10%" width="120%" height="130%"><feDropShadow dx="0" dy="3" stdDeviation="1.5" flood-color="#1b2426" flood-opacity=".28"/></filter></defs>
  <g class="s-ring s-ring-1" fill="none" stroke="#127a72" stroke-width="2.2" stroke-linecap="round"><circle cx="200" cy="200" r="166" stroke-dasharray="430 70 310 40 120 90"/><circle cx="203" cy="197" r="171" stroke-dasharray="90 300 260 120" opacity=".6"/></g>
  <g class="s-ring s-ring-2" fill="none" stroke="#127a72" stroke-width="1.6" stroke-linecap="round"><circle cx="197" cy="203" r="176" stroke-dasharray="520 160 200 80" opacity=".7"/><circle cx="200" cy="200" r="160" stroke-dasharray="60 240 380 110" opacity=".5"/></g>
  <g class="s-in s-in-1"><g class="s-paper"><circle cx="200" cy="200" r="150" fill="#8fd5cc" filter="url(#s-cut)"/></g></g>
  <g class="s-in s-in-2" clip-path="url(#s-disc)"><g class="s-paper s-p2"><path d="M40 300c40-70 75-95 110-70s55 20 80-25 55-55 95-20l40 40v140H40z" fill="#4fb3a7" filter="url(#s-cut)"/></g></g>
  <g class="s-in s-in-3" clip-path="url(#s-disc)"><g class="s-paper s-p3"><path d="M30 350c50-45 90-60 130-40s70 10 100-20 60-30 110 0v90H30z" fill="#2d8a80" filter="url(#s-cut)"/><path d="M60 305c30-16 60-16 90 0s60 16 90 0 60-16 90 0M80 330c30-16 60-16 90 0s60 16 90 0" fill="none" stroke="#8fd5cc" stroke-width="2.5" stroke-linecap="round" opacity=".8"/></g></g>
  <g class="s-in s-in-4"><g class="s-paper s-p4"><text x="200" y="232" text-anchor="middle" font-family="${F}" font-size="96" font-weight="800" letter-spacing="-5" fill="#1b2426">voxxa</text></g></g></svg>`;
const GRAIN = '<svg class="s-grain" aria-hidden="true" focusable="false"><filter id="s-paper"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .1 0 0 0 0 .14 0 0 0 0 .15 0 0 0 .045 0"/></filter><rect width="100%" height="100%" filter="url(#s-paper)"/></svg>';
root.innerHTML = `${GRAIN}
  <header class="s-head">
    <h1 class="logo"><img src="/voxxa-logo.png" alt="" height="28" /> voxxa</h1>
    <div class="s-tools">
      <button class="s-tool s-help" id="s-help" data-flag-floor><span class="s-circle">${RING}</span>Call for help</button>
      <button class="s-tool" id="s-advanced" data-flag-floor><span class="s-circle">${DIALS}</span>Advanced</button>
    </div>
  </header>
  <hr class="s-rule" data-flag-anchor />
  ${HERO}
  <div class="s-status" role="status" aria-live="polite"><span class="s-mic">${MIC}</span><div class="s-status-text"><div class="s-title">Run</div><span id="s-sentence"></span><div class="s-bar s-bar-audio"><div class="s-fill" id="s-fill-audio"></div></div></div><span class="s-light" id="s-light"></span></div>
  <button class="s-link s-what" id="s-runbook" data-flag-floor hidden>What to do</button>
  <div class="s-now"><div id="s-song"></div><div id="s-slide"></div><div class="s-bar s-bar-slide"><div class="s-fill" id="s-fill-slide"></div></div></div>
  <div class="s-switch" role="radiogroup" aria-label="Mode" data-flag-floor>
    <button role="radio" data-mode="off">Off</button>
    <button role="radio" data-mode="songs">Songs</button>
    <button role="radio" data-mode="scripture" disabled title="Scripture comes in a later update">Songs + Scripture</button>
  </div>
  <dl class="s-strip"><div><dt>Mic</dt><dd id="s-k-mic"></dd></div><div><dt>Voice model</dt><dd id="s-k-model"></dd></div><div><dt>Slides app</dt><dd id="s-k-app"></dd></div><div><dt>Songs loaded</dt><dd id="s-k-songs"></dd></div></dl>`;
document.body.insertBefore(root, advanced);
run.mount(root.querySelector(".s-now")); // the Run card takes the "Now showing" lines' place while Songs is on (V14)
advanced.querySelector(".header").insertAdjacentHTML("beforeend",
  '<span class="s-back"><button class="s-link" id="s-guide">Set-up guide</button><button class="s-link" id="s-simple">Simple mode</button></span>');

const show = (adv) => { advanced.hidden = !adv; root.hidden = adv; };
$("s-advanced").onclick = () => show(true);
$("s-simple").onclick = () => show(false);
$("s-guide").onclick = () => openFirstRun(); // at step 1 (never the click event as the step)
$("s-help").onclick = openHelp;
// The runbook for a red (or model-missing) row, opened on GitHub by the backend (ADR-018 § 7).
$("s-runbook").onclick = () => invoke("open_runbook", { name: $("s-runbook").dataset.runbook }).catch((err) => console.error("open_runbook:", err));
// Space or Enter on Simple mode's own buttons presses the button, not main.js's shortcut.
root.addEventListener("keydown", (e) => { if (e.target.tagName === "BUTTON" && (e.key === " " || e.key === "Enter")) e.stopPropagation(); });

// Everything the light needs (ADR-017 § 2), from existing commands and events.
const s = { running: false, setlist: false, model: false, state: null, isBlank: false, presenter: null, presenterError: null, micLost: false, song: null, heardVoice: true };
let songs = [];
// One toggle at a time: `pending` is the running state asked for until get_status shows
// it (or 3 polls pass); a click meanwhile is kept in `want` and sent once it settled.
let pending = null, want = null, polls = 0;

// Write text only when it changes: the status is aria-live and render() runs every second,
// so rewriting the same sentence could make a screen reader announce it again.
const put = (el, t) => { if (el.textContent !== t) el.textContent = t; };

function render() {
  const [light, sentence, runbook] = run.light(statusLight(s), s.song); // rows 1-8 stand; the card replaces rows 9 and 10
  $("s-runbook").hidden = !runbook;
  $("s-runbook").dataset.runbook = runbook || "";
  $("s-light").className = `s-light ${light}`;
  root.dataset.light = light;
  root.classList.toggle("running", s.running); // the lockup makes room for the Run card
  put($("s-sentence"), sentence);
  const on = want ?? pending ?? (s.running || healthOpen()); // the user's choice shows until the backend settles
  for (const b of root.querySelectorAll("[data-mode]")) b.setAttribute("aria-checked", String(b.dataset.mode === (on ? "songs" : "off")));
  const p = s.song;
  put($("s-song"), !p ? "No song on screen yet" : p.songs ? `Song ${p.song} of ${p.songs} · ${p.title}` : p.title);
  put($("s-slide"), p && p.slides ? `Slide ${p.slide} of ${p.slides}` : "");
  $("s-fill-slide").style.width = p && p.slides ? `${(100 * p.slide) / p.slides}%` : "0"; // the thin line: slide of slides
  if (!s.running) $("s-fill-audio").style.width = "0"; // the audio line rests while Off
  // The readiness strip: words and counts only (the app's name is the one Settings shows).
  put($("s-k-mic"), s.micLost ? "Lost" : s.running ? "On" : "Off");
  put($("s-k-model"), s.model ? "Ready" : "Missing");
  put($("s-k-app"), s.presenter && s.presenter.connected ? appName(s.presenter) : "Not connected");
  put($("s-k-songs"), String(songs.length));
  root.querySelector(".s-now").hidden = s.running;
  run.render();
}

let polling = false;
async function refresh() {
  if (polling) return;
  polling = true;
  try {
    const [st, presenter] = await Promise.all([invoke("get_status"), invoke("get_presenter_info")]);
    if (st.is_running && !s.running) { s.micLost = s.presenterError = false; sessionStarted(); } // a new session (and T-33's clear)
    const form = savedPresenter() || {}; // connected means: to the app last chosen
    Object.assign(s, { running: st.is_running, setlist: st.total_slides > 0, model: st.model_loaded, state: st.machine_state, isBlank: !!st.is_blank, presenter, chosen: form.kind || null, profile: form.keystroke_profile || null, heardVoice: st.heard_voice !== false });
    s.song = songPosition(songs, st.current_slide, st.song_title);
    run.sync(st, presenter, songs);
    // Settled when the backend and main.js's Listen button (its "active" class) both show it.
    if (pending !== null && st.is_running === pending && $("listen-btn").classList.contains("active") === pending) {
      const next = want;
      pending = want = null;
      if (next !== null && next !== st.is_running) toggle(next); // the click made while it settled
    } else if (pending !== null && ++polls >= 3) pending = want = null; // refused or slow: show the real state
  } catch (err) {
    console.error("simple mode status:", err);
  } finally {
    polling = false;
  }
  render();
}

// Off stops and Songs starts listening through the existing Listen button.
function start(on) {
  pending = on;
  polls = 0;
  if (on) s.micLost = s.presenterError = false;
  $("listen-btn").click();
  render();
  setTimeout(refresh, 400);
}
// Songs opens the health check first (ADR-034 § 4): its Start Songs is the one way on; Not now goes back to Off.
function toggle(on) {
  if (!on) return start(false);
  openHealth(songs).then((go) => (go ? start(true) : render()));
  render(); // Songs shows while the page is open
}
root.querySelector(".s-switch").addEventListener("click", (e) => {
  const mode = e.target.dataset && e.target.dataset.mode;
  if (!mode || e.target.disabled) return;
  if (healthOpen() && (mode !== "off" || !s.running)) return mode === "off" ? closeHealth() : openHealth(songs); // the check page: Off closes it, Songs re-runs the check
  if (healthOpen()) closeHealth(); // the page the Run card's Check link opened mid-session: Off closes it and goes on
  if (pending !== null) { want = mode === "songs"; return render(); } // no second toggle in flight
  if (mode === "off" && s.running && run.sangRecently()) return run.confirmOff(() => toggle(false)); // singing heard in the last 5 minutes: ask first (V14)
  if ((mode === "songs") !== s.running) toggle(mode === "songs");
});

listen("mic-level", (e) => { if (s.running) $("s-fill-audio").style.width = `${Math.min((e.payload.rms || 0) / 0.3, 1) * 100}%`; }); // the audio line: the Advanced meter's scale (0-0.3 rms is speech), a level, never a word
listen("machine-state", (e) => { s.state = e.payload.state; s.isBlank = e.payload.is_blank; render(); });
listen("listening-stopped", (e) => { if (e.payload && e.payload.disconnected) s.micLost = true; refresh(); });
listen("presenter-error", (e) => { s.presenterError = e.payload ? String(e.payload) : true; render(); }); // the reason names titles only
listen("slide-advanced", () => { s.presenterError = false; refresh(); });
document.addEventListener("voxxa-setlist", (e) => { songs = e.detail || []; refresh(); });

render();
refresh();
setInterval(refresh, 1000);
applySavedDevice();
reconnectPresenter().then(loadTodaysSet);
maybeFirstRun();
