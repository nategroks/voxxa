// The stage window never shows heard words. The stage source has no transcription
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
  // No transcription listener and no heard-WORDS element or text (`heard_voice`, a VAD-presence flag with no
  // words, is allowed — the stage says "Holding (no signal)", never a word).
  for (const [name, s] of [["stage.js", js], ["stage.html", html], ["stage.css", css]]) assert.ok(!/transcription|stage-heard|heard[\s_-]?words?/i.test(code(s)), name);
  assert.match(code(js), /listen\("slide-advanced"/);
  assert.match(code(js), /listen\("trace"/);
  // Before the first get_status answer the strip claims nothing: You're in charge.
  assert.match(html, /id="stage-strip" data-state="driving"/);
  assert.match(html, /id="stage-chip">✋ You&#39;re in charge</); // the entity: a bare quote in HTML misleads tokei's count
  // get_status every second: an uncertain position and Off have no event of their own.
  assert.match(code(js), /setInterval\(\(\) => Date\.now\(\) - traced > 1500 && initFromStatus\(\), 1000\)/);
  assert.match(read("../../src/run/logic.js"), /YOU = "✋ You're in charge";\r?\nexport const STRIP = \{ following: "▶ voxxa changes slides", holding: "‖ voxxa is waiting", driving: YOU, manual: YOU \}/);
  // The strip never transitions or animates (the constant tier): no such property in its rules.
  for (const rule of code(css).match(/\.stage-(strip|chip|pos)[^{]*\{[^}]*\}/g) || []) assert.ok(!/transition|animation/.test(rule), rule);
});

test("the built stage bundle (when dist/ exists) carries no transcription listener", () => {
  const dir = new URL("../../dist/assets/", import.meta.url);
  if (!fs.existsSync(dir)) return;
  const chunks = fs.readdirSync(dir).filter((f) => /\.js$/.test(f) && !/^(index|main)-/.test(f)); // every chunk but the main window's
  assert.ok(chunks.some((f) => /^stage-/.test(f)), "a stage chunk is built");
  for (const f of chunks) assert.ok(!/transcription|stage-heard/.test(fs.readFileSync(new URL(f, dir), "utf8")), f);
});
