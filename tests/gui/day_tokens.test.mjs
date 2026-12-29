// The Day theme (src/styles/day.css): the light set that data-theme="day" on <html> turns on (main.js sets it from
// the Look setting, voxxa.theme; without the attribute the dark set is on). The same WCAG 2.2
// checks as tokens.test.mjs, on the light surfaces: text and secondary text 4.5:1 on every surface; the accent, the four
// status colours and the strong border 3:1 on every surface (1.4.11); white on the accent and on every status colour
// 4.5:1; dark text on the two cards 4.5:1; every token the dark set names is re-pointed; nothing the oldest WebKit lacks;
// no colour literal in Simple mode's rules beyond the tokens. Runs with no browser.
// Run: node --test tests/gui/day_tokens.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const read = (f) => fs.readFileSync(new URL(f, import.meta.url), "utf8").split("\r\n").join("\n");
const day = read("../../src/styles/day.css"), main = read("../../src/styles/main.css"), simple = read("../../src/simple/simple.css"), html = read("../../index.html"), wave = read("../../src/styles/wave.css");
const strip = (s) => s.replace(/\/\*[\s\S]*?\*\//g, "");
const decls = (body) => Object.fromEntries([...strip(body).matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
const block = (s, sel) => { const m = strip(s).match(new RegExp("(?:^|\\n)" + sel.replace(/[[\]"=().+*?^$|\\]/g, "\\$&") + "\\s*\\{([^}]*)\\}")); assert.ok(m, `rule ${sel}`); return m[1]; };
const t = decls(block(day, ':root[data-theme="day"]')), dark = decls(block(main, ":root, #app"));

const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
const hex = (c) => "#" + c.map((x) => Math.round(Math.min(1, Math.max(0, x)) * 255).toString(16).padStart(2, "0")).join("");
const lin = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const lum = (h) => { const [r, g, b] = rgb(h).map(lin); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return Number(((x + 0.05) / (y + 0.05)).toPrecision(4)); };
const over = (value, bg) => { const m = value.match(/rgba\((\d+), (\d+), (\d+), ([\d.]+)\)/); const a = Number(m[4]); return hex([1, 2, 3].map((i, k) => (Number(m[i]) / 255) * a + rgb(bg)[k] * (1 - a))); };
const SURFACES = ["--bg", "--surface", "--surface-2", "--surface-3"];

test("the day set re-points every colour token the dark set names, as hex, and ships nothing the oldest WebKit lacks", () => {
  for (const k of Object.keys(dark).filter((k) => /^#|^rgba|^var/.test(dark[k]))) assert.ok(t[k], `${k} re-pointed`);
  for (const k of [...SURFACES, "--text", "--text-dim", "--ok", "--warn", "--danger", "--idle", "--accent", "--accent-hover", "--on-accent", "--on-status", "--on-danger", "--card-run", "--card-now", "--circle"]) assert.match(t[k], /^#[0-9a-f]{6}$/, k);
  assert.doesNotMatch(strip(day), /oklch\(|color-mix\(|oklab|text-wrap/);
  assert.doesNotMatch(html, /data-theme=/, "no hard-coded theme: main.js applies voxxa.theme");
  assert.ok(html.indexOf("/src/styles/main.css") < html.indexOf("/src/styles/day.css"), "day.css follows main.css");
});

test("each look tells the web engine whether it is dark: Linux draws the choice boxes itself, and pale text stood on a white one", () => {
  assert.match(block(main, ":root, #app"), /color-scheme: dark;/);
  assert.match(block(day, ':root[data-theme="day"]'), /color-scheme: light;/);
});

test("text 4.5:1 and the rings, status colours and strong border 3:1 on every light surface", () => {
  for (const s of SURFACES) {
    assert.ok(ratio(t["--text"], t[s]) >= 4.5, `--text on ${s}: ${ratio(t["--text"], t[s])}`);
    assert.ok(ratio(t["--text-dim"], t[s]) >= 4.5, `--text-dim on ${s}: ${ratio(t["--text-dim"], t[s])}`);
    for (const c of ["--accent", "--ok", "--warn", "--danger", "--idle"]) assert.ok(ratio(t[c], t[s]) >= 3, `${c} on ${s}: ${ratio(t[c], t[s])}`);
    assert.ok(ratio(over(t["--border-strong"], t[s]), t[s]) >= 3, `--border-strong on ${s}`);
  }
  assert.equal(t["--focus"], "var(--accent)");
  // The UI overhaul: secondary text on the two cards too; every status colour on the well (--surface-3)
  // in both sets; the status card's focus ring is --text in Day (the accent is 2.68:1 on the teal card).
  assert.equal(t["--text-dim"], "#3f4948");
  for (const c of ["--card-run", "--card-now"]) assert.ok(ratio(t["--text-dim"], t[c]) >= 4.5, `--text-dim on ${c}: ${ratio(t["--text-dim"], t[c])}`);
  for (const c of ["--ok", "--warn", "--danger", "--idle"]) { assert.ok(ratio(t[c], t["--surface-3"]) >= 3, `${c} on the Day well`); assert.ok(ratio(dark[c], dark["--surface-3"]) >= 3, `${c} on the dark well: ${ratio(dark[c], dark["--surface-3"])}`); }
  for (const c of ["--card-run", "--card-now"]) assert.ok(ratio(t["--text"], t[c]) >= 3, `the focus ring (--text) on ${c}`);
  assert.match(block(day, '[data-theme="day"] .s-status :focus-visible'), /outline-color: var\(--text\)/);
  assert.match(block(day, '[data-theme="day"] .s-well'), /border: 1.5px solid var\(--text\)/);
});

test("what sits on a colour: white on the accent and the status chips, dark text on the two cards, 4.5:1", () => {
  assert.equal(t["--on-accent"], "#ffffff");
  for (const c of ["--accent", "--accent-hover"]) assert.ok(ratio(t["--on-accent"], t[c]) >= 4.5, `--on-accent on ${c}: ${ratio(t["--on-accent"], t[c])}`);
  for (const c of ["--ok", "--warn", "--danger", "--idle"]) assert.ok(ratio(t["--on-status"], t[c]) >= 4.5, `--on-status on ${c}: ${ratio(t["--on-status"], t[c])}`);
  assert.ok(ratio(t["--on-danger"], t["--danger"]) >= 4.5);
  for (const c of ["--card-run", "--card-now", "--circle"]) assert.ok(ratio(t["--text"], t[c]) >= 4.5, `--text on ${c}: ${ratio(t["--text"], t[c])}`);
});

test("Simple mode's new pieces read tokens, never a literal; the switch keeps its concentric corners", () => {
  for (const sel of [".s-tool", ".s-circle", ".s-status", ".s-well", ".s-title", ".s-light", ".s-now", ".s-bar", ".s-fill"]) assert.doesNotMatch(block(simple, sel), /#[0-9a-f]{3,6}\b|rgba?\(/, sel);
  assert.match(block(simple, ".s-switch"), /gap: var\(--inset\); padding: var\(--inset\); background: var\(--surface\); border: 1px solid var\(--border\); border-radius: var\(--r-surface\)/);
  assert.match(block(simple, ".s-light"), /width: 40px; height: 40px; border-radius: 50%; background: var\(--idle\)/);
  assert.match(block(day, '[data-theme="day"] .s-switch'), /border-radius: var\(--r-pill\)/);
});

// The moving wave: its colours are the light look's alone, each with its OKLCH source; the paper that is not done
// yet and the front sheet are told apart by the ink line and the ink border, 3:1 on every colour they lie on.
test("the wave's colours: hex with their OKLCH source, in the light look only, and ink that is seen on each of them", () => {
  const toLab = (h) => { const [r, g, b] = rgb(h).map(lin); const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b), m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b), s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b); return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s]; };
  const lines = [...day.matchAll(/--wave-(\w+): (#[0-9a-f]{6}); \/\* oklch\(([\d.]+) ([\d.]+) ([\d.]+)\)/g)];
  assert.deepEqual(lines.map(([, name]) => name), ["paper", "air", ..."0123456789"]);
  for (const [, name, shipped, L, C, H] of lines) {
    const [l, a, b] = toLab(shipped), rad = (Number(H) * Math.PI) / 180;
    assert.ok(Math.hypot(l - L, a - C * Math.cos(rad), b - C * Math.sin(rad)) < 0.002, `--wave-${name} ${shipped}`);
    assert.ok(ratio(t["--text"], shipped) >= 3, `ink on --wave-${name}`);
  }
  assert.doesNotMatch(main + simple, /--wave-/);
  // Whatever wave.css shows, it shows in the light look; it moves nothing itself (src/wave.js draws), and it has no colour of its own.
  assert.match(block(wave, ".wave"), /^ display: none; $/);
  for (const [sel] of [...strip(wave).matchAll(/([^{}]+)\{[^{}]*:[^{}]*\}/g)].map((m) => [m[1].trim()]).filter(([sel]) => sel !== ".wave")) for (const one of sel.split("{").pop().split(",")) assert.match(one.trim(), /^\[data-theme="day"\] /, one);
  assert.doesNotMatch(strip(wave), /animation|transition|@keyframes|#[0-9a-f]{3,6}\b|rgba?\(/);
  assert.ok(html.indexOf("/src/styles/day.css") < html.indexOf("/src/styles/wave.css"), "wave.css follows day.css");
});
