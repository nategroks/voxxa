// Nothing in the window that does nothing: every control that index.html names is used by a script, and every name that a
// script exports is used by the page, not by its test alone.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const SRC = new URL("../../src/", import.meta.url);
const bare = (text) => text.replace(/\r\n/g, "\n").split("\n").map((l) => l.replace(/(^|\s)\/\/.*$/, "")).join("\n");
const scripts = fs.readdirSync(SRC, { recursive: true }).filter((n) => n.endsWith(".js"))
  .map((n) => [n.replaceAll("\\", "/"), bare(fs.readFileSync(new URL(n.replaceAll("\\", "/"), SRC), "utf8"))]);
const code = scripts.map(([, text]) => text).join("\n");
const times = (word) => code.match(new RegExp(`(?<![\\w$-])${word.replaceAll("$", "\\$")}(?![\\w$-])`, "g"))?.length ?? 0;

test("every field, list and button of the window is used by a script", () => {
  const html = fs.readFileSync(new URL("../index.html", SRC), "utf8");
  const ids = [...html.matchAll(/<(?:input|select|button|textarea)\b[^>]*?\bid="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(ids.length > 30, `${ids.length} controls`);
  assert.deepEqual(ids.filter((id) => times(id) === 0), []);
});

test("every name a script exports is used by the page", () => {
  const names = scripts.flatMap(([file, text]) => [...text.matchAll(/^export (?:async )?(?:const|let|function|class) ([\w$]+)/gm)].map((m) => [file, m[1]]));
  assert.ok(names.length > 60, `${names.length} names`);
  assert.deepEqual(names.filter(([, name]) => times(name) < 2).map((n) => n.join(" ")), []);
});
