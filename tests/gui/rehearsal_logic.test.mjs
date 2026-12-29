// The rehearsal card (src/rehearsal/logic.js): what it says in each state, word for word, and what its two buttons do then.
// Run: node --test tests/gui/rehearsal_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { cardOf } from "../../src/rehearsal/logic.js";

// The agreed list.
const LINE = "Have the singers sing today's songs, in any order. I'll learn them. Your slides won't move.";
const SILENT = "I can't hear any singing. If they're singing, ask your sound person to check the microphones.";
const QUIET = "I didn't hear today's songs for 20 minutes, so I stopped. Everything I learned is saved.";
const MIC = "I've lost the sound. Ask your sound person to check the cable. Then press “Start rehearsal” again.";
const NO_SAVE = "This PC may be full, so I can't save what I learned. You can still start the service.";
const STARTING = "I'm getting ready. One moment.";
const NO_MIC = "I can't find the microphone you chose. Check its cable to this PC, then try again."; // the backend's own sentence

// A song's codes: 0 voxxa knows it, 1 not heard yet, 2 a part of it.
const hears = (over = {}) => ({ songs: [0, 1, 2], singing: false, silent: false, saved: true, ...over });
// The line, whether the sentence about saving stands under it, and what the two buttons do.
const card = (state) => {
  const { line, note, done, second } = cardOf(state);
  assert.ok(["", NO_SAVE].includes(note), note);
  return [line, note !== "", done, second];
};

test("the card starts, listens, hears nobody, and knows every song", () => {
  assert.deepEqual(card({}), [STARTING, false, "close", "check"]);
  assert.deepEqual(card(hears()), [LINE, false, "ask", "check"]);
  assert.deepEqual(card(hears({ singing: true })), [LINE, false, "ask", "check"]);
  assert.deepEqual(card(hears({ silent: true })), [SILENT, false, "ask", "check"]);
  assert.deepEqual(card(hears({ songs: [0, 0, 0] })), ["All done. I know all 3 songs.", false, "close", "check"]);
  assert.deepEqual(card(hears({ songs: [0] })), ["All done. I know all of today's songs.", false, "close", "check"]);
});

test("while the last song is still sung the card does not say that all is done, and Done closes it all the same", () => {
  assert.deepEqual(card(hears({ songs: [0, 0], singing: true })), [LINE, false, "close", "check"]);
});

test("once it said that all is done it stays with that, whoever sings on", () => {
  const over = { songs: [0, 0], allDone: true };
  for (const singing of [true, false]) assert.deepEqual(card(hears({ ...over, singing })), ["All done. I know all 2 songs.", false, "close", "check"]);
  assert.equal(cardOf(hears({ songs: [0, 0] })).allDone, true, "it tells that it was said");
  assert.ok(!cardOf(hears({ songs: [0, 0], singing: true })).allDone && !cardOf(hears()).allDone);
  assert.equal(cardOf(hears({ ...over, end: 3 })).line, MIC, "its end speaks first");
});

test("Done with a song missing says how many, and closes the next time", () => {
  const asked = (songs, over = {}) => card(hears({ songs, asked: 500, ...over }));
  const says = (line) => [line, false, "close", "check"];
  assert.deepEqual(asked([1, 0, 2, 1, 1]), says("I know 1 of 5 songs. Sing the other 4, or press “Done”."));
  assert.deepEqual(asked([0, 0, 0, 2, 0]), says("I know 4 of 5 songs. Sing the other one, or press “Done”."));
  assert.deepEqual(asked([1, 2, 1, 1, 1]), says("I don't know today's songs well yet. Sing them, or press “Done”."));
  assert.deepEqual(asked([2]), says("I don't know today's song well yet. Sing it, or press “Done”."));
  assert.deepEqual(asked([1, 0], { singing: true }), says("I know 1 of 2 songs. Sing the other one, or press “Done”."));
  assert.deepEqual(asked([0, 0], { singing: true }), says(LINE)); // the missing one came in while the question stood
  assert.deepEqual(asked([0, 0]), says("All done. I know all 2 songs."));
});

test("the question is forgotten after 30 seconds, and until then it stands above the silence", () => {
  const at = (asked, silent) => card(hears({ songs: [1, 0], asked, silent }));
  const ASK = "I know 1 of 2 songs. Sing the other one, or press “Done”.";
  assert.deepEqual([at(29000, false), at(29000, true)], [[ASK, false, "close", "check"], [ASK, false, "close", "check"]]);
  assert.deepEqual([at(31000, false), at(31000, true)], [[LINE, false, "ask", "check"], [SILENT, false, "ask", "check"]]);
  assert.deepEqual(at(null, true), [SILENT, false, "ask", "check"]);
});

test("the rehearsal is over: by itself, without sound, or refused", () => {
  assert.deepEqual(card(hears({ end: 2 })), [QUIET, false, "close", "start"]);
  assert.deepEqual(card(hears({ end: 3 })), [MIC, false, "close", "start"]);
  assert.deepEqual(card({ refused: "sound" }), [MIC, false, "close", "start"]);
  assert.deepEqual(card({ refused: NO_MIC }), [`I couldn't start. ${NO_MIC}`, false, "close", "start"]);
  for (const over of [{ asked: 500 }, { silent: true }, { songs: [0, 0] }]) assert.equal(cardOf(hears({ end: 3, ...over })).line, MIC, "its end speaks first");
});

test("a song that is not saved: under the line, or the line itself once it is over", () => {
  const unsaved = (over) => card(hears({ saved: false, ...over }));
  assert.deepEqual(unsaved(), [LINE, true, "ask", "check"]);
  assert.deepEqual(unsaved({ silent: true }), [SILENT, true, "ask", "check"]);
  assert.deepEqual(unsaved({ songs: [0, 0] }), ["All done. I know all 2 songs.", true, "close", "check"]);
  assert.deepEqual(unsaved({ songs: [0, 1], asked: 500 }), ["I know 1 of 2 songs. Sing the other one, or press “Done”.", true, "close", "check"]);
  assert.deepEqual(unsaved({ end: 3 }), [MIC, true, "close", "start"]);
  for (const end of [1, 2]) assert.deepEqual(unsaved({ end }), [NO_SAVE, false, "close", "check"], "never that everything is saved");
  assert.deepEqual(card({ end: 1, saved: false }), [NO_SAVE, false, "close", "check"]); // ended before it heard anything: no folder
});
