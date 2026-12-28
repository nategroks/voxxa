// The top-right flags: one layer on every page of the main window, fed by the backend's `flag`
// event. A flag never takes focus and calls no window API, so FreeShow keeps the keyboard; the list rules are logic.js's.
import "./flags.css";
import { apply, view, malformed, ACTIONS } from "./logic.js";

const $ = (id) => document.getElementById(id);
const layer = document.createElement("section");
layer.id = "flags";
layer.setAttribute("aria-label", "Notices");
layer.tabIndex = -1; // the open stack scrolls, and a scroller is a Tab stop of its own in Chromium; its buttons are the stops
layer.innerHTML = '<button class="modal-close flag-close" aria-label="Close the notices" hidden>×</button><button class="flag-more" aria-expanded="false" hidden></button><span class="flag-say" role="status" aria-live="polite"></span><span class="flag-say" role="alert"></span>';
document.body.append(layer);
const [shut, more, polite, loud] = layer.children;
const els = new Map(), opened = new Set(); // slot -> its element (a replacement changes in place); slots whose Details is open
let list = [], all = false, extra = 0, before = null, lost = null, mine = false, frame = 0; // `before`: where focus was when it entered the flags

// The two actions run the window's own paths, never a click on a control: the big button is main.js's
// (`voxxa-listen`: Off, the check page; Manual, the re-arm without it), and Open the check is the check page on the page
// in front (`voxxa-open-check`). The big button does nothing while voxxa follows: main.js reads that from the backend.
const ACT = {
  listen: () => document.dispatchEvent(new CustomEvent("voxxa-listen")),
  open_check: () => document.dispatchEvent(new CustomEvent("voxxa-open-check")),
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
  const [details, act] = el.querySelector(".flag-row").children, now = () => list.find((e) => e.slot === slot)?.flag;
  details.onclick = () => { if (!opened.delete(slot)) opened.add(slot); draw(); };
  // A pointer press acts on the flag it went down on: a replacement in the slot before the click ends it (a keyboard
  // press, event.detail 0, has no such gap). aria-disabled, not disabled, until the start ends: a disabled button drops
  // its focus. The big button only ever starts: while voxxa follows, a press does nothing.
  const press = (b, go) => { let on = null; b.onpointerdown = () => { on = now(); }; b.onclick = (e) => { const was = e.detail ? on : null; if (!was || was === now()) go(); }; };
  press(act, () => { const a = now()?.action; if (!a || act.getAttribute("aria-disabled") === "true") return; if (a === "listen") act.setAttribute("aria-disabled", "true"); ACT[a](); });
  press(el.querySelector(".flag-x"), () => dismiss(slot));
  // Hovered, or focused while the window has focus, holds a ready verdict; the window losing focus lets it go.
  el.pause = () => setTimeout(() => update({ type: "pause", slot, paused: el.matches(":hover") || (el.contains(document.activeElement) && document.hasFocus()) }));
  for (const t of ["pointerenter", "pointerleave", "focusin", "focusout"]) el.addEventListener(t, el.pause);
  return el;
}

// Only the operator's own act moves focus, and only while the window has focus; never to an anchor. A
// dismissed flag that held it hands it to the next shown flag's ×, else the one before it; any other clear (a session,
// the 6 s, a flag pushed out of the view) and a dismiss with no flag left drop it to body. A replacement keeps it, and
// a focused flag folded under "+N more" loses it as any hidden control does.
const give = (to) => { if (to && document.hasFocus()) to.focus({ preventScroll: true }); else if (layer.contains(document.activeElement)) document.activeElement.blur(); };
const dismiss = (slot) => { mine = true; update({ type: "dismiss", slot }); mine = false; }; // × or Esc: the operator's
function refocus(was, old) {
  const k = old.indexOf(was), stay = (o) => o.isConnected && !o.classList.contains("leaving") && !o.hidden;
  const next = [...old.slice(k + 1), ...old.slice(0, k).reverse()].find(stay);
  give(next && next.querySelector(".flag-x"));
}

function draw() {
  if (!list.length) all = false;
  const small = innerWidth < 360 || innerHeight < 400, v = view(list, { all, small }); // 200 % of 420 × 600 is 210 × 300
  const keep = new Set(v.shown.map((e) => e.slot)), old = [...layer.querySelectorAll(".flag:not(.leaving)")];
  const was = layer.contains(document.activeElement) && document.activeElement.closest(".flag");
  // A leaving flag fades where it stood for 250 ms, out of the column (flags.css: no room, no press).
  for (const [slot, el] of els) if (!keep.has(slot)) { els.delete(slot); el.style.top = `${el.offsetTop}px`; el.style.width = `${el.offsetWidth}px`; el.classList.add("leaving"); setTimeout(() => el.remove(), 250); }
  v.shown.forEach(({ slot, flag, open }, i) => {
    if (!els.has(slot)) els.set(slot, make(slot));
    const el = els.get(slot), [head, detail, row] = el.children, text = head.firstElementChild, [details, act] = row.children, shown = open || opened.has(slot);
    const at = i ? els.get(v.shown[i - 1].slot).nextElementSibling : shut.nextElementSibling;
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
  extra = v.more;
  layer.classList.toggle("open", all);
  shut.hidden = !all;
  if (was && was.classList.contains("leaving")) { if (mine) lost = { was, old }; else give(null); }
  schedule();
}

// Where the layer goes, read once a frame. Closed, it never covers a control row (`data-flag-floor`) and never scrolls:
// the flags start 8 px under the visible page's lowest anchor (`data-flag-anchor`: the tab bar, the Slides page's set
// line and song chips, Simple mode's switch) and as many as fit before the first row under it show, the rest under
// "+N more". When not one whole flag fits there, they fold into one 44 px bar, "N notices · Show", in the first gap
// that holds it: under the anchor, else under the rows. Where no gap holds it, the bar waits for a scroll. Open (the
// operator pressed Show or "+N more"), the whole stack runs from under the anchor to the window's bottom, over the page.
function schedule() { if (!frame) frame = requestAnimationFrame(place); }
function place() {
  frame = 0;
  const fs = [...layer.querySelectorAll(".flag:not(.leaving)")];
  for (const el of fs) el.hidden = false;
  const box = (el) => el.getBoundingClientRect();
  const top = Math.max(8, ...[...document.querySelectorAll("[data-flag-anchor]")].filter((el) => el.getClientRects().length).map((el) => box(el).bottom + 8));
  let at = top, k = fs.length;
  if (!all) {
    const hs = fs.map((el) => el.offsetHeight + 6), rows = [...document.querySelectorAll("[data-flag-floor]")].map(box).filter((f) => f.height && f.bottom > top).sort((p, q) => p.top - q.top);
    const room = Math.min(innerHeight, ...rows.slice(0, 1).map((f) => f.top)) - 8 - top; // between the anchor and the first row
    for (k = 0; k < hs.length && hs.slice(0, k + 1).reduce((s, h) => s + h, 0) + (k + 1 < hs.length || extra ? 50 : 0) <= room + 6;) k += 1;
    let bar = -1; // the first gap that holds the bar: under the anchor, else under a row
    for (const f of [...rows, { top: innerHeight, bottom: innerHeight }]) { if (bar < 0 && Math.min(f.top, innerHeight) - 8 - at >= 44) bar = at; at = Math.max(at, f.bottom + 8); }
    at = k || bar < 0 ? top : bar;
    fs.forEach((el, i) => { el.hidden = i >= k; });
    more.hidden = (k === fs.length && !extra) || (!k && bar < 0);
    more.textContent = k ? `+${list.length - k} more` : `${list.length} notice${list.length === 1 ? "" : "s"} · Show`;
  } else more.hidden = true;
  layer.style.top = `${at}px`;
  layer.style.maxHeight = all ? `${innerHeight - top - 8}px` : "";
  if (lost) refocus(lost.was, lost.old);
  lost = null;
}

// Closing the open stack hands focus back to the control it came from (`before` is always outside the flags), when that
// is still in view and no anchor; else to body.
const close = () => { all = false; draw(); give(before && !before.closest("[data-flag-anchor]") && before.checkVisibility() ? before : null); };
more.onclick = () => { all = true; draw(); give(shut); };
shut.onclick = close;
layer.addEventListener("focusin", (e) => { if (!layer.contains(e.relatedTarget)) before = e.relatedTarget; });
// Esc closes the open stack; on a flag in the closed layer it dismisses that flag.
layer.addEventListener("keydown", (e) => { const el = e.target.closest(".flag"); if (e.key !== "Escape" || !(all || el)) return; e.stopPropagation(); if (all) close(); else dismiss(el.dataset.slot); });
// Every press of the big button ends in a status badge write (main.js showState, refused or not): press again.
new MutationObserver(() => { for (const b of layer.querySelectorAll(".flag-act")) b.removeAttribute("aria-disabled"); }).observe($("status-badge"), { attributes: true, attributeFilter: ["class"] });
addEventListener("resize", draw);
addEventListener("blur", () => { for (const el of els.values()) el.pause(); }); // the window losing focus lets a ready verdict go
addEventListener("scroll", schedule, { capture: true, passive: true }); // a page that scrolls moves its anchor and its rows
setInterval(() => { update({ type: "tick" }); schedule(); }, 500);
window.__TAURI__.event.listen("flag", (e) => {
  const why = malformed(e.payload);
  if (why) console.warn(`flag dropped (${why}):`, e.payload && e.payload.kind);
  else update({ type: "flag", flag: e.payload });
});

// A session starts: every flag but a ready verdict clears, presenter_lost included (voxxa follows again,
// and the new session's probe flags an app still lost). The probe sends `session-started` itself before its first ask,
// so the clear never drops a flag it raised; a status poll could see the session only after that flag.
window.__TAURI__.event.listen("session-started", () => update({ type: "session" }));
// A re-arm in place from Manual (Simple mode's poll sees `following` leave 2 in the same session): the
// kinds a session start clears go too, so a `manual` flag is not left up while voxxa follows.
export const rearmed = () => update({ type: "rearm" });
