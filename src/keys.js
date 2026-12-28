// voxxa's keys, once: the chips on the buttons, the Keys list on the Slides tab and the ? toast all read this.
// No DOM and no Tauri. F15 and Space do nothing, so neither is listed.

// [keys, what it does, the button it presses, the button's chip, its aria-keyshortcuts]
export const WINDOW_KEYS = [
  [["←", "P"], "Previous slide", "prev-btn", "F14 ←", "F14 ArrowLeft P"],
  [["→", "N"], "Next slide", "next-btn", "F13 →", "F13 ArrowRight N"],
  [[".", "B"], "Blank output", "blank-btn", "B", "B ."],
  [["S"], "Toggle Stage Display", "stage-btn", "S", "S"],
  [["?"], "Show this help", "help-btn", "", "?"], // the button is the key: no chip beside it
];
export const KEY_GROUPS = [
  ["This window", WINDOW_KEYS],
  ["Pedal, while voxxa is on", [[["F13"], "Next"], [["F14"], "Back"], [["F20"], "STOP"]]],
  ["Stream Deck (through voxxa)", [[[], "Next"], [[], "Back"], [[], "Blank"], [[], "Let voxxa change slides"]]],
];
export const shortcutLine = () => `Shortcuts: ${WINDOW_KEYS.map(([keys, does]) => `${keys.join(" / ")} — ${does}`).join("  ·  ")}`;
