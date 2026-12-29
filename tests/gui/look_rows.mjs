// A picture of every state a person can meet, at the window's own size and at 200 % text, for a person to look at: the check page, the
// main window, its messages and the set-up guide. What a machine can say about each stands beside it: the sentence is there, no word is
// broken or cut at the side, no name runs into its sentence, no line is cut off below, no sentence takes more than four lines at 400 px, and at most one button stands out.
// In a file of its own, so it can run alone. Placeholder words only.
const SONGS = ["Alpha Hymn", "Bravo Hymn", "Charlie Hymn"].map((title, n) => ({ title, slides: [1, 2, 3].map((k) => ({ text: `Song ${n + 1} line ${k}` })) }));
const app = (kind, name, capabilities = {}) => ({ kind, display_name: name, connected: true, capabilities });
const FREE = app("free_show", "FreeShow"), KEYS = app("keystroke", "Keystroke (any app)", { can_blank: false });
const WT = { kind: "keystroke", keystroke_profile: "worship_tools_presenter" };
const row = (sound, slides, songs, known, saving = [0]) => [sound, slides, songs, known, [5], saving].map(([code, v = 0, x = 0]) => [code, v, x]);
const START = "Let voxxa change slides", MIC = "I can't find the microphone you chose. Check its cable to this PC, then try again.";

// What is wrong with the text inside `sel` on the page as it stands; `most`: the lines a sentence may take, 0 for any number.
const FLAWS = (sel, most) => `const root = document.querySelector(${JSON.stringify(sel)}), bad = [], range = document.createRange();
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT), tops = () => new Set([...range.getClientRects()].filter((r) => r.width > 1).map((r) => Math.round(r.top)));
  for (let t; (t = walk.nextNode()); ) {
    const e = t.parentElement;
    if (!t.data.trim() || !e.checkVisibility({ visibilityProperty: true, opacityProperty: true }) || e.closest("option, svg, .s-vh")) continue;
    for (const w of t.data.matchAll(/[^\\s-]+-?/g)) { // a line may end at a hyphen
      range.setStart(t, w.index); range.setEnd(t, w.index + w[0].length);
      if (tops().size > 1) bad.push("broken: " + w[0]);
      if ([...range.getClientRects()].some((r) => r.left < -0.5 || r.right > innerWidth + 0.5)) bad.push("cut at the side: " + w[0]);
    }
    range.selectNodeContents(t);
    const lines = [...range.getClientRects()], foot = document.getElementById("run-bottom");
    if (${most} && tops().size > ${most}) bad.push(tops().size + " lines: " + t.data);
    if (e.matches(".h-link, .s-link") && new Set(lines.map((r) => Math.round(r.left))).size > 1) bad.push("lines not under each other: " + t.data);
    if (innerHeight === 600 && e.matches("#simple p") && !foot.contains(e) && foot.checkVisibility() && lines.some((r) => r.bottom > foot.getBoundingClientRect().top + 0.5)) bad.push("under the buttons: " + t.data);
    for (let p = e; p && root.contains(p); p = p.parentElement) if (/hidden|clip/.test(getComputedStyle(p).overflowY) && p.scrollHeight > p.clientHeight + 1) bad.push("cut below: " + t.data);
  }
  for (const li of root.querySelectorAll(".h-rows > li")) { // a name beside its sentence keeps 4 px from it
    range.selectNodeContents(li.querySelector(".h-name"));
    const a = range.getBoundingClientRect(), b = li.querySelector(".h-text").getBoundingClientRect();
    if (a.top < b.bottom && b.top < a.bottom && a.right > b.left - 4) bad.push("runs into its sentence: " + range.toString());
  }
  const probe = document.body.appendChild(document.createElement("i")), colour = (c) => { probe.style.setProperty("color", c); return getComputedStyle(probe).color; };
  const strong = [colour("var(--accent)"), colour("var(--danger)")]; probe.remove();
  const main = [...root.querySelectorAll("button:not([role=radio])")].filter((b) => b.checkVisibility() && strong.includes(getComputedStyle(b).backgroundColor)).map((b) => b.textContent.trim());
  if (main.length > 1) bad.push("more than one main button: " + main.join(" and "));
  return [...new Set(bad)]`;

export default async function lookRows({ ev, click, clickButton, waitFor, load, shot, sleep, send, check, metrics, look: theirs }) {
  // `tall`: the page's height in the picture at 420 px, so that a page that scrolls is seen whole; at 200 % every page is as tall as
  // what is in it (the window itself is 210 × 300 there, and those pictures are in e2e.mjs: fits-210-…).
  const look = async (name, sel, words, tall = 600) => {
    const text = `[...document.querySelectorAll(${JSON.stringify(sel)})].filter((e) => e.checkVisibility()).map((e) => e.innerText).join(" ").replace(/\\s+/g, " ")`;
    const there = await waitFor(`return ${text}.includes(${JSON.stringify(words)})`, 4000), bad = there ? [] : [await ev(`return ${text}`)];
    if (there) for (const [size, w, scale, most] of [["", 400, 1, 4], ["420", 420, 1, 4], ["200pct", 210, 2, 0]]) {
      await metrics(w, scale === 1 ? tall : 700, scale); await sleep(150);
      if (scale === 2) {
        await ev(`document.querySelector('.flag [aria-expanded="false"]')?.click(); return true`); // at 200 % a message keeps its second line behind “Details”
        await metrics(w, 300, scale); await sleep(150);
        await metrics(w, await ev(`const root = document.querySelector(${JSON.stringify(sel)}); return Math.max(${sel.startsWith("#flags") ? 700 : 300}, root.scrollHeight, ...[...root.querySelectorAll(".card, .fr-card")].map((e) => e.scrollHeight + 34))`), scale);
        await sleep(300);
      }
      bad.push(...(await ev(FLAWS(sel, most))).map((b) => `${size || w}: ${b}`));
      if (size) await shot(`look-${name}-${size}`);
    }
    await metrics(420, 600, 1);
    check(`look: ${name}`, bad.length === 0, bad.join(" | "));
  };
  const fresh = async ({ presenter = FREE, form = null, songs = SONGS, model = true } = {}) => {
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); if (${!!form}) localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(JSON.stringify(form))}); return true`);
    await load();
    await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = ${model}; __mock.st.presenter = ${JSON.stringify(presenter)};
      if (${!!songs}) { await window.__TAURI__.core.invoke("load_setlist", { setlistJson: ${JSON.stringify(JSON.stringify({ setlist: songs || [] }))} }); document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: __mock.st.songs })); } return true`);
  };

  // --- the check page ---
  const onCheck = async (name, words, { rows, before = "", then = null, ...result }) => {
    if (await ev(`return !!document.getElementById("health")?.checkVisibility()`)) await click("#h-close");
    await ev(`Object.assign(__mock.st.health, { error: null, delay: 50 }); for (const k of ["can_start", "ears", "missing"]) delete __mock.st.health.result[k];
      Object.assign(__mock.st.health.result, ${JSON.stringify({ rows: rows || row([0], [0], [0, 3], [0]), new: [], part: [], pass_p95: null, ...result })}); ${before}; return true`);
    await click('[data-mode="songs"]');
    await waitFor(`return document.getElementById("h-again")?.getAttribute("aria-disabled") === "false"`, 3000);
    if (then) await ev(`${then}; return true`);
    await look(`check-${name}`, "#health", words, 900);
  };
  await fresh();
  await onCheck("key-ask", "Read these lines first. Then you're ready.", {});
  await onCheck("key-works", "It works. Press it any time to stop me.", { then: `__mock.hold(3)` });
  await onCheck("ready", "Everything's ready.", { pass_p95: 600, then: `document.getElementById("h-stop").click()` });
  await onCheck("notes", "This PC is slow", { rows: row([1], [2], [8, 4], [1, 2, 3]), new: [0, 1], part: [1], pass_p95: 2300 });
  await onCheck("hum-one-new", "I don't know 1 song well yet", { rows: row([2], [0], [0, 3], [1, 1, 3]), new: [2] });
  await onCheck("microphone-not-chosen", "Then press “Open Settings” and choose it.", { rows: row([5], [0], [0, 3], [0]), ears: { model: "Tiny", backend: "cpu" } });
  await onCheck("three-red", "Not ready yet. Fix the first 2 lines, then press “Check again”.", { rows: row([3], [3], [3], [2], [3]) });
  await onCheck("songs-missing", "I can't find the words to 2 songs in FreeShow.", { rows: row([0], [0], [6, 2], [0]), missing: [0, 1] });
  await onCheck("songs-late", "FreeShow didn't send me 2 songs in time. Press “Check again”.", { rows: row([0], [0], [9, 2], [0]) });
  await onCheck("songs-changed", "2 songs were changed in FreeShow.", { rows: row([0], [0], [7, 2], [0]) });
  await onCheck("red-but-starts", "Fix the first line if you can. You can still start.", { rows: row([3], [0], [0, 3], [0]) });
  await onCheck("not-finished", "The check didn't finish. Press “Check again”.", { before: `__mock.st.health.error = "check_timed_out"` });
  await fresh({ songs: SONGS.slice(0, 1) });
  await onCheck("only-song-missing", "I can't find the words to this song in FreeShow. Ask the person who adds songs.", { rows: row([0], [0], [6, 1], [0]), missing: [0] });
  await fresh({ presenter: KEYS, form: WT });
  await onCheck("keys-open", "WorshipTools Presenter is open.", { rows: row([0], [1], [0, 3], [1, 3, 3]), new: [0, 1, 2] });
  await onCheck("keys-closed", "I can't find WorshipTools Presenter, your slides app.", { rows: row([0], [3], [0, 3], [0]) });
  await onCheck("keys-kept-out", "was opened in a way that keeps me out.", { rows: row([0], [4], [0, 3], [0]) });
  await fresh({ presenter: KEYS, form: { kind: "keystroke", keystroke_profile: "easy_worship" } });
  await onCheck("keys-blind", "Is EasyWorship open?", { rows: row([0], [5], [0, 3], [0]) });
  await fresh({ presenter: KEYS, form: { kind: "free_show" } });
  await onCheck("app-closed", "I can't find FreeShow, your slides app.", { rows: row([0], [0], [0, 3], [0]) });
  await fresh({ presenter: KEYS, form: { kind: "pro_presenter7_ws" } });
  await onCheck("other-app", "I'm set up for a different slides app.", { rows: row([0], [0], [0, 3], [0]) });
  await fresh({ presenter: KEYS, form: { kind: "free_show", host: "127.0.0.1", port: 5505, password: "placeholder" } });
  await ev(`__mock.st.freeShowPassword = "another"; return true`);
  await onCheck("app-password", "FreeShow won't take my password. Press “Open Settings”, type it again and press “Connect”.", { rows: row([0], [0], [0, 3], [0]), then: `document.getElementById("h-again").click()` }); // which tries the app once more
  await fresh();
  await onCheck("no-file", "I need one file first. Press “Not now”, then “Advanced mode”, then “Set-up”, and do step 3.", { ears: false });
  await onCheck("processor", "I can't use this PC's graphics card, so I'll be late. Tell the person who looks after this PC.", { ears: { model: "Small", backend: "cpu" }, then: `document.getElementById("h-tech").open = true` });
  // The window's own size has no room to spare. A larger one has, and there the longest name and its sentence are not one run of words.
  await metrics(600, 700, 1); await sleep(150);
  const clear = await ev(`const li = [...document.querySelectorAll("#h-rows > li")].find((e) => e.querySelector(".h-name").textContent === "Understanding"), r = document.createRange();
    r.selectNodeContents(li.querySelector(".h-name")); return Math.round(10 * (li.querySelector(".h-text").getBoundingClientRect().left - r.getBoundingClientRect().right)) / 10`);
  check("look: in a larger window the longest name stands clear of its sentence", clear >= 12, `${clear} px`);
  await shot("look-check-processor-600"); await metrics(420, 600, 1);
  await ev(`localStorage.setItem("voxxa.lastModel", '"Small"'); localStorage.setItem("voxxa.tooBig", '{"model":"Small","fits":"Base"}'); return true`);
  await onCheck("smaller-file", "This PC can't run the listening file you chose, so I'm using a smaller one. I may miss more words.", { ears: { model: "Base", backend: "vulkan" } });
  await onCheck("no-songs", "I'll look when I have today's songs.", { rows: row([0], [0], [3], [2]) });
  await onCheck("restart", "Windows wants to restart. Do it after the service, not before.", { hidden: [["remote_session", 0, 0], ["pending_reboot", 1, 1], ["vram_mib", 0, 512]], then: `__mock.hold(3)` });
  await ev(`document.getElementById("h-close").click(); __mock.st.health.result.hidden = []; __mock.st.health.result.rows = ${JSON.stringify(row([0], [0], [7, 2], [0]))}; Object.assign(__mock.st, { running: true, following: 0 }); __mock.goto(4); return true`);
  await waitFor(`return document.getElementById("run-check").checkVisibility()`, 3000);
  await click("#run-check");
  await look("check-while-on", "#health", "I'm still changing slides. When you can, fix the first line.", 900);
  await click("#h-close");

  // --- the main window ---
  const main = (name, set, words) => ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); ${set}; return true`).then(() => look(`main-${name}`, "#simple", words));
  const runs = (over = "") => `Object.assign(__mock.st, { running: true, following: 0, holdReason: 0, heardVoice: true, uncertain: false, sent: undefined }); ${over}`;
  const sure = (n) => `for (const _ of [1, 2]) __mock.emit("trace", { kind: "follow", t: Date.now(), why: 1, certainty: ${n} })`;
  await fresh({ songs: null });
  await main("off-no-songs", "", "I don't have today's songs yet. Press “Choose today's songs”.");
  await fresh({ model: false });
  await main("off-no-file", "", "I'm off I need one file first.");
  await main("getting-ready", `__mock.st.gettingReady = 2000`, "One moment I'm getting ready.");
  await main("getting-ready-30-s", `__mock.st.gettingReady = 12000`, "One moment I'm getting ready for this PC. This takes about 30 seconds, only once.");
  await fresh();
  await main("off", "", "I'm off You're in charge of the slides.");
  await fresh({ presenter: KEYS, form: { kind: "free_show", host: "127.0.0.1", port: 5505, password: "placeholder" } });
  await main("app-password", `__mock.st.freeShowPassword = "another"; document.querySelector('[data-mode="songs"]').click(); for (const id of ["h-again", "h-close"]) { await new Promise((r) => setTimeout(r, 900)); document.getElementById(id).click(); }`, "No slides app FreeShow won't take my password, so I can't change slides.");
  await fresh();
  await main("ready", runs(), "I'm ready When they sing one of today's songs, I'll change the slides.");
  await main("nothing-up-yet", "", "NOW · I haven't heard a song yet");
  await main("no-sound-yet", runs(`__mock.st.heardVoice = false; __mock.machine("blank_hold", true)`), "No sound yet That's fine until they sing.");
  await main("talk", runs(`__mock.machine("blank_hold", true)`), "No song right now The big screen stays empty");
  await main("working", runs(`__mock.goto(4)`), "I'm changing slides Bravo Hymn, slide 2 of 3");
  await main("card-gone", `__mock.st.cardFailed = true`, "I'm changing slides My graphics card stopped, so I'm going on without it. Slides may change later as a result.");
  await ev(`__mock.st.cardFailed = false; return true`);
  await main("got-it", `document.getElementById("run-next-btn").click()`, "Got it. I'll go on from here.");
  await main("empty-screen", runs(`__mock.machine("singing", true)`), "I'm waiting The big screen is empty.");
  await main("app-refused", runs(`__mock.goto(4); __mock.presenterError("refused")`), "Please take over FreeShow didn't change the slide.");
  await main("app-gone", runs(`__mock.goto(4); __mock.st.presenter.connected = false`), "No slides app I can't reach FreeShow, so I can't change slides. Is it open?");
  await main("music", runs(`__mock.st.presenter.connected = true; __mock.goto(4); __mock.st.holdReason = 6; __mock.watchdog(1, 4)`), "Just music I'm staying on slide 2 of 3.");
  await main("no-sound", runs(`__mock.st.holdReason = 3; __mock.watchdog(1, 1)`), "I can't hear The slide stays up.");
  await main("no-words", runs(`__mock.st.holdReason = 4; __mock.watchdog(1, 2)`), "I can't make out the words If the slide is wrong");
  await main("behind", runs(`__mock.st.holdReason = 5; __mock.watchdog(1, 3)`), "I'm behind This PC is slow right now.");
  await main("not-sure", runs(`__mock.watchdog(0, 3); __mock.goto(4); ${sure(1)}`), "Please take over This slide may be wrong");
  await main("lost", runs(sure(0)), "Please take over I've lost my place");
  await main("next-song", runs(`${sure(2)}; __mock.goto(4); __mock.emit("suggestion", { song: 2 })`), "I'm changing slides");
  await look("card-next-song", "#suggest", "Charlie Hymn is next. Show it now?");
  await click("#suggest-no");
  await ev(`__mock.hear(0.2, "alpha bravo"); document.querySelector('[data-mode="off"]').click(); return true`);
  await look("card-turn-off", "#off-confirm", "I heard singing a few minutes ago. Turn me off anyway?");
  await click("#off-keep");
  await click("#run-stop");
  await main("in-charge", "", "You're in charge Want me back?");
  await main("lost-the-sound", `__mock.micLost()`, "I've stopped I lost the sound, so you're in charge now.");
  await fresh({ presenter: app("pro_presenter7_rest", "ProPresenter 7.9+ (REST API)") });
  await main("ready-other-app", runs(), "I'm ready Put the first song up.");
  const NEXT = (title) => `In ProPresenter 7.9+, open “${title}” and click its first slide.`;
  await main("open-song", runs(`__mock.goto(2); __mock.presenterError(${JSON.stringify(`${NEXT("Bravo Hymn")} Then I'll go on.`)})`), `I'm waiting ${NEXT("Bravo Hymn")} Then I'll go on.`);
  await main("open-song-long", runs(`__mock.presenterError(${JSON.stringify(`${NEXT("Placeholder Song With a Long Name (Second Part)")} Then I'll go on.`)})`), "Then I'll go on.");
  await ev(`__mock.goto(2); return true`);
  await click("#run-stop");
  await waitFor(`return document.getElementById("s-word").textContent === "You're in charge"`, 3000);
  await main("open-song-in-charge", `__mock.st.stepError = ${JSON.stringify(`${NEXT("Bravo Hymn")} Then I'll go on.`)}; document.getElementById("run-next-btn").click()`, NEXT("Bravo Hymn"));
  await fresh();
  await main("ready-again", runs(), "I'm ready");
  await main("open-song-freeshow", runs(`__mock.goto(2); __mock.presenterError(${JSON.stringify(`In FreeShow, open “Bravo Hymn”. Then press “${START}”.`)})`), `I'm waiting In FreeShow, open “Bravo Hymn”. Then press “${START}”.`);
  // An app that only gets key presses.
  await fresh({ presenter: KEYS, form: WT });
  await main("keys-ready", runs(), "“Next” here doesn't work with WorshipTools Presenter.");
  await main("keys-talk", runs(`__mock.machine("blank_hold", false)`), "I can't empty the screen in WorshipTools Presenter, so the last slide stays up.");
  await main("keys-working", runs(`__mock.goto(4)`), "I'm changing slides Bravo Hymn, slide 2 of 3");
  for (const theme of ["day", "dark"]) {
    await theirs(theme); await sleep(150);
    const at = await ev(`const e = document.getElementById("s-word"), r = document.createRange(); r.selectNodeContents(e); return e.textContent + " | " + new Set([...r.getClientRects()].map((b) => Math.round(b.top))).size`);
    check(`look: the usual state stands on one line, ${theme}`, at === "I'm changing slides | 1", at);
  }
  await main("keys-refused", runs(`__mock.goto(4); __mock.presenterError("refused")`), "Please take over WorshipTools Presenter didn't change the slide.");
  await main("keys-no-sound", runs(`__mock.goto(4); __mock.st.holdReason = 3; __mock.watchdog(1, 1)`), "take over with your pedal and tell your sound person.");
  await main("keys-no-words", runs(`__mock.st.holdReason = 4; __mock.watchdog(1, 2)`), "If the slide is wrong, take over with your pedal.");
  await main("keys-behind", runs(`__mock.st.holdReason = 5; __mock.watchdog(1, 3)`), "This PC is slow right now. If the slide is wrong, take over with your pedal.");
  await main("keys-lost", runs(`__mock.watchdog(0, 3); __mock.goto(4); ${sure(0)}`), "I've lost my place, so I've stopped. Use your pedal.");
  await main("keys-not-sure", runs(`${sure(2)}; __mock.goto(4); __mock.st.uncertain = true`), "Please take over This slide may be wrong");
  await look("card-which-line", "#resume", "Is this line on the screen right now?");
  await click("#resume-yes");
  await click("#run-stop");
  await main("keys-in-charge", "", "You're in charge Want me back?");
  await ev(`__mock.follow(4, 2); __mock.presenterError("Click your slides app first. I can only change its slides while its window is in front."); return true`); // F13 while voxxa's window is in front
  await look("keys-window-in-front", "#toast-container", "Click your slides app first. I can only change its slides while its window is in front.");
  await metrics(210, 300, 2); await sleep(200); // the smallest window: the notice's first words are in it, and STOP is free
  const notice = await ev(`const t = document.querySelector(".toast").getBoundingClientRect(), stop = document.getElementById("run-stop").getBoundingClientRect(); return [t.top, t.bottom, stop.top].map(Math.round)`);
  check("look: a long notice starts inside the smallest window, above STOP", notice[0] >= 0 && notice[1] <= notice[2], notice.join(" "));
  await shot("look-keys-window-in-front-210x300");
  await metrics(420, 600, 1);

  // --- the rehearsal's card, in each of its states ---
  const card = async (name, words, { songs = [0, 2, 1], event = {}, end = null, refused = null, ask = false } = {}) => {
    await fresh({ songs: SONGS.slice(0, songs.length) });
    await ev(`__mock.st.rehearsalError = ${JSON.stringify(refused)}; Object.assign(__mock.st.health.result, { rows: ${JSON.stringify(row([0], [0], [0, songs.length], [1, 1, songs.length]))}, new: [0], part: [] }); return true`);
    await click('[data-mode="songs"]');
    await waitFor(`return !!document.getElementById("h-rehearse")`, 3000);
    await click("#h-rehearse");
    const tell = (e) => ev(`__mock.emit("rehearsal", { n: __mock.st.rehearsal, ...${JSON.stringify(e)} }); return true`);
    if (!refused && name !== "starting") { await tell({ end: 0, songs, singing: false, silent: false, saved: true, ...event }); await ev(`__mock.emit("rehearsal-level", { peak: 0.3, rms: 0.12 }); return true`); }
    if (end) await tell({ end, saved: event.saved ?? true });
    if (ask) { await sleep(1100); await click("#rh-done"); }
    await look(`rehearsal-${name}`, "#rehearsal", words);
  };
  await card("starting", "I'm getting ready. One moment.");
  await card("listening", "Have the singers sing today's songs, in any order. I'll learn them. Your slides won't move.");
  await card("silent", "I can't hear any singing. If they're singing, ask your sound person to check the microphones.", { event: { silent: true } });
  await card("some", "I know 1 of 3 songs. Sing the other 2, or press “Done”.", { ask: true });
  await card("none", "I don't know today's songs well yet. Sing them, or press “Done”.", { songs: [1, 2, 1], ask: true });
  await card("one-song", "I don't know today's song well yet. Sing it, or press “Done”.", { songs: [2], ask: true });
  await card("one-song-known", "All done. I know all of today's songs.", { songs: [0] });
  await card("all-known", "All done. I know all 3 songs.", { songs: [0, 0, 0] });
  await card("not-saved-yet", "This PC may be full, so I can't save what I learned. You can still start the service.", { event: { saved: false } });
  await card("over-not-saved", "This PC may be full, so I can't save what I learned. You can still start the service.", { event: { saved: false }, end: 2 });
  await card("over-quiet", "I didn't hear today's songs for 20 minutes, so I stopped. Everything I learned is saved.", { end: 2 });
  await card("over-no-sound", "I've lost the sound. Ask your sound person to check the cable. Then press “Start rehearsal” again.", { end: 3 });
  await card("refused", `I couldn't start. ${MIC}`, { refused: MIC });

  // --- the messages: flags.rs has the sentences, tests/flags.rs holds them ---
  const flag = async (name, kind, text, detail, action = null, cause = null) => {
    await ev(`for (const x of document.querySelectorAll("#flags .flag-x")) x.click(); return true`);
    await waitFor(`return !document.querySelector("#flags .flag")`, 1500);
    await ev(`__mock.emit("flag", ${JSON.stringify({ kind, text, detail, ...(action && { action }), ...(cause && { cause }) })}); return true`);
    await waitFor(`return !!document.querySelector("#flags .flag")`, 1500);
    await sleep(300);
    await look(`message-${name}`, "#flags .flag:not(.leaving)", `${text} × ${detail}`);
  };
  await fresh();
  await ev(`${runs(`__mock.st.following = 2; __mock.goto(4)`)}; return true`);
  await waitFor(`return document.getElementById("run-stop").dataset.face === "start"`, 3000);
  await flag("moved", "manual", "You're in charge now.", `When the slide is right, press “${START}” and I'll go on.`, "listen");
  await flag("stop", "manual", "I've stopped. You're in charge now.", `When you want me back, press “${START}”.`, "listen");
  await flag("new-songs", "manual", "You changed the songs, so I've stopped.", `You're in charge now. When you want me back, press “${START}”.`, "listen");
  await flag("closed", "presenter_lost", "FreeShow seems to have closed, so I've stopped.", "Open it again, or ask for help. I'll tell you here when it's back.");
  await flag("frozen", "presenter_lost", "FreeShow isn't responding, so I've stopped.", "Wait a minute. Still stuck? Ask for help to close it and open it again.");
  await flag("password", "presenter_lost", "FreeShow won't take my password, so I've stopped.", `Type the password again in my Settings. Then press “${START}”.`);
  await flag("other-port", "presenter_lost", "I can't find FreeShow any more, so I've stopped.", "Its port number may have changed. Tell the person who looks after this PC.");
  await flag("network", "presenter_lost", "I can't reach the computer with FreeShow, so I've stopped.", "Check the network. I'll tell you here when it's back.");
  await flag("back", "presenter_back", "FreeShow is back.", `Put the right slide up. Then press “${START}”.`, "listen");
  await flag("microphone", "audio_input_changed", "The microphone was changed to Laptop microphone.", "Press “Open the check”, and I'll see if I can hear with it.", "open_check");
  await flag("microphone-while-on", "audio_input_changed", "You chose Laptop microphone, but I still use the old microphone.", `To switch, press “STOP”, then “${START}”.`, "open_check");
  await flag("deck-on", "gate_verdict", "Your Stream Deck turned me on.", "I'll change the slides when they sing.", null, "ready");
  await flag("deck-not-ready", "gate_verdict", "Your Stream Deck tried to turn me on, but I'm not ready.", "Press “Open the check” to see what to fix.", "open_check", "not_ready");
  await flag("deck-too-long", "gate_verdict", "Your Stream Deck tried to turn me on, but the check took too long.", `Press “${START}” to try again.`, "listen", "timed_out");
  await flag("deck-no-check", "gate_verdict", "Your Stream Deck tried to turn me on, but I couldn't start the check.", `Open my window. Then press “${START}”.`, "listen", "not_opened");
  await fresh();
  for (const [name, why] of [["check-first", `I need to check everything first. Press “${START}” and I'll do that.`], ["cannot-see", `I can't see which slide is up in FreeShow. Press “${START}” to try again.`],
    ["no-slide", `FreeShow isn't showing a slide. Put one up there. Then press “${START}”.`], ["other-song", `FreeShow shows a slide that isn't from today's songs. Put one of today's songs up, then press “${START}”.`],
    ["stop-first", `You pressed “STOP”, so I didn't start. When you want me, press “${START}”.`], ["reason", "The device is busy"], ["microphone-gone", MIC]]) {
    await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.st.startError = ${JSON.stringify(why)}; document.dispatchEvent(new CustomEvent("voxxa-start")); return true`);
    await look(`refused-${name}`, "#toast-container", why);
    const text = await ev(`return document.querySelector(".toast").textContent`);
    check(`look: refused-${name} says once that I didn't start`, text.startsWith("I couldn't start. ") === (name !== "stop-first") && text.includes(why.slice(0, 20)), text);
  }

  // --- a plan from Planning Center with songs that have no words there ---
  await fresh();
  await ev(`__mock.st.plans = [{ id: "1", title: "", dates: "", sort_date: "" }]; __mock.st.planSongs = ${JSON.stringify(SONGS)}; __mock.st.planWordless = ["Harbor Song", "Placeholder Song With a Long Name (Second Part)", "River Song"]; return true`);
  await click("#s-advanced"); // no set went in through this page yet, so it shows the loader
  await ev(`document.getElementById("pco-app-id").value = document.getElementById("pco-secret").value = "placeholder"; document.getElementById("pco-section").open = true; document.getElementById("pco-connect-btn").click(); return true`);
  await waitFor(`return document.querySelectorAll("#pco-plan option").length === 1`, 3000);
  await click("#pco-import-btn");
  await look("plan-songs-without-words", "#toast-container", "I put in 3 of 6 songs. No words in Planning Center for: “Harbor Song”, “Placeholder Song With a Long Name (Second Part)”, “River Song”.");

  // --- a .pro that is neither ProPresenter's document nor text ---
  await click("#change-songs-btn");
  await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File(["\\u0008\\u0000"], "Placeholder Song.pro")); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  await look("song-file-unknown", "#import-error", "No songs imported. Placeholder Song.pro: Error: I can't read this kind of file");

  // --- the set-up guide ---
  const guide = (name, words) => look(`guide-${name}`, "#firstrun", words);
  const step = (n) => waitFor(`return document.getElementById("fr-step").textContent === "Step ${n} of 4"`, 3000);
  // The test's 20 seconds are two on this page.
  const { result: { identifier } } = await send("Page.addScriptToEvaluateOnNewDocument", { source: `{ const real = window.setTimeout; window.setTimeout = (f, ms, ...rest) => real(f, ms === 1000 ? 100 : ms, ...rest); }` });
  await ev(`localStorage.clear(); return true`);
  await load();
  await waitFor(`return !!document.getElementById("fr-device")`, 3000);
  await guide("microphone", "I'm voxxa. I listen to the singing and teaching, and change the slides for you.");
  await ev(`__mock.st.devices = []; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  await guide("no-microphone", "I can't find a sound board or microphone.");
  await click("#fr-next");
  await guide("no-app", "I can't find your slides app.");
  const search = async (name, words, set) => { await ev(`${set}; return true`); await clickButton("#fr-extra", /^Search again$/); await guide(name, words); };
  const at = { kind: "free_show", host: "127.0.0.1", port: 5505, name: "FreeShow on this computer", source: "localhost" };
  await search("freeshow-password", "I need FreeShow's own password.", `__mock.st.found = [${JSON.stringify(at)}]; __mock.st.freeShowPassword = "placeholder"`);
  await ev(`document.getElementById("fr-password").value = "other"; return true`);
  await clickButton("#fr-extra", /^Connect$/);
  await guide("freeshow-wrong", "That password didn't work.");
  await ev(`__mock.st.connectError = "network error: placeholder"; return true`);
  await clickButton("#fr-extra", /^Connect$/);
  await guide("freeshow-no-answer", "I couldn't connect to FreeShow. Check that it's open, then press “Connect”.");
  await ev(`__mock.st.connectError = null; return true`);
  await search("freeshow-none", "FreeShow needs a password before I can change its slides.", `__mock.st.freeShowPassword = null`);
  await search("presenter-found", "I found WorshipTools Presenter, your slides app.", `__mock.st.found = [{ kind: "keystroke", keystroke_profile: "worship_tools_presenter", name: "WorshipTools Presenter", source: "process" }]`);
  await search("still-closed", "I still can't find FreeShow. Open it, then press “Search again”.", `__mock.st.found = []; localStorage.setItem("voxxa.presenterForm", '{"kind":"free_show"}')`);
  await click("#fr-next");
  await step(3);
  await guide("file", "I need one file so I can understand singing and teaching.");
  for (const [name, words, why] of [["file-stopped", "The download didn't finish.", "error sending request"], ["file-no-room", "This PC may be full, so I couldn't save the file.", "Failed to write chunk"]]) {
    await ev(`__mock.st.downloadError = ${JSON.stringify(why)}; return true`);
    await clickButton("#fr-extra", /^Download$/);
    await guide(name, words);
  }
  await ev(`__mock.st.downloadError = null; return true`);
  await clickButton("#fr-extra", /^Download$/);
  await guide("file-in", "I have the file. Press “Next”.");
  await click("#fr-next");
  await step(4);
  await guide("test-no-songs", "I need today's songs first. Press “Choose song files”.");
  await ev(`localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(JSON.stringify(WT))}); await window.__TAURI__.core.invoke("load_setlist", { setlistJson: ${JSON.stringify(JSON.stringify({ setlist: SONGS }))} }); __mock.st.presenter = ${JSON.stringify(KEYS)}; document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: __mock.st.songs })); return true`);
  const again = async (loaded) => { await ev(`__mock.models[0].loaded = ${loaded}; return true`); await click("#fr-back"); await step(3); await click("#fr-next"); await step(4); };
  await again(false);
  await guide("test-no-file", "I don't have my file yet. Press “Back to step 3”.");
  await again(true);
  await guide("test", "This moves your real slides, so do it when nobody is watching.");
  for (const [name, words, play] of [["silent", "I didn't hear anything.", ""], ["no-words", "I heard sound but no words.", `__mock.hear(0.2)`], ["other-song", "I heard words, but not one of today's songs.", `__mock.hear(0.2, "alpha")`],
    ["not-moved", "I knew the song, but the slide didn't change.", `__mock.hear(0.2, "alpha"); __mock.goto(0, false)`], ["cable", "I lost the microphone.", `__mock.micLost()`],
    ["not-started", "The test didn't start.", { fails: "The device is busy" }], ["microphone-gone", "The test didn't start.", { fails: MIC }], ["good", "I heard the song. Is its slide on the big screen?", `__mock.hear(0.2, "alpha"); __mock.goto(0)`]]) {
    const fails = play.fails ?? null;
    await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.st.startError = ${JSON.stringify(fails)}; return true`);
    await clickButton("#fr-extra", /^(Start the 20-second test|Try again)$/);
    await waitFor(`return !!document.getElementById("health")?.checkVisibility() && !document.getElementById("h-start").disabled`, 4000);
    await click("#h-start");
    if (!fails) { await waitFor(`return /^Listening/.test(document.getElementById("fr-msg").textContent)`, 4000); await ev(`${play}; return true`); }
    await waitFor(`return document.getElementById("fr-msg").textContent.includes(${JSON.stringify(words)})`, 25000);
    const notice = await ev(`return [...document.querySelectorAll(".toast-error")].map((t) => t.textContent).filter((t) => t.startsWith("I couldn't start")).join(" | ")`);
    if (fails) check("look: the notice over the guide names no button that is not there", notice === `I couldn't start. ${fails}${/\.$/.test(fails) ? "" : "."}`, notice);
    if (fails === MIC) await look("guide-notice-microphone-gone", "#toast-container", MIC);
    await guide(`test-${name}`, words);
  }
  await send("Page.removeScriptToEvaluateOnNewDocument", { identifier });
}
