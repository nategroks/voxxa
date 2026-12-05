// The top-right flags (T-33, API-37, spec § 8): one layer on every page of the main window, fed by the backend's `flag`
// event. A flag never takes focus and calls no window API, so FreeShow keeps the keyboard; the list rules are logic.js's.
import "./flags.css";
import { apply, view, malformed, ACTIONS } from "./logic.js";

const $ = (id) => document.getElementById(id);
const layer = document.createElement("section");
layer.id = "flags";
layer.setAttribute("aria-label", "Notices");
layer.innerHTML = '<button class="flag-more" hidden></button><span class="flag-say" role="status" aria-live="polite"></span><span class="flag-say" role="alert"></span>';
document.body.append(layer);
const [more, polite, loud] = layer.children;
const els = new Map(), opened = new Set(); // slot -> its element (a replacement changes in place); slots whose Details is open
let list = [], all = false;

// The two actions run the window's own controls: Start Listening is the button between ◀ and ▶ (Simple mode's Songs
// presses it too), and the check is Songs' check page, or the Run card's Check link while a session runs.
const running = () => $("listen-btn").classList.contains("active");
const ACT = {
  listen: () => $("listen-btn").click(),
  open_check: () => { if ($("simple").hidden) $("s-simple").click(); (running() ? $("run-check") : document.querySelector('#simple [data-mode="songs"]')).click(); },
};

function update(event) {
  const next = apply(list, event, Date.now());
  if (next.length === list.length && next.every((e, i) => e === list[i])) return;
  for (const { flag: f } of next) if (!list.some((e) => e.flag === f)) (f.kind === "presenter_lost" || (f.kind === "gate_verdict" && f.cause !== "ready") ? loud : polite).textContent = f.detail ? `${f.text} ${f.detail}` : f.text;
  list = next;
  draw();
}

function make(slot) {
  const el = document.createElement("div");
  el.dataset.slot = slot;
  el.innerHTML = `<p class="flag-text"></p><p class="flag-detail" id="flag-d-${slot}"></p><div class="flag-row"><button class="flag-more-detail" aria-controls="flag-d-${slot}"></button><button class="secondary-btn flag-act"></button><button class="flag-x" aria-label="Dismiss">×</button></div>`;
  const [details, act, x] = el.querySelector(".flag-row").children;
  details.onclick = () => { if (!opened.delete(slot)) opened.add(slot); draw(); };
  act.onclick = () => { const a = list.find((e) => e.slot === slot).flag.action; act.disabled = a === "listen"; ACT[a](); }; // until the start ends
  x.onclick = () => dismiss(el);
  const pause = () => setTimeout(() => update({ type: "pause", slot, paused: el.matches(":hover") || el.contains(document.activeElement) }));
  for (const t of ["pointerenter", "pointerleave", "focusin", "focusout"]) el.addEventListener(t, pause);
  return el;
}

// Esc or × on a focused flag moves focus to the next flag's ×, or lets it go; a flag that did not hold focus moves none.
function dismiss(el) {
  const had = el.contains(document.activeElement), next = [...layer.querySelectorAll(".flag:not(.leaving)")].find((o) => o !== el);
  update({ type: "dismiss", slot: el.dataset.slot });
  if (had && next) next.querySelector(".flag-x").focus({ preventScroll: true });
  else if (had) document.activeElement.blur();
}

function draw() {
  const small = innerWidth < 360 || innerHeight < 400, v = view(list, { all, small }); // 200 % of 420 × 600 is 210 × 300
  const keep = new Set(v.shown.map((e) => e.slot));
  for (const [slot, el] of els) if (!keep.has(slot)) { els.delete(slot); el.classList.add("leaving"); setTimeout(() => el.remove(), 250); }
  v.shown.forEach(({ slot, flag, open }, i) => {
    if (!els.has(slot)) els.set(slot, make(slot));
    const el = els.get(slot), [text, detail, row] = el.children, [details, act] = row.children, shown = open || opened.has(slot);
    const at = i ? els.get(v.shown[i - 1].slot).nextElementSibling : layer.firstElementChild;
    if (at !== el) layer.insertBefore(el, at);
    el.className = `flag flag-${flag.kind}`;
    el.dataset.cause = flag.cause || "";
    text.textContent = flag.text;
    detail.textContent = flag.detail || "";
    detail.hidden = !flag.detail || !shown;
    details.hidden = !flag.detail || open;
    details.textContent = shown ? "Less" : "Details";
    details.setAttribute("aria-expanded", String(shown));
    act.hidden = !flag.action;
    act.textContent = ACTIONS[flag.action] || "";
  });
  more.hidden = !v.more && !(all && view(list, { small }).more);
  more.textContent = all ? "Show fewer" : `+${v.more} more`;
  more.setAttribute("aria-expanded", String(all));
  place();
}

// The layer's top: 8 px under the visible page's anchor (the tab bar; Set-up adds its own), or 8 px from the top.
function place() {
  const a = [...document.querySelectorAll("[data-flag-anchor]")].find((el) => el.getClientRects().length);
  layer.style.top = `${(a ? a.getBoundingClientRect().bottom : 0) + 8}px`;
}

more.onclick = () => { all = !all; draw(); };
layer.addEventListener("keydown", (e) => { const el = e.target.closest(".flag"); if (e.key === "Escape" && el) { e.stopPropagation(); dismiss(el); } });
// A refused start ends in the window's refused toast and a status badge write (main.js setListeningState): press again.
new MutationObserver(() => { for (const b of layer.querySelectorAll(".flag-act")) b.disabled = false; }).observe($("status-badge"), { attributes: true, attributeFilter: ["class"] });
addEventListener("resize", draw);
setInterval(() => { update({ type: "tick" }); place(); }, 500);
window.__TAURI__.event.listen("flag", (e) => {
  const why = malformed(e.payload);
  if (why) console.warn(`flag dropped (${why}):`, e.payload && e.payload.kind);
  else update({ type: "flag", flag: e.payload });
});

// A session starts (Simple mode's status poll sees is_running turn true): presenter_back, manual, audio and a verdict
// that is not ready clear.
export const sessionStarted = () => update({ type: "session" });
