// The rehearsal card's words and its rule (src/rehearsal/): no DOM, no Tauri, so tests/gui runs it in Node. Every sentence is agreed
// word for word and stands here once.
import { gettingLine } from "../health/logic.js";
import { NOT_STARTED } from "../run/logic.js";

const SAYS = {
  listening: "Have the singers sing today's songs, in any order. I'll learn them. Your slides won't move.",
  silent: "I can't hear any singing. If they're singing, ask your sound person to check the microphones.",
  all: (n) => `All done. I know all ${n === 1 ? "of today's" : n} songs.`,
  some: (known, n) => `I know ${known} of ${n} songs. Sing the other ${n - known === 1 ? "one" : n - known}, or press “Done”.`,
  none: "I don't know today's songs well yet. Sing them, or press “Done”.",
  only: "I don't know today's song well yet. Sing it, or press “Done”.", // a set of one song
  quiet: "I didn't hear today's songs for 20 minutes, so I stopped. Everything I learned is saved.",
  noSound: "I've lost the sound. Ask your sound person to check the cable. Then press “Start rehearsal” again.",
  unsaved: "This PC may be full, so I can't save what I learned. You can still start the service.",
};
// What the second button does: "check" opens the check, and voxxa starts behind it; "start" begins a new rehearsal.
export const SECOND = { check: "Let voxxa change slides", start: "Start rehearsal" };
// How long the question that "Done" asks for missing songs stands: the lines under it are of use again, and "Done" asks again.
const ASK_MS = 30000;

// The line, the sentence about saving under it ("" without), and what each button does now. From the last `rehearsal` event: `songs`
// (a code for each: 0 voxxa knows it, 1 not heard, 2 a part of it; null before the first one), `singing`, `silent`, `saved`, `end`
// (1 somebody ended it, 2 nobody sang one of the songs, 3 no sound comes). `refused`: "sound", or the backend's own sentence.
// `asked`: ms since "Done" was pressed with songs missing, or null. `allDone`: the card said so already, and it stays with that: the
// band may sing on, and a line that changes with each singer is read aloud each time. The first that holds speaks.
export function cardOf({ songs = null, singing = false, silent = false, saved = true, end = 0, refused = null, asked = null, allDone = false }) {
  const says = (line, done = "close", second = "check") => ({ line, note: saved ? "" : SAYS.unsaved, done, second });
  if (refused && refused !== "sound") return says(NOT_STARTED + refused, "close", "start");
  if (refused || end === 3) return says(SAYS.noSound, "close", "start");
  if (end && !saved) return { ...says(SAYS.unsaved), note: "" };
  if (end) return says(SAYS.quiet, "close", "start");
  if (!songs) return says(gettingLine(0));
  const n = songs.length, known = songs.filter((code) => code === 0).length;
  if (known === n && (allDone || !singing)) return { ...says(SAYS.all(n)), allDone: true };
  if (known < n && asked !== null && asked < ASK_MS) return says(known ? SAYS.some(known, n) : n > 1 ? SAYS.none : SAYS.only);
  return says(silent ? SAYS.silent : SAYS.listening, known === n ? "close" : "ask");
}
