// The V10 Run-screen mock's tokens and contrast numbers (tests/gui/run-mock/run-mock.css): the tokens copied into
// the mock are the shipped values, and the numbers in .10x/reviews/2026-11-29-v10-comparator.md are what WCAG 2.2's
// formula gives. The page itself is walked by tests/gui/e2e.mjs under the mocked backend (Windows CI only); this file
// runs on all three CI systems. Grafted from the ponytail lane's test, rewritten for the base lane's two token values.
// Run: node --test tests/gui/run_mock.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const read = (p) => fs.readFileSync(new URL(p, import.meta.url), "utf8");
const tokens = (css) => Object.fromEntries([...css.replace(/\/\*[\s\S]*?\*\//g, "").match(/:root\s*\{[^}]*\}/g).join("\n").matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));

// The mock keeps V10's tokens (the values main.css shipped at V10, 2026-11-29) so the numbers below stay what the
// comparator record measured. The shipped :root moved to tokens v2 in V19b slice 1 (ADR-037, FA-81): tokens.test.mjs pins
// the shipped values and e2e.mjs checks them against the V19a overhaul mock, which is the look V14 builds on.
test("the tokens copied into run-mock.css are V10's shipped values", () => {
  const mock = tokens(read("./run-mock/run-mock.css"));
  const v10 = { "--bg": "#0a0a0f", "--surface": "#12121a", "--surface-2": "#1a1a26", "--border": "#2a2a3a", "--text": "#e4e4ef", "--text-dim": "#8888a0",
    "--accent": "#6366f1", "--accent-glow": "rgba(99, 102, 241, 0.3)", "--danger": "#ef4444", "--success": "#22c55e", "--radius": "12px" };
  for (const [name, value] of Object.entries(v10)) assert.equal(mock[name], value, name);
  assert.match(mock["--accent-strong"], /^#[0-9a-f]{6}$/);
  assert.match(mock["--field-border"], /^#[0-9a-f]{6}$/);
});

// WCAG 2.2 section 1.4.3 / 1.4.11: relative luminance from sRGB, ratio (L1 + 0.05) / (L2 + 0.05), four significant figures.
const lum = (hex) => { const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const ratio = (a, b) => { const [h, l] = [lum(a), lum(b)].sort((x, y) => y - x); return Number(((h + 0.05) / (l + 0.05)).toPrecision(4)); };

test("contrast: the record's numbers, and the mock's corrected tokens pass AA", () => {
  const t = tokens(read("./run-mock/run-mock.css"));
  const dark = t["--bg"]; // the chips' dark text is the page background colour
  // today's values (the record's "before" column)
  assert.equal(ratio("#ffffff", t["--accent"]), 4.467); // fails AA text (4.5)
  assert.equal(ratio(t["--border"], t["--surface"]), 1.323); // fails AA UI components (3.0)
  assert.equal(ratio(t["--border"], t["--surface-2"]), 1.222);
  assert.equal(ratio(t["--border"], t["--bg"]), 1.402);
  // the proposed values, as written in run-mock.css
  assert.equal(ratio("#ffffff", t["--accent-strong"]), 5.377);
  assert.equal(ratio(t["--accent-strong"], t["--surface"]), 3.465);
  assert.equal(ratio(t["--accent-strong"], t["--surface-2"]), 3.202);
  assert.equal(ratio(t["--accent-strong"], t["--bg"]), 3.673);
  assert.equal(ratio(t["--field-border"], t["--surface"]), 3.351);
  assert.equal(ratio(t["--field-border"], t["--surface-2"]), 3.097);
  assert.equal(ratio(t["--field-border"], t["--bg"]), 3.553);
  assert.ok(ratio("#ffffff", t["--accent-strong"]) >= 4.5);
  for (const bg of ["--surface", "--surface-2", "--bg"]) {
    assert.ok(ratio(t["--accent-strong"], t[bg]) >= 3, `accent-strong on ${bg}`);
    assert.ok(ratio(t["--field-border"], t[bg]) >= 3, `field-border on ${bg}`);
  }
  // the chips (44 F8): dark text on amber and green, white 20 px bold on red (large text, AA 3.0), white on grey
  assert.equal(ratio(dark, t["--amber"]), 9.197);
  assert.equal(ratio(dark, t["--success"]), 8.668);
  assert.equal(ratio("#ffffff", t["--danger"]), 3.763);
  assert.equal(ratio("#ffffff", t["--grey"]), 4.834);
  assert.equal(ratio(dark, t["--grey"]), 4.086); // why the strip's grey chip takes white text
  assert.equal(ratio("#ffffff", t["--amber"]), 2.148); // why the amber and green chips take dark text
  assert.equal(ratio("#ffffff", t["--success"]), 2.279);
});
