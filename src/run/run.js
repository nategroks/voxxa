// The Run card: what Simple mode's
// "Now showing" lines become while Songs is on. It reads existing signals only (get_status through Simple mode's
// poll, get_presenter_info, slide-advanced, machine-state, the trace events of kinds operator and watchdog, and
// the follow kind, an event that nothing sends) and calls three commands: follow (STOP from the screen),
// step_manual (Next, Back one) and confirm_position (the Resume card). The first line of a slide comes
// from the loaded setlist and shows in this window only. Tokens v2; nothing here animates.
import "./run.css";
import { songPosition } from "../simple/logic.js";
import { cover } from "../simple/cover.js";
import { openHealth } from "../health/health.js";
import { slideRefused } from "../main.js";
import * as L from "./logic.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const put = (el, t) => { if (el.textContent !== t) el.textContent = t; };

const box = document.createElement("div");
box.id = "run";
box.innerHTML = `
  <section class="run-card" id="run-card" aria-label="Now and next" hidden>
    <p class="run-note" id="run-keys-note" hidden></p>
    <p class="run-note" id="run-refused" hidden></p>
    <div class="run-box run-now" id="run-now" tabindex="0"><div class="run-box-pos" id="run-now-pos"></div><div class="run-line" id="run-now-line"></div></div>
    <div class="run-box run-next" id="run-next"><div class="run-box-pos" id="run-next-pos"></div><div class="run-line" id="run-next-line"></div></div>
  </section>`;
// The three cards belong to the window, not to a page: on `body`, so they show over Advanced mode too. A flag never lies
// over one (`data-flag-floor`): STOP works under a card, and its own flag would cover the question.
const cards = document.createElement("div");
cards.innerHTML = `
  <div class="run-overlay" id="resume" hidden><div class="card" tabindex="-1" data-flag-floor role="dialog" aria-labelledby="resume-q">
    <p class="card-q" id="resume-q">${L.RESUME_Q}</p><p class="card-line" id="resume-line"></p>
    <div class="card-buttons"><button class="card-btn" id="resume-yes">Yes</button><button class="card-btn" id="resume-behind">No, it's behind</button><button class="card-btn" id="resume-ahead">No, it's ahead</button></div>
  </div></div>
  <div class="run-overlay" id="suggest" hidden><div class="card" tabindex="-1" data-flag-floor role="dialog" aria-labelledby="suggest-q">
    <p class="card-q" id="suggest-q"></p>
    <div class="card-buttons card-two"><button class="card-btn" id="suggest-yes">Show it</button><button class="card-btn" id="suggest-no">Not now</button></div>
  </div></div>
  <div class="run-overlay" id="off-confirm" hidden><div class="card" tabindex="-1" data-flag-floor role="dialog" aria-labelledby="off-q">
    <p class="card-q" id="off-q">${L.OFF_CONFIRM}</p>
    <div class="card-buttons card-two"><button class="card-btn" id="off-keep">Keep voxxa on</button><button class="card-btn" id="off-go">Turn off</button></div>
  </div></div>`;
// The bottom group: mounted as #simple's last child and sticky there, so STOP
// is in the window whatever the page's scroll. One 56 px slot with two faces: ■ STOP while following, holding, listening and
// during any re-arm in flight; ▶ the big button only in Manual with no re-arm in flight. What STOP does stands under it.
const STOP_FACE = "■ STOP <kbd>F20</kbd>", START_FACE = "▶ Let voxxa change slides";
let faceSince = 0; // when the slot last changed face (FACE_HOLD_MS)
const bottom = document.createElement("div");
bottom.id = "run-bottom";
bottom.hidden = true;
bottom.innerHTML = `<div class="run-buttons" data-flag-floor><button class="run-btn" id="run-back">◀ Back one <kbd>F14</kbd></button><button class="run-btn" id="run-next-btn">Next ▶ <kbd>F13</kbd></button></div><button class="run-stop" id="run-stop" data-flag-floor data-face="stop" aria-describedby="run-stop-note">${STOP_FACE}</button><p class="run-note" id="run-stop-note" data-flag-floor>The slide stays up, and you take over.</p>`;
// The Check link takes the status card's corner, Songs on only; a red row's What to do takes its place. Not a
// flag floor: the floors are the header tools and the control rows, so the first flag shows over the card.
const checkLink = document.createElement("button");
checkLink.className = "s-link s-corner run-check";
checkLink.id = "run-check";
checkLink.textContent = "Check";
checkLink.hidden = true;
const $ = (id) => [box, bottom, cards].map((el) => el.querySelector(`#${id}`)).find(Boolean) || (id === "run-check" ? checkLink : document.getElementById(id)); // the reason line lives in the status card

// What the card knows: the pure state (logic.js), the loaded songs, the slide on screen (setlist-global), its
// position inside its song, whether Songs is on, when singing was last heard, the suggestion's song, and the slide the Resume card asks about.
let s = L.initial(), songs = [], global = null, counted = null, pos = null, running = false, lastSang = 0, suggested = null, asked = null;
let blank = false, canBlank = true, counts = false, says = null; // voxxa emptied the screen; an app without a blank key keeps its slide; the state that speaks (simple/logic.js)
const firstLine = (i) => { const slide = songs.flatMap((song) => song.slides)[i]; return slide ? String(slide.text || "").split("\n")[0] : ""; };
const songOf = (p) => (p && p.song ? songs[p.song - 1] : null);
const CARDS = ["resume", "suggest", "off-confirm"];
// What stays free at the window's foot: the bottom group (--group-h: the cards, the toasts and the scroll padding clear it, C1),
// and on Advanced mode's Slides page STOP (--stop-h: the cards and the toasts), which stands in the page there. Under a card run.css
// lifts it over the shade, and the page is scrolled to it, for in a small window it can be out of sight; then it takes no room.
function keepFree() {
  const stop = $("listen-btn"), page = stop.closest(".slide-section"), set = (name, px) => document.documentElement.style.setProperty(name, `${px}px`);
  set("--group-h", bottom.offsetHeight);
  if (CARDS.some((id) => !$(id).hidden)) stop.scrollIntoView({ block: "end" });
  const { top, bottom: foot } = stop.getBoundingClientRect(), seen = foot > page.getBoundingClientRect().top && !stop.closest("[inert]");
  set("--stop-h", seen ? Math.max(0, innerHeight - top) : 0);
}
addEventListener("resize", keepFree); // the group stacks under 300 px
addEventListener("scroll", keepFree, { capture: true, passive: true }); // STOP moves with its page, and no toast may lie over it until the next poll
let answerOff = null; // the Off question's asker: any way the card goes but Turn off answers no, so nobody waits on a card that left
const open = (id) => {
  for (const other of CARDS) $(other).hidden = other !== id;
  cover();
  if (id) $(id).firstElementChild.scrollTop = 0; // it opens at its question, wherever it was scrolled to when it was answered
  keepFree();
  if (id !== "off-confirm" && answerOff) { answerOff(false); answerOff = null; }
};
const closeCards = () => open(null);
const refused = (err) => { console.error("run:", err); slideRefused(err); };
// While a person is in charge the light goes on saying that, so what it would say of a refused change stands on the card (simple.js).
export const tell = (line) => { put($("run-refused"), line); $("run-refused").hidden = false; setTimeout(() => ($("run-refused").hidden = true), 6000); };

// Simple mode's poll, every second: the status, the presenter, the loaded songs and the slides app's name.
export function sync(st, presenter, list, app) {
  songs = list || [];
  global = st.current_slide ?? null;
  counted = st.sent_slide ?? null; // the slide voxxa counts on screen: the Resume card asks about it (it trails `global` after a failed key)
  running = !!st.is_running;
  [blank, canBlank, counts] = [!!st.is_blank, presenter?.capabilities?.can_blank !== false, presenter?.capabilities?.can_goto_slide === false];
  const keysOnly = !!presenter && presenter.kind === "keystroke";
  put($("run-keys-note"), L.keysNote(app));
  s = running ? { ...L.syncStatus(s, st, Date.now()), keysOnly } : { ...L.initial(), keysOnly };
}
// What the card knows, for the one table of states (simple/logic.js); `position` is the slide on screen.
export const known = (position) => { pos = position; return s; };
export const sangRecently = () => Date.now() - lastSang < L.SANG_WINDOW_MS;
// Off while singing was heard in the last 5 minutes: ask, with "Keep voxxa on" focused. True is Turn off. With no
// session yet (a start still loading) there is nothing to ask about, and render() would close the question as a no.
export function confirmOff() {
  if (!running) return Promise.resolve(true);
  answerOff?.(false); // asked again: the first asker hears no
  open("off-confirm");
  $("off-keep").focus({ preventScroll: true }); // the question stays in sight
  return new Promise((resolve) => { answerOff = resolve; });
}
export function mount(after, hosts) { after.insertAdjacentElement("afterend", box); hosts.bottom.append(bottom); hosts.corner.append(checkLink); document.body.append(cards); }

export function render(state = says) {
  says = state;
  const start = s.following === 2 && !document.body.dataset.rearm;
  $("run-card").hidden = bottom.hidden = !running;
  $("run-stop-note").hidden = start;
  const runbook = document.getElementById("s-runbook");
  checkLink.hidden = !running || !!(runbook && !runbook.hidden); // What to do has the corner on a red row
  if (!running) {
    $("run-card").dataset.state = "driving"; // Off is driving
    return closeCards();
  }
  // The state word in the status card says who moves the slide; the badge row and the song line went
  // with it (the sentence names the song). Each block is two lines: the label inline with the position, then the first line.
  const r = L.runState(s), p = pos, song = songOf(p);
  const empty = blank && canBlank && !s.following && !s.uncertain; // held, voxxa counts on but sends no Blank: the slide is up still
  const part = p && p.slides ? L.partLabel(song, p.slide - 1) : "";
  put($("run-now-pos"), !(p && p.slides) ? "NOW · I haven't heard a song yet" : empty ? "NOW · the screen is empty" : `NOW · ${part ? `${part} · ` : ""}slide ${p.slide} of ${p.slides}`);
  $("run-now").hidden = says === "app-no"; // the app refused a change: `pos` is the slide voxxa wanted, and nobody here knows which one is up
  $("run-next").hidden = says === "app-no" || !(p && p.slides); // before a slide is up nothing comes next
  const ahead = song ? song.slides.slice(p.slide).findIndex((slide) => slide.kind !== "off") : -1; // how many slides that are off lie before the next one; -1: this is the song's last
  const last = ahead < 0;
  // NEXT: the follower's predicted slide as "likely" in a song voxxa moves; else "maybe" or the song's end.
  const np = r.next === "likely" && s.predicted !== null && s.predicted !== undefined ? songPosition(songs, s.predicted) : null;
  const npart = np ? L.partLabel(songOf(np), np.slide - 1) : "";
  const next = np ? `NEXT · ${npart ? `${npart} · ` : ""}slide ${np.slide} of ${np.slides} · likely` : last && p && p.slides ? "NEXT · End of song" : "NEXT · maybe";
  put($("run-next-pos"), next);
  put($("run-now-line"), p && global !== null && !empty ? firstLine(global) : "");
  put($("run-next-line"), np ? firstLine(s.predicted) : p && global !== null && !last ? firstLine(global + 1 + ahead) : "");
  $("run-reason").hidden = s.movedAt === null || says === "app-no";
  if (s.movedAt !== null) put($("run-reason"), L.reasonLine(s.why, Date.now() - s.movedAt));
  // The slot's face: the big button only in Manual with no re-arm in flight; STOP otherwise, and whenever a re-arm is in
  // flight (body[data-rearm]: STOP wins over a start in flight). Never disabled.
  const face = start ? "start" : "stop";
  if ($("run-stop").dataset.face !== face) { $("run-stop").dataset.face = face; $("run-stop").innerHTML = start ? START_FACE : STOP_FACE; faceSince = Date.now(); }
  if (start) $("run-stop").removeAttribute("aria-describedby"); else $("run-stop").setAttribute("aria-describedby", "run-stop-note");
  $("run-stop").disabled = false;
  $("run-card").dataset.state = r.strip; // following, holding, manual or driving
  // An app that only gets key presses: after a click on them voxxa's own window has the keyboard, so these two do nothing there, and the
  // line above says what to use. The pedal's keys (hotkeys.rs), STOP and the big button are not touched by it.
  $("run-back").disabled = $("run-next-btn").disabled = s.keysOnly;
  $("run-keys-note").hidden = !s.keysOnly;
  // The Resume card: an app that takes only Next and Back (`counts`), with an uncertain position, asks whether
  // the line on the screen is the one voxxa counts (`counted`, which the answer corrects); elsewhere the read-back answers it. The card
  // keeps its line and slide (`asked`) while the polls go on; an answer that leaves a doubt closes it, and the next poll asks again.
  // Not asked of the position (`p`): a count that left the set has none, and its doubt still needs the answer that leads back.
  const ask = (s.keysOnly || counts) && s.uncertain && counted !== null;
  if (ask && $("resume").hidden) { asked = counted; put($("resume-line"), firstLine(asked)); open("resume"); }
  if (!ask && !$("resume").hidden) closeCards();
  keepFree();
}

// The screen's controls: Back one, Next, STOP (no confirm). HOLD left every surface. The backend
// answers each with a trace line, which is what the card draws from.
const step = (delta) => invoke("step_manual", { delta }).catch(refused);
$("run-stop").onclick = () => {
  if ($("run-stop").dataset.face !== "start") return invoke("follow").catch(refused);
  if (Date.now() - faceSince < L.FACE_HOLD_MS) return; // a second STOP press, a held Enter, or a hand move under the finger: never a re-arm
  document.dispatchEvent(new CustomEvent("voxxa-listen")); // the big button is main.js's listenPress (one check for two presses)
};
new MutationObserver(() => running && render()).observe(document.body, { attributes: true, attributeFilter: ["data-rearm"] }); // the face follows a re-arm at once, not at the next poll
$("run-back").onclick = () => step(-1);
$("run-next-btn").onclick = () => step(1);
// The Resume card's answers go to the one clearer, with the slide it asked about: voxxa's count may have gone on
// since, and then the answer changes nothing. The count moves by the answer, no key is sent.
const confirm = (delta) => { closeCards(); invoke("confirm_position", { slide: asked, delta }).catch(refused); };
$("resume-yes").onclick = () => confirm(0);
$("resume-behind").onclick = () => confirm(-1);
$("resume-ahead").onclick = () => confirm(1);
// The suggestion card between items: raised by a `suggestion` event {song}, which nothing sends yet.
// Show it is the existing song jump, Not now closes it.
$("suggest-yes").onclick = () => { closeCards(); invoke("jump_to_song", { songIndex: suggested }).catch(refused); };
$("suggest-no").onclick = closeCards;
$("off-keep").onclick = closeCards;
$("off-go").onclick = () => { const yes = answerOff; answerOff = null; closeCards(); yes?.(true); };
cards.addEventListener("keydown", (e) => { if (e.key === "Escape") closeCards(); });
$("run-check").onclick = () => openHealth(songs, true);

listen("slide-advanced", (e) => { global = e.payload.slide_index; lastSang = Date.now(); s = L.applyMove(s, lastSang); render(); });
listen("machine-state", (e) => { blank = e.payload.is_blank; if (e.payload.state === "singing") lastSang = Date.now(); });
listen("trace", (e) => { if (e.payload && e.payload.kind) { s = L.applyTrace(s, e.payload, Date.now()); render(); } });
listen("suggestion", (e) => {
  suggested = e.payload.song;
  const next = songPosition(songs, songs.slice(0, suggested).reduce((n, song) => n + song.slides.length, 0));
  if (next) { put($("suggest-q"), L.suggestionLine(next)); open("suggest"); }
});
