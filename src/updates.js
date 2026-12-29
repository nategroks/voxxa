// Advanced > Settings > Updates. Runs only when the operator presses a button:
// nothing here checks at startup or on a timer. It calls voxxa's own commands; the webview has
// no updater permission. The backend refuses while voxxa is listening, before any network call.
import { version } from "../package.json"; // the one of the program: scripts/release/test_version.py
import { afterError, afterOutcome, shown, updateView } from "./updates-logic.js";

const { invoke } = window.__TAURI__.core;
const text = document.getElementById("update-text");
const actions = document.getElementById("update-actions");
let state = { state: "idle" };
// Beside the button, so that nobody has to ask for an update to see which version this is.
const own = Object.assign(document.createElement("span"), { className: "helper-sub", textContent: `voxxa ${shown(version)}` });

function render() {
  const view = updateView(state);
  text.textContent = view.text;
  text.className = `helper-sub update-${view.kind}`;
  actions.replaceChildren(...view.buttons.map(([id, label]) => {
    const b = document.createElement("button");
    b.id = id;
    b.textContent = label;
    b.className = id === "update-install" || id === "update-confirm" ? "primary-btn" : "secondary-btn";
    b.addEventListener("click", HANDLERS[id]);
    return b;
  }), own);
}

async function run(busy, cmd, args) {
  state = busy;
  render();
  try { state = afterOutcome(await invoke(cmd, args)); } catch (err) { state = afterError(err); }
  render();
}

const HANDLERS = {
  "update-check": () => run({ state: "checking" }, "check_for_update"),
  "update-install": () => { state = { ...state, state: "confirm" }; render(); },
  "update-cancel": () => { state = { ...state, state: "available" }; render(); },
  "update-confirm": () => run({ ...state, state: "installing" }, "install_update", { version: state.version }),
};

if (text && actions) render();
