// The Updates group's pure logic. Run: node --test tests/gui/updates_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { afterError, afterOutcome, shown, updateView, IDLE, LISTENING } from "../../src/updates-logic.js";

const ids = (v) => v.buttons.map(([id]) => id);

test("idle: one button, and it says when voxxa checks", () => {
  const v = updateView({ state: "idle" });
  assert.deepEqual(ids(v), ["update-check"]);
  assert.equal(v.text, IDLE);
  assert.match(v.text, /only when you press/);
});

test("checking and installing show no button to press twice", () => {
  assert.deepEqual(ids(updateView({ state: "checking" })), []);
  assert.deepEqual(ids(updateView({ state: "installing", version: "0.2.0" })), []);
  assert.match(updateView({ state: "installing", version: "0.2.0" }).text, /start again by itself/);
});

test("each backend outcome maps to its state", () => {
  assert.deepEqual(afterOutcome({ status: "listening" }), { status: "listening", state: "listening" });
  const up = updateView(afterOutcome({ status: "up_to_date", current: "0.1.0" }));
  assert.equal(up.text, "voxxa 0.1.0 is up to date.");
  assert.equal(up.kind, "ok");
  const av = updateView(afterOutcome({ status: "available", current: "0.1.0", version: "0.2.0" }));
  assert.equal(av.text, "voxxa 0.2.0 is available. You have 0.1.0.");
  assert.deepEqual(ids(av), ["update-install", "update-check"]);
});

// The first full release is 101.2.0 in every file, and people read R101.2 (docs/RELEASING.md, section 2). Old copies are 0.1.0.
test("a version as people read it: without a last 0, with its last number, and one before 101 as it is", () => {
  assert.deepEqual(["101.2.0", "101.10.0", "102.0.0"].map(shown), ["R101.2", "R101.10", "R102.0"]);
  assert.deepEqual(["101.2.1", "101.2.10"].map(shown), ["R101.2.1", "R101.2.10"]);
  assert.deepEqual(["0.1.0", "100.9.0"].map(shown), ["0.1.0", "100.9.0"]);
});

test("every sentence says it so, and what is installed is asked for by the plain number", () => {
  const up = { current: "101.2.0" }, from = { current: "0.1.0", version: "101.2.0" }, to = { current: "101.2.0", version: "101.2.1" };
  assert.equal(updateView({ state: "up_to_date", ...up }).text, "voxxa R101.2 is up to date.");
  assert.equal(updateView({ state: "available", ...from }).text, "voxxa R101.2 is available. You have 0.1.0.");
  const v = updateView({ state: "available", ...to });
  assert.deepEqual([v.text, v.buttons[0][1]], ["voxxa R101.2.1 is available. You have R101.2.", "Install R101.2.1…"]);
  assert.match(updateView({ state: "confirm", ...to }).text, /^Install voxxa R101\.2\.1 now\?/);
  assert.match(updateView({ state: "installing", ...from }).text, /^Downloading and installing voxxa R101\.2\. voxxa will/);
  assert.equal(afterOutcome({ status: "available", ...from }).version, "101.2.0");
});

test("refused while listening: the sentence, word for word, not an error", () => {
  const v = updateView(afterOutcome({ status: "listening" }));
  assert.equal(v.text, "Stop listening first. voxxa never checks for updates while it is listening.");
  assert.equal(v.text, LISTENING);
  assert.equal(v.kind, "info");
});

test("install asks first and says voxxa will restart", () => {
  const v = updateView({ state: "confirm", version: "0.2.0", current: "0.1.0" });
  assert.equal(v.text, "Install voxxa 0.2.0 now? voxxa will close, install the update and start again.");
  assert.deepEqual(v.buttons, [["update-confirm", "Install and restart"], ["update-cancel", "Not now"]]);
});

test("errors: a network failure says what to do; other errors are shown as they are", () => {
  const net = updateView(afterError("Could not check for updates: error sending request"));
  assert.equal(net.kind, "error");
  assert.equal(net.text, "Could not check for updates: error sending request. Check the internet connection and try again.");
  assert.deepEqual(ids(net), ["update-check"]);
  assert.equal(updateView(afterError("The update on offer is now 0.3.0, not 0.2.0. Check again.")).text, "The update on offer is now 0.3.0, not 0.2.0. Check again.");
  assert.equal(updateView(afterError(undefined)).text, "Something went wrong.");
});

test("a failed download or install is shown as it is, with no internet hint", () => {
  for (const err of ["Could not download the update: timed out.", "Could not install the update: the installer did not start"]) {
    const v = updateView(afterError(err));
    assert.equal(v.kind, "error");
    assert.equal(v.text, err);
    assert.doesNotMatch(v.text, /internet/);
    assert.deepEqual(ids(v), ["update-check"]);
  }
});

test("no update published yet (or GitHub did not answer): its own words, not up to date, no internet hint", () => {
  const v = updateView(afterError("No update is published yet, or GitHub did not answer. Try again later."));
  assert.equal(v.kind, "error");
  assert.equal(v.text, "No update is published yet, or GitHub did not answer. Try again later.");
  assert.doesNotMatch(v.text, /up to date|internet/);
  assert.deepEqual(ids(v), ["update-check"]);
});

test("an unknown answer is an error, never an install button", () => {
  for (const odd of [null, {}, { status: "install_now" }, "available"]) {
    const v = updateView(afterOutcome(odd));
    assert.equal(v.kind, "error", JSON.stringify(odd));
    assert.ok(!ids(v).includes("update-install"));
  }
});
