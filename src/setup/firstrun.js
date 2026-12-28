// First-run flow: microphone -> presentation app -> voice model ->
// 20-second test. It replaces the welcome overlay and keeps its localStorage key,
// so an operator who dismissed the welcome is not asked again. Existing commands only.
import "./setup.css";
import { testVerdict, canSeek } from "../simple/logic.js";
import { cover } from "../simple/cover.js";
import { gettingLine } from "../health/logic.js";
import { useModel } from "../main.js";
import { SAYS, WRONG_PASSWORD, appChoices, appLine, downloadFailed, freeShowRefusal, inputChoice, noConnect, nothingFound, savedApp, savedPassword, wantsPassword } from "./logic.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const DONE_KEY = "voxxa.firstLaunchDone";
const DEFAULT_MODEL = "Tiny"; // the model the eval measures
const STEPS = [
  ["device", "Let me hear the singers"],
  ["presenter", "Find your slides app"],
  ["model", "Download one file"],
  ["test", "Try it with a song"],
];
const $ = (id) => document.getElementById(id);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const read = (k) => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
const write = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch {} };

const box = Object.assign(document.createElement("div"), { id: "firstrun", className: "fr", hidden: true });
box.innerHTML = `<div class="fr-card" role="dialog" aria-modal="true" aria-labelledby="fr-title">
  <img class="fr-lockup" id="fr-lockup" src="/voxxa-lockup.png" alt="voxxa" width="200" height="200">
  <p id="fr-hello">I'm voxxa. I listen to the singing and teaching, and change the slides for you.</p>
  <div class="fr-step" id="fr-step"></div><h2 id="fr-title" tabindex="-1"></h2>
  <p id="fr-msg"></p><div class="fr-extra" id="fr-extra"></div>
  <div class="fr-actions"><button class="s-link" id="fr-back" hidden>Back</button><button class="s-link" id="fr-skip">Skip setup</button><button class="primary-btn" id="fr-next">Next</button></div>
</div>`;
document.body.appendChild(box);
// While the guide is shown, main.js's shortcuts (S = stage, B = Blank) never fire, wherever focus is.
window.addEventListener("keydown", (e) => { if (!box.hidden) e.stopPropagation(); }, true);

let step = -1;
let turn = 0; // counts the steps shown: a search that ends after Back, Next or Skip draws nothing
let onNext = () => {};
const say = (text) => { $("fr-msg").textContent = text; };
// A pressed button that went with its step had the focus: the step's title gets it, so Tab goes on from there.
const keepFocus = () => { const at = document.activeElement; if (!box.contains(at) || at.disabled || !at.checkVisibility()) $("fr-title").focus(); };
function button(label, onclick, cls = "secondary-btn") {
  const b = Object.assign(document.createElement("button"), { className: cls, textContent: label, onclick });
  return $("fr-extra").appendChild(b);
}
// A list of [value, text], described by the step's sentence. It stands on "Choose…" while `chosen` is null.
function list(id, options, chosen, picked) {
  const sel = $("fr-extra").appendChild(Object.assign(document.createElement("select"), { id }));
  sel.setAttribute("aria-labelledby", "fr-title");
  sel.setAttribute("aria-describedby", "fr-msg");
  sel.add(Object.assign(new Option("Choose…", "", true, chosen === null), { disabled: true, hidden: true }));
  for (const [value, text] of options) sel.add(new Option(text, value, false, value === chosen));
  sel.onchange = picked;
  return sel;
}

// Resume: the first step whose key was never written (null; the Default device is ""), else the test.
const RESUME_KEYS = ["voxxa.audioDevice", "voxxa.presenterForm", "voxxa.lastModel"];
const resumeAt = () => { const i = RESUME_KEYS.findIndex((k) => read(k) === null); return i < 0 ? 3 : i; };
// The page behind the guide is inert, as behind every card (cover.js: Tab stays in the card, and focus returns to the opener);
// the Set-up link opens at step 1.
export function openFirstRun(at = 0) { box.hidden = false; cover(); go(at, true); }
export function maybeFirstRun() { if (read(DONE_KEY) !== 1) openFirstRun(resumeAt()); } // DONE_KEY is stored as "1"
function finish() { write(DONE_KEY, 1); box.hidden = true; cover(); step = -1; turn += 1; }
$("fr-skip").onclick = finish;
$("fr-next").onclick = () => onNext();
$("fr-back").onclick = () => go(step - 1); // steps 2-4; the step runs again as Next into it would

export function go(i, opening = false) {
  step = i;
  turn += 1;
  $("fr-back").hidden = !i;
  $("fr-hello").hidden = !!i; // who speaks, said once
  $("fr-lockup").hidden = i > 0 || read(DONE_KEY) === 1; // the lockup belongs to the first open's first step
  $("fr-step").textContent = `Step ${i + 1} of ${STEPS.length}`;
  $("fr-title").textContent = STEPS[i][1];
  $("fr-next").textContent = "Next";
  $("fr-next").disabled = false;
  $("fr-extra").innerHTML = "";
  fill();
  $("fr-msg").ariaLive = i === 3 ? "off" : "polite"; // the 20-second test counts down in it
  say("");
  onNext = () => go(i + 1);
  ({ device, presenter, model, test })[STEPS[i][0]]();
  if (!opening) keepFocus(); // a card opens with nothing focused (cover.js)
}
const still = (i) => step === i && !box.hidden;
// Always one button stands out: the one that the sentence names, else Next. It only looks different: every button works as before.
const fill = (main = $("fr-next")) => { for (const b of [...$("fr-extra").querySelectorAll(".primary-btn, .secondary-btn"), $("fr-next")]) b.className = b === main ? "primary-btn" : "secondary-btn"; };

// The device chosen here (or in Settings) is applied at every start, not only when Settings opens. Plugged in or not: a start
// without it says so, where voxxa would else listen to Windows' default in its place.
export async function applySavedDevice() {
  const dev = read("voxxa.audioDevice");
  if (dev) await invoke("select_audio_device", { device: dev }).catch((err) => console.error("select_audio_device:", err));
}

// The presentation app chosen here (or in Settings) is reconnected at every start, apart from
// the device restore so a failed device list cannot skip it. Never the keystroke driver's
// universal profile (the backend starts on it) and never a form that needs a secret: passwords
// are never saved (main.js, loadPresenterPanel), so that reconnect would fail every launch; the
// check's Slides app line shows it instead. FreeShow's API password is the one exception:
// saved with its form, so a FreeShow form reconnects. Any other keystroke profile is reconnected, so WorshipTools Presenter's
// guard, song rule and key map survive a restart.
export const savedPresenter = () => read("voxxa.presenterForm");
async function connectSaved() {
  const form = savedPresenter();
  if (canSeek(form)) await invoke("connect_presenter", { args: form }).then(() => (refused = null), (err) => (refused = wantsPassword(String(err)) ? [JSON.stringify(form), String(err)] : null));
}
// One try at a time, whoever asks. The check waits for the one under way (health.js): a connect voids its answer.
export let trying = null;
const once = (go) => (trying ||= go().finally(() => (trying = null)));
export const reconnectPresenter = () => once(connectSaved);
// The form whose password the app refused, and its words. A search would hear the same every 10 seconds: it rests until the
// person saves the app again, or presses "Check again", which tries once more.
let refused = null;
document.addEventListener("voxxa-app-saved", () => (refused = null));
const refusal = () => (refused?.[0] === JSON.stringify(savedPresenter()) ? refused[1] : null);
export const seekable = () => canSeek(savedPresenter()) && !refusal();
// Is it voxxa's password that the saved app did not take? FreeShow without a password of its own refuses too, and took none.
export const passwordRefused = () => refusal() === WRONG_PASSWORD;

// The saved app once more, for the person who opened it after voxxa: only when it is not the connected one, and never while a
// session runs, which has its own way back.
export const seekPresenter = () => once(async () => {
  const [st, now] = await Promise.all([invoke("get_status"), invoke("get_presenter_info")]).catch(() => []);
  if (st && !st.is_running && !(now.connected && now.kind === savedPresenter()?.kind)) await connectSaved();
});

// Today's set at launch: with FreeShow saved, once the reconnect settles
// (connected or not), `load_setlist` with no JSON reads the newest set built today; FreeShow is not
// asked and nothing is sent. The window takes the songs as a Refresh hands them over (main.js).
export async function loadTodaysSet() {
  if ((savedPresenter() || {}).kind !== "free_show") return;
  const songs = await invoke("load_setlist").catch(() => []);
  if (songs && songs.length) document.dispatchEvent(new CustomEvent("voxxa-set-refreshed", { detail: songs }));
}

// Step 2 connects a found app and saves it for the next start. An app found by its process
// (WorshipTools Presenter) has no host: it connects with its key profile.
async function use(svc, password) {
  const args = svc.keystroke_profile ? { kind: svc.kind, keystroke_profile: svc.keystroke_profile } : { kind: svc.kind, host: svc.host, port: svc.port };
  if (password) args.password = password;
  await invoke("connect_presenter", { args });
  write("voxxa.presenterForm", args);
  refused = null;
}

// FreeShow: its own answer decides, first to the password saved for it, if any. The field is
// never filled in, and it is gone once FreeShow has taken what was typed.
async function freeShow(svc, picked = false) {
  const mine = turn;
  const form = document.createElement("form"); // Enter in the field submits it, except while Connect is off
  form.innerHTML = `<label for="fr-password">Password</label><input id="fr-password" type="password" autocomplete="off" aria-describedby="fr-msg">`;
  const field = form.querySelector("input");
  const connect = form.appendChild(button("Connect"));
  let again = null;
  // One try; true when FreeShow took it.
  const attempt = async (password, typed) => {
    let text = `Connected to ${svc.name}.`, ask = false, taken = false;
    connect.disabled = true;
    try { await use(svc, password); taken = true; } catch (err) { [text, ask] = freeShowRefusal(String(err), typed); }
    if (mine !== turn) return false;
    say(text);
    if (!ask || !form.isConnected) {
      $("fr-extra").innerHTML = "";
      if (ask) $("fr-extra").append(form);
      again = button("Search again", () => go(1));
    }
    fill(taken ? undefined : ask ? connect : again);
    connect.disabled = false;
    field.ariaInvalid = text === SAYS.fsWrong ? "true" : null;
    if (ask) { field.focus(); field.select(); } else if (typed) $("fr-next").focus(); else if (picked) keepFocus();
    onNext = async () => { if (!ask || !field.value || (!connect.disabled && await attempt(field.value, true))) go(2); };
    return taken;
  };
  form.onsubmit = (e) => { e.preventDefault(); attempt(field.value, !!field.value); };
  await attempt(savedPassword(savedPresenter(), svc), false);
}

async function device() {
  const mine = turn;
  let devices = [];
  try { devices = await invoke("list_audio_devices"); } catch (err) { console.error("list_audio_devices:", err); }
  if (mine !== turn) return; // skipped or moved on while the list loaded: keep that step's Next
  say(devices.length ? SAYS.micPick : SAYS.micNone);
  // The real inputs first. Default is whatever Windows says, often the laptop's own microphone: last, and only if chosen.
  const chosen = inputChoice(devices, read("voxxa.audioDevice"));
  const sel = devices.length && list("fr-device", [...devices.map((d) => [d, d]), ["", "Default"]], chosen, () => { $("fr-next").disabled = false; });
  const again = button("Search again", () => go(0));
  if (!sel) return fill(again); // Next goes on and saves nothing: an unfinished guide opens here again
  $("fr-next").disabled = chosen === null;
  onNext = async () => {
    write("voxxa.audioDevice", sel.value);
    try { await invoke("select_audio_device", { device: sel.value || null }); } catch {}
    if (mine === turn) go(1); // the guide may be closed, or opened again, by now
  };
}

async function presenter() {
  const i = step, mine = turn;
  say("Looking for ProPresenter, FreeShow, OpenLP, OpenSong and WorshipTools Presenter on this computer and network…");
  let found = [];
  try { found = (await invoke("discover_presenters", { timeoutMs: 2500 })) || []; } catch {}
  if (mine !== turn) return;
  if (!found.length) {
    const was = savedApp(savedPresenter());
    const apps = appChoices([...$("select-keystroke-profile").options].map((o) => [o.value, o.textContent]));
    const first = nothingFound(savedPresenter(), apps);
    const tell = (line) => { say(line); fill(line.includes("“Search again”") ? again : undefined); };
    const sel = list("fr-app", apps, was, () => tell(sel.value === was && first !== SAYS.appPick ? first : appLine(sel.value, sel.selectedOptions[0].textContent)));
    const again = button("Search again", () => go(i));
    tell(first);
    // Nothing chosen, or the saved app again: what is connected and saved stays.
    onNext = async () => {
      if (!sel.value || sel.value === was) return go(i + 1);
      try { await use({ kind: "keystroke", keystroke_profile: sel.value }); if (mine === turn) go(i + 1); } catch (err) { if (mine === turn) say(noConnect(sel.value === "universal" ? "your slides app" : sel.selectedOptions[0].textContent, err, "“Next”")); }
    };
    return;
  }
  // Only WorshipTools Presenter: there is nothing to pick, so it is used at once. Otherwise
  // a Next without a pick would leave the universal keys, without its guard and song rule.
  if (found.length === 1 && found[0].source === "process") {
    let line = SAYS.found(found[0].name), taken = true;
    try { await use(found[0]); } catch (err) { line = noConnect(found[0].name, err, "“Search again”"); taken = false; }
    if (!still(i)) return;
    say(line);
    const again = button("Search again", () => go(i));
    return fill(taken ? undefined : again);
  }
  if (found.length === 1 && found[0].kind === "free_show") return freeShow(found[0]);
  say("Found. Pick yours:");
  for (const svc of found) {
    button(svc.source === "process" ? svc.name : `${svc.name} · ${svc.host}:${svc.port}`, async () => {
      if (svc.kind === "free_show") return freeShow(svc, true);
      try {
        await use(svc);
        say(svc.source === "process" ? SAYS.found(svc.name) : `Connected to ${svc.name}.`);
      } catch (err) { say(noConnect(svc.name, err, "its button again")); }
    }, "discovered-row");
  }
}

async function model() {
  const i = step;
  // A model may be on its way to the graphics card since the launch: its answer decides what to offer.
  for (;;) {
    const ms = ((await invoke("get_status").catch(() => null)) || {}).getting_ready_ms ?? null;
    if (!still(i)) return;
    if (ms === null) break;
    if ($("fr-msg").textContent !== gettingLine(ms)) say(gettingLine(ms));
    await sleep(500);
  }
  let models = [];
  try { models = await invoke("get_model_status"); } catch {}
  if (!still(i)) return;
  if (models.some((m) => m.loaded)) return say("I have the file. Press “Next”.");
  const have = models.find((m) => m.downloaded);
  const m = have || models.find((x) => x.name === DEFAULT_MODEL) || { name: DEFAULT_MODEL, display_name: DEFAULT_MODEL };
  const offer = have ? `${m.display_name} is on this computer.` : SAYS.model;
  say(offer);
  const b = button(have ? "Use it" : "Download", async () => {
    say(offer); // a new try: what stopped the last one is no longer true
    b.disabled = true;
    const bar = $("fr-extra").appendChild(Object.assign(document.createElement("progress"), { max: 100, value: 0 }));
    const off = await listen("download-progress", (e) => { bar.value = e.payload.percent; });
    try {
      await (have ? useModel(m.name) : invoke("download_model", { modelName: m.name }));
      write("voxxa.lastModel", m.name);
      if (still(i)) go(i);
    } catch (err) {
      // A model that is here already and does not load is neither the internet's fault nor the disk's.
      console.error(have ? "load_model:" : "download_model:", err);
      bar.remove();
      b.disabled = false;
      if (still(i)) { say(have ? SAYS.noLoad : downloadFailed(String(err))); b.focus(); }
    }
    off();
  });
  fill(b);
}

async function test() {
  const i = step;
  $("fr-next").textContent = "Finish anyway";
  onNext = finish;
  let st = {}, p = {};
  try { st = await invoke("get_status"); } catch {}
  try { p = await invoke("get_presenter_info"); } catch {}
  const { savedName } = await import("../health/health.js");
  if (!still(i)) return;
  if (!st.total_slides) {
    const ask = "I need today's songs first. Press “Choose song files”.", mine = turn, refused = $("import-error");
    say(ask);
    fill(button("Choose song files", () => $("file-input").click()));
    // A file that can't be read is said on the page behind the guide (main.js), so its sentence is said here too. Nothing counts
    // down in this state, so it is read out.
    $("fr-msg").ariaLive = "polite";
    const watch = new MutationObserver(() => { if (mine !== turn) return watch.disconnect(); say(refused.textContent || ask); });
    watch.observe(refused, { childList: true });
    document.addEventListener("voxxa-setlist", () => { if (still(i)) go(i); }, { once: true });
    return;
  }
  if (!st.model_loaded) {
    say("I don't have my file yet. Press “Back to step 3”.");
    return fill(button("Back to step 3", () => go(i - 1)));
  }
  // Keystrokes are refused while voxxa's own window has the focus.
  say(SAYS.test);
  const app = savedName(savedPresenter() || {}) || "your slides app";
  if (p.kind === "keystroke") $("fr-extra").append(Object.assign(document.createElement("p"), { textContent: `Right after you start, click the top of ${app}'s window. I can only change slides while it's in front.` }));
  fill(button("Start the 20-second test", () => run(i, st.is_running)));
}

async function run(i, wasRunning) {
  box.dataset.testing = ""; // the test says a lost sound itself: no notice beside it (main.js, inTest)
  $("fr-extra").innerHTML = "";
  fill();
  const t = { started: wasRunning, lost: false, maxRms: 0, words: 0, advanced: 0, noted: 0, refused: 0 };
  const offs = await Promise.all([
    listen("mic-level", (e) => { t.maxRms = Math.max(t.maxRms, e.payload.rms || 0); }),
    listen("transcription", (e) => { if (e.payload.text) t.words += 1; }),
    listen("listening-stopped", (e) => { if (e.payload && e.payload.disconnected) t.lost = true; }),
    listen("slide-advanced", (e) => { t[e.payload.moved ? "advanced" : "noted"] += 1; }), // only a slide change that went out to the app counts
    listen("presenter-error", () => { t.refused += 1; }),
  ]);
  // The start has settled when main.js's Listen button turns "active" (started) or
  // main.js shows the refusal as an error toast. Opening a USB or Bluetooth input can take
  // seconds, so "started" is decided only then, and whatever the test started it stops, even
  // a start that ends after the verdict window or after the guide was closed.
  const active = () => $("listen-btn").classList.contains("active");
  let up = false, refusedStart = false;
  const watch = new MutationObserver((ms) => { if (ms.some((m) => [...m.addedNodes].some((n) => n.classList && n.classList.contains("toast-error")))) refusedStart = true; });
  const settle = async (ms) => { for (let w = 0; w < ms && !up && !refusedStart; w += 200) { await sleep(200); up = active(); } };
  if (!wasRunning) {
    // Through the check, as every way in: the page opens above the guide; Back is no start.
    const { openHealth } = await import("../health/health.js");
    if (!(await openHealth(null))) {
      delete box.dataset.testing;
      offs.forEach((off) => off());
      if (still(i)) { await test(); keepFocus(); say("I didn't start. Press the button to check again."); }
      return;
    }
    if (still(i)) keepFocus(); // the check page had it
    watch.observe(document.body, { childList: true, subtree: true });
    document.dispatchEvent(new CustomEvent("voxxa-start"));
    say("Starting…");
    await settle(15000);
    t.started = up;
  }
  for (let left = 20; t.started && left > 0 && still(i) && !t.lost; left--) {
    say(`Listening… ${left} s`);
    await sleep(1000);
  }
  if (!wasRunning) {
    await settle(15000); // a start still in flight: wait for it, so it is stopped too
    watch.disconnect();
    if (active()) document.dispatchEvent(new CustomEvent("voxxa-off")); // main.js's endSession, never the pill
    for (let w = 0; w < 5000 && active(); w += 200) await sleep(200); // stopped before "Try again" shows
  }
  offs.forEach((off) => off());
  delete box.dataset.testing;
  if (!still(i)) return;
  const [pass, text] = testVerdict(t);
  say(text);
  box.dataset.verdict = pass ? "pass" : "fail";
  $("fr-next").textContent = pass ? "Finish" : "Finish anyway";
  // Beside "Finish" too: only the person sees the big screen.
  const again = button("Try again", async () => { let on = false; try { on = (await invoke("get_status")).is_running; } catch {} run(i, on); });
  fill(pass ? undefined : again);
}
