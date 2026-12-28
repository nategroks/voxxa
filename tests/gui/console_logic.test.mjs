// The console's table: a typed line becomes fixed calls of commands that exist, or no calls; what each
// answer prints; and the waits (a mark at 300 ms, what is slow at 10 s, a stop at 30 s) on a mocked clock.
import test, { mock } from "node:test";
import assert from "node:assert/strict";
import { parse, plan, answer, helpLines, withWaits, slowLine, lateLine, LATE, SAY } from "../../src/console/logic.js";

const FREESHOW = { kind: "free_show", host: "127.0.0.1", port: 5506 };
const OFF = { is_running: false, following: 0, presenterForm: FREESHOW, devices: ["Board", "Mic"] };
const FOLLOWING = { ...OFF, is_running: true };
const MANUAL = { ...OFF, is_running: true, following: 2 };
const cmds = (verb, args, state) => plan(verb, args, state).calls.map((c) => c.cmd);

test("Every verb's calls, in order", () => {
  assert.deepEqual(cmds("help", "", OFF), []);
  assert.deepEqual(cmds("clear", "", OFF), []);
  assert.deepEqual(cmds("status", "", OFF), ["get_status", "get_presenter_info", "get_http_api_status"]);
  assert.deepEqual(cmds("audio", "", OFF), ["list_audio_devices"]);
  assert.deepEqual(plan("audio", "2", OFF).calls, [{ cmd: "select_audio_device", args: { device: "Mic" } }]);
  assert.deepEqual(plan("reconnect", "", OFF).calls, [{ cmd: "connect_presenter", args: { args: FREESHOW } }]);
  assert.deepEqual(cmds("reset", "", OFF), ["stop_listening", "refresh_set_from_freeshow"]);
  assert.deepEqual(cmds("reset", "", { ...OFF, presenterForm: { kind: "keystroke" } }), ["stop_listening"]);
  assert.deepEqual(cmds("off", "", FOLLOWING), ["stop_listening"]);
});

test("While voxxa follows, nothing swaps the app or ends the session from here; Manual may", () => {
  for (const verb of ["reset", "reconnect"]) for (const following of [0, 1]) {
    assert.deepEqual(plan(verb, "", { ...FOLLOWING, following }), { calls: [], refusal: SAY.following }, `${verb}, following ${following}`);
  }
  assert.deepEqual(cmds("reset", "", MANUAL), ["stop_listening", "refresh_set_from_freeshow"]);
  assert.deepEqual(cmds("reconnect", "", MANUAL), ["connect_presenter"]);
});

test("reconnect needs a saved app, and one whose password voxxa does not keep is sent to Settings", () => {
  assert.equal(plan("reconnect", "", { ...OFF, presenterForm: null }).refusal, SAY.noApp);
  assert.equal(plan("reconnect", "", { ...OFF, presenterForm: { kind: "pro_presenter7_ws", host: "127.0.0.1" } }).refusal, SAY.secret);
  assert.equal(plan("reconnect", "", { ...OFF, presenterForm: { kind: "open_lp_v2", username: "booth" } }).refusal, SAY.secret);
});

test("An input that is not on the last list is refused", () => {
  for (const [n, devices] of [["3", ["Board", "Mic"]], ["0", ["Board", "Mic"]], ["1", []], ["1", undefined]]) assert.deepEqual(plan("audio", n, { devices }), { calls: [], refusal: SAY.range }, `audio ${n}`);
});

test("Off asks first after recent singing, and does nothing while off", () => {
  assert.equal(plan("off", "", { ...FOLLOWING, recentSinging: true }).ask, true);
  assert.equal(plan("off", "", { ...FOLLOWING, recentSinging: false }).ask, false);
  assert.deepEqual(plan("off", "", { ...OFF, recentSinging: true }), { calls: [], refusal: SAY.alreadyOff });
});

test("A line is a known verb and a checked argument, or an error with nothing typed in it", () => {
  assert.deepEqual(parse("  AUDIO   2 "), { verb: "audio", args: "2" });
  assert.deepEqual(parse("status"), { verb: "status", args: "" });
  for (const line of ["rm -rf /", "audio two", "audio 1 2", "audio 1234", "status now", "constructor", "__proto__", ""]) assert.deepEqual(parse(line), { error: "unknown" }, line);
  assert.deepEqual(parse("a".repeat(81)), { error: "long" });
  assert.deepEqual(parse("a".repeat(80)), { error: "unknown" });
});

test("help names every verb once and fits the box", () => {
  const lines = helpLines();
  assert.deepEqual(lines.map((l) => l.slice(0, 11).trim()), ["help", "status", "audio", "audio <n>", "reconnect", "reset", "off", "clear"]);
  assert.ok(lines.every((l) => l.length <= 46), "46 characters is one line of the console at 420 px");
  assert.deepEqual(answer("help", "", [], {}), lines);
});

test("status prints one fact a line, counts slides from 1, and never a heard word", () => {
  const status = { is_running: true, following: 0, machine_state: "singing", heard_voice: true, hold_reason: 0, current_slide: 2, total_slides: 12, model_loaded: true, last_heard: "placeholder words" };
  const got = [status, { kind: "free_show", display_name: "FreeShow (API)", connected: true }, { running: true, port: 7575 }];
  assert.deepEqual(answer("status", "", got, { audio: "Board" }), ["State: Following", "Slide 3 of 12", "App: FreeShow, connected", "Audio: Board", "Model: loaded", "Stream Deck API: on, port 7575"]);
  const idle = answer("status", "", [{ is_running: false, current_slide: null, total_slides: 12 }, { display_name: "FreeShow (API)", connected: false }, { running: false, port: 7575 }], { audio: "" });
  assert.deepEqual(idle, ["State: Off", "No song caught yet, 12 slides loaded", "App: FreeShow, not connected", "Audio: Windows default", "Model: not loaded", "Stream Deck API: off"]);
  assert.equal(answer("status", "", [{ total_slides: 0 }, {}, {}], {})[1], "No songs loaded");
});

test("the other answers", () => {
  assert.deepEqual(answer("audio", "", [["Board", "Mic"]], { audio: "Mic" }), ["1  Board", "2  Mic (selected)"]);
  assert.deepEqual(answer("audio", "", [[]], {}), [SAY.noInput]);
  assert.deepEqual(answer("audio", "2", [null], { devices: ["Board", "Mic"] }), ["Selected Mic. It takes effect the next time voxxa starts listening."]);
  assert.deepEqual(answer("reconnect", "", [{ display_name: "FreeShow (API)" }], {}), ["Connected to FreeShow."]);
  assert.deepEqual(answer("reset", "", [null, []], {}), ["Reset. Press “Let voxxa change slides” when you're ready."]);
  assert.deepEqual(answer("off", "", [null], {}), ["Off. Press “Let voxxa change slides” to start again."]);
});

test("A quick answer shows nothing; a slow one marks at 300 ms, says what is slow at 10 s and stops at 30 s", async () => {
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    const seen = [], on = { mark: () => seen.push("mark"), slow: () => seen.push("slow") };
    assert.equal(await withWaits(Promise.resolve("done"), on), "done");
    mock.timers.tick(40000);
    assert.deepEqual(seen, [], "nothing fires after a quick answer");
    const never = withWaits(new Promise(() => {}), on);
    mock.timers.tick(299); assert.deepEqual(seen, []);
    mock.timers.tick(1); assert.deepEqual(seen, ["mark"]);
    mock.timers.tick(9699); assert.deepEqual(seen, ["mark"]);
    mock.timers.tick(1); assert.deepEqual(seen, ["mark", "slow"]);
    mock.timers.tick(20000);
    await assert.rejects(never, (err) => err === LATE);
    await assert.rejects(withWaits(Promise.reject("refused"), on), (err) => err === "refused", "a refusal is the refusal, at once");
  } finally { mock.timers.reset(); }
  assert.equal(slowLine("refresh_set_from_freeshow"), "FreeShow is slow to answer. Still waiting.");
  assert.equal(lateLine("connect_presenter"), "The presentation app didn't answer in 30 seconds. Check that it is open, then type reconnect.");
  assert.match(lateLine("get_status"), /^voxxa didn't answer in 30 seconds\. /);
});
