// Pure Run-card logic (V14; ADR-017 § 1 as amended by V14, ADR-034 § 2, FA-21, FA-58, FA-61, FA-110): no DOM, no
// Tauri, so tests/gui runs it in Node. Every sentence is the founder's approved list word for word; the three
// post-state sentences come from src/health/logic.js (no second copy); the ones the list lacks are marked NEW here
// and listed in the V14 record for him. Nothing here holds a heard word or a slide's text.
import { HOLD, WATCHDOG, at } from "../health/logic.js";

export const BADGE = { moves: ["▶", "voxxa moves it"], suggests: ["?", "voxxa suggests"], you: ["✋", "You move it"] };
export const CHIP = { moves: "green", suggests: "amber", you: "grey" };
export const STRIP = { following: "▶ voxxa following", holding: "‖ voxxa holding", driving: "✋ You're driving" };
// The reason line's `why`, a code (spec § 4.7; the follower's trace from V11): 1 heard the words, 2 kept pace,
// 3 you pressed Next, 4 you pressed Back.
export const WHY = { 1: "heard the words", 2: "kept pace (words unclear)", 3: "you pressed Next", 4: "you pressed Back" };
export const reasonLine = (why, agoMs) => `Last move: ${WHY[why]}, ${(Math.max(0, agoMs) / 1000).toFixed(1)} s ago.`;
export const NOT_REHEARSED = "Not rehearsed, so I may be a little late.";
export const KEYS_NOTE = "Use the pedal or Stream Deck while Presenter is in front. If you click here, click back into Presenter after.";
export const RESUME_Q = "Is this line on the screen right now?";
export const suggestionLine = (next) => `${next.title} is next (song ${next.song} of ${next.songs}). Put it live?`;
export const GOT_IT = "Got it. Following from here.";
// The Off confirm while singing was heard in the last 5 minutes (task 1; the list has no sentence for it: NEW).
export const OFF_CONFIRM = "I heard singing in the last 5 minutes. Turn me off?";
export const SANG_WINDOW_MS = 5 * 60 * 1000;
// The two hold sentences that are V14's own; the other three are the health page's (HOLD).
const NOT_SURE = (n, m) => ["amber", `Not sure where we are. Holding ${at(n, m)}. Press Next if the band moved on.`];
const LOST = (n, m) => ["amber", `I've lost the place. Holding ${at(n, m)}. Press Next or Back to put me right.`];
// Before a song is on screen a hold sentence carries no slide: "Holding." for "Holding slide n of m." (NEW forms).
const holdAt = (words, pos) => {
  const [colour, sentence, runbook] = pos ? words(pos.slide, pos.slides) : words(0, 0);
  return [colour, pos ? sentence : sentence.replace(/Holding slide 0( of 0)?/, "Holding"), runbook || null];
};

// The arrangement label of a slide inside its song (ADR-024 § 1: v<n>, c, c<n>, b, t, o<n>; upper case on screen),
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
// (get_status, as Sent::follow keeps it); `held` the person's own HOLD and `watchdog` the watchdog's (the trace events
// tell them apart); `uncertain` position_uncertain; `certainty` the follower's 0 lost, 1 not sure, 2 sure (2 until
// V11 emits it); `manual` windows left on the "Got it" sentence; `why` and `movedAt` the last move; `suggests` the song
// is suggest-only (V11's tiers and V12's practice runs; false until they land); `keysOnly` a keystroke driver (Tier B);
// `rehearsed` the song's practice status (true until V12's manifest reaches the screen); `at` the last trace's time.
export const initial = () => ({ following: 0, held: false, watchdog: false, holdReason: 0, uncertain: false, certainty: 2, wanted: null, manual: 0, why: 1, movedAt: null, suggests: false, keysOnly: false, rehearsed: true, at: 0 });
// The watchdog trace's internal reason_code (1 audio_gap, 2 decoder_stall, 3 slow, 4 sound_no_words, 5 remote)
// mapped to the get_status hold_reason scale (V21): 3..6; a remote hold shows no named chip (0, falls back to slow).
const WATCHDOG_CODE = { 1: 3, 2: 4, 3: 5, 4: 6 };

export const HYSTERESIS = 2;
// The follower's certainty with hysteresis (44 risk 3): a new value must arrive in HYSTERESIS consecutive windows
// before the shown state changes.
export function settle(s, value) {
  if (value === s.certainty) return { ...s, wanted: null };
  const wanted = s.wanted && s.wanted.value === value ? { value, seen: s.wanted.seen + 1 } : { value, seen: 1 };
  return wanted.seen >= HYSTERESIS ? { ...s, certainty: value, wanted: null } : { ...s, wanted };
}

// One trace event (numbers only). operator kind_code as the backend sends it: 1 HOLD on, 2 HOLD off (Resume), 3 STOP
// FOLLOWING, 4 re-arm (Off then Songs), 7 Next, 8 Back one, 9 the Resume card's Yes, 10 its behind, 11 its ahead.
// watchdog action: 1 hold, 0 clear. follow (V11): why, certainty, and a predicted next slide when it has one.
export function applyTrace(s, t, now) {
  const r = { ...s, at: now };
  if (t.kind === "operator") {
    const c = t.kind_code;
    if (c === 1) Object.assign(r, { following: 1, held: true, manual: 0 }); // a hold ends the "Got it" moment
    if (c === 2) Object.assign(r, { held: false, watchdog: false, following: r.following === 2 ? 2 : 0 });
    if (c === 3) Object.assign(r, { following: 2, manual: 0 });
    if (c === 4) Object.assign(r, { following: 0, held: false, watchdog: false });
    if (c === 7 || c === 8) Object.assign(r, { manual: 2, why: c - 4, movedAt: now, uncertain: false, certainty: 2, wanted: null });
    if (c >= 9) Object.assign(r, { uncertain: false, certainty: 2, wanted: null });
  }
  if (t.kind === "watchdog") Object.assign(r, { watchdog: t.action === 1, holdReason: t.action === 1 ? WATCHDOG_CODE[t.reason_code] || 5 : 0, manual: t.action === 1 ? 0 : r.manual, following: t.action === 1 && r.following === 0 ? 1 : !r.held && r.following === 1 && t.action !== 1 ? 0 : r.following });
  if (t.kind === "follow") {
    Object.assign(r, settle(r, t.certainty ?? r.certainty), { why: t.why || r.why, predicted: t.next ?? null, manual: Math.max(0, r.manual - 1), followAt: now });
  }
  return r;
}

// A move the backend reported (slide-advanced) that no operator trace claimed: the words moved it, with the follower's
// own reason when its line (V11) came within 1.5 s.
export function applyMove(s, now) {
  if (s.movedAt !== null && now - s.movedAt < 1500 && s.why >= 3) return s;
  return { ...s, why: now - (s.followAt || 0) < 1500 ? s.why : 1, movedAt: now, manual: Math.max(0, s.manual - (s.movedAt === null ? 0 : 1)) };
}

// get_status, polled every second, is the authority on `following`, `position_uncertain` and `hold_reason` (V21:
// 1 operator HOLD, 2 STOP, 3..6 a named watchdog hold); a trace that arrived in the last 1.5 s wins over a poll that
// may have left before it. A hold the poll explains names itself even after a reload mid-session.
export function syncStatus(s, st, now) {
  if (now - s.at < 1500) return s;
  const following = st.following || 0;
  const hr = st.hold_reason || 0;
  const r = { ...s, following, uncertain: !!st.position_uncertain, holdReason: hr };
  if (following !== 1) Object.assign(r, { held: false, watchdog: false });
  else if (hr >= 3) Object.assign(r, { watchdog: true, held: false });
  else if (hr === 1) Object.assign(r, { held: true, watchdog: false });
  else if (!r.held && !r.watchdog) r.held = true;
  return r;
}

// The states and sentences as one pure function beside statusLight (task 1b): first matching row wins. `pos` is
// songPosition's answer (null before a song is on screen). Returns the badge, its chip, the strip's state, what NEXT
// may say, and the light and sentence when the card has one (null when Simple mode's own row 9 or 10 stands). The badge:
// after STOP FOLLOWING or while the position is uncertain "You move it"; a suggest-only song "voxxa suggests"; else
// "voxxa moves it"; a manual move does not change it (FA-61 as answered: voxxa keeps following from that slide).
export function runState(s, pos) {
  const badge = s.following === 2 || s.uncertain ? "you" : s.suggests ? "suggests" : "moves";
  const r = { badge, chip: CHIP[badge], strip: badge === "you" ? "driving" : "following", next: "?", light: null, sentence: null, runbook: null };
  const hold = (words) => {
    const [light, sentence, runbook] = holdAt(words, pos);
    return Object.assign(r, { light, sentence, runbook, strip: badge === "you" ? "driving" : "holding", chip: badge === "you" ? "grey" : "amber" });
  };
  if (s.following === 2) {
    const [light, sentence, runbook] = HOLD.stopped();
    return Object.assign(r, { light, sentence, runbook });
  }
  if (s.watchdog) return hold(WATCHDOG[s.holdReason] || HOLD.watchdog); // the named watchdog reason (V21)
  if (s.following === 1) return hold(HOLD.holding);
  if (s.uncertain || s.certainty === 1) return hold(NOT_SURE);
  if (s.certainty === 0) return hold(LOST);
  if (s.predicted && s.rehearsed && badge === "moves") r.next = "likely";
  if (s.manual > 0) Object.assign(r, { light: "green", sentence: GOT_IT });
  return r;
}

// Simple mode's rows 1–8 keep priority (ADR-017 § 2): the card's light and sentence replace only row 9 (green) and
// row 10 (amber "Listening. …"), and only while the card has one.
export function runLight(base, r) {
  const own = base[0] === "green" || /^Listening\./.test(base[1]);
  return own && r.sentence ? [r.light, r.sentence, r.runbook] : base;
}
