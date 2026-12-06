// The top-right flags (T-33, API-37, spec § 8): one layer on every page of the main window, fed by the backend's `flag`
// event. A flag never takes focus and calls no window API, so FreeShow keeps the keyboard; the list rules are logic.js's.
import "./flags.css";
import { apply, view, malformed, ACTIONS } from "./logic.js";

const $ = (id) => document.getElementById(id);
const layer = document.createElement("section");
layer.id = "flags";
layer.setAttribute("aria-label", "Notices");
layer.tabIndex = -1; // a scrolling layer is a Tab stop of its own in Chromium; its flags' buttons are the stops
layer.innerHTML = '<button class="flag-more" hidden></button><span class="flag-say" role="status" aria-live="polite"></span><span class="flag-say" role="alert"></span>';
document.body.append(layer);
const [more, polite, loud] = layer.children;
const els = new Map(), opened = new Set(); // slot -> its element (a replacement changes in place); slots whose Details is open
let list = [], all = false, before = null; // `before`: where focus was when it entered the flags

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
  el.innerHTML = `<div class="flag-head"><p class="flag-text"></p><button class="modal-close flag-x" aria-label="Dismiss">×</button></div><p class="flag-detail" id="flag-d-${slot}"></p><div class="flag-row"><button class="link-btn flag-more-detail" aria-controls="flag-d-${slot}"></button><button class="secondary-btn flag-act"></button></div>`;
  const [details, act] = el.querySelector(".flag-row").children;
  details.onclick = () => { if (!opened.delete(slot)) opened.add(slot); draw(); };
  // aria-disabled, not disabled, until the start ends: a disabled button drops the focus it holds.
  act.onclick = () => { if (act.getAttribute("aria-disabled") === "true") return; const a = list.find((e) => e.slot === slot).flag.action; if (a === "listen") act.setAttribute("aria-disabled", "true"); ACT[a](); };
  el.querySelector(".flag-x").onclick = () => update({ type: "dismiss", slot });
  const pause = () => setTimeout(() => update({ type: "pause", slot, paused: el.matches(":hover") || el.contains(document.activeElement) }));
  for (const t of ["pointerenter", "pointerleave", "focusin", "focusout"]) el.addEventListener(t, pause);
  return el;
}

// A flag that holds focus and leaves (dismissed, pushed into "+N more", cleared by a session or expired) hands focus to
// the next shown flag's ×, else the one before it, else back to where focus was before the flags, else the anchor.
function refocus(was, old) {
  const k = old.indexOf(was), stay = (o) => o.isConnected && !o.classList.contains("leaving");
  const next = [...old.slice(k + 1), ...old.slice(0, k).reverse()].find(stay);
  const back = before && before.isConnected && before.checkVisibility() ? before : [...document.querySelectorAll("[data-flag-anchor] button")].find((b) => b.checkVisibility());
  const to = next ? next.querySelector(".flag-x") : back;
  if (to) to.focus({ preventScroll: true });
}

function draw() {
  const small = innerWidth < 360 || innerHeight < 400, v = view(list, { all, small }); // 200 % of 420 × 600 is 210 × 300
  const keep = new Set(v.shown.map((e) => e.slot)), old = [...layer.querySelectorAll(".flag:not(.leaving)")];
  const was = layer.contains(document.activeElement) && document.activeElement.closest(".flag");
  for (const [slot, el] of els) if (!keep.has(slot)) { els.delete(slot); el.classList.add("leaving"); setTimeout(() => el.remove(), 250); }
  v.shown.forEach(({ slot, flag, open }, i) => {
    if (!els.has(slot)) els.set(slot, make(slot));
    const el = els.get(slot), [head, detail, row] = el.children, text = head.firstElementChild, [details, act] = row.children, shown = open || opened.has(slot);
    const at = i ? els.get(v.shown[i - 1].slot).nextElementSibling : layer.firstElementChild;
    if (at !== el) layer.insertBefore(el, at);
    el.className = `flag flag-${flag.kind.replaceAll("_", "-")}`;
    el.dataset.cause = flag.cause || "";
    text.textContent = flag.text;
    detail.textContent = flag.detail || "";
    detail.hidden = !flag.detail || !shown;
    details.hidden = !flag.detail || open;
    details.textContent = shown ? "Less" : "Details";
    details.setAttribute("aria-expanded", String(shown));
    act.hidden = !flag.action;
    act.textContent = ACTIONS[flag.action] || "";
    row.hidden = details.hidden && act.hidden;
  });
  more.hidden = !v.more && !(all && view(list, { small }).more);
  more.textContent = all ? "Show fewer" : `+${v.more} more`;
  more.setAttribute("aria-expanded", String(all));
  if (was && was.classList.contains("leaving")) refocus(was, old);
  place();
}

// The layer runs from 8 px under the visible page's anchor (the tab bar or Simple mode's switch) down to 8 px above the
// first control row under it (`data-flag-floor`) or the window's bottom, and scrolls inside when the flags need more.
function place() {
  const a = [...document.querySelectorAll("[data-flag-anchor]")].find((el) => el.getClientRects().length);
  const top = Math.max(8, (a ? a.getBoundingClientRect().bottom : 0) + 8);
  const floors = [...document.querySelectorAll("[data-flag-floor]")].map((el) => el.getBoundingClientRect()).filter((r) => r.height && r.bottom > top);
  const end = Math.min(innerHeight, ...floors.map((r) => r.top)) - 8;
  layer.style.top = `${top}px`;
  layer.style.maxHeight = `${Math.max(0, end - top)}px`;
}

more.onclick = () => { all = !all; draw(); };
layer.addEventListener("focusin", (e) => { if (!layer.contains(e.relatedTarget)) before = e.relatedTarget; });
layer.addEventListener("keydown", (e) => { const el = e.target.closest(".flag"); if (e.key === "Escape" && el) { e.stopPropagation(); update({ type: "dismiss", slot: el.dataset.slot }); } });
// A refused start ends in the window's refused toast and a status badge write (main.js setListeningState): press again.
new MutationObserver(() => { for (const b of layer.querySelectorAll(".flag-act")) b.removeAttribute("aria-disabled"); }).observe($("status-badge"), { attributes: true, attributeFilter: ["class"] });
addEventListener("resize", draw);
addEventListener("scroll", place, { capture: true, passive: true }); // a page that scrolls moves its anchor and its rows
setInterval(() => { update({ type: "tick" }); place(); }, 500);
window.__TAURI__.event.listen("flag", (e) => {
  const why = malformed(e.payload);
  if (why) console.warn(`flag dropped (${why}):`, e.payload && e.payload.kind);
  else update({ type: "flag", flag: e.payload });
});

// A session starts (Simple mode's status poll sees is_running turn true): presenter_back, manual, audio and a verdict
// that is not ready clear.
export const sessionStarted = () => update({ type: "session" });
