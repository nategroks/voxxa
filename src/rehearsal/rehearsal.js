// The rehearsal's card: voxxa listens to the singers and learns today's songs, and no slide moves. The check page's
// button opens it, on `body`, so it lies over Simple and Advanced mode alike. What it shows the backend tells five times a second, in
// numbers only; the titles are the window's own. Tokens v2; in the light look a wave shows the sound (wave.js), else nothing moves.
import "./rehearsal.css";
import { cardOf, SECOND } from "./logic.js";
import { FACE_HOLD_MS } from "../run/logic.js";
import { HEARD, songTitles } from "../health/logic.js";
import { healthOpen, openHealth } from "../health/health.js";
import { sessionUp } from "../main.js";
import { cover } from "../simple/cover.js";
import { wave } from "../wave.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const put = (el, t) => { if (el.textContent !== t) el.textContent = t; };

const card = document.createElement("div");
card.className = "run-overlay";
card.id = "rehearsal";
card.hidden = true;
card.innerHTML = `
  <div class="card" tabindex="-1" data-flag-floor role="dialog" aria-labelledby="rh-line">
    <p class="card-q" id="rh-line" role="status" aria-live="polite"></p>
    <p class="run-note" id="rh-nosave" role="status" hidden></p>
    <canvas class="wave wave-band" aria-hidden="true"></canvas>
    <div class="s-bar s-bar-audio" aria-hidden="true"><div class="s-fill" id="rh-level"></div></div>
    <ul class="rh-songs" id="rh-songs" aria-live="polite"></ul>
    <div class="card-buttons card-two"><button class="card-btn" id="rh-done">Done</button><button class="card-btn" id="rh-second"></button></div>
  </div>`;
document.body.append(card);
const $ = (id) => card.querySelector(`#${id}`);
// A notice stands above the two buttons (main.css), wherever the card ends in this window.
const sizes = new ResizeObserver(() => document.documentElement.style.setProperty("--card-h", `${card.hidden ? 0 : innerHeight - $("rh-done").getBoundingClientRect().top}px`));
for (const el of [card, card.firstElementChild]) sizes.observe(el);

// The number of the rehearsal on the card: the time of its press, 0 before the first one. An older rehearsal can still save its last song
// when the next one is on the card, so whatever comes with another number is not for it.
let n = 0;
// What the backend told last, or how it refused (logic.js); and when "Done" asked for the songs that are missing.
let told = {}, askedAt = null;
let songs = [], titles = []; // the window's songs, and the titles as they were when the card opened: other songs end a rehearsal
let does = "", since = 0; // what the two buttons do, and since when (FACE_HOLD_MS)
let back = false; // closed by "Done" or STOP: it comes back when a song could not be saved, but never over the check or a service

const flow = wave(card.querySelector("canvas"), true);
const level = (rms) => { $("rh-level").style.transform = `scaleX(${Math.min(rms / 0.3, 1)})`; flow({ level: rms }); }; // Simple mode's scale
const DOT = ["green", "idle", "amber"]; // by a song's code; the words beside it say the same
function row(title) {
  const li = document.createElement("li"), [dot, name, state] = ["h-dot", "rh-title", "rh-state"].map((className) => Object.assign(document.createElement("span"), { className }));
  li.setAttribute("aria-atomic", "true"); // read with its title when only its state changed
  dot.setAttribute("aria-hidden", "true");
  name.textContent = title;
  li.append(dot, name, state);
  return li;
}

function draw() {
  const now = cardOf({ ...told, asked: askedAt && Date.now() - askedAt });
  told.allDone = now.allDone;
  if (does !== now.done + now.second) [does, since] = [now.done + now.second, Date.now()];
  put($("rh-line"), now.line);
  put($("rh-nosave"), now.note);
  $("rh-nosave").hidden = !now.note;
  put($("rh-second"), SECOND[now.second]);
  const list = $("rh-songs"), codes = told.songs?.length === titles.length ? told.songs : []; // a page loaded again has no titles
  if (list.children.length !== codes.length) list.replaceChildren(...codes.map((_, i) => row(titles[i])));
  codes.forEach((code, i) => { const [dot, , state] = list.children[i].children; dot.dataset.colour = DOT[code]; put(state, HEARD[code]); });
  if (told.end) level(0);
  return now;
}

function show() {
  [titles, askedAt, does] = [songTitles(songs, songs.map((_, i) => i)), null, ""];
  card.hidden = false;
  cover();
  level(0);
  draw();
  card.firstElementChild.focus(); // on no button; the arrow keys scroll the songs
}

// "Start rehearsal", on the check page and here. A refusal is a word: `running`, and the window behind says what voxxa does; `check`,
// whose rows say what is missing and mend it; else the card says it.
export async function openCard() {
  const mine = (n = Date.now());
  told = {};
  show();
  try { await invoke("start_rehearsal", { n: mine }); } catch (why) {
    console.error("start_rehearsal:", why);
    if (n !== mine || card.hidden) return;
    if (why === "running") return closeCard();
    if (why === "check") return toSlides();
    told = { refused: String(why) };
    draw();
  }
}

// The one way it closes: at once, and voxxa stops listening. Its last event comes later.
export function closeCard(asked = false) {
  if (card.hidden) return;
  back = asked;
  card.hidden = true;
  cover();
  end();
}
const end = () => invoke("end_rehearsal").catch((err) => console.error("end_rehearsal:", err));

// The check, which closes the card, and voxxa behind it: by itself when there is nothing to read (`press`: what was read before, nothing).
async function toSlides(press = null) {
  if (await openHealth(null, false, null, null, press)) document.dispatchEvent(new CustomEvent("voxxa-start"));
}

// A press counts only when what it does now has stood for a second: the second click of a double click on the check page's button lands here.
const press = (act) => () => { const now = draw(); if (Date.now() - since >= FACE_HOLD_MS) act(now); };
const done = press((now) => { if (now.done === "close") return closeCard(true); askedAt = Date.now(); draw(); });
$("rh-done").onclick = done;
$("rh-second").onclick = press((now) => (now.second === "start" ? openCard() : toSlides([])));
addEventListener("keydown", (e) => { if (e.key === "Escape" && !e.repeat && !card.hidden) done(); });

document.addEventListener("voxxa-setlist", (e) => (songs = e.detail || []));
for (const stop of ["tray-stop", "tray-turn-off"]) listen(stop, () => closeCard(true));
// A STOP from the pedal or a key ends it in the backend, and its last event comes only after the pass that is under way: a few seconds
// in which nobody could tell whether the pedal worked. While voxxa is off no hand move writes this line.
listen("trace", ({ payload: p }) => { if (p?.kind === "operator" && p.kind_code === 3) closeCard(true); });
listen("rehearsal-level", (e) => { if (!told.end) level(e.payload.rms || 0); });
listen("rehearsal", ({ payload: p }) => {
  const first = !n && !p.end && !healthOpen(); // the page was loaded again: voxxa never listens with nothing on the screen
  if (first) n = p.n;
  if (p.n !== n) return;
  told = { ...told, ...p };
  if (card.hidden) {
    if (first || (back && p.end && !p.saved && !healthOpen() && !sessionUp())) show();
    else if (!p.end) end(); // closed before the backend had begun it: voxxa never listens with nothing on the screen
    return;
  }
  if (p.end === 1 && p.saved) return closeCard();
  draw();
});
