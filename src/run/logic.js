// Pure Run-card logic: no DOM, no
// Tauri, so tests/gui runs it in Node. Every sentence is agreed word for word; what the big word and the line under it say
// of each state is one table, in src/simple/logic.js. Nothing here holds a heard word or a slide's text.

export const CHIP = { moves: "green", you: "grey" };
// Manual (a session runs, STOP or a hand move) has its own strip, with the words of Off and of an uncertain position.
const YOU = "✋ You're in charge";
export const STRIP = { following: "▶ voxxa changes slides", holding: "‖ voxxa is waiting", driving: YOU, manual: YOU };
// The reason line's `why`, a code (from the follower's trace): 1 heard the words, 2 kept pace,
// 3 you pressed Next, 4 you pressed Back one.
export const WHY = { 1: "I heard the words", 2: "kept pace (words unclear)", 3: "you pressed “Next”", 4: "you pressed “Back one”" };
export const reasonLine = (why, agoMs) => `Last change: ${WHY[why]}, ${(Math.max(0, agoMs) / 1000).toFixed(1)} seconds ago.`;
export const newSong = (keys) => `This song is new to me. If I miss a slide, ${keys ? "use your pedal, then press" : "press Next, then"} “Let voxxa change slides”.`;
export const keysNote = (app) => `“Next” here doesn't work with ${app}. Use your pedal. After any click here, click the top of its window.`;
export const RESUME_Q = "Is this line on the screen right now?";
export const suggestionLine = (next) => `${next.title} is next. Show it now?`;
export const GOT_IT = "Got it. I'll go on from here.";
// The control that is STOP or the big button, on either page: a press this soon after the flip to the big button was meant
// for STOP (a second press, a held Enter, a hand move under the finger), so it never re-arms.
export const FACE_HOLD_MS = 1000;
// The Off confirm while singing was heard in the last 5 minutes.
export const OFF_CONFIRM = "I heard singing a few minutes ago. Turn me off anyway?";
export const SANG_WINDOW_MS = 5 * 60 * 1000;

// The arrangement label of a slide inside its song (v<n>, c, c<n>, b, t, o<n>; upper case on screen),
// from the setlist's sections counted by kind in file order; "" without sections or outside every section.
export function partLabel(song, slideInSong) {
  const counts = {};
  for (const sec of (song && song.sections) || []) {
    const kind = String(sec.kind || "other").toLowerCase();
    const n = (counts[kind] = (counts[kind] || 0) + 1);
    if ((sec.slides || []).includes(slideInSong)) return { verse: `V${n}`, chorus: n === 1 ? "C" : `C${n}`, bridge: "B", tag: "T" }[kind] || `O${n}`;
  }
  return "";
}

// What the card knows, nothing from the follower's internals: `following` 0 following, 1 holding, 2 stopped
// (get_status, as Sent::follow keeps it); `watchdog` the watchdog's hold, the only hold there
// is; `uncertain` position_uncertain; `certainty` the follower's 0 lost, 1 not sure, 2 sure (2 until
// something sends it); `manual` windows left on the "Got it" sentence; `why` and `movedAt` the last move; `keysOnly` a
// keystroke driver (Tier B); `rehearsed` whether voxxa knows the song (true until the window has a song memory, so
// newSong does not show yet); `at` the last trace's time.
export const initial = () => ({ following: 0, watchdog: false, holdReason: 0, uncertain: false, certainty: 2, wanted: null, manual: 0, why: 1, movedAt: null, keysOnly: false, rehearsed: true, at: 0 });
// The watchdog trace's internal reason_code (1 audio_gap, 2 decoder_stall, 3 slow, 4 sound_no_words, 5 remote)
// mapped to the get_status hold_reason scale: 3..6; a remote hold shows no named chip (0, falls back to slow).
const WATCHDOG_CODE = { 1: 3, 2: 4, 3: 5, 4: 6 };

export const HYSTERESIS = 2;
// The follower's certainty with hysteresis: a new value must arrive in HYSTERESIS consecutive windows
// before the shown state changes.
export function settle(s, value) {
  if (value === s.certainty) return { ...s, wanted: null };
  const wanted = s.wanted && s.wanted.value === value ? { value, seen: s.wanted.seen + 1 } : { value, seen: 1 };
  return wanted.seen >= HYSTERESIS ? { ...s, certainty: value, wanted: null } : { ...s, wanted };
}

// One trace event (numbers only). operator kind_code as the backend sends it: 3 STOP, 4 re-arm (the big button),
// 7 Next, 8 Back one, 9 the Resume card's Yes, 10 its behind, 11 its ahead; 1 and 2 no surface sends any
// more. watchdog action: 1 hold, 0 clear. follow: why, certainty, and a predicted next slide when it has one.
export function applyTrace(s, t, now) {
  const r = { ...s, at: now };
  if (t.kind === "operator") {
    const c = t.kind_code;
    if (c === 3) Object.assign(r, { following: 2, manual: 0 });
    if (c === 4) Object.assign(r, { following: 0, watchdog: false });
    if (c === 7 || c === 8) Object.assign(r, { manual: 2, why: c - 4, movedAt: now, uncertain: false, certainty: 2, wanted: null });
    if (c >= 9) Object.assign(r, { uncertain: false, certainty: 2, wanted: null });
  }
  if (t.kind === "watchdog") Object.assign(r, { watchdog: t.action === 1, holdReason: t.action === 1 ? WATCHDOG_CODE[t.reason_code] || 5 : 0, manual: t.action === 1 ? 0 : r.manual, following: t.action === 1 && r.following === 0 ? 1 : r.following === 1 && t.action !== 1 ? 0 : r.following });
  if (t.kind === "follow") {
    Object.assign(r, settle(r, t.certainty ?? r.certainty), { why: t.why || r.why, predicted: t.next ?? null, manual: Math.max(0, r.manual - 1), followAt: now });
  }
  return r;
}

// A move the backend reported (slide-advanced) that no operator trace claimed: the words moved it, with the follower's
// own reason when its line came within 1.5 s.
export function applyMove(s, now) {
  if (s.movedAt !== null && now - s.movedAt < 1500 && s.why >= 3) return s;
  return { ...s, why: now - (s.followAt || 0) < 1500 ? s.why : 1, movedAt: now, manual: Math.max(0, s.manual - (s.movedAt === null ? 0 : 1)) };
}

// get_status, polled every second, is the authority on `following`, `position_uncertain` and `hold_reason`
// (2 STOP, 3..6 a named watchdog hold); a trace that arrived in the last 1.5 s wins over a poll that may have left before
// it. A hold the poll explains names itself even after a reload mid-session; one with no named reason is the watchdog's
// too, since the watchdog's is the only hold left.
export function syncStatus(s, st, now) {
  if (now - s.at < 1500) return s;
  const following = st.following || 0;
  const hr = st.hold_reason || 0;
  return { ...s, following, uncertain: !!st.position_uncertain, holdReason: hr, watchdog: following === 1 };
}

// What the card draws of a state: the badge, its chip, the strip's state and what NEXT may say. After STOP or while the position
// is uncertain the badge is "You move it", else "voxxa moves it", since voxxa moves every song; a manual move does not change it
// (voxxa keeps following from that slide). A hold turns the chip and the strip.
export function runState(s) {
  const badge = s.following === 2 || s.uncertain ? "you" : "moves", hold = s.watchdog || s.certainty < 2;
  if (badge === "you") return { badge, chip: CHIP.you, strip: s.following === 2 ? "manual" : "driving", next: "?" };
  return { badge, chip: hold ? "amber" : CHIP.moves, strip: hold ? "holding" : "following", next: !hold && s.predicted && s.rehearsed ? "likely" : "?" };
}
