// The main window's one voice (src/simple/logic.js, STATES), on the page: who is in charge, what stands under STOP, the forms for
// an app that only gets key presses, and the search for a slides app that is gone. In a file of its own, so it can run alone.
// Placeholder words only.
import { STATES } from "../../src/simple/logic.js";
const SONGS = [1, 2].map((n) => ({ title: `Placeholder song ${n}`, slides: [1, 2, 3].map((k) => ({ text: `Song ${n} line ${k}` })) }));

export default async function stateRows({ ev, click, waitFor, load, shot, sleep, send, check, calls, checkOpen, metrics }) {
  const says = () => ev(`return [document.getElementById("s-word").textContent, document.getElementById("s-sentence").textContent].join(" / ")`);
  const shows = (text, ms = 4000) => waitFor(`return [document.getElementById("s-word").textContent, document.getElementById("s-sentence").textContent].join(" / ") === ${JSON.stringify(text)}`, ms);
  const app = (kind, name, capabilities = {}) => ({ kind, display_name: name, connected: true, capabilities });
  // A page of its own with songs, this app connected (`form`: the one saved in Settings), and voxxa started on the check page.
  const open = async (presenter, form = null) => {
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); if (${!!form}) localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(JSON.stringify(form))}); return true`);
    await load();
    await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; __mock.st.presenter = ${JSON.stringify(presenter)}; await window.__TAURI__.core.invoke("load_setlist", { setlistJson: ${JSON.stringify(JSON.stringify({ setlist: SONGS }))} });
      document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: __mock.st.songs })); return true`);
  };
  const start = async () => { await click('[data-mode="songs"]'); await checkOpen(); await click("#h-start"); return waitFor(`return document.getElementById("run-stop").checkVisibility() && document.getElementById("run-stop").dataset.face === "stop"`, 4000); };
  const YOU = "You're in charge / Want me back? Get the right slide up, then press “Let voxxa change slides”.";
  const TALK = "No song right now / The big screen stays empty until I hear one of today's songs. That's normal.";
  await metrics(420, 600, 1);

  // What STOP does stands under it, for the eye and for a screen reader, and only while the button is STOP.
  const note = () => ev(`const n = document.getElementById("run-stop-note"), b = document.getElementById("run-stop"), r = (e) => e.getBoundingClientRect();
    return !n ? "none" : [n.checkVisibility() ? n.textContent : "away", b.getAttribute("aria-describedby") || "no description", !n.checkVisibility() || (r(n).top >= r(b).bottom && r(n).bottom <= innerHeight) ? "under it" : "elsewhere",
      getComputedStyle(document.documentElement).getPropertyValue("--group-h") === document.getElementById("run-bottom").offsetHeight + "px" ? "room" : "no room"].join(" | ")`);
  const UNDER = "The slide stays up, and you take over. | run-stop-note | under it | room";
  await open(app("free_show", "FreeShow"));
  check("under STOP: nothing while voxxa is off", !(await ev(`return !!document.getElementById("run-stop-note")?.checkVisibility()`)), await note());
  check("one voice: voxxa runs", await start(), await says());
  check("under STOP: what it does, in the group that stays in sight", (await note()) === UNDER, await note());
  await click("#run-stop");
  await waitFor(`return document.getElementById("run-stop").dataset.face === "start"`, 3000);
  check("under the big button: no word about STOP, and no description of it", (await note()) === "away | no description | under it | room", await note());
  await ev(`__mock.follow(4, 2); return true`);
  await waitFor(`return document.getElementById("run-stop").dataset.face === "stop"`, 3000);
  check("under STOP: back with STOP", (await note()) === UNDER, await note());

  // STOP is not hidden by a line that says voxxa goes on by itself.
  for (const [what, set, line] of [
    ["people talk", `__mock.machine("blank_hold", true)`, TALK],
    ["no sound", `__mock.st.heardVoice = false; __mock.machine("blank_hold", true)`, "No sound yet / That's fine until they sing. If they're singing now, tell your sound person."],
    ["only music", `__mock.goto(1); __mock.st.holdReason = 6; __mock.watchdog(1, 4)`, "Just music / I'm staying on slide 2 of 3. When they sing again, please wait about 10 seconds for me."],
  ]) {
    await ev(`Object.assign(__mock.st, { heardVoice: true, holdReason: 0 }); ${set}; return true`);
    const before = await shows(line) || (await says());
    await click("#run-stop");
    check(`one voice: STOP while ${what}: You're in charge`, before === true && (await shows(YOU)), `${before} -> ${await says()}`);
    await sleep(1200); // the poll that comes after changes nothing
    check(`one voice: and it stays (${what})`, (await says()) === YOU, await says());
    await ev(`__mock.follow(4, 2); return true`);
  }
  await ev(`__mock.machine("blank_hold", true); return true`);
  await ev(`__mock.st.uncertain = true; return true`);
  check("one voice: a place that may be wrong is said while people talk too", await shows("Please take over / This slide may be wrong, so I've stopped. Press “Next” or “Back one” when it needs to change."), await says());
  await shot("please-take-over");

  // An app that only gets key presses: Next and Back one in voxxa's window do nothing there, so no line asks for them.
  await open(app("keystroke", "Keystroke (any app)", { can_blank: false }), { kind: "keystroke", keystroke_profile: "worship_tools_presenter" });
  check("key presses: voxxa runs", await start(), await says());
  check("key presses: a person puts the first song up", await shows("I'm ready / Put the first song up. When they sing it, I'll change the slides."), await says());
  await shot("keys-ready");
  const PEDAL = [
    [`__mock.goto(1); __mock.st.holdReason = 4; __mock.watchdog(1, 2)`, "I can't make out the words / If the slide is wrong, take over with your pedal."],
    [`__mock.st.holdReason = 3; __mock.watchdog(1, 1)`, "I can't hear / The slide stays up. If they're singing, take over with your pedal and tell your sound person."],
    [`__mock.st.holdReason = 5; __mock.watchdog(1, 3)`, "I'm behind / This PC is slow right now. If the slide is wrong, take over with your pedal."],
    [`__mock.presenterError("refused")`, "Please take over / WorshipTools Presenter didn't change the slide. Click the top of its window, then use your pedal."],
    [`__mock.st.holdReason = 0; __mock.watchdog(0, 3); __mock.goto(1); __mock.st.uncertain = true`, "Please take over / This slide may be wrong, so I've stopped. Use your pedal when it needs to change."],
  ];
  for (const [set, line] of PEDAL) {
    await ev(`${set}; return true`);
    check(`key presses: ${line.split(" / ")[0] || "the app's trouble"}: the line names the pedal`, await shows(line), await says());
    check("key presses: nothing on the page asks for Next or Back one", !/(with|[Pp]ress|[Uu]se) “(Next|Back one)”/.test(await ev(`return document.getElementById("simple").innerText`)), await ev(`return document.getElementById("simple").innerText`));
  }
  await shot("keys-uncertain");
  // So the two buttons are off there, and nothing else is: the pedal's keys come through the backend, and STOP and the big button work.
  const buttons = () => ev(`return ["run-back", "run-next-btn", "run-stop"].map((id) => { const b = document.getElementById(id); return b.disabled + " " + getComputedStyle(b).opacity; }).join(", ")`);
  const GREY = "true 0.4, true 0.4, false 1", LIT = "false 1, false 1, false 1", FOCUS = "Click your slides app first. I can only change its slides while its window is in front.";
  await ev(`__mock.st.uncertain = false; __mock.goto(1); return true`);
  await shows("I'm changing slides / Placeholder song 1, slide 2 of 3");
  check("key presses: “Next” and “Back one” are off and grey, STOP is not", (await buttons()) === GREY, await buttons());
  check("key presses: and the line over them says what to use", await ev(`const n = document.getElementById("run-keys-note"); return n.checkVisibility() && n.textContent.startsWith("“Next” here doesn't work with WorshipTools Presenter. Use your pedal.")`));
  const sent = await calls("step_manual");
  await ev(`const b = document.getElementById("run-next-btn"); b.click(); __mock.goto(2); __mock.hold(7); return true`);
  check("key presses: the pedal works as before: the card follows its press, and the window sent nothing", (await waitFor(`return /^NOW · .*slide 3 of 3/.test(document.getElementById("run-now-pos").textContent) && /^Last change: you pressed “Next”/.test(document.getElementById("run-reason").textContent)`, 3000)) && (await calls("step_manual")) === sent, await ev(`return document.getElementById("run-now-pos").textContent + " | " + document.getElementById("run-reason").textContent`));
  await ev(`__mock.presenterError(${JSON.stringify(FOCUS)}); return true`);
  check("key presses: a pedal press while voxxa's window is in front is told what to click", await waitFor(`return [...document.querySelectorAll(".toast")].some((t) => t.textContent === ${JSON.stringify(FOCUS)})`, 2000));
  check("key presses: and the light, which stays, says the same: the pedal does nothing before that click", await shows("Please take over / WorshipTools Presenter didn't change the slide. Click the top of its window, then use your pedal."), await says());
  await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.goto(1); return true`);
  await click("#run-stop");
  check("key presses: STOP works, and the big button is on", (await waitFor(`return document.getElementById("run-stop").dataset.face === "start"`, 3000)) && (await calls("follow")) > 0 && (await buttons()) === GREY, await buttons());
  await open(app("free_show", "FreeShow"));
  await ev(`__mock.st.running = true; __mock.goto(1); return true`);
  await shows("I'm changing slides / Placeholder song 1, slide 2 of 3");
  check("an app that I can talk to: both buttons are on", (await buttons()) === LIT, await buttons());

  // Every state of the table has a big word: what brings each up, then what the window says. A new state without its line here fails.
  const trace = (n) => `for (const _ of [1, 2]) __mock.emit("trace", { kind: "follow", t: Date.now(), why: 1, certainty: ${n} })`, FREE = JSON.stringify(app("free_show", "FreeShow"));
  const BRINGS = {
    "off": [`__mock.st.running = false`, "I'm off / You're in charge of the slides."],
    "mic-gone": [`__mock.micLost()`, "I've stopped / I lost the sound"],
    "getting": [`__mock.st.running = false; __mock.st.gettingReady = 1200`, "One moment / I'm getting ready."],
    "app-gone": [`__mock.st.presenter.connected = false`, "No slides app / I can't reach FreeShow"],
    "off-nosongs": [`__mock.st.running = false; __mock.st.songs = null`, "I'm off / I don't have today's songs yet."],
    "x-nofile": [`__mock.st.running = false; __mock.models[0].loaded = false`, "I'm off / I need one file first."],
    "you": [`__mock.follow(3)`, "You're in charge / Want me back?"],
    "app-ask": [`__mock.presenterError("FreeShow shows a different slide.")`, "I'm waiting / FreeShow shows a different slide."],
    "app-no": [`__mock.presenterError("refused")`, "Please take over / FreeShow didn't change the slide."],
    "hold": [`__mock.st.holdReason = 4; __mock.watchdog(1, 2)`, "I can't make out the words / "],
    "unsure": [trace(1), "Please take over / This slide may be wrong"],
    "lost": [trace(0), "Please take over / I've lost my place"],
    "music": [`__mock.st.holdReason = 6; __mock.watchdog(1, 4)`, "Just music / I'm staying on slide 2 of 3."],
    "wait-nosound": [`__mock.st.heardVoice = false`, "No sound yet / That's fine until they sing."],
    "x-noclear": [`__mock.st.presenter.capabilities = { can_blank: false }; __mock.machine("blank_hold", true)`, "No song right now / I can't empty the screen in FreeShow"],
    "x-empty": [`__mock.machine("singing", true)`, "I'm waiting / The big screen is empty."],
    "talk": [`__mock.machine("blank_hold", true)`, "No song right now / The big screen stays empty"],
    "got-it": [`__mock.hold(7, 2)`, "I'm changing slides / Got it."],
    "wait": [`__mock.machine("listening", false)`, "I'm ready / When they sing"],
    "card-gone": [`__mock.st.cardFailed = true`, "I'm changing slides / My graphics card stopped, so I'm going on without it. Slides may change later as a result."],
    "work-new": [`Object.assign(__mock.st.health.result, { new: [0] }); document.getElementById("run-check").click(); await new Promise((r) => setTimeout(r, 600)); document.getElementById("h-close").click()`, "I'm changing slides / I don't know this song well yet"],
    "work": ["", "I'm changing slides / Placeholder song 1, slide 2 of 3"],
  };
  check("big word: every state of the table is brought up here", Object.keys(BRINGS).sort().join() === [...new Set(STATES.map(([id]) => id))].sort().join(), STATES.map(([id]) => id).join());
  for (const [id, [set, line]] of Object.entries(BRINGS)) {
    await open(app("free_show", "FreeShow"));
    await ev(`__mock.st.presenter = ${FREE}; Object.assign(__mock.st, { running: true, following: 0 }); __mock.goto(1); return true`);
    await shows("I'm changing slides / Placeholder song 1, slide 2 of 3");
    await ev(`${set}; return true`);
    const there = await waitFor(`return [document.getElementById("s-word").textContent, document.getElementById("s-sentence").textContent].join(" / ").startsWith(${JSON.stringify(line)})`, 4000);
    check(`big word: ${id}`, there && (await ev(`const w = document.getElementById("s-word"); return w.checkVisibility() && w.textContent.trim().length > 3 && w.getBoundingClientRect().height > 0`)), await says());
  }

  // The last check says which songs voxxa does not know well yet, and the window says it while one of them is sung: by its title, since a
  // start with FreeShow loads the songs again. Each way to ask for a check counts, the two that open no page too.
  const NEW = "I'm changing slides / I don't know this song well yet, so keep an eye on the screen.", SUNG = (n) => `I'm changing slides / Placeholder song ${n}, slide 1 of 3`;
  const fresh = (...places) => ev(`Object.assign(__mock.st.health.result, ${JSON.stringify({ new: places })}); __mock.st.health.result.rows[3] = ${JSON.stringify(places.length ? [1, places.length, 2] : [0, 1, 0])}; return true`);
  const sing = async (place, line) => { await ev(`__mock.goto(${3 * place}); return true`); return shows(line); };
  const songsNow = (list) => ev(`__mock.st.songs = ${JSON.stringify(list)}; __mock.emit("set-refreshed", ${JSON.stringify(list)}); return true`);
  const LATER = [3, 4].map((n) => ({ ...SONGS[0], title: `Placeholder song ${n}` }));
  await open(app("free_show", "FreeShow"));
  await fresh(1);
  await start();
  check("a song I don't know well: another song says its title", await sing(0, SUNG(1)), await says());
  check("a song I don't know well: the light says it, green", (await sing(1, NEW)) && (await ev(`return document.getElementById("s-light").classList.contains("green")`)), await says());
  await shot("work-new");
  await songsNow([...SONGS].reverse());
  check("a song I don't know well: and still when the songs were loaded again, by its title", (await sing(1, SUNG(1))) && (await sing(0, NEW)), await says());
  await click("#run-stop");
  await shows(YOU);
  await songsNow(LATER);
  await fresh(0);
  await sleep(1100); // a press just after the flip was meant for STOP
  await click("#run-stop");
  check("a song I don't know well: other songs while a person was in charge: the big button's check, which opens no page, says which", (await waitFor(`return document.getElementById("run-stop").dataset.face === "stop"`, 4000)) && !(await ev(`return !!document.getElementById("health")?.checkVisibility()`)) && (await sing(1, SUNG(4))) && (await sing(0, NEW)), await says());
  await click("#run-stop");
  await shows(YOU);
  await fresh(1);
  const deck = (ticket) => ev(`__mock.emit("gate-check", { ticket: ${ticket} }); return true`), toldDeck = (ticket) => waitFor(`return (__mock.st.emitted || []).some((e) => JSON.stringify(e).includes('"ticket":${ticket}'))`, 4000);
  await deck(320);
  const told320 = await toldDeck(320);
  await ev(`__mock.follow(4, 2); return true`);
  check("a song I don't know well: a Stream Deck's check says it too", told320 && (await sing(0, SUNG(3))) && (await sing(1, NEW)), `${told320} ${await says()}`);
  // Two checks at once, the first one slow and about songs that are gone: its answer comes last and says nothing any more.
  await click("#run-stop");
  await shows(YOU);
  await ev(`__mock.st.health.delay = 1500; return true`);
  await deck(321);
  await sleep(300);
  await songsNow(SONGS);
  await ev(`__mock.st.health.delay = 50; return true`);
  await deck(322);
  const told321 = await toldDeck(321);
  await ev(`__mock.follow(4, 2); return true`);
  check("a song I don't know well: an older check that answers last changes nothing", told321 && (await sing(0, SUNG(1))) && (await sing(1, NEW)), `${told321} ${await says()}`);
  await fresh();

  // The slides app's own words are for Advanced mode and the log: elsewhere the state says it, and a notice neither repeats nor replaces that.
  const RAW = "network error: placeholder (http://127.0.0.1:5505/) 401", NO = "FreeShow didn't change the slide. If it's open, use “Next” or “Back one”.", LOST = "I lost the sound. Check the microphone's cable.";
  const notices = () => ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ")`);
  const raw = () => ev(`return /401|network error|Audio capture/.test(document.body.innerText)`);
  const card = () => ev(`const n = document.getElementById("run-refused"); return n.checkVisibility() ? n.textContent : ""`);
  const cardSays = (text) => waitFor(`const n = document.getElementById("run-refused"); return n.checkVisibility() && n.textContent === ${JSON.stringify(text)}`, 2000);
  const at = async (set = "") => {
    await open(app("free_show", "FreeShow"));
    await ev(`Object.assign(__mock.st, { running: true, following: 0 }); __mock.goto(1); return true`);
    await shows("I'm changing slides / Placeholder song 1, slide 2 of 3");
    if (set) await ev(`${set}; return true`);
  };
  await at(`__mock.presenterError(${JSON.stringify(RAW)})`);
  check("no raw text: a slide that the app refused: the state says it alone", (await shows(`Please take over / ${NO}`)) && (await notices()) === "" && (await card()) === "" && !(await raw()), `${await says()} | ${await notices()} | ${await card()}`);
  await at(`__mock.st.stepError = ${JSON.stringify(RAW)}`);
  await click("#run-next-btn");
  check("no raw text: a refused “Next”: the state says it", (await shows(`Please take over / ${NO}`)) && (await notices()) === "" && (await card()) === "" && !(await raw()), `${await says()} | ${await notices()} | ${await card()}`);
  // While a person is in charge the state goes on saying that, so the card says it, in the state's own words.
  const press = (key) => ev(`document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "${key}", bubbles: true })); return true`);
  for (const [what, go] of [["“Next”", () => click("#run-next-btn")], ["the arrow key", () => press("ArrowRight")], ["the pedal", () => ev(`__mock.presenterError(${JSON.stringify(RAW)}); return true`)]]) {
    await at(`__mock.follow(3); __mock.st.stepError = ${JSON.stringify(RAW)}`);
    await shows(YOU);
    await go();
    check(`no raw text: a person in charge, ${what} refused: the card says it`, (await cardSays(NO)) && (await says()) === YOU && (await notices()) === "" && !(await raw()), `${await says()} | ${await notices()} | ${await card()}`);
  }
  await shot("refused-in-charge");
  check("no raw text: and the card's line goes again", await waitFor(`return !document.getElementById("run-refused").checkVisibility()`, 8000));
  // A refusal belongs to its moment: when voxxa follows again it is not news.
  const ON = "I'm changing slides / Placeholder song 1, slide 2 of 3", REFUSED = `__mock.presenterError(${JSON.stringify(RAW)})`;
  for (const [what, first, then] of [["the pedal, while a person was in charge", "__mock.follow(3)", REFUSED], ["voxxa's own slide, before STOP", REFUSED, "__mock.follow(3)"]]) {
    await at(first);
    await sleep(300);
    await ev(`${then}; return true`);
    const charge = await shows(YOU);
    await ev(`__mock.follow(4, 2); return true`);
    await sleep(1200); // the poll that sees it
    check(`an old refusal does not come back with “Let voxxa change slides” (${what})`, charge && (await says()) === ON, await says());
  }
  // While voxxa is off the light says that, and there is no card: a refused key has a notice, in our words. The pedal does nothing then (hotkeys.rs).
  const SHUT = "FreeShow didn't change the slide. Is it open?", told = (text) => waitFor(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ") === ${JSON.stringify(text)}`, 2000);
  for (const [what, set, word] of [["off", "__mock.st.running = false", "I'm off"], ["off, no songs", "__mock.st.running = false; __mock.st.songs = null", "I'm off"], ["the sound is gone", "__mock.micLost()", "I've stopped"]]) {
    await at(`${set}; __mock.st.stepError = ${JSON.stringify(RAW)}`);
    await waitFor(`return document.getElementById("s-word").textContent === ${JSON.stringify(word)}`, 4000);
    const before = await says();
    await press("ArrowRight");
    check(`no raw text: ${what}, the arrow key refused: a notice says it`, (await told(SHUT)) && before.startsWith(word) && (await says()) === before && !(await raw()), `${await says()} | ${await notices()}`);
  }
  await at(`__mock.st.running = false; __mock.st.stepError = "Bring WorshipTools Presenter to the front."`);
  await waitFor(`return document.getElementById("s-word").textContent === "I'm off"`, 4000);
  await press("ArrowLeft");
  check("off: what the app asks for is the notice, word for word", await told("Bring WorshipTools Presenter to the front."), await notices());
  await at(`__mock.presenterError("FreeShow shows a different slide.")`);
  check("no raw text: the app's question is said once, by the state", (await shows("I'm waiting / FreeShow shows a different slide.")) && (await notices()) === "", await notices());
  // What voxxa says about a key stands nowhere else, so it has its notice. The slides app was not asked: the light says nothing of it.
  for (const key of ["a hotkey is used by another program: use the buttons", "let go of Shift, Ctrl, Alt and Win, then press the key again"]) {
    await at(`__mock.presenterError(${JSON.stringify(key)})`);
    const notice = await notices();
    await sleep(1200); // the poll that comes after changes nothing
    check(`"${key.slice(0, 17)}…": a notice, and the light keeps its state`, notice === key && (await says()) === ON, `${notice} | ${await says()}`);
  }
  // The next song, in an app where a person opens it: the ask, until voxxa's next move lands. In Manual voxxa does not go on by itself, so the card leaves that out.
  const OPEN = "In ProPresenter 7.9+, open “Placeholder song 2” and click its first slide.", GO_ON = " Then I'll go on.";
  await at(`__mock.presenterError(${JSON.stringify(OPEN + GO_ON)})`);
  check("the next song in ProPresenter: the state asks for it", (await shows(`I'm waiting / ${OPEN}${GO_ON}`)) && (await notices()) === "" && (await ev(`return document.getElementById("s-light").classList.contains("amber")`)) && (await ev(`return document.getElementById("run-stop").dataset.face`)) === "stop", `${await says()} | ${await notices()}`);
  await ev(`__mock.goto(4); return true`);
  check("the next song in ProPresenter: voxxa's next move ends the ask", await shows("I'm changing slides / Placeholder song 2, slide 2 of 3"), await says());
  await at(`__mock.follow(3); __mock.st.stepError = ${JSON.stringify(OPEN + GO_ON)}`);
  await shows(YOU);
  await click("#run-next-btn");
  check("the next song in ProPresenter, a person in charge: the card asks for it, and does not say that voxxa goes on", (await cardSays(OPEN)) && (await says()) === YOU, `${await says()} | ${await card()}`);
  await at(`__mock.st.running = false; __mock.st.stepError = ${JSON.stringify(OPEN + GO_ON)}`);
  await waitFor(`return document.getElementById("s-word").textContent === "I'm off"`, 4000);
  await press("ArrowRight");
  check("the next song in ProPresenter, voxxa off: the notice asks for it, and does not say that voxxa goes on", await told(OPEN), await notices());
  // The person did what it asks and let voxxa back: the ask is over before voxxa moves a slide. The button is STOP again by then, so doing it a second time would stop voxxa.
  for (const [name, ask] of [["FreeShow", "In FreeShow, open “Placeholder song 2”. Then press “Let voxxa change slides”."], ["ProPresenter", OPEN + GO_ON]]) {
    await at(`__mock.presenterError(${JSON.stringify(ask)})`);
    const asked = await shows(`I'm waiting / ${ask}`);
    await ev(`__mock.follow(3); return true`);
    const theirs = await shows(YOU);
    await sleep(1100); // a press just after the flip was meant for STOP
    await click("#run-stop");
    check(`the next song in ${name}: the ask is gone once the person lets voxxa back`, asked && theirs && (await shows(ON)) && (await ev(`return document.getElementById("run-stop").dataset.face`)) === "stop", `${asked}, ${theirs}, ${await says()}`);
  }
  await at("__mock.micLost()");
  check("no raw text: the sound is gone: the state says it alone", (await waitFor(`return document.getElementById("s-word").textContent === "I've stopped"`, 4000)) && (await notices()) === "" && !(await raw()), `${await says()} | ${await notices()}`);
  // Over the check page nothing says the state, so the lost sound has its notice there; the app's own words have none.
  await at();
  await click("#run-check");
  await checkOpen();
  await ev(`__mock.presenterError(${JSON.stringify(RAW)}); return true`);
  const quiet = await notices();
  await ev(`__mock.micLost(); return true`);
  check("no raw text on the check page, and the lost sound is said there", quiet === "" && !(await raw()) && (await waitFor(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ") === ${JSON.stringify(LOST)}`, 2000)), `${quiet} | ${await notices()}`);
  await at();
  await click("#s-advanced");
  await ev(`__mock.presenterError(${JSON.stringify(RAW)}); return true`);
  const theirs = await notices();
  await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.micLost(); return true`);
  check("Advanced mode: the app's own words, and the lost sound in ours", theirs === RAW && (await waitFor(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ") === ${JSON.stringify(LOST)}`, 2000)), `${theirs} | ${await notices()}`);
  // A refused Blank changed no slide, so the light stays as it is and a notice says it. The key works in Simple mode too.
  const FULL = "FreeShow didn't empty the screen. Is it open?";
  for (const key of ["b", "."]) {
    await at(`__mock.st.blankError = ${JSON.stringify(RAW)}`);
    await press(key);
    check(`no raw text: a refused Blank (the key "${key}"): a notice says it`, (await told(FULL)) && (await says()) === ON && !(await raw()), `${await says()} | ${await notices()}`);
  }
  await at(`__mock.st.blankError = "unsupported: blank"; __mock.st.presenter = ${JSON.stringify(app("keystroke", "Keystroke (any app)", { can_blank: false }))}`);
  await waitFor(`return document.getElementById("run-next-btn").disabled`, 3000);
  await press("b");
  check("a Blank that the app has no key for: the notice says that, and does not ask whether it is open", await told("I can't empty the screen in your slides app, so the last slide stays up."), await notices());
  await at(`__mock.st.blankError = ${JSON.stringify(RAW)}`);
  await click("#s-advanced");
  await press("b");
  check("Advanced mode: a refused Blank with the app's own words", await told(`Blank failed: ${RAW}`), await notices());
  // With the check over Advanced mode no light says a refused slide, not when the page closes either: a notice, in our words.
  for (const [what, refuse] of [["the pedal", REFUSED], ["the arrow key", ""]]) {
    await at(`__mock.st.stepError = ${JSON.stringify(RAW)}`);
    await click("#s-advanced");
    await ev(`document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
    await checkOpen();
    if (refuse) await ev(`${refuse}; return true`); else await press("ArrowRight");
    check(`the check over Advanced mode, ${what} refused: a notice says it`, (await told(SHUT)) && !(await raw()), await notices());
    await click("#h-close");
    check(`the check over Advanced mode, ${what}: and it is still there when the page closes`, (await ev(`return document.getElementById("app").checkVisibility() && !document.getElementById("health").checkVisibility()`)) && (await notices()) === SHUT, await notices());
  }
  // The set-up guide covers all of that, so the lost sound has its notice there too. Only its 20-second test has a sentence of its own.
  await at();
  await click("#s-advanced");
  await click("#s-guide");
  await ev(`__mock.presenterError(${JSON.stringify(RAW)}); return true`);
  check("the set-up guide: a refused slide is said there, without raw text", (await told(SHUT)) && !(await raw()), await notices());
  await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.micLost(); return true`);
  check("the set-up guide: the lost sound is said there", await told(LOST), await notices());
  await at(`localStorage.setItem("voxxa.audioDevice", '"Desk USB input"')`);
  await click("#s-advanced");
  await click("#s-guide");
  for (const n of [2, 3, 4]) { await click("#fr-next"); await waitFor(`return document.getElementById("fr-step").textContent.startsWith("Step ${n} ")`, 3000); }
  await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000);
  await ev(`[...document.querySelectorAll("#fr-extra button")].find((b) => /20-second/.test(b.textContent)).click(); return true`);
  await waitFor(`return /^Listening/.test(document.getElementById("fr-msg").textContent)`, 3000);
  await ev(`__mock.presenterError(${JSON.stringify(RAW)}); __mock.micLost(); return true`);
  check("the guide's test says the lost sound itself: no notice", (await waitFor(`return document.getElementById("fr-msg").textContent === "I lost the microphone. Check the cable, then press “Try again”."`, 4000)) && (await notices()) === "" && !(await raw()), `${await ev(`return document.getElementById("fr-msg").textContent`)} | ${await notices()}`);

  // The Now/Next card never names a slide that the light says is not up: on an empty screen, and after a change that the app refused.
  const cardShows = (text) => waitFor(`return ["run-now", "run-next"].map((id) => { const n = document.getElementById(id); return n.checkVisibility() ? [...n.children].map((c) => c.textContent).filter(Boolean).join(" / ") : "away"; }).join(" | ") === ${JSON.stringify(text)}`, 3000);
  const cardText = () => ev(`return document.getElementById("run-card").innerText.replace(/\\s+/g, " ")`);
  const UP = "NOW · slide 2 of 3 / Song 1 line 2 | NEXT · maybe / Song 1 line 3", EMPTY = "NOW · the screen is empty | NEXT · maybe / Song 1 line 3";
  await at();
  check("the card: the slide that is up", await cardShows(UP), await cardText());
  for (const [what, set, line] of [["between two verses", `__mock.machine("singing", true)`, "I'm waiting / The big screen is empty. The words come back when they sing."], ["people talk", `__mock.machine("blank_hold", true)`, TALK]]) {
    await ev(`${set}; return true`);
    check(`the card: an empty screen (${what}) is not a slide`, (await shows(line)) && (await cardShows(EMPTY)), `${await says()} | ${await cardText()}`);
  }
  // Held, voxxa sends no Blank of its own, but goes on counting: the slide that was up is up still.
  for (const [what, set, word] of [["STOP", "__mock.st.following = 2", "You're in charge"], ["a short hold", "__mock.st.following = 1; __mock.st.holdReason = 5", "I'm behind"], ["an unsure place", "__mock.st.uncertain = true", "Please take over"]]) {
    await at(set);
    await waitFor(`return document.getElementById("s-word").textContent === ${JSON.stringify(word)}`, 4000);
    await ev(`__mock.machine("blank_hold", true); return true`);
    await sleep(1300); // the poll
    check(`the card: ${what}: people talk, and the card does not say the screen is empty`, (await says()).startsWith(word) && /^NOW · slide 2 of 3 Song 1 line 2/.test(await cardText()), `${await says()} | ${await cardText()}`);
  }
  await at(`__mock.machine("blank_hold", true)`);
  await ev(`__mock.st.presenter.capabilities = { can_blank: false }; return true`);
  check("the card: an app that I can't empty: the last slide is still up", (await waitFor(`return document.getElementById("s-sentence").textContent.startsWith("I can't empty the screen in FreeShow")`, 4000)) && (await cardShows(UP)), `${await says()} | ${await cardText()}`);
  // Before the first song a person may have put a slide up, and no app tells: the card speaks of what I heard, not of the screen.
  await at(`__mock.st.current = null`);
  check("the card: no song yet", await cardShows("NOW · I haven't heard a song yet | away"), await cardText());
  await at(`__mock.st.current = 2; __mock.st.sent = 1; ${REFUSED}`);
  check("the card: a slide that the app refused is not the one that is up", (await shows(`Please take over / ${NO}`)) && (await cardShows("away | away")), `${await says()} | ${await cardText()}`);
  await shot("refused-card");
  // With nothing to say the card is away, not an empty box; and a change that the app refused is not "Last change".
  const drawn = () => ev(`return ["run-card", "run-reason"].map((id) => document.getElementById(id).checkVisibility()).join()`);
  await at(`__mock.goto(1)`);
  check("the card and the last change: there while voxxa changes slides", (await waitFor(`return document.getElementById("run-reason").checkVisibility()`, 3000)) && (await drawn()) === "true,true", await drawn());
  await ev(`${REFUSED}; return true`);
  check("the card and the last change: away after a change that the app refused", (await shows(`Please take over / ${NO}`)) && (await drawn()) === "false,false", await drawn());
  await ev(`__mock.st.sent = null; __mock.goto(2); return true`);
  check("the card: back with the next slide that went out", await cardShows("NOW · slide 3 of 3 / Song 1 line 3 | NEXT · End of song"), await cardText());
  // A slide that is switched off in FreeShow keeps its number and is never the next one.
  await at(`__mock.st.songs[0].slides[1].kind = "off"; __mock.goto(0)`);
  check("the card: the next slide is the next one that is on", await cardShows("NOW · slide 1 of 3 / Song 1 line 1 | NEXT · maybe / Song 1 line 3"), await cardText());
  // "likely" is the follower's word for the slide it expects, whatever voxxa knows of the song; without it the next slide that is on is a maybe.
  const expects = (next) => ev(`__mock.emit("trace", { kind: "follow", t: Date.now(), why: 1, certainty: 2, next: ${next} }); return true`);
  await expects(2);
  check("the card: the slide that is expected is a likely one, past the one that is off", await cardShows("NOW · slide 1 of 3 / Song 1 line 1 | NEXT · slide 3 of 3 · likely / Song 1 line 3"), await cardText());
  await expects(null);
  check("the card: with none expected the same slide is a maybe", await cardShows("NOW · slide 1 of 3 / Song 1 line 1 | NEXT · maybe / Song 1 line 3"), await cardText());
  await ev(`__mock.st.songs[0].slides[2].kind = "off"; return true`);
  check("the card: with only slides behind it that are off the song is at its end", await cardShows("NOW · slide 1 of 3 / Song 1 line 1 | NEXT · End of song"), await cardText());
  await ev(`__mock.st.songs[0].slides.forEach((slide) => delete slide.kind); return true`);

  // A sentence that names buttons can be followed at every size: each name stands on the page as text, one page after the other. An icon
  // with the name for a screen reader only is not enough (Windows 125 % = 336 px, 200 % = 210 px).
  const NOFILE = `__mock.st.running = false; for (const m of __mock.models) m.loaded = m.downloaded = false`;
  const follow = async (sentence) => {
    const names = [...(await ev(`return document.querySelector(${JSON.stringify(sentence)}).textContent`)).matchAll(/“([^”]+)”/g)].map((m) => m[1]);
    for (const name of names) if (!(await ev(`const b = [...document.querySelectorAll("button")].find((e) => e.checkVisibility() && e.innerText.replace(/\\s+/g, " ").trim() === ${JSON.stringify(name)});
      if (!b) return false; b.scrollIntoView({ block: "center" }); const r = b.getBoundingClientRect(), label = document.createRange(); label.selectNodeContents(b); const l = label.getBoundingClientRect(); b.click(); return r.left >= 0 && r.right <= innerWidth && l.left >= r.left && l.right <= r.right`))) return `“${name}” is not to be read`;
    return names.length > 1 ? "ok" : `names only ${names.join()}`;
  };
  for (const [w, h, scale] of [[210, 300, 2], [320, 480, 1.25], [336, 480, 1.25], [390, 500, 1], [400, 500, 1], [420, 600, 1]]) {
    await metrics(w, h, scale);
    await at(NOFILE);
    await waitFor(`return document.getElementById("s-sentence").textContent.startsWith("I need one file first.")`, 4000);
    check(`${w} px: the header is one row and nothing goes sideways`, await ev(`const p = document.getElementById("simple"), h = document.querySelector(".s-head").getBoundingClientRect(); return h.height <= 56 && p.scrollWidth <= p.clientWidth && document.getElementById("s-advanced").getBoundingClientRect().right <= h.right`), await ev(`const p = document.getElementById("simple"); return [document.querySelector(".s-head").getBoundingClientRect().height, p.scrollWidth, p.clientWidth, document.getElementById("s-advanced").getBoundingClientRect().right, document.querySelector(".s-head").getBoundingClientRect().right].join()`));
    if (w === 210) await shot("header-210");
    if (w === 336) await shot("header-336");
    const light = await follow("#s-sentence");
    check(`${w} px: the light's sentence without the file: every button it names can be read`, light === "ok", light);
    await at("__mock.st.running = false; __mock.st.health.result.ears = false");
    await waitFor(`return document.getElementById("s-word").textContent === "I'm off"`, 4000);
    await click('[data-mode="songs"]');
    await waitFor(`return [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("I need one file first."))`, 4000);
    await ev(`[...document.querySelectorAll("#h-rows .h-text")].find((e) => e.textContent.startsWith("I need one file first.")).id = "ears"; return true`);
    const ears = await follow("#ears");
    check(`${w} px: the check's sentence without the file: every button it names can be read`, ears === "ok", ears);
  }
  await metrics(420, 600, 1);

  // The check: what stands over its button, and its top line while voxxa runs.
  const checked = () => waitFor(`return document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000);
  const rows = async (songs, sound = 0, hidden = null) => { await ev(`Object.assign(__mock.st.health.result, { rows: [[${sound}, 0, 0], [0, 0, 0], [${songs}, 3, 0], [0, 3, 0], [5, 0, 0], [0, 1, 0]]${hidden ? `, hidden: ${JSON.stringify(hidden)}` : ""} }); return true`); if (await ev(`return document.getElementById("health")?.checkVisibility()`)) { await click("#h-again"); await checked(); } };
  const over = () => ev(`return [document.getElementById("h-start").disabled ? "off" : "on", document.getElementById("h-why").checkVisibility() ? "says when to press it" : "says nothing"].join(", ")`);
  const topLine = () => ev(`return document.getElementById("h-top-line").textContent`);
  await open(app("free_show", "FreeShow"));
  await rows(0);
  await ev(`__mock.st.health.delay = 700; return true`);
  await click('[data-mode="songs"]');
  await waitFor(`return document.getElementById("health").checkVisibility()`, 2000);
  const early = await over();
  await checked();
  check("the check's button: no word about when to press it while it is off", early === "off, says nothing" && (await over()) === "on, says when to press it", `${early} | ${await over()}`);
  await ev(`__mock.st.health.delay = 50; return true`);
  await rows(7);
  check("the check's button: a red line that keeps it off takes the word away", (await over()) === "off, says nothing" && (await topLine()) === "Not ready yet. Fix the first line, then press “Check again”.", `${await over()} | ${await topLine()}`);
  await rows(0, 3);
  check("the check's button: a red line that does not keep it off leaves it", (await over()) === "on, says when to press it", await over());
  // For the tech lead: the one line that can be yellow and opens by itself then.
  await rows(0, 0, [["remote_session", 0, 0], ["pending_reboot", 1, 1], ["vram_mib", 0, null]]);
  await ev(`__mock.hold(3); return true`);
  check("a waiting restart is said in a sentence, in the open", await waitFor(`return document.getElementById("h-tech").open && [...document.querySelectorAll("#h-hidden li")].map((e) => e.innerText.replace(/\\s+/g, " ").trim()).join(" | ") === "Remote session 0 | Pending reboot Windows wants to restart. Do it after the service, not before. | VRAM MiB not measured"`, 2000), await ev(`return document.getElementById("h-hidden").innerText`));
  await rows(0, 0, []);
  await click("#h-close");
  // Opened from the Run card.
  await ev(`Object.assign(__mock.st, { running: true, following: 0 }); __mock.goto(1); return true`);
  await shows("I'm changing slides / Placeholder song 1, slide 2 of 3");
  const STILL = "I'm still changing slides. When you can, fix the first line.";
  await rows(7);
  await click("#run-check");
  await checked();
  check("a red line while voxxa changes slides: says that it goes on", (await topLine()) === STILL, await topLine());
  await rows(0, 3);
  check("a red line that says I can't change slides: nothing over it says the opposite", (await topLine()) === "Not ready yet. Fix the first line, then press “Check again”.", await topLine());
  await rows(7);
  await ev(`__mock.follow(3); return true`);
  check("a red line once a person is in charge: the check does not say that voxxa goes on", await waitFor(`return document.getElementById("h-top-line").textContent === "Not ready yet. Fix the first line, then press “Check again”."`, 3000), await topLine());
  await click("#h-close");
  // No file to listen with: the way there from each page the check can stand on.
  const need = () => ev(`return [...document.querySelectorAll("#h-rows > li")].find((e) => e.querySelector(".h-name").textContent === "Understanding")?.querySelector(".h-text").textContent`);
  await open(app("free_show", "FreeShow"));
  await ev(`__mock.st.health.result.ears = false; document.dispatchEvent(new CustomEvent("voxxa-set-refreshed", { detail: __mock.st.songs })); return true`); // the songs on Advanced's page too
  await click("#s-advanced");
  await click("#listen-btn");
  await checkOpen();
  check("no file, over Advanced mode: names only buttons that are there", (await need()) === "I need one file first. Press “Not now”, then “Set-up”, and do step 3.", await need());
  await click("#h-close");
  await click("#s-guide");
  for (const n of [2, 3, 4]) { await waitFor(`return !document.getElementById("fr-next").disabled || !!document.getElementById("fr-device")`, 3000); await ev(`const l = document.getElementById("fr-device"); if (l) { l.selectedIndex = 1; l.dispatchEvent(new Event("change")); } return true`); await click("#fr-next"); await waitFor(`return document.getElementById("fr-step").textContent === "Step ${n} of 4"`, 3000); }
  await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000);
  await ev(`[...document.querySelectorAll("#fr-extra button")].find((b) => /20-second/.test(b.textContent)).click(); return true`);
  await checkOpen();
  check("no file, over the guide: its own step 3", (await need()) === "I need one file first. Press “Back to step 3”. Back to step 3", await need());
  await click("#to-step-3");
  check("no file, over the guide: the button goes there", await waitFor(`return !document.getElementById("health").checkVisibility() && document.getElementById("fr-step").textContent === "Step 3 of 4"`, 3000));
  await click("#fr-skip");

  // The search for the saved app: every 10 seconds, which are half a second on this page.
  const { result: { identifier } } = await send("Page.addScriptToEvaluateOnNewDocument", { source: `{ const real = window.setInterval; window.__tens = 0; window.setInterval = (f, ms, ...rest) => real(f, ms === 10000 ? (window.__tens += 1, 500) : ms, ...rest); }` });
  const GONE = "No slides app / I can't reach FreeShow, so I can't change slides. Is it open?", OFF = "I'm off / You're in charge of the slides. To turn me on, open “Songs”.";
  const NOT_THERE = `__mock.st.connectError = "refused"; __mock.st.presenter = ${JSON.stringify(app("keystroke", "Keystroke (any app)"))}`;
  const tries = () => calls("connect_presenter");
  const goesOn = async () => { const n = await tries(); return waitFor(`return __mock.calls.filter((c) => c.cmd === "connect_presenter").length > ${n}`, 3000); };
  const answered = () => waitFor(`return document.getElementById("health").checkVisibility() && document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 6000);
  const rests = async () => { await sleep(300); const n = await tries(); await sleep(1700); return (await tries()) === n; }; // three turns go by
  await open(app("free_show", "FreeShow"), { kind: "free_show", host: "127.0.0.1", port: 5505 });
  check("the search: with the app connected nothing is tried", (await shows(OFF)) && (await rests()), await says());
  await ev(`${NOT_THERE}; return true`);
  check("the search: voxxa is off and says that the app is not there", await shows(GONE), await says());
  await shot("off-app-gone");
  check("the search: it looks again and again, every 10 seconds", (await goesOn()) && (await goesOn()) && (await ev(`return __tens`)) === 1, await ev(`return __tens`));
  await ev(`__mock.st.connectDelay = 1500; return true`);
  await sleep(600);
  await goesOn();
  const one = await tries();
  await sleep(1200);
  check("the search: one try at a time", (await tries()) === one, `${one} -> ${await tries()}`);
  await ev(`__mock.st.connectDelay = 0; return true`);
  await sleep(600);
  await click("#s-advanced");
  await click('[data-tab="settings"]');
  check("the search: it rests while Settings is open", await rests());
  await click('[data-tab="home"]');
  check("the search: and goes on after it", await goesOn());
  await click("#s-guide");
  check("the search: it rests while the guide is open", await rests());
  await click("#fr-skip");
  await click("#s-simple");
  check("the search: and goes on after it (the guide)", await goesOn());
  await click('[data-mode="songs"]');
  await checkOpen();
  check("the search: it rests while the check page is open, which looks itself", await rests());
  await click("#h-close");
  check("the search: and goes on after it (the check page)", await goesOn());
  // A connect voids a check's answer (gate/mod.rs), so the check begins when the try under way is over, however far that is.
  for (const [what, late] of [["at the app", `connectDelay = 1700`], ["still asking how voxxa stands", `statusDelay = 1200`]]) {
    await ev(`__mock.st.health.delay = 1500; __mock.st.${late}; return true`);
    await goesOn();
    await sleep(800); // the same try still, or the next one, which asks for the status first
    const at = await ev(`return __mock.calls.length`);
    await click('[data-mode="songs"]');
    await waitFor(`return document.getElementById("health").checkVisibility()`, 2000);
    await sleep(300);
    const before = await ev(`return __mock.calls.slice(${at}).filter((c) => c.cmd === "check_ready").length`);
    await answered();
    const order = await ev(`return __mock.calls.slice(${at}).map((c) => c.cmd).filter((c) => c === "connect_presenter" || c === "check_ready").join()`);
    check(`the search: a check opened while a try is ${what} waits for its end, and no try falls into it`, before === 0 && /^(connect_presenter,)?check_ready$/.test(order), `${before} early; ${order}`);
    await click("#h-close");
    await ev(`Object.assign(__mock.st, { connectDelay: 0, statusDelay: 0 }); __mock.st.health.delay = 50; return true`);
  }
  await ev(`__mock.st.running = true; return true`);
  await shows(GONE);
  const runs = await rests();
  await ev(`__mock.st.following = 2; return true`);
  check("the search: never while voxxa runs, nor while a person moves the slides", runs && (await rests()));
  await ev(`Object.assign(__mock.st, { running: false, following: 0, connectError: null }); return true`);
  check("the search: the app that was opened is found, with nothing pressed, and voxxa stays off", (await shows(OFF)) && (await ev(`return !__mock.st.running && __mock.st.presenter.kind === "free_show" && __mock.calls.filter((c) => c.cmd === "connect_presenter").at(-1).args.args.port`)) === 5505 && (await calls("start_listening")) === 0, await says());
  check("the search: found, it rests", await rests());
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "pro_presenter7_ws", host: "127.0.0.1", port: 5505 })); ${NOT_THERE}; return true`);
  check("the search: an app whose password voxxa does not keep is not tried, and no line asks for it", (await rests()) && (await says()) === OFF, await says());
  // An app that answers and refuses the password: voxxa keeps none but FreeShow's, so a search would be refused every time. It is
  // open, so the line leads to the field; only FreeShow without a password of its own took none from voxxa.
  const PASSWORD = "No slides app / The app won't take my password, so I can't change slides. Press “Advanced mode”, then “Settings”. Type it again and press “Connect”.";
  for (const [what, form, refuses, line] of [
    ["OpenLP saved without a username, whose password voxxa does not keep", { kind: "open_lp_v2", host: "127.0.0.1", port: 4316 }, `__mock.st.connectError = "authentication required"`, PASSWORD.replace("The app", "OpenLP")],
    ["FreeShow with no password of its own", { kind: "free_show", host: "127.0.0.1", port: 5505 }, "__mock.st.freeShowPassword = null", OFF],
    ["FreeShow with another password than the saved one", { kind: "free_show", host: "127.0.0.1", port: 5505, password: "placeholder" }, `__mock.st.freeShowPassword = "another"`, PASSWORD.replace("The app", "FreeShow")],
  ]) {
    await open(app(form.kind, "The app"), form);
    await shows(OFF);
    const n = await tries();
    await ev(`__mock.st.presenter = ${JSON.stringify(app("keystroke", "Keystroke (any app)"))}; ${refuses}; return true`);
    await waitFor(`return __mock.calls.filter((c) => c.cmd === "connect_presenter").length > ${n}`, 4000);
    check(`the search: ${what}: one try, then none, and no line asks to open it`, (await rests()) && (await tries()) === n + 1 && (await shows(line)), `${(await tries()) - n} tries, ${await says()}`);
    if (line !== OFF) {
      await metrics(210, 300, 2);
      const read = await follow("#s-sentence");
      check(`200 %: ${what}: every button that the light names can be read`, read === "ok", read);
      await metrics(420, 600, 1);
      await click('[data-tab="home"]');
      await click("#s-simple");
    }
    await click('[data-mode="songs"]');
    await answered();
    const appRow = () => ev(`return [...document.querySelectorAll("#h-rows > li")].find((e) => e.querySelector(".h-name").textContent === "Slides app").querySelector(".h-text").textContent`);
    const row = await appRow(), before = await tries();
    await click("#h-again");
    await answered();
    check(`the search: ${what}: the check leads to Settings, and Check again tries once`, (line === OFF ? /^I'm set up for a different slides app\. .* Open Settings$/.test(row) : row === `${form.kind === "free_show" ? "FreeShow" : "OpenLP"} won't take my password. Press “Open Settings”, type it again and press “Connect”. Open Settings`) && (await tries()) === before + 1 && (await appRow()) === row, `${(await tries()) - before} tries, ${row} | ${await appRow()}`);
    await click("#h-close");
    check(`the search: ${what}: and none after it`, await rests());
  }
  // Saved again in Settings, word for word the same, it counts as new: closed after that, it is looked for.
  await ev(`__mock.st.freeShowPassword = "placeholder"; const was = localStorage.getItem("voxxa.presenterForm"); document.getElementById("s-advanced").click(); document.querySelector('.tab[data-tab="settings"]').click();
    const set = (id, v) => { const e = document.getElementById(id); e.value = v; e.dispatchEvent(new Event("change")); }; set("select-presenter", "free_show"); set("input-presenter-host", "127.0.0.1"); set("input-presenter-port", "5505"); set("input-presenter-password", "placeholder"); window.__was = was; document.getElementById("connect-presenter-btn").click(); return true`);
  await waitFor(`return __mock.st.presenter.kind === "free_show"`, 3000);
  await click('[data-tab="home"]');
  await click("#s-simple");
  const same = await ev(`return localStorage.getItem("voxxa.presenterForm") === __was`);
  await ev(`${NOT_THERE}; return true`);
  check("the search: the same app saved again in Settings is looked for again", same && (await shows(GONE)) && (await goesOn()) && (await goesOn()), `${same} ${await says()}`);
  await send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
}
