// The shipped :root (src/styles/main.css), the stage's (src/styles/stage.css)
// and Simple mode's rules (src/simple/simple.css) carry tokens v2 with the ring teal. The checks of the
// drawing they come from, pinned to the shipped numbers: every colour ships as hex and matches its OKLCH source comment;
// every text, field, ring, chip and light pair meets WCAG 2.2 AA with the numbers below; the accent is not
// red and keeps its distances from --danger and --ok under protanopia and deuteranopia (Machado 2009, severity 1); borders
// are alpha; the switch's corners are concentric; controls inherit the font; user-select is on buttons only; the focus ring
// has its :focus fallback; red is reserved for stop and problems; secondary text is a colour, never opacity;
// the constant tier has no motion, the occasional tier uses the tokens, and one reduced-motion rule covers the rest.
// Runs on all three CI systems (no browser).
// Run: node --test tests/gui/tokens.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const read = (f) => fs.readFileSync(new URL(f, import.meta.url), "utf8").split("\r\n").join("\n");
const main = read("../../src/styles/main.css"), stage = read("../../src/styles/stage.css"), simple = read("../../src/simple/simple.css"), day = read("../../src/styles/day.css");
const strip = (s) => s.replace(/\/\*[\s\S]*?\*\//g, "");
const block = (s, sel) => { const m = strip(s).match(new RegExp("(?:^|\\n)" + sel.replace(/[[\]"=().+*?^$|\\]/g, "\\$&") + "\\s*\\{([^}]*)\\}")); assert.ok(m, `rule ${sel}`); return m[1]; };
const decls = (body) => Object.fromEntries([...strip(body).matchAll(/(--[\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
// Every rule as [selector, body]; a keyframe step reads as its own rule ("from", "to"); @media wrappers are skipped.
const rules = (s) => [...strip(s).matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => [m[1].trim().split("\n").pop().trim(), m[2]]);
const selectorsWith = (s, re) => [...new Set(rules(s).filter(([, body]) => re.test(body)).map(([sel]) => sel))].sort();
const root = decls(block(main, ":root")), st = decls(block(stage, ":root"));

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
const dists = (a, b) => [dE(a, b), dE(cvd(a, "protan"), cvd(b, "protan")), dE(cvd(a, "deutan"), cvd(b, "deutan"))];

const SURFACES = ["--bg", "--surface", "--surface-2", "--surface-3"];

test("every colour token ships as hex and matches its OKLCH source comment; no oklch(), color-mix(), text-wrap or indigo ships", () => {
  const lines = [...(main + stage).matchAll(/(--[\w-]+):\s*(#[0-9a-f]{6});\s*\/\*\s*oklch\(([\d.]+) ([\d.]+) ([\d.]+)\)/g)];
  assert.equal(lines.length, 17, "OKLCH-commented tokens: 12 in main.css, 5 in stage.css");
  for (const [, name, shipped, L, C, H] of lines) {
    const from = oklch(Number(L), Number(C), Number(H));
    const off = Math.max(...rgb(shipped).map((x, i) => Math.abs(x - rgb(from)[i]) * 255));
    assert.ok(off <= 1.01, `${name}: ships ${shipped}, its OKLCH source gives ${from}`);
  }
  for (const [name, css] of [["main.css", main], ["stage.css", stage], ["simple.css", simple]]) {
    assert.doesNotMatch(strip(css), /oklch\(|color-mix\(|oklab|text-wrap/, `${name}: nothing the oldest WebKit lacks`);
    assert.doesNotMatch(css, /#6366f1|#818cf8|#5457e8|99, 102, 241|--accent-glow|--accent-strong|--field-border|--success|--radius\b/i, `${name}: no indigo, no old token name`);
  }
  // The names of the colours, and the type, radius and motion tokens.
  for (const k of ["--bg", "--surface", "--surface-2", "--surface-3", "--text", "--text-dim", "--border", "--border-strong", "--scrim", "--ok", "--warn", "--danger", "--idle", "--on-status", "--on-danger", "--accent", "--accent-hover", "--on-accent", "--focus", "--r-control", "--r-surface", "--r-pill", "--inset", "--dur-fast", "--dur-base", "--dur-slow", "--ease-out", "--ease-in", "--fs-small", "--fs-body", "--fs-status", "--fs-title", "--fs-state", "--dur-loop", "--ease-calm", "--stagger", "--dur-settle", "--shadow-overlay"]) assert.ok(root[k], k);
  assert.deepEqual([root["--r-control"], root["--r-surface"], root["--r-pill"], root["--inset"]], ["8px", "12px", "999px", "4px"]);
  assert.deepEqual([root["--fs-small"], root["--fs-body"], root["--fs-status"], root["--fs-title"]], ["14px", "16px", "17px", "20px"]);
  // The state word and the two motions of the UI overhaul: the loop's values and the settle.
  assert.deepEqual([root["--fs-state"], root["--dur-loop"], root["--ease-calm"], root["--stagger"], root["--dur-settle"]], ["26px", "1100ms", "cubic-bezier(0.45, 0, 0.55, 1)", "140ms", "500ms"]);
});

test("text on every surface, the field border, the focus ring and the danger text: their numbers, all AA", () => {
  const want = { "--text": [16.46, 15.52, 14.42, 12.88], "--text-dim": [8.565, 8.077, 7.502, 6.701] };
  for (const [fg, nums] of Object.entries(want)) SURFACES.forEach((s, i) => { assert.equal(ratio(root[fg], root[s]), nums[i], `${fg} on ${s}`); assert.ok(nums[i] >= 4.5); });
  const field = [3.799, 3.841, 3.783, 3.655];
  SURFACES.forEach((s, i) => { assert.equal(ratio(over(root["--border-strong"], root[s]), root[s]), field[i], `--border-strong on ${s}`); assert.ok(field[i] >= 3); });
  assert.equal(root["--focus"], "var(--accent)");
  const ring = [8.893, 8.386, 7.79, 6.957];
  SURFACES.forEach((s, i) => { assert.equal(ratio(root["--accent"], root[s]), ring[i], `the ring on ${s}`); assert.ok(ring[i] >= 3); });
  // --danger as text: the import error and the two status lines sit on --surface and --surface-2 (body size, 4.5); no
  // body-size red text sits on --surface-3 (the error toast keeps --text with a red border).
  const danger = [5.195, 4.899, 4.55, 4.064];
  SURFACES.forEach((s, i) => assert.equal(ratio(root["--danger"], root[s]), danger[i], `--danger on ${s}`));
  assert.ok(danger.slice(0, 3).every((n) => n >= 4.5));
});

test("the accent is the ring teal: dark text on it, not red, apart from --danger and --ok under every vision", () => {
  assert.deepEqual([root["--accent"], root["--accent-hover"], root["--on-accent"]], ["#09c2c7", "#06adb2", "#080d0e"]);
  assert.equal(ratio(root["--on-accent"], root["--accent"]), 8.893);
  assert.equal(ratio(root["--on-accent"], root["--accent-hover"]), 7.101);
  const h = hue(root["--accent"]);
  assert.ok(h > 45 && h < 330, `accent hue ${h.toFixed(1)} is not red`);
  // OKLab distance: normal vision, protanopia, deuteranopia (the accent never marks status).
  assert.deepEqual(dists(root["--accent"], root["--danger"]), [0.347, 0.267, 0.173]);
  assert.deepEqual(dists(root["--accent"], root["--ok"]), [0.145, 0.141, 0.135]);
  assert.ok(dE(root["--accent"], root["--danger"]) >= 0.3);
});

test("status chips and lights: their values on the surfaces, dark text on ok and warn, white only on danger and idle", () => {
  assert.deepEqual([root["--ok"], root["--warn"], root["--danger"], root["--idle"]], ["#22c55e", "#f59e0b", "#ef4444", "#6b7280"]);
  assert.equal(root["--on-status"], root["--bg"]);
  assert.equal(ratio(root["--on-status"], root["--ok"]), 8.579);
  assert.equal(ratio(root["--on-status"], root["--warn"]), 9.102);
  assert.equal(ratio(root["--on-danger"], root["--danger"]), 3.763); // large text only (20 px bold); no chip ships it yet
  assert.equal(ratio(root["--on-danger"], root["--idle"]), 4.834);
  for (const c of ["--ok", "--warn", "--danger", "--idle", "--accent"]) for (const s of SURFACES) assert.ok(ratio(root[c], root[s]) >= 3, `${c} light on ${s} (1.4.11)`);
  // Simple mode's light and the stage's chips read the tokens, never a literal.
  assert.match(block(simple, ".s-light"), /background: var\(--idle\)/);
  assert.match(block(simple, ".s-light.amber"), /var\(--warn\)/);
  assert.match(block(simple, ".s-light.green"), /var\(--ok\)/);
  assert.match(block(simple, ".s-light.red"), /var\(--danger\)/);
});

test("the stage: tokens v2, no red at all, chips with dark text, a static high-contrast BLANK pill, nothing under 14 px", () => {
  assert.deepEqual([st["--stage-bg"], st["--stage-text"], st["--stage-on"]], ["#040607", "#f1f6f7", "#040607"]);
  assert.equal(ratio(st["--stage-text"], st["--stage-bg"]), 18.63);
  assert.equal(ratio(st["--stage-dim"], st["--stage-surface"]), 8.077);
  assert.equal(ratio(st["--stage-dim"], st["--stage-bg"]), 8.896);
  assert.deepEqual([ratio(st["--stage-on"], st["--stage-ok"]), ratio(st["--stage-on"], st["--stage-warn"]), ratio(st["--stage-on"], st["--stage-accent"])], [8.911, 9.454, 9.236]);
  for (const c of ["--stage-ok", "--stage-warn", "--stage-accent"]) assert.ok(ratio(st[c], st["--stage-bg"]) >= 3 && ratio(st[c], st["--stage-surface"]) >= 3, `${c} chip against the stage`);
  assert.doesNotMatch(stage, /--stage-danger|--stage-success|#ef4444|239, 68, 68|:\s*white\b|#fff/, "no red, no white literal on the stage");
  assert.match(block(stage, '.stage-state[data-state="singing"]'), /background: var\(--stage-ok\); color: var\(--stage-on\)/);
  assert.match(block(stage, '.stage-state[data-state="inter_verse_silence"], .stage-state[data-state="blank_hold"]'), /background: var\(--stage-warn\); color: var\(--stage-on\)/);
  assert.match(block(stage, '.stage-state[data-state="listening"]'), /background: var\(--stage-accent\); color: var\(--stage-on\)/);
  const pill = block(stage, ".stage-blank-pill");
  assert.match(pill, /background: var\(--stage-text\);\s*color: var\(--stage-bg\);/);
  assert.doesNotMatch(pill, /animation|opacity/);
  assert.doesNotMatch(block(stage, ".stage-next"), /opacity/);
  for (const m of strip(stage).matchAll(/font-size:\s*(\d+)px/g)) assert.ok(Number(m[1]) >= 14, `stage font size ${m[1]}px`);
});

test("borders are alpha, fields use --border-strong, corners are concentric, overlays sit on the scrim", () => {
  assert.match(root["--border"], /^rgba\(255, 255, 255, 0\.\d+\)$/);
  assert.match(root["--border-strong"], /^rgba\(255, 255, 255, 0\.\d+\)$/);
  assert.equal(root["--scrim"], "rgba(8, 13, 14, 0.92)");
  for (const re of [/\.setting-group input\[type="text"\] \{[^}]*var\(--border-strong\)/, /\.presenter-config select \{[^}]*var\(--border-strong\)/, /\.pco-body select \{[^}]*var\(--border-strong\)/, /\.modal-text \{[^}]*var\(--border-strong\)/]) assert.match(main, re);
  assert.match(block(simple, ".fr-extra select"), /var\(--border-strong\)/);
  assert.match(block(simple, ".s-switch"), /gap: var\(--inset\); padding: var\(--inset\); background: var\(--surface\); border: 1px solid var\(--border\); border-radius: var\(--r-surface\)/);
  assert.match(block(simple, ".s-switch button"), /border-radius: calc\(var\(--r-surface\) - var\(--inset\) - 1px\)/);
  assert.match(block(simple, ".fr"), /background: var\(--scrim\)/);
  assert.match(block(simple, ".fr-card"), /background: var\(--surface-3\);[^}]*border-radius: var\(--r-surface\)/);
  assert.match(block(main, ".modal-overlay"), /background: var\(--scrim\)/);
  assert.match(block(main, ".modal-card"), /background: var\(--surface-3\)/);
  assert.match(block(main, ".toast"), /background: var\(--surface-3\)/);
});

test("controls inherit the font, user-select is on buttons only, the 2 px ring has its :focus fallback", () => {
  assert.match(main, /\nbutton, input, select, textarea \{ font: inherit; \}\n/);
  assert.match(main, /\nbutton \{ user-select: none; -webkit-user-select: none; \}\n/);
  assert.doesNotMatch(block(main, "body"), /user-select/);
  assert.doesNotMatch(block(stage, "body.stage"), /user-select/);
  assert.doesNotMatch(simple, /user-select/);
  assert.match(main, /\n:focus \{ outline: 2px solid var\(--focus\); outline-offset: 2px; \}\n:focus:not\(:focus-visible\) \{ outline: none; \}\n/);
  assert.equal((main.match(/outline:\s*(none|0)\b/g) || []).length, 1, "outline: none only in the :focus-visible fallback");
  assert.doesNotMatch(stage + simple, /outline:\s*(none|0)\b/);
  // Text on the accent is --on-accent everywhere; no white literal outside the token block.
  for (const sel of [".tab.active", ".file-btn", ".primary-btn", ".song-chip.active", ".status-badge.listening"]) assert.match(block(main, sel), /var\(--on-accent\)/, sel);
  assert.match(block(simple, '.s-switch button[aria-checked="true"]'), /background: var\(--accent\); color: var\(--on-accent\)/);
  for (const [name, css] of [["main.css", strip(main).replace(block(main, ":root"), "")], ["stage.css", strip(stage).replace(block(stage, ":root"), "")], ["simple.css", strip(simple)]]) assert.doesNotMatch(css, /:\s*white\b|#fff\b|#ffffff|#fecaca/, `${name}: no white or tint literal`);
});

test("red is reserved for stop and problems: the only rules that paint --danger; Listening and Call for help are not red", () => {
  assert.deepEqual(selectorsWith(main, /var\(--danger\)/), ["#update-text.update-error", ".import-error", ".listen-btn.active", ".pco-status.err", ".presenter-status.err", ".toast-error"]);
  assert.deepEqual(selectorsWith(simple, /var\(--danger\)/), [".s-light.red"]);
  assert.deepEqual(selectorsWith(stage, /var\(--(stage-)?danger\)|#ef4444/), []);
  assert.match(block(main, ".status-badge.listening"), /background: var\(--accent\); color: var\(--on-accent\); border-color: var\(--accent\)/);
  assert.match(block(main, ".listen-btn.active"), /background: var\(--danger\); border-color: var\(--danger\); color: var\(--on-danger\)/); // the control is STOP while following
  assert.doesNotMatch(block(main, ".listen-btn:hover"), /--accent|--on-accent/, "hover must not paint the listening look before the click");
  const help = block(simple, ".s-help");
  assert.match(help, /border: 1px solid var\(--border-strong\); border-radius: var\(--r-surface\); background: var\(--surface\)/);
  assert.doesNotMatch(help, /--danger/);
  // The mic meter carries meaning in two stops, ok to warn, never through red or the accent.
  assert.match(block(main, ".mic-meter-fill"), /linear-gradient\(to right, var\(--ok\), var\(--warn\)\)/);
});

test("secondary text is a colour, never opacity: opacity only on disabled controls, the edit hint and the toast keyframes", () => {
  // The disabled looks share one grouped rule under the button base, so the list carries it as one string.
  assert.deepEqual(selectorsWith(main, /opacity:/), ["#update-text", ".edit-hint", ".primary-btn:disabled, .secondary-btn:disabled, .file-btn:disabled, .listen-btn:disabled, .recent-row:disabled", ".slide-card:hover .edit-hint", "from", "to"]);
  assert.deepEqual(selectorsWith(simple, /opacity:/), [".s-switch button:disabled"]);
  assert.deepEqual(selectorsWith(stage, /opacity:/), []);
  assert.match(block(main, ".helper-sub"), /color: var\(--text-dim\)/);
  assert.match(block(main, ".heard-text"), /color: var\(--text-dim\)/);
  assert.match(block(main, ".slide-card.next .slide-text"), /color: var\(--text-dim\)/);
  assert.match(block(simple, ".help-files .off details"), /color: var\(--text-dim\)/);
});

test("motion: the constant tier has none, the occasional tier uses the tokens, one reduced-motion rule", () => {
  assert.doesNotMatch(strip(simple), /transition|animation|@keyframes/, "Simple mode, the first run and Call for help do not animate");
  assert.doesNotMatch(strip(stage), /transition|animation|@keyframes/, "the stage window does not animate");
  const motion = [...strip(main).matchAll(/(?:^|[{;])\s*(transition|animation):\s*([^;]+);/gm)].map((m) => m[2]);
  assert.equal(motion.length, 3, `transition and animation declarations: ${motion.join(" | ")}`);
  for (const v of motion) { assert.match(v, /var\(--dur-(fast|base)\)/, v); assert.match(v, /var\(--ease-(out|in)\)/, v); assert.doesNotMatch(v, /\b(all|infinite|width|height|left|top|margin|padding|linear)\b/, v); }
  assert.deepEqual([...main.matchAll(/@keyframes ([\w-]+)/g)].map((m) => m[1]), ["toast-in", "toast-out"]);
  assert.match(block(main, ".edit-hint"), /transition: opacity var\(--dur-fast\) var\(--ease-out\)/);
  assert.match(block(main, ".toast"), /animation: toast-in var\(--dur-base\) var\(--ease-out\)/);
  assert.match(block(main, ".toast.fading"), /animation: toast-out var\(--dur-base\) var\(--ease-in\) forwards/); // main.js removes the toast after 300 ms
  assert.deepEqual([root["--dur-fast"], root["--dur-base"], root["--dur-slow"]], ["120ms", "200ms", "300ms"]);
  assert.deepEqual([root["--ease-out"], root["--ease-in"]], ["cubic-bezier(0.22, 1, 0.36, 1)", "cubic-bezier(0.32, 0, 0.67, 0)"]);
  // One rule; it zeroes animation-delay too, so the hero's staggered layers never hold their hidden pose and pop in.
  assert.match(main, /@media \(prefers-reduced-motion: reduce\) \{ \*, \*::before, \*::after \{ animation-duration: 0s !important; animation-iteration-count: 1 !important; animation-delay: 0s !important; transition-duration: 0s !important; \} \}/);
  // day.css (the Day set and the Simple page's two motions): the one infinite animation is the working mark, in both sets (the loading marks join this list when they land);
  // the rings are static; the settle runs on the tokens; no catch-all.
  const dayInfinite = [...strip(day).matchAll(/([^{}]+)\{[^{}]*\binfinite\b[^{}]*\}/g)].map((m) => m[1].trim());
  assert.deepEqual(dayInfinite, [".s-mark-working"], `infinite in day.css: ${dayInfinite.join(" | ")}`);
  assert.doesNotMatch(strip(day), /\.s-ring[^{]*\{[^}]*animation/, "the rings do not move");
  assert.match(strip(day), /s-place var\(--dur-settle\) var\(--ease-out\)/, "the settle on the tokens");
  assert.doesNotMatch(strip(day), /transition:\s*all/, "no catch-all transition");
});

test("nothing a volunteer reads in Simple mode, the first run or Call for help is under 14 px", () => {
  for (const m of strip(simple).matchAll(/font-size:\s*(\d+)px/g)) assert.ok(Number(m[1]) >= 14, `simple.css font size ${m[1]}px`);
  assert.match(block(simple, ".s-status"), /font-size: var\(--fs-status\)/);
  assert.match(block(simple, ".s-link"), /font-size: var\(--fs-small\)/);
  assert.match(block(simple, ".fr-card"), /font-size: var\(--fs-body\)/);
  assert.match(block(simple, ".fr-card h2"), /font-size: var\(--fs-title\)/); // not the browser's 24 px
  for (const row of [".discovered-row", ".recent-row"]) assert.match(block(main, row), /border: 1px solid var\(--border-strong\)/, row); // a button's edge, 3:1 (1.4.11)
});

test("one button base, every hover in one (hover: hover) block, the type and radius tokens, the shadow token", () => {
  // The base is one grouped rule at column 0 with the five classes, 44 px, no transition; each look its own rule; the states after the block.
  const base = block(main, ".primary-btn, .secondary-btn, .file-btn, .listen-btn, .download-btn");
  assert.match(base, /min-height: 44px;[^}]*border-radius: var\(--r-control\);[^}]*font-size: var\(--fs-body\);[^}]*touch-action: manipulation/);
  assert.doesNotMatch(base, /transition/);
  for (const sel of [".secondary-btn", ".listen-btn", ".download-btn", ".download-btn.downloaded", ".listen-btn.active", ".primary-btn:active, .file-btn:active", ".secondary-btn:active, .listen-btn:active, .download-btn:active"]) block(main, sel);
  assert.match(block(main, ".secondary-btn"), /background: var\(--surface-2\); color: var\(--text\); border-color: var\(--border-strong\)/);
  assert.match(block(main, ".listen-btn"), /border-radius: var\(--r-pill\); background: var\(--surface\); color: var\(--accent\)/);
  // Every :hover in main.css sits inside the one @media (hover: hover) block (a touch screen keeps no hover).
  const [before, rest] = strip(main).split("@media (hover: hover) {");
  assert.ok(rest, "one @media (hover: hover) block");
  const [inside, after] = rest.split("\n}\n");
  assert.equal((before.match(/:hover/g) || []).length + (after.match(/:hover/g) || []).length, 0, "no :hover outside the block");
  assert.ok((inside.match(/:hover/g) || []).length >= 14);
  assert.ok(inside.indexOf(".listen-btn:hover") < strip(main).indexOf(".listen-btn.active {"), "the active Listen beats its hover by source order");
  assert.ok(inside.indexOf(".download-btn:hover") < strip(main).indexOf(".download-btn.downloaded {"), "the downloaded model beats its hover by source order");
  // The one size under 14 px in main.css is the diagnostic report's 11 px monospace.
  const small = [...strip(main).matchAll(/font-size:\s*(\d+)px/g)].map((m) => Number(m[1])).filter((n) => n < 14);
  assert.deepEqual(small, [11]);
  assert.match(block(main, ".modal-text"), /font-size: 11px/);
  // Literal radii only for the bars (half their height) and the round buttons; everything else a token.
  const literal = [...strip(main).matchAll(/border-radius:\s*([^;]+);/g)].map((m) => m[1]).filter((v) => !/^var\(--r-/.test(v)).sort();
  assert.deepEqual(literal, ["2px", "3px", "3px", "4px"]);
  assert.deepEqual([...strip(simple).matchAll(/border-radius:\s*([^;]+);/g)].map((m) => m[1]).filter((v) => !/^var\(--r-/.test(v) && !/^calc\(var\(--r-/.test(v)), ["50%", "50%"]); // the light and its well are circles
  // The shadow token, two layers of --bg's rgb, on the toast, the modal card and the first-run card; no other box-shadow.
  assert.match(root["--shadow-overlay"], /^0 8px 24px rgba\(8, 13, 14, 0\.5\), 0 2px 6px rgba\(8, 13, 14, 0\.35\)$/);
  assert.deepEqual(selectorsWith(main, /box-shadow:/), [".modal-card", ".toast"]);
  for (const sel of [".modal-card", ".toast"]) assert.match(block(main, sel), /box-shadow: var\(--shadow-overlay\)/);
  assert.match(block(simple, ".fr-card"), /box-shadow: var\(--shadow-overlay\)/); // the bridge: the first-run and help cards share the dialog look
  assert.doesNotMatch(strip(main).replace(block(main, ":root"), ""), /rgba\(0, 0, 0/, "no raw black outside :root");
});
