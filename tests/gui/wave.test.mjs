// The moving wave of the light look (src/wave.js): where its sheets lie, how high it stands for a sound, that it
// never shows more than it was told, and that it moves only while news comes in. How it looks is seen in the browser (setup_rows.mjs).
// Run: node --test tests/gui/wave.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { edge, next, rise, start, told } from "../../src/wave.js";

// Drawn at 30 pictures a second from `from` to `to`, in ms: what each picture shows, and whether the wave goes on after it.
const watch = (s, from, to, less = false) => { const seen = []; for (let at = from; at <= to; at += 33) { const on = next(s, at, less); seen.push({ at, on, ...s }); } return seen; };

test("a sheet's edge lies where the drawing it comes from puts it", () => {
  for (const [k, u, t, want] of [[1, 0, 0, 0.144727], [4, 2.5, 0, 0.362255], [9, 7, 3.2, 1.000258]]) assert.ok(Math.abs(edge(k, u, t) - want) < 1e-6, `${k}, ${u}, ${t}: ${edge(k, u, t)}`);
});

test("the sound lifts it in five steps, and it never lies flat", () => {
  assert.deepEqual([0, 0.012, 0.03, 0.09, 0.1, 0.15, 0.2, 0.25, 0.3, 1].map(rise), [0.25, 0.25, 0.4, 0.6, 0.6, 0.8, 0.8, 1, 1, 1]);
});

test("a download is uncovered up to its number, never past it, and a new one starts at its own", () => {
  const s = start();
  told(s, { percent: 0 }, 1000);
  let seen = watch(s, 1000, 1300);
  assert.ok(seen.every((x) => x.done === 0), "nothing before the first number");
  let last = 0;
  for (const [percent, at] of [[10, 1400], [37, 1700], [75, 2000]]) {
    told(s, { percent }, at);
    for (const { done } of watch(s, at, at + 290)) { assert.ok(done >= last && done <= percent / 100, `${done} at ${percent} %`); last = done; }
  }
  watch(s, 2300, 3100);
  assert.equal(s.done, 0.75, "it rests on the number itself");
  told(s, { percent: 5 }, 4000);
  assert.ok(watch(s, 4000, 4100).every((x) => x.done <= 0.05));
});

test("without a size to count to, the whole wave flows and no line says how far", () => {
  const s = start();
  told(s, { percent: null }, 0);
  watch(s, 0, 500);
  assert.deepEqual([s.done, s.line], [1, false]);
  told(s, { percent: 40 }, 600);
  assert.equal(s.line, true);
});

test("it moves while news comes in and stands 1 second after the last", () => {
  const s = start();
  told(s, { percent: 20 }, 1000);
  const seen = watch(s, 1000, 3000);
  assert.ok(seen.filter((x) => x.at < 2000).every((x) => x.on) && seen.filter((x) => x.at >= 2000).every((x) => !x.on));
  assert.ok(seen[20].phase > seen[1].phase, "it slides");
  assert.equal(new Set(seen.filter((x) => x.at >= 2000).map((x) => x.phase)).size, 1, "and then stays where it is");
});

test("a number that is known already is shown at once, and is no news", () => {
  const s = start();
  told(s, { percent: 37, old: true }, 5000);
  assert.deepEqual([next(s, 5010, false), s.done, s.phase], [false, 0.37, start().phase]);
});

test("silence is no news: the wave sinks and comes to rest", () => {
  const s = start(true);
  told(s, { level: 0.3 }, 0);
  watch(s, 0, 600);
  assert.ok(s.high > 0.95);
  for (let at = 600; at < 2000; at += 33) { told(s, { level: 0.004 }, at); next(s, at, false); }
  assert.equal(s.high, 0.25);
  assert.equal(next(s, 2010, false), false);
});

test("with the animations of the PC off nothing slides, and the number and the level still show at once", () => {
  const bar = start(), band = start(true);
  told(bar, { percent: 37 }, 0);
  told(band, { level: 0.3 }, 0);
  for (const s of [bar, band]) { const was = s.phase; assert.equal(next(s, 10, true), false); assert.equal(s.phase, was); }
  assert.deepEqual([bar.done, band.high], [0.37, 1]);
});
