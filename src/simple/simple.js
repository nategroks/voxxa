// Simple mode: the default view, in front of the existing panels (#app,
// "Advanced"). It reads existing commands and events only and starts or ends a session
// through main.js's `voxxa-start` and `voxxa-off` (never the pill, which is STOP
// while voxxa follows), and hands main.js each poll's status (`voxxa-status`).
import "./simple.css";
import { KEY_SAYS, appName, inManual, stateOf, songPosition, SOUND_RMS, SOUND_WINDOW_MS, markMoving, refusedNotice, blankNotice } from "./logic.js";
import { openFirstRun, maybeFirstRun, applySavedDevice, reconnectPresenter, passwordRefused, seekable, seekPresenter, loadTodaysSet, savedPresenter } from "../setup/firstrun.js";
import { openHelp } from "./help.js";
import { openHealth, healthOpen, closeHealth, savedName } from "../health/health.js";
import * as run from "../run/run.js";
import { startComing, acts, openSongs, closeSongs, toast } from "../main.js"; // a start on its way, whichever page made it; the backend's yeses so far; the one songs loader
import { SONGS } from "../songs.js";
import { rearmed } from "../flags/flags.js"; // the top-right flags on every page; a re-arm clears them

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);
const advanced = $("app");

const root = document.createElement("main");
root.id = "simple";
// The page: the header (the circle mark; the wordmark from 640 px; two 44 px circle
// tools with their labels beside them), the mode switch, the status card, the hero while Off or the Run card with Songs on,
// and the Run card's sticky bottom group. Still three controls and one light: Make a help file and
// Advanced mode are the header tools. The switch is the flags' anchor; the tools and the control rows
// are floors they never cover.
const RING = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="4"/><path d="M9.2 9.2 5.6 5.6M14.8 9.2l3.6-3.6M9.2 14.8l-3.6 3.6M14.8 14.8l3.6 3.6"/></svg>';
const DIALS = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 7h10M18 7h2M4 12h2M10 12h10M4 17h8M16 17h4"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="12" r="2"/><circle cx="14" cy="17" r="2"/></svg>';
// The hero: a hand-drawn ring around a paper-cut disc, drawn inline so the page's
// reduced-motion rule reaches its layers. Each paper layer is placed on the page at load, then bobs on its string (day.css).
const F = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif";
const HERO = `<svg class="s-mark" viewBox="0 0 400 400" aria-hidden="true" focusable="false"><defs><clipPath id="s-disc"><circle cx="200" cy="200" r="150"/></clipPath><filter id="s-cut" x="-10%" y="-10%" width="120%" height="130%"><feDropShadow dx="0" dy="3" stdDeviation="1.5" flood-color="#1b2426" flood-opacity=".28"/></filter></defs>
  <g class="s-ring s-ring-1" fill="none" stroke="#127a72" stroke-width="2.2" stroke-linecap="round"><circle cx="200" cy="200" r="166" stroke-dasharray="430 70 310 40 120 90"/><circle cx="203" cy="197" r="171" stroke-dasharray="90 300 260 120" opacity=".6"/></g>
  <g class="s-ring s-ring-2" fill="none" stroke="#127a72" stroke-width="1.6" stroke-linecap="round"><circle cx="197" cy="203" r="176" stroke-dasharray="520 160 200 80" opacity=".7"/><circle cx="200" cy="200" r="160" stroke-dasharray="60 240 380 110" opacity=".5"/></g>
  <g class="s-in s-in-1"><g class="s-paper"><circle cx="200" cy="200" r="150" fill="#8fd5cc" filter="url(#s-cut)"/></g></g>
  <g class="s-in s-in-2" clip-path="url(#s-disc)"><g class="s-paper s-p2"><path d="M40 300c40-70 75-95 110-70s55 20 80-25 55-55 95-20l40 40v140H40z" fill="#4fb3a7" filter="url(#s-cut)"/></g></g>
  <g class="s-in s-in-3" clip-path="url(#s-disc)"><g class="s-paper s-p3"><path d="M30 350c50-45 90-60 130-40s70 10 100-20 60-30 110 0v90H30z" fill="#2d8a80" filter="url(#s-cut)"/><path d="M60 305c30-16 60-16 90 0s60 16 90 0 60-16 90 0M80 330c30-16 60-16 90 0s60 16 90 0" fill="none" stroke="#8fd5cc" stroke-width="2.5" stroke-linecap="round" opacity=".8"/></g></g>
  <g class="s-in s-in-4"><g class="s-paper s-p4"><text x="200" y="232" text-anchor="middle" font-family="${F}" font-size="96" font-weight="800" letter-spacing="-5" fill="#1b2426">voxxa</text></g></g></svg>`;
// The working mark: one 20 px paper disc with a wave stroke, hidden until simple.js's sound rule
// says voxxa is hearing something and no song is caught; day.css bobs it. Decorative: the state word beside it carries the meaning.
const WORKING = '<svg class="s-mark-working" id="s-working" viewBox="0 0 20 20" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true" focusable="false" hidden><circle cx="10" cy="10" r="8.5"/><path d="M5.5 11.4c1.5-1.4 3-1.4 4.5 0s3 1.4 4.5 0" fill="none"/></svg>';
const GRAIN = '<svg class="s-grain" aria-hidden="true" focusable="false"><filter id="s-paper"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .1 0 0 0 0 .14 0 0 0 0 .15 0 0 0 .045 0"/></filter><rect width="100%" height="100%" filter="url(#s-paper)"/></svg>';
root.innerHTML = `${GRAIN}
  <header class="s-head">
    <h1 class="logo"><img src="/voxxa-logo.png" alt="voxxa" height="28" /><span class="s-wordmark">voxxa</span></h1>
    <div class="s-tools">
      <button class="s-tool s-help" id="s-help" data-flag-floor aria-label="Make a help file"><span class="s-circle">${RING}</span><span class="s-label">Make a help file</span></button>
      <button class="s-tool" id="s-advanced" data-flag-floor aria-label="Advanced mode"><span class="s-circle">${DIALS}</span><span class="s-label">Advanced mode</span></button>
    </div>
  </header>
  <div class="s-switch" role="radiogroup" aria-label="Mode" data-flag-anchor>
    <button role="radio" data-mode="off">Off</button>
    <button role="radio" data-mode="songs">Songs</button>
    <button role="radio" data-mode="scripture" disabled title="Scripture is not built yet" aria-describedby="s-soon">Songs + Scripture</button>
    <span id="s-soon" class="s-vh">Scripture is not built yet</span>
  </div>
  <div class="s-status"><div id="s-live" role="status" aria-live="polite" aria-atomic="true"><div class="s-title"><span class="s-well"><span class="s-light" id="s-light"></span></span><span class="s-words"><span id="s-word"></span>${WORKING}</span></div><p id="s-sentence"></p></div><p class="run-reason" id="run-reason" hidden></p><div class="s-bar s-bar-audio" hidden><div class="s-fill" id="s-fill-audio"></div></div><button class="s-link s-corner" id="s-runbook" hidden>What to do</button></div>
  <div class="s-now"><div id="s-song"></div><div id="s-slide"></div><div class="s-bar s-bar-slide"><div class="s-fill" id="s-fill-slide"></div></div><button class="s-link" id="s-songs"></button></div>
  ${HERO}`;
root.classList.add("s-enter"); // the hero settles once per launch: the class goes when the last layer lands
document.body.insertBefore(root, advanced);
const settled = () => root.classList.remove("s-enter"); for (const ev of ["animationend", "animationcancel"]) root.querySelector(".s-in-4").addEventListener(ev, settled, { once: true }); setTimeout(settled, 1200); // cancel: a hero hidden mid-settle (Songs on); the timeout: an animation that never ran
run.mount(root.querySelector(".s-now"), { bottom: root, corner: root.querySelector(".s-status") }); // the Now/Next card after the status card, the sticky group as the page's last child, the Check link in the card's corner
advanced.querySelector(".header").insertAdjacentHTML("beforeend",
  '<span class="s-back"><button class="s-link" id="s-guide">Set-up</button><button class="s-link" id="s-simple">Simple mode</button></span>');

const show = (adv) => { advanced.hidden = !adv; root.hidden = adv; };
$("s-advanced").onclick = () => show(true);
$("s-simple").onclick = () => { closeSongs(); show(false); };
$("s-songs").onclick = () => { show(true); openSongs(() => { show(false); $("s-songs").focus(); }); }; // the loader is Advanced's; a set in, or Not now, comes back here
$("s-guide").onclick = () => openFirstRun(); // at step 1 (never the click event as the step)
$("s-help").onclick = $("settings-help").onclick = openHelp; // Settings has it too: Advanced mode has no header button of its own for it
// The runbook for a red (or model-missing) row, opened on GitHub by the backend.
$("s-runbook").onclick = () => invoke("open_runbook", { name: $("s-runbook").dataset.runbook }).catch((err) => console.error("open_runbook:", err));
// Space or Enter on Simple mode's own buttons presses the button, not main.js's shortcut. ArrowLeft and ArrowRight inside the
// switch move focus between the two live radios without choosing: a radio group's keys, a click is still the choice.
root.addEventListener("keydown", (e) => {
  if (e.target.tagName === "BUTTON" && (e.key === " " || e.key === "Enter")) e.stopPropagation();
  if (!e.target.matches("[data-mode]") || (e.key !== "ArrowRight" && e.key !== "ArrowLeft")) return;
  const live = [...root.querySelectorAll("[data-mode]:not(:disabled)")], i = live.indexOf(e.target);
  live[(i + (e.key === "ArrowRight" ? 1 : live.length - 1)) % live.length].focus(); e.preventDefault();
});

// Everything the light needs, from existing commands and events.
const s = { running: false, following: 0, setlist: false, model: false, state: null, isBlank: false, presenter: null, presenterError: null, micLost: false, song: null, heardVoice: true };
let songs = [];
// One toggle at a time: `pending` is the running state asked for until get_status shows
// it (or 3 polls pass); a click meanwhile is kept in `want` and sent once it settled.
let pending = null, want = null, polls = 0;
// The working mark's sound rule: the last mic-level at or above SOUND_RMS, and when this
// wait for a song began (a new session, or a song ending), so markMoving can bound it to 2 s of sound and 30 s of waiting.
let lastSoundAt = null, listeningSince = 0, wasListening = false, restTimer = 0;

// Write text only when it changes: the status is aria-live and render() runs every second,
// so rewriting the same sentence could make a screen reader announce it again.
const put = (el, t) => { if (el.textContent !== t) el.textContent = t; };

function render() {
  const [state, light, word, sentence, runbook] = stateOf({ ...s, ...run.known(s.song) }); // one table (logic.js, STATES)
  if (state === "you") s.presenterError = false; // a refusal from before STOP, or of the pedal since, is not news when voxxa follows again
  $("s-runbook").hidden = !runbook;
  $("s-runbook").dataset.runbook = runbook || "";
  $("s-light").className = `s-light ${light}`;
  root.dataset.light = light;
  root.classList.toggle("running", s.running); // the lockup makes room for the Run card
  put($("s-word"), word); // the big word beside the light, of the same row as the line under it
  put($("s-sentence"), sentence);
  const listening = state === "wait";
  if (listening && !wasListening) listeningSince = Date.now(); wasListening = listening; // a new wait: the 30 s clock starts again
  $("s-working").toggleAttribute("hidden", !(listening && markMoving(Date.now(), lastSoundAt, listeningSince))); // an SVG has no `hidden` property: the attribute itself
  const on = want ?? pending ?? (s.running || startComing() || healthOpen()); // the user's choice shows until the backend settles
  for (const b of root.querySelectorAll("[data-mode]")) b.setAttribute("aria-checked", String(b.dataset.mode === (on ? "songs" : "off")));
  const p = s.song;
  put($("s-song"), !p ? "No song on screen yet" : p.songs ? `Song ${p.song} of ${p.songs} · ${p.title}` : p.title);
  put($("s-slide"), p && p.slides ? `Slide ${p.slide} of ${p.slides}` : "");
  put($("s-songs"), s.setlist ? SONGS.change : SONGS.choose);
  $("s-fill-slide").style.width = p && p.slides ? `${(100 * p.slide) / p.slides}%` : "0"; // the thin line: slide of slides
  root.querySelector(".s-bar-audio").hidden = !s.running; // the audio line shows while Songs is on
  if (!s.running) $("s-fill-audio").style.transform = "scaleX(0)"; // and rests at zero while Off
  root.querySelector(".s-now").hidden = s.running;
  run.render(state);
}

// The saved app, again and again while the window says that it is not there: a person who opens it after voxxa has nothing to press.
// One try at a time; the launch makes the first (`looked`: it has ended). Behind the guide, Settings and the check page it
// rests: a person is choosing an app there, or the check looks itself; and once the app refused the password. A session has its own way back.
let seeking = true, looked = false;
async function seek() {
  if (seeking || s.running || stateOf(s)[0] !== "app-gone" || !seekable() || pending || startComing() || healthOpen() || !$("firstrun").hidden || !(advanced.hidden || $("section-settings").hidden)) return;
  seeking = true;
  await seekPresenter();
  seeking = false;
  refresh();
}

let polling = false;
async function refresh() {
  if (polling) return;
  polling = true;
  try {
    const at = acts, [st, presenter] = await Promise.all([invoke("get_status"), invoke("get_presenter_info")]);
    if (at !== acts) { polling = false; return await refresh(); } // asked before a start, STOP or Off landed: old news
    document.dispatchEvent(new CustomEvent("voxxa-status", { detail: st })); // main.js's pill and badge read the backend
    if (st.is_running && !s.running) { s.micLost = s.presenterError = false; lastSoundAt = null; } // a new session (the flags clear on session-started); the mark starts still
    if (st.is_running && s.running && s.following === 2 && st.following !== 2) { s.presenterError = false; rearmed(); } // a re-arm in place: what the app asked for before it is done, or voxxa's next move says it again
    const form = savedPresenter() || {}; // connected means: to the app last chosen
    Object.assign(s, { running: st.is_running, following: st.following || 0, holdReason: st.hold_reason || 0, setlist: st.total_slides > 0, model: st.model_loaded, getting: st.getting_ready_ms, state: st.machine_state, isBlank: !!st.is_blank, presenter, chosen: form.kind || null, looked: looked && (seekable() || passwordRefused()), password: passwordRefused(), app: savedName(form), heardVoice: st.heard_voice !== false });
    s.song = songPosition(songs, st.current_slide, st.song_title);
    run.sync(st, presenter, songs, s.app || appName(null));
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

// Off ends the session and Songs starts it, through main.js (Off never only STOPs, and never re-arms).
function start(on) {
  pending = on;
  polls = 0;
  if (on) s.micLost = s.presenterError = false;
  document.dispatchEvent(new CustomEvent(on ? "voxxa-start" : "voxxa-off"));
  render();
  setTimeout(refresh, 400);
}
// Songs opens the health check first: its big button is the one way on; Not now goes back to Off.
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
  if (mode === "off" && (pending || startComing())) { want = null; return toggle(false); } // Off ends a start that still loads (main.js's stopSession)
  if (pending !== null) { want = mode === "songs"; return render(); } // no second toggle in flight
  if (mode === "off" && s.running && run.sangRecently()) return run.confirmOff().then((yes) => yes && toggle(false)); // singing heard in the last 5 minutes: ask first
  if ((mode === "songs") !== (s.running || startComing())) toggle(mode === "songs");
});

listen("mic-level", (e) => {
  if (!s.running) return; $("s-fill-audio").style.transform = `scaleX(${Math.min((e.payload.rms || 0) / 0.3, 1)})`; // the audio line: the Advanced meter's scale (0-0.3 rms is speech), a level, never a word; a transform, never width
  if ((e.payload.rms || 0) < SOUND_RMS) return;
  lastSoundAt = Date.now();
  if (!wasListening) return; // a song, a hold, the 30 s cap: the mark has nothing to do, so a 30 Hz feed costs no render
  if ($("s-working").hasAttribute("hidden") && markMoving(lastSoundAt, lastSoundAt, listeningSince)) render(); // the mark wakes within the event
  clearTimeout(restTimer); restTimer = setTimeout(render, SOUND_WINDOW_MS + 50); // and rests at the window's end, not at the next poll
});
listen("machine-state", (e) => { s.state = e.payload.state; s.isBlank = e.payload.is_blank; render(); });
listen("listening-stopped", (e) => { if (e.payload && e.payload.disconnected) s.micLost = true; refresh(); });
// The reason names titles only. "Click your slides app first" counts too: voxxa's own slides are refused with the same words (dispatch.rs,
// FOCUS_MSG), and the wrong one stays up until somebody clicks there.
listen("presenter-error", (e) => { if (KEY_SAYS.test(e.payload)) return; s.presenterError = e.payload ? String(e.payload) : true; render(); });
// A change the slides app refused, from any button, key or pedal (main.js, slideRefused): the light says it, in our words. While a person
// is in charge it goes on saying that, and the card has the line. While voxxa is off there is no card: a notice. The same
// with Advanced mode up: then this comes only while the check or the set-up guide covers it, and this page is not the one behind them.
document.addEventListener("voxxa-refused", (e) => {
  const now = { ...s, ...run.known(s.song), presenterError: e.detail }, [state] = stateOf(now);
  if (state === "you" && advanced.hidden) return run.tell(inManual(stateOf({ ...now, following: 0 })[3]));
  s.presenterError = e.detail;
  render();
  if (!advanced.hidden || !state.startsWith("app-")) toast(...refusedNotice(now), 6000);
});
document.addEventListener("voxxa-blank-refused", (e) => toast(...blankNotice({ ...s, presenterError: e.detail }), 6000));
listen("slide-advanced", () => { s.presenterError = false; refresh(); });
document.addEventListener("voxxa-setlist", (e) => { songs = e.detail || []; refresh(); });

render();
refresh();
setInterval(refresh, 1000);
applySavedDevice();
reconnectPresenter().then(() => { looked = true; seeking = false; refresh(); return loadTodaysSet(); });
setInterval(seek, 10000);
maybeFirstRun();
