// The Sunday health check page. Simple mode's Songs, the pill and the
// tray while Off, and the guide's test open it before listening starts; its big button is the way on. It reads one
// command (check_ready) and the operator trace event for the STOP key test, and starts nothing itself.
// Tokens v2; nothing animates; no slide text, no heard words, no shadow line.
import "./health.css";
import { healthState, checking, songTitles, techColour, techLine, TECH, STOP_ROW, OPEN_SETTINGS, LEAVE, TOP, CHECK_FAILED, CLOSED, GUIDE_OPEN, blocking, missed, notes, passLine, earsRow, earsTech, gettingLine, teach, TO_CARD } from "./logic.js";

import { appName } from "../simple/logic.js";
import { cover as shade, hold } from "../simple/cover.js";
import { go as guideStep, openCardStep, closeCardStep, passwordRefused, seekable, seekPresenter, trying } from "../setup/firstrun.js";
import { otherDay } from "../songs.js";
import { openSongs, songsDay } from "../main.js"; // the one songs loader, and the day the loaded songs are for
import { closeCard, openCard } from "../rehearsal/rehearsal.js";
import { SECOND } from "../rehearsal/logic.js";

const { invoke } = window.__TAURI__.core;
const { listen, emit } = window.__TAURI__.event;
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
  <details class="h-tech" id="h-tech"><summary>For the tech lead</summary><ul id="h-hidden"></ul></details>
  <div class="h-actions" data-flag-floor>
    <p class="h-pass" id="h-why">Wait until the band is done practicing, or the slides will move. Then press “Let voxxa change slides”. To take over, press “STOP” any time.</p>
    <button class="h-start" aria-describedby="h-why" id="h-start">Let voxxa change slides</button>
    <button class="h-again" id="h-again">Check again</button>
  </div>
  <button class="s-link h-close" id="h-close" data-flag-floor>Not now</button>`;
// The page's own elements; it joins #simple when it first opens (this module loads before Simple mode's root exists).
const $ = (id) => page.querySelector(`#${id}`);

// What the page knows: the last check's answer, whether the check itself failed, the STOP key test's code
// (5 not yet, 1 asked again, 0 seen: a STOP from a key, F20; 2 none on this PC), the loaded songs Simple mode hands
// over, and the promise of the open page with its resolver.
let result = null, failed = false, key = 5, songs = [], done = null, finish = null;
// The slides app as the page knows it: its name (null: unknown), whether it only gets key presses, and whether those keys
// stand in for an app the person set up with a connection (`fell`: the row's code for why it is not connected, else 0;
// nothing starts then; `refused`: that app did not take voxxa's password).
const NO_APP = { app: null, keys: false, fell: 0, refused: false };
let slides = NO_APP;
// The Companion start's ticket the page answers (null: none), and whether a check is running now; when the
// result shown arrived; and the checks begun, since only the newest one's answer is shown.
let ticket = null, busy = false, checkedAt = 0, runs = 0;
// The lines to read as the page shows them; and those that stood at a press on "Let voxxa change slides" whose own check runs now,
// else null: voxxa then starts by itself when that check finds no other. Whatever sets it to null cancels that start.
let read = [], pressed = null;
let getting = null; // ms the graphics card has been tried by now, null when it is not
let moving = false; // voxxa changes slides now: a session runs, and it is not in Manual, holding or lost (Simple mode's poll)
let behind = []; // what this page made inert: the rest of the page it stands on, so no key reaches a control nobody sees
// The saved choice when the card did not run it (main.js, useModel), else null: another model in use is then no surprise.
const tooBig = () => { const big = saved("voxxa.tooBig"); return big && big.model === saved("voxxa.lastModel") ? big.model : null; };
const waiting = () => !result && !failed; // no answer yet: the page says that it is checking
const guided = () => page.parentElement.id === "firstrun"; // over the set-up guide, whose own steps have the lists and the songs
// The saved choices the check needs (firstrun.js writes them): the device by name, the presenter's key profile.
const saved = (k) => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } };
// "No, or not sure" on the pedal's row, kept on this PC until "We do have one" or a real press takes it back.
const NO_STOP_KEY = "voxxa.noStopKey";
const askStopKey = () => { localStorage.removeItem(NO_STOP_KEY); return 5; };
const noStopKey = () => { localStorage.setItem(NO_STOP_KEY, "true"); return 2; };
const LEVEL = { green: "ok", amber: "a note", red: "a problem", grey: "not yet", idle: "checking" };

function render() {
  const day = guided() ? null : otherDay(songsDay, new Date()), ready = [0, 8]; // the day stands over a Songs row with no red
  const rows = result ? result.rows.map((r, i) => (i === 4 ? [key] : i === 1 && slides.fell ? [slides.fell] : i === 2 && day && ready.includes(r[0]) ? [2] : r)) : [];
  const hidden = (result && result.hidden) || [];
  const pass = result ? passLine(result.pass_p95) : null; // the last session's pass p95, a note when the PC is slow
  // Start follows the backend's `can_start` (what the gate holds), and the page's own app row and ears besides.
  const start = !!result && result.can_start && !slides.fell && getting === null && result.ears !== false;
  $("h-start").disabled = !start;
  // While a session runs (no Start then) a press of the STOP key would really stop voxxa, so the row does not ask for one.
  const running = $("h-start").hidden, without = running && (key === 5 || key === 1) ? STOP_ROW : null;
  $("h-why").hidden = running || !start; // when to press the button is said only while it can be pressed
  const ears = result && result.ears, model = getting === null ? earsTech(ears, tooBig()) : null;
  const h = waiting() ? checking(without) : healthState(rows, hidden, earsRow(ears, tooBig(), getting, page.parentElement.id), { ...slides, without, slow: !!pass && pass[0] === "amber", start: start && !running, moving: running && moving, title: songs[0]?.title, only: songs.length < 2, day });
  const at = $("h-rows").contains(document.activeElement) ? document.activeElement.id : ""; // the row's button that has the focus: each has an id
  read = notes(h, hidden, pass);
  $("h-top").dataset.colour = failed ? "red" : h.colour;
  put($("h-top-line"), failed ? TOP.red : h.top);
  // A rehearsal needs songs that voxxa does not know well, its listening file and a page of its own; it needs no slides app.
  const canTeach = !running && !guided() && getting === null && ears !== false;
  const under = (r) => (r.name !== "Songs I know" || r.code !== 1 ? [] : [missed(slides), ...(canTeach ? [teach(result.new.length)] : [])]);
  const meant = (r) => (!result ? [] : r.name === "Songs I know" ? result.new : r.name === "Songs" && r.code === 6 ? result.missing : []);
  $("h-rows").replaceChildren(...(failed ? [line("grey", "Check", CHECK_FAILED)] : h.rows.map((r) => line(r.colour, r.name, r.sentence, r, songTitles(songs, meant(r), r.name === "Songs I know" ? result?.part : null), r.code === 6 && songs.length > 1 ? meant(r) : [], under(r)))));
  if (at && $(at)) $(at).focus(); // it was drawn again, on another line it may be: the pedal row's two answers are one button
  // "Read these lines first" with every row green means a line under them: the slow PC's comes above them then, the tech lead's part opens.
  const below = !failed && h.colour === "amber" && h.rows.every((r) => r.colour === "green");
  $("h-pass").hidden = !pass;
  if (pass) { $("h-pass").dataset.colour = pass[0]; put($("h-pass"), pass[1]); $("h-rows")[below && pass[0] === "amber" ? "before" : "after"]($("h-pass")); }
  $("h-tech").hidden = hidden.length === 0 && !model;
  // A red tech-lead row is why the top line is red: its section opens so the reason shows.
  if (hidden.some(([, code]) => techColour(code) === "red" || (below && techColour(code) === "amber"))) $("h-tech").open = true;
  $("h-hidden").replaceChildren(...hidden.map(([name, code, value]) => line(techColour(code), TECH[name] || name, techLine(name, code, value))), ...(model ? [line("amber", "Voice model", model)] : []));
  // Off while checking, but not `disabled`, which would drop the keyboard focus and Esc with it.
  $("h-again").setAttribute("aria-disabled", String(waiting()));
  // A redraw can take the control under the focus with it (Start off, a row's link gone): the page keeps the focus.
  if (!page.hidden && (document.activeElement === document.body || document.activeElement.disabled)) page.focus();
  return h;
}

// The first result answers the Companion's ticket: Ready closes the page, as the backend starts (the
// page never calls start_listening for it); Not ready stays open with Start disabled.
function answer(h) {
  if (ticket === null) return;
  const ready = !$("h-start").disabled, sentence = failed ? CHECK_FAILED : ready ? "" : blocking(h);
  emit("gate-verdict", { ticket, ready, sentence, closed: false, timed_out: failed === "timed_out" });
  ticket = null;
  if (ready) leave(false);
}

// One row: a colour dot with its level as the label, the name, the sentence, and "Open Settings" on a row that names them
// or to the songs loader (that one not over the set-up guide), or to the guide's step that has the file, "What to do" on another red row with a runbook, "Refresh from
// FreeShow" on a Songs row whose fix is the set re-sliced, or the pedal row's answer.
// Under the sentence, small, the titles of the songs it means, and beside one that voxxa does not know well yet how much it knows: on
// this screen only, never in a log, a trace or /state. With their places in the set (`out`) each has a button that leaves the song out:
// main.js loads the set again without it. Under the songs it does not know well stands what to do when it misses a slide, and with a
// second line the button that starts a rehearsal (`after`).
function line(colour, name, text, { runbook, refresh, settings, songs: choose, step, press } = {}, titles = [], out = [], after = []) {
  if (guided()) choose = null;
  if (step === TO_CARD && $("h-start").hidden) step = null; // a session runs: that page would lie over STOP, and no card is tried now
  const li = document.createElement("li");
  const dot = document.createElement("span"), label = document.createElement("span"), body = document.createElement("span");
  dot.className = "h-dot"; dot.dataset.colour = colour; dot.setAttribute("role", "img"); dot.setAttribute("aria-label", LEVEL[colour]);
  label.className = "h-name"; label.textContent = name;
  body.className = "h-text"; body.textContent = text;
  li.append(dot, label, body);
  if (runbook || refresh || settings || choose || step || press) { li.dataset.flagFloor = ""; // a row with a button is a control row the flags stay above
    const link = document.createElement("button");
    link.className = "s-link h-link";
    if (settings) { link.textContent = OPEN_SETTINGS; link.id = `open-${settings}`; link.onclick = () => openSettings(settings); }
    else if (choose) { link.textContent = choose; link.id = "choose-songs"; link.onclick = chooseSongs; }
    else if (step === TO_CARD) { link.textContent = step; link.id = "to-card"; link.onclick = guided() ? () => { leave(false); guideStep(3); } : () => openCardStep((works) => (works ? run() : ($("to-card") || page).focus())); }
    else if (step) { link.textContent = step; link.id = "to-step-3"; link.onclick = () => { leave(false); guideStep(2); }; }
    else if (runbook) { link.textContent = "What to do"; link.id = `do-${runbook}`; link.onclick = () => invoke("open_runbook", { name: runbook }).catch((err) => console.error("open_runbook:", err)); }
    else if (refresh) { link.textContent = "Refresh from FreeShow"; link.id = "h-refresh"; link.onclick = refreshSet; }
    else { link.textContent = press; link.id = "h-stop"; body.id = "h-stop-says"; link.setAttribute("aria-describedby", body.id); link.onclick = () => { key = key === 2 ? askStopKey() : noStopKey(); render(); }; }
    body.append(document.createTextNode(" "), link);
  }
  if (titles.length) {
    const list = document.createElement("ul");
    list.className = "h-songs";
    list.append(...titles.map((t, n) => {
      const song = Object.assign(document.createElement("li"), { textContent: t });
      if (n in out) {
        const leave = Object.assign(document.createElement("button"), { className: "s-link h-link", id: `leave-${out[n]}`, textContent: LEAVE, ariaLabel: `${LEAVE}: ${t}` });
        leave.onclick = () => document.dispatchEvent(new CustomEvent("voxxa-leave-out", { detail: out[n] }));
        song.append(" ", leave);
      }
      return song;
    }));
    li.append(list);
  }
  li.append(...after.map((textContent) => Object.assign(document.createElement("p"), { className: "h-songs", textContent })));
  if (after.length > 1) {
    li.dataset.flagFloor = "";
    li.append(Object.assign(document.createElement("button"), { className: "h-again", id: "h-rehearse", textContent: SECOND.start, onclick: () => { leave(false); openCard(); } }));
  }
  return li;
}

// To a list in Settings: the check ends, Advanced comes to the front on its Settings, and the list has the focus. The set-up guide has
// the same lists in its first two steps: over it the button goes there.
function openSettings(list) {
  const guide = guided();
  leave(false);
  if (guide) return guideStep(list === "select-device" ? 0 : 1);
  document.getElementById("s-advanced").click();
  document.querySelector('.tab[data-tab="settings"]').click();
  document.getElementById(list).focus();
}

// To the songs loader, which is the main window's, and back. The page is set aside meanwhile, its answer and its promise kept: a set
// that went in is checked, once, and a loader closed without one leaves the check as it was. When a check was opened from another
// button since, or the guide is open, the one set aside stays away.
function chooseSongs() {
  const mine = done, had = loaded, trying = getting !== null, simple = page.parentElement.id === "simple";
  cover(false);
  if (simple) document.getElementById("s-advanced").click();
  openSongs(() => {
    if (done !== mine || !document.getElementById("firstrun").hidden) return;
    if (simple) document.getElementById("s-simple").click();
    cover(true);
    if (loaded === had && !(trying && getting === null)) return $("choose-songs").focus();
    songs = loaded;
    page.focus();
    run();
  });
}

// Refresh from FreeShow: the loaded order re-sliced from FreeShow's slides now, the songs handed to the
// window (main.js applies them as a load does: the strip, Simple mode, the recent snapshot), then the check again.
async function refreshSet() {
  $("h-refresh").disabled = true;
  page.focus(); // the button that had it is off until FreeShow answers
  try {
    songs = (await invoke("refresh_set_from_freeshow")) || [];
    document.dispatchEvent(new CustomEvent("voxxa-set-refreshed", { detail: songs })); // its songs come back as `voxxa-setlist`, which checks them
  } catch (err) { console.error("refresh_set_from_freeshow:", err); if (!page.hidden) run(); }
}

// The check's arguments. `saved` is the app that has to be the connected one: the gate lets nothing start on arrow keys in its place.
function checkArgs(list) {
  const form = saved("voxxa.presenterForm") || {};
  return { device: saved("voxxa.audioDevice") || null, profile: form.keystroke_profile || null, saved: form.kind || null, songs: list || loaded };
}

// The songs that voxxa does not know well yet, for the light while one of them is sung: by title, since a start with FreeShow loads
// the songs again. Every check is asked for here, with the page or without it, and the last one asked for says which they are.
let doubt = [], asked = 0;
export const unsure = (title) => doubt.includes(title);
export async function askCheck(list) {
  const mine = ++asked, args = checkArgs(list), got = await invoke("check_ready", args);
  if (mine === asked) doubt = songTitles(args.songs, got.new);
  return got;
}

// A check without the page that failed. Out of time (`gate::TIMED_OUT`): the page says that, and no second check keeps the person
// waiting as long again. After any other error (null) the page runs its own.
export const unfinished = (err) => (String(err) === "check_timed_out" ? { timed_out: true } : null);

// Which app voxxa moves, by the name the person knows. Key presses go to whatever is in front, so there the name is the
// chosen key profile's (none for the arrow keys of any app). When they stand in for an app that did not reconnect, the
// name is that app's: not open (3), or it wants another password than voxxa has, which goes in in Settings (9).
async function slidesApp(form) {
  const info = await invoke("get_presenter_info").catch(() => null);
  if (!info) return NO_APP;
  if (info.kind !== "keystroke") return { ...NO_APP, app: appName(info) };
  const fell = !form.kind || form.kind === "keystroke" ? 0 : seekable() ? 3 : 9;
  return { app: savedName(form), keys: true, fell, refused: passwordRefused() };
}
// The saved app's name, connected or not, from the two lists in Settings; null: none is saved, or it is any app's arrow keys.
export function savedName({ kind, keystroke_profile: keys }) {
  const [list, value] = kind === "keystroke" ? ["select-keystroke-profile", keys] : ["select-presenter", kind];
  const option = [...document.getElementById(list).options].find((o) => o.value === value && value !== "universal");
  return option ? appName({ display_name: option.textContent }) : null;
}

// `given`: the answer of a check that just ran without the page; it lands the way every answer does. `seek`: look for the saved
// slides app first. `press`: what stood on the page when this check's start was pressed; every other check cancels that start.
async function run(given = null, seek = false, press = null) {
  const mine = ++runs;
  pressed = press;
  busy = true; result = null; failed = false;
  render(); // no verdict stands over a check still running
  await trying; // a connect under way voids this check's answer when it lands later
  if (seek && mine === runs) await seekPresenter();
  if (mine !== runs) return;
  let got = given, bad = false;
  if (!given) try { got = await askCheck(songs); } catch (err) { got = unfinished(err); bad = true; console.error("check_ready:", err); }
  if (got && got.timed_out) [got, bad] = [null, "timed_out"];
  const at = Date.now(); // the gate counts its 60 s from here too
  const app = bad ? NO_APP : await slidesApp(saved("voxxa.presenterForm") || {}); // a failed check waits for no app
  if (mine !== runs) return; // the page closed, or a newer check began: this answer is no one's
  slides = app;
  [result, failed, checkedAt, busy] = [got, bad, at, false];
  const h = render(), start = pressed && !$("h-start").disabled && read.every((n) => pressed.includes(n));
  pressed = null;
  if (start) leave(true); else answer(h);
}

// The page in front, with nothing behind it in reach; or away.
function cover(on) {
  page.hidden = !on;
  hold("check", on ? behind : []);
  shade(); // a card may be up over it
}

// Close the page and answer `openHealth`: true for Start Songs, false for Not now or Esc. The keys bound
// for the STOP key test are released unless Songs starts (which binds them itself). A ticket still unanswered is
// answered that somebody closed the check.
function leave(go) {
  if (ticket !== null) emit("gate-verdict", { ticket, ready: false, sentence: CLOSED, closed: true, timed_out: false });
  ticket = null;
  const f = finish;
  done = finish = null;
  runs++; busy = false; // the check ends with its page
  cover(false);
  if (!go) invoke("release_hotkeys").catch((err) => console.error("release_hotkeys:", err));
  if (f) f(go);
}

export const healthOpen = () => !page.hidden;
// Off while the page is open: the page closes and nothing starts.
export const closeHealth = () => leave(false);

// Open the page and run the check on `list` (the loaded songs, as Simple mode has them; `null` for the window's own
// list). Opening it again while it is open re-runs the check, and the answer is false at once: the one that opened it starts voxxa,
// so one press starts it once. From the Run card's Check
// link a session is `running` already: nothing to start, so Start Songs is hidden and the link reads Back. With a
// Companion start's `t` its first result answers the ticket; a check already running answers it.
// With `given`, a check that just ran without the page (the re-arm in Manual), the page shows it and runs none. `press` is what
// was read before (`run`): the rehearsal's card gives an empty list, and voxxa starts when there is nothing to read. Every way here
// ends a rehearsal first.
export function openHealth(list, running = false, t = null, given = null, press = null) {
  closeCard();
  if (done && page.hidden) leave(false); // set aside for the songs loader: it is over, and what waited for it starts nothing
  songs = list || loaded;
  if (t !== null) [ticket, pressed] = [t, null]; // the backend starts on the ticket's answer, so the page must not
  const again = !!done;
  if (!again) {
    // On whichever page is in front: the set-up guide's layer, Simple mode, or Advanced (#app).
    const host = document.getElementById(!document.getElementById("firstrun").hidden ? "firstrun" : document.getElementById("app").hidden ? "simple" : "app");
    host.append(page);
    behind = [...host.children].filter((e) => e !== page);
    key = saved(NO_STOP_KEY) ? 2 : 5; result = null; failed = false;
    cover(true);
    $("h-start").hidden = running;
    put($("h-close"), running ? "Back" : "Not now");
    render();
    page.focus();
    done = new Promise((resolve) => (finish = resolve));
  }
  if (given || t === null || !busy) run(given, false, press);
  return again ? Promise.resolve(false) : done;
}

// A press on a result 60 s old or more checks again, and voxxa then starts by itself (`pressed`). The button is off meanwhile.
$("h-start").onclick = () => { if (Date.now() - checkedAt < 60000) return leave(true); run(null, false, read); };
$("h-close").onclick = () => leave(false);
$("h-again").onclick = () => { if (waiting()) return; if (key === 5) key = 1; run(null, true); };
page.addEventListener("keydown", (e) => { if (e.key === "Escape") leave(false); });
// The STOP key test: a real F20 shows as the operator trace 3 from a key (source 0); a STOP from
// the screen or the HTTP API does not count, since the row tests the key.
listen("trace", (e) => {
  const p = e.payload || {};
  if (page.hidden || p.kind !== "operator") return;
  if (p.kind_code === 3) pressed = null; // a STOP, wherever it came from
  if (p.kind_code === 3 && p.source === 0) { askStopKey(); key = 0; } // there is one after all
  render();
});
// The tray's STOP and Turn off voxxa end it as well. The page hears them itself: Turn off shows as no trace.
for (const stop of ["tray-stop", "tray-turn-off"]) listen(stop, () => (pressed = null));
// The card tried while the page is open: the voice model's row follows it, and the check runs again when it is over. The
// top line follows whether voxxa changes slides.
document.addEventListener("voxxa-status", ({ detail: st }) => {
  const was = getting, moved = moving;
  getting = st.getting_ready_ms ?? null;
  moving = !!st.is_running && !st.following && !st.position_uncertain;
  const says = (ms) => ms !== null && gettingLine(ms); // redrawn when the words change, not every second: a redraw drops a link's focus
  if (page.hidden || (says(was) === says(getting) && moved === moving)) return;
  if (was !== null && getting === null) run(); else render();
});
// The Companion's start: the backend asks the window to run the check, on the songs the window
// holds now, and this page answers the ticket; with the set-up guide open it is answered refused and the check stays shut. The guide's
// step about the card alone, which this page opened, is no guide to finish: it closes.
let loaded = [];
document.addEventListener("voxxa-setlist", (e) => {
  loaded = e.detail || [];
  if (!page.hidden) { songs = loaded; run(); } // other songs under an open page: its answer was about the old ones
});
listen("gate-check", async (e) => {
  pressed = null; // from here on already: the check in Manual runs without the page, and the status can take long
  const t = e.payload.ticket;
  closeCardStep();
  if (!document.getElementById("firstrun").hidden) return emit("gate-verdict", { ticket: t, ready: false, sentence: GUIDE_OPEN, closed: true, timed_out: false });
  const st = await invoke("get_status").catch(() => ({}));
  // In Manual the check runs without the page and a Ready answers at once, so the Companion re-arms within 1 s.
  const r = st.is_running && st.following === 2 ? await askCheck(loaded).catch(unfinished) : null;
  if (r && r.can_start) return emit("gate-verdict", { ticket: t, ready: true, sentence: "", closed: false, timed_out: false });
  if (await openHealth(loaded, !!st.is_running, t, r)) document.dispatchEvent(new CustomEvent("voxxa-start")); // it was not ready then: a person mended it, and pressed
});
