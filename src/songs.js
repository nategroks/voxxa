// Changing the songs: the words on the two pages, in one place, and the rules that lose no song. No DOM and no Tauri, so tests/gui runs it in Node.

export const SONGS = {
  change: "Change today's songs", // the button with a set loaded, and the loader's heading then
  choose: "Choose today's songs", // the same with no songs loaded
  none: "I don't have today's songs yet. Press “Choose today's songs”.", // Simple mode's line, and the check's
  save: "Saves today's songs on this PC. The words are licensed, so keep the file inside your church.", // Export
  full: "Your list of saved song sets is full. Press “Export” to keep this one.", // the list has no room for a set that went in, or for an edit
};

// A song's title and words, whatever the spaces and capitals.
export const songKey = (song) => JSON.stringify([song.title, ...song.slides.map((s) => s.text)].map((t) => String(t).toLowerCase().replace(/\s+/g, " ").trim()));

/** The set with `song` after the others; the same set when the song is in it already. */
export const addSong = (songs, song) => (songs.some((s) => songKey(s) === songKey(song)) ? songs : [...songs, song]);

/** What a plan from Planning Center gave: `n` songs went in, and these titles have no words there. */
export const putIn = (n, wordless) => (wordless.length
  ? `I put in ${n} of ${n + wordless.length} songs. No words in Planning Center for: ${wordless.map((t) => `“${t}”`).join(", ")}.`
  : `Imported ${n} song${n === 1 ? "" : "s"}.`);

/** The day a plan is for, from its date as Planning Center writes one day ("December 20, 2026"), on this PC's clock. Null for all
    else (several days, no date): a day that may be wrong is never said. */
export const dayOf = (date) => {
  const day = new Date(date);
  return day.toLocaleDateString("en-US", { dateStyle: "long" }) === date ? day : null;
};
/** "December 20" when `day` is known and is not today; else null. */
export const otherDay = (day, now) => (day && day.toDateString() !== now.toDateString() ? day.toLocaleDateString("en-US", { month: "long", day: "numeric" }) : null);

// What a kept set holds, to the letter: titles, words, credit slides and sections (never the ids, which each load numbers).
const held = (set) => JSON.stringify(set.map((s) => [s.title, s.slides.map((x) => [x.text, x.kind || null]), s.sections || []]));

// The browser holds about 5.2 million letters for all of voxxa. The recent sets stop before that, or no setting could be saved.
const ROOM = 4_500_000;

/** The recent sets with `entry` first. Only an equal set is not kept twice; nothing ever falls off the end: a list that would
    get too long stays as it was (the set file on this PC has the new words). `was`: the loaded set before a word in it was
    put right. Its entry stays, so a stray key takes no words away; the new one is marked `edited`, and the next word put
    right changes that one, so a set has one row more and not one for each word. */
export const remember = (list, entry, was) => {
  const now = held(entry.setlist), before = was && held(was);
  const again = list.find((e) => held(e.setlist) === now);
  const edited = again ? again.edited : !!was;
  const rest = list.filter((e) => held(e.setlist) !== now && !(e.edited && held(e.setlist) === before));
  const next = [edited ? { ...entry, edited } : entry, ...rest];
  return JSON.stringify(next).length > ROOM ? list : next;
};
