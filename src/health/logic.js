// Pure health-page logic: no DOM, no Tauri, so tests/gui runs it in Node.
// Every sentence is agreed word for word, and tests/gui/health_logic.test.mjs holds it.
// The main window imports the post-states from here: there is no second copy anywhere.
import { SONGS } from "../songs.js";

export const TOP = { green: "Everything's ready.", amber: "Read these lines first. Then you're ready.", red: "Not ready yet." };
// Over red rows: `start` says that the button works; else how many lines to fix, from the top (`healthState` puts those that
// block it there). A red reason that is no row of the page has no line to count. While voxxa changes slides (`moving`) the line says
// so, unless a red row is about what stops it: those rows say "I can't change slides" themselves.
const STOPPED_BY = ["Sound", "Slides app", "Understanding"];
const redTop = (rows, start, moving) => {
  const red = rows.filter((r) => r.colour === "red"), n = red.filter((r) => r.blocks).length || red.length;
  if (moving && !red.some((r) => STOPPED_BY.includes(r.name))) return n ? "I'm still changing slides. When you can, fix the first line." : "I'm still changing slides.";
  if (start) return n ? "Fix the first line if you can. You can still start." : `${TOP.red} You can still start.`;
  return n ? `Not ready yet. Fix ${n > 1 ? `the first ${n} lines` : "the first line"}, then press “Check again”.` : TOP.red;
};
// The runbooks a row or a post-state links to: docs/runbooks/<name>.md, opened on GitHub by the backend.
export const RUNBOOKS = { mic: "no-audio-device", app: "presentation-app-not-reachable", sunday: "sunday-window", watchdog: "watchdog-tripped", panic: "panic-pressed" };

// "slide n of m"; "slide n" alone when the count is unknown.
export const at = (n, m) => (m ? `slide ${n} of ${m}` : `slide ${n}`);
// The post-states the window draws: [colour, big word, line under it, runbook]. Hold is amber, stop is red.
// Manual: STOP lasts until the big button, not the rest of the service.
export const HOLD = { stopped: () => ["red", "You're in charge", "Want me back? Get the right slide up, then press “Let voxxa change slides”.", RUNBOOKS.panic] };
// The watchdog's hold by get_status reason: 3 audio_gap, 4 decoder_stall, 5 slow,
// 6 sound_no_words. `pos` is the slide it stays on (songPosition), or null: before one is up the line does not name it.
// `keys`: an app that only gets key presses, where Next and Back one in voxxa's window do nothing.
export const WATCHDOG = {
  3: (_pos, keys) => ["amber", "I can't hear", keys ? "The slide stays up. If they're singing, take over with your pedal and tell your sound person." : "The slide stays up. If they're singing, take over with “Next” and tell your sound person.", RUNBOOKS.watchdog],
  4: (_pos, keys) => ["amber", "I can't make out the words", keys ? "If the slide is wrong, take over with your pedal." : "If the slide is wrong, take over with “Next” or “Back one”.", RUNBOOKS.watchdog],
  5: (_pos, keys) => ["amber", "I'm behind", keys ? "This PC is slow right now. If the slide is wrong, take over with your pedal." : "This PC is slow right now. If the slide is wrong, take over with “Next”.", RUNBOOKS.watchdog],
  6: (pos) => ["amber", "Just music", `${pos && pos.slide ? `I'm staying on ${at(pos.slide, pos.slides)}. ` : ""}When they sing again, please wait about 10 seconds for me.`, RUNBOOKS.watchdog],
};
// The last session's pass p95 on the health page: nothing before a session this run, a note past 1,000 ms (`healthState`
// counts it as `s.slow`), since a slide that changes within a second of the singer needs a pass that is shorter than that.
export const SLOW_MS = 1000;
export const passLine = (p95) => {
  if (p95 == null) return null;
  return p95 > SLOW_MS ? ["amber", "This PC is slow, so I may change slides late. Keep an eye on the screen while they sing."] : ["green", "This PC is fast enough."];
};

// The graphics card is being tried (ms so far). Past 10 s the line says how long it takes. In the main window
// "One moment" is the big word over it, so there the line ends without it (`rest`).
export const gettingLine = (ms, rest = " One moment.") => (ms < 10000 ? `I'm getting ready.${rest}` : "I'm getting ready for this PC. This takes about 30 seconds, only once.");
const spaced = (model) => model.replace(/([a-z0-9])([A-Z])/g, "$1 $2"); // "LargeV3Turbo" as words
// The row of the voice model: `ears` is what runs where, given only by a build with the card (false: no model); `chosen`
// the saved choice the card did not run, or null; `getting` how long the card has been tried, or null. No row when all is well.
// Without a model the way to it depends on the page under the check (`over`): Advanced mode ("app") has no "Advanced mode" button, and
// the set-up guide ("firstrun") has the step itself, with a button on the row.
const EARS = "Understanding", TO_STEP = "Back to step 3";
export const TO_CARD = "What can I do?"; // to the set-up guide's step about the graphics card, over the check
const NO_FILE = {
  simple: ["I need one file first. Press “Not now”, then “Advanced mode”, then “Set-up”, and do step 3."],
  app: ["I need one file first. Press “Not now”, then “Set-up”, and do step 3."],
  firstrun: [`I need one file first. Press “${TO_STEP}”.`, TO_STEP],
};
const late = (ears) => ears.backend === "cpu", smaller = (ears, chosen) => !!chosen && chosen !== ears.model;
export function earsRow(ears, chosen, getting, over = "simple") {
  if (getting != null) return ["idle", gettingLine(getting)];
  if (ears === false) return ["red", ...NO_FILE[over]];
  if (!ears) return null;
  if (late(ears)) return ["amber", "I can't use this PC's graphics card, so I'll be late. Tell the person who looks after this PC.", TO_CARD];
  return smaller(ears, chosen) ? ["amber", "This PC can't run the listening file you chose, so I'm using a smaller one. I may miss more words."] : null;
}
// The models by name, which those two yellow rows leave out: a line for the tech lead, or null.
export function earsTech(ears, chosen) {
  if (!ears) return null;
  if (late(ears)) return ears.model === "Tiny" ? null : `${spaced(ears.model)} runs on the processor. Tiny is faster.`;
  return smaller(ears, chosen) ? `${spaced(chosen)} did not run on the graphics card. ${spaced(ears.model)} does.` : null;
}

// The songs that voxxa does not know well yet: it moves them like every other, and may miss a slide. The titles stand under the line.
const newSongs = (n, of) => (n > 1 && n === of ? "I don't know today's songs well yet, so I may miss a slide. Keep an eye on the screen while they sing."
  : `I don't know ${n === 1 ? "1 song" : `${n} songs`} well yet, so I may miss a slide. Keep an eye on the screen during ${n === 1 ? "this one" : "these"}:`);

// Once under them: what to do when it does miss one. An app that only gets key presses moves by its own pedal.
export const missed = (s) => (s.keys ? "Wrong slide? Take over with your pedal." : `Wrong slide? Take over with “Next” or “Back one”. Wrong song? Choose it in ${s.app || YOURS}.`);
// And how voxxa gets to know them before the service, over the button that starts it.
export const teach = (n) => `I can learn ${n === 1 ? "this song" : "these songs"} first. Press “Start rehearsal” and have the singers sing ${n === 1 ? "it" : "each one"} once.`;
// The first title says whose songs these are, when the day is not known.
const have = (v, title) => (v === 1 ? `I have 1 song${title ? `: ${title}` : ""}.` : title ? `I have ${v} songs. The first one is ${title}.` : `I have ${v} songs.`);

// The six rows: name, the runbook a red row links to, and per code a function of the row's two numbers (`v`, `x`) and of
// what the page knows itself (`s`: `app` the slides app's name, `title` the first song's, `day` the day the songs are for when
// that is not today, `only` a set of one song) giving [colour, sentence]. The codes are `voxxad --check-ready`'s; the Slides
// app's 9 and the Songs' 2 are the page's own (and the Slides app's 3 too, for a saved app that did not connect). The Slides app's 1, 4 and 5 are of an app that only gets key presses.
const YOURS = "your slides app";
const FRONT = "I can only change slides while its window is in front. After any click here, click the top of its window.";
const STOP_ASK = "Did someone show you a pedal or key that stops me? Press it now to test it.";
const APP = "Slides app";
export const STOP_ROW = "Pedal or key";
export const ROWS = [
  ["Sound", RUNBOOKS.mic, {
    0: () => ["green", "I can hear the sound well."],
    1: () => ["amber", "The sound is very quiet. That's fine if nobody is singing yet. If they are, ask your sound person to turn it up."],
    2: () => ["amber", "I hear a steady hum or music. If nobody is playing, please tell your sound person."],
    3: () => ["red", "No sound is reaching me, so I can't change slides. Ask your sound person to check the cable to this PC."],
    5: () => ["amber", "I may be using the wrong microphone. Ask your sound person which one is right. Then press “Open Settings” and choose it."], // the input is "Default"
  }],
  [APP, RUNBOOKS.app, {
    0: (v, x, s) => ["green", `${s.app ? `${s.app}, ${YOURS},` : "Your slides app"} is ready.`],
    1: (v, x, s) => ["amber", `${s.app || "Your slides app"} is open. ${FRONT}`],
    2: () => ["amber", "Other computers can reach FreeShow too. After the service, tell the person who looks after this PC."], // the loopback self-probe
    3: (v, x, s) => ["red", `I can't find ${s.app ? `${s.app}, ${YOURS}` : YOURS}. Open it, then press “Check again”.`],
    4: (v, x, s) => ["red", `${s.app || "Your slides app"} was opened in a way that keeps me out. Close it and open it again. Then press “Check again”.`], // "Run as administrator"
    5: (v, x, s) => ["amber", `Is ${s.app || YOURS} open? ${FRONT}`],
    // It needs a password: it did not take voxxa's (`s.refused`), or voxxa has none, since no password but FreeShow's is kept.
    9: (v, x, s) => ["red", s.refused ? `${s.app || "Your slides app"} won't take my password. Press “Open Settings”, type it again and press “Connect”.` : `I'm set up for a different slides app. Press “Open Settings” and choose ${s.app || YOURS}.`],
  }],
  ["Songs", null, {
    0: (v, x, s) => ["green", have(v, s.title)],
    2: (v, x, s) => ["amber", `These songs are for ${s.day}. If that isn't today, press “Change today's songs”.`],
    3: () => ["red", SONGS.none],
    // The set against FreeShow now, each with its count. 6, 7 and 9 block Start; 8 is a recommendation.
    6: (v, x, s) => ["red", `I can't find the words to ${v === 1 ? "this song" : `${v} songs`} in FreeShow. Ask the person who adds songs.` + (s.only ? "" : " Or press “I'll do this song” and change its slides yourself.")],
    7: (v) => ["red", `${v === 1 ? "1 song was" : `${v} songs were`} changed in FreeShow. Press “Refresh from FreeShow” to get the new words.`],
    8: (v) => ["amber", `${v === 1 ? "1 slide has" : `${v} slides have`} more than 3 lines. That's fine for today, but 2 or 3 lines work best.`],
    9: (v) => ["red", `FreeShow didn't send me ${v === 1 ? "1 song" : `${v} songs`} in time. Press “Check again”.`], // no answer: nobody knows yet whether they are there
  }],
  ["Songs I know", null, {
    0: () => ["green", "I know all of today's songs."],
    1: (v, x) => ["amber", newSongs(v, x)], // the titles stand under it (songTitles)
    2: () => ["amber", "I'll look when I have today's songs."],
  }],
  // The page tracks it. 5 not pressed yet, 1 asked again, 0 a real press came, 2 this PC has no STOP key.
  [STOP_ROW, null, {
    0: () => ["green", "It works. Press it any time to stop me."],
    1: () => ["amber", STOP_ASK],
    2: () => ["green", "That's fine. The “STOP” button does the same."],
    3: () => ["red", "Your pedal or key didn't reach me. Use the “STOP” button today, and tell the person who looks after this PC."],
    5: () => ["grey", STOP_ASK],
  }],
  ["Saving", null, {
    0: () => ["green", "I can save my notes from today."],
    3: () => ["red", "The slides will work, but this PC may be full. After the service, tell the person who looks after it."],
  }],
];
// The button on the pedal's row, by its code: the answer to its question, and the way to take that back.
const STOP_PRESS = { 1: "No, or not sure", 5: "No, or not sure", 2: "We do have one" };
// The check ran past its 20 s or could not run: either way the same thing to do.
export const CHECK_FAILED = "The check didn't finish. Press “Check again”.";
// A Companion start's ticket, when somebody closes the page before the check has answered.
export const CLOSED = "Someone closed the check on the PC, so I didn't start.";
export const GUIDE_OPEN = "Finish the set-up guide first. Then press “Let voxxa change slides”.";
// The sentence a Companion start is refused with: the first row's that blocks Start, or the ears' that are not
// ready yet.
export const blocking = (h) => (h.rows.find((r) => r.blocks) || h.rows.find((r) => r.name === EARS && r.colour === "idle") || { sentence: h.top }).sentence;

// The tech lead's rows as the backend names them, numbers only, and their colour by
// code as readiness::check draws it: 0 green, 3 and 4 red, anything else amber.
export const TECH = { remote_session: "Remote session", pending_reboot: "Pending reboot", vram_mib: "VRAM MiB", canary_ms: "Canary ms", manifest: "Rehearsal match" };
export const techColour = (code) => (code === 0 ? "green" : code === 3 || code === 4 ? "red" : "amber");
// A yellow row opens the part by itself (health.js), for whoever stands there: then it is a sentence, not a number.
const TECH_SAYS = { pending_reboot: "Windows wants to restart. Do it after the service, not before." };
export const techLine = (name, code, value) => (code && TECH_SAYS[name]) || (value === null ? "not measured" : String(value));

// While the check runs there is no answer: the band and every row say so, in the shape `healthState` gives. A row
// `without` is left out of both: the STOP key's while a session runs, when a press would really stop voxxa.
export const checking = (without = null) => ({ rows: ROWS.filter(([name]) => name !== without).map(([name]) => ({ name, colour: "idle", sentence: "Checking" })), colour: "idle", top: "I'm checking everything. This takes up to 20 seconds.", health: 0 });

// A grey "not yet" row is a note; the worst colour wins, the tech lead's rows included (as on the
// backend). Whether Start is allowed is the backend's `can_start` (the gate's one blocking list),
// never worked out here: the page hands it in as `s.start`. `health` is /state's code.
export const RANK = { green: 0, grey: 1, amber: 1, red: 2 };
// The Songs codes whose fix is the page's "Refresh from FreeShow" link: the set re-sliced from FreeShow's slides now.
export const REFRESH = [6, 7];
// The code of a row whose sentence names Settings, and the list there that it means: Simple mode has no Settings of its own.
export const SETTINGS = { Sound: { 5: "select-device" }, "Slides app": { 9: "select-presenter" } }, OPEN_SETTINGS = "Open Settings";
// The button beside a song FreeShow does not have: today's set goes in again without it.
export const LEAVE = "I'll do this song";
// The Songs codes whose sentence names the button to the songs loader, and that button.
const LOADER = { 2: SONGS.change, 3: SONGS.choose };
// A red row that keeps Start off, as the gate has it: the songs, and the slides app.
const BLOCKS = [APP, "Songs"];
// From the top: the red rows that keep Start off, the other red ones, the yellow, the pedal's question, which makes the band yellow
// too, and the rest; inside each the order of ROWS.
const place = (r) => (r.blocks ? 0 : r.colour === "red" ? 1 : r.colour === "amber" ? 2 : r.colour === "grey" ? 3 : 4);
export function healthState(rows, hidden = [], ears = null, s = {}) {
  const out = ROWS.map(([name, runbook, codes], i) => {
    const [code, v, x] = rows[i] || [];
    const [colour, sentence] = codes[code] ? codes[code](v, x, s) : ["grey", ""];
    return { name, code, colour, sentence, blocks: colour === "red" && BLOCKS.includes(name), runbook: colour === "red" && runbook ? runbook : null, refresh: i === 2 && REFRESH.includes(code), songs: (i === 2 && LOADER[code]) || null, settings: SETTINGS[name]?.[code] || null, press: (name === STOP_ROW && STOP_PRESS[code]) || null };
  }).filter((r) => r.name !== s.without);
  if (ears) out.push({ name: EARS, colour: ears[0], sentence: ears[1], blocks: ears[0] === "red", step: ears[2] || null });
  out.sort((a, b) => place(a) - place(b));
  if (ears && ears[0] === "idle") return { rows: out, colour: "idle", top: TOP.red, health: 0 }; // no verdict before the ears are in
  const colours = [...out.map((r) => r.colour), ...hidden.map(([, code]) => techColour(code)), s.slow ? "amber" : "green"];
  const worst = colours.reduce((w, c) => (RANK[c] > RANK[w] ? c : w), "green");
  const colour = worst === "grey" ? "amber" : worst;
  return { rows: out, colour, top: colour === "red" ? redTop(out, s.start, s.moving) : TOP[colour], health: { green: 1, amber: 2, red: 3 }[colour] };
}

// What a check found that somebody should read first: its yellow and red lines by their words, the tech lead's by name and level
// only, since their numbers move all the time. A start that waited for the check goes on only without a new one.
export const notes = (h, hidden, pass) => {
  const read = (c) => c === "amber" || c === "red";
  return [...h.rows.filter((r) => read(r.colour)).map((r) => [r.name, r.colour, r.sentence].join()),
    ...hidden.filter(([, code]) => read(techColour(code))).map(([name, code]) => [name, code].join()), ...(pass && read(pass[0]) ? [pass[1]] : [])];
};

// The titles of the songs meant, from the page's own list by their place in it: the check itself knows no title. Of songs that voxxa
// does not know well yet each says how much it knows (HEARD, by the check's code, which a rehearsal has too): `part` are the places
// of those with code 2.
export const HEARD = { 0: "I know it", 1: "Not heard yet", 2: "I know part of it" };
export const songTitles = (songs, places, part = null) => (places || []).filter((i) => songs[i]).map((i) =>
  `${songs[i].title || `Song ${i + 1}`}${part ? ` · ${HEARD[part.includes(i) ? 2 : 1]}` : ""}`);
