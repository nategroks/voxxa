// The voxxa console's fixed commands. No DOM and no Tauri: a typed line becomes a verb and a checked argument,
// then a list of commands that exist already. Nothing typed becomes a command's name, and nothing heard is ever printed.
import { appName, badgeWord, needsSecret } from "../simple/logic.js";

export const SAY = {
  empty: "Type help for the list of commands.",
  unknown: "Unknown command. Type help for the list.",
  long: "That line is too long.",
  following: "voxxa is following. Press STOP first.",
  range: "That input is not in the list. Type audio to see them.",
  noInput: "No audio input found. Plug one in, then type audio.",
  noApp: "No presentation app is saved. Choose one in Settings, then press Connect.",
  secret: "That app needs its password. Open Settings and press Connect.",
  alreadyOff: "voxxa is already off.",
  kept: "Kept on.",
  reset: "Reset. Press “Let voxxa change slides” when you're ready.",
  off: "Off. Press “Let voxxa change slides” to start again.",
};

const HELP = [
  ["help", "lists these commands"],
  ["status", "shows what voxxa is doing now"],
  ["audio", "lists the audio inputs"],
  ["audio <n>", "selects input n from that list"],
  ["reconnect", "connects to the saved app again"],
  ["reset", "ends the session, rereads the set"],
  ["off", "turns voxxa off"],
  ["clear", "clears this box"],
];
export const helpLines = () => HELP.map(([verb, does]) => verb.padEnd(11) + does);
const VERBS = new Set(HELP.map(([verb]) => verb.split(" ")[0]));

// A line -> { verb, args } or { error }. The one argument there is, audio's, is up to three digits.
export function parse(line) {
  if (line.length > 80) return { error: "long" };
  const [verb = "", args = "", more] = line.trim().toLowerCase().split(/\s+/);
  if (!VERBS.has(verb) || more || (args && !(verb === "audio" && /^\d{1,3}$/.test(args)))) return { error: "unknown" };
  return { verb, args };
}

const refuse = (refusal) => ({ calls: [], refusal });
// The calls a verb makes, in order, or why it makes none. `s`: get_status's fields, the last `audio` list, the saved app's
// form and whether singing was just heard. STOP first (Manual), then an app or a set may change under the session.
export function plan(verb, args, s) {
  const following = s.is_running && s.following !== 2, form = s.presenterForm || {};
  switch (verb) {
    case "status": return { calls: [{ cmd: "get_status" }, { cmd: "get_presenter_info" }, { cmd: "get_http_api_status" }] };
    case "audio": {
      if (!args) return { calls: [{ cmd: "list_audio_devices" }] };
      const device = (s.devices || [])[args - 1];
      return device ? { calls: [{ cmd: "select_audio_device", args: { device } }] } : refuse(SAY.range);
    }
    case "reconnect": // connect_presenter swaps the app itself and keeps the old one when the new one fails
      if (following) return refuse(SAY.following);
      if (!form.kind) return refuse(SAY.noApp);
      return needsSecret(form) ? refuse(SAY.secret) : { calls: [{ cmd: "connect_presenter", args: { args: form } }] };
    case "reset":
      if (following) return refuse(SAY.following);
      return { calls: [{ cmd: "stop_listening" }, ...(form.kind === "free_show" ? [{ cmd: "refresh_set_from_freeshow" }] : [])] };
    case "off": return s.is_running ? { calls: [{ cmd: "stop_listening" }], ask: !!s.recentSinging } : refuse(SAY.alreadyOff);
    default: return { calls: [] }; // help and clear
  }
}

// What a verb prints from its calls' answers, one fact a line. `s`: the selected input and the last list.
export function answer(verb, args, got, s) {
  if (verb === "help") return helpLines();
  if (verb === "audio" && args) return [`Selected ${s.devices[args - 1]}. It takes effect the next time voxxa starts listening.`];
  if (verb === "audio") return got[0].length ? got[0].map((name, i) => `${i + 1}  ${name}${name === s.audio ? " (selected)" : ""}`) : [SAY.noInput];
  if (verb === "reconnect") return [`Connected to ${appName(got[0])}.`];
  if (verb !== "status") return [SAY[verb]];
  const [st, app, api] = got, total = st.total_slides, at = st.current_slide; // counted from 0; null until a song is caught
  return [`State: ${badgeWord(st)}`,
    !total ? "No songs loaded" : at == null ? `No song caught yet, ${total} slides loaded` : `Slide ${at + 1} of ${total}`,
    `App: ${appName(app)}, ${app.connected ? "connected" : "not connected"}`, `Audio: ${s.audio || "Windows default"}`,
    `Model: ${st.model_loaded ? "loaded" : "not loaded"}`, `Stream Deck API: ${api.running ? `on, port ${api.port}` : "off"}`];
}

// The waits: a mark at 300 ms, what is slow at 10 s, a stop at 30 s. A refusal comes through as it is.
export const LATE = Symbol("late");
export function withWaits(work, { mark, slow }) {
  let late;
  const limit = new Promise((_, reject) => { late = setTimeout(reject, 30000, LATE); });
  const timers = [late, setTimeout(mark, 300), setTimeout(slow, 10000)];
  return Promise.race([work, limit]).finally(() => timers.forEach(clearTimeout));
}
const WHO = {
  list_audio_devices: ["Windows", "Unplug the input, plug it in again, then type audio."],
  select_audio_device: ["The audio input", "Unplug it, plug it in again, then type audio."],
  connect_presenter: ["The presentation app", "Check that it is open, then type reconnect."],
  refresh_set_from_freeshow: ["FreeShow", "Check that it is open, then type reset."],
};
const who = (cmd) => WHO[cmd] || ["voxxa", "Close voxxa and open it again."];
export const slowLine = (cmd) => `${who(cmd)[0]} is slow to answer. Still waiting.`;
export const lateLine = (cmd) => `${who(cmd)[0]} didn't answer in 30 seconds. ${who(cmd)[1]}`;
