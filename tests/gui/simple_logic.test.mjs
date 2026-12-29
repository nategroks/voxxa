// Simple mode's pure logic. Run: node --test tests/gui/simple_logic.test.mjs
// Mock data uses placeholder words only.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { appName, canSeek, STATES, stateOf, songPosition, testVerdict, SOUND_RMS, RUNBOOKS, AMBER_ASKS, inManual, refusedNotice, markMoving, SOUND_WINDOW_MS, MARK_MAX_MS, badgeWord, badgeClass } from "../../src/simple/logic.js";
import { HOLD, WATCHDOG } from "../../src/health/logic.js";
import { initial, GOT_IT } from "../../src/run/logic.js";

const pro = { kind: "pro_presenter7_rest", connected: true, display_name: "ProPresenter 7.9+ (REST API)" };
const song = { title: "Alpha Bravo", slide: 2, slides: 6 };
// A healthy listening session; each row below changes one input.
const base = { ...initial(), running: true, setlist: true, model: true, state: "listening", isBlank: true, presenter: pro, presenterError: null, micLost: false, song: null };
const light = (over) => stateOf({ ...base, ...over }).slice(1);

// Each state's big word and the line under it come from one row.
const TALK = ["No song right now", "The big screen stays empty until I hear one of today's songs. That's normal."];
const NO_SOUND = ["No sound yet", "That's fine until they sing. If they're singing now, tell your sound person."];
const WORK = ["I'm changing slides", "Alpha Bravo, slide 2 of 6"];
// Only in FreeShow voxxa puts a song up itself; everywhere else a person puts the first one up.
const READY = ["I'm ready", "When they sing one of today's songs, I'll change the slides."];
const READY_OTHER = ["I'm ready", "Put the first song up. When they sing it, I'll change the slides."];
const free = { kind: "free_show", connected: true, display_name: "FreeShow" };
test("the status table, one case per row", () => {
  const rows = [
    [1, { micLost: true }, "red", ["I've stopped", "I lost the sound, so you're in charge now. Tell your sound person, then press “Songs”."], "no-audio-device"],
    [2, { running: false, setlist: false }, "grey", ["I'm off", "I don't have today's songs yet. Press “Choose today's songs”."]],
    [3, { running: false, model: false }, "grey", ["I'm off", "I need one file first. Press “Advanced mode”, then “Set-up”, and do step 3."], "model-missing"],
    [4, { running: false }, "grey", ["I'm off", "You're in charge of the slides. To turn me on, open “Songs”."]],
    // The graphics card is being tried: past 10 s the line says how long that takes.
    [4, { running: false, getting: 1200 }, "grey", ["One moment", "I'm getting ready."]],
    [4, { running: false, getting: 12000 }, "grey", ["One moment", "I'm getting ready for this PC. This takes about 30 seconds, only once."]],
    // The app's own reason is in the notice (main.js); the line says what to do, whatever the reason.
    ...["connection refused", true, " "].map((presenterError) => [5, { presenterError }, "red", ["Please take over", "ProPresenter 7.9+ didn't change the slide. If it's open, use “Next” or “Back one”."], "presentation-app-not-reachable"]),
    [6, { presenter: { ...pro, connected: false } }, "red", ["No slides app", "I can't reach ProPresenter 7.9+, so I can't change slides. Is it open?"], "presentation-app-not-reachable"],
    // FreeShow was chosen, the reconnect at start failed: the keystroke default is connected, and the line names FreeShow.
    [6, { app: "FreeShow", chosen: "free_show", presenter: { kind: "keystroke", display_name: "Keystroke (any app)", connected: true } }, "red", ["No slides app", "I can't reach FreeShow, so I can't change slides. Is it open?"], "presentation-app-not-reachable"],
    // It is open and refused the password: the way to the field, not the question.
    [6, { app: "FreeShow", chosen: "free_show", password: true, presenter: { kind: "keystroke", display_name: "Keystroke (any app)", connected: true } }, "red", ["No slides app", "FreeShow won't take my password, so I can't change slides. Press “Advanced mode”, then “Settings”. Type it again and press “Connect”."], "presentation-app-not-reachable"],
    [7, { state: "blank_hold" }, "amber", TALK],
    // get_status.heard_voice false (no VAD voice this session) says so plainly in every
    // following state, with the mic runbook; true keeps each state's own row.
    [7, { state: "blank_hold", heardVoice: false }, "amber", NO_SOUND, "no-audio-device"],
    [7, { state: "singing", heardVoice: false, isBlank: false, song }, "amber", NO_SOUND, "no-audio-device"],
    [7, { state: "inter_verse_silence", heardVoice: false, isBlank: false, song }, "amber", NO_SOUND, "no-audio-device"],
    [7, { state: "blank_hold", heardVoice: true }, "amber", TALK],
    [8, { state: "singing", isBlank: true, song }, "amber", ["I'm waiting", "The big screen is empty. The words come back when they sing."]],
    [9, { state: "singing", isBlank: false, song }, "green", WORK],
    [9, { state: "inter_verse_silence", isBlank: false, song }, "green", WORK],
    [9, { state: "singing", isBlank: false }, "green", ["I'm changing slides", ""]],
    [10, { state: "listening", presenter: free }, "amber", READY],
    [10, { state: null, isBlank: false, presenter: free }, "amber", READY],
    [10, { state: "listening" }, "amber", READY_OTHER],
    [10, { presenter: { kind: "keystroke", connected: true }, chosen: "keystroke" }, "amber", READY_OTHER],
  ];
  for (const [row, over, colour, said, runbook] of rows) {
    assert.deepEqual(light(over), [colour, ...said, ...(runbook ? [runbook] : [])], `row ${row}: ${JSON.stringify(over)}`);
  }
  assert.equal(stateOf(base)[0], "wait"); // what the working mark goes by
});

test("first matching row wins", () => {
  // A lost mic beats being off, a presenter error and a song on screen.
  assert.equal(light({ micLost: true, running: false, presenterError: "x", state: "singing", song })[0], "red");
  assert.match(light({ micLost: true, running: false })[2], /^I lost the sound/);
  // Off beats every listening-only row, even with stale errors and states.
  for (const over of [{ presenterError: "x" }, { presenter: { connected: false } }, { state: "singing", isBlank: false, song }, { state: "blank_hold" }]) {
    assert.equal(light({ running: false, ...over })[0], "grey", JSON.stringify(over));
  }
  // No setlist is reported before no model.
  assert.match(light({ running: false, setlist: false, model: false })[2], /songs/);
  // A refused send beats a disconnected presenter and a song on screen.
  assert.match(light({ presenterError: "x", presenter: { connected: false }, state: "singing", isBlank: false, song })[2], /didn't change the slide/);
  // Not connected beats blank_hold and green.
  assert.equal(light({ presenter: { connected: false }, state: "singing", isBlank: false, song })[0], "red");
  // blank_hold is amber even when is_blank is false.
  assert.equal(light({ state: "blank_hold", isBlank: false, song })[0], "amber");
  // The app last chosen is the one connected: not row 6.
  assert.equal(light({ chosen: "pro_presenter7_rest" })[0], "amber");
  // A missing presenter counts as not connected, and an app nobody named is "your slides app".
  assert.deepEqual(light({ presenter: null }), ["red", "No slides app", "I can't reach your slides app, so I can't change slides. Is it open?", "presentation-app-not-reachable"]);
  assert.equal(light({ presenter: null, presenterError: true })[2], "Your slides app didn't change the slide. If it's open, use “Next” or “Back one”.");
});

// One state, one voice: every state a person can meet, in the order they speak, with the ways into it. A way names only what has
// to be so, thus two states can hold at the same time when no input would need two values.
const WAYS = [
  ["mic-gone", { micLost: true }],
  ["getting", { running: false, getting: 1200 }],
  ["app-gone", { running: false, looked: true, presenter: { connected: false } }],
  ["app-gone", { running: false, looked: true, chosen: "free_show", app: "FreeShow" }],
  ["off-nosongs", { running: false, setlist: false }],
  ["x-nofile", { running: false, model: false }],
  ["off", { running: false }],
  ["you", { running: true, following: 2 }],
  ["app-ask", { running: true, presenterError: "Bring WorshipTools Presenter to the front." }],
  ["app-no", { running: true, presenterError: "connection refused" }],
  ["app-gone", { running: true, presenter: { connected: false } }],
  ["app-gone", { running: true, chosen: "free_show", app: "FreeShow" }],
  ["hold", { running: true, following: 1, watchdog: true, holdReason: 3 }],
  ["hold", { running: true, following: 1, watchdog: true, holdReason: 4 }],
  ["hold", { running: true, following: 1, watchdog: true, holdReason: 5 }],
  ["unsure", { running: true, uncertain: true }],
  ["unsure", { running: true, certainty: 1 }],
  ["lost", { running: true, certainty: 0 }],
  ["music", { running: true, following: 1, watchdog: true, holdReason: 6 }],
  ["wait-nosound", { running: true, state: "blank_hold", heardVoice: false }],
  ["wait-nosound", { running: true, state: "singing", heardVoice: false }],
  ["x-noclear", { running: true, state: "blank_hold", presenter: { capabilities: { can_blank: false } } }],
  ["x-noclear", { running: true, state: "singing", isBlank: true, presenter: { capabilities: { can_blank: false } } }],
  ["x-empty", { running: true, state: "singing", isBlank: true }],
  ["talk", { running: true, state: "blank_hold" }],
  ["got-it", { running: true, manual: 2 }],
  ["wait", { running: true, state: "listening" }],
  ["card-gone", { running: true, state: "singing", isBlank: false, cardFailed: true }],
  ["work-new", { running: true, state: "singing", isBlank: false, unsure: true }],
  ["work", { running: true, state: "singing", isBlank: false }],
];
const flat = (way) => Object.entries(way).flatMap(([k, v]) => (k === "presenter" ? Object.entries(v).map(([f, x]) => [`presenter.${f}`, x]) : [[k, v]]));
// Both at once, or null when they can't be.
function both(a, b) {
  const s = { ...base, presenter: { ...pro } }, set = {};
  for (const [k, v] of [...flat(a), ...flat(b)]) {
    if (k in set && JSON.stringify(set[k]) !== JSON.stringify(v)) return null;
    set[k] = v;
    if (k.startsWith("presenter.")) s.presenter[k.slice(10)] = v; else s[k] = v;
  }
  return s;
}

test("one state, one voice: of every two states that can hold at the same time the first of the table speaks", () => {
  const order = [...new Set(WAYS.map(([id]) => id))];
  assert.deepEqual([...new Set(STATES.map(([id]) => id))], order, "the table, in this order");
  let pairs = 0;
  WAYS.forEach(([id, way], i) => {
    const [alone, , word] = stateOf(both(way, way));
    assert.equal(alone, id, `${id} alone: ${JSON.stringify(way)}`);
    assert.ok(word, `${id} has a big word`);
    for (const [other, too] of WAYS.slice(i + 1)) {
      const s = both(way, too);
      if (!s) continue;
      pairs += 1;
      assert.equal(stateOf(s)[0], id, `${id} before ${other}: ${JSON.stringify([way, too])}`);
    }
  });
  assert.ok(pairs > 150, `${pairs} pairs`);
});

test("no line that says voxxa goes on by itself hides \"You're in charge\" or \"Please take over\"", () => {
  const talk = { state: "blank_hold" }, noSound = { state: "blank_hold", heardVoice: false }, music = { watchdog: true, holdReason: 6 };
  for (const over of [talk, noSound, music, { state: "singing", isBlank: true }, { manual: 2 }, { presenterError: "x" }, { presenter: null }]) {
    assert.deepEqual(light({ ...over, following: 2 }), HOLD.stopped(), JSON.stringify(over));
    assert.equal(light({ ...over, following: 2 })[1], "You're in charge");
  }
  for (const over of [talk, noSound, { ...music, following: 1 }]) for (const lost of [{ uncertain: true }, { certainty: 1 }, { certainty: 0 }]) {
    assert.equal(light({ ...over, ...lost })[1], "Please take over", JSON.stringify([over, lost]));
  }
});

// Next and Back one in voxxa's window do nothing in an app that only gets key presses: the keys would land in voxxa's own window.
test("an app that only gets key presses: no state asks for Next or Back one, each that needs a hand names the pedal", () => {
  const typed = (way) => { const s = both(way, way); return stateOf({ ...s, presenter: { ...s.presenter, kind: "keystroke" }, app: "Alpha App" }); };
  const pedal = [];
  for (const [id, way] of WAYS) {
    if (way.chosen) continue; // another app is saved than the one in use
    const [, , word, line] = typed(way);
    assert.ok(!/“(Next|Back one)”/.test(line), `${id}: ${line}`);
    if (/your pedal/.test(line)) pedal.push(`${word}: ${line}`);
  }
  assert.deepEqual(pedal, [
    "Please take over: Alpha App didn't change the slide. Click the top of its window, then use your pedal.",
    "I can't hear: The slide stays up. If they're singing, take over with your pedal and tell your sound person.",
    "I can't make out the words: If the slide is wrong, take over with your pedal.",
    "I'm behind: This PC is slow right now. If the slide is wrong, take over with your pedal.",
    "Please take over: This slide may be wrong, so I've stopped. Use your pedal when it needs to change.",
    "Please take over: This slide may be wrong, so I've stopped. Use your pedal when it needs to change.",
    "Please take over: I've lost my place, so I've stopped. Use your pedal.",
  ]);
});

const UNSURE = ["amber", "Please take over", "This slide may be wrong, so I've stopped. Press “Next” or “Back one” when it needs to change."];
const LOST = ["amber", "Please take over", "I've lost my place, so I've stopped. Use “Next” and “Back one”."];
test("the holds and the moves by hand, word for word", () => {
  const up = { state: "singing", isBlank: false, song };
  assert.deepEqual(light({ ...up, following: 2 }), HOLD.stopped());
  for (const why of [3, 4, 5]) assert.deepEqual(light({ ...up, following: 1, watchdog: true, holdReason: why }), WATCHDOG[why](song));
  assert.deepEqual(light({ ...up, following: 1, watchdog: true, holdReason: 6 }), WATCHDOG[6](song));
  assert.deepEqual(light({ following: 1, watchdog: true, holdReason: 6 }), WATCHDOG[6](null), "no slide is up yet: none is named");
  assert.deepEqual(light({ ...up, following: 1, watchdog: true }), WATCHDOG[5](song), "a hold with no reason of its own is the slow PC's");
  for (const over of [{ certainty: 1 }, { uncertain: true }]) assert.deepEqual(light({ ...up, ...over }), UNSURE);
  assert.deepEqual(light({ ...up, certainty: 0 }), LOST);
  for (const over of [up, {}, { ...up, unsure: true }]) assert.deepEqual(light({ ...over, manual: 2 }), ["green", "I'm changing slides", GOT_IT]);
  // Green, as every song that voxxa moves: it does change the slides of a song that it does not know well.
  assert.deepEqual(light({ ...up, unsure: true }), ["green", "I'm changing slides", "I don't know this song well yet, so keep an eye on the screen."]);
  // What the card knows of an old session says nothing once voxxa is off.
  assert.equal(light({ running: false, following: 2, watchdog: true, uncertain: true })[1], "I'm off");
});

test("every light colour is one of the four", () => {
  const states = [null, "listening", "singing", "inter_verse_silence", "blank_hold"];
  for (const running of [false, true]) for (const state of states) for (const isBlank of [false, true]) for (const micLost of [false, true]) {
    const [c, word, s] = light({ running, state, isBlank, micLost, song });
    assert.ok(["grey", "amber", "green", "red"].includes(c));
    assert.ok(typeof word === "string" && s.length > 10 && (s.endsWith(".") || s === WORK[1]), s);
    if (!running && !micLost) assert.equal(c, "grey");
    if (c === "green") assert.ok(running && !isBlank && (state === "singing" || state === "inter_verse_silence"));
  }
});

// Rows 1, 3, 5 and 6 link a runbook, and each one is a file in the repository
// (the backend opens it on GitHub; src-tauri/tests/help_bundle.rs checks its own list).
test("each runbook link resolves to a file in docs/runbooks", () => {
  assert.deepEqual(Object.values(RUNBOOKS).sort(), ["model-missing", "no-audio-device", "presentation-app-not-reachable"]);
  for (const name of Object.values(RUNBOOKS)) {
    assert.ok(fs.existsSync(new URL(`../../docs/runbooks/${name}.md`, import.meta.url)), `docs/runbooks/${name}.md`);
  }
  const states = [null, "listening", "singing", "blank_hold"];
  const linked = new Set();
  for (const over of [{ micLost: true }, { running: false, model: false }, { presenterError: "x" }, { presenter: null }, ...states.map((state) => ({ state }))]) {
    const [colour, , , runbook] = light(over);
    if (runbook) linked.add(runbook);
    if (colour === "red") assert.ok(runbook, `every red row links a runbook: ${JSON.stringify(over)}`);
  }
  assert.equal(linked.size, 3);
});

test("appName drops the bracketed detail", () => {
  assert.equal(appName({ display_name: "OpenLP (Web Remote v2)" }), "OpenLP");
  assert.equal(appName({ display_name: "FreeShow" }), "FreeShow");
  assert.equal(appName(undefined), "your slides app");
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
  // That fallback has no position inside the song, so row 9 says the title alone
  // (a webview reload loses the page's songs while the backend keeps following).
  for (const state of ["singing", "inter_verse_silence"]) {
    assert.deepEqual(light({ state, isBlank: false, song: songPosition([], 6, "Charlie") }), ["green", "I'm changing slides", "Charlie"]);
  }
});

// The window opens before the first search for the saved app has ended: until then nothing is known, and nothing is said.
test("while voxxa is off it says that the slides app is not there only after it has looked", () => {
  const off = { running: false, chosen: "free_show", app: "FreeShow", presenter: pro };
  assert.equal(stateOf({ ...base, ...off })[0], "off");
  assert.deepEqual(stateOf({ ...base, ...off, looked: true }), ["app-gone", "red", "No slides app", "I can't reach FreeShow, so I can't change slides. Is it open?", RUNBOOKS.app]);
  assert.equal(stateOf({ ...base, ...off, looked: true, presenter: free })[0], "off");
});

test("voxxa looks by itself for a saved app that it can connect to alone", () => {
  assert.ok(canSeek({ kind: "free_show" }));
  assert.ok(canSeek({ kind: "keystroke", keystroke_profile: "worship_tools_presenter" }));
  for (const not of [null, {}, { kind: "keystroke" }, { kind: "keystroke", keystroke_profile: "universal" }, { kind: "pro_presenter7_ws" }, { kind: "open_lp_v2", username: "a" }]) {
    assert.ok(!canSeek(not), JSON.stringify(not));
  }
});

test("testVerdict: the 20-second test", () => {
  const good = { started: true, lost: false, maxRms: 0.2, words: 3, advanced: 1, noted: 0, refused: 0 };
  // Only a person sees the big screen, so the good end asks.
  assert.deepEqual(testVerdict(good), [true, "I heard the song. Is its slide on the big screen? Then you're ready. If not, press “Try again”."]);
  // Words but no slide change: refused by the presentation app, or no song recognised.
  assert.deepEqual(testVerdict({ ...good, advanced: 0, refused: 2 }), [false, "I knew the song, but the slide didn't change. Press “Try again”, then click on your slides app right away."]);
  assert.deepEqual(testVerdict({ ...good, advanced: 0 }), [false, "I heard words, but not one of today's songs. Play a song from today's list and press “Try again”."]);
  // An app that is moved step by step gets no key for the first song: voxxa only notes the place, so nothing changed.
  assert.deepEqual(testVerdict({ ...good, advanced: 0, noted: 1 }), testVerdict({ ...good, advanced: 0, refused: 2 }));
  // One slide change that went through is green, even after a refused or a noted one.
  assert.equal(testVerdict({ ...good, advanced: 1, refused: 1, noted: 1 })[0], true);
  const notStarted = "The test didn't start. Read the message at the bottom of the window. Then press “Try again”.";
  const noMic = "I lost the microphone. Check the cable, then press “Try again”.";
  const silent = "I didn't hear anything. Turn the sound up and press “Try again”. Still nothing? Go back to step 1 and choose another name.";
  const noWords = "I heard sound but no words. Play it louder, or skip to the singing. Then press “Try again”.";
  assert.deepEqual(testVerdict({ ...good, started: false }), [false, notStarted]);
  assert.deepEqual(testVerdict({ ...good, lost: true }), [false, noMic]);
  assert.deepEqual(testVerdict({ ...good, maxRms: SOUND_RMS / 2 }), [false, silent]);
  assert.equal(testVerdict({ ...good, maxRms: SOUND_RMS })[0], true);
  assert.deepEqual(testVerdict({ ...good, words: 0 }), [false, noWords]);
  // Order: not started beats everything; a lost mic beats silence.
  assert.equal(testVerdict({ started: false, lost: true, maxRms: 0, words: 0 })[1], notStarted);
  assert.equal(testVerdict({ started: true, lost: true, maxRms: 0, words: 0 })[1], noMic);
  assert.equal(testVerdict({ started: true, lost: false, maxRms: 0, words: 5, advanced: 1 })[0], false);
  assert.equal(testVerdict({ ...good, words: 0, advanced: 0, refused: 1 })[1], noWords);
});

// WorshipTools Presenter. Placeholder titles only.
const wt = { kind: "keystroke", connected: true, display_name: "Keystroke (any app)", capabilities: { can_blank: false, can_goto_slide: false, can_query_state: false } };
const wtLight = (over) => light({ presenter: wt, chosen: "keystroke", app: "WorshipTools Presenter", ...over });

const OPEN_SONG = "In ProPresenter 7.9+, open “Song A” and click its first slide. Then I'll go on.";
test("in Manual the ask keeps what the person does and leaves out that voxxa goes on", () => {
  assert.equal(inManual(OPEN_SONG), "In ProPresenter 7.9+, open “Song A” and click its first slide.");
  for (const other of ["Bring WorshipTools Presenter to the front.", "FreeShow didn't change the slide. If it's open, use “Next” or “Back one”."]) assert.equal(inManual(other), other);
});

test("the notice of a refused key says that voxxa goes on only while it changes slides", () => {
  const says = (over) => refusedNotice({ presenter: wt, running: true, following: 0, presenterError: OPEN_SONG, ...over });
  assert.deepEqual(says({}), [OPEN_SONG, "info"]);
  for (const over of [{ running: false }, { following: 2 }]) assert.deepEqual(says(over), [inManual(OPEN_SONG), "info"], JSON.stringify(over));
});

test("the WorshipTools guard and the song-change ask are amber, word for word", () => {
  for (const ask of ["Bring WorshipTools Presenter to the front.", 'Put "Song A" live in Presenter.', 'Put "Song B (Live)" live in Presenter.']) {
    assert.deepEqual(wtLight({ presenterError: ask, state: "singing", isBlank: false, song }), ["amber", "I'm waiting", ask]);
    assert.deepEqual(light({ presenterError: ask }), ["amber", "I'm waiting", ask], "whatever app is connected");
    assert.ok(AMBER_ASKS.test(ask));
  }
  // A song that voxxa cannot open by itself (presenters/mod.rs, open_song).
  for (const ask of [OPEN_SONG, "In ProPresenter 7.9+, open “Song “B” (Live)” and click its first slide. Then I'll go on.", "In FreeShow, open “Song A”. Then press “Let voxxa change slides”."]) {
    assert.deepEqual(light({ presenterError: ask, state: "singing", isBlank: false, song }), ["amber", "I'm waiting", ask]);
  }
  // Anything else stays the red row with its runbook, look-alikes included.
  for (const other of ["In ProPresenter 7.9+, open “Song A”", 'select "Song A" in your presentation app', "presenter not connected", "Bring WorshipTools Presenter to the front", 'enigo key: Put "Song A" live in Presenter.', "Click your slides app first. I can only change its slides while its window is in front."]) {
    const [colour, , sentence, runbook] = wtLight({ presenterError: other });
    assert.equal(colour, "red", other);
    assert.match(sentence, /^WorshipTools Presenter didn't change the slide\./);
    assert.equal(runbook, "presentation-app-not-reachable");
  }
  // A delivered slide clears the ask (simple.js clears presenterError on slide-advanced).
  assert.deepEqual(wtLight({ state: "singing", isBlank: false, song }), ["green", ...WORK]);
});

test("can_blank false: the blank rows say that the last slide stays up", () => {
  const cant = ["amber", "No song right now", "I can't empty the screen in WorshipTools Presenter, so the last slide stays up."];
  assert.deepEqual(wtLight({ state: "blank_hold" }), cant);
  assert.deepEqual(wtLight({ state: "singing", isBlank: true, song }), cant);
  // Another driver without a blank (ProPresenter 6/7 WebSocket) is named by the app.
  const ws = { kind: "pro_presenter7_ws", connected: true, display_name: "ProPresenter 7.0–7.8 (WebSocket)", capabilities: { can_blank: false } };
  assert.equal(light({ presenter: ws, state: "blank_hold" })[2], "I can't empty the screen in ProPresenter 7.0–7.8, so the last slide stays up.");
  // A driver that can blank, or reports nothing, keeps the sentences.
  for (const capabilities of [{ can_blank: true }, {}, undefined]) {
    assert.deepEqual(light({ presenter: { ...pro, capabilities }, state: "blank_hold" }), ["amber", ...TALK]);
  }
});

// The working mark: it bobs in Listening only while sound was heard in
// the last 2 s and no song is caught, and never past 30 s of continuous Listening. Pure: the times are arguments.
test("the working mark moves only inside the sound window and under 30 s of Listening", () => {
  assert.equal(markMoving(10000, 9000, 0), true);
  assert.equal(markMoving(10000, 7900, 0), false); // sound older than SOUND_WINDOW_MS
  assert.equal(markMoving(31000, 30500, 0), false); // past MARK_MAX_MS since Listening began
  assert.equal(markMoving(10000, null, 0), false); // no sound yet
  assert.deepEqual([SOUND_WINDOW_MS, MARK_MAX_MS], [2000, 30000]);
});

// Advanced mode's badge and the console keep their own words; Manual comes first.
test("badgeWord and badgeClass: with Off in place of Ready (get_status's shape)", () => {
  const b = (over) => badgeWord({ is_running: true, following: 0, machine_state: "listening", heard_voice: true, hold_reason: 0, ...over });
  assert.equal(b({ is_running: false }), "Off");
  assert.equal(b({ following: 2 }), "Manual");
  assert.equal(b({ machine_state: "blank_hold", heard_voice: false }), "Holding (no signal)");
  assert.equal(b({ machine_state: "blank_hold" }), "Holding (interpreting signal)");
  assert.equal(b({ machine_state: "inter_verse_silence" }), "Holding (no signal)");
  assert.equal(b({ following: 1, hold_reason: 3 }), "Holding (no signal)");
  assert.equal(b({ following: 1, hold_reason: 4 }), "Holding (interpreting signal)");
  assert.equal(b({ machine_state: "singing" }), "Following");
  assert.deepEqual(["Off", "Following", "Listening", "Holding (no signal)", "Holding (interpreting signal)", "Manual"].map(badgeClass), ["ready", "listening", "listening", "hold", "hold", "hold"]);
});

test("while the graphics card is tried the status line says so, before anything else it could ask for", () => {
  assert.deepEqual(light({ running: false, setlist: false, model: false, getting: 1200 }), ["grey", "One moment", "I'm getting ready."]);
  assert.deepEqual(light({ running: false, model: false, getting: 24000 }), ["grey", "One moment", "I'm getting ready for this PC. This takes about 30 seconds, only once."]);
  assert.equal(light({ running: false, model: true, getting: null })[1], "I'm off");
});
