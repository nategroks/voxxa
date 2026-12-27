import assert from "node:assert/strict";
import fs from "node:fs";
import test from "node:test";
import { SAYS, freeShowRefusal, savedPassword, inputChoice, appChoices, appLine, savedApp, nothingFound, downloadFailed } from "../../src/setup/logic.js";

// The set-up guide's sentences are typed here from the list that was agreed, never read back from the code.
test("FreeShow's refusal decides what the guide says, and whether it asks for the password", () => {
  const ASK = "I need FreeShow's own password. In FreeShow, open “Settings”, then “Connections”. Type the password here and press “Connect”.";
  const WRONG = "That password didn't work. Check it in FreeShow and type it again.";
  const NONE = "FreeShow needs a password before I can change its slides. In FreeShow, open “Settings”, then “Connections”, and make one up. Then press “Search again”.";
  assert.deepEqual(freeShowRefusal("authentication required", false), [ASK, true]);
  assert.deepEqual(freeShowRefusal("authentication required", true), [WRONG, true]);
  for (const typed of [false, true]) assert.deepEqual(freeShowRefusal("FreeShow's API has no password. Set one in Settings → Connections.", typed), [NONE, false]);
  // Any other refusal says nothing about the password: a typed one stays in its field.
  assert.deepEqual(freeShowRefusal("network error: no reply in time", true), ["I couldn't connect to FreeShow. Check that it's open, then press “Connect”.", true]);
  assert.deepEqual(freeShowRefusal("Stop following first, then connect.", false), ["Stop following first, then connect.", false]);
});

test("the backend still refuses in the words the guide reads", () => {
  const rust = (name) => fs.readFileSync(new URL(`../../src-tauri/src/presenters/${name}`, import.meta.url), "utf8");
  assert.match(rust("mod.rs"), /AuthRequired => write!\(f, "authentication required"\)/);
  assert.match(rust("freeshow.rs"), /NO_PASSWORD: &str = "FreeShow's API has no password\. /);
});

test("a saved password is tried only on the FreeShow it was saved for", () => {
  const found = { kind: "free_show", host: "127.0.0.1", port: 5506 };
  const saved = { kind: "free_show", host: "localhost", port: 5506, password: "made-up" };
  assert.equal(savedPassword(saved, found), "made-up");
  assert.equal(savedPassword({ ...saved, host: "127.0.0.1" }, found), "made-up");
  assert.equal(savedPassword({ ...saved, host: "192.0.2.7" }, found), undefined);
  assert.equal(savedPassword({ ...saved, port: 5505 }, found), undefined);
  assert.equal(savedPassword({ ...saved, kind: "open_song" }, found), undefined);
  assert.equal(savedPassword({ ...saved, password: undefined }, found), undefined);
  assert.equal(savedPassword(null, found), undefined);
});

test("the inputs: one of several is never chosen for the person, a single one is, and a saved one stays", () => {
  const two = ["Desk USB input", "Laptop microphone"];
  assert.equal(inputChoice(two, null), null);
  assert.equal(inputChoice(two, "Laptop microphone"), "Laptop microphone");
  // "" is the old guide's Default, which nobody had to choose; an input that is not there any more is no choice either.
  assert.equal(inputChoice(two, ""), null);
  assert.equal(inputChoice(two, "Desk line input"), null);
  assert.equal(inputChoice(["Laptop microphone"], null), "Laptop microphone");
  assert.equal(inputChoice(["Laptop microphone"], ""), "Laptop microphone");
  assert.equal(SAYS.micPick, "Choose your sound board in this list. Not sure which one it is? Ask your sound person. No sound board? Choose a microphone.");
  assert.equal(SAYS.micNone, "I can't find a sound board or microphone. Ask your sound person to plug one into this PC. Then press “Search again”.");
});

test("no app found: Advanced's own key profiles by name, any other app last", () => {
  const advanced = [...fs.readFileSync(new URL("../../index.html", import.meta.url), "utf8").match(/<select id="select-keystroke-profile">([\s\S]*?)<\/select>/)[1].matchAll(/value="(.*?)">(.*?)</g)].map((m) => [m[1], m[2]]);
  assert.equal(appChoices(advanced).map(([, name]) => name).join("|"),
    "ProPresenter|EasyWorship|OpenLP|MediaShout|SongShow Plus|PowerPoint|Keynote|VideoPsalm|WorshipTools Presenter|Proclaim|FreeShow|Another app (arrow keys)");
  assert.deepEqual(appChoices(advanced).map(([value]) => value).sort(), advanced.map(([value]) => value).sort());
});

test("an app chosen from the list: the keys it gets, or that voxxa can talk to it once it is open", () => {
  assert.equal(SAYS.appPick, "I can't find your slides app. Open it and press “Search again”, or choose it here.");
  assert.equal(appLine("easy_worship", "EasyWorship"), "I'll press EasyWorship's keys for you. Keep it in front all service.");
  assert.equal(appLine("universal", "Another app (arrow keys)"), "I'll press the arrow keys for you. Keep your slides app in front all service.");
  for (const [value, name] of [["pro_presenter", "ProPresenter"], ["open_lp", "OpenLP"], ["free_show", "FreeShow"]]) {
    assert.equal(appLine(value, name), `I still can't find ${name}. Open it, then press “Search again”. Until then I'll press its keys, so keep it in front.`);
  }
});

test("no app found: a saved one that the search looks for is named, any other asks which app it is", () => {
  const apps = [["pro_presenter", "ProPresenter"], ["easy_worship", "EasyWorship"], ["open_lp", "OpenLP"], ["worship_tools_presenter", "WorshipTools Presenter"], ["free_show", "FreeShow"], ["universal", "Another app (arrow keys)"]];
  const PICK = "I can't find your slides app. Open it and press “Search again”, or choose it here.", closed = (name) => `I still can't find ${name}. Open it, then press “Search again”.`;
  for (const none of [null, {}]) assert.equal(nothingFound(none, apps), PICK);
  assert.equal(nothingFound({ kind: "free_show", host: "127.0.0.1", port: 5506 }, apps), closed("FreeShow"));
  assert.equal(nothingFound({ kind: "pro_presenter7_rest", host: "localhost" }, apps), closed("ProPresenter"));
  assert.equal(nothingFound({ kind: "open_lp_v2" }, apps), closed("OpenLP"));
  assert.equal(nothingFound({ kind: "open_song", host: "localhost" }, apps), closed("OpenSong"));
  assert.equal(nothingFound({ kind: "keystroke", keystroke_profile: "worship_tools_presenter" }, apps), closed("WorshipTools Presenter"));
  // Saved as keys, although voxxa could talk to it: until it is open the keys are what it gets.
  assert.equal(nothingFound({ kind: "keystroke", keystroke_profile: "free_show" }, apps), `${closed("FreeShow")} Until then I'll press its keys, so keep it in front.`);
  // The search does not look for these, or not where the app is: that it was not found says nothing.
  assert.equal(nothingFound({ kind: "keystroke", keystroke_profile: "easy_worship" }, apps), PICK);
  assert.equal(nothingFound({ kind: "keystroke" }, apps), PICK);
  assert.equal(nothingFound({ kind: "free_show", host: "192.0.2.7" }, apps), PICK);
});

test("a model that can't be saved is the PC's fault, any other failed download the internet's", () => {
  const NET = "The download didn't finish. Check the internet, then press “Download” again.";
  const DISK = "This PC may be full, so I couldn't save the file. Make some room, then press “Download” again.";
  // Every reason the backend gives in download_model, from its source: a new one has to be sorted here.
  const rust = fs.readFileSync(new URL("../../src-tauri/src/transcription/mod.rs", import.meta.url), "utf8");
  const from = rust.indexOf("let dir = engine.lock().await.model_dir.clone();"), body = rust.slice(from, rust.indexOf("\nfn ", rust.indexOf("async fn fetch_to", from)));
  const reasons = [...new Set([...body.matchAll(/(?:context\(|bail!\(|ensure!\(whole, )"([^"{]+)/g)].map((m) => m[1]))];
  assert.deepEqual(reasons.filter((r) => downloadFailed(r) === DISK), ["Failed to create model directory", "Failed to finish the model file", "Failed to create model file", "Failed to write chunk"]);
  assert.deepEqual(reasons.filter((r) => downloadFailed(r) === NET), ["Failed to start download", "The model server refused the download", "Error downloading chunk", "This is not the whole voice model."]);
  assert.equal(downloadFailed("network error: mock"), NET);
});

test("the app that is saved stands chosen in the list, however voxxa talks to it", () => {
  for (const none of [null, {}]) assert.equal(savedApp(none), null);
  assert.equal(savedApp({ kind: "keystroke", keystroke_profile: "easy_worship" }), "easy_worship");
  assert.equal(savedApp({ kind: "keystroke" }), "universal");
  assert.equal(savedApp({ kind: "free_show", host: "127.0.0.1" }), "free_show");
  for (const kind of ["pro_presenter7_rest", "pro_presenter7_ws", "pro_presenter6_ws"]) assert.equal(savedApp({ kind }), "pro_presenter");
  assert.equal(savedApp({ kind: "open_lp_v2" }), "open_lp");
  assert.equal(savedApp({ kind: "open_song" }), null); // it has no key profile
});
