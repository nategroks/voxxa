// The health page's words (src/health/logic.js) against the founder's approved list (FA-110,
// 2026-12-03), word for word; the top-line rule, the Start rule and the three post-states.
// Run: node --test tests/gui/health_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { ROWS, TOP, HOLD, WATCHDOG, RUNBOOKS, TECH, REFRESH, healthState, techColour, todayLine, at, CHECK_FAILED, passLine } from "../../src/health/logic.js";

// The approved list, as the founder read it on the republished mock: row name, code, colour, sentence.
// The row's two numbers are given where a sentence carries them. Sentences marked new are the ones the
// list lacks (the V13s record lists them for him).
const APPROVED = [
  ["Sound", 0, "green", "Hearing the singers' mic loud and clear."],
  ["Sound", 1, "amber", "The mic is quiet. Ask the sound desk to turn up my feed."],
  ["Sound", 2, "amber", "There's a hum on the line. I may be late on soft starts."],
  ["Sound", 3, "red", "I can't hear the mic. Check the cable, then press Check again."],
  ["Slides app", 0, "green", "FreeShow is open and answering."],
  ["Slides app", 1, "amber", "Presenter is open. Keep it in front all service."],
  ["Slides app", 3, "red", "FreeShow isn't answering. Open it, then press Check again."],
  ["Slides app", 4, "red", "Presenter is running as administrator, so my keys can't reach it. Restart it the normal way."],
  ["Songs", 0, "green", "5 songs loaded for today.", 5],
  ["Songs", 1, "amber", "2 of 5 songs aren't rehearsed. I'll suggest on those; you move them.", 5, 2],
  ["Songs", 2, "amber", "This looks like last week's plan. Check the date in Advanced."],
  ["Songs", 3, "red", "No songs loaded yet. Load today's plan in Advanced."],
  ["Songs", 5, "amber", "1 song isn't rehearsed. I'll suggest on it; you move it."],
  ["Practice", 0, "green", "Learned yesterday.", 1],
  ["Practice", 1, "amber", "Learned 3 weeks ago, and 1 song's words changed. I'll suggest on that one.", 21, 1],
  ["HOLD test", 0, "green", "HOLD works."],
  ["HOLD test", 1, "amber", "Press HOLD once so I know it works."],
  ["HOLD test", 3, "red", "HOLD didn't come through. Use the on-screen button today and tell the tech lead."],
  ["HOLD test", 5, "grey", "Press HOLD once now."],
  ["Log", 0, "green", "I can save my log."],
  ["Log", 3, "red", "I can't save my log (disk full?). I'll still follow. Tell the tech lead."],
];
const NEW = [
  ["Slides app", 2, "amber", "FreeShow answers on the network, not just this PC. Tell the tech lead."],
  ["Songs", 0, "green", "1 song loaded for today.", 1],
  ["Practice", 1, "amber", "Learned 3 weeks ago, and 2 songs' words changed. I'll suggest on those.", 21, 2],
  ["Practice", 2, "amber", "No rehearsal on record yet. I'll suggest on every song today."],
];
// ADR-038 (V17a): the Songs row against FreeShow now, the brief's words; the singular forms are the lane's.
const SET_ROWS = [
  ["Songs", 6, "red", "I can't find 2 of your songs in FreeShow. What to do: check the title in FreeShow matches the plan.", 2],
  ["Songs", 6, "red", "I can't find 1 of your songs in FreeShow. What to do: check the title in FreeShow matches the plan.", 1],
  ["Songs", 7, "red", "FreeShow changed 3 songs since I built the set. What to do: Refresh from FreeShow.", 3],
  ["Songs", 7, "red", "FreeShow changed 1 song since I built the set. What to do: Refresh from FreeShow.", 1],
  ["Songs", 8, "red", "4 slides are longer than 3 lines, so I'd fall behind on them. What to do: run the formatter, then Refresh.", 4],
  ["Songs", 8, "red", "1 slide is longer than 3 lines, so I'd fall behind on it. What to do: run the formatter, then Refresh.", 1],
];

const row = (name) => ROWS.find((r) => r[0] === name);

test("the six rows carry the approved sentences, word for word, with their colours", () => {
  assert.deepEqual(ROWS.map((r) => r[0]), ["Sound", "Slides app", "Songs", "Practice", "HOLD test", "Log"]);
  for (const [name, code, colour, sentence, v, x] of APPROVED) {
    assert.deepEqual(row(name)[2][code](v, x), [colour, sentence], `${name} ${code}`);
  }
});

test("the sentences the list lacks are the four recorded ones, the three set rows, and no other", () => {
  for (const [name, code, colour, sentence, v, x] of [...NEW, ...SET_ROWS]) assert.deepEqual(row(name)[2][code](v, x), [colour, sentence], `${name} ${code}`);
  const codes = ROWS.map(([name, , c]) => [name, Object.keys(c).map(Number)]);
  assert.deepEqual(codes, [["Sound", [0, 1, 2, 3]], ["Slides app", [0, 1, 2, 3, 4, 9]], ["Songs", [0, 1, 2, 3, 5, 6, 7, 8]], ["Practice", [0, 1, 2]], ["HOLD test", [0, 1, 3, 5]], ["Log", [0, 3]]]);
  assert.equal(CHECK_FAILED, "I couldn't run the check. Press Check again.");
});

test("V21: the named watchdog holds, the pass line, and the presenter-mismatch Slides-app row", () => {
  // The watchdog hold by get_status reason (3 audio_gap, 4 decoder_stall, 5 slow, 6 sound_no_words): first person,
  // ends in what to do or why, no AI or shadow word; code 5 is the approved slow sentence.
  assert.deepEqual(WATCHDOG[3](4, 8), ["amber", "I've lost the sound feed. Holding slide 4 of 8 until it's back.", RUNBOOKS.watchdog]);
  assert.deepEqual(WATCHDOG[4](4, 8), ["amber", "I can't make out the singing. Holding slide 4 of 8 until I hear it clearly.", RUNBOOKS.watchdog]);
  assert.deepEqual(WATCHDOG[5](4, 8), ["amber", "I'm running slow. Holding slide 4 of 8 until I catch up.", RUNBOOKS.watchdog]);
  assert.deepEqual(WATCHDOG[6](4, 8), ["amber", "I'm hearing sound but no singing. Holding slide 4 of 8 until a song starts.", RUNBOOKS.watchdog]);
  assert.equal(WATCHDOG[5], HOLD.watchdog); // one copy of the slow sentence
  for (const code of [3, 4, 6]) assert.ok(!/\bAI\b|shadow/i.test(WATCHDOG[code](1, 2)[1]));
  // The pass line: nothing before a session, green within the threshold, red (with what to do) past it.
  assert.equal(passLine(null, 4000), null);
  assert.deepEqual(passLine(2300, 4000), ["green", "My passes take 2.3 s on this PC."]);
  assert.deepEqual(passLine(9185, 4000), ["red", "My passes take 9.2 s on this PC; I'll be late. What to do: close other apps, pick the tiny model."]);
  // The presenter-mismatch row (code 9) is red and blocks Start; the other Slides-app codes are unchanged.
  assert.deepEqual(ROWS[1][2][9](), ["red", "I'm set to type keystrokes, but you've set up FreeShow. What to do: connect FreeShow in Advanced."]);
  const m = healthState([[0, -12], [9], [0, 5], [0, 1], [0], [0, 1]]);
  assert.deepEqual([m.rows[1].colour, m.canStart, m.colour], ["red", false, "red"]);
});

test("the three set rows are red, block nothing but say what to do, and carry the Refresh link; no other row does", () => {
  assert.deepEqual(REFRESH, [6, 7, 8]);
  for (const code of REFRESH) {
    const h = healthState([[0, -12], [0, 1], [code, 2], [0, 1], [0], [0, 1]]);
    assert.deepEqual([h.rows[2].colour, h.rows[2].refresh, h.rows[2].runbook, h.canStart, h.top], ["red", true, null, true, "Not ready yet"], `code ${code}`);
    assert.ok(h.rows.filter((r) => r.refresh).length === 1);
  }
  const green = healthState([[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]]);
  assert.ok(green.rows.every((r) => !r.refresh));
  const redApp = healthState([[0, -12], [3, 0], [3, 0], [0, 1], [0], [0, 1]]);
  assert.ok(redApp.rows.every((r) => !r.refresh), "No songs loaded is not a refresh");
});

test("every red or amber line ends in the one thing to do next (a sentence, first person), and no line says AI or shadow", () => {
  for (const [name, , codes] of ROWS) {
    for (const f of Object.values(codes)) {
      const [colour, sentence] = f(5, 2);
      assert.match(sentence, /[.]$/, `${name}: ${sentence}`);
      assert.ok(!/\bAI\b|shadow|Ready for today|Ready, with a note|Not ready\.$/.test(sentence), `${name}: ${sentence}`);
      if (colour !== "green") assert.ok(sentence.split(/(?<=[.?!])\s/).length >= 2 || /^Press HOLD/.test(sentence), `${name} ${colour} has a next step: ${sentence}`);
    }
  }
});

test("the top lines and the rule: worst colour wins, grey is a note, a note may start, only a red Slides-app row blocks", () => {
  assert.deepEqual(TOP, { green: "Good to go", amber: "Good to go, with a note", red: "Not ready yet" });
  const green = healthState([[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]]);
  assert.equal(green.top, "Good to go");
  assert.deepEqual([green.colour, green.canStart, green.health], ["green", true, 1]);
  assert.deepEqual(green.rows.map((r) => r.sentence), ["Hearing the singers' mic loud and clear.", "FreeShow is open and answering.", "5 songs loaded for today.", "Learned yesterday.", "HOLD works.", "I can save my log."]);
  const note = healthState([[0, -12], [0, 1], [1, 5, 2], [1, 21, 1], [5], [0, 1]]);
  assert.deepEqual([note.top, note.colour, note.canStart, note.health], ["Good to go, with a note", "amber", true, 2]);
  const greyOnly = healthState([[0, -12], [0, 1], [0, 5], [0, 1], [5], [0, 1]]);
  assert.deepEqual([greyOnly.top, greyOnly.colour], ["Good to go, with a note", "amber"]);
  const redMic = healthState([[3, -70], [0, 1], [0, 5], [0, 1], [0], [0, 1]]);
  assert.deepEqual([redMic.top, redMic.colour, redMic.canStart, redMic.health], ["Not ready yet", "red", true, 3]);
  assert.equal(redMic.rows[0].runbook, RUNBOOKS.mic);
  const redApp = healthState([[0, -12], [3, 0], [0, 5], [0, 1], [0], [0, 1]]);
  assert.deepEqual([redApp.top, redApp.canStart], ["Not ready yet", false]);
  assert.equal(redApp.rows[1].runbook, RUNBOOKS.app);
  const amberApp = healthState([[0, -12], [1, 1], [0, 5], [0, 1], [0], [0, 1]]);
  assert.deepEqual([amberApp.canStart, amberApp.rows[1].runbook], [true, null]);
  // Practice is never red, whatever its code; an unknown code is a grey row with no words.
  for (const code of [0, 1, 2, 3, 9]) assert.notEqual(healthState([[0], [0], [0], [code, 3, 1], [0], [0]]).rows[3].colour, "red");
  assert.deepEqual(healthState([[0], [0], [0], [9], [0], [0]]).rows[3].sentence, "");
});

test("a tech lead's row counts like the backend: red makes the top red, Start stays allowed", () => {
  const six = [[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]];
  const hidden = (code) => [["remote_session", 0, 0], ["pending_reboot", 0, 0], ["vram_mib", 0, 500], ["canary_ms", 0, null], ["manifest", code, 1]];
  const red = healthState(six, hidden(3));
  assert.deepEqual([red.top, red.colour, red.canStart, red.health], ["Not ready yet", "red", true, 3]);
  assert.equal(healthState(six, hidden(1)).top, "Good to go, with a note");
  assert.equal(healthState(six, hidden(0)).top, "Good to go");
  assert.deepEqual([0, 1, 2, 3, 4].map(techColour), ["green", "amber", "amber", "red", "red"]);
  assert.deepEqual(Object.keys(TECH), ["remote_session", "pending_reboot", "vram_mib", "canary_ms", "manifest"]);
});

test("the three post-states V14 draws, word for word, with slide n of m", () => {
  assert.equal(at(3, 8), "slide 3 of 8");
  assert.equal(at(3), "slide 3");
  assert.deepEqual(HOLD.holding(3, 8), ["amber", "Holding slide 3 of 8. Press HOLD again when you want me to move."]);
  assert.deepEqual(HOLD.watchdog(3, 8), ["amber", "I'm running slow. Holding slide 3 of 8 until I catch up.", "watchdog-tripped"]);
  assert.deepEqual(HOLD.stopped(), ["red", "Stopped. You're driving for the rest of the service. I'll keep listening and logging.", "panic-pressed"]);
  assert.deepEqual(RUNBOOKS, { mic: "no-audio-device", app: "presentation-app-not-reachable", sunday: "sunday-window", watchdog: "watchdog-tripped", panic: "panic-pressed" });
});

test("the today line, both forms", () => {
  assert.equal(todayLine({ moves: 3, suggests: 2 }), "Today I'll move 3 songs and suggest on 2.");
  assert.equal(todayLine({ moves: 5, suggests: 0 }), "Today I'll move all 5 songs.");
});

test("practice age in words", () => {
  const learned = (days) => row("Practice")[2][0](days)[1];
  assert.equal(learned(0), "Learned today.");
  assert.equal(learned(1), "Learned yesterday.");
  assert.equal(learned(6), "Learned 6 days ago.");
  assert.equal(learned(21), "Learned 3 weeks ago.");
});
