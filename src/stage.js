// Stage Display companion: the worship leader's window. It listens to the same
// Tauri events as the main control window and renders a leader-facing view
// (big current slide, next slide preview, state + blank indicator) and the
// three-state strip: "▶ voxxa changes slides", "‖ voxxa is waiting", "✋ You're in charge".
// No heard words: nothing here listens to the transcription
// event. The stage window has its own webview process; it doesn't
// share JS state with the main window.
import { STRIP } from "./run/logic.js";

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const stateEl = document.getElementById("stage-state");
const blankPill = document.getElementById("stage-blank-pill");
const songEl = document.getElementById("stage-song");
const currentText = document.getElementById("stage-current-text");
const nextText = document.getElementById("stage-next-text");
const counterEl = document.getElementById("stage-counter");
const progressFill = document.getElementById("stage-progress-fill");
const strip = document.getElementById("stage-strip"), chip = document.getElementById("stage-chip"), stripPos = document.getElementById("stage-pos");

let totalSlides = 0, traced = 0;
// The strip's inputs, numbers only: following 0, 1 holding, 2 stopped (get_status; the operator trace), the
// watchdog's own hold (its trace), the uncertain position (get_status, cleared by the operator's move) and whether
// Songs is on (get_status: Off is "You're driving"; so is the page before its first answer).
const f = { following: 0, watchdog: false, uncertain: false, running: false, heardVoice: true };

function applyState(state, isBlank) {
  // Before any voice is heard (heardVoice false, from get_status), every held state says
  // so, singing included: the slide stays up and nothing is followed.
  const held = "Holding (no signal)";
  const label = {
    listening: "Listening",
    singing: f.heardVoice ? "Following" : held,
    inter_verse_silence: held,
    blank_hold: f.heardVoice ? "Holding (interpreting signal)" : held,
  }[state] || "Listening";
  stateEl.textContent = label;
  stateEl.dataset.state = state || "listening";
  blankPill.hidden = !isBlank;
}

// One state at a time; a change is instant (the constant tier). Manual (a session runs, STOP or a hand move)
// has its own words; Off and an uncertain position keep "driving".
function applyStrip() {
  const state = !f.running ? "driving" : f.following === 2 ? "manual" : f.uncertain ? "driving" : f.following === 1 || f.watchdog ? "holding" : "following";
  strip.dataset.state = state;
  chip.textContent = STRIP[state];
}

async function setupListeners() {
  await listen("slide-advanced", (event) => {
    const { slide_index, total_slides, slide_text, next_slide_text, song_title } =
      event.payload;
    currentText.textContent = slide_text || "—";
    nextText.textContent = next_slide_text || "(End of song)";
    songEl.textContent = song_title || "—";
    totalSlides = total_slides;
    counterEl.textContent = `${slide_index + 1} / ${total_slides}`;
    stripPos.textContent = `${song_title || "—"} · ${slide_index + 1} of ${total_slides}`;
    const pct = total_slides > 1 ? (slide_index / (total_slides - 1)) * 100 : 100;
    progressFill.style.width = `${pct}%`;
  });

  await listen("machine-state", (event) => {
    applyState(event.payload.state, event.payload.is_blank);
  });

  // The operator and watchdog trace lines, with the codes src/run/logic.js reads: 3 STOP, 4 re-arm, 7 and up the
  // operator's own move or confirm (1 and 2 are not used any more); watchdog action 1 hold, 0 clear.
  await listen("trace", (event) => {
    const t = event.payload || {}, c = t.kind_code; traced = Date.now();
    if (t.kind === "operator") { f.following = c === 3 ? 2 : c === 4 ? 0 : f.following; if (c >= 7) f.uncertain = false; }
    if (t.kind === "watchdog") f.watchdog = t.action === 1;
    applyStrip();
  });
}

async function initFromStatus() {
  try {
    const status = await invoke("get_status");
    f.heardVoice = status.heard_voice !== false; // before applyState, so the blank-hold chip reads right
    if (status.machine_state) applyState(status.machine_state, status.is_blank ?? true);
    if (status.song_title) songEl.textContent = status.song_title;
    if (status.total_slides > 0 && status.current_slide != null) {
      totalSlides = status.total_slides;
      counterEl.textContent = `${status.current_slide + 1} / ${status.total_slides}`;
    }
    Object.assign(f, { following: status.following || 0, uncertain: !!status.position_uncertain, running: !!status.is_running, watchdog: f.watchdog && status.following === 1 });
    applyStrip();
  } catch (err) {
    console.error("status:", err);
  }
}

setupListeners();
initFromStatus();
// get_status every second, as Simple mode polls it: an uncertain position and Off reach the strip with no event of
// their own; a trace under 1.5 s old wins over a poll that may have left before it.
setInterval(() => Date.now() - traced > 1500 && initFromStatus(), 1000);
