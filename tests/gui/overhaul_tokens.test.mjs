// The V19a overhaul mock's tokens v2 (tests/gui/overhaul-mock/overhaul.css): each colour ships as hex and matches
// its OKLCH source comment; every text-on-surface pair, field border, focus ring and chip meets WCAG 2.2 AA with the
// numbers in .10x/reviews/2026-11-30-v19a-interface-audit.md § 8; the accent candidates are not red, stay apart from
// --danger in normal vision, and their distances under protanopia and deuteranopia (Machado 2009, severity 1) are
// pinned, not bounded (C is 0.098 under protanopia: it relies on shape and words); borders are alpha; the switch's
// corners are concentric; the constant tier has no motion. Runs on all three CI systems (no browser).
// Run: node --test tests/gui/overhaul_tokens.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const css = fs.readFileSync(new URL("./overhaul-mock/overhaul.css", import.meta.url), "utf8").split("\r\n").join("\n");
const block = (sel) => css.match(new RegExp(sel.replace(/[[\]"=]/g, "\\$&") + "\\s*\\{([^}]*)\\}"))[1];
const decls = (body) => Object.fromEntries([...body.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
const root = decls(block(":root"));
const accents = { b: root, a: { ...root, ...decls(block('[data-accent="a"]')) }, c: { ...root, ...decls(block('[data-accent="c"]')) } };

// sRGB, WCAG 2.2 relative luminance and ratio (four significant figures), alpha over a surface.
const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
const hex = (c) => "#" + c.map((x) => Math.round(Math.min(1, Math.max(0, x)) * 255).toString(16).padStart(2, "0")).join("");
const lin = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const gam = (c) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);
const lum = (h) => { const [r, g, b] = rgb(h).map(lin); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return Number(((x + 0.05) / (y + 0.05)).toPrecision(4)); };
const over = (value, bg) => { const m = value.match(/rgba\((\d+), (\d+), (\d+), ([\d.]+)\)/); const a = Number(m[4]); return hex([1, 2, 3].map((i, k) => (Number(m[i]) / 255) * a + rgb(bg)[k] * (1 - a))); };
// OKLab (Ottosson) both ways; OKLCH -> hex lowers chroma until the colour fits sRGB.
const toLab = (h) => { const [r, g, b] = rgb(h).map(lin); const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b), m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b), s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b); return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s]; };
const fromLab = ([L, a, b]) => { const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3; return [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s]; };
const oklch = (L, C, H) => { for (let c = C; c >= 0; c -= 0.001) { const v = fromLab([L, c * Math.cos((H * Math.PI) / 180), c * Math.sin((H * Math.PI) / 180)]); if (v.every((x) => x >= -1e-6 && x <= 1 + 1e-6)) return hex(v.map((x) => gam(Math.min(1, Math.max(0, x))))); } return null; };
const hue = (h) => { const [, a, b] = toLab(h); return ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360; };
const dE = (p, q) => { const [x, y] = [toLab(p), toLab(q)]; return Number(Math.hypot(x[0] - y[0], x[1] - y[1], x[2] - y[2]).toFixed(3)); };
const MACHADO = { protan: [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]], deutan: [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.01182, 0.04294, 0.968881]] };
const cvd = (h, k) => { const c = rgb(h).map(lin); return hex(MACHADO[k].map((r) => gam(Math.min(1, Math.max(0, r[0] * c[0] + r[1] * c[1] + r[2] * c[2]))))); };

const SURFACES = ["--bg", "--surface-1", "--surface-2", "--surface-3"];

test("every colour token ships as hex and matches its OKLCH source comment (override 8)", () => {
  const lines = [...css.matchAll(/(--[\w-]+):\s*(#[0-9a-f]{6});\s*\/\*\s*oklch\(([\d.]+) ([\d.]+) ([\d.]+)\)/g)];
  const inline = [...css.matchAll(/--accent: (#[0-9a-f]{6}); --accent-hover: (#[0-9a-f]{6});[^/]*\/\*[^:]*: oklch\(([\d.]+) ([\d.]+) ([\d.]+)\), hover oklch\(([\d.]+) ([\d.]+) ([\d.]+)\)/g)];
  assert.ok(lines.length >= 14, `OKLCH-commented tokens: ${lines.length}`);
  assert.equal(inline.length, 2, "the A and C candidates carry their OKLCH sources");
  const pairs = [...lines.map((m) => [m[1], m[2], m.slice(3, 6)]), ...inline.flatMap((m) => [["accent", m[1], m.slice(3, 6)], ["accent-hover", m[2], m.slice(6, 9)]])];
  for (const [name, shipped, [L, C, H]] of pairs) {
    const from = oklch(Number(L), Number(C), Number(H));
    const off = Math.max(...rgb(shipped).map((x, i) => Math.abs(x - rgb(from)[i]) * 255));
    assert.ok(off <= 1.01, `${name}: ships ${shipped}, its OKLCH source gives ${from}`);
  }
  assert.doesNotMatch(css.replace(/\/\*[\s\S]*?\*\//g, ""), /oklch\(|color-mix\(|oklab/, "no oklch() or color-mix() outside comments");
});

test("text on every surface, the field border and the focus ring: the record's numbers, all AA", () => {
  const t = root;
  const want = {
    "--text": [16.46, 15.52, 14.42, 12.88], "--text-muted": [8.565, 8.077, 7.502, 6.701],
  };
  for (const [fg, nums] of Object.entries(want)) SURFACES.forEach((s, i) => { assert.equal(ratio(t[fg], t[s]), nums[i], `${fg} on ${s}`); assert.ok(nums[i] >= 4.5); });
  const field = [3.799, 3.841, 3.783, 3.655];
  SURFACES.forEach((s, i) => assert.equal(ratio(over(t["--border-strong"], t[s]), t[s]), field[i], `--border-strong on ${s}`));
  for (const s of SURFACES) assert.ok(ratio(over(t["--border-strong"], t[s]), t[s]) >= 3);
  const focus = { b: [8.893, 8.386, 7.79, 6.957], a: [11.68, 11.02, 10.23, 9.139], c: [4.041, 3.811, 3.54, 3.162] };
  for (const [k, nums] of Object.entries(focus)) SURFACES.forEach((s, i) => { assert.equal(ratio(accents[k]["--accent"], t[s]), nums[i], `accent ${k} on ${s}`); assert.ok(nums[i] >= 3); });
  assert.equal(ratio(t["--stage-text"], t["--stage-bg"]), 18.63);
});

test("the accent candidates: text on them passes AA, none is red, each stays apart from --danger", () => {
  const onAccent = { b: [8.893, 7.101], a: [11.68, 9.577], c: [4.837, 5.999] };
  for (const [k, [fill, hover]] of Object.entries(onAccent)) {
    const t = accents[k];
    assert.equal(ratio(t["--on-accent"], t["--accent"]), fill, `on-accent on accent ${k}`);
    assert.equal(ratio(t["--on-accent"], t["--accent-hover"]), hover, `on-accent on hover ${k}`);
    assert.ok(fill >= 4.5 && hover >= 4.5);
    const h = hue(t["--accent"]);
    assert.ok(h > 45 && h < 330, `accent ${k} hue ${h.toFixed(1)} is not red`);
  }
  const danger = root["--danger"];
  // OKLab distance to --danger: normal vision, protanopia, deuteranopia (the record's distinguishability note).
  const want = { b: [0.347, 0.267, 0.173], a: [0.375, 0.345, 0.223], c: [0.315, 0.098, 0.189] };
  for (const [k, [n, p, d]] of Object.entries(want)) {
    const a = accents[k]["--accent"];
    assert.deepEqual([dE(a, danger), dE(cvd(a, "protan"), cvd(danger, "protan")), dE(cvd(a, "deutan"), cvd(danger, "deutan"))], [n, p, d], `accent ${k}`);
    assert.ok(n >= 0.3, `accent ${k} vs danger, normal vision`);
  }
  // Today's indigo, for comparison: 0.338 normal, 0.271 protan.
  assert.deepEqual([dE("#6366f1", danger), dE(cvd("#6366f1", "protan"), cvd(danger, "protan"))], [0.338, 0.271]);
});

test("status chips and lights: V10's rules on the v2 surfaces", () => {
  const t = root;
  assert.equal(ratio(t["--on-status"], t["--ok"]), 8.579);
  assert.equal(ratio(t["--on-status"], t["--warn"]), 9.102);
  assert.equal(ratio(t["--on-danger"], t["--danger"]), 3.763); // large text only: STOP is 20 px bold
  assert.match(block(".run-stop"), /font-size: 20px; font-weight: 700/);
  assert.equal(ratio(t["--on-danger"], t["--idle"]), 4.834); // the strip's "You're driving" chip
  for (const c of ["--ok", "--warn", "--danger", "--idle"]) for (const s of SURFACES) assert.ok(ratio(t[c], t[s]) >= 3, `${c} light on ${s} (1.4.11)`);
});

test("borders are alpha, corners are concentric, numbers are tabular, the constant tier has no motion", () => {
  assert.match(root["--border"], /^rgba\(255, 255, 255, 0\.\d+\)$/);
  assert.match(root["--border-strong"], /^rgba\(255, 255, 255, 0\.\d+\)$/);
  assert.match(block(".s-switch"), /padding: var\(--inset\); background: var\(--surface-1\); border: 1px solid var\(--border\); border-radius: var\(--r-surface\)/);
  assert.match(block(".s-switch button"), /border-radius: calc\(var\(--r-surface\) - var\(--inset\) - 1px\)/);
  assert.match(css, /\.num, #s-sentence, \.run-box-pos, \.run-reason, \.stage-pos, \.health-today \{ font-variant-numeric: tabular-nums; \}/);
  for (const k of ["--dur-fast", "--dur-base", "--dur-slow", "--ease-out", "--ease-in"]) assert.ok(root[k], k);
  assert.match(css, /@media \(prefers-reduced-motion: reduce\) \{ \*, \*::before, \*::after \{ animation-duration: 0s !important; animation-iteration-count: 1 !important; transition-duration: 0s !important; \} \}/);
  const shipped = css.slice(css.indexOf("/* Simple mode"), css.indexOf("/* The walkthrough harness"));
  assert.doesNotMatch(shipped, /transition|animation|@keyframes/, "Simple mode, the Run card, the health page and the strip do not animate");
  for (const m of css.slice(0, css.indexOf("/* The walkthrough harness")).matchAll(/font(?:-size)?:[^;]*?(\d+)px/g)) assert.ok(Number(m[1]) >= 14, `font size ${m[1]}px`);
});
