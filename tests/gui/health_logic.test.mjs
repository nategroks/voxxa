// The health page's words (src/health/logic.js) against the agreed list, word for word; the top-line rule, the Start rule and the three post-states.
// Run: node --test tests/gui/health_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { ROWS, TOP, HOLD, WATCHDOG, RUNBOOKS, TECH, REFRESH, STOP_ROW, SETTINGS, healthState, checking, techColour, songTitles, at, CHECK_FAILED, GUIDE_OPEN, HEARD, LEAVE, passLine, blocking, missed, notes, teach, earsRow, earsTech, gettingLine } from "../../src/health/logic.js";

const NAMES = ["Sound", "Slides app", "Songs", "Songs I know", "Pedal or key", "Saving"];
// The agreed list: row name, code, colour, sentence.
// The row's two numbers are given where a sentence carries them. Sentences marked new are the ones
// that came later.
const APPROVED = [
  ["Sound", 0, "green", "I can hear the sound well."],
  ["Sound", 1, "amber", "The sound is very quiet. That's fine if nobody is singing yet. If they are, ask your sound person to turn it up."],
  ["Sound", 2, "amber", "I hear a steady hum or music. If nobody is playing, please tell your sound person."],
  ["Sound", 3, "red", "No sound is reaching me, so I can't change slides. Ask your sound person to check the cable to this PC."],
  ["Sound", 5, "amber", "I may be using the wrong microphone. Ask your sound person which one is right. Then press “Open Settings” and choose it."],
  ["Songs", 0, "green", "I have 5 songs. The first one is Placeholder one.", 5],
  ["Songs", 2, "amber", "These songs are for December 20. If that isn't today, press “Change today's songs”.", 5],
  ["Songs", 3, "red", "I don't have today's songs yet. Press “Choose today's songs”."],
  ["Songs I know", 0, "green", "I know all of today's songs.", 1],
  ["Saving", 0, "green", "I can save my notes from today."],
  ["Saving", 3, "red", "The slides will work, but this PC may be full. After the service, tell the person who looks after it."],
];
const NEW = [
  ["Slides app", 2, "amber", "Other computers can reach FreeShow too. After the service, tell the person who looks after this PC."],
  ["Songs", 0, "green", "I have 1 song: Placeholder one.", 1],
  ["Songs I know", 2, "amber", "I'll look when I have today's songs."],
];
// The slides app by its own name: the code, what the page knows (the app's name, or null).
const FRONT = "I can only change slides while its window is in front. After any click here, click the top of its window.";
const APP_ROWS = [
  [0, "OpenSong", "green", "OpenSong, your slides app, is ready."],
  [0, null, "green", "Your slides app is ready."],
  [1, "WorshipTools Presenter", "amber", `WorshipTools Presenter is open. ${FRONT}`],
  [3, "OpenSong", "red", "I can't find OpenSong, your slides app. Open it, then press “Check again”."],
  [3, "WorshipTools Presenter", "red", "I can't find WorshipTools Presenter, your slides app. Open it, then press “Check again”."],
  [3, null, "red", "I can't find your slides app. Open it, then press “Check again”."],
  [4, "WorshipTools Presenter", "red", "WorshipTools Presenter was opened in a way that keeps me out. Close it and open it again. Then press “Check again”."],
  [5, "EasyWorship", "amber", `Is EasyWorship open? ${FRONT}`],
  [5, null, "amber", `Is your slides app open? ${FRONT}`],
  [9, "OpenSong", "red", "I'm set up for a different slides app. Press “Open Settings” and choose OpenSong."],
  [9, null, "red", "I'm set up for a different slides app. Press “Open Settings” and choose your slides app."],
];
// The songs that voxxa does not know well yet: how many, of how many. Their titles stand under the sentence.
const NEW_SONGS = [
  [2, 5, "I don't know 2 songs well yet, so I may miss a slide. Keep an eye on the screen during these:"],
  [1, 5, "I don't know 1 song well yet, so I may miss a slide. Keep an eye on the screen during this one:"],
  [5, 5, "I don't know today's songs well yet, so I may miss a slide. Keep an eye on the screen while they sing."],
  [1, 1, "I don't know 1 song well yet, so I may miss a slide. Keep an eye on the screen during this one:"],
];
// The Songs row against FreeShow now.
const SET_ROWS = [
  ["Songs", 6, "red", "I can't find the words to 2 songs in FreeShow. Ask the person who adds songs. Or press “I'll do this song” and change its slides yourself.", 2],
  ["Songs", 6, "red", "I can't find the words to this song in FreeShow. Ask the person who adds songs. Or press “I'll do this song” and change its slides yourself.", 1],
  ["Songs", 9, "red", "FreeShow didn't send me 2 songs in time. Press “Check again”.", 2],
  ["Songs", 9, "red", "FreeShow didn't send me 1 song in time. Press “Check again”.", 1],
  ["Songs", 7, "red", "3 songs were changed in FreeShow. Press “Refresh from FreeShow” to get the new words.", 3],
  ["Songs", 7, "red", "1 song was changed in FreeShow. Press “Refresh from FreeShow” to get the new words.", 1],
  ["Songs", 8, "amber", "4 slides have more than 3 lines. That's fine for today, but 2 or 3 lines work best.", 4],
  ["Songs", 8, "amber", "1 slide has more than 3 lines. That's fine for today, but 2 or 3 lines work best.", 1],
];

const row = (name) => ROWS.find((r) => r[0] === name);
// What the page knows of its songs: the first one's title, and the day they are for when that is not today.
const KNOWS = { title: "Placeholder one", day: "December 20" };
const named = (h, name) => h.rows.find((r) => r.name === name);

test("the six rows carry the approved sentences, word for word, with their colours", () => {
  assert.deepEqual(ROWS.map((r) => r[0]), NAMES);
  for (const [name, code, colour, sentence, v, x] of APPROVED) {
    assert.deepEqual(row(name)[2][code](v, x, KNOWS), [colour, sentence], `${name} ${code}`);
  }
});

test("while the check runs the band and every row say so, in no verdict's colour", () => {
  const c = checking();
  assert.deepEqual([c.top, c.colour, c.health], ["I'm checking everything. This takes up to 20 seconds.", "idle", 0]);
  assert.deepEqual(c.rows.map((r) => [r.name, r.colour, r.sentence]), NAMES.map((n) => [n, "idle", "Checking"]));
});

test("the pedal's row asks for a press, takes 'No, or not sure' as an answer, and lets the person take it back", () => {
  const ask = "Did someone show you a pedal or key that stops me? Press it now to test it.";
  const said = Object.entries(row("Pedal or key")[2]).map(([code, f]) => [Number(code), ...f()]);
  assert.deepEqual(said, [
    [0, "green", "It works. Press it any time to stop me."],
    [1, "amber", ask],
    [2, "green", "That's fine. The “STOP” button does the same."],
    [3, "red", "Your pedal or key didn't reach me. Use the “STOP” button today, and tell the person who looks after this PC."],
    [5, "grey", ask],
  ]);
  const h = (code) => healthState([[0, -12], [0, 1], [0, 5], [0, 1], [code], [0, 1]]);
  assert.deepEqual([0, 1, 2, 3, 5].map((code) => h(code).rows.find((r) => r.name === STOP_ROW).press), [null, "No, or not sure", "We do have one", null, "No, or not sure"]);
  assert.ok(h(5).rows.every((r) => r.name === "Pedal or key" || r.press === null));
  assert.deepEqual([h(5).top, h(2).top], [TOP.amber, TOP.green]);
});

test("while voxxa follows the singing the STOP key row does not ask: a press would really stop it", () => {
  const h = healthState([[0, -12], [0, 1], [0, 5], [0, 1], [5], [0, 1]], [], null, { without: STOP_ROW });
  assert.deepEqual([h.rows.map((r) => r.name), h.top], [NAMES.toSpliced(4, 1), TOP.green]);
  assert.deepEqual(checking(STOP_ROW).rows.map((r) => r.name), NAMES.toSpliced(4, 1));
});

test("the Slides app row names the app, and says what it cannot see when the app only gets key presses", () => {
  for (const [code, app, colour, sentence] of APP_ROWS) assert.deepEqual(row("Slides app")[2][code](1, null, { app }), [colour, sentence], `${code} ${app}`);
  const h = healthState([[0, -12], [3, 0], [0, 5], [0, 1], [0], [0, 1]], [], null, { app: "OpenSong" });
  assert.deepEqual([named(h, "Slides app").sentence, blocking(h), named(h, "Slides app").runbook], [APP_ROWS[3][3], APP_ROWS[3][3], RUNBOOKS.app]);
  const blind = healthState([[0, -12], [5, 0], [0, 5], [0, 1], [0], [0, 1]], [], null, { app: "EasyWorship" });
  assert.deepEqual([blind.top, named(blind, "Slides app").runbook], [TOP.amber, null]);
});

test("a row whose sentence says “Open Settings” has that button, to the list it means, and no other row has", () => {
  assert.deepEqual(SETTINGS, { Sound: { 5: "select-device" }, "Slides app": { 9: "select-presenter" } });
  assert.equal(healthState([]).rows.length, 6, "a check that failed has no answer for any row, and the page still says so");
  for (const [name, , codes] of ROWS) for (const code of Object.keys(codes).map(Number)) {
    const rows = NAMES.map((n) => [n === name ? code : 0, 1, 5]);
    const r = healthState(rows).rows.find((e) => e.name === name);
    assert.equal(!!r.settings, r.sentence.includes("“Open Settings”"), `${name} ${code}: ${r.sentence}`);
  }
});

test("Songs I know says how many songs voxxa does not know well yet, and to keep an eye on the screen", () => {
  for (const [v, x, sentence] of NEW_SONGS) assert.deepEqual(row("Songs I know")[2][1](v, x, {}), ["amber", sentence], `${v} of ${x}`);
  const h = healthState([[0, -12], [0, 1], [0, 5], [1, 2, 5], [0], [0, 1]]);
  assert.deepEqual([named(h, "Songs I know").sentence, h.top], [NEW_SONGS[0][2], TOP.amber]);
});

test("what a check notes: its yellow and red lines, each by its words, and the tech lead's by name and level", () => {
  const rows = (sound, saving = 0) => [[sound, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [5, 0, 0], [saving, 1, 0]];
  const of = (r, hidden = [], pass = null) => notes(healthState(r, hidden), hidden, pass);
  assert.deepEqual(of(rows(0)), [], "a green check, and a pedal that nobody has pressed yet, note nothing");
  assert.equal(of(rows(1)).length, 1);
  assert.notDeepEqual(of(rows(1)), of(rows(5)), "the same row for another reason is another line");
  assert.notDeepEqual(of(rows(1)), of(rows(3)), "and so is a yellow row that turned red");
  assert.equal(of(rows(1, 3)).length, 2);
  assert.deepEqual(of(rows(0), [["cpu", 1, 71]]), of(rows(0), [["cpu", 1, 93]]), "a number that moves is no new line");
  assert.notDeepEqual(of(rows(0), [["cpu", 1, 71]]), of(rows(0), [["cpu", 3, 71]]));
  assert.deepEqual(of(rows(0), [["cpu", 0, 12]]), []);
  assert.deepEqual([of(rows(0), [], ["amber", "slow"]).length, of(rows(0), [], ["grey", "fine"]).length], [1, 0]);
});

test("the titles under it come from the page's own songs, by their place; a song without one keeps its number", () => {
  const songs = [{ title: "Placeholder one" }, { title: "" }, { title: "Placeholder three" }];
  assert.deepEqual(songTitles(songs, [0, 1, 2]), ["Placeholder one", "Song 2", "Placeholder three"]);
  assert.deepEqual(songTitles(songs, [2]), ["Placeholder three"]);
  assert.deepEqual([songTitles(songs, []), songTitles(songs, undefined), songTitles([], [0])], [[], [], []]);
  // Under "Songs I know" each says how much voxxa knows of it: a song of which it heard a part is no stranger.
  assert.deepEqual(songTitles(songs, [0, 1], [1]), ["Placeholder one · Not heard yet", "Song 2 · I know part of it"]);
  assert.deepEqual(songTitles(songs, [2], []), ["Placeholder three · Not heard yet"]);
});

test("voxxa moves every song: no sentence of the page says that it only suggests, or that it is late on a new song", () => {
  for (const [name, , codes] of ROWS) for (const f of Object.values(codes)) assert.ok(!/suggest|rehears|you move/i.test(f(2, 5, {})[1]), `${name}: ${f(2, 5, {})[1]}`);
});

test("the later sentences are the ones in NEW, the three set rows, and no other", () => {
  for (const [name, code, colour, sentence, v, x] of [...NEW, ...SET_ROWS]) assert.deepEqual(row(name)[2][code](v, x, KNOWS), [colour, sentence], `${name} ${code}`);
  const codes = ROWS.map(([name, , c]) => [name, Object.keys(c).map(Number)]);
  assert.deepEqual(codes, [["Sound", [0, 1, 2, 3, 5]], ["Slides app", [0, 1, 2, 3, 4, 5, 9]], ["Songs", [0, 2, 3, 6, 7, 8, 9]], ["Songs I know", [0, 1, 2]], ["Pedal or key", [0, 1, 2, 3, 5]], ["Saving", [0, 3]]]);
  // One sentence for a check that ran past its 20 seconds and for one that could not run.
  assert.equal(CHECK_FAILED, "The check didn't finish. Press “Check again”.");
  assert.deepEqual([GUIDE_OPEN, LEAVE], ["Finish the set-up guide first. Then press “Let voxxa change slides”.", "I'll do this song"]);
});

test("The named watchdog holds, the pass line, and the presenter-mismatch Slides-app row", () => {
  // The watchdog hold by get_status reason (3 audio_gap, 4 decoder_stall, 5 slow, 6 sound_no_words): the colour, the big
  // word, the line under it, the runbook. Only the third names the slide it stays on, and nothing before a slide is up.
  const pos = { slide: 4, slides: 8 };
  assert.deepEqual(WATCHDOG[3](pos), ["amber", "I can't hear", "The slide stays up. If they're singing, take over with “Next” and tell your sound person.", RUNBOOKS.watchdog]);
  assert.deepEqual(WATCHDOG[4](pos), ["amber", "I can't make out the words", "If the slide is wrong, take over with “Next” or “Back one”.", RUNBOOKS.watchdog]);
  assert.deepEqual(WATCHDOG[5](pos), ["amber", "I'm behind", "This PC is slow right now. If the slide is wrong, take over with “Next”.", RUNBOOKS.watchdog]);
  assert.deepEqual(WATCHDOG[6](pos), ["amber", "Just music", "I'm staying on slide 4 of 8. When they sing again, please wait about 10 seconds for me.", RUNBOOKS.watchdog]);
  for (const none of [null, { title: "Placeholder one", slide: 0, slides: 0 }]) assert.equal(WATCHDOG[6](none)[2], "When they sing again, please wait about 10 seconds for me.");

  // The keys that stand in for a saved app: the row is red, and a refused start's sentence. The app is not there (3), or it
  // needs a password that voxxa does not have (9), which is typed in Settings.
  for (const [fell, sentence, runbook, settings] of [
    [3, "I can't find FreeShow, your slides app. Open it, then press “Check again”.", RUNBOOKS.app, null],
    [9, "I'm set up for a different slides app. Press “Open Settings” and choose FreeShow.", RUNBOOKS.app, "select-presenter"],
  ]) {
    const m = healthState([[0, -12], [fell], [0, 5], [0, 1], [0], [0, 1]], [], null, { app: "FreeShow", fell });
    assert.deepEqual([named(m, "Slides app").colour, blocking(m), m.colour, named(m, "Slides app").runbook, named(m, "Slides app").settings], ["red", sentence, "red", runbook, settings]);
  }
  // Only an app that answered and refused voxxa's password is said to do so.
  for (const [app, name] of [["FreeShow", "FreeShow"], [null, "Your slides app"]]) {
    const m = healthState([[0, -12], [9], [0, 5], [0, 1], [0], [0, 1]], [], null, { app, fell: 9, refused: true });
    assert.deepEqual([blocking(m), named(m, "Slides app").settings], [`${name} won't take my password. Press “Open Settings”, type it again and press “Connect”.`, "select-presenter"]);
  }
});

test("a PC that needs more than 1,000 ms for a pass is a note, never red, and the top line counts it", () => {
  assert.equal(passLine(null), null); // no session yet
  assert.deepEqual(passLine(1000), ["green", "This PC is fast enough."]);
  for (const ms of [1001, 2300, 4001, 9185]) assert.deepEqual(passLine(ms), ["amber", "This PC is slow, so I may change slides late. Keep an eye on the screen while they sing."], `${ms} ms`);
  const six = [[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]];
  const slow = healthState(six, [], null, { slow: true });
  assert.deepEqual([slow.top, slow.colour, slow.health, slow.rows.length], [TOP.amber, "amber", 2, 6]);
  assert.equal(healthState(six, [], null, { slow: false }).top, TOP.green);
});

test("a missing and a changed song are red, say what to do, are a refused start's sentence and carry the Refresh link; no other row does", () => {
  assert.deepEqual(REFRESH, [6, 7]);
  for (const code of REFRESH) {
    const h = healthState([[0, -12], [0, 1], [code, 2], [0, 1], [0], [0, 1]]);
    const songs = named(h, "Songs");
    assert.deepEqual([songs.colour, songs.refresh, songs.runbook, blocking(h), h.top], ["red", true, null, songs.sentence, ONE], `code ${code}`);
    assert.ok(h.rows.filter((r) => r.refresh).length === 1);
  }
  const green = healthState([[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]]);
  assert.ok(green.rows.every((r) => !r.refresh));
  const redApp = healthState([[0, -12], [3, 0], [3, 0], [0, 1], [0], [0, 1]]);
  assert.ok(redApp.rows.every((r) => !r.refresh), "No songs loaded is not a refresh");
  const late = healthState([[0, -12], [0, 1], [9, 2], [0, 1], [0], [0, 1]]);
  assert.deepEqual([named(late, "Songs").colour, named(late, "Songs").refresh, blocking(late), late.top], ["red", false, named(late, "Songs").sentence, ONE], "a song that did not come in time is asked for again, not refreshed");
});

test("a slide with more than 3 lines is a note: no Refresh link, nothing to do before the service", () => {
  const h = healthState([[0, -12], [0, 1], [8, 4], [0, 1], [0], [0, 1]]);
  assert.deepEqual([h.top, h.colour, named(h, "Songs").refresh, named(h, "Songs").runbook], [TOP.amber, "amber", false, null]);
});

test("every red or amber line has the one thing to do next, and no line says AI or shadow", () => {
  for (const [name, , codes] of ROWS) {
    for (const f of Object.values(codes)) {
      const [colour, sentence] = f(5, 2, {});
      assert.match(sentence, /[.:]$/, `${name}: ${sentence}`); // a colon: the titles stand under it
      assert.ok(!/\bAI\b|shadow|Ready for today|Ready, with a note|Not ready\.$/.test(sentence), `${name}: ${sentence}`);
      // "I'll look when I have today's songs." has its next step on the Songs row.
      if (colour !== "green" && sentence !== "I'll look when I have today's songs.") assert.ok(sentence.split(/(?<=[.?!])\s/).length >= 2, `${name} ${colour} has a next step: ${sentence}`);
    }
  }
});

test("the top lines: worst colour wins, grey is a note; a refusal names the first red Slides-app or Songs row", () => {
  assert.deepEqual(TOP, { green: "Everything's ready.", amber: "Read these lines first. Then you're ready.", red: "Not ready yet." });
  const green = healthState([[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]], [], null, { app: "FreeShow", ...KNOWS });
  assert.equal(green.top, TOP.green);
  assert.deepEqual([green.colour, green.health], ["green", 1]);
  assert.deepEqual(green.rows.map((r) => r.sentence), ["I can hear the sound well.", "FreeShow, your slides app, is ready.", "I have 5 songs. The first one is Placeholder one.", "I know all of today's songs.", ROWS[4][2][0]()[1], "I can save my notes from today."]);
  const note = healthState([[0, -12], [0, 1], [0, 5], [1, 2, 5], [5], [0, 1]]);
  assert.deepEqual([note.top, note.colour, note.health], [TOP.amber, "amber", 2]);
  const greyOnly = healthState([[0, -12], [0, 1], [0, 5], [0, 1], [5], [0, 1]]);
  assert.deepEqual([greyOnly.top, greyOnly.colour], [TOP.amber, "amber"]);
  const redMic = healthState([[3, -70], [0, 1], [0, 5], [0, 1], [0], [0, 1]]);
  assert.deepEqual([redMic.top, redMic.colour, redMic.health], [ONE, "red", 3]);
  assert.equal(redMic.rows[0].runbook, RUNBOOKS.mic);
  const redApp = healthState([[0, -12], [3, 0], [3, 0], [0, 1], [0], [0, 1]]);
  assert.deepEqual([redApp.top, blocking(redApp)], ["Not ready yet. Fix the first 2 lines, then press “Check again”.", "I can't find your slides app. Open it, then press “Check again”."]);
  assert.equal(named(redApp, "Slides app").runbook, RUNBOOKS.app);
  const amberApp = healthState([[0, -12], [1, 1], [0, 5], [0, 1], [0], [0, 1]]);
  assert.equal(named(amberApp, "Slides app").runbook, null);
  // Songs I know is never red, whatever its code; an unknown code is a grey row with no words.
  for (const code of [0, 1, 2, 3, 9]) assert.notEqual(named(healthState([[0], [0], [0], [code, 3, 1], [0], [0]]), "Songs I know").colour, "red");
  assert.equal(named(healthState([[0], [0], [0], [9], [0], [0]]), "Songs I know").sentence, "");
});

const ONE = "Not ready yet. Fix the first line, then press “Check again”.";
test("a red row above a Start button that works has its own top line, never Not ready yet", () => {
  const top = (rows, hidden, start) => { const h = healthState(rows, hidden, null, { start }); return [h.top, h.colour, h.health]; };
  const redMic = [[3, -70], [0, 1], [0, 5], [0, 1], [0], [0, 1]], six = [[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]];
  assert.deepEqual(top(redMic, [], true), ["Fix the first line if you can. You can still start.", "red", 3]);
  // A row of the part for the person who looks after the PC is no line to count: its section opens.
  assert.deepEqual(top(six, [["remote_session", 3, 1]], true), ["Not ready yet. You can still start.", "red", 3]);
  assert.deepEqual(top(six, [["remote_session", 3, 1]], false), ["Not ready yet.", "red", 3]);
  assert.deepEqual(top(redMic, [], false), [ONE, "red", 3]);
  assert.deepEqual(top(six, [], true), [TOP.green, "green", 1]); // Start that works says nothing by itself
});

test("while voxxa changes slides a red line does not say Not ready yet, unless it is about what stops them", () => {
  const top = (rows, hidden = [], s = { moving: true }) => healthState(rows, hidden, null, s).top;
  const ok = [[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]], red = (i, code) => ok.map((r, n) => (n === i ? [code, 1] : r));
  const STILL = "I'm still changing slides. When you can, fix the first line.";
  for (const [i, code] of [[2, 7], [2, 6], [5, 3]]) assert.equal(top(red(i, code)), STILL, ROWS[i][0]);
  assert.equal(top(red(2, 7), [], {}), ONE); // a person is in charge
  // These two rows say "I can't change slides", or that the app is not there: the old line stays.
  for (const [i, code] of [[0, 3], [1, 3], [1, 4]]) assert.equal(top(red(i, code)), ONE, ROWS[i][0]);
  assert.equal(top(ok, [["remote_session", 3, 1]]), "I'm still changing slides."); // no line of the list to fix
  assert.deepEqual([top(ok), top(red(0, 1))], [TOP.green, TOP.amber]);
});

test("a tech lead's row counts like the backend: red makes the top red", () => {
  const six = [[0, -12], [0, 1], [0, 5], [0, 1], [0], [0, 1]];
  const hidden = (code) => [["remote_session", 0, 0], ["pending_reboot", 0, 0], ["vram_mib", 0, 500], ["canary_ms", 0, null], ["manifest", code, 1]];
  const red = healthState(six, hidden(3));
  assert.deepEqual([red.top, red.colour, red.health], ["Not ready yet.", "red", 3]);
  assert.equal(healthState(six, hidden(1)).top, TOP.amber);
  assert.equal(healthState(six, hidden(0)).top, TOP.green);
  assert.deepEqual([0, 1, 2, 3, 4].map(techColour), ["green", "amber", "amber", "red", "red"]);
  assert.deepEqual(Object.keys(TECH), ["remote_session", "pending_reboot", "vram_mib", "canary_ms", "manifest"]);
});

test("the person in charge, after STOP or a hand move: the big word, the line under it with the way back, the runbook", () => {
  assert.deepEqual([at(3, 8), at(3)], ["slide 3 of 8", "slide 3"]);
  assert.deepEqual(HOLD.stopped(), ["red", "You're in charge", "Want me back? Get the right slide up, then press “Let voxxa change slides”.", "panic-pressed"]);
  assert.deepEqual(RUNBOOKS, { mic: "no-audio-device", app: "presentation-app-not-reachable", sunday: "sunday-window", watchdog: "watchdog-tripped", panic: "panic-pressed" });
});

test("the ears row: nothing without the card or when the chosen model runs on it, a note else", () => {
  const rows = [[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]];
  for (const fine of [null, earsRow(null, "Small", null), earsRow({ model: "Small", backend: "vulkan" }, "Small", null), earsRow({ model: "Small", backend: "vulkan" }, null, null)]) {
    assert.equal(fine, null);
    assert.deepEqual([healthState(rows, [], fine).rows.length, healthState(rows, [], fine).top], [6, TOP.green]);
  }
  // One sentence for every model: how late voxxa is hangs on the PC, so it names no number.
  for (const model of ["Tiny", "Small"]) assert.deepEqual(earsRow({ model, backend: "cpu" }, "Small", null), ["amber", "I can't use this PC's graphics card, so I'll be late. Tell the person who looks after this PC.", "What can I do?"], model);
  // No model at all: Start is off, and the Companion hears why.
  const none = earsRow(false, null, null);
  assert.deepEqual(none, ["red", "I need one file first. Press “Not now”, then “Advanced mode”, then “Set-up”, and do step 3."]);
  // The other two pages it stands on: Advanced mode has no button of that name, and the guide has the step itself.
  assert.deepEqual(earsRow(false, null, null, "app"), ["red", "I need one file first. Press “Not now”, then “Set-up”, and do step 3."]);
  assert.deepEqual(earsRow(false, null, null, "firstrun"), ["red", "I need one file first. Press “Back to step 3”.", "Back to step 3"]);
  assert.equal(named(healthState(rows, [], earsRow(false, null, null, "firstrun")), "Understanding").step, "Back to step 3");
  assert.deepEqual([healthState(rows, [], none).top, blocking(healthState(rows, [], none))], [ONE, none[1]]);
  const smaller = earsRow({ model: "Base", backend: "vulkan" }, "Small", null);
  assert.deepEqual(smaller, ["amber", "This PC can't run the listening file you chose, so I'm using a smaller one. I may miss more words."]);
  // The models by name are for the tech lead.
  assert.equal(earsTech({ model: "Small", backend: "cpu" }, null), "Small runs on the processor. Tiny is faster.");
  assert.equal(earsTech({ model: "Base", backend: "vulkan" }, "LargeV3Turbo"), "Large V3 Turbo did not run on the graphics card. Base does.");
  for (const none of [[null, null], [false, null], [{ model: "Tiny", backend: "cpu" }, "Small"], [{ model: "Small", backend: "vulkan" }, "Small"], [{ model: "Small", backend: "vulkan" }, null]]) assert.equal(earsTech(...none), null);
  const h = healthState(rows, [], smaller);
  assert.deepEqual([h.top, h.health, named(h, "Understanding").colour], [TOP.amber, 2, "amber"]);
});

test("while the card is tried the check never says that everything is ready", () => {
  const rows = [[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]];
  assert.equal(gettingLine(9999), "I'm getting ready. One moment.");
  assert.equal(gettingLine(10000), "I'm getting ready for this PC. This takes about 30 seconds, only once.");
  const h = healthState(rows, [], earsRow(null, "Small", 2000));
  assert.deepEqual([h.top, h.colour, h.health, named(h, "Understanding").sentence], ["Not ready yet.", "idle", 0, "I'm getting ready. One moment."]);
});

test("the red rows stand first, then the yellow ones, then the pedal's question, then the green ones, each as in the list; what blocks Start stands above the other red rows", () => {
  const names = (rows, s) => healthState(rows, [], null, s).rows.map((r) => r.name);
  const top = (rows, s) => healthState(rows, [], null, s).top;
  // Two that block: both first, and counted. The red sound does not block: under them, and not counted.
  const three = [[3, -70], [3, 0], [3, 0], [2, 0], [0], [0, 1]];
  assert.deepEqual(names(three), ["Slides app", "Songs", "Sound", "Songs I know", "Pedal or key", "Saving"]);
  assert.equal(top(three), "Not ready yet. Fix the first 2 lines, then press “Check again”.");
  const oneBlocks = [[3, -70], [0, 1], [3, 0], [0, 1], [0], [3, 0]];
  assert.deepEqual([names(oneBlocks), top(oneBlocks)], [["Songs", "Sound", "Saving", "Slides app", "Songs I know", "Pedal or key"], ONE]);
  // Yellow under red, and under it the pedal's grey question: "Read these lines first" means that one too.
  const mixed = [[1, -30], [0, 1], [7, 2], [1, 2, 5], [5], [0, 1]];
  assert.deepEqual(names(mixed), ["Songs", "Sound", "Songs I know", "Pedal or key", "Slides app", "Saving"]);
  const green = [[0, -12], [0, 1], [0, 5], [0, 1], [5], [0, 1]];
  assert.deepEqual([names(green), top(green)], [["Pedal or key", ...NAMES.filter((n) => n !== "Pedal or key")], "Read these lines first. Then you're ready."]);
  assert.deepEqual(names([...green.slice(0, 4), [0], [0, 1]]), NAMES);
  // The keys that stand in for a saved app block Start, whichever app it is: they would go to any window.
  for (const [fell, app] of [[3, "FreeShow"], [9, "FreeShow"], [3, "ProPresenter 7.9+"], [9, "OpenLP"]]) {
    const rows = [[3, -70], [fell], [0, 5], [0, 1], [0], [0, 1]];
    assert.deepEqual([names(rows, { app, fell })[0], top(rows, { app, fell })], ["Slides app", ONE], `${app} ${fell}`);
  }
  // No voice model blocks it too.
  const h = healthState([[3, -70], [0, 1], [0, 5], [0, 1], [0], [0, 1]], [], earsRow(false, null, null));
  assert.deepEqual([h.rows[0].name, h.rows[1].name, h.top], ["Understanding", "Sound", ONE]);
});

test("the songs' line: the first title when the page has one, never the sentence a refused start is given", () => {
  assert.deepEqual([row("Songs")[2][0](5, 0, {})[1], row("Songs")[2][0](1, 0, {})[1]], ["I have 5 songs.", "I have 1 song."]);
  // The Stream Deck is told why it was refused; a title is for this screen only.
  for (const [name, , codes] of ROWS) for (const code of Object.keys(codes).map(Number)) {
    const rows = NAMES.map((n) => [n === name ? code : 0, 1, 5]);
    assert.ok(!blocking(healthState(rows, [], null, KNOWS)).includes(KNOWS.title), `${name} ${code}`);
  }
});

test("the only song of today is never left out: no button named, since a set needs a song", () => {
  assert.equal(row("Songs")[2][6](1, 0, { only: true })[1], "I can't find the words to this song in FreeShow. Ask the person who adds songs.");
});

test("a row whose sentence names the songs button has it, and no other row has", () => {
  for (const [name, , codes] of ROWS) for (const code of Object.keys(codes).map(Number)) {
    const r = named(healthState(NAMES.map((n) => [n === name ? code : 0, 1, 5]), [], null, KNOWS), name);
    assert.equal(r.songs, /“((?:Choose|Change) today's songs)”/.exec(r.sentence)?.[1] || null, `${name} ${code}: ${r.sentence}`);
  }
});

test("under that: what voxxa can do about the songs it does not know well, one or more", () => {
  assert.equal(teach(3), "I can learn these songs first. Press “Start rehearsal” and have the singers sing each one once.");
  assert.equal(teach(1), "I can learn this song first. Press “Start rehearsal” and have the singers sing it once.");
});
test("how much voxxa knows of a song, by the code of the check and of a rehearsal", () => {
  assert.deepEqual([0, 1, 2].map((code) => HEARD[code]), ["I know it", "Not heard yet", "I know part of it"]);
});
test("under the new songs: what to do when a slide is missed, or the pedal for an app that only gets key presses", () => {
  assert.equal(missed({ app: "FreeShow", keys: false }), "Wrong slide? Take over with “Next” or “Back one”. Wrong song? Choose it in FreeShow.");
  assert.equal(missed({ app: null, keys: false }), "Wrong slide? Take over with “Next” or “Back one”. Wrong song? Choose it in your slides app.");
  assert.equal(missed({ app: "EasyWorship", keys: true }), "Wrong slide? Take over with your pedal.");
});
