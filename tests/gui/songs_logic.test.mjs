// The words and the pure parts of changing the songs (src/songs.js). The expected words are typed from the agreed list,
// never read back from the code. Placeholder titles and words only.
// Run: node --test tests/gui/songs_logic.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { SONGS, addSong, dayOf, otherDay, putIn, remember } from "../../src/songs.js";

const song = (title, ...texts) => ({ title, slides: texts.map((text, id) => ({ id, text })) });

test("the sentences, word for word", () => {
  assert.deepEqual(SONGS, {
    change: "Change today's songs",
    choose: "Choose today's songs", none: "I don't have today's songs yet. Press “Choose today's songs”.",
    save: "Saves today's songs on this PC. The words are licensed, so keep the file inside your church.",
    full: "Your list of saved song sets is full. Press “Export” to keep this one.",
  });
});

test("a hymn goes after the songs that are there, and none of them changes", () => {
  const alpha = song("Alpha Hymn", "alpha bravo"), bravo = song("Bravo Hymn", "charlie delta");
  const set = [alpha];
  assert.deepEqual(addSong(set, bravo).map((s) => s.title), ["Alpha Hymn", "Bravo Hymn"]);
  assert.deepEqual(set, [alpha], "the set handed in is as it was");
  assert.deepEqual(addSong([], bravo), [bravo], "the first song of a set");
});

test("the same hymn twice is one, whatever its spaces and capitals; another text under the same title is another", () => {
  const set = [song("Alpha Hymn", "alpha bravo\ncharlie", "delta")];
  assert.equal(addSong(set, song("ALPHA  hymn ", "Alpha bravo\r\nCharlie", " delta")), set);
  assert.equal(addSong(set, song("Alpha Hymn", "echo foxtrot")).length, 2);
});

const entry = (saved_at, ...songs) => ({ summary: "3 songs", saved_at, setlist: songs });

test("the recent list loses no words: sets that only look alike are both kept, and no count or size ends it", () => {
  const first = entry(1, song("Alpha Hymn", "alpha bravo"), song("Bravo Hymn", "charlie"));
  const alike = entry(2, song("Alpha Hymn", "alpha bravo"), song("Charlie Hymn", "delta"));
  assert.deepEqual(remember([first], alike), [alike, first], "the newest first");
  let list = [];
  for (let n = 0; n < 40; n++) list = remember(list, entry(n, song(`Hymn ${n}`, "word ".repeat(20_000))));
  assert.equal(list.length, 40, "forty sets of 100,000 letters");
});

test("a plan's songs: how many went in, and by name the ones without words", () => {
  assert.equal(putIn(5, []), "Imported 5 songs.");
  assert.equal(putIn(1, []), "Imported 1 song.");
  assert.equal(putIn(5, ["Harbor Song"]), "I put in 5 of 6 songs. No words in Planning Center for: “Harbor Song”.");
  assert.equal(putIn(1, ["Harbor Song", "River Song"]), "I put in 1 of 3 songs. No words in Planning Center for: “Harbor Song”, “River Song”.");
});

test("the day a plan is for: from its date only when that is one whole day", () => {
  const day = dayOf("December 20, 2026");
  assert.deepEqual([day.getFullYear(), day.getMonth(), day.getDate(), day.getHours()], [2026, 11, 20, 0], "the day on this PC's clock");
  for (const none of ["December 19 & 20, 2026", "December 20 & 27, 2026", "Dec 20, 2026", "2026-12-20", "2026-12-20T15:00:00Z", "February 30, 2026", "No dates", "", undefined, null]) assert.equal(dayOf(none), null, String(none));
});

test("the songs are for another day than today: said by month and day, from the first minute to the last", () => {
  const day = dayOf("December 20, 2026");
  for (const today of [new Date(2026, 11, 20, 0, 0), new Date(2026, 11, 20, 23, 59)]) assert.equal(otherDay(day, today), null);
  for (const other of [new Date(2026, 11, 19, 23, 59), new Date(2026, 11, 21, 0, 0), new Date(2025, 11, 20, 10, 0)]) assert.equal(otherDay(day, other), "December 20");
  assert.equal(otherDay(null, new Date(2026, 11, 20)), null, "not known: nothing is said");
});

test("a set that would fill the browser's store leaves the list as it was: no old set goes, and the settings keep room", () => {
  const library = entry(1, song("Alpha Hymn", "a".repeat(4_000_000)));
  assert.equal(remember([library], entry(2, song("Bravo Hymn", "b".repeat(300_000)))).length, 2);
  const list = [library];
  assert.equal(remember(list, entry(3, song("Bravo Hymn", "b".repeat(600_000)))), list);
});

test("the same set again is one entry, at the top with its new time", () => {
  const a = entry(1, song("Alpha Hymn", "alpha")), b = entry(2, song("Bravo Hymn", "bravo"));
  const again = entry(3, song("Alpha Hymn", "alpha"));
  assert.deepEqual(remember([b, a], again), [again, b]);
});

test("the set from before the first word put right stays; every further word changes the one edited entry", () => {
  const a = entry(1, song("Alpha Hymn", "alpha brovo")), b = entry(2, song("Bravo Hymn", "bravo"));
  const first = entry(3, song("Alpha Hymn", "x")), second = entry(4, song("Alpha Hymn", "alpha bravo"));
  const one = remember([b, a], first, a.setlist);
  assert.deepEqual(one, [{ ...first, edited: true }, b, a]);
  const two = remember(one, second, first.setlist);
  assert.deepEqual(two, [{ ...second, edited: true }, b, a], "one row more for the set, not one for each word");
  // Loaded again, by a restart or from the list, it is still the edited one.
  const again = { ...second, saved_at: 5 }, third = entry(6, song("Alpha Hymn", "alpha bravo charlie"));
  assert.deepEqual(remember(remember(two, again), third, second.setlist), [{ ...third, edited: true }, b, a]);
  // Put back as it was: the first entry again, and the next word leaves it alone.
  const back = { ...a, saved_at: 7 };
  assert.deepEqual(remember(two, back, second.setlist), [back, b]);
  assert.deepEqual(remember([back, b], first, a.setlist), [{ ...first, edited: true }, back, b]);
  assert.deepEqual(remember([b], second, a.setlist), [{ ...second, edited: true }, b], "the store had refused the loaded set");
});

test("a word put right, a credit slide or a section makes another set", () => {
  const a = entry(1, song("Alpha Hymn", "alpha brovo"));
  const right = entry(2, song("Alpha Hymn", "alpha bravo"));
  const credit = structuredClone(a), verse = structuredClone(a);
  credit.setlist[0].slides[0].kind = "credit";
  verse.setlist[0].sections = [{ kind: "verse", slides: [0] }];
  for (const other of [right, credit, verse]) assert.equal(remember([a], other).length, 2);
});
