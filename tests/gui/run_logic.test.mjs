// The Run card's words (src/run/logic.js) against the agreed list, word for word;
// the badge rule, the hysteresis, the trace codes and the part labels. What the big word and the
// line under it say of each state, and in which order, is in simple_logic.test.mjs. Placeholder words only.
// Run: node --test tests/gui/run_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { stateOf } from "../../src/simple/logic.js";
import * as run from "../../src/run/logic.js";
import { CHIP, STRIP, WHY, reasonLine, newSong, keysNote, RESUME_Q, suggestionLine, GOT_IT, OFF_CONFIRM, SANG_WINDOW_MS, partLabel, initial, settle, applyTrace, applyMove, syncStatus, runState, HYSTERESIS } from "../../src/run/logic.js";

const state = (over) => ({ ...initial(), ...over });

test("the approved sentences, word for word", () => {
  // Manual, Off and an uncertain place are one thing to a person: they move the slides.
  assert.deepEqual(STRIP, { following: "▶ voxxa changes slides", holding: "‖ voxxa is waiting", driving: "✋ You're in charge", manual: "✋ You're in charge" });
  assert.deepEqual(WHY, { 1: "I heard the words", 2: "kept pace (words unclear)", 3: "you pressed “Next”", 4: "you pressed “Back one”" });
  assert.equal(reasonLine(1, 1200), "Last change: I heard the words, 1.2 seconds ago.");
  assert.equal(reasonLine(2, 300), "Last change: kept pace (words unclear), 0.3 seconds ago.");
  assert.equal(reasonLine(3, 1200), "Last change: you pressed “Next”, 1.2 seconds ago.");
  assert.equal(reasonLine(4, -5), "Last change: you pressed “Back one”, 0.0 seconds ago.");
  assert.equal(newSong(false), "This song is new to me. If I miss a slide, press Next, then “Let voxxa change slides”.");
  assert.equal(newSong(true), "This song is new to me. If I miss a slide, use your pedal, then press “Let voxxa change slides”."); // the app has to stay in front
  assert.equal(keysNote("WorshipTools Presenter"), "“Next” here doesn't work with WorshipTools Presenter. Use your pedal. After any click here, click the top of its window.");
  assert.equal(RESUME_Q, "Is this line on the screen right now?");
  assert.equal(suggestionLine({ title: "Charlie Hymn", song: 4, songs: 5 }), "Charlie Hymn is next. Show it now?");
  assert.equal(GOT_IT, "Got it. I'll go on from here.");
  assert.equal(OFF_CONFIRM, "I heard singing a few minutes ago. Turn me off anyway?");
  assert.equal(SANG_WINDOW_MS, 300000);
});

test("voxxa moves every song: no word of the card says that it suggests one, or that it is late on a new one", () => {
  const words = Object.values(run).flatMap((v) => (typeof v === "string" ? [v] : v && typeof v === "object" ? Object.values(v).flat() : []));
  assert.ok(words.includes("▶ voxxa changes slides") && words.length > 12, `${words.length} words`);
  assert.deepEqual(words.filter((w) => /suggest|rehears|a little late/i.test(w)), []);
});

test("the badge: You move it after STOP or while uncertain, else voxxa moves it; a manual move keeps it", () => {
  const b = (over) => { const r = runState(state(over)); return [r.badge, r.chip, r.strip, r.next]; };
  assert.deepEqual(b({}), ["moves", "green", "following", "?"]);
  assert.deepEqual(b({ manual: 2, why: 4 }), ["moves", "green", "following", "?"]);
  assert.deepEqual(b({ following: 2 }), ["you", "grey", "manual", "?"]); // Manual has its own strip
  assert.deepEqual(b({ uncertain: true }), ["you", "grey", "driving", "?"]);
  // A hold keeps the badge's word on the amber chip and turns the strip to holding; "You move it" stays grey, driving.
  assert.deepEqual(b({ following: 1, watchdog: true }), ["moves", "amber", "holding", "?"]);
  assert.deepEqual(b({ certainty: 1 }), ["moves", "amber", "holding", "?"]);
  assert.deepEqual(b({ following: 2, watchdog: true }), ["you", "grey", "manual", "?"]);
  // NEXT says "likely" only with a predicted slide on a rehearsed song voxxa moves; never while holding.
  assert.equal(runState(state({ predicted: 5 })).next, "likely");
  assert.equal(runState(state({ predicted: 5, rehearsed: false })).next, "?");
  assert.equal(runState(state({ predicted: 5, following: 1, watchdog: true })).next, "?");
  assert.deepEqual(CHIP, { moves: "green", you: "grey" });
});

test("certainty settles with hysteresis: a new value holds for 2 windows before it shows", () => {
  assert.equal(HYSTERESIS, 2);
  let s = state({});
  s = settle(s, 1);
  assert.deepEqual([s.certainty, s.wanted], [2, { value: 1, seen: 1 }]);
  s = settle(s, 2); // back to sure: the pending change is dropped
  assert.deepEqual([s.certainty, s.wanted], [2, null]);
  s = settle(settle(s, 0), 0);
  assert.deepEqual([s.certainty, s.wanted], [0, null]);
  s = settle(settle(s, 1), 2); // 1 then 2: neither reaches two windows
  assert.deepEqual([s.certainty, s.wanted], [0, { value: 2, seen: 1 }]);
});

test("the trace codes as the backend sends them", () => {
  const op = (s, kind_code) => applyTrace(s, { kind: "operator", kind_code, t: 1 }, 5000);
  let s = state({});
  s = op(s, 3);
  assert.deepEqual([s.following, s.at], [2, 5000]);
  s = op(s, 4);
  assert.deepEqual([s.following, s.watchdog], [0, false]);
  // The codes 1 and 2 are not used any more: no surface sends them, and a trace with one moves nothing.
  assert.equal(op(state({}), 1).following, 0);
  assert.equal(op(state({ following: 2 }), 2).following, 2);
  assert.equal(op(state({ following: 1, watchdog: true }), 2).following, 1);
  s = op(state({ uncertain: true, certainty: 0 }), 7);
  assert.deepEqual([s.manual, s.why, s.movedAt, s.uncertain, s.certainty], [2, 3, 5000, false, 2]);
  assert.equal(op(state({}), 8).why, 4);
  for (const code of [9, 10, 11]) assert.deepEqual([op(state({ uncertain: true }), code).uncertain, op(state({}), code).manual], [false, 0]);
  // The watchdog's own hold and clear; its clear never releases a STOP.
  let w = applyTrace(state({}), { kind: "watchdog", reason_code: 3, value: 1800, action: 1 }, 1);
  assert.deepEqual([w.watchdog, w.following], [true, 1]);
  w = applyTrace(w, { kind: "watchdog", reason_code: 3, value: 10000, action: 0 }, 2);
  assert.deepEqual([w.watchdog, w.following], [false, 0]);
  w = applyTrace(op(state({}), 3), { kind: "watchdog", reason_code: 1, value: 2000, action: 1 }, 3);
  w = applyTrace(w, { kind: "watchdog", reason_code: 1, value: 10000, action: 0 }, 4);
  assert.deepEqual([w.watchdog, w.following], [false, 2], "the watchdog's clear leaves a STOP");
  // The follower's line: why, settled certainty, the predicted slide, one window off the manual sentence.
  let f = applyTrace(state({ manual: 2 }), { kind: "follow", why: 2, certainty: 1, next: 5 }, 9);
  assert.deepEqual([f.why, f.certainty, f.wanted, f.predicted, f.manual], [2, 2, { value: 1, seen: 1 }, 5, 1]);
  f = applyTrace(f, { kind: "follow", why: 1, certainty: 1 }, 10);
  assert.deepEqual([f.certainty, f.predicted, f.manual], [1, null, 0]);
});

test("a reported move the operator did not make is the words; the status poll is the authority unless a trace just arrived", () => {
  let s = applyMove(state({}), 100);
  assert.deepEqual([s.why, s.movedAt, s.manual], [1, 100, 0]);
  s = applyMove(applyTrace(s, { kind: "operator", kind_code: 7 }, 200), 300); // the move the Next trace announced
  assert.deepEqual([s.why, s.movedAt, s.manual], [3, 200, 2]);
  s = applyMove(s, 4000); // a later move by the words: one window off the manual sentence
  assert.deepEqual([s.why, s.movedAt, s.manual], [1, 4000, 1]);
  const st = { following: 1, position_uncertain: 1 };
  assert.deepEqual(syncStatus(s, st, 1600), s, "a trace under 1.5 s old still wins");
  const synced = syncStatus(s, st, 9000);
  assert.deepEqual([synced.following, synced.uncertain, synced.watchdog], [1, true, true]);
  const cleared = syncStatus(synced, { following: 0, position_uncertain: 0 }, 9000);
  assert.deepEqual([cleared.following, cleared.uncertain, cleared.watchdog], [0, false, false]);
  assert.equal(syncStatus(state({}), {}, 9000).following, 0);
});

test("part labels from the setlist's sections, upper case; none without sections", () => {
  const song = { title: "Alpha Hymn", slides: [{}, {}, {}, {}, {}, {}], sections: [{ kind: "verse", slides: [0] }, { kind: "chorus", slides: [1] }, { kind: "verse", slides: [2, 3] }, { kind: "bridge", slides: [4] }, { kind: "chorus", slides: [5] }] };
  assert.deepEqual([0, 1, 2, 3, 4, 5, 6].map((i) => partLabel(song, i)), ["V1", "C", "V2", "V2", "B", "C2", ""]);
  assert.equal(partLabel({ title: "x", slides: [{}], sections: [{ kind: "tag", slides: [0] }] }, 0), "T");
  assert.equal(partLabel({ title: "x", slides: [{}], sections: [{ kind: "pre_chorus", slides: [0] }] }, 0), "O1");
  assert.equal(partLabel({ title: "x", slides: [{}] }, 0), "");
  assert.equal(partLabel(null, 0), "");
});

test("the follower's reason survives the move it announced; an older one does not", () => {
  const f = applyTrace(initial(), { kind: "follow", why: 2, certainty: 2 }, 1000);
  assert.equal(applyMove(f, 1400).why, 2);
  assert.equal(applyMove(f, 3000).why, 1);
});

test("a stop or the watchdog ends the manual-move sentence", () => {
  const moved = applyTrace(initial(), { kind: "operator", kind_code: 7 }, 1);
  assert.equal(moved.manual, 2);
  assert.equal(applyTrace(moved, { kind: "operator", kind_code: 3 }, 2).manual, 0);
  assert.equal(applyTrace(moved, { kind: "watchdog", reason_code: 3, value: 1800, action: 1 }, 2).manual, 0);
  assert.equal(applyTrace(moved, { kind: "watchdog", reason_code: 3, value: 10000, action: 0 }, 2).manual, 2);
});

test("The watchdog hold names its reason, from the trace and from the poll", () => {
  const word = (s) => stateOf({ running: true, presenter: { connected: true }, ...s })[2];
  // The watchdog trace's internal reason_code maps to the named hold: 2 decoder_stall.
  let s = applyTrace(initial(), { kind: "watchdog", reason_code: 2, value: 20000, action: 1 }, 1000);
  assert.equal(s.watchdog, true);
  assert.equal(s.holdReason, 4);
  assert.equal(word(s), "I can't make out the words");
  // 1 audio_gap, 4 sound_no_words, 3 slow.
  assert.equal(word(applyTrace(initial(), { kind: "watchdog", reason_code: 1, value: 2500, action: 1 }, 1)), "I can't hear");
  assert.equal(word(applyTrace(initial(), { kind: "watchdog", reason_code: 4, value: 30, action: 1 }, 1)), "Just music");
  assert.equal(word(applyTrace(initial(), { kind: "watchdog", reason_code: 3, value: 9185, action: 1 }, 1)), "I'm behind");
  // The clear drops the hold; a remote reason (5) falls back to the slow line, no named chip.
  assert.equal(applyTrace(s, { kind: "watchdog", reason_code: 2, value: 5000, action: 0 }, 2).watchdog, false);
  assert.equal(word(applyTrace(initial(), { kind: "watchdog", reason_code: 5, value: 1, action: 1 }, 1)), "I'm behind");
  // get_status is the authority on a reload: hold_reason 4 is a named watchdog hold, 2 a stop; a hold with no named
  // reason is the watchdog's (the operator's HOLD, reason 1, is gone).
  const poll = (hr, following) => syncStatus(initial(), { following, hold_reason: hr }, 5000);
  assert.equal(word(poll(4, 1)), "I can't make out the words");
  assert.equal(word(poll(0, 1)), "I'm behind");
  assert.equal(word(poll(2, 2)), "You're in charge");
});
