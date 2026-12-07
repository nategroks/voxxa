// T-33 (TS-33-2): the top-right flags' list (src/flags/logic.js), apply(list, event, now) -> list. The words are
// placeholders: the backend owns them (flags.rs), so nothing here asserts them beyond passing them through whole.
// Run: node --test tests/gui/flags_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { apply, view } from "../../src/flags/logic.js";

const lost = { kind: "presenter_lost", cause: "frozen", text: "Lost alpha.", detail: "Bravo." };
const show = (list, flag, now = 0) => apply(list, { type: "flag", flag }, now);
const kinds = (list) => list.map((e) => e.flag.kind);

test("a flag shows", () => {
  const list = show([], lost);
  assert.deepEqual(list.map((e) => e.flag), [lost]);
});

test("a flag in a taken slot replaces the one there, in place", () => {
  const manual = { kind: "manual", cause: "stop", text: "Charlie.", action: "listen" };
  const moved = { ...manual, cause: "moved", text: "Delta." };
  const list = show(show(show([], manual), lost), moved);
  assert.deepEqual(list.map((e) => e.flag), [lost, moved]);
});

test("presenter_back replaces presenter_lost", () => {
  const back = { kind: "presenter_back", text: "Echo.", detail: "Foxtrot.", action: "listen" };
  assert.deepEqual(kinds(show(show([], lost), back)), ["presenter_back"]);
});

const ready = { kind: "gate_verdict", cause: "ready", text: "Golf.", detail: "Hotel." };
const tick = (list, now) => apply(list, { type: "tick" }, now);

test("a ready verdict clears itself 6 s after it shows", () => {
  const list = show([], ready, 1000);
  assert.deepEqual(kinds(tick(list, 6999)), ["gate_verdict"]);
  assert.deepEqual(kinds(tick(list, 7000)), []);
});

test("a ready verdict is kept while the pointer or focus is on it", () => {
  const paused = apply(show([], ready, 0), { type: "pause", slot: "gate", paused: true }, 100);
  assert.deepEqual(kinds(tick(paused, 60000)), ["gate_verdict"]);
});

test("a ready verdict gets its 6 s again once the pointer and focus leave it", () => {
  const paused = apply(show([], ready, 0), { type: "pause", slot: "gate", paused: true }, 100);
  const left = apply(paused, { type: "pause", slot: "gate", paused: false }, 60000);
  assert.deepEqual(kinds(tick(left, 65999)), ["gate_verdict"]);
  assert.deepEqual(kinds(tick(left, 66000)), []);
});

test("a ready verdict replaces a timed_out one in the gate slot", () => {
  const timedOut = { kind: "gate_verdict", cause: "timed_out", text: "India.", detail: "Juliet.", action: "listen" };
  assert.deepEqual(show(show([], timedOut), ready).map((e) => e.flag), [ready]);
});

const audio = { kind: "audio_input_changed", text: "Kilo.", detail: "Lima.", action: "open_check" };

test("no flag but a ready verdict ever clears itself", () => {
  let list = [];
  for (const flag of [lost, audio, { kind: "manual", cause: "stop", text: "Mike." }]) list = show(list, flag, 0);
  assert.deepEqual(kinds(tick(list, 1e12)), ["manual", "audio_input_changed", "presenter_lost"]);
});

test("a ready verdict clears the audio flag", () => {
  assert.deepEqual(kinds(show(show([], audio), ready)), ["gate_verdict"]);
});

test("a session start clears presenter_back, manual, the audio flag and a verdict that is not ready", () => {
  const back = { kind: "presenter_back", text: "November.", action: "listen" };
  const notReady = { kind: "gate_verdict", cause: "not_ready", text: "Oscar.", action: "open_check" };
  const session = (list) => apply(list, { type: "session" }, 0);
  let list = [];
  for (const flag of [back, audio, { kind: "manual", cause: "moved", text: "Papa." }, notReady]) list = show(list, flag);
  assert.deepEqual(kinds(session(list)), []);
});

test("a session start clears presenter_lost too and keeps only a ready verdict (T-03, FD-44)", () => {
  // voxxa follows again in the new session, so a flag saying it stopped moving slides must go; an app still lost
  // is flagged again by the new session's probe.
  const session = (list) => apply(list, { type: "session" }, 0);
  assert.deepEqual(kinds(session(show(show([], lost), ready))), ["gate_verdict"]);
});

test("dismiss removes that slot's flag only", () => {
  const list = show(show([], lost), audio);
  assert.deepEqual(kinds(apply(list, { type: "dismiss", slot: "audio" }, 0)), ["presenter_lost"]);
});

test("the same flag twice changes nothing: the same list back, no timer reset", () => {
  const list = show([], ready, 0);
  assert.equal(show(list, { ...ready }, 5000), list);
});

test("malformed payloads are dropped: the same list back", () => {
  const list = show([], lost);
  const bad = [
    { kind: "weather", text: "Quebec." },
    { kind: "manual", cause: "stop" },
    { kind: "manual", cause: "stop", text: "" },
    { kind: "manual", cause: "stop", text: 7 },
    { kind: "audio_input_changed", text: "Romeo.", detail: null },
    { kind: "audio_input_changed", text: "Romeo.", action: "launch" },
    null,
  ];
  for (const flag of bad) assert.equal(show(list, flag), list, JSON.stringify(flag));
});

test("a well-formed flag is kept whole: an unknown cause, a 1,000-character text and detail", () => {
  const long = { kind: "presenter_lost", cause: "sierra", text: "t".repeat(1000), detail: "d".repeat(1000) };
  assert.deepEqual(show([], long).map((e) => e.flag), [long]);
});

const four = () => {
  let list = [];
  const notReady = { kind: "gate_verdict", cause: "not_ready", text: "Uniform.", action: "open_check" }; // a ready one clears audio
  for (const flag of [lost, audio, { kind: "manual", cause: "stop", text: "Tango." }, notReady]) list = show(list, flag, 0);
  return list;
};

test("three show and the rest fold into +N; the newest shows its detail, older ones keep it behind Details", () => {
  const v = view(four());
  assert.deepEqual(v.shown.map((e) => [e.flag.kind, e.open]), [["gate_verdict", true], ["manual", false], ["audio_input_changed", false]]);
  assert.equal(v.more, 1);
});

test("+N more expands the stack to every flag", () => {
  const v = view(four(), { all: true });
  assert.deepEqual([v.shown.length, v.more], [4, 0]);
});

test("in a small window (200 %) one flag shows, and every detail starts behind Details", () => {
  const v = view(four(), { small: true });
  assert.deepEqual(v.shown.map((e) => [e.flag.kind, e.open]), [["gate_verdict", false]]);
  assert.equal(v.more, 3);
});
