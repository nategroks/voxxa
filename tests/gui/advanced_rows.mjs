// Advanced mode on #app. e2e.mjs runs these rows last, on a fresh page each time, over the
// same mock. Placeholder words only.
import { HOLD } from "../../src/health/logic.js";

const LONG = Array.from({ length: 8 }, (_, i) => `placeholder line ${i + 1} of a long slide`).join("\n"); // song 1's third slide: taller than its card
const SONGS = [1, 2, 3].map((n) => ({ title: n === 2 ? "Placeholder song 2 with a title too long for one line of this window" : `Placeholder song ${n}`, slides: [1, 2, 3, 4].map((k) => ({ text: n === 1 && k === 3 ? LONG : `Song ${n} line ${k}\nsecond line`, section: `Verse ${k}` })) }));

export default async function advancedRows({ ev, click, waitFor, load, shot, metrics, sleep, send, check, visible, calls, checkOpen }) {
  const on = (id) => visible(`#${id}`);
  const focused = () => ev(`const e = document.activeElement; return e === document.body ? "body" : e.id || e.tagName`);
  const inert = () => ev(`return ["simple", "app"].map((id) => document.getElementById(id).inert).join(",")`);
  const key = async (k, code, vk, text) => {
    const e = { key: k, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk };
    await send("Input.dispatchKeyEvent", { type: "keyDown", text, ...e });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...e });
  };
  const press = async (id) => { await ev(`document.getElementById(${JSON.stringify(id)}).focus(); return true`); await key("Enter", "Enter", 13, "\r"); };
  // Tab round `n` times: every stop is inside `box`, or the page body between two rounds.
  const tabsStayIn = async (box, n = 8) => {
    const out = [];
    for (let i = 0; i < n; i++) { await key("Tab", "Tab", 9); out.push(await ev(`const e = document.activeElement; return e === document.body ? "" : document.getElementById(${JSON.stringify(box)}).contains(e) ? "" : e.id || e.tagName`)); }
    return out.filter(Boolean);
  };
  // A fresh page with the guide done, a voice model and (unless told not to) three songs; Advanced mode in front.
  const fresh = async ({ set = true, advanced = true } = {}) => {
    await load();
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); return true`);
    await load();
    await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
    if (set) {
      await ev(`const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify({ setlist: SONGS }))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
      await waitFor(`return !document.getElementById("slide-view").hidden`, 3000);
    }
    if (advanced) await click("#s-advanced");
  };
  // A start as an operator does it: the control, the check, its big button.
  const start = async () => { await click("#listen-btn"); await checkOpen(); await click("#h-start"); return waitFor(`return __mock.st.running`, 4000); };

  // --- Settings opens without a fault, every time, and the number beside a slider follows it ---
  await fresh({ set: false });
  await ev(`window.__faults = []; const was = console.error; console.error = (...what) => { window.__faults.push(what.join(" ")); was(...what); }; return true`);
  for (let i = 0; i < 2; i++) {
    await click('.tab[data-tab="home"]');
    await click('.tab[data-tab="settings"]');
    await sleep(400);
  }
  check("Settings opens without a fault", (await ev(`return window.__faults.join(" | ")`)) === "", await ev(`return window.__faults.join(" | ")`));
  await metrics(420, 900, 1);
  await ev(`document.querySelector(".smart-group").scrollIntoView({ block: "center" }); return true`);
  await shot("advanced-settings-sliders");
  const beside = () => ev(`return ["silence", "unrecognized", "confidence", "dwell"].map((name) => document.getElementById("smart-" + name + "-val").textContent).join()`), stood = await beside();
  await ev(`for (const [name, value] of [["silence", 4.5], ["unrecognized", 7], ["confidence", 75], ["dwell", 12]]) { const e = document.getElementById("smart-" + name); e.value = value; e.dispatchEvent(new Event("input", { bubbles: true })); } return true`);
  check("the number beside each slider follows it", stood === "3.0 s,5.0 s,60 %,8.0 s" && (await beside()) === "4.5 s,7.0 s,75 %,12.0 s", `${stood} -> ${await beside()}`);
  for (const [size, w, h, scale] of [["100", 420, 600, 1], ["150", 420, 600, 1.5], ["200pct", 210, 300, 2]]) { await metrics(w, h, scale); await ev(`document.querySelector(".smart-group").scrollIntoView({ block: "center" }); return true`); await sleep(150); await shot(`advanced-settings-sliders-${size}`); }
  await metrics(420, 600, 1);

  // --- The sliders: only their own four values are kept, and come back over what the backend says ---
  await fresh({ set: false, advanced: false });
  const OLD = { silence_to_blank_secs: 4, unrecognized_speech_to_blank_secs: 6, song_confidence_floor: 0.7, min_song_dwell_secs: 9, slide_advance_debounce_ms: 100, reader: { old: true } };
  const given = () => ev(`return __mock.calls.filter((c) => c.cmd === "set_smart_config").map((c) => JSON.stringify(c.args.cfg)).at(-1) || null`);
  const reopened = async (entry) => { await ev(`localStorage.setItem("voxxa.smartConfig", ${JSON.stringify(JSON.stringify(entry))}); return true`); await load(); await click("#s-advanced"); await click('.tab[data-tab="settings"]'); await sleep(300); return given(); };
  let cfg = await reopened(OLD);
  check("the sliders: an old full entry brings back the four values and no other", cfg === JSON.stringify({ silence_to_blank_secs: 4, unrecognized_speech_to_blank_secs: 6, song_confidence_floor: 0.7, min_song_dwell_secs: 9, slide_advance_debounce_ms: 700 }), cfg);
  cfg = await reopened({ silence_to_blank_secs: "4", song_confidence_floor: null, min_song_dwell_secs: 9 });
  check("the sliders: a value that is no number is left out", cfg === JSON.stringify({ silence_to_blank_secs: 3, unrecognized_speech_to_blank_secs: 5, song_confidence_floor: 0.6, min_song_dwell_secs: 9, slide_advance_debounce_ms: 700 }), cfg);
  await ev(`const s = document.getElementById("smart-dwell"); s.value = "7"; s.dispatchEvent(new Event("input", { bubbles: true })); return true`);
  await sleep(600);
  cfg = await ev(`return localStorage.getItem("voxxa.smartConfig")`);
  check("the sliders: only the four values are stored", cfg === JSON.stringify({ silence_to_blank_secs: 3, unrecognized_speech_to_blank_secs: 5, song_confidence_floor: 0.6, min_song_dwell_secs: 7 }), cfg);

  // --- Settings shows the saved slides app as it was saved, with a port of its own too ---
  await fresh({ set: false, advanced: false });
  const FORM = { kind: "free_show", host: "127.0.0.1", port: 5599, password: "placeholder" };
  await ev(`localStorage.setItem("voxxa.presenterForm", ${JSON.stringify(JSON.stringify(FORM))}); return true`);
  await load();
  await click("#s-advanced");
  const port = () => ev(`return document.getElementById("select-presenter").value + " " + document.getElementById("input-presenter-port").value`);
  for (const n of ["first", "second"]) {
    await click('.tab[data-tab="settings"]');
    await sleep(300);
    check(`Settings, opened a ${n} time: the saved port stands in its field`, (await port()) === "free_show 5599", await port());
    await click('.tab[data-tab="home"]');
  }
  await click('.tab[data-tab="settings"]');
  await click("#connect-presenter-btn");
  await waitFor(`return document.getElementById("presenter-status").textContent.startsWith("Connected")`, 3000);
  check("Settings: Connect saves that port again", (await ev(`return localStorage.getItem("voxxa.presenterForm")`)) === JSON.stringify(FORM), await ev(`return localStorage.getItem("voxxa.presenterForm")`));
  await ev(`const p = document.getElementById("select-presenter"); p.value = "pro_presenter7_rest"; p.dispatchEvent(new Event("change")); return true`);
  check("Settings: another app chosen in the list has its usual port", (await port()) === "pro_presenter7_rest 1025", await port());

  // --- Cards over either page ---
  await fresh();
  await press("s-guide");
  check("The guide opens over Advanced mode, and both pages are inert", (await on("firstrun")) && (await inert()) === "true,true", await inert());
  const left = await tabsStayIn("firstrun");
  check("Tab stays in the guide", left.length === 0, left.join(" > "));
  await click("#fr-skip");
  check("Skip returns to Advanced mode, live, with focus on the link that opened it", (await on("app")) && (await inert()) === "false,false" && (await focused()) === "s-guide", `${await inert()} ${await focused()}`);
  await click("#s-simple");
  await press("s-help");
  await waitFor(`return document.getElementById("help").checkVisibility()`, 2000);
  await click("#help-cancel");
  check("Make a help file gives focus back to its button", (await focused()) === "s-help" && (await inert()) === "false,false", await focused());
  // Two cards at once: the page comes back only when the last one closes. voxxa runs, for while it is off the window's poll closes a
  // question once a second. This one leaves the way to STOP free.
  await ev(`__mock.st.running = true; return true`);
  await waitFor(`return document.getElementById("run-stop").checkVisibility()`, 3000);
  await press("s-help");
  await waitFor(`return document.getElementById("help").checkVisibility()`, 2000);
  await ev(`__mock.emit("suggestion", { song: 1 }); return true`);
  await click("#help-cancel");
  const still = await tabsStayIn("suggest", 5);
  check("With a second card still up, the page stays out of reach", (await on("suggest")) && still.every((id) => ["run-back", "run-next-btn", "run-stop"].includes(id)), still.join(" > "));
  await ev(`document.getElementById("suggest-no").focus(); return true`);
  await click("#suggest-no");
  check("The last card closed gives the page and the focus back", (await inert()) === "false,false" && (await focused()) === "s-help", `${await inert()} ${await focused()}`);
  // The Run card's three cards show over Advanced mode too, where #simple is hidden.
  await fresh();
  check("A session from Advanced mode", await start());
  await ev(`__mock.goto(1); document.getElementById("next-btn").focus(); __mock.emit("suggestion", { song: 1 }); return true`);
  const out = await tabsStayIn("suggest", 8);
  check("The suggestion shows over Advanced mode, and Tab goes round it and STOP, never to the page behind", (await on("suggest")) && out.length > 0 && out.every((id) => id === "listen-btn"), out.join(" > "));
  await ev(`document.getElementById("suggest-no").focus(); return true`);
  await key("Escape", "Escape", 27);
  check("Escape closes it and focus returns to where it was", !(await on("suggest")) && (await focused()) === "next-btn", await focused());
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Placeholder keys", connected: true }; __mock.st.sent = 1; __mock.st.uncertain = true; return true`);
  check("The Resume card shows over Advanced mode", await waitFor(`return document.getElementById("resume").checkVisibility()`, 3000));
  await ev(`__mock.st.uncertain = false; return true`);
  check("A Resume card that closes by itself gives the page back", (await waitFor(`return !document.getElementById("resume").checkVisibility()`, 3000)) && (await inert()) === "false,false", await inert());

  // --- The badge, the one control, the driving line and the Hearing row ---
  const badge = () => ev(`const b = document.getElementById("status-badge"); return b.textContent + " | " + b.className + " | " + b.dataset.state`);
  const face = () => ev(`const b = document.getElementById("listen-btn"), f = [...b.querySelectorAll(".face")].filter((e) => e.checkVisibility({ visibilityProperty: true })); return f.map((e) => e.textContent.trim()).join(" + ") + " | " + (b.getAttribute("aria-keyshortcuts") || "none")`);
  const box = () => ev(`const r = document.getElementById("listen-btn").getBoundingClientRect(); return [r.left, r.top, r.width, r.height].map((n) => Math.round(n * 10) / 10).join(" ")`);
  const css = (id, prop) => ev(`return getComputedStyle(document.getElementById(${JSON.stringify(id)})).${prop}`);
  const heard = () => ev(`return document.getElementById("heard-text").textContent`);
  const driving = () => ev(`const e = document.getElementById("drive-line"); return e.checkVisibility() ? e.textContent : ""`);
  const badgeIs = async (state, want) => check(`The badge, ${state}`, await waitFor(`const b = document.getElementById("status-badge"); return b.textContent + " | " + b.className + " | " + b.dataset.state === ${JSON.stringify(want)}`, 2500), await badge());
  const NO_VOICE = "No audio source detected yet";
  await fresh();
  await ev(`__mock.st.heardVoice = false; return true`);
  await badgeIs("Off", "Off | status-badge ready | ready");
  check("Off, the control says Let voxxa change slides", (await face()) === "Let voxxa change slides | none", await face());
  check("Off on a fresh start, the Hearing row says no voice yet", await waitFor(`return document.getElementById("heard-text").textContent === ${JSON.stringify(NO_VOICE)}`, 2500), await heard());
  const offBox = await box();
  await start();
  await badgeIs("Listening", "Listening | status-badge listening | listening");
  check("A session with no voice yet keeps saying so", (await heard()) === NO_VOICE, await heard());
  check("Listening, the control is a red STOP with F20 once", (await face()) === "\u25a0 STOP F20 | F20" && (await css("listen-btn", "backgroundColor")) === "rgb(239, 68, 68)" && (await css("listen-btn", "color")) === "rgb(255, 255, 255)", `${await face()} ${await css("listen-btn", "backgroundColor")}`);
  const boxes = { Off: offBox, Listening: await box() };
  await ev(`__mock.st.heardVoice = true; __mock.goto(1); __mock.hear(0.1, "alpha bravo"); return true`);
  check("A state change shows at once, not at the next poll", (await badge()).startsWith("Following | "), await badge());
  await sleep(1200);
  check("Once a voice is heard, the row shows the words and the poll leaves them", (await heard()) === "alpha bravo", await heard());
  boxes.Following = await box();
  // flags.js reads a write of the badge's class as "the backend answered": the poll must not write what has not changed.
  await ev(`window.__writes = 0; new MutationObserver((r) => { window.__writes += r.length; }).observe(document.getElementById("status-badge"), { attributes: true, childList: true, characterData: true, subtree: true }); return true`);
  await sleep(2300);
  check("Two polls with nothing new write nothing to the badge", (await ev(`return window.__writes`)) === 0, String(await ev(`return window.__writes`)));
  await ev(`__mock.machine("blank_hold", true); return true`);
  await badgeIs("talking, not a song", "Holding (interpreting signal) | status-badge hold | listening");
  boxes["Holding (interpreting signal)"] = await box();
  await ev(`__mock.machine("inter_verse_silence", false); return true`);
  await badgeIs("silence between verses", "Holding (no signal) | status-badge hold | listening");
  boxes["Holding (no signal)"] = await box();
  await ev(`__mock.machine("singing", false); __mock.st.holdReason = 5; __mock.watchdog(1, 5); return true`);
  await badgeIs("the watchdog's hold on a slow PC", "Holding (interpreting signal) | status-badge hold | listening");
  await ev(`__mock.st.holdReason = 0; __mock.watchdog(0); return true`);
  await badgeIs("following again", "Following | status-badge listening | listening");
  check("No driving line while voxxa follows", (await driving()) === "", await driving());
  const follows = await calls("follow");
  await click("#listen-btn");
  await badgeIs("Manual", "Manual: you're driving | status-badge hold | manual");
  check("STOP is one follow call, then the control says Let voxxa change slides again", (await calls("follow")) === follows + 1 && (await face()) === "Let voxxa change slides | none", await face());
  boxes.Manual = await box();
  check("The driving line is the Manual sentence, right under the control rows", (await driving()) === HOLD.stopped().slice(1, 3).join(". ") && await ev(`const e = document.getElementById("drive-line"); return e.previousElementSibling === document.getElementById("help-btn").parentElement`), await driving());
  check("The driving line is plain text, not a live region", await ev(`const e = document.getElementById("drive-line"); return e.tagName === "P" && !e.closest("[role=status], [role=alert], [aria-live]") && !e.hasAttribute("role")`));
  check("The control has one size and one place in every state", new Set(Object.values(boxes)).size === 1, JSON.stringify(boxes));
  await ev(`__mock.hear(0.1, "charlie delta"); return true`);
  check("Manual still shows what voxxa hears", (await heard()) === "charlie delta", await heard());
  await sleep(1100); // a press within a second of the flip to Manual was meant for STOP
  await click("#listen-btn");
  await badgeIs("re-armed from Manual", "Following | status-badge listening | listening");
  check("The driving line goes when voxxa takes over", (await driving()) === "", await driving());
  await ev(`__mock.micLost(); return true`);
  await badgeIs("the mic lost", "Off | status-badge ready | ready");
  await ev(`__mock.st.heardVoice = false; return true`);
  await start();
  check("The next session starts at no voice yet", await waitFor(`return document.getElementById("heard-text").textContent === ${JSON.stringify(NO_VOICE)}`, 2500), await heard());

  // --- The first screen holds still and shows everything it carries ---
  const fold = () => ev(`const r = (q) => document.querySelector(q).getBoundingClientRect(), t = document.getElementById("heard-text"), sec = r("#section-home");
    const rows = ["#listen-btn", "#prev-btn", "#next-btn", "#blank-btn", "#stage-btn", "#help-btn"].map((q) => Math.round(r(q).bottom));
    return { top: Math.round(r("#listen-btn").top * 10) / 10, lowest: Math.max(...rows), sectionBottom: Math.round(sec.bottom),
      heardWhole: t.getBoundingClientRect().height >= 17 && r(".heard-section").height >= t.getBoundingClientRect().height + 8,
      now: Math.round(r("#current-slide-text").height), next: Math.round(r("#next-slide-text").height) }`);
  const DETECT = [["Placeholder song 1", 0.61], ["Placeholder song 2", 0.27], ["Placeholder song 3", 0.12]].map(([song_title, probability]) => ({ song_title, probability }));
  for (const [w, h] of [[420, 600], [420, 800], [640, 900]]) {
    await metrics(w, h, 1);
    await fresh();
    await sleep(200);
    const seen = { Off: await fold() };
    await start();
    await ev(`__mock.goto(0); return true`);
    await sleep(150);
    seen.Following = await fold();
    await ev(`__mock.goto(1); return true`); // the long slide is next
    await sleep(150);
    seen["a long next slide"] = await fold();
    await ev(`__mock.goto(2); return true`); // the long slide is on screen
    await sleep(150);
    seen["a long current slide"] = await fold();
    await ev(`__mock.goto(5); return true`); // song 2, whose title is longer than the row
    await sleep(150);
    seen["a long title"] = await fold();
    await ev(`__mock.machine("blank_hold", true); return true`);
    seen.Holding = await fold();
    await ev(`__mock.emit("song-detection", { rows: ${JSON.stringify(DETECT)} }); return true`);
    seen["three candidates"] = await fold();
    const cut = await ev(`const d = document.getElementById("detect-section"); return { rows: d.querySelectorAll(".detect-row").length, height: Math.round(d.getBoundingClientRect().height), content: d.scrollHeight }`);
    check(`The Detection box shows its three rows whole at ${w} x ${h}`, cut.rows === 3 && cut.content <= cut.height && cut.height > 60, JSON.stringify(cut));
    await click("#listen-btn");
    await waitFor(`return document.getElementById("drive-line").checkVisibility()`, 2500);
    seen.Manual = await fold();
    check(`The control stays put from Off to Manual at ${w} x ${h}`, new Set(Object.values(seen).map((f) => f.top)).size === 1, JSON.stringify(Object.fromEntries(Object.entries(seen).map(([k, f]) => [k, f.top]))));
    check(`Both control rows are in the window in every state at ${w} x ${h}`, Object.values(seen).every((f) => f.lowest <= f.sectionBottom), JSON.stringify(seen.Following));
    check(`The Hearing row is whole in every state at ${w} x ${h}`, Object.values(seen).every((f) => f.heardWhole));
    check(`Two lines of the current slide and one of the next at ${w} x ${h}, at least`, Object.values(seen).every((f) => f.now >= 54 && f.next >= 24), JSON.stringify(seen["a long next slide"]));
    // The pill a chip paints is its ::before: 44 px to press, less to look at, clear of the title above and the card below.
    const chips = await ev(`const r = (q) => document.querySelector(q).getBoundingClientRect(), title = r("#song-title"), card = r("#current-slide"), strip = r("#song-strip");
      return { stripClear: card.top - strip.bottom >= 0, chips: [...document.querySelectorAll(".song-chip")].map((c) => { const b = c.getBoundingClientRect(), p = getComputedStyle(c, "::before"), top = b.top + parseFloat(p.top), bottom = b.bottom - parseFloat(p.bottom); return b.height >= 44 && top >= title.bottom && bottom <= card.top; }) }`);
    check(`The song chips cover neither the title nor the card at ${w} x ${h}`, chips.stripClear && chips.chips.length === 3 && chips.chips.every(Boolean), JSON.stringify(chips));
    await ev(`__mock.hear(0.15); return true`);
    const meter = await ev(`return { meter: Math.round(document.getElementById("mic-meter").getBoundingClientRect().width), fill: Math.round(document.getElementById("mic-meter-fill").getBoundingClientRect().width) }`);
    check(`The level meter can be seen at ${w} x ${h}`, meter.meter >= 48 && meter.fill >= 20, JSON.stringify(meter));
    if (h === 600) {
      // Editing (a double-click) opens the whole slide, not the one line the card has room for.
      await ev(`__mock.st.following = 2; __mock.goto(1); document.getElementById("next-slide-text").dispatchEvent(new MouseEvent("dblclick", { bubbles: true })); return true`);
      const edit = await ev(`const e = document.getElementById("next-slide-text"); return { editing: e.isContentEditable, height: Math.round(e.getBoundingClientRect().height) }`);
      check("A double-click on the next slide opens all of it to edit", edit.editing && edit.height >= 100, JSON.stringify(edit));
    }
    if (h === 800) check("A taller window shows more of both slides", seen.Off.now >= 108 && seen.Off.next >= 48, JSON.stringify(seen.Off));
  }
  await metrics(420, 600, 1);

  // --- The header's two links, and Make a help file from Settings ---
  await fresh();
  check("The header's links are Set-up and Simple mode", (await ev(`return [...document.querySelectorAll("#app .header button")].map((b) => b.textContent.trim()).join(" | ")`)) === "Set-up | Simple mode");
  await click('.tab[data-tab="settings"]');
  await press("settings-help");
  check("Make a help file opens from Settings, both pages inert", (await waitFor(`return document.getElementById("help").checkVisibility()`, 2000)) && (await inert()) === "true,true", await inert());
  const helpOut = await tabsStayIn("help", 6);
  check("Tab stays in the review", helpOut.length === 0, helpOut.join(" > "));
  await key("Escape", "Escape", 27);
  check("Escape closes it and gives focus back to the Settings button", !(await on("help")) && (await inert()) === "false,false" && (await focused()) === "settings-help", `${await inert()} ${await focused()}`);
  check("The button says what it does before it is pressed", await ev(`const b = document.getElementById("settings-help"); return b.textContent === "Make a help file" && b.nextElementSibling.textContent === "Shows every file first, then saves them to your Desktop for your tech lead. Nothing is sent." && b.getBoundingClientRect().height >= 44`));

  // --- The keys: a chip on what each one presses, and one list ---
  await fresh({ set: false });
  check("The Keys list shows with no songs loaded, after the loader", await ev(`const k = document.getElementById("keys"); return k.checkVisibility() && document.getElementById("setlist-loader").checkVisibility() && k.getBoundingClientRect().top >= document.getElementById("setlist-loader").getBoundingClientRect().bottom`));
  await fresh();
  const chips = await ev(`return Object.fromEntries(["prev-btn", "next-btn", "blank-btn", "stage-btn"].map((id) => { const b = document.getElementById(id), k = b.querySelector("kbd"); return [id, [k ? k.textContent : "none", k ? k.getAttribute("aria-hidden") : "none", b.getAttribute("aria-keyshortcuts") || "none", k ? k.getBoundingClientRect().bottom <= b.getBoundingClientRect().bottom : false].join(" | ")]; }))`);
  check("Each control carries its key, for the eye and for a screen reader", JSON.stringify(chips) === JSON.stringify({ "prev-btn": "F14 \u2190 | true | F14 ArrowLeft P | true", "next-btn": "F13 \u2192 | true | F13 ArrowRight N | true", "blank-btn": "B | true | B . | true", "stage-btn": "S | true | S | true" }), JSON.stringify(chips));
  const list = await ev(`return [...document.querySelectorAll("#keys dt")].map((dt) => [dt.textContent, [...dt.nextElementSibling.querySelectorAll("span")].map((e) => [[...e.querySelectorAll("kbd")].map((k) => k.textContent), e.lastChild.textContent.trim()])])`);
  check("The list has the window's keys, the pedal's and the Stream Deck's actions", JSON.stringify(list.map(([name, items]) => [name, items.length])) === JSON.stringify([["This window", 5], ["Pedal, while voxxa is on", 3], ["Stream Deck (through voxxa)", 4]]), JSON.stringify(list));
  check("No F15 and no Space", !/F15|Space/.test(JSON.stringify(list)));
  // Every key the list names does what the list says, and the ? toast names the same ones.
  await start();
  await ev(`__mock.goto(1); return true`);
  const CALL = { "Previous slide": "step_manual", "Next slide": "step_manual", "Blank output": "blank_manual", "Toggle Stage Display": "toggle_stage_display" };
  const KEY = { "\u2190": ["ArrowLeft", "ArrowLeft", 37], "\u2192": ["ArrowRight", "ArrowRight", 39], ".": [".", "Period", 190], "?": ["?", "Slash", 191] };
  const dead = [], noCall = [];
  for (const [keys, does] of list[0][1]) for (const k of keys) {
    if (!CALL[does]) { noCall.push(k); continue; }
    const before = await calls(CALL[does]);
    await ev(`document.activeElement?.blur(); return true`);
    const [name, code, vk] = KEY[k] || [k.toLowerCase(), `Key${k}`, k.charCodeAt(0)];
    await key(name, code, vk, name.length === 1 ? name : undefined);
    if ((await calls(CALL[does])) !== before + 1) dead.push(k);
  }
  check("Every key the list names works (? alone calls nothing)", dead.length === 0 && noCall.join() === "?", `${dead.join(" ")} | ${noCall.join(" ")}`);
  await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); document.activeElement?.blur(); return true`);
  await key("?", "Slash", 191, "?");
  const toast = await ev(`return document.querySelector(".toast")?.textContent || ""`);
  check("The ? toast names the same keys", list[0][1].every(([keys, does]) => toast.includes(`${keys.join(" / ")} \u2014 ${does}`)), toast);
  const [starts, stops, slide] = [await calls("start_listening"), await calls("stop_listening"), await ev(`return __mock.st.current`)];
  await click("#s-simple");
  await click("#s-advanced");
  check("A visit to Simple mode and back leaves the session and the slide alone", (await calls("start_listening")) === starts && (await calls("stop_listening")) === stops && (await ev(`return __mock.st.current`)) === slide && (await ev(`return __mock.st.running`)));
  await ev(`__mock.st.running = false; return true`);
  await load();
  check("The next launch opens on Simple mode", (await on("simple")) && !(await on("app")));

  // --- The console and Turn off voxxa ---
  const out35 = () => ev(`return [...document.querySelectorAll("#console-out > *")].map((e) => (e.className ? "!" : "") + e.textContent)`);
  const logged = () => ev(`return __mock.calls.filter((c) => c.cmd === "log_console").map((c) => [c.args.verb, c.args.args, c.args.outcome].join(","))`);
  const type = async (line) => { await ev(`document.getElementById("console-in").focus(); return true`); await send("Input.insertText", { text: line }); await key("Enter", "Enter", 13, "\r"); };
  // One line typed and answered: what it printed, and the one log line it wrote.
  const run = async (line, ms = 3000) => {
    const [seen, before] = [(await out35()).length, (await logged()).length];
    await type(line);
    await waitFor(`return __mock.calls.filter((c) => c.cmd === "log_console").length > ${before} && !document.getElementById("console-in").readOnly`, ms);
    return { printed: (await out35()).slice(seen), log: (await logged()).slice(before) };
  };
  const says = async (what, line, printed, log) => { const r = await run(line); check(`${what}`, JSON.stringify(r) === JSON.stringify({ printed: [`> ${line.trim()}`, ...printed], log: [log] }), JSON.stringify(r)); };
  await fresh();
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show", host: "127.0.0.1", port: 5506 })); return true`);
  check("The console opens with one line of help", JSON.stringify(await out35()) === JSON.stringify(["Type help for the list of commands."]), JSON.stringify(await out35()));
  check("Its order on the page is the keys, the console, then Turn off, which rests while off", await ev(`const y = (id) => document.getElementById(id).getBoundingClientRect().top; return y("keys") < y("console-out") && y("console-out") < y("console-in") && y("console-in") < y("adv-off") && document.getElementById("adv-off").disabled`));
  const helped = await run("help");
  check("Help prints its eight lines", helped.printed.length === 9 && helped.log.join() === "help,,0", JSON.stringify(helped));
  await says("an unknown line is refused and its words are not logged", "blank everything", ["Unknown command. Type help for the list."], "unknown,,1");
  await says("an input that is not listed is refused", "audio 1", ["That input is not in the list. Type audio to see them."], "audio,1,1");
  const devices = await ev(`return __mock.st.devices`);
  await says("audio lists the inputs", "audio", devices.map((d, i) => `${i + 1}  ${d}`), "audio,,0");
  await says("audio 2 selects the second and keeps it", "AUDIO 2", [`Selected ${devices[1]}. It takes effect the next time voxxa starts listening.`], "audio,2,0");
  check("The choice is saved and the backend has it", (await ev(`return JSON.parse(localStorage.getItem("voxxa.audioDevice")) + "|" + __mock.st.device`)) === `${devices[1]}|${devices[1]}`, await ev(`return localStorage.getItem("voxxa.audioDevice") + "|" + __mock.st.device`));
  await says("reconnect connects the saved app", "reconnect", ["Connected to FreeShow."], "reconnect,,0");
  await says("status, one fact a line", "status", ["State: Off", "No song caught yet, 12 slides loaded", "App: FreeShow, connected", `Audio: ${devices[1]}`, "Model: loaded", "Stream Deck API: off"], "status,,0");
  await says("off while off", "off", ["voxxa is already off."], "off,,1");
  // Reset gives the window the set it read again.
  await ev(`__mock.st.songs = __mock.st.songs.slice(0, 2); return true`);
  await says("reset", "reset", ["Reset. Press “Let voxxa change slides” when you're ready."], "reset,,0");
  check("After reset the window shows the set it read", await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 2`, 2000));
  // A failure prints the backend's sentence in red; a wait shows Working after 300 ms and moves nothing.
  await ev(`__mock.st.connectError = "FreeShow didn't answer."; return true`);
  const failed = await run("reconnect");
  check("A failure is one red line and outcome 2", JSON.stringify(failed) === JSON.stringify({ printed: ["> reconnect", "!Error: FreeShow didn't answer."], log: ["reconnect,,2"] }), JSON.stringify(failed));
  await ev(`__mock.st.connectError = null; __mock.st.connectDelay = 900; return true`);
  const place = () => ev(`return Math.round(document.getElementById("console-in").getBoundingClientRect().top)`);
  const restAt = await place();
  await type("reconnect");
  await sleep(100);
  const early = await on("console-mark");
  await sleep(450);
  check("A slow command shows Working after 300 ms, and the input does not move", !early && (await on("console-mark")) && (await place()) === restAt, `${early} ${await on("console-mark")}`);
  // Typing is not pressing: not while a command runs, not after.
  const PRESSES = ["blank_manual", "step_manual", "toggle_stage_display", "follow", "start_listening"];
  const pressed = async () => { let n = 0; for (const c of PRESSES) n += await calls(c); return n; };
  const pressesBefore = await pressed();
  for (const [k, code, vk] of [["b", "KeyB", 66], ["n", "KeyN", 78], ["p", "KeyP", 80], ["s", "KeyS", 83], [".", "Period", 190], [" ", "Space", 32]]) await key(k, code, vk, k);
  await waitFor(`return !document.getElementById("console-in").readOnly`, 3000);
  check("Letters typed while a command runs press nothing, and focus stays in the console", (await pressed()) === pressesBefore && (await focused()) === "console-in", `${(await pressed()) - pressesBefore} ${await focused()}`);
  check("Working goes when the answer comes", !(await on("console-mark")));
  for (const [k, code, vk] of [["b", "KeyB", 66], ["n", "KeyN", 78], ["p", "KeyP", 80], ["s", "KeyS", 83], [".", "Period", 190], [" ", "Space", 32]]) await key(k, code, vk, k);
  check("The same letters at rest are text", (await pressed()) === pressesBefore && (await ev(`return document.getElementById("console-in").value`)).endsWith("bnps. "), await ev(`return document.getElementById("console-in").value`));
  await ev(`document.getElementById("console-in").value = ""; __mock.st.connectDelay = 0; return true`);
  await key("ArrowUp", "ArrowUp", 38);
  check("The up arrow brings the last line back", (await ev(`return document.getElementById("console-in").value`)) === "reconnect");
  await ev(`document.getElementById("console-in").value = ""; return true`);
  // Following: nothing changes the app or the session from here. The status counts slides as people do.
  await start();
  await ev(`__mock.goto(2); __mock.hear(0.1, "placeholder heard words"); return true`);
  const [connects, ends] = [await calls("connect_presenter"), await calls("stop_listening")];
  await says("reset is refused while voxxa follows", "reset", ["voxxa is following. Press STOP first."], "reset,,1");
  await says("reconnect is refused while voxxa follows", "reconnect", ["voxxa is following. Press STOP first."], "reconnect,,1");
  check("Neither refusal reached the backend", (await calls("connect_presenter")) === connects && (await calls("stop_listening")) === ends);
  const live = await run("status");
  check("Status counts slides from 1 and prints nothing heard", live.printed.includes("State: Following") && live.printed.includes("Slide 3 of 8") && !JSON.stringify(live).includes("heard words"), JSON.stringify(live.printed));
  // Off asks after recent singing: Keep makes no call, Turn off makes one; one log line each way.
  await type("off");
  check("Off asks after recent singing", await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 2000));
  check("The question's first button is Keep voxxa on, focused", (await ev(`return document.getElementById("off-keep").textContent`)) === "Keep voxxa on" && (await focused()) === "off-keep", await focused());
  let was = (await logged()).length;
  await click("#off-keep");
  await waitFor(`return !document.getElementById("console-in").readOnly`, 2000);
  check("Keep voxxa on ends nothing and logs once", (await calls("stop_listening")) === ends && (await logged()).slice(was).join(" ") === "off,,1" && (await out35()).at(-1) === "Kept on." && (await focused()) === "console-in", `${(await logged()).slice(was).join(" ")} ${await focused()}`);
  was = (await logged()).length;
  await type("off");
  await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 2000);
  await click("#off-go");
  await waitFor(`return !document.getElementById("console-in").readOnly`, 2000);
  check("Turn off ends the session once and logs once", (await calls("stop_listening")) === ends + 1 && (await logged()).slice(was).join(" ") === "off,,0" && (await out35()).at(-1) === "Off. Press “Let voxxa change slides” to start again.", (await out35()).at(-1));
  await badgeIs("after off", "Off | status-badge ready | ready");
  // The button: the same question, the same one call.
  await start();
  await ev(`__mock.goto(1); return true`);
  const end2 = await calls("stop_listening");
  check("The button wakes with the session", !(await ev(`return document.getElementById("adv-off").disabled`)));
  await click("#adv-off");
  await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 2000);
  await click("#off-keep");
  check("The button's Keep voxxa on ends nothing", (await calls("stop_listening")) === end2 && (await ev(`return __mock.st.running`)));
  await ev(`__mock.st.stopError = "The session didn't end."; return true`);
  await click("#adv-off");
  await click("#off-go");
  check("An Off that fails says so and voxxa still reads on", (await waitFor(`return [...document.querySelectorAll(".toast-error")].some((t) => /didn't end/.test(t.textContent))`, 2000)) && (await badge()).startsWith("Following"), await badge());
  await ev(`__mock.st.stopError = null; return true`);
  await click("#adv-off");
  await click("#off-go");
  check("The button's Turn off ends the session", (await waitFor(`return !__mock.st.running`, 2000)) && (await calls("stop_listening")) === end2 + 2 && await ev(`return document.getElementById("adv-off").disabled`));
  // The tray never asks: nobody may be looking at the window. It closes an open check, too.
  await start();
  await ev(`__mock.goto(1); document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
  await waitFor(`return document.getElementById("health").checkVisibility()`, 2000);
  const end3 = await calls("stop_listening");
  await ev(`__mock.emit("tray-turn-off", null); return true`);
  check("The tray turns voxxa off at once: one call, no question, the check closed", (await waitFor(`return !__mock.st.running`, 2000)) && (await calls("stop_listening")) === end3 + 1 && !(await on("off-confirm")) && !(await on("health")));
  await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.emit("tray-turn-off", null); return true`);
  await sleep(200);
  check("The tray while off: one call, for a start on its way, and nothing is said", (await calls("stop_listening")) === end3 + 2 && !(await ev(`return __mock.st.running || document.querySelectorAll(".toast:not(.fading)").length`)));
  // A session the Stream Deck started counts at once: the console asks the backend, never the last poll (up to a second old).
  await run("clear");
  await ev(`__mock.st.running = true; __mock.st.following = 0; return true`);
  await says("reset is refused in the second before the window's next poll", "reset", ["voxxa is following. Press STOP first."], "reset,,1");
  await ev(`__mock.st.running = false; return true`);
  await sleep(1200);
  // The question goes with the session, and answers the console that asked it.
  await start();
  await ev(`__mock.goto(1); return true`);
  await type("off");
  await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 2000);
  // Asked again while it is open, the first asker hears no, so the console is never left waiting on it.
  await ev(`document.querySelector('.s-switch [data-mode="off"]').click(); return true`);
  check("A second Off question answers the first one no", (await waitFor(`return !document.getElementById("console-in").readOnly`, 1500)) && (await out35()).at(-1) === "Kept on.", (await out35()).at(-1));
  await click("#off-keep");
  await type("off");
  await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 2000);
  await ev(`__mock.emit("tray-turn-off", null); return true`);
  check("The tray's Off closes the question, and the console is free again", (await waitFor(`return !document.getElementById("off-confirm").checkVisibility() && !document.getElementById("console-in").readOnly`, 3000)) && (await out35()).at(-1) === "voxxa is already off.", (await out35()).at(-1));
  // The red of a failure reads on the box in both looks (WCAG 1.4.3), and each Settings note sits with its own button.
  await ev(`__mock.st.connectError = "FreeShow didn't answer."; return true`);
  await run("reconnect");
  await ev(`__mock.st.connectError = null; return true`);
  const ratio = () => ev(`const lum = (c) => { const x = document.createElement("canvas").getContext("2d"); x.fillStyle = c; x.fillRect(0, 0, 1, 1); const [r, g, b] = [...x.getImageData(0, 0, 1, 1).data].map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
    const [a, b] = [lum(getComputedStyle(document.querySelector(".console-err")).color), lum(getComputedStyle(document.getElementById("console-out")).backgroundColor)].sort((p, q) => q - p); return (a + 0.05) / (b + 0.05)`);
  const dark = await ratio();
  await ev(`document.documentElement.dataset.theme = "day"; return true`);
  const day = await ratio();
  await ev(`delete document.documentElement.dataset.theme; return true`);
  check("A failure's red reads at 4.5:1 on the console, dark and Day", dark >= 4.5 && day >= 4.5, `${dark.toFixed(2)} ${day.toFixed(2)}`);
  await click('.tab[data-tab="settings"]');
  const gaps = await ev(`const r = (id) => document.getElementById(id).getBoundingClientRect(), n = document.getElementById("settings-help").nextElementSibling.getBoundingClientRect(); return [n.top - r("settings-help").bottom, r("diag-btn").top - n.bottom].map(Math.round)`);
  check("In Settings, Make a help file's note sits nearer its own button than the next one", gaps[1] >= 12 && gaps[1] >= 2 * gaps[0], JSON.stringify(gaps));
  await click('.tab[data-tab="home"]');
  for (let i = 0; i < 9; i++) await run("help");
  const kept = await ev(`const o = document.getElementById("console-out"); return { lines: o.childElementCount, atEnd: o.scrollHeight - o.scrollTop - o.clientHeight < 2, height: Math.round(o.getBoundingClientRect().height) }`);
  check("The output keeps its last 50 lines, five in view, the newest showing", kept.lines === 50 && kept.atEnd && kept.height <= 130, JSON.stringify(kept));
  const cleared = await run("clear");
  check("Clear empties it and logs once", JSON.stringify(await out35()) === JSON.stringify(["Type help for the list of commands."]) && cleared.log.join() === "clear,,0", JSON.stringify(await out35()));
  await click("#s-simple");
  check("Simple mode has no Turn off and no console", !(await on("adv-off")) && !(await on("console-in")));

  // --- STOP and Off win: what the control says is what a press does, and an Off ends a start
  // that is still on its way ---
  const now = async () => ({ follow: await calls("follow"), check: await calls("check_ready"), start: await calls("start_listening"), stop: await calls("stop_listening") });
  const since = async (a) => { const b = await now(); return Object.keys(a).map((k) => `${k} ${b[k] - a[k]}`).join(", "); };
  const hit = (id) => ev(`document.getElementById(${JSON.stringify(id)}).click(); return true`);
  const state = () => ev(`return (__mock.st.running ? "on " : "off ") + (__mock.st.following || 0)`);
  await fresh();
  check("the song line names the song the set starts with", (await ev(`return document.getElementById("song-title").textContent`)) === "3 songs \u00b7 starting Placeholder song 1", await ev(`return document.getElementById("song-title").textContent`));
  await start();
  await ev(`__mock.goto(1); return true`);
  await sleep(1200);
  let a = await now();
  await hit("listen-btn");
  await sleep(200);
  await hit("listen-btn");
  await sleep(700);
  check("a second press 200 ms after STOP re-arms nothing", (await since(a)) === "follow 1, check 0, start 0, stop 0" && (await state()) === "on 2", `${await since(a)} ${await state()}`);
  await sleep(500);
  await hit("listen-btn");
  check("a press a second later is a start", await waitFor(`return __mock.st.following === 0`, 3000), await state());
  await sleep(1200);
  // A move by hand: voxxa is in Manual already, and the control still says STOP until the window's next poll.
  a = await now();
  await ev(`__mock.st.following = 2; document.getElementById("listen-btn").click(); return true`);
  await sleep(700);
  check("a press on the word STOP is STOP, also when voxxa is in Manual already", (await since(a)) === "follow 1, check 0, start 0, stop 0" && (await state()) === "on 2", `${await since(a)} ${await state()}`);
  await sleep(1100);
  await hit("listen-btn");
  await waitFor(`return __mock.st.following === 0`, 3000);
  await sleep(1200);
  await ev(`__mock.st.statusDelay = 900; return true`);
  a = await now();
  await hit("listen-btn");
  await sleep(100);
  check("STOP goes out at once, not after the status answers", (await since(a)) === "follow 1, check 0, start 0, stop 0", await since(a));
  await ev(`__mock.st.statusDelay = 0; return true`);
  await sleep(2200);
  // Off while a start's check still runs in Manual: from the tray, then with a check that ends Not ready.
  for (const [what, ready] of [["Ready", true], ["Not ready", false]]) {
    await fresh();
    await start();
    await ev(`__mock.st.following = 2; return true`);
    await sleep(2300);
    await ev(`__mock.st.health.delay = 900; __mock.st.health.result.can_start = ${ready}; return true`);
    a = await now();
    await hit("listen-btn");
    await sleep(300);
    await ev(`__mock.emit("tray-turn-off", null); return true`);
    await sleep(1800);
    check(`Off during the check stays off when it comes back ${what}, and no page opens`, (await state()).startsWith("off") && /start 0, stop 1$/.test(await since(a)) && !(await on("health")), `${await state()} ${await since(a)} ${await on("health")}`);
    await ev(`__mock.st.health.delay = 50; return true`);
  }
  // The same Off a moment later, while the re-arm itself is on its way: it is refused, and no page opens on that refusal.
  await fresh();
  await start();
  await ev(`__mock.st.following = 2; return true`);
  await sleep(2300);
  await ev(`__mock.st.startDelay = 1200; return true`);
  await hit("listen-btn");
  await waitFor(`return document.body.dataset.rearm && __mock.calls.at(-1).cmd !== "check_ready"`, 1000);
  await sleep(400);
  await ev(`__mock.emit("tray-turn-off", null); return true`);
  await sleep(2400);
  check("Off during the re-arm ends in Off, with no page and no error", (await state()).startsWith("off") && !(await on("health")) && (await ev(`return document.querySelectorAll(".toast-error").length`)) === 0, `${await state()} ${await on("health")}`);
  // Off while the start itself loads: the tray, the console, then the switch on Simple mode.
  const slowStart = async (from) => {
    await fresh({ advanced: from !== "simple" });
    await ev(`__mock.st.startDelay = ${from === "simple" ? 4200 : 1500}; return true`);
    if (from === "simple") await ev(`document.querySelector('.s-switch [data-mode="songs"]').click(); return true`); else await hit("listen-btn");
    await checkOpen();
    await hit("h-start");
    await sleep(300);
  };
  const wentOff = async (what, ms) => {
    await sleep(ms);
    const said = await ev(`return [...document.querySelectorAll(".toast")].filter((t) => t.matches(".toast-error") || t.textContent.includes("“STOP”")).map((t) => t.textContent).join(" | ")`);
    check(`Off from ${what} while a start loads ends in Off, with no error and no word of a STOP`, (await state()).startsWith("off") && said === "", `${await state()} ${said}`);
  };
  await slowStart("tray");
  await ev(`__mock.emit("tray-turn-off", null); return true`);
  await wentOff("the tray", 2200);
  await slowStart("console");
  await type("off");
  await wentOff("the console", 2200);
  check("the console says Off, not already off", (await out35()).at(-1) === "Off. Press “Let voxxa change slides” to start again.", (await out35()).at(-1));
  await slowStart("simple");
  await ev(`document.querySelector('.s-switch [data-mode="off"]').click(); return true`);
  await wentOff("Simple mode", 6000);
  // The words just heard stay when the state changes before the next poll.
  await fresh();
  await ev(`__mock.st.heardVoice = false; return true`);
  await start();
  await sleep(1200);
  await ev(`__mock.st.heardVoice = true; __mock.hear(0.1, "echo foxtrot"); __mock.machine("singing", false); return true`);
  check("a state change leaves the words just heard", (await heard()) === "echo foxtrot", await heard());
  // Keys stay out of a page that a card covers; the pedal and F20 are the backend's and keep working.
  await ev(`__mock.goto(1); return true`);
  await type("off");
  await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 2000);
  const covered = await pressed();
  for (const [k, code, vk] of [["b", "KeyB", 66], ["n", "KeyN", 78], ["s", "KeyS", 83], ["ArrowRight", "ArrowRight", 39]]) await key(k, code, vk, k.length === 1 ? k : undefined);
  check("a key pressed under the Off question moves and blanks nothing", (await pressed()) === covered, String((await pressed()) - covered));
  await click("#off-keep");
  await press("adv-off");
  await waitFor(`return document.getElementById("off-confirm").checkVisibility()`, 2000);
  await press("off-go");
  await waitFor(`return document.getElementById("adv-off").disabled`, 2000);
  await sleep(100);
  check("after Turn off by keyboard, focus is on the big button", (await focused()) === "listen-btn", await focused());
  // Reset ends the session first: when FreeShow then refuses, the console says both.
  await start();
  await click("#listen-btn");
  await waitFor(`return document.getElementById("drive-line").checkVisibility()`, 2500);
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show", host: "127.0.0.1", port: 5506 })); __mock.st.refreshError = "FreeShow isn't answering, so I kept the set as it was."; return true`);
  await says("a reset that ends the session and cannot read the set says both", "reset", ["!Error: FreeShow isn't answering, so I kept the set as it was.", "Off. Press “Let voxxa change slides” to start again."], "reset,,2");

  // --- The same rules where two of them meet ---
  const errors = () => ev(`return [...document.querySelectorAll(".toast-error")].map((t) => t.textContent).join(" | ")`);
  const manual = async () => { await start(); await ev(`__mock.st.following = 2; return true`); await sleep(2300); };
  await fresh();
  await manual();
  await ev(`Object.assign(__mock.st, { startDelay: 600, followDelay: 900 }); return true`);
  await hit("listen-btn");
  await sleep(300);
  await ev(`__mock.emit("tray-turn-off", null); return true`);
  await sleep(2200);
  check("Off still ends the session when the start answers before STOP does", (await state()).startsWith("off") && !(await errors()), `${await state()} ${await errors()}`);
  await fresh();
  await start();
  await sleep(1200);
  await ev(`__mock.st.statusDelay = 1500; return true`);
  a = await now();
  await ev(`__mock.emit("tray-stop", null); return true`);
  await sleep(150);
  check("The tray's STOP goes out at once too", (await since(a)) === "follow 1, check 0, start 0, stop 0", await since(a));
  check("And the control and the badge say so at once", (await face()).startsWith("Let voxxa change slides") && (await badge()).startsWith("Manual"), `${await face()} ${await badge()}`);
  await sleep(1600);
  await hit("listen-btn");
  await waitFor(`return __mock.st.following === 0`, 4000);
  await sleep(150);
  check("After a re-arm the control is STOP before the status answers", (await face()).startsWith("\u25a0 STOP"), await face());
  await ev(`__mock.st.statusDelay = 0; return true`);
  await sleep(1800);
  a = await now();
  await ev(`document.getElementById("listen-btn").focus(); return true`);
  const enter = { type: "keyDown", key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, nativeVirtualKeyCode: 13, text: "\r" };
  await send("Input.dispatchKeyEvent", enter);
  for (let i = 0; i < 20; i++) { await sleep(100); await send("Input.dispatchKeyEvent", { ...enter, autoRepeat: true }); }
  await send("Input.dispatchKeyEvent", { ...enter, type: "keyUp", text: undefined });
  await sleep(600);
  check("A held Enter is one press: STOP, and never the re-arm after it", (await since(a)) === "follow 1, check 0, start 0, stop 0" && (await state()) === "on 2", `${await since(a)} ${await state()}`);
  // A start from Off that takes long: every Off ends it, whichever page began it and however late the press.
  const off = `document.querySelector('.s-switch [data-mode="off"]').click(); return true`, songs = `document.querySelector('.s-switch [data-mode="songs"]').click(); return true`;
  const on1 = () => ev(`return document.querySelector('.s-switch [data-mode="songs"]').getAttribute("aria-checked")`);
  await slowStart("simple");
  await ev(`__mock.st.startDelay = 0; return true`);
  await sleep(3400);
  const said = await on1();
  await ev(off);
  await wentOff("Simple mode, late", 2500);
  check("The switch says Songs for as long as the start loads", said === "true" && (await on1()) === "false", `${said} ${await on1()}`);
  await slowStart("tray");
  await click("#s-simple");
  await ev(off);
  await wentOff("Simple mode, for a start made in Advanced mode", 2200);
  await slowStart("simple");
  await ev(songs);
  await ev(off);
  await wentOff("Simple mode, after a second press on Songs", 5500);
  check("And the check page stays shut", !(await on("health")) && (await on1()) === "false", `${await on("health")} ${await on1()}`);
  // Singing heard a moment ago, voxxa off, and a new start loading: no question for a session that is not there yet.
  for (const from of ["the console", "the button"]) {
    await fresh();
    await start();
    await ev(`__mock.goto(1); return true`);
    await sleep(1200);
    await ev(`__mock.emit("tray-turn-off", null); return true`);
    await waitFor(`return document.getElementById("adv-off").disabled`, 2500);
    await ev(`__mock.st.startDelay = 2600; return true`);
    await hit("listen-btn");
    await checkOpen();
    await hit("h-start");
    await sleep(300);
    if (from === "the console") await type("off"); else await hit("adv-off");
    await wentOff(`${from}, after recent singing,`, 3600);
  }

  // A STOP ends a start from Off as well, from wherever it comes. That is no error, and the check does not come back by itself.
  const told = () => ev(`return [...document.querySelectorAll(".toast:not(.fading)")].map((t) => t.className + " " + t.textContent).join(" | ")`);
  const STOPPED = "toast toast-info You pressed “STOP”, so I didn't start. When you want me, press “Let voxxa change slides”.";
  for (const [what, from, stop] of [["the tray's STOP", "tray", `__mock.emit("tray-stop", null)`], ["the tray's STOP, in Simple mode,", "simple", `__mock.emit("tray-stop", null)`], ["F20", "tray", `__mock.follow(3, 0)`]]) {
    await slowStart(from);
    a = await now();
    await ev(`${stop}; return true`);
    await sleep(from === "simple" ? 4600 : 1900);
    const sent = `follow ${what === "F20" ? 0 : 1}, check 0, start 0, stop 0`;
    check(`${what} while a start from Off loads ends it: voxxa is off, one line says so, no page`, (await state()).startsWith("off") && (await since(a)) === sent && (await told()) === STOPPED && !(await on("health")), `${await state()} ${await since(a)} ${await told()} ${await on("health")}`);
  }

  // --- One rule for the gaps between a press and its answer. A STOP or an Off, from wherever it comes, ends a Start
  // Listening pressed before it, in Manual and from Off: nothing starts, no page opens ---
  const quiet = async (what, before) => check(`${what} right after a start wins: voxxa stays in Manual, no check, no start, no page`, (await state()) === "on 2" && /check 0, start 0, stop 0$/.test(await since(before)) && !(await on("health")), `${await state()} ${await since(before)} ${await on("health")}`);
  for (const [what, begin, stop] of [
    ["the tray's STOP", `document.getElementById("listen-btn").click()`, `__mock.emit("tray-stop", null)`],
    ["F20", `document.getElementById("listen-btn").click()`, `__mock.follow(3, 0)`],
    ["F20, after a flag's big button,", `document.querySelector("#flags .flag-act").click()`, `__mock.follow(3, 0)`],
  ]) {
    await fresh();
    await manual();
    await ev(`__mock.emit("flag", { kind: "manual", cause: "stop", text: "Manual: juliet kilo.", detail: "Lima mike.", action: "listen" }); return true`);
    await waitFor(`return document.querySelector("#flags .flag-act")?.checkVisibility()`, 1500);
    await sleep(600);
    await ev(`__mock.st.statusDelay = 900; return true`);
    a = await now();
    await ev(`${begin}; return true`);
    await sleep(200);
    await ev(`${stop}; return true`);
    await sleep(3600);
    await quiet(what, a);
  }
  for (const [what, tray, sent] of [["a STOP", "tray-stop", "follow 1, check 0, start 0, stop 0"], ["Turn off voxxa", "tray-turn-off", "follow 0, check 0, start 0, stop 1"]]) {
    await fresh();
    await ev(`__mock.st.statusDelay = 900; return true`);
    a = await now();
    await hit("listen-btn");
    await sleep(200);
    await ev(`__mock.emit("${tray}", null); return true`);
    await sleep(2600);
    check(`last look 1: from Off, ${what} right after a start ends that press: no page, no start, nothing said`, (await state()).startsWith("off") && (await since(a)) === sent && !(await on("health")) && !(await told()), `${await state()} ${await since(a)} ${await on("health")} ${await told()}`);
  }
  // Turn off voxxa while the check runs: its page goes, and its answer starts nothing.
  await fresh();
  await ev(`__mock.st.health.delay = 1200; return true`);
  await hit("listen-btn");
  await waitFor(`return document.getElementById("health")?.checkVisibility()`, 2000);
  a = await now();
  await ev(`__mock.emit("tray-turn-off", null); return true`);
  await sleep(1800);
  check("Turn off voxxa during the check closes it: no start, nothing said", (await state()).startsWith("off") && /start 0, stop 1$/.test(await since(a)) && !(await on("health")) && !(await told()), `${await state()} ${await since(a)} ${await on("health")} ${await told()}`);
  await ev(`__mock.st.health.delay = 50; return true`);
  // The check page's own start over a Manual session (a flag's Open the check, after a mic change): the slowest start.
  await fresh();
  await manual();
  await ev(`__mock.st.startDelay = 1500; document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
  await checkOpen();
  a = await now();
  await hit("h-start");
  await sleep(300);
  check("The Run card's slot is STOP while the check page's start loads over a Manual session", (await ev(`return document.getElementById("run-stop").dataset.face`)) === "stop", await ev(`return document.getElementById("run-stop").dataset.face`));
  await ev(`__mock.emit("tray-stop", null); return true`);
  await sleep(2600);
  check("And the tray's STOP ends that start: 1 follow, voxxa stays in Manual", (await state()) === "on 2" && (await since(a)).startsWith("follow 1,"), `${await state()} ${await since(a)}`);
  // F20 taken by the backend just before the check began: its trace comes while the check runs, and the check passes.
  await fresh();
  await manual();
  await ev(`__mock.st.health.delay = 1200; return true`);
  a = await now();
  await hit("listen-btn");
  await sleep(400);
  await ev(`__mock.hold(3); return true`);
  await sleep(2400);
  check("A STOP whose trace comes during the check starts nothing and opens nothing", (await state()) === "on 2" && (await since(a)) === "follow 0, check 1, start 0, stop 0" && !(await on("health")), `${await state()} ${await since(a)} ${await on("health")}`);
  await ev(`__mock.st.health.delay = 50; return true`);
  // Off does not wait for a status the window has already.
  for (const [from, press1] of [["the tray", `__mock.emit("tray-turn-off", null)`], ["the console", null]]) {
    await fresh();
    await start();
    await sleep(1200);
    await ev(`__mock.st.statusDelay = 1500; return true`);
    a = await now();
    if (press1) await ev(`${press1}; return true`); else await type("off");
    await sleep(200);
    check(`Off from ${from} goes out at once`, / stop 1$/.test(await since(a)), await since(a));
  }
  await slowStart("simple");
  await ev(off);
  await sleep(1600);
  check("The switch stays on Off while the start it ended is still loading", (await on1()) === "false", await on1());
  // A poll whose status was read in Manual must not land after the re-arm.
  await fresh();
  await manual();
  await ev(`__mock.st.presenterDelay = 1500; return true`);
  await sleep(1100);
  await hit("listen-btn");
  await waitFor(`return __mock.st.following === 0`, 3000);
  await sleep(100);
  await ev(`const b = document.getElementById("listen-btn"); window.__back = 0; new MutationObserver(() => { if (!b.classList.contains("active")) window.__back += 1; }).observe(b, { attributes: true, attributeFilter: ["class"] }); return true`);
  await sleep(2000);
  check("No late poll puts the start face back after a re-arm", (await ev(`return window.__back`)) === 0 && (await face()).startsWith("\u25a0 STOP"), `${await ev(`return window.__back`)} ${await face()}`);
}
