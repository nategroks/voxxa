// V14 task 1f (FA-60, ADR-011): the stage window never shows heard words. The stage source has no transcription
// listener and no heard-words element; the built stage chunk and every chunk it can share (all but the main
// window's) carry none either, when dist/ exists (CI builds before this runs). Placeholder words only.
// Run: node --test tests/gui/stage_bundle.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const read = (p) => fs.readFileSync(new URL(p, import.meta.url), "utf8");
const code = (s) => s.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->/g, "");

test("the stage source: no transcription listener, no heard-words element, the strip with its three words", () => {
  const js = read("../../src/stage.js"), html = read("../../stage.html"), css = read("../../src/styles/stage.css");
  // No transcription listener and no heard-WORDS element or text (V21: `heard_voice`, a VAD-presence flag with no
  // words, is allowed — the stage says "Holding (no signal)", T-06, never a word).
  for (const [name, s] of [["stage.js", js], ["stage.html", html], ["stage.css", css]]) assert.ok(!/transcription|stage-heard|heard[\s_-]?words?/i.test(code(s)), name);
  assert.match(code(js), /listen\("slide-advanced"/);
  assert.match(code(js), /listen\("trace"/);
  // Before the first get_status answer the strip claims nothing: You're driving (V14 review, finding 6).
  assert.match(html, /id="stage-strip" data-state="driving"/);
  assert.match(html, /id="stage-chip">✋ You&#39;re driving</); // the entity: a bare quote in HTML misleads tokei's count
  // get_status every second: an uncertain position and Off have no event of their own.
  assert.match(code(js), /setInterval\(\(\) => Date\.now\(\) - traced > 1500 && initFromStatus\(\), 1000\)/);
  assert.match(read("../../src/run/logic.js"), /STRIP = \{ following: "▶ voxxa following", holding: "‖ voxxa holding", driving: "✋ You're driving" \}/);
  // The strip never transitions or animates (the constant tier, ADR-037): no such property in its rules.
  for (const rule of code(css).match(/\.stage-(strip|chip|pos)[^{]*\{[^}]*\}/g) || []) assert.ok(!/transition|animation/.test(rule), rule);
});

test("the built stage bundle (when dist/ exists) carries no transcription listener", () => {
  const dir = new URL("../../dist/assets/", import.meta.url);
  if (!fs.existsSync(dir)) return;
  const chunks = fs.readdirSync(dir).filter((f) => /\.js$/.test(f) && !/^(index|main)-/.test(f)); // every chunk but the main window's
  assert.ok(chunks.some((f) => /^stage-/.test(f)), "a stage chunk is built");
  for (const f of chunks) assert.ok(!/transcription|stage-heard/.test(fs.readFileSync(new URL(f, dir), "utf8")), f);
});
