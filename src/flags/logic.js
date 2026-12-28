// The top-right flags' list: pure, so tests/gui/flags_logic.test.mjs runs it in node.
// One flag per slot; the list is newest first, and a flag in a taken slot replaces the old one in place.
// Only a ready verdict clears itself, READY_MS after it shows.
const SLOT = { presenter_lost: "connection", presenter_back: "connection", audio_input_changed: "audio", manual: "mode", gate_verdict: "gate" };
export const READY_MS = 6000;
// The GUI's labels for the two actions; flags.js runs them.
export const ACTIONS = { listen: "Let voxxa change slides", open_check: "Open the check" };
const isReady = (flag) => flag.kind === "gate_verdict" && flag.cause === "ready";

// What the layer draws: the newest first, at most SHOWN of them (one in a small window, as at 200 %) unless the stack
// is expanded; the newest shows its detail, except in a small window, where every detail starts behind "Details".
export const SHOWN = 3;
export function view(list, { all = false, small = false } = {}) {
  const shown = list.slice(0, all ? list.length : small ? 1 : SHOWN).map((e, i) => ({ ...e, open: i === 0 && !small }));
  return { shown, more: list.length - shown.length };
}

// Why a payload is dropped, or "" when it is well formed. No length check: flags.rs owns the limits, and the GUI shows
// any well-formed text whole. An unknown cause is shown as sent.
export function malformed(flag) {
  if (!flag || !(flag.kind in SLOT)) return "unknown kind";
  if (typeof flag.text !== "string" || !flag.text) return "no text";
  if ("detail" in flag && typeof flag.detail !== "string") return "detail not a string";
  if ("action" in flag && !(flag.action in ACTIONS)) return "unknown action";
  return "";
}

export function apply(list, event, now) {
  if (event.type === "flag") {
    if (malformed(event.flag)) return list;
    const { kind, cause, text } = event.flag;
    if (list.some((e) => e.flag.kind === kind && e.flag.cause === cause && e.flag.text === text)) return list;
    const entry = { slot: SLOT[event.flag.kind], flag: event.flag, until: isReady(event.flag) ? now + READY_MS : Infinity };
    const kept = isReady(event.flag) ? list.filter((e) => e.slot !== "audio") : list; // the new check counts
    const at = kept.findIndex((e) => e.slot === entry.slot);
    return at < 0 ? [entry, ...kept] : kept.map((e, i) => (i === at ? entry : e));
  }
  if (event.type === "tick") return list.filter((e) => e.paused || e.until > now);
  if (event.type === "dismiss") return list.filter((e) => e.slot !== event.slot);
  if (["session", "rearm"].includes(event.type)) return list.filter((e) => isReady(e.flag)); // presenter_lost too, and a re-arm in place
  if (event.type === "pause") {
    const until = (e) => (event.paused || !isReady(e.flag) ? e.until : now + READY_MS); // leaving restarts the 6 s
    return list.map((e) => (e.slot === event.slot ? { ...e, paused: event.paused, until: until(e) } : e));
  }
  return list;
}
