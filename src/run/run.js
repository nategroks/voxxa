// The Run card (V14; ADR-017 § 1 as amended by V14; 44 § 2.1; FA-21, FA-58, FA-61, FA-110): what Simple mode's
// "Now showing" lines become while Songs is on. It reads existing signals only (get_status through Simple mode's
// poll, get_presenter_info, slide-advanced, machine-state, the trace events of kinds operator and watchdog, and
// the follow kind once V11 emits it) and calls three commands: follow (HOLD and STOP FOLLOWING from the screen),
// step_manual (Next, Back one) and confirm_position (the Resume card). The first line of a slide (FA-21) comes
// from the loaded setlist and shows in this window only (ADR-011). Tokens v2; nothing here animates.
import "./run.css";
import { songPosition } from "../simple/logic.js";
import { openHealth, lastHealth } from "../health/health.js";
import * as L from "./logic.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const put = (el, t) => { if (el.textContent !== t) el.textContent = t; };

const box = document.createElement("div");
box.id = "run";
box.innerHTML = `
  <section class="run-card" id="run-card" aria-label="Run" hidden>
    <div class="run-song" id="run-song"></div>
    <div class="run-badge-row">
      <span class="run-badge" id="run-badge"><span id="run-badge-symbol" aria-hidden="true"></span><span id="run-badge-word"></span></span>
      <span class="run-badge-note" id="run-badge-note" hidden>${L.NOT_REHEARSED}</span>
    </div>
    <div class="run-box run-now" id="run-now" tabindex="0"><div class="run-box-label">NOW</div><div class="run-box-pos" id="run-now-pos"></div><div class="run-line" id="run-now-line"></div></div>
    <div class="run-box run-next" id="run-next"><div class="run-box-label">NEXT</div><div class="run-box-pos" id="run-next-pos"></div><div class="run-line" id="run-next-line"></div></div>
    <p class="run-reason" id="run-reason" hidden></p>
    <div class="run-buttons" data-flag-floor>
      <button class="run-btn" id="run-hold" aria-pressed="false">‖ HOLD <kbd>F15</kbd></button>
      <button class="run-btn" id="run-back">◀ Back one <kbd>F14</kbd></button>
      <button class="run-btn" id="run-next-btn">Next ▶ <kbd>F13</kbd></button>
    </div>
    <button class="run-stop" id="run-stop" data-flag-floor>■ STOP FOLLOWING (rest of service) <kbd>F20</kbd></button>
    <p class="run-note" id="run-keys-note" hidden>${L.KEYS_NOTE}</p>
    <p class="run-note" id="run-refused" hidden></p>
    <button class="s-link run-check" id="run-check" data-flag-floor><span class="run-check-dot" id="run-check-dot" aria-hidden="true"></span>Check</button>
  </section>
  <div class="run-overlay" id="resume" hidden><div class="card" role="dialog" aria-labelledby="resume-q">
    <p class="card-q" id="resume-q">${L.RESUME_Q}</p><p class="card-line" id="resume-line"></p>
    <div class="card-buttons" data-flag-floor><button class="card-btn" id="resume-yes">Yes</button><button class="card-btn" id="resume-behind">No, it's behind</button><button class="card-btn" id="resume-ahead">No, it's ahead</button></div>
  </div></div>
  <div class="run-overlay" id="suggest" hidden><div class="card" role="dialog" aria-labelledby="suggest-q">
    <p class="card-q" id="suggest-q"></p>
    <div class="card-buttons card-two" data-flag-floor><button class="card-btn" id="suggest-yes">Put it live</button><button class="card-btn" id="suggest-no">Not now</button></div>
  </div></div>
  <div class="run-overlay" id="off-confirm" hidden><div class="card" role="dialog" aria-labelledby="off-q">
    <p class="card-q" id="off-q">${L.OFF_CONFIRM}</p>
    <div class="card-buttons card-two" data-flag-floor><button class="card-btn" id="off-keep">Keep following</button><button class="card-btn" id="off-go">Turn off</button></div>
  </div></div>`;
const $ = (id) => box.querySelector(`#${id}`);

// What the card knows: the pure state (logic.js), the loaded songs, the slide on screen (setlist-global), its
// position inside its song, whether Songs is on, when singing was last heard, and the suggestion's song.
let s = L.initial(), songs = [], global = null, counted = null, pos = null, running = false, lastSang = 0, suggested = null;
const firstLine = (i) => { const slide = songs.flatMap((song) => song.slides)[i]; return slide ? String(slide.text || "").split("\n")[0] : ""; };
const songOf = (p) => (p && p.song ? songs[p.song - 1] : null);
const closeCards = () => { for (const id of ["resume", "suggest", "off-confirm"]) $(id).hidden = true; };
// A card opens with nothing focused (S-14: no default button).
const open = (id) => { closeCards(); $(id).hidden = false; if (document.activeElement) document.activeElement.blur(); };
const refused = (err) => { console.error("run:", err); put($("run-refused"), String(err)); $("run-refused").hidden = false; setTimeout(() => ($("run-refused").hidden = true), 6000); };

// Simple mode's poll, every second: the status, the presenter and the loaded songs.
export function sync(st, presenter, list) {
  songs = list || [];
  global = st.current_slide ?? null;
  counted = st.sent_slide ?? null; // the slide voxxa counts on screen: the Resume card asks about it (it trails `global` after a failed key)
  running = !!st.is_running;
  const keysOnly = !!presenter && presenter.kind === "keystroke";
  s = running ? { ...L.syncStatus(s, st, Date.now()), keysOnly } : { ...L.initial(), keysOnly };
}
// The light and sentence Simple mode shows: the card's own replace rows 9 and 10 (logic.js runLight).
export function light(base, position) {
  pos = position;
  return running ? L.runLight(base, L.runState(s, pos)) : base;
}
export const sangRecently = () => Date.now() - lastSang < L.SANG_WINDOW_MS;
// Off while singing was heard in the last 5 minutes: ask, with Keep following focused (task 1).
export function confirmOff(proceed) {
  open("off-confirm");
  $("off-go").onclick = () => { closeCards(); proceed(); };
  $("off-keep").focus();
}
export function mount(after) { after.insertAdjacentElement("afterend", box); }

export function render() {
  $("run-card").hidden = !running;
  if (!running) return closeCards();
  const r = L.runState(s, pos), p = pos, song = songOf(p);
  put($("run-song"), !p ? "No song on screen yet" : p.songs ? `Song ${p.song} of ${p.songs} · ${p.title}` : p.title);
  $("run-badge").dataset.chip = r.chip;
  put($("run-badge-symbol"), L.BADGE[r.badge][0]);
  put($("run-badge-word"), L.BADGE[r.badge][1]);
  $("run-badge-note").hidden = s.rehearsed;
  const part = p && p.slides ? L.partLabel(song, p.slide - 1) : "";
  put($("run-now-pos"), p && p.slides ? `${part ? `${part} · ` : ""}slide ${p.slide} of ${p.slides}` : "—");
  const last = !p || !p.slides || p.slide >= p.slides;
  // NEXT: the follower's predicted slide (V11's line) as "likely" on a rehearsed song voxxa moves; else "?" or the song's end.
  const np = r.next === "likely" && s.predicted !== null && s.predicted !== undefined ? songPosition(songs, s.predicted) : null;
  const npart = np ? L.partLabel(songOf(np), np.slide - 1) : "";
  const next = np ? `${npart ? `${npart} · ` : ""}slide ${np.slide} of ${np.slides} · likely` : last && p && p.slides ? "End of song" : "?";
  put($("run-next-pos"), next);
  put($("run-now-line"), p && global !== null ? firstLine(global) : "");
  put($("run-next-line"), np ? firstLine(s.predicted) : p && global !== null && !last ? firstLine(global + 1) : "");
  $("run-reason").hidden = s.movedAt === null;
  if (s.movedAt !== null) put($("run-reason"), L.reasonLine(s.why, Date.now() - s.movedAt));
  $("run-hold").setAttribute("aria-pressed", String(s.following === 1 && s.held));
  $("run-stop").disabled = s.following === 2;
  $("run-keys-note").hidden = !s.keysOnly;
  $("run-check-dot").dataset.colour = ["", "green", "amber", "red"][lastHealth()] || "";
  // The Resume card (task 1e, FA-21 yes): a keys-only app whose position is uncertain asks whether the line on the
  // screen is the one voxxa counts (`counted`, which the answer corrects); on an API app the read-back answers it.
  const ask = s.keysOnly && s.uncertain && p && counted !== null;
  if (ask && $("resume").hidden) { put($("resume-line"), firstLine(counted)); open("resume"); }
  if (!ask) $("resume").hidden = true;
}

// The screen's controls: HOLD (a toggle), Back one, Next, STOP FOLLOWING (no confirm; FA-58). The backend answers
// each with a trace line, which is what the card draws from.
const follow = (stop) => invoke("follow", { stop }).catch(refused);
const step = (delta) => invoke("step_manual", { delta }).catch(refused);
$("run-hold").onclick = () => follow(false);
$("run-stop").onclick = () => follow(true);
$("run-back").onclick = () => step(-1);
$("run-next-btn").onclick = () => step(1);
// Space toggles HOLD while Songs is on and nothing is typed into, in place of main.js's start / stop (task 1); on a
// button Space presses the button, as Simple mode's rule says. Capture on the document, before main.js's handler.
document.addEventListener("keydown", (e) => {
  const tag = e.target && e.target.tagName ? e.target.tagName.toLowerCase() : "";
  if (e.key !== " " || !running || ["button", "input", "textarea", "select", "a"].includes(tag) || e.metaKey || e.ctrlKey || e.altKey) return;
  e.preventDefault();
  e.stopPropagation();
  follow(false);
}, true);
// The Resume card's answers go to the one clearer (ADR-025 § 2): the count moves by the answer, no key is sent.
const confirm = (delta) => { $("resume").hidden = true; invoke("confirm_position", { delta }).catch(refused); };
$("resume-yes").onclick = () => confirm(0);
$("resume-behind").onclick = () => confirm(-1);
$("resume-ahead").onclick = () => confirm(1);
// The suggestion card between items (ADR-024 § 5): raised by the `suggestion` event {song}, which V11's follower will
// emit between items; Put it live is the existing song jump, Not now closes it. No shipped module emits it yet.
$("suggest-yes").onclick = () => { closeCards(); invoke("jump_to_song", { songIndex: suggested }).catch(refused); };
$("suggest-no").onclick = closeCards;
$("off-keep").onclick = closeCards;
box.addEventListener("keydown", (e) => { if (e.key === "Escape") closeCards(); });
$("run-check").onclick = () => openHealth(songs, true);

listen("slide-advanced", (e) => { global = e.payload.slide_index; lastSang = Date.now(); s = L.applyMove(s, lastSang); render(); });
listen("machine-state", (e) => { if (e.payload.state === "singing") lastSang = Date.now(); });
listen("trace", (e) => { if (e.payload && e.payload.kind) { s = L.applyTrace(s, e.payload, Date.now()); render(); } });
listen("suggestion", (e) => {
  suggested = e.payload.song;
  const next = songPosition(songs, songs.slice(0, suggested).reduce((n, song) => n + song.slides.length, 0));
  if (next) { put($("suggest-q"), L.suggestionLine(next)); open("suggest"); }
});
