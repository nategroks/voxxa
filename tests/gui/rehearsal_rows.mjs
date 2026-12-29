// The rehearsal: its button on the check page and its card, over the same mock as every row of e2e.mjs, in a file of its own so it can run
// alone. The mock listens to nothing: a row sends the events of the backend itself. Placeholder words only.
const SONGS = (n) => Array.from({ length: n }, (_, i) => ({ title: `Placeholder song ${i + 1}`, slides: [1, 2].map((k) => ({ text: `Song ${i + 1} line ${k}` })) }));
// The check's rows: [code, value, extra] of Sound, Slides app, Songs, Songs I know, Pedal or key, Saving.
const rows = (known = [1, 2, 3], over = {}) => [[0, -12, 0], [0, 1, 0], [0, 3, 0], known, [5, 0, 0], [0, 1, 0]].map((row, i) => over[i] || row);
const LINE = "Have the singers sing today's songs, in any order. I'll learn them. Your slides won't move.", STARTING = "I'm getting ready. One moment.";
const NO_SAVE = "This PC may be full, so I can't save what I learned. You can still start the service.";
const MIC = "I've lost the sound. Ask your sound person to check the cable. Then press “Start rehearsal” again.";
const HINT = "I can learn these songs first. Press “Start rehearsal” and have the singers sing each one once.";
const SOME = "I know 1 of 3 songs. Sing the other 2, or press “Done”.", START = "Let voxxa change slides", AGAIN = "Start rehearsal";

export default async function rehearsalRows({ ev, click, waitFor, load, shot, sleep, send, check, calls, metrics, look }) {
  const HOLD = 1100; // a press counts only a second after the card, or what its buttons do, changed
  const key = async (k, vk, { text, held = 0 } = {}) => { // `held`: how many times the keyboard repeats it
    const e = { key: k, code: k, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk, text };
    await send("Input.dispatchKeyEvent", { type: "keyDown", ...e });
    for (let i = 0; i < held; i++) { await sleep(100); await send("Input.dispatchKeyEvent", { type: "keyDown", autoRepeat: true, ...e }); }
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...e, text: undefined });
  };
  const enter = (o = {}) => key("Enter", 13, { text: "\r", ...o }), esc = (o) => key("Escape", 27, o), tab = () => key("Tab", 9);
  const script = (o) => ev(`const { result, ...rest } = ${JSON.stringify(o)}; Object.assign(__mock.st.health, rest); Object.assign(__mock.st.health.result, result || {}); return true`);
  const fresh = async ({ songs = SONGS(3), result = {} } = {}) => {
    await load();
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); return true`);
    await load();
    await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; __mock.models[0].downloaded = __mock.models[0].loaded = true;
      if (${!!songs}) { const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify({ setlist: songs }))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); } return true`);
    if (songs) await waitFor(`return !!__mock.st.songs`, 3000);
    await script({ delay: 50, result: { rows: rows(), new: [0, 1], part: [1], ...result } });
  };
  const answered = () => waitFor(`return !!document.getElementById("health")?.checkVisibility() && document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000);
  const toCheck = async (by = '[data-mode="songs"]') => { await click(by); return answered(); };
  // What a person sees of it, and what stands behind.
  const card = () => ev(`const q = (s) => document.querySelector(s), box = q("#rehearsal"); if (!box?.checkVisibility()) return null; const a = document.activeElement;
    return { line: q("#rh-line").textContent, note: q("#rh-nosave").checkVisibility() ? q("#rh-nosave").textContent : "", second: q("#rh-second").textContent,
      songs: [...box.querySelectorAll(".rh-songs li")].map((li) => [li.querySelector(".h-dot").dataset.colour, ...[...li.children].slice(1).map((e) => e.textContent)].join(" | ")),
      focus: a.id || a.className || a.tagName, behind: ["simple", "app"].every((id) => document.getElementById(id).inert) }`);
  const up = () => waitFor(`return !!document.getElementById("rehearsal")?.checkVisibility()`, 2000);
  const gone = () => waitFor(`return !document.getElementById("rehearsal").checkVisibility()`, 1000);
  const says = (line) => waitFor(`return document.getElementById("rehearsal").checkVisibility() && document.getElementById("rh-line").textContent === ${JSON.stringify(line)}`, 1500);
  const checkFront = () => ev(`return document.getElementById("health").checkVisibility() && document.activeElement.id === "health" && !document.querySelector("#simple").inert`);
  const N = `__mock.calls.filter((c) => c.cmd === "start_rehearsal").at(-1)?.args.n`;
  // An event of the backend; without a number it is the one of the card in front.
  const tell = (over = {}, songs = [0, 2, 1]) => ev(`__mock.emit("rehearsal", { n: ${N}, end: 0, songs: ${JSON.stringify(songs)}, singing: false, silent: false, saved: true, ...${JSON.stringify(over)} }); return true`);
  const ends = (end, saved = true, n = N) => ev(`__mock.emit("rehearsal", { n: ${n}, end: ${end}, saved: ${saved} }); return true`);
  // The card in front, listening, and old enough to be pressed.
  const listening = async (o = {}, songs) => { await fresh(o); await toCheck(); await click("#h-rehearse"); await up(); await tell({}, songs); await sleep(HOLD); };
  const tally = () => ev(`return ["start_rehearsal", "end_rehearsal", "check_ready", "start_listening"].map((c) => __mock.calls.filter((x) => x.cmd === c).length).join()`);

  // --- the button: with the hint, and only when a rehearsal can begin and is of use ---
  const button = () => ev(`const li = [...document.querySelectorAll("#h-rows > li")].find((e) => e.querySelector(".h-name").textContent === "Songs I know"), b = li?.querySelector("#h-rehearse");
    return { button: b ? b.textContent + " " + Math.round(b.getBoundingClientRect().height) + " " + li.hasAttribute("data-flag-floor") : "", after: [...(li?.querySelectorAll("p") || [])].map((e) => e.textContent).at(-1) || "" }`);
  const offers = async (name, want, hint = HINT) => { const b = await button(); check(`rehearsal: ${name}`, want ? b.button === `${AGAIN} 44 true` && b.after === hint : !b.button && !/rehearsal/i.test(b.after), JSON.stringify(b)); };
  await fresh();
  await toCheck();
  await offers("the check offers it under the songs voxxa does not know well, with the hint over it", true);
  await shot("check-rehearse-420");
  await click("#h-close");
  const answer = async (result) => { await script({ result }); await toCheck(); };
  await answer({ rows: rows([1, 1, 3]), new: [2], part: [] });
  await offers("one song, said of one", true, "I can learn this song first. Press “Start rehearsal” and have the singers sing it once.");
  await click("#h-close");
  await answer({ rows: rows([1, 3, 3], { 1: [3, 0, 0] }), new: [0, 1, 2], part: [] });
  await offers("a slides app that is not there does not hide it: nobody moves a slide", true);
  await click("#h-close");
  await answer({ rows: rows([0]), new: [], part: [] });
  await offers("not when voxxa knows every song", false);
  await click("#h-close");
  await answer({ rows: rows([1, 2, 3]), new: [0, 1], ears: false });
  await offers("not without the listening file", false);
  await click("#h-close");
  await ev(`delete __mock.st.health.result.ears; __mock.st.gettingReady = 2000; return true`);
  await sleep(1200);
  await toCheck();
  await offers("not while the graphics card is tried", false);
  await ev(`__mock.st.gettingReady = null; return true`);
  check("rehearsal: and there once that is over", await waitFor(`return !!document.getElementById("h-rehearse")`, 4000));
  await script({ delay: 1500 });
  await click("#h-again");
  await offers("not while the check runs", false);
  await click("#h-close");
  await script({ delay: 50, error: "placeholder" });
  await toCheck();
  await offers("not when the check failed", false);
  await click("#h-close");
  await script({ error: null });
  await click("#s-advanced");
  await click("#s-guide");
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
  await answered();
  await offers("not over the set-up guide", false);
  await click("#h-close");
  await click("#fr-skip");
  await click("#s-simple");
  await ev(`Object.assign(__mock.st, { running: true, following: 0 }); __mock.goto(2); return true`);
  await waitFor(`return document.getElementById("run-check").checkVisibility()`, 3000);
  await toCheck("#run-check");
  await offers("not while voxxa changes slides", false);

  // --- the whole way by keyboard ---
  await fresh();
  await toCheck();
  await ev(`document.getElementById("h-rehearse").focus(); return true`);
  const before = await tally();
  await enter({ held: 14 }); // held for more than a second
  await up();
  let c = await card();
  check("rehearsal: Enter opens the card with nothing pressed on it, however long it is held", c?.line === STARTING && c.focus === "card" && c.behind && !c.songs.length && c.second === START && !(await ev(`return document.getElementById("health").checkVisibility()`)), JSON.stringify(c));
  check("rehearsal: it asks the backend once and starts nothing else", before === "0,0,1,0" && (await tally()) === "1,0,1,0", `${before} -> ${await tally()}`);
  check("rehearsal: the number it sends is the time of the press", await ev(`const n = ${N}; return Number.isSafeInteger(n) && Date.now() - n < 60000`), String(await ev(`return ${N}`)));
  await tell({}, [0, 2, 1]);
  c = await card();
  check("rehearsal: each song with what voxxa knows of it, a dot and the words", c.line === LINE && JSON.stringify(c.songs) === JSON.stringify(["green | Placeholder song 1 | I know it", "amber | Placeholder song 2 | I know part of it", "idle | Placeholder song 3 | Not heard yet"]), JSON.stringify(c));
  await ev(`__mock.emit("rehearsal-level", { peak: 0.4, rms: 0.15 }); return true`);
  check("rehearsal: the bar follows the sound", await ev(`return document.getElementById("rh-level").style.transform === "scaleX(0.5)"`), await ev(`return document.getElementById("rh-level").style.transform`));
  const order = [];
  for (let i = 0; i < 2; i++) { await tab(); order.push((await card()).focus); }
  check("rehearsal: Tab goes to Done, then to the other button", order.join() === "rh-done,rh-second", order.join());
  await ev(`document.getElementById("rh-done").focus(); return true`);
  await sleep(HOLD);
  await enter();
  check("rehearsal: Done with songs missing asks once", (await says(SOME)) && (await card()).focus === "rh-done", JSON.stringify(await card()));
  await enter();
  check("rehearsal: a second press right after it does not count", (await sleep(200), await card())?.line === SOME && (await calls("end_rehearsal")) === 0);
  await sleep(HOLD);
  await enter();
  check("rehearsal: a second later it closes the card, and voxxa stops listening", (await gone()) && (await calls("end_rehearsal")) === 1 && !(await ev(`return document.getElementById("simple").inert`)));
  await sleep(200);
  check("rehearsal: after it the first page stands there, not the check, and nothing started", (await card()) === null && (await tally()) === "1,1,1,0" && !(await ev(`return document.getElementById("health").checkVisibility()`)), await tally());

  // --- a double click on the button, and presses in the card's first second ---
  await fresh();
  await toCheck();
  const at = await ev(`const e = document.getElementById("h-rehearse"); e.scrollIntoView({ block: "center" }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }`);
  for (const clickCount of [1, 2]) for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, ...at, button: "left", clickCount });
  await up();
  await click("#rh-second");
  await click("#rh-done");
  await esc();
  await sleep(300);
  check("rehearsal: a double click opens the card and nothing under the second click", (await card())?.line === STARTING && (await tally()) === "1,0,1,0", `${JSON.stringify(await card())} ${await tally()}`);
  await sleep(HOLD);
  await esc();
  check("rehearsal: Esc on the card itself closes it while it still starts", (await gone()) && (await tally()) === "1,1,1,0", await tally());

  // --- a held Esc is one press: it asks and does not close ---
  await listening();
  await esc({ held: 14 });
  check("rehearsal: Esc asks like Done, and held it does not close", (await card())?.line === SOME && (await calls("end_rehearsal")) === 0, JSON.stringify(await card()));
  await tell({ singing: true }, [0, 0, 0]);
  await sleep(HOLD);
  check("rehearsal: while the last song is sung the card goes on", (await card()).line === LINE, JSON.stringify(await card()));
  await tell({}, [0, 0, 0]);
  check("rehearsal: every song known", await says("All done. I know all 3 songs."), JSON.stringify(await card()));
  await shot("card-all-known-420");
  // The line is read aloud each time it changes: with every singer who goes on it would be another one.
  await ev(`window.__lines = []; new MutationObserver(() => __lines.push(document.getElementById("rh-line").textContent)).observe(document.getElementById("rh-line"), { childList: true, characterData: true, subtree: true }); return true`);
  for (const singing of [true, false, true]) await tell({ singing }, [0, 0, 0]);
  await sleep(100);
  check("rehearsal: they sing on, and the card stays with that and is not read again", (await card()).line === "All done. I know all 3 songs." && (await ev(`return __lines.length`)) === 0, await ev(`return __lines.join(" | ")`));
  await click("#rh-done");
  check("rehearsal: then Done closes at once", (await gone()) && (await calls("end_rehearsal")) === 1);

  await listening();
  await click("#rh-done");
  const asks = await says(SOME);
  await ev(`const now = Date.now.bind(Date); Date.now = () => now() + 31000; return true`);
  await tell();
  c = await card();
  await sleep(HOLD);
  await click("#rh-done");
  check("rehearsal: after half a minute the question makes room for the line, and Done asks again", asks && c.line === LINE && (await says(SOME)) && (await calls("end_rehearsal")) === 0, JSON.stringify(c));

  // --- the ways to close it, each of which stops the listening once ---
  const flagged = `__mock.emit("flag", { kind: "manual", text: "Placeholder notice.", detail: "Placeholder detail.", action: "listen" })`;
  for (const [name, act, opensCheck] of [
    ["its own button to the slides", () => click("#rh-second"), true],
    ["the tray's STOP", () => ev(`__mock.emit("tray-stop"); return true`), false],
    ["the tray's Turn off voxxa", () => ev(`__mock.emit("tray-turn-off"); return true`), false],
    ["the pedal, long before the backend's last word,", () => ev(`__mock.emit("trace", { kind: "operator", t: 1, kind_code: 3, source: 0 }); return true`), false],
    ["an end in the backend", () => ends(1), false],
    ["the tray's big button", () => ev(`__mock.emit("tray-listen"); return true`), true],
    ["a Stream Deck's start", () => ev(`__mock.emit("gate-check", { ticket: 61 }); return true`), true],
    ["a message's button, in the list that “Show” opens,", async () => { await ev(`${flagged}; return true`); await waitFor(`return document.querySelector("#flags .flag-more").checkVisibility()`, 2000); await click("#flags .flag-more"); await sleep(400); await click("#flags .flag-act"); }, true], // it fades in
  ]) {
    await listening();
    await script({ delay: 1500 });
    await act();
    const closed = await gone(), front = opensCheck ? await waitFor(`return document.getElementById("health").checkVisibility()`, 2000) && await checkFront() : !(await ev(`return document.getElementById("health").checkVisibility()`));
    await sleep(200); // its last event comes
    check(`rehearsal: ${name} closes the card${opensCheck ? " and the check has the focus" : ""}`, closed && front && (await card()) === null && (await tally()) === `1,1,${opensCheck ? 2 : 1},0`, `${closed} ${front} ${await tally()} ${JSON.stringify(await card())}`);
  }

  // --- what a person does with the slides meanwhile: the rehearsal goes on ---
  await listening();
  for (const p of [{ kind: "operator", kind_code: 7, source: 0 }, { kind: "operator", kind_code: 4, source: 2 }, { kind: "decision", kind_code: 3 }]) await ev(`__mock.emit("trace", ${JSON.stringify(p)}); return true`);
  await sleep(300);
  check("rehearsal: Next and every other line of the trace leave the card alone", (await card())?.line === LINE && (await calls("end_rehearsal")) === 0, JSON.stringify(await card()));

  // --- from the card to the service ---
  await listening();
  await script({ result: { rows: rows([0]), new: [], part: [] } });
  await click("#rh-second");
  check("rehearsal: with nothing to read in the check voxxa starts by itself, once", (await waitFor(`return __mock.st.running`, 4000)) && (await tally()) === "1,1,2,1" && !(await ev(`return document.getElementById("health").checkVisibility()`)), await tally());
  await listening();
  await click("#rh-second");
  await answered();
  await sleep(600);
  const waits = await tally();
  await click("#h-start");
  check("rehearsal: with a yellow line it waits for the press on the check", waits === "1,1,2,0" && (await waitFor(`return __mock.st.running`, 3000)) && (await tally()) === "1,1,2,1", `${waits} -> ${await tally()}`);

  // --- a STOP or an Off on that way: voxxa stays off, whatever step it is at ---
  const none = { rows: rows([0]), new: [], part: [] }; // nothing to read: voxxa would start by itself
  // `startDelay`: how long the start takes. It is set before the press, or a slow PC sets it after the start has begun.
  const service = async (delay, startDelay = 300) => { await listening(); await script({ delay, result: none }); await ev(`__mock.st.startDelay = ${startDelay}; return true`); await click("#rh-second"); };
  const off = () => ev(`return !__mock.st.running && !document.getElementById("rehearsal").checkVisibility()`);
  for (const [name, act] of [["the tray's STOP", `__mock.emit("tray-stop")`], ["the pedal", `__mock.follow(3)`], ["the tray's Turn off voxxa", `__mock.emit("tray-turn-off")`]]) {
    await service(1500);
    await waitFor(`return document.getElementById("health").checkVisibility()`, 2000);
    await sleep(300);
    await ev(`${act}; return true`);
    await sleep(2200); // the check has answered by now
    check(`rehearsal: ${name} while the check after the card runs: voxxa does not start`, (await off()) && (await calls("start_listening")) === 0, await tally());
    await service(50, 1500);
    await waitFor(`return __mock.calls.some((c) => c.cmd === "start_listening")`, 4000);
    await sleep(300);
    await ev(`${act}; return true`);
    await sleep(2200);
    check(`rehearsal: ${name} while voxxa starts after it: it is off again`, (await off()) && (await calls("start_listening")) === 1, await tally());
  }
  // The backend had taken the pedal's STOP just before the start, and its line comes to the window after it.
  await service(50, 1000);
  await waitFor(`return __mock.calls.some((c) => c.cmd === "start_listening")`, 4000);
  await ev(`__mock.hold(3); return true`);
  await sleep(1800);
  check("rehearsal: a STOP from the pedal that the window hears of only after its start: voxxa is off again", (await off()) && (await calls("start_listening")) === 1, `${await tally()} ${await ev(`return __mock.st.running`)}`);
  await click('[data-mode="songs"]');
  await answered();
  await click("#h-start");
  check("rehearsal: and the next start that a person presses goes", (await waitFor(`return __mock.st.running && __mock.st.following === 0`, 4000)) && (await sleep(600), await ev(`return __mock.st.running && __mock.st.following === 0`)));

  // --- closed in the moment of its press: the backend hears "Done" before the rehearsal that it is for, which then listens ---
  await fresh();
  await ev(`__mock.st.rehearsalError = new Promise(() => {}); return true`); // it waits for its place
  await toCheck();
  await click("#h-rehearse");
  await up();
  await ev(`__mock.emit("trace", { kind: "operator", t: 1, kind_code: 3, source: 0 }); return true`);
  await gone();
  await tell();
  check("rehearsal: it listens and its card is closed: it is ended again", await waitFor(`return __mock.calls.filter((c) => c.cmd === "end_rehearsal").length === 2`, 1000), await tally());

  // --- a start that is refused ---
  const refused = async (why) => { await fresh(); await ev(`__mock.st.rehearsalError = ${JSON.stringify(why)}; return true`); await toCheck(); await click("#h-rehearse"); await sleep(400); return card(); };
  c = await refused("running");
  check("rehearsal: refused because voxxa changes slides: no card, no check", c === null && !(await ev(`return document.getElementById("health").checkVisibility()`)) && (await calls("start_listening")) === 0, JSON.stringify(c));
  c = await refused("check");
  check("rehearsal: refused for what the check knows: the check stands there", c === null && (await answered()) && (await checkFront()) && (await calls("start_listening")) === 0, JSON.stringify(c));
  await click("#h-start");
  check("rehearsal: and its button starts voxxa", await waitFor(`return __mock.st.running`, 3000));
  c = await refused("sound");
  check("rehearsal: refused without sound", c?.line === MIC && c.second === AGAIN && !c.songs.length, JSON.stringify(c));
  c = await refused("I can't find the microphone you chose. Check its cable to this PC, then try again.");
  check("rehearsal: refused without the microphone that was chosen", c?.line === "I couldn't start. I can't find the microphone you chose. Check its cable to this PC, then try again." && c.second === AGAIN, JSON.stringify(c));
  await ev(`__mock.st.rehearsalError = null; return true`);
  await sleep(HOLD);
  await click("#rh-second");
  check("rehearsal: Start rehearsal on the card begins another", (await says(STARTING)) && (await calls("start_rehearsal")) === 2 && (await card()).focus === "card" && (await calls("end_rehearsal")) === 0, JSON.stringify(await card()));

  await fresh();
  await ev(`__mock.st.rehearsalError = new Promise((done) => (window.refuse = done)); return true`);
  await toCheck();
  await click("#h-rehearse");
  await up();
  await sleep(HOLD);
  await click("#rh-done");
  const left = await gone();
  await ev(`refuse("check"); return true`);
  await sleep(300);
  check("rehearsal: a refusal that comes after Done opens no check", left && (await card()) === null && !(await ev(`return document.getElementById("health").checkVisibility()`)) && (await tally()) === "1,1,1,0", await tally());

  // --- its last word: not saved, and an older rehearsal's ---
  await listening({}, [0, 0, 0]);
  await ev(`Object.assign(__mock.st, { unsaved: true, endDelay: 600 }); return true`); // long enough to see the card gone before it
  await click("#rh-done");
  const away = await gone();
  c = (await says(NO_SAVE)) && (await card());
  check("rehearsal: after Done the card comes back when a song could not be saved", away && c && !c.note && c.second === START && c.focus === "card" && c.behind, JSON.stringify(c));
  await sleep(HOLD);
  await click("#rh-done");
  await sleep(300);
  check("rehearsal: and Done closes it for good", (await card()) === null);
  for (const [name, then] of [["a start", async () => { await click("#rh-second"); await answered(); }], ["a check that was left again", async () => { await script({ delay: 1500 }); await click("#rh-second"); await waitFor(`return document.getElementById("health").checkVisibility()`, 2000); await click("#h-close"); await ends(1, false); }]]) {
    await listening();
    await ev(`__mock.st.unsaved = true; return true`);
    await then();
    await sleep(300);
    check(`rehearsal: it does not come back after ${name}`, (await card()) === null, JSON.stringify(await card()));
  }
  await listening({}, [0, 0, 0]);
  await ev(`__mock.st.rehearsal = null; return true`); // its last event comes late
  await click("#rh-done");
  await gone();
  await toCheck();
  await click("#h-start");
  await waitFor(`return __mock.st.running`, 3000);
  await ends(1, false);
  await sleep(300);
  check("rehearsal: nor over a service, when its last word comes late", (await card()) === null && (await ev(`return __mock.st.running`)), JSON.stringify(await card()));
  await listening({}, [0, 0, 0]);
  const older = await ev(`return ${N}`);
  await click("#rh-done");
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
  await answered();
  await click("#h-rehearse");
  await up();
  await tell({}, [1, 1, 1]);
  for (const late of [`end: 1, saved: true`, `end: 1, saved: false`, `end: 3, saved: true`, `end: 0, songs: [0, 0, 0], singing: false, silent: false, saved: true`]) await ev(`__mock.emit("rehearsal", { n: ${older}, ${late} }); return true`);
  c = await card();
  check("rehearsal: what an older one still says changes nothing on the newer card", c?.line === LINE && !c.note && c.songs.every((s) => s.startsWith("idle")), JSON.stringify(c));
  await ends(2);
  await ev(`__mock.emit("rehearsal-level", { peak: 0.4, rms: 0.15 }); return true`);
  c = await card();
  check("rehearsal: after 20 minutes without a song it says so, the songs stay and the bar rests", c?.line === "I didn't hear today's songs for 20 minutes, so I stopped. Everything I learned is saved." && c.second === AGAIN && c.songs.length === 3 && (await ev(`return document.getElementById("rh-level").style.transform`)) === "scaleX(0)", JSON.stringify(c));

  // --- a question of the Run card at the same time: the rehearsal covers the window, and the question waits under it. The window can
  // still take voxxa for running when the card opens, for the status it reads waits for the slides app ---
  const question = () => ev(`return document.getElementById("resume").checkVisibility()`);
  const doubt = async () => {
    await ev(`Object.assign(__mock.st, { running: true, following: 0, uncertain: true, presenter: { kind: "open_song", display_name: "Stand-in", connected: true, capabilities: { can_blank: true, can_goto_slide: false } } }); __mock.goto(2); return true`);
    return waitFor(`return document.getElementById("resume").checkVisibility()`, 4000);
  };
  const stops = async (n = 8) => { const out = []; for (let i = 0; i < n; i++) { await tab(); out.push(await ev(`const a = document.activeElement; return a === document.body ? "" : a.id || a.tagName`)); } return [...new Set(out)].filter(Boolean).sort().join(); };
  const inert = () => ev(`return [...document.querySelectorAll("[inert]")].map((e) => e.id || e.className || e.tagName).join(" ")`);
  for (const order of ["the rehearsal, then the question", "the question, then the rehearsal"]) {
    if (order.startsWith("the rehearsal")) { await listening(); await doubt(); } else {
      await fresh();
      await doubt();
      await ev(`__mock.st.rehearsal = 5; __mock.emit("rehearsal", { n: 5, end: 0, songs: [0, 2, 1], singing: false, silent: false, saved: true }); return true`);
      await up();
      await sleep(HOLD);
    }
    const front = await ev(`const o = document.getElementById("rehearsal").getBoundingClientRect(), at = (id) => { const r = document.getElementById(id).getBoundingClientRect(); return document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2)?.id; };
      return { whole: o.top === 0 && o.left === 0 && Math.round(o.right) === innerWidth && Math.round(o.bottom) === innerHeight, done: at("rh-done"), stop: at("run-stop"), yes: at("resume-yes") }`);
    check(`rehearsal and a question (${order}): the rehearsal is in front and covers the window, STOP's group and the question too`, (await question()) && front.whole && front.done === "rh-done" && front.stop !== "run-stop" && front.yes !== "resume-yes", JSON.stringify(front));
    const reached = await stops();
    check(`rehearsal and a question (${order}): Tab goes round the rehearsal's two buttons and nothing else`, reached === "rh-done,rh-second", reached);
    await shot(`card-rehearsal-over-question-${order.startsWith("the rehearsal") ? 1 : 2}`);
    await esc();
    check(`rehearsal and a question (${order}): Esc answers for the rehearsal alone`, (await card())?.line === SOME && (await question()), JSON.stringify(await card()));
    await sleep(HOLD);
    await esc();
    check(`rehearsal and a question (${order}): closed, the question has the keys`, (await gone()) && (await question()) && (await ev(`return document.activeElement.matches("#resume .card")`)) && (await tab(), await ev(`return document.activeElement.id`)) === "resume-yes", await ev(`return document.activeElement.id || document.activeElement.tagName`));
    await ev(`__mock.st.uncertain = false; return true`);
    check(`rehearsal and a question (${order}): and once both are gone nothing stays out of reach`, (await waitFor(`return !document.getElementById("resume").checkVisibility()`, 3000)) && (await inert()) === "", await inert());
  }
  // --- it comes back with its last word while the help file is open: it waits under that card ---
  await listening({}, [0, 0, 0]);
  await ev(`__mock.st.rehearsal = null; return true`); // its last event comes late
  await click("#rh-done");
  await gone();
  await click("#s-help");
  await waitFor(`return document.getElementById("help").checkVisibility() && !document.getElementById("help-save").disabled`, 3000);
  await ends(1, false);
  await sleep(200);
  const inHelp = await stops();
  check("rehearsal: back while the help file is open, it takes no key from it", inHelp.includes("help-save") && !inHelp.includes("rh-"), inHelp);
  await esc();
  check("rehearsal: Esc closes the help file alone, and the card is there with the keys", (await waitFor(`return !document.getElementById("help").checkVisibility()`, 500)) && (await card())?.line === NO_SAVE && (await card()).focus === "card", JSON.stringify(await card()));
  await sleep(HOLD);
  await click("#rh-done");
  check("rehearsal: closed too, nothing stays out of reach", (await gone()) && (await inert()) === "", await inert());

  // --- a notice over it: who goes there with the keyboard stays there while the window polls, and one Esc is for the notice alone ---
  const inNotices = () => ev(`return !!document.activeElement.closest("#flags")`);
  for (const [page, w, h] of [["the first page", 420, 600], ["Advanced mode", 1000, 800]]) {
    await listening();
    if (page !== "the first page") { await click("#rh-done"); await sleep(HOLD); await click("#rh-done"); await gone(); await click("#s-advanced"); await toCheck("#listen-btn"); await click("#h-rehearse"); await up(); await tell(); await sleep(HOLD); }
    await metrics(w, h, 1);
    const ended = await calls("end_rehearsal");
    await ev(`${flagged}; for (let i = 0; i < 2; i++) await new Promise(requestAnimationFrame); return true`); // the window gives a notice its place a frame after it is drawn, and Tab goes to it there
    await waitFor(`return [...document.querySelectorAll("#flags .flag, #flags .flag-more")].some((e) => e.checkVisibility())`, 2000);
    for (let i = 0; i < 6 && !(await inNotices()); i++) await tab();
    if (await ev(`return document.activeElement.matches("#flags .flag-more")`)) await enter(); // no room beside the card: this opens the list of notices
    const there = await inNotices();
    await sleep(2300); // two polls later
    check(`rehearsal over ${page}: the focus stays on a notice`, there && (await inNotices()), `${there} ${JSON.stringify(await card())}`);
    await esc();
    check(`rehearsal over ${page}: Esc there closes the notice and does not answer the card`, (await ev(`return !document.querySelector("#flags.open, #flags .flag:not(.leaving):not([hidden])")`)) && (await card())?.line === LINE && (await calls("end_rehearsal")) === ended, JSON.stringify(await card()));
    await metrics(420, 600, 1);
    await ev(`__mock.emit("tray-stop"); return true`);
    await gone();
    if (page !== "the first page") await click("#s-simple");
  }

  // --- a press beside it, on its shade: nothing has the focus then, and the card has it again a moment later ---
  await listening();
  for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x: 6, y: 300, button: "left", clickCount: 1 });
  const nowhere = await ev(`return document.activeElement === document.body`);
  await sleep(1500);
  c = await card();
  check("rehearsal: a press beside the card, and the card has the focus again", nowhere && c?.focus === "card", `${nowhere} ${JSON.stringify(c)}`);

  // --- a message from before the rehearsal stays until somebody closes it: it never lies over the card, so the sentence is read whole ---
  for (const [page, songs] of [["the first page", 3], ["the first page", 1], ["Advanced mode", 3]]) {
    await fresh({ songs: SONGS(songs), result: { rows: rows([1, songs, songs]), new: [...Array(songs).keys()], part: [] } });
    await ev(`${flagged}; return true`);
    if (page !== "the first page") await click("#s-advanced");
    await toCheck(page === "the first page" ? undefined : "#listen-btn");
    await click("#h-rehearse");
    await up();
    await tell({}, Array(songs).fill(1));
    for (const [w, h, scale] of [[420, 600, 1], [1000, 800, 1], [320, 340, 1], [210, 300, 2]]) {
      await metrics(w, h, scale);
      await sleep(700); // the notices look for their place twice a second
      const f = await ev(`const r = (e) => e.getBoundingClientRect(), card = r(document.querySelector("#rehearsal .card")), up = [...document.querySelectorAll("#flags .flag:not(.leaving), #flags .flag-more")].filter((e) => !e.hidden).map(r);
        return { shown: up.length, over: up.filter((b) => b.top < card.bottom && card.top < b.bottom && b.left < card.right && card.left < b.right).length, say: up.map((b) => Math.round(b.top) + "-" + Math.round(b.bottom)).join(" ") + ", the card " + Math.round(card.top) + "-" + Math.round(card.bottom) }`);
      check(`rehearsal over ${page}, ${songs} song${songs > 1 ? "s" : ""}: an older message does not lie over the card at ${w} × ${h}`, f.over === 0 && (f.shown === 1 || h < 600 || (w === 420 && page === "Advanced mode")), JSON.stringify(f)); // there its own buttons leave no gap: it waits
      if (w === 420) await shot(`card-rehearsal-message-${songs}-${page === "the first page" ? "simple" : "advanced"}`);
    }
    await metrics(420, 600, 1);
    await ev(`__mock.emit("tray-stop"); return true`);
    check(`rehearsal over ${page}, ${songs} song${songs > 1 ? "s" : ""}: and it is there once the card is gone`, (await gone()) && (await waitFor(`return [...document.querySelectorAll("#flags .flag:not(.leaving), #flags .flag-more")].some((e) => !e.hidden && e.checkVisibility())`, 2000)));
    if (page !== "the first page") await click("#s-simple");
  }

  // --- notices stand above its two buttons, in every size, with few songs and with many ---
  for (const n of [1, 12]) {
    await listening({ songs: SONGS(n), result: { rows: rows([1, n, n]), new: [...Array(n).keys()], part: [] } }, Array(n).fill(1));
    for (const [w, h, scale] of [[420, 600, 1], [336, 480, 1.25], [280, 400, 1.5], [210, 300, 2]]) {
      await metrics(w, h, scale);
      await sleep(250);
      await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); for (const text of ["let go of Shift, Ctrl, Alt and Win, then press the key again", "placeholder: a second notice, about as long as the first"]) __mock.presenterError(text); return true`);
      await sleep(250);
      const t = await ev(`const r = (e) => { const b = e.getBoundingClientRect(); return [Math.round(b.top), Math.round(b.bottom)]; }, at = (id) => { const r = document.getElementById(id).getBoundingClientRect(); return document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2)?.id; };
        return { toasts: [...document.querySelectorAll(".toast")].map(r), foot: r(document.querySelector("#rehearsal .card-buttons")), done: at("rh-done"), second: at("rh-second") }`);
      check(`rehearsal: two notices leave its buttons free at ${w} × ${h} with ${n} song${n > 1 ? "s" : ""}`, t.toasts.length === 2 && t.toasts.every(([top, bottom]) => (top >= 0 || h === 300) && bottom <= t.foot[0]) && t.toasts[1][0] >= 0 && t.done === "rh-done" && t.second === "rh-second", JSON.stringify(t));
      if (w === 420 || w === 210) await shot(`card-rehearsal-notices-${n}-${w}`);
    }
    await metrics(420, 600, 1);
    await sleep(250);
    await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.emit("tray-stop"); return true`);
    await gone();
  }
  await ev(`__mock.presenterError("placeholder: a notice with no card"); return true`);
  await sleep(250);
  check("rehearsal: with the card gone a notice stands at the window's foot again", await ev(`const b = [...document.querySelectorAll(".toast")].at(-1).getBoundingClientRect().bottom; return Math.round(b) === innerHeight - 16`), await ev(`return [...document.querySelectorAll(".toast")].at(-1).getBoundingClientRect().bottom + " of " + innerHeight`));

  // --- a page that was loaded again while voxxa listens ---
  await fresh({ songs: null });
  await ev(`__mock.st.rehearsal = 5; __mock.emit("rehearsal", { n: 5, end: 0, songs: [0, 1], singing: false, silent: true, saved: false }); return true`);
  c = await card();
  check("rehearsal: a page loaded again shows the card, without the titles it does not have", c?.line === "I can't hear any singing. If they're singing, ask your sound person to check the microphones." && !c.songs.length && c.note === NO_SAVE && c.behind && c.focus === "card", JSON.stringify(c));
  await sleep(HOLD);
  await click("#rh-done");
  check("rehearsal: Done asks there too", await says("I know 1 of 2 songs. Sing the other one, or press “Done”."));
  await sleep(HOLD);
  await click("#rh-done");
  const shut = await gone();
  await ev(`__mock.emit("rehearsal", { n: 5, end: 0, songs: [0, 1], singing: false, silent: false, saved: true }); return true`);
  check("rehearsal: closed, no later event of it opens the card again, and one that says it listens ends it once more", shut && (await card()) === null && (await calls("end_rehearsal")) === 2, await tally());

  // --- from Advanced mode; and 12 songs, one with a very long name, in every size ---
  const LONG = "Placeholder Song With a Very Long Name That Goes On and On (Second Part, Arrangement for a Small Choir)";
  await fresh({ songs: SONGS(12).map((s, i) => (i === 10 ? { ...s, title: LONG } : s)), result: { rows: rows([1, 12, 12]), new: [...Array(12).keys()], part: [] } });
  await click("#s-advanced");
  await toCheck("#listen-btn");
  await click("#h-rehearse");
  await up();
  await tell({ saved: false }, Array.from({ length: 12 }, (_, i) => i % 3));
  check("rehearsal: from Advanced mode the same card lies over that page", (await card())?.behind && (await ev(`return document.getElementById("app").checkVisibility()`)));
  // Nothing beside the card or cut, both buttons whole in the window at each end of the list, and the last song clear of them.
  const fits = () => ev(`const card = document.querySelector("#rehearsal .card"), foot = card.querySelector(".card-buttons"), bad = [], seen = (e) => { const r = e.getBoundingClientRect(), hit = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2); return r.top >= 0 && r.bottom <= innerHeight && r.left >= 0 && r.right <= innerWidth && r.height >= 44 && e.contains(hit); };
    if (card.scrollWidth > card.clientWidth) bad.push("wider than the card");
    for (const top of [0, card.scrollHeight]) { card.scrollTop = top; for (const b of foot.children) if (!seen(b)) bad.push(b.textContent + " not in sight at " + top); }
    const last = card.querySelector(".rh-songs li:last-child").getBoundingClientRect(), end = foot.getBoundingClientRect(); if (last.bottom > end.top) bad.push("the last song under the buttons");
    card.scrollTop = 0; const line = document.getElementById("rh-line").getBoundingClientRect(); if (line.top < card.getBoundingClientRect().top || line.bottom > foot.getBoundingClientRect().top + 2) bad.push("the line is not seen whole"); // its last 2 px are empty
    return bad`);
  // The sound: a wave in the light look, the line in the dark one. One of them, never both.
  const sound = () => ev(`const [w, l] = [document.querySelector("#rehearsal canvas.wave-band"), document.querySelector("#rehearsal .s-bar")]; return { wave: !!w?.checkVisibility() && w.toDataURL(), high: w?.clientHeight, line: l.checkVisibility(), hidden: w?.getAttribute("aria-hidden") }`);
  const sing = async (rms) => { for (let i = 0; i < 24; i++) { await ev(`__mock.emit("rehearsal-level", { peak: 0.4, rms: ${rms} }); return true`); await sleep(50); } };
  const slides = async () => { const a = await sound(); await sleep(150); return a.wave !== (await sound()).wave; };
  await tell({}, [0, 2, 1]);
  await sing(0.15);
  const line = await sound();
  check("rehearsal, dark: the line shows the sound, and no wave", line.line && !line.wave, JSON.stringify({ ...line, wave: !!line.wave }));
  await look("day");
  await sing(0.15);
  const band = await sound();
  check("rehearsal, light: the wave shows the sound and moves, and the line is not there", !!band.wave && band.high > 50 && !band.line && band.hidden === "true" && (await slides()), JSON.stringify({ ...band, wave: !!band.wave }));
  await shot("card-rehearsal-wave-day");
  await sing(0.004);
  const rest = await sound();
  check("rehearsal, light: silence lets it lie low and stand", rest.wave !== band.wave && !(await slides()));
  await shot("card-rehearsal-wave-day-silence");
  await sing(0.15);
  await tell({ end: 2 }, [0, 2, 1]);
  await sleep(1200);
  check("rehearsal, light: when it ended the wave rests", !(await slides()));
  await tell({}, [0, 2, 1]);
  await metrics(210, 300, 2);
  await tell({ silent: true }, Array(12).fill(1)); // the longest sentence
  for (const theme of ["day", "dark"]) {
    await look(theme);
    await sleep(200);
    const longest = await fits();
    check(`rehearsal: the longest sentence is seen whole over the buttons at 200 %, ${theme}`, !longest.length, longest.join("; "));
  }
  await tell({ saved: false }, Array.from({ length: 12 }, (_, i) => i % 3));
  for (const theme of ["dark", "day"]) for (const [w, h, scale] of [[420, 600, 1], [210, 300, 2], [280, 400, 1.5], [900, 700, 1]]) {
    await look(theme);
    await metrics(w, h, scale);
    await sleep(200);
    const bad = await fits();
    check(`rehearsal: 12 songs fit at ${w} × ${h}, ${theme}`, !bad.length, bad.join("; "));
    await shot(`card-12-songs-${theme}-${w}`);
    if (h === 300) { await ev(`const c = document.querySelector("#rehearsal .card"); c.scrollTop = c.scrollHeight; return true`); await sleep(100); await shot(`card-12-songs-${theme}-${w}-end`); }
  }
  await look("dark");
  await metrics(420, 600, 1);
  await sleep(HOLD);
  await ev(`document.querySelector("#rehearsal .card").focus(); document.querySelector("#rehearsal .card").scrollTop = 0; return true`);
  for (let i = 0; i < 3; i++) await key("ArrowDown", 40);
  await sleep(400);
  check("rehearsal: the arrow keys scroll it", await ev(`return document.querySelector("#rehearsal .card").scrollTop > 0`));
  await ev(`__mock.emit("tray-stop"); return true`);
  check("rehearsal: closed, Advanced mode is back in reach", (await gone()) && (await ev(`return document.getElementById("app").checkVisibility() && !document.getElementById("app").inert`)));
  await click("#s-simple");
}
