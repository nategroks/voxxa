// The voxxa console and Turn off voxxa, at the foot of the Slides tab. One line in, a fixed command, its answer, one
// line in the session log: the verb and its number, never what was typed.
import "./console.css";
import { parse, plan, answer, withWaits, slowLine, lateLine, LATE, SAY } from "./logic.js";
import { stopSession, startComing, sessionUp, chooseDevice, readJsonStorage, toast } from "../main.js";
import { confirmOff, sangRecently } from "../run/run.js";
import { savedPresenter } from "../setup/firstrun.js";

const { invoke } = window.__TAURI__.core;
const $ = (id) => document.getElementById(id);
const out = $("console-out"), input = $("console-in"), mark = $("console-mark"), off = $("adv-off");
let devices = [], last = "", busy = false;

function say(text, className = "") {
  out.append(Object.assign(document.createElement("div"), { textContent: text, className }));
  while (out.childElementCount > 50) out.firstElementChild.remove();
  out.scrollTop = out.scrollHeight;
}
const log = (verb, args, outcome) => invoke("log_console", { verb, args, outcome }).catch((err) => console.error("log_console:", err));

// The two calls the window makes for others too go through its own functions, so its state follows.
const send = ({ cmd, args }) => (cmd === "stop_listening" ? stopSession() : cmd === "select_audio_device" ? chooseDevice(args.device) : invoke(cmd, args));
const call = (c) => withWaits(send(c), { mark: () => { mark.hidden = false; }, slow: () => say(slowLine(c.cmd)) })
  .catch((err) => { throw err === LATE ? lateLine(c.cmd) : err; }).finally(() => { mark.hidden = true; });
// Asked now, never the window's last poll: a Stream Deck start in that second would let a reset end the session. A start
// still on its way counts as running, so `off` ends it too.
const live = async () => { const coming = startComing(), st = await call({ cmd: "get_status" }); return { ...st, is_running: st.is_running || coming }; };

async function run(line) {
  const { verb, args, error } = parse(line);
  if (verb === "clear") out.replaceChildren(); else say(`> ${line.trim()}`);
  if (error) { say(SAY[error]); return log("unknown", "", 1); }
  const got = [];
  try {
    const st = verb === "off" && sessionUp() ? { is_running: true } : /^(reconnect|reset|off)$/.test(verb) ? await live() : {}; // an Off does not wait for what the window knows
    const s = { ...st, devices, audio: readJsonStorage("voxxa.audioDevice"), presenterForm: savedPresenter(), recentSinging: sangRecently() };
    const step = plan(verb, args, s);
    if (step.ask && !(await confirmOff())) step.refusal = (await live()).is_running ? SAY.kept : SAY.alreadyOff;
    if (step.refusal) { say(step.refusal); return log(verb, args, 1); }
    for (const c of step.calls) got.push(await call(c));
    if (verb === "audio" && !args) devices = got[0];
    if (verb === "reset" && got[1]) document.dispatchEvent(new CustomEvent("voxxa-set-refreshed", { detail: got[1] }));
    if (verb === "clear") say(SAY.empty); else answer(verb, args, got, s).forEach((text) => say(text));
    return log(verb, args, 0);
  } catch (err) {
    say(`Error: ${err}`, "console-err");
    if (verb === "reset" && got.length) say(SAY.off); // the session had ended before the set could not be read
    return log(verb, args, 2);
  }
}
// Read-only while a line runs, never disabled: a disabled input gives its focus away, and the next letter would blank the
// screen or move a slide.
async function enter() {
  if (busy || !input.value.trim()) return;
  busy = input.readOnly = $("console-run").disabled = true;
  last = input.value; input.value = "";
  await run(last).finally(() => { busy = input.readOnly = $("console-run").disabled = false; });
}
input.addEventListener("keydown", (e) => {
  if (e.key === "Enter") enter();
  else if (e.key === "ArrowUp" && !busy) input.value = last; else return;
  e.preventDefault();
});
$("console-run").onclick = () => { input.focus(); enter(); };
say(SAY.empty);

// Off, in its own row far from STOP: it asks when singing was heard in the last 5 minutes, as the switch on Simple mode does.
// The button rests once voxxa is off, so the focus it had goes to the next thing to press.
off.onclick = async () => {
  if (sangRecently() && !(await confirmOff())) return;
  await stopSession().catch((err) => toast(String(err), "error", 6000));
  if (off.disabled && [off, document.body].includes(document.activeElement)) $("listen-btn").focus();
};
