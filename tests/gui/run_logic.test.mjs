// The Run card's words (src/run/logic.js) against the founder's approved list (FA-110, 2026-12-03), word for word;
// the badge rule (FA-61 as answered), the row order, the hysteresis, the trace codes, the part labels and the rule
// that Simple mode's rows 1–8 keep priority (ADR-017 § 2). Placeholder words only.
// Run: node --test tests/gui/run_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { BADGE, CHIP, STRIP, WHY, reasonLine, NOT_REHEARSED, KEYS_NOTE, RESUME_Q, suggestionLine, GOT_IT, OFF_CONFIRM, SANG_WINDOW_MS, partLabel, initial, settle, applyTrace, applyMove, syncStatus, runState, runLight, HYSTERESIS } from "../../src/run/logic.js";

const pos = { song: 2, songs: 5, title: "Bravo Hymn", slide: 4, slides: 8 };
const state = (over) => ({ ...initial(), ...over });
const light = (r) => `${r.light} | ${r.sentence}`;

test("the approved sentences, word for word", () => {
  assert.deepEqual(BADGE, { moves: ["▶", "voxxa moves it"], suggests: ["?", "voxxa suggests"], you: ["✋", "You move it"] });
  assert.deepEqual(STRIP, { following: "▶ voxxa following", holding: "‖ voxxa holding", driving: "✋ You're driving" });
  assert.deepEqual(WHY, { 1: "heard the words", 2: "kept pace (words unclear)", 3: "you pressed Next", 4: "you pressed Back" });
  assert.equal(reasonLine(1, 300), "Last move: heard the words, 0.3 s ago.");
  assert.equal(reasonLine(2, 1200), "Last move: kept pace (words unclear), 1.2 s ago.");
  assert.equal(reasonLine(3, 0), "Last move: you pressed Next, 0.0 s ago.");
  assert.equal(reasonLine(4, -5), "Last move: you pressed Back, 0.0 s ago.");
  assert.equal(NOT_REHEARSED, "Not rehearsed, so I may be a little late.");
  assert.equal(KEYS_NOTE, "Use the pedal or Stream Deck while Presenter is in front. If you click here, click back into Presenter after.");
  assert.equal(RESUME_Q, "Is this line on the screen right now?");
  assert.equal(suggestionLine({ title: "Charlie Hymn", song: 4, songs: 5 }), "Charlie Hymn is next (song 4 of 5). Put it live?");
  assert.equal(GOT_IT, "Got it. Following from here.");
  const s = (over) => light(runState(state(over), pos));
  assert.equal(s({ following: 2 }), "red | Stopped. You're driving for the rest of the service. I'll keep listening and logging.");
  assert.equal(s({ watchdog: true, following: 1 }), "amber | I'm running slow. Holding slide 4 of 8 until I catch up.");
  assert.equal(s({ following: 1, held: true }), "amber | Holding slide 4 of 8. Press HOLD again when you want me to move.");
  assert.equal(s({ certainty: 1 }), "amber | Not sure where we are. Holding slide 4 of 8. Press Next if the band moved on.");
  assert.equal(s({ uncertain: true }), "amber | Not sure where we are. Holding slide 4 of 8. Press Next if the band moved on.");
  assert.equal(s({ certainty: 0 }), "amber | I've lost the place. Holding slide 4 of 8. Press Next or Back to put me right.");
  assert.equal(s({ manual: 2 }), "green | Got it. Following from here.");
});

test("the sentences the list lacks: the no-slide forms, the Off confirm", () => {
  const s = (over) => light(runState(state(over), null));
  assert.equal(s({ following: 1, held: true }), "amber | Holding. Press HOLD again when you want me to move.");
  assert.equal(s({ watchdog: true, following: 1 }), "amber | I'm running slow. Holding until I catch up.");
  assert.equal(s({ certainty: 1 }), "amber | Not sure where we are. Holding. Press Next if the band moved on.");
  assert.equal(s({ certainty: 0 }), "amber | I've lost the place. Holding. Press Next or Back to put me right.");
  assert.equal(OFF_CONFIRM, "I heard singing in the last 5 minutes. Turn me off?");
  assert.equal(SANG_WINDOW_MS, 300000);
});

test("every red or amber sentence ends in the one thing to do next; no AI, no shadow", () => {
  for (const over of [{ following: 2 }, { watchdog: true }, { following: 1 }, { certainty: 1 }, { certainty: 0 }, { uncertain: true }]) {
    const r = runState(state(over), pos);
    assert.ok(/[.]$/.test(r.sentence) && r.sentence.split(/(?<=[.?!])\s/).length >= 2, r.sentence);
    assert.ok(!/\bAI\b|shadow/i.test(r.sentence), r.sentence);
  }
});

test("the badge: You move it after STOP or while uncertain, voxxa suggests on a suggest-only song, else voxxa moves it; a manual move keeps it (FA-61)", () => {
  const b = (over) => { const r = runState(state(over), pos); return [r.badge, r.chip, r.strip, r.next]; };
  assert.deepEqual(b({}), ["moves", "green", "following", "?"]);
  assert.deepEqual(b({ manual: 2, why: 4 }), ["moves", "green", "following", "?"]);
  assert.deepEqual(b({ suggests: true }), ["suggests", "amber", "following", "?"]);
  assert.deepEqual(b({ following: 2 }), ["you", "grey", "driving", "?"]);
  assert.deepEqual(b({ uncertain: true }), ["you", "grey", "driving", "?"]);
  assert.deepEqual(b({ uncertain: true, suggests: true }), ["you", "grey", "driving", "?"]);
  // A hold keeps the badge's word on the amber chip and turns the strip to holding; "You move it" stays grey, driving.
  assert.deepEqual(b({ following: 1, held: true }), ["moves", "amber", "holding", "?"]);
  assert.deepEqual(b({ certainty: 1, suggests: true }), ["suggests", "amber", "holding", "?"]);
  assert.deepEqual(b({ following: 2, held: true }), ["you", "grey", "driving", "?"]);
  // NEXT says "likely" only with a predicted slide (V11) on a rehearsed song voxxa moves; never while holding.
  assert.equal(runState(state({ predicted: 5 }), pos).next, "likely");
  assert.equal(runState(state({ predicted: 5, rehearsed: false }), pos).next, "?");
  assert.equal(runState(state({ predicted: 5, suggests: true }), pos).next, "?");
  assert.equal(runState(state({ predicted: 5, following: 1 }), pos).next, "?");
  assert.deepEqual(CHIP, { moves: "green", suggests: "amber", you: "grey" });
});

test("first matching row wins: stopped, watchdog, holding, not sure, lost, then the manual sentence", () => {
  const first = (over) => runState(state(over), pos).sentence.split(/[.,]/)[0];
  assert.equal(first({ following: 2, watchdog: true, held: true, certainty: 0, manual: 2 }), "Stopped");
  assert.equal(first({ following: 1, watchdog: true, held: true, certainty: 0, manual: 2 }), "I'm running slow");
  assert.equal(first({ following: 1, held: true, certainty: 0, manual: 2 }), "Holding slide 4 of 8");
  assert.equal(first({ certainty: 1, uncertain: true, manual: 2 }), "Not sure where we are");
  assert.equal(first({ certainty: 0, manual: 2 }), "I've lost the place");
  assert.equal(first({ manual: 1 }), "Got it");
  assert.equal(runState(state({}), pos).sentence, null);
  // The runbooks ride with the health page's sentences: watchdog and stop have one, the rest none.
  assert.equal(runState(state({ following: 2 }), pos).runbook, "panic-pressed");
  assert.equal(runState(state({ watchdog: true }), pos).runbook, "watchdog-tripped");
  assert.equal(runState(state({ following: 1 }), pos).runbook, null);
});

test("Simple mode's rows 1–8 keep priority; the card replaces rows 9 and 10 only while it has a sentence", () => {
  const stopped = runState(state({ following: 2 }), pos);
  const quiet = runState(state({}), pos);
  const red = ["red", "Can't hear the mic. Check the cable, then choose Songs again.", "no-audio-device"];
  const talk = ["amber", "Hearing talking, not a song. The screen stays blank."];
  const green = ["green", "Following Bravo Hymn, slide 4 of 8."];
  const listening = ["amber", "Listening. Waiting for a song from the list."];
  assert.deepEqual(runLight(red, stopped), red);
  assert.deepEqual(runLight(talk, stopped), talk);
  assert.deepEqual(runLight(green, stopped), ["red", stopped.sentence, "panic-pressed"]);
  assert.deepEqual(runLight(listening, stopped), ["red", stopped.sentence, "panic-pressed"]);
  assert.deepEqual(runLight(green, quiet), green);
  assert.deepEqual(runLight(listening, quiet), listening);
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
  s = op(s, 1);
  assert.deepEqual([s.following, s.held, s.at], [1, true, 5000]);
  s = op(s, 2);
  assert.deepEqual([s.following, s.held], [0, false]);
  s = op(s, 3);
  assert.equal(s.following, 2);
  s = op(s, 2); // a Resume does not release a stop
  assert.equal(s.following, 2);
  s = op(s, 4);
  assert.deepEqual([s.following, s.held, s.watchdog], [0, false, false]);
  s = op(state({ uncertain: true, certainty: 0 }), 7);
  assert.deepEqual([s.manual, s.why, s.movedAt, s.uncertain, s.certainty], [2, 3, 5000, false, 2]);
  assert.equal(op(state({}), 8).why, 4);
  for (const code of [9, 10, 11]) assert.deepEqual([op(state({ uncertain: true }), code).uncertain, op(state({}), code).manual], [false, 0]);
  // The watchdog's own hold and clear, beside the person's HOLD.
  let w = applyTrace(state({}), { kind: "watchdog", reason_code: 3, value: 1800, action: 1 }, 1);
  assert.deepEqual([w.watchdog, w.following], [true, 1]);
  w = applyTrace(w, { kind: "watchdog", reason_code: 3, value: 10000, action: 0 }, 2);
  assert.deepEqual([w.watchdog, w.following], [false, 0]);
  w = applyTrace(op(state({}), 1), { kind: "watchdog", reason_code: 1, value: 2000, action: 1 }, 3);
  w = applyTrace(w, { kind: "watchdog", reason_code: 1, value: 10000, action: 0 }, 4);
  assert.deepEqual([w.watchdog, w.following, w.held], [false, 1, true], "the watchdog's clear leaves a person's HOLD");
  // The follower's line (V11): why, settled certainty, the predicted slide, one window off the manual sentence.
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
  assert.deepEqual([synced.following, synced.uncertain, synced.held], [1, true, true]);
  const cleared = syncStatus(synced, { following: 0, position_uncertain: 0 }, 9000);
  assert.deepEqual([cleared.following, cleared.uncertain, cleared.held, cleared.watchdog], [0, false, false, false]);
  assert.equal(syncStatus(state({}), {}, 9000).following, 0);
});

test("part labels from the setlist's sections (ADR-024 § 1), upper case; none without sections", () => {
  const song = { title: "Alpha Hymn", slides: [{}, {}, {}, {}, {}, {}], sections: [{ kind: "verse", slides: [0] }, { kind: "chorus", slides: [1] }, { kind: "verse", slides: [2, 3] }, { kind: "bridge", slides: [4] }, { kind: "chorus", slides: [5] }] };
  assert.deepEqual([0, 1, 2, 3, 4, 5, 6].map((i) => partLabel(song, i)), ["V1", "C", "V2", "V2", "B", "C2", ""]);
  assert.equal(partLabel({ title: "x", slides: [{}], sections: [{ kind: "tag", slides: [0] }] }, 0), "T");
  assert.equal(partLabel({ title: "x", slides: [{}], sections: [{ kind: "pre_chorus", slides: [0] }] }, 0), "O1");
  assert.equal(partLabel({ title: "x", slides: [{}] }, 0), "");
  assert.equal(partLabel(null, 0), "");
});

test("the follower's reason (V11) survives the move it announced; an older one does not", () => {
  const f = applyTrace(initial(), { kind: "follow", why: 2, certainty: 2 }, 1000);
  assert.equal(applyMove(f, 1400).why, 2);
  assert.equal(applyMove(f, 3000).why, 1);
});

test("a hold, a stop or the watchdog ends the manual-move sentence", () => {
  const moved = applyTrace(initial(), { kind: "operator", kind_code: 7 }, 1);
  assert.equal(moved.manual, 2);
  assert.equal(applyTrace(moved, { kind: "operator", kind_code: 1 }, 2).manual, 0);
  assert.equal(applyTrace(moved, { kind: "operator", kind_code: 3 }, 2).manual, 0);
  assert.equal(applyTrace(moved, { kind: "watchdog", reason_code: 3, value: 1800, action: 1 }, 2).manual, 0);
  assert.equal(applyTrace(moved, { kind: "watchdog", reason_code: 3, value: 10000, action: 0 }, 2).manual, 2);
});

test("V21: the watchdog hold names its reason, from the trace and from the poll", () => {
  const pos = { song: 2, songs: 5, title: "Bravo Hymn", slide: 4, slides: 8 };
  const sentence = (s) => runState(s, pos).sentence;
  // The watchdog trace's internal reason_code maps to the named hold: 2 decoder_stall -> "can't make out the singing".
  let s = applyTrace(initial(), { kind: "watchdog", reason_code: 2, value: 20000, action: 1 }, 1000);
  assert.equal(s.watchdog, true);
  assert.equal(s.holdReason, 4);
  assert.equal(sentence(s), "I can't make out the singing. Holding slide 4 of 8 until I hear it clearly.");
  // 1 audio_gap -> "lost the sound feed"; 4 sound_no_words -> "sound but no singing"; 3 slow -> the approved slow line.
  assert.equal(sentence(applyTrace(initial(), { kind: "watchdog", reason_code: 1, value: 2500, action: 1 }, 1)), "I've lost the sound feed. Holding slide 4 of 8 until it's back.");
  assert.equal(sentence(applyTrace(initial(), { kind: "watchdog", reason_code: 4, value: 30, action: 1 }, 1)), "I'm hearing sound but no singing. Holding slide 4 of 8 until a song starts.");
  assert.equal(sentence(applyTrace(initial(), { kind: "watchdog", reason_code: 3, value: 9185, action: 1 }, 1)), "I'm running slow. Holding slide 4 of 8 until I catch up.");
  // The clear drops the hold; a remote reason (5) falls back to the slow line, no named chip.
  assert.equal(applyTrace(s, { kind: "watchdog", reason_code: 2, value: 5000, action: 0 }, 2).watchdog, false);
  assert.equal(sentence(applyTrace(initial(), { kind: "watchdog", reason_code: 5, value: 1, action: 1 }, 1)), "I'm running slow. Holding slide 4 of 8 until I catch up.");
  // get_status is the authority on a reload: hold_reason 4 is a named watchdog hold, 1 the operator's HOLD, 2 a stop.
  const poll = (hr, following) => syncStatus(initial(), { following, hold_reason: hr }, 5000);
  assert.equal(sentence(poll(4, 1)), "I can't make out the singing. Holding slide 4 of 8 until I hear it clearly.");
  assert.equal(sentence(poll(1, 1)), "Holding slide 4 of 8. Press HOLD again when you want me to move.");
  assert.equal(sentence(poll(2, 2)), "Stopped. You're driving for the rest of the service. I'll keep listening and logging.");
});
