// Simple mode's pure logic (ADR-017 § 2 and § 4). Run: node --test tests/gui/simple_logic.test.mjs
// Mock data uses placeholder words only.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { appName, statusLight, songPosition, testVerdict, SOUND_RMS, RUNBOOKS, AMBER_ASKS } from "../../src/simple/logic.js";

const pro = { kind: "pro_presenter7_rest", connected: true, display_name: "ProPresenter 7.9+ (REST API)" };
const song = { title: "Alpha Bravo", slide: 2, slides: 6 };
// A healthy listening session; each row below changes one input.
const base = { running: true, setlist: true, model: true, state: "listening", isBlank: true, presenter: pro, presenterError: null, micLost: false, song: null };
const light = (over) => statusLight({ ...base, ...over });

test("ADR-017 table, one case per row", () => {
  const rows = [
    [1, { micLost: true }, "red", "Can't hear the mic. Check the cable, then choose Songs again.", "no-audio-device"],
    [2, { running: false, setlist: false }, "grey", "Off. Load this week's songs in Advanced first."],
    [3, { running: false, model: false }, "grey", "Off. Download the voice model in Advanced first.", "model-missing"],
    [4, { running: false }, "grey", "Off. Choose Songs to start following."],
    [5, { presenterError: "connection refused" }, "red", "ProPresenter 7.9+ didn't take the last slide change: connection refused.", "presentation-app-not-reachable"],
    [5, { presenterError: true }, "red", "ProPresenter 7.9+ didn't take the last slide change. Check that it is open.", "presentation-app-not-reachable"],
    [5, { presenterError: " " }, "red", "ProPresenter 7.9+ didn't take the last slide change. Check that it is open.", "presentation-app-not-reachable"],
    [6, { presenter: { ...pro, connected: false } }, "red", "ProPresenter 7.9+ not found. Voxxa can't change slides.", "presentation-app-not-reachable"],
    // ProPresenter was chosen, the reconnect at start failed: the keystroke default is connected.
    [6, { chosen: "pro_presenter7_rest", presenter: { kind: "keystroke", display_name: "Keystroke (any app)", connected: true } }, "red", "Your presentation app not found. Voxxa can't change slides.", "presentation-app-not-reachable"],
    [7, { state: "blank_hold" }, "amber", "Hearing talking, not a song. The screen stays blank."],
    // V21, T-06 (FD-28): get_status.heard_voice false (no VAD voice this session) says so plainly in every
    // following state, with the mic runbook; true keeps each state's own row.
    [7, { state: "blank_hold", heardVoice: false }, "amber", "No audio source detected yet.", "no-audio-device"],
    [7, { state: "singing", heardVoice: false, isBlank: false, song }, "amber", "No audio source detected yet.", "no-audio-device"],
    [7, { state: "inter_verse_silence", heardVoice: false, isBlank: false, song }, "amber", "No audio source detected yet.", "no-audio-device"],
    [7, { state: "blank_hold", heardVoice: true }, "amber", "Hearing talking, not a song. The screen stays blank."],
    [8, { state: "singing", isBlank: true, song }, "amber", "The screen is blank. It comes back when the song does."],
    [9, { state: "singing", isBlank: false, song }, "green", "Following Alpha Bravo, slide 2 of 6."],
    [9, { state: "inter_verse_silence", isBlank: false, song }, "green", "Following Alpha Bravo, slide 2 of 6."],
    [9, { state: "singing", isBlank: false }, "green", "Following the song."],
    [10, { state: "listening" }, "amber", "Listening. Waiting for a song from the list."],
    [10, { state: null, isBlank: false }, "amber", "Listening. Waiting for a song from the list."],
  ];
  for (const [row, over, colour, sentence, runbook] of rows) {
    assert.deepEqual(light(over), runbook ? [colour, sentence, runbook] : [colour, sentence], `row ${row}: ${JSON.stringify(over)}`);
  }
});

test("first matching row wins", () => {
  // A lost mic beats being off, a presenter error and a song on screen.
  assert.equal(light({ micLost: true, running: false, presenterError: "x", state: "singing", song })[0], "red");
  assert.match(light({ micLost: true, running: false })[1], /mic/);
  // Off beats every listening-only row, even with stale errors and states.
  for (const over of [{ presenterError: "x" }, { presenter: { connected: false } }, { state: "singing", isBlank: false, song }, { state: "blank_hold" }]) {
    assert.equal(light({ running: false, ...over })[0], "grey", JSON.stringify(over));
  }
  // No setlist is reported before no model.
  assert.match(light({ running: false, setlist: false, model: false })[1], /songs/);
  // A refused send beats a disconnected presenter and a song on screen.
  assert.match(light({ presenterError: "x", presenter: { connected: false }, state: "singing", isBlank: false, song })[1], /didn't take/);
  // Not connected beats blank_hold and green.
  assert.equal(light({ presenter: { connected: false }, state: "singing", isBlank: false, song })[0], "red");
  // blank_hold is amber even when is_blank is false.
  assert.equal(light({ state: "blank_hold", isBlank: false, song })[0], "amber");
  // The app last chosen is the one connected: not row 6.
  assert.equal(light({ chosen: "pro_presenter7_rest" })[0], "amber");
  // A missing presenter counts as not connected.
  assert.deepEqual(light({ presenter: null }), ["red", "Your presentation app not found. Voxxa can't change slides.", "presentation-app-not-reachable"]);
});

test("every light colour is one of the four", () => {
  const states = [null, "listening", "singing", "inter_verse_silence", "blank_hold"];
  for (const running of [false, true]) for (const state of states) for (const isBlank of [false, true]) for (const micLost of [false, true]) {
    const [c, s] = light({ running, state, isBlank, micLost, song });
    assert.ok(["grey", "amber", "green", "red"].includes(c));
    assert.ok(s.length > 10 && s.endsWith("."), s);
    if (!running && !micLost) assert.equal(c, "grey");
    if (c === "green") assert.ok(running && !isBlank && (state === "singing" || state === "inter_verse_silence"));
  }
});

// ADR-018 § 7: rows 1, 3, 5 and 6 link a runbook, and each one is a file in the repository
// (the backend opens it on GitHub; src-tauri/tests/help_bundle.rs checks its own list).
test("each runbook link resolves to a file in docs/runbooks", () => {
  assert.deepEqual(Object.values(RUNBOOKS).sort(), ["model-missing", "no-audio-device", "presentation-app-not-reachable"]);
  for (const name of Object.values(RUNBOOKS)) {
    assert.ok(fs.existsSync(new URL(`../../docs/runbooks/${name}.md`, import.meta.url)), `docs/runbooks/${name}.md`);
  }
  const states = [null, "listening", "singing", "blank_hold"];
  const linked = new Set();
  for (const over of [{ micLost: true }, { running: false, model: false }, { presenterError: "x" }, { presenter: null }, ...states.map((state) => ({ state }))]) {
    const [colour, , runbook] = light(over);
    if (runbook) linked.add(runbook);
    if (colour === "red") assert.ok(runbook, `every red row links a runbook: ${JSON.stringify(over)}`);
  }
  assert.equal(linked.size, 3);
});

test("appName drops the bracketed detail", () => {
  assert.equal(appName({ display_name: "OpenLP (Web Remote v2)" }), "OpenLP");
  assert.equal(appName({ display_name: "FreeShow" }), "FreeShow");
  assert.equal(appName(undefined), "Your presentation app");
});

test("songPosition counts slides inside the song", () => {
  const songs = [
    { title: "Alpha", slides: [{}, {}, {}] },
    { title: "Bravo", slides: [{}, {}] },
    { title: "", slides: [{}] },
  ];
  assert.deepEqual(songPosition(songs, 0), { song: 1, songs: 3, title: "Alpha", slide: 1, slides: 3 });
  assert.deepEqual(songPosition(songs, 2), { song: 1, songs: 3, title: "Alpha", slide: 3, slides: 3 });
  assert.deepEqual(songPosition(songs, 3), { song: 2, songs: 3, title: "Bravo", slide: 1, slides: 2 });
  assert.deepEqual(songPosition(songs, 4), { song: 2, songs: 3, title: "Bravo", slide: 2, slides: 2 });
  assert.deepEqual(songPosition(songs, 5), { song: 3, songs: 3, title: "Song 3", slide: 1, slides: 1 });
  assert.equal(songPosition(songs, null), null);
  assert.equal(songPosition(songs, undefined), null);
  assert.equal(songPosition(songs, 6), null);
  // No setlist known to the GUI (e.g. after a reload): the backend's title only.
  assert.deepEqual(songPosition([], 4, "Charlie"), { song: 0, songs: 0, title: "Charlie", slide: 0, slides: 0 });
  // That fallback has no position inside the song, so row 9 says "Following the song."
  // (a webview reload loses the page's songs while the backend keeps following).
  for (const state of ["singing", "inter_verse_silence"]) {
    assert.deepEqual(light({ state, isBlank: false, song: songPosition([], 6, "Charlie") }), ["green", "Following the song."]);
  }
});

test("testVerdict: the 20-second test", () => {
  const good = { started: true, lost: false, maxRms: 0.2, words: 3, advanced: 1, refused: 0 };
  assert.deepEqual(testVerdict(good), [true, "Voxxa followed the song and changed the slide. You're ready."]);
  // Words but no slide change: refused by the presentation app, or no song recognised.
  assert.match(testVerdict({ ...good, advanced: 0, refused: 2 })[1], /^Voxxa recognised the song, but your presentation app didn't take the slide\. Click into/);
  assert.equal(testVerdict({ ...good, advanced: 0, refused: 2 })[0], false);
  assert.deepEqual(testVerdict({ ...good, advanced: 0 }), [false, "I hear words but didn't recognise a song from the list. Play a song that is loaded."]);
  // One slide change that went through is green, even after a refused one.
  assert.equal(testVerdict({ ...good, advanced: 1, refused: 1 })[0], true);
  assert.match(testVerdict({ ...good, started: false })[1], /didn't start/);
  assert.match(testVerdict({ ...good, lost: true })[1], /stopped/);
  assert.match(testVerdict({ ...good, maxRms: SOUND_RMS / 2 })[1], /couldn't hear/);
  assert.equal(testVerdict({ ...good, maxRms: SOUND_RMS })[0], true);
  assert.match(testVerdict({ ...good, words: 0 })[1], /no words/);
  // Order: not started beats everything; a lost mic beats silence.
  assert.match(testVerdict({ started: false, lost: true, maxRms: 0, words: 0 })[1], /didn't start/);
  assert.match(testVerdict({ started: true, lost: true, maxRms: 0, words: 0 })[1], /stopped/);
  assert.equal(testVerdict({ started: true, lost: false, maxRms: 0, words: 5, advanced: 1 })[0], false);
  assert.match(testVerdict({ ...good, words: 0, advanced: 0, refused: 1 })[1], /no words/);
});

// ADR-019 §§ 2-4: WorshipTools Presenter. Placeholder titles only.
const wt = { kind: "keystroke", connected: true, display_name: "Keystroke (any app)", capabilities: { can_blank: false, can_goto_slide: false, can_query_state: false } };
const wtLight = (over) => light({ presenter: wt, chosen: "keystroke", profile: "worship_tools_presenter", ...over });

test("the WorshipTools guard and the song-change ask are amber, word for word", () => {
  for (const ask of ["Bring WorshipTools Presenter to the front.", 'Put "Song A" live in Presenter.', 'Put "Song B (Live)" live in Presenter.']) {
    assert.deepEqual(wtLight({ presenterError: ask, state: "singing", isBlank: false, song }), ["amber", ask]);
    assert.deepEqual(light({ presenterError: ask }), ["amber", ask], "whatever app is connected");
    assert.ok(AMBER_ASKS.test(ask));
  }
  // Anything else stays the red row with its runbook, look-alikes included.
  for (const other of ["presenter not connected", "Bring WorshipTools Presenter to the front", 'enigo key: Put "Song A" live in Presenter.', "focus your presentation app: Voxxa's own window has the keyboard"]) {
    const [colour, sentence, runbook] = wtLight({ presenterError: other });
    assert.equal(colour, "red", other);
    assert.match(sentence, /didn't take the last slide change/);
    assert.equal(runbook, "presentation-app-not-reachable");
  }
  // A delivered slide clears the ask (simple.js clears presenterError on slide-advanced).
  assert.deepEqual(wtLight({ state: "singing", isBlank: false, song }), ["green", "Following Alpha Bravo, slide 2 of 6."]);
});

test("can_blank false: the blank rows say Voxxa can't clear the screen", () => {
  const cant = "Voxxa can't clear WorshipTools Presenter's screen, so the slide stays up.";
  assert.deepEqual(wtLight({ state: "blank_hold" }), ["amber", `Hearing talking, not a song. ${cant}`]);
  assert.deepEqual(wtLight({ state: "singing", isBlank: true, song }), ["amber", cant]);
  // Another driver without a blank (ProPresenter 6/7 WebSocket) is named by the app.
  const ws = { kind: "pro_presenter7_ws", connected: true, display_name: "ProPresenter 7.0–7.8 (WebSocket)", capabilities: { can_blank: false } };
  assert.equal(light({ presenter: ws, state: "blank_hold" })[1], "Hearing talking, not a song. Voxxa can't clear ProPresenter 7.0–7.8's screen, so the slide stays up.");
  // A driver that can blank, or reports nothing, keeps ADR-017's sentences.
  for (const capabilities of [{ can_blank: true }, {}, undefined]) {
    assert.deepEqual(light({ presenter: { ...pro, capabilities }, state: "blank_hold" }), ["amber", "Hearing talking, not a song. The screen stays blank."]);
  }
});
