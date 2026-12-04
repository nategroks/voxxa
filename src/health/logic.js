// Pure health-page logic (ADR-034 §§ 2 and 4): no DOM, no Tauri, so tests/gui runs it in Node.
// Every sentence is the founder's approved list (FA-110, 2026-12-03) word for word; the ones the
// list lacks are marked NEW here and listed in the V13s record for him. V14 imports the three
// post-state sentences from here: there is no second copy anywhere.

export const TOP = { green: "Good to go", amber: "Good to go, with a note", red: "Not ready yet" };
// The runbooks a row or a post-state links to: docs/runbooks/<name>.md, opened on GitHub by the backend (ADR-018 § 7).
export const RUNBOOKS = { mic: "no-audio-device", app: "presentation-app-not-reachable", sunday: "sunday-window", watchdog: "watchdog-tripped", panic: "panic-pressed" };

// "slide n of m" inside the hold sentences; "slide n" alone when the count is unknown.
export const at = (n, m) => (m ? `slide ${n} of ${m}` : `slide ${n}`);
// The three post-states V14 draws (ADR-034 § 2): [colour, sentence, runbook]. Hold is amber, stop is red (FA-102).
export const HOLD = {
  holding: (n, m) => ["amber", `Holding ${at(n, m)}. Press HOLD again when you want me to move.`],
  watchdog: (n, m) => ["amber", `I'm running slow. Holding ${at(n, m)} until I catch up.`, RUNBOOKS.watchdog],
  stopped: () => ["red", "Stopped. You're driving for the rest of the service. I'll keep listening and logging.", RUNBOOKS.panic],
};
// The watchdog's hold by get_status reason (V21, ADR-034 amendment 2): 3 audio_gap, 4 decoder_stall, 5 slow,
// 6 sound_no_words. Code 5 is the approved slow sentence; 3, 4 and 6 are NEW (listed in the V21 record).
export const WATCHDOG = {
  3: (n, m) => ["amber", `I've lost the sound feed. Holding ${at(n, m)} until it's back.`, RUNBOOKS.watchdog],
  4: (n, m) => ["amber", `I can't make out the singing. Holding ${at(n, m)} until I hear it clearly.`, RUNBOOKS.watchdog],
  5: HOLD.watchdog,
  6: (n, m) => ["amber", `I'm hearing sound but no singing. Holding ${at(n, m)} until a song starts.`, RUNBOOKS.watchdog],
};
// The last session's pass p95 line on the health page (V21): red past the slow threshold, nothing before a
// session this run. NEW sentences (listed in the V21 record); the slow one is the brief's words.
export const passLine = (p95, slow) => {
  if (p95 == null) return null;
  const s = (p95 / 1000).toFixed(1);
  return p95 > slow
    ? ["red", `My passes take ${s} s on this PC; I'll be late. What to do: close other apps, pick the tiny model.`]
    : ["green", `My passes take ${s} s on this PC.`];
};

// How long ago a rehearsal was, from its age in days.
const ago = (days) => (days < 1 ? "today" : days < 2 ? "yesterday" : days < 14 ? `${Math.floor(days)} days ago` : `${Math.floor(days / 7)} weeks ago`);
const plural = (n, one, many) => (n === 1 ? one : many);

// The six rows: name, the runbook a red row links to, and per code a function of the row's two
// numbers (`v`, `x`) giving [colour, sentence]. The codes are `voxxad --check-ready`'s.
export const ROWS = [
  ["Sound", RUNBOOKS.mic, {
    0: () => ["green", "Hearing the singers' mic loud and clear."],
    1: () => ["amber", "The mic is quiet. Ask the sound desk to turn up my feed."],
    2: () => ["amber", "There's a hum on the line. I may be late on soft starts."],
    3: () => ["red", "I can't hear the mic. Check the cable, then press Check again."],
  }],
  ["Slides app", RUNBOOKS.app, {
    0: () => ["green", "FreeShow is open and answering."],
    1: () => ["amber", "Presenter is open. Keep it in front all service."],
    2: () => ["amber", "FreeShow answers on the network, not just this PC. Tell the tech lead."], // NEW (the loopback self-probe, ADR-032 § 9)
    3: () => ["red", "FreeShow isn't answering. Open it, then press Check again."],
    4: () => ["red", "Presenter is running as administrator, so my keys can't reach it. Restart it the normal way."],
    9: () => ["red", "I'm set to type keystrokes, but you've set up FreeShow. What to do: connect FreeShow in Advanced."], // NEW (V21, presenter mismatch)
  }],
  ["Songs", null, {
    0: (v) => ["green", v === 1 ? "1 song loaded for today." : `${v} songs loaded for today.`], // the singular is NEW
    1: (v, x) => ["amber", `${x} of ${v} songs aren't rehearsed. I'll suggest on those; you move them.`],
    2: () => ["amber", "This looks like last week's plan. Check the date in Advanced."],
    3: () => ["red", "No songs loaded yet. Load today's plan in Advanced."],
    5: () => ["amber", "1 song isn't rehearsed. I'll suggest on it; you move it."],
    // ADR-038 (V17a): the set against FreeShow now; each row carries its count and ends in the one thing to do. NEW, the brief's words.
    6: (v) => ["red", `I can't find ${v} of your songs in FreeShow. What to do: check the title in FreeShow matches the plan.`],
    7: (v) => ["red", `FreeShow changed ${v === 1 ? "1 song" : `${v} songs`} since I built the set. What to do: Refresh from FreeShow.`],
    8: (v) => ["red", v === 1 ? "1 slide is longer than 3 lines, so I'd fall behind on it. What to do: run the formatter, then Refresh." : `${v} slides are longer than 3 lines, so I'd fall behind on them. What to do: run the formatter, then Refresh.`],
  }],
  ["Practice", null, {
    0: (v) => ["green", `Learned ${ago(v)}.`],
    1: (v, x) => ["amber", `Learned ${ago(v)}, and ${plural(x, "1 song's words changed. I'll suggest on that one.", `${x} songs' words changed. I'll suggest on those.`)}`], // the plural is NEW
    2: () => ["amber", "No rehearsal on record yet. I'll suggest on every song today."], // NEW (no manifest, ADR-034 § 4)
  }],
  ["HOLD test", null, {
    0: () => ["green", "HOLD works."],
    1: () => ["amber", "Press HOLD once so I know it works."],
    3: () => ["red", "HOLD didn't come through. Use the on-screen button today and tell the tech lead."],
    5: () => ["grey", "Press HOLD once now."],
  }],
  ["Log", null, {
    0: () => ["green", "I can save my log."],
    3: () => ["red", "I can't save my log (disk full?). I'll still follow. Tell the tech lead."],
  }],
];
// The sentence when the check itself could not run (NEW).
export const CHECK_FAILED = "I couldn't run the check. Press Check again.";

// The tech lead's rows as the backend names them, numbers only (ADR-034 § 4), and their colour by
// code as readiness::check draws it: 0 green, 3 and 4 red, anything else amber.
export const TECH = { remote_session: "Remote session", pending_reboot: "Pending reboot", vram_mib: "VRAM MiB", canary_ms: "Canary ms", manifest: "Rehearsal match" };
export const techColour = (code) => (code === 0 ? "green" : code === 3 || code === 4 ? "red" : "amber");

// A grey "not yet" row is a note; the worst colour wins, the tech lead's rows included (as on the
// backend); "Good to go, with a note" may start; only a red Slides-app row blocks (FA-62 as answered
// through FA-110). `health` is /state's code.
export const RANK = { green: 0, grey: 1, amber: 1, red: 2 };
// The Songs codes whose fix is the page's "Refresh from FreeShow" link (ADR-038): the set re-sliced from FreeShow's slides now.
export const REFRESH = [6, 7, 8];
export function healthState(rows, hidden = []) {
  const out = ROWS.map(([name, runbook, codes], i) => {
    const [code, v, x] = rows[i] || [];
    const [colour, sentence] = codes[code] ? codes[code](v, x) : ["grey", ""];
    return { name, code, colour, sentence, runbook: colour === "red" && runbook ? runbook : null, refresh: i === 2 && REFRESH.includes(code) };
  });
  const colours = [...out.map((r) => r.colour), ...hidden.map(([, code]) => techColour(code))];
  const worst = colours.reduce((w, c) => (RANK[c] > RANK[w] ? c : w), "green");
  const colour = worst === "grey" ? "amber" : worst;
  return { rows: out, colour, top: TOP[colour], canStart: out[1].colour !== "red", health: { green: 1, amber: 2, red: 3 }[colour] };
}

export const todayLine = (t) => (t.suggests ? `Today I'll move ${t.moves} songs and suggest on ${t.suggests}.` : `Today I'll move all ${t.moves} songs.`);
