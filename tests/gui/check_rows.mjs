// The check page while its check runs, and the window's cards in the Day look. e2e.mjs runs these rows last, on a fresh page each time, over the
// same mock; the guide's own are `looks` in setup_rows.mjs. Placeholder words only.
const SONGS = [1, 2, 3].map((n) => ({ title: `Placeholder song ${n}`, slides: [1, 2].map((k) => ({ text: `Song ${n} line ${k}`, section: `Verse ${k}` })) }));
const NAMES = ["Sound", "Slides app", "Songs", "Songs I know", "Pedal or key", "Saving"];
const BAND = "I'm checking everything. This takes up to 20 seconds.", CHECKING = NAMES.map((n) => `checking | ${n} | Checking`);
const GREEN = [[0, -12, 0], [0, 1, 0], [0, 3, 0], [0, 1, 0], [5, 0, 0], [0, 1, 0]];
const APP_RED = [[0, -12, 0], [3, 0, 0], [0, 3, 0], [0, 1, 0], [5, 0, 0], [0, 1, 0]];

export default async function checkRows({ ev, click, clickButton, waitFor, load, shot, metrics, sleep, send, check, visible, calls, checkOpen, look, token }) {
  const key = async (k, vk, text) => { const e = { key: k, code: k, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk }; await send("Input.dispatchKeyEvent", { type: "keyDown", text, ...e }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...e }); };
  const fresh = async (input = null) => { // `input`: the sound input that was chosen before voxxa opened
    await load();
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); if (${!!input}) localStorage.setItem("voxxa.audioDevice", ${JSON.stringify(JSON.stringify(input))}); return true`);
    await load();
    await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; __mock.models[0].downloaded = __mock.models[0].loaded = true; const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify({ setlist: SONGS }))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
    await waitFor(`return !!__mock.st.songs`, 3000);
  };
  const script = (o) => ev(`const { result, ...rest } = ${JSON.stringify(o)}; Object.assign(__mock.st.health, rest); Object.assign(__mock.st.health.result, result || {}); return true`);
  const open = async () => { await click('[data-mode="songs"]'); return waitFor(`return !!document.getElementById("health")?.checkVisibility()`, 2000); };
  // The page as a volunteer sees it.
  const page = () => ev(`const q = (s) => document.querySelector(s); return {
    band: q("#h-top-line").textContent, bg: getComputedStyle(q("#h-top")).backgroundColor, dot: getComputedStyle(q(".h-top-dot")).backgroundColor,
    rows: [...document.querySelectorAll("#h-rows > li")].map((li) => [li.querySelector(".h-dot").getAttribute("aria-label"), li.querySelector(".h-name").textContent, li.querySelector(".h-text").textContent].join(" | ")),
    start: !q("#h-start").disabled, again: q("#h-again").getAttribute("aria-disabled") !== "true", lines: ["h-pass", "h-tech"].filter((id) => q("#" + id).checkVisibility()).join(",") }`);
  const isChecking = (p) => p.band === BAND && JSON.stringify(p.rows) === JSON.stringify(CHECKING) && !p.start && p.lines === "";
  const ONE = "Not ready yet. Fix the first line, then press “Check again”."; // one row that keeps Start off
  const says = (words, ms = 3000) => waitFor(`return document.getElementById("h-top-line").textContent === ${JSON.stringify(words)}`, ms);

  // --- C1 to C3: open, wait, answer ---
  await fresh();
  await script({ delay: 1500, result: { rows: GREEN, pass_p95: 2300 } });
  await open();
  let p = await page();
  check("C1: while the check runs the page says that it is checking, six rows say Checking, Start is off", isChecking(p), JSON.stringify(p));
  check("C1: the band is the plain surface with an idle dot, never a verdict's colour", p.bg === (await token("--surface")) && p.dot === (await token("--idle")), `${p.bg} ${p.dot}`);
  check("C1: a screen reader hears the band (a polite status)", await ev(`const l = document.getElementById("h-top-line"); return l.getAttribute("role") === "status" && l.getAttribute("aria-live") === "polite"`));
  await shot("check-dark-420-checking");
  const ran = await calls("check_ready");
  await ev(`document.getElementById("h-again").focus(); return true`);
  await key("Enter", 13, "\r");
  await sleep(100);
  p = await page();
  check("C2: Check again is off while checking: a press begins no second check and keeps the focus", !p.again && (await calls("check_ready")) === ran && (await ev(`return document.activeElement.id`)) === "h-again", `${JSON.stringify(p)} ${await calls("check_ready")} of ${ran}`);
  check("C3: the answer lands: the verdict, its rows and lines, Start and Check again on", (await says("Read these lines first. Then you're ready.")) && ((p = await page()), p.start && p.again && p.rows[2] === "ok | Slides app | FreeShow, your slides app, is ready." && p.lines === "h-pass,h-tech"), JSON.stringify(p));

  // --- C4, C5: Check again on a red answer, and a check that fails after a good one ---
  await script({ delay: 50, result: { rows: APP_RED } });
  await click("#h-again");
  await says(ONE);
  await script({ delay: 700 });
  await click("#h-again");
  p = await page();
  check("C4: Check again on a red answer goes back to checking, with no line of the old answer", isChecking(p), JSON.stringify(p));
  await says(ONE);
  await script({ delay: 50, error: "no setlist" });
  await click("#h-again");
  await waitFor(`return document.getElementById("h-rows").textContent.includes("The check didn't finish.")`, 2000);
  p = await page();
  check("C5: a failed check shows its one sentence and nothing of the check before it", p.band === "Not ready yet." && p.rows.length === 1 && p.lines === "" && !p.start && p.again, JSON.stringify(p));
  await script({ error: null });

  // --- C13: with the input "Default" the row says "in Settings", which Simple mode has no button for: the row has one ---
  const SOUND = "a note | Sound | I may be using the wrong microphone. Ask your sound person which one is right. Then press “Open Settings” and choose it.";
  await script({ result: { rows: [[5, -12, 0], ...GREEN.slice(1)] } });
  await click("#h-again");
  await says("Read these lines first. Then you're ready.");
  check("C13: the row about the input Default has a button that opens Settings", (await page()).rows[0] === `${SOUND} Open Settings`, (await page()).rows[0]);
  await shot("check-default-input");
  const started = await calls("start_listening");
  await click("#open-select-device");
  check("C13: it closes the check, starts nothing and opens the list of inputs", (await waitFor(`return !document.getElementById("health").checkVisibility() && document.activeElement.id === "select-device" && document.activeElement.checkVisibility()`, 2000)) && (await calls("start_listening")) === started && (await ev(`return document.querySelector(".tab.active").dataset.tab`)) === "settings", await ev(`return document.activeElement.id`));
  // The same for the row about a saved app whose password voxxa does not keep: its button opens the list of apps.
  await click("#s-simple");
  await ev(`window.__was = [__mock.st.presenter, localStorage.getItem("voxxa.presenterForm")]; localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "pro_presenter7_ws" })); __mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`);
  await open();
  await says(ONE);
  await click("#open-select-presenter");
  check("C13: the row about a slides app that needs its password opens the list of apps", await waitFor(`return !document.getElementById("health").checkVisibility() && document.activeElement.id === "select-presenter" && document.activeElement.checkVisibility()`, 2000), await ev(`return document.activeElement.id`));
  await ev(`__mock.st.presenter = __was[0]; if (__was[1] === null) localStorage.removeItem("voxxa.presenterForm"); else localStorage.setItem("voxxa.presenterForm", __was[1]); return true`);
  // Over the set-up guide the lists are the guide's own: the button goes to the step that has the one the row means. "Default" chosen
  // in step 1 brings a person to that row by the test of step 4.
  const step = (n) => waitFor(`return document.getElementById("fr-step").textContent === "Step ${n} of 4" && !document.getElementById("health").checkVisibility()`, 3000);
  const inStep = () => ev(`return document.getElementById("fr-step").textContent + ", focus on " + (document.activeElement.id || document.activeElement.tagName)`);
  await click("#s-guide");
  await waitFor(`return !!document.getElementById("fr-device")`, 3000);
  await ev(`const s = document.getElementById("fr-device"); s.value = ""; s.dispatchEvent(new Event("change")); return true`);
  for (const n of [2, 3, 4]) { await click("#fr-next"); await step(n); }
  await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000);
  await clickButton("#fr-extra", /20-second/);
  check("C13: over the set-up guide the row has the button it names", (await says("Read these lines first. Then you're ready.")) && (await ev(`return !!document.querySelector("#firstrun #health")`)) && (await page()).rows[0] === `${SOUND} Open Settings`, (await page()).rows[0]);
  await shot("check-over-guide");
  if (await visible("#open-select-device")) await click("#open-select-device");
  check("C13: there it goes to step 1 of the guide, which has the list, and starts nothing", (await step(1)) && (await waitFor(`return !!document.getElementById("fr-device")?.checkVisibility()`, 2000)) && (await inStep()) === "Step 1 of 4, focus on fr-title" && (await calls("start_listening")) === started, await inStep());
  await shot("guide-after-open-settings");
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "pro_presenter7_ws" })); __mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
  await says(ONE);
  if (await visible("#open-select-presenter")) await click("#open-select-presenter");
  check("C13: and the row about the slides app to step 2", (await step(2)) && (await inStep()) === "Step 2 of 4, focus on fr-title", await inStep());
  if (await visible("#health")) await click("#h-close");
  await ev(`__mock.st.presenter = __was[0]; if (__was[1] === null) localStorage.removeItem("voxxa.presenterForm"); else localStorage.setItem("voxxa.presenterForm", __was[1]); return true`);
  await click("#fr-skip");
  await click('[data-tab="home"]');
  await click("#s-simple");
  await open();
  await says("Read these lines first. Then you're ready.");

  // --- C2 (Esc), C6: the keys while checking ---
  await script({ delay: 700, result: { rows: GREEN, pass_p95: 800 } });
  await click("#h-again");
  await ev(`__mock.hold(3, 0); return true`);
  await sleep(100);
  p = await page();
  check("C6: the STOP key pressed while checking leaves the page checking", isChecking(p), JSON.stringify(p));
  check("C6: and its row is green when the answer lands", (await says("Everything's ready.")) && (p = await page()).rows[4].startsWith("ok | Pedal or key"), JSON.stringify(p));
  await ev(`document.getElementById("h-again").focus(); return true`);
  await key("Enter", 13, "\r");
  await sleep(100); // long enough for the browser to drop the focus of a `disabled` button
  await key("Escape", 27);
  check("C2: Esc after Check again still closes the page while it checks", !(await visible("#health")));
  await sleep(800);

  // --- C7: closed and opened again while the first check runs ---
  await script({ delay: 1500, result: { rows: APP_RED } });
  let from = Date.now();
  await open();
  await click("#h-close");
  await script({ delay: 3500 });
  await open();
  let took = Date.now() - from; // the row proves its point only when the page is open again before the first check lands
  await sleep(1900);
  p = await page();
  check("C7: the first check's answer never shows on a page opened again since", took < 1400 && isChecking(p), `${took} ms ${JSON.stringify(p)}`);
  await script({ result: { rows: GREEN } });
  check("C7: the newest check's answer does", await says("Read these lines first. Then you're ready.", 4000), JSON.stringify(await page()));
  await click("#h-close");

  // --- C8: a Companion start attached to the check on screen, and Check again pressed in between ---
  await script({ delay: 900 });
  await ev(`__mock.st.emitted = []; return true`);
  const before = await calls("check_ready");
  await open();
  await ev(`__mock.emit("gate-check", { ticket: 21 }); return true`);
  await click("#h-again");
  const verdicts = () => ev(`return (__mock.st.emitted || []).filter((e) => e.event === "gate-verdict").map((e) => e.payload)`);
  await waitFor(`return (__mock.st.emitted || []).some((e) => e.event === "gate-verdict")`, 3000);
  await sleep(1000);
  const v = await verdicts();
  check("C8: one check and one answer for a Companion start, Check again pressed or not", (await calls("check_ready")) === before + 1 && v.length === 1 && v[0].ticket === 21 && v[0].ready === true && !(await visible("#health")), `${(await calls("check_ready")) - before} ${JSON.stringify(v)}`);

  // --- C10: closed while it checks, then a Companion start: a check of its own, never the closed page's answer ---
  await script({ delay: 1500, result: { rows: APP_RED } });
  await ev(`__mock.st.emitted = []; return true`);
  const asked = await calls("check_ready");
  from = Date.now();
  await open();
  await click("#h-close");
  await script({ delay: 3000 });
  await ev(`__mock.emit("gate-check", { ticket: 31 }); return true`);
  took = Date.now() - from;
  await sleep(1900);
  const early = await verdicts();
  await script({ result: { rows: GREEN } });
  await waitFor(`return (__mock.st.emitted || []).some((e) => e.event === "gate-verdict")`, 4000);
  check("C10: a Companion start after a closed check gets its own check and that check's answer", took < 1400 && early.length === 0 && (await calls("check_ready")) === asked + 2 && (await verdicts()).map((x) => `${x.ticket} ${x.ready}`).join() === "31 true", `${took} ms, early ${JSON.stringify(early)}, ${(await calls("check_ready")) - asked} checks, ${JSON.stringify(await verdicts())}`);

  const NOT_THERE = "a problem | Slides app | I can't find FreeShow, your slides app. Open it, then press “Check again”. What to do";
  // --- C11, C12: an answer handed to the page (the re-arm in Manual ran the check without it) ---
  const manual = async () => { await fresh(); await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show" })); __mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; __mock.st.running = true; __mock.st.following = 2; return true`); await sleep(1300); };
  const openCheck = async () => { await ev(`document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`); return waitFor(`return !!document.getElementById("health")?.checkVisibility()`, 2000); };
  await manual();
  await script({ delay: 2500, result: { rows: GREEN } });
  from = Date.now();
  await openCheck();
  await click("#h-close");
  await script({ delay: 50, result: { rows: APP_RED } });
  await ev(`__mock.emit("gate-check", { ticket: 41 }); return true`);
  const handed = (await says(ONE, 1500)) && Date.now() - from < 2400; // shown before the older check lands
  await script({ result: { rows: GREEN } });
  await sleep(2800);
  p = await page();
  check("C11: an older check never replaces an answer handed to the page", handed && p.band === ONE && !p.start, `${handed} ${JSON.stringify(p)}`);
  await manual();
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`);
  await script({ delay: 50, result: { rows: GREEN } });
  await openCheck();
  await says(ONE);
  const typed = (await page()).rows[0];
  await click("#h-close");
  await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; return true`);
  await script({ result: { rows: [GREEN[0], GREEN[1], [3, 0, 0], ...GREEN.slice(3)] } });
  await ev(`__mock.emit("gate-check", { ticket: 42 }); return true`);
  await says(ONE);
  await sleep(200);
  p = await page();
  check("C12: a handed answer asks again which app is set, so it never blames the one before", typed === NOT_THERE && p.rows[2] === "ok | Slides app | FreeShow, your slides app, is ready." && p.rows[0].startsWith("a problem | Songs |"), `${typed} then ${JSON.stringify(p.rows)}`);
  await click("#h-close");

  // --- C13: the focus stays on the page when the control under it goes, so Esc still works ---
  const focused = () => ev(`const e = document.activeElement; return e === document.body ? "body" : e.id || e.tagName`);
  await fresh();
  await script({ delay: 50, result: { rows: GREEN } });
  await open();
  await checkOpen();
  await script({ delay: 1500 });
  await ev(`const now = Date.now.bind(Date); Date.now = () => now() + 61000; document.getElementById("h-start").focus(); return true`);
  await key("Enter", 13, "\r");
  await sleep(150);
  p = await page();
  const at = await focused();
  await key("Escape", 27);
  check("C13: Start on an answer over a minute old checks again, and Esc still closes the page", isChecking(p) && at === "health" && !(await visible("#health")), `${at} ${JSON.stringify(p)}`);
  await fresh();
  await script({ delay: 50, result: { rows: [GREEN[0], GREEN[1], [7, 2, 0], ...GREEN.slice(3)] } });
  await open();
  await waitFor(`return !!document.getElementById("h-refresh")`, 3000);
  await script({ delay: 1500 });
  await ev(`document.getElementById("h-refresh").focus(); return true`);
  await key("Enter", 13, "\r");
  await sleep(300);
  const after = await focused();
  await key("Escape", 27);
  check("C13: Refresh from FreeShow does the same", after === "health" && !(await visible("#health")), after);

  // --- C15: Refresh from FreeShow while FreeShow is slow ---
  await fresh();
  await script({ delay: 50, result: { rows: [GREEN[0], GREEN[1], [7, 2, 0], ...GREEN.slice(3)] } });
  await ev(`__mock.st.refreshDelay = 1200; return true`);
  await open();
  await waitFor(`return !!document.getElementById("h-refresh")`, 3000);
  const begun = await calls("check_ready");
  await ev(`document.getElementById("h-refresh").focus(); return true`);
  await key("Enter", 13, "\r");
  await sleep(200);
  const during = await focused();
  await key("Escape", 27);
  const closed = !(await visible("#health"));
  if (!closed) await click("#h-close");
  await sleep(1500);
  check("C15: Esc closes the page while Refresh waits for FreeShow", during === "health" && closed, during);
  check("C15: and no check begins on the closed page when FreeShow answers", (await calls("check_ready")) === begun && (await ev(`return __mock.st.refreshed`)) === 1, `${(await calls("check_ready")) - begun}`);

  // --- C14: a failed check says so at once, though the slides app is slow to answer ---
  await fresh();
  await ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify({ kind: "free_show" })); __mock.st.presenterDelay = 3000; return true`);
  await script({ delay: 50, error: "check_timed_out" });
  await open();
  check("C14: a check past its 20 s says so without waiting for the slides app", await says("Not ready yet.", 1200), JSON.stringify(await page()));
  await ev(`__mock.st.presenterDelay = 0; return true`);
  await script({ error: null });
  await click("#h-close");

  // --- C16: the songs chosen from the check: the one loader, and back to the check with its answer kept ---
  const NONE = "a problem | Songs | I don't have today's songs yet. Press “Choose today's songs”. Choose today's songs", HAVE = "ok | Songs | I have 3 songs. The first one is Placeholder song 1.";
  const NO_SONGS = [GREEN[0], GREEN[1], [3, 0, 0], ...GREEN.slice(3)];
  const front = () => ev(`const on = (q) => !!document.querySelector(q)?.checkVisibility(); return ["#simple", "#app", "#health", "#setlist-loader"].filter(on).join(" ") + (document.getElementById("health").hidden && document.querySelector("[inert]") ? " inert" : "")`);
  const songsRow = async () => (await page()).rows.find((r) => r.includes("| Songs |"));
  await fresh();
  await load(); // the set is in the recent list now, and none is loaded
  await ev(`__mock.st.presenter = { kind: "free_show", display_name: "FreeShow", connected: true }; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await script({ delay: 50, result: { rows: NO_SONGS } });
  await open();
  await says(ONE);
  check("C16: with no songs the row has the button its sentence names", (await songsRow()) === NONE, await songsRow());
  await shot("check-no-songs");
  let checked = await calls("check_ready");
  await ev(`document.getElementById("choose-songs").focus(); return true`);
  await key("Enter", 13, "\r");
  check("C16: it opens the loader of the main window, with the focus on its heading", (await front()) === "#app #setlist-loader" && (await focused()) === "loader-title" && (await ev(`return document.getElementById("loader-title").textContent`)) === "Choose today's songs", `${await front()} ${await focused()}`);
  await click("#loader-close");
  check("C16: Not now there: the check as it was, no second one, the focus on the button", (await front()) === "#simple #health" && (await focused()) === "choose-songs" && (await songsRow()) === NONE && (await calls("check_ready")) === checked && (await ev(`return document.getElementById("s-songs").closest("[inert]") !== null`)), `${await front()} ${await focused()} ${await songsRow()}`);
  await click("#choose-songs");
  await click("#s-simple");
  check("C16: Simple mode pressed there does the same", (await front()) === "#simple #health" && (await songsRow()) === NONE && (await calls("check_ready")) === checked, await front());
  await click("#choose-songs");
  await script({ result: { rows: GREEN } });
  await click("#recent-list .recent-row");
  check("C16: a set that goes in comes back to the check, which runs again, once", (await waitFor(`return !document.getElementById("health").hidden && [...document.querySelectorAll("#h-rows .h-text")].some((e) => e.textContent.startsWith("I have 3 songs."))`, 3000)) && (await sleep(300), await front()) === "#simple #health" && (await songsRow()) === HAVE && (await calls("check_ready")) === checked + 1 && (await calls("start_listening")) === 0 && (await focused()) === "health", `${await front()} ${await songsRow()} ${(await calls("check_ready")) - checked} checks, ${await focused()}`);
  await click("#h-start");
  await sleep(700);
  check("C16: and its button starts voxxa, once", (await calls("start_listening")) === 1 && (await ev(`return __mock.st.running`)) && !(await visible("#health")), String(await calls("start_listening")));
  // From Advanced: the page behind the check is in reach only while the loader is open.
  await fresh();
  await script({ delay: 50, result: { rows: NO_SONGS } });
  await click("#s-advanced");
  await click("#listen-btn");
  await waitFor(`return !!document.getElementById("choose-songs")`, 3000);
  const cut = () => ev(`return document.getElementById("listen-btn").closest("[inert]") !== null`);
  const cutBefore = await cut();
  await click("#choose-songs");
  const cutThere = await cut();
  await click("#loader-close");
  check("C16: from Advanced it is the same page and back", cutBefore && !cutThere && (await cut()) && (await front()) === "#app #health" && (await focused()) === "choose-songs", `${cutBefore} ${cutThere} ${await cut()} ${await front()} ${await focused()}`);
  await click("#choose-songs");
  await click("#listen-btn");
  check("C16: the big button pressed again under the open loader goes back to its check", await waitFor(`return document.activeElement.id === "choose-songs"`, 2000) && (await front()) === "#app #health", await front());
  await click("#h-close");
  // Opened from Simple mode, the big button there checks anew: the check set aside is over, and starts nothing later.
  await click("#s-simple");
  await open();
  await waitFor(`return !!document.getElementById("choose-songs")`, 3000);
  await click("#choose-songs");
  await script({ result: { rows: GREEN } });
  checked = await calls("check_ready");
  await click("#listen-btn");
  const anew = (await waitFor(`return !document.getElementById("health").hidden && !document.getElementById("h-start").disabled`, 3000)) && (await calls("check_ready")) === checked + 1;
  await click("#h-close");
  const still = (await front()) === "#app #setlist-loader";
  await click("#loader-close");
  check("C16: from Simple mode's check it opens one of its own, and the check set aside does not come back", anew && still && !(await visible("#health")) && (await calls("start_listening")) === 0, `${anew} ${still} ${await front()}`);
  await script({ result: { rows: NO_SONGS } });
  await click("#listen-btn");
  await waitFor(`return !!document.getElementById("choose-songs")`, 3000);
  await click("#choose-songs");
  await script({ result: { rows: GREEN } });
  await ev(`__mock.st.emitted = []; __mock.emit("gate-check", { ticket: 51 }); return true`);
  await waitFor(`return (__mock.st.emitted || []).some((e) => e.event === "gate-verdict")`, 3000);
  await sleep(300);
  check("C16: a Companion start then has a check of its own, and the window starts nothing beside it", (await verdicts()).map((x) => `${x.ticket} ${x.ready}`).join() === "51 true" && (await calls("start_listening")) === 0 && !(await visible("#health")), `${JSON.stringify(await verdicts())} ${await calls("start_listening")}`);
  await click("#s-guide");
  await script({ result: { rows: NO_SONGS } });
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
  await says(ONE);
  check("C16: over the set-up guide the row has no such button", (await ev(`return !!document.querySelector("#firstrun #health")`)) && !(await visible("#choose-songs")), await songsRow());
  await click("#h-close");
  await click("#fr-skip");

  // --- C17: the day of the songs, from a Planning Center plan ---
  await fresh();
  const day = (n) => ev(`return new Date(Date.now() + ${n} * 864e5).toLocaleDateString("en-US", { dateStyle: "long" })`);
  const old = await day(-5), OLD = (button) => `a note | Songs | These songs are for ${old.split(",")[0]}. If that isn't today, press “Change today's songs”.${button ? " Change today's songs" : ""}`;
  await ev(`__mock.st.plans = ${JSON.stringify([{ id: "1", title: "", dates: old, sort_date: "" }, { id: "2", title: "", dates: await day(0), sort_date: "" }, { id: "3", title: "", dates: old.replace(/(\d+),/, "$1 & 31,"), sort_date: "" }])}; __mock.st.planSongs = ${JSON.stringify(SONGS)}; return true`);
  await click("#s-advanced");
  await click("#change-songs-btn");
  await ev(`document.getElementById("pco-app-id").value = document.getElementById("pco-secret").value = "placeholder"; document.getElementById("pco-section").open = true; document.getElementById("pco-connect-btn").click(); return true`);
  await waitFor(`return document.querySelectorAll("#pco-plan option").length === 3`, 3000);
  const plan = async (id) => { const n = await calls("load_setlist"); await ev(`document.getElementById("pco-plan").value = "${id}"; document.getElementById("pco-import-btn").click(); return true`); await waitFor(`return __mock.calls.filter((c) => c.cmd === "load_setlist").length === ${n + 1} && !document.getElementById("pco-import-btn").disabled`, 3000); };
  const notices = () => ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ")`);
  const WORDLESS = `I put in ${SONGS.length} of ${SONGS.length + 2} songs. No words in Planning Center for: “Harbor Song”, “River Song”.`;
  await ev(`__mock.st.planWordless = ["Harbor Song", "River Song"]; return true`);
  await plan("2");
  check("C17: a plan with songs that have no words: they are named where the person looks, the loader has closed by then", (await waitFor(`return [...document.querySelectorAll(".toast")].some((t) => t.checkVisibility() && t.textContent === ${JSON.stringify(WORDLESS)})`, 2000)) && !(await visible("#setlist-loader")), await notices());
  check("C17: and they stand in the loader when it is opened again", (await ev(`document.getElementById("change-songs-btn").click(); return document.getElementById("pco-status").textContent`)) === WORDLESS, await ev(`return document.getElementById("pco-status").textContent`));
  await shot("plan-songs-without-words");
  await ev(`document.querySelectorAll(".toast").forEach((t) => t.remove()); __mock.st.planWordless = null; return true`);
  await plan("2");
  check("C17: a plan with all its words: no notice", (await notices()) === "" && (await ev(`return document.getElementById("pco-status").textContent`)) === `Imported ${SONGS.length} songs.`, await notices());
  await click("#change-songs-btn");
  const recheck = async () => { await open(); await waitFor(`return document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 3000); return songsRow(); };
  await script({ delay: 50, result: { rows: GREEN } });
  await plan("1");
  await click("#s-simple");
  let row = await recheck();
  p = await page();
  check("C17: a plan of another day: a note with the day and the button, first of the page's lines, and Start works", row === OLD(true) && p.band === "Read these lines first. Then you're ready." && p.rows[0] === row && p.start, `${row} ${JSON.stringify(p)}`);
  await shot("check-other-day");
  await metrics(210, 700, 2);
  await shot("check-other-day-200pct");
  await metrics(420, 600, 1);
  // An evening before the service: the songs are for another day, and that is right. The way to the rehearsal stands under it.
  await script({ result: { rows: [...GREEN.slice(0, 3), [1, 1, 3], ...GREEN.slice(4)], new: [0] } });
  await click("#h-again");
  await waitFor(`return !!document.getElementById("h-rehearse")`, 3000);
  p = await page();
  check("C17: songs of another day do not hide the way to a rehearsal", p.rows[0] === OLD(true) && (await visible("#h-rehearse")), JSON.stringify(p));
  await script({ result: { rows: GREEN, new: [] } });
  await click("#choose-songs");
  check("C17: the button opens the loader under the songs there are", (await ev(`return document.getElementById("loader-title").textContent`)) === "Change today's songs" && (await visible("#slide-view")), await front());
  await plan("2");
  await waitFor(`return !document.getElementById("health").hidden && document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 3000);
  check("C17: today's plan: the songs and nothing about a day", (await songsRow()) === HAVE, await songsRow());
  await click("#h-close");
  await plan("3");
  row = await recheck();
  check("C17: a plan of several days: nothing is said", row === HAVE, row);
  await click("#h-close");
  await plan("1");
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-leave-out", { detail: 2 })); return true`);
  await waitFor(`return __mock.st.songs.length === 2`, 3000);
  await script({ result: { rows: [GREEN[0], GREEN[1], [8, 1, 0], ...GREEN.slice(3)] } });
  row = await recheck();
  check("C17: a song left out keeps the day, which stands over the note about long slides", row === OLD(true), row);
  await click("#h-close");
  await script({ result: { rows: NO_SONGS } });
  row = await recheck();
  check("C17: a red row about the songs is never hidden by the day", row === NONE, row);
  await click("#h-close");
  await script({ result: { rows: GREEN } });
  await ev(`document.querySelector("#recent-list .recent-row:last-child").click(); return true`);
  await waitFor(`return __mock.st.songs.length === 3`, 3000);
  row = await recheck();
  check("C17: another set takes the day away: not known, nothing said", row === HAVE, row);
  await click("#h-close");
  check("C17: the day is not kept in this PC's settings", !(await ev(`return JSON.stringify(localStorage)`)).includes(old.split(",")[0]));

  // --- C18: Check again looks for the saved app first ---
  await fresh();
  const form = (f) => ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify(${JSON.stringify(f)})); __mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`);
  const again = async () => { await click("#h-again"); await sleep(60); await waitFor(`return document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000); };
  await form({ kind: "free_show", host: "127.0.0.1", port: 5505 });
  await script({ delay: 50, result: { rows: GREEN } });
  let sought = await calls("connect_presenter");
  await open();
  await says(ONE);
  const opened = (await calls("connect_presenter")) - sought, first = (await page()).rows[0];
  await ev(`__mock.st.connectError = "refused"; return true`);
  await again();
  const refusedTo = (await calls("connect_presenter")) - sought, stays = (await page()).rows[0];
  check("C18: opening the check does not look for the app; Check again does, once; not there yet: the row stays", opened === 0 && refusedTo === 1 && first === NOT_THERE && stays === NOT_THERE, `${opened} ${refusedTo} ${stays}`);
  await ev(`__mock.st.connectError = null; return true`);
  await again();
  p = await page();
  const order = await ev(`return __mock.calls.map((c) => c.cmd).filter((c) => c === "connect_presenter" || c === "check_ready").slice(-2).join()`);
  check("C18: FreeShow opened meanwhile is found, before the check: the row is green and Start works", p.start && p.rows.includes("ok | Slides app | FreeShow, your slides app, is ready.") && order === "connect_presenter,check_ready" && (await ev(`return __mock.calls.filter((c) => c.cmd === "connect_presenter").at(-1).args.args.port`)) === 5505, `${order} ${JSON.stringify(p)}`);
  sought = await calls("connect_presenter");
  await again();
  check("C18: connected, nothing is tried", (await calls("connect_presenter")) === sought);
  await form({ kind: "pro_presenter7_ws", host: "127.0.0.1", port: 5505 });
  await again();
  check("C18: an app whose password voxxa does not keep is not tried, and its row leads to Settings", (await calls("connect_presenter")) === sought && /^a problem \| Slides app \| I'm set up for a different slides app\. Press “Open Settings” and choose .+\. Open Settings$/.test((await page()).rows[0]), (await page()).rows[0]);
  await form({ kind: "free_show" });
  await ev(`__mock.st.connectDelay = 900; return true`);
  checked = await calls("check_ready");
  await click("#h-again");
  await sleep(200);
  p = await page();
  await click("#h-close");
  await sleep(1100);
  check("C18: while it looks the page is checking; closed meanwhile, no check begins", isChecking(p) && (await calls("connect_presenter")) === sought + 1 && (await calls("check_ready")) === checked, `${JSON.stringify(p)} ${(await calls("check_ready")) - checked}`);
  await ev(`__mock.st.connectDelay = 0; return true`);
  await form({ kind: "free_show" });
  await ev(`__mock.st.running = true; __mock.st.following = 2; return true`);
  await sleep(1200);
  sought = await calls("connect_presenter");
  await openCheck();
  await waitFor(`return document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 3000);
  await again();
  check("C18: never while a session runs, not in Manual either", (await calls("connect_presenter")) === sought);
  await click("#h-close");

  // --- C19: one press is enough: on an answer over a minute old it checks again, and voxxa then starts by itself ---
  // Every way to cancel it has its own row. `then` happens while that check runs; `next` is what the check finds.
  const SOUND_LOW = [1, -40, 0], hour = () => ev(`const now = Date.now.bind(Date); Date.now = () => now() + 61000; return true`);
  const starts = () => calls("start_listening");
  const waitChecked = () => waitFor(`return document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000);
  const pressOld = async ({ first = GREEN, next = first, delay = 700, press = () => click("#h-start"), more = {}, begin = fresh, into = open } = {}) => {
    await begin();
    await script({ delay: 50, result: { rows: first, ...more } });
    await into();
    await waitChecked();
    await script({ delay, result: { rows: next } });
    await hour();
    const n = await calls("check_ready");
    await press();
    await sleep(150);
    return n;
  };
  const nothing = async (name, then, o) => {
    await pressOld(o);
    const during = isChecking(await page());
    await then();
    await sleep(1200);
    check(`C19: ${name}: nothing starts`, during && (await starts()) === 0 && !(await ev(`return __mock.st.running`)), `${during} ${await starts()}`);
  };
  checked = await pressOld();
  p = await page();
  const why = await ev(`return document.getElementById("h-start").textContent + " / " + document.getElementById("h-why").checkVisibility()`);
  check("C19: the press checks again and the page says so; nothing has started yet", isChecking(p) && why === "Let voxxa change slides / false" && (await starts()) === 0 && (await calls("check_ready")) === checked + 1, `${why} ${JSON.stringify(p)}`);
  check("C19: the check is good: voxxa starts by itself, once, and the page is gone", (await waitFor(`return __mock.st.running && !document.getElementById("health").checkVisibility()`, 3000)) && (await sleep(500), await starts()) === 1 && (await calls("check_ready")) === checked + 1, `${await starts()} starts, ${(await calls("check_ready")) - checked} checks`);
  await pressOld({ first: [SOUND_LOW, ...GREEN.slice(1)], more: { hidden: [["cpu", 1, 71]], pass_p95: 2300 } });
  check("C19: the same yellow lines as at the press are no reason to wait", await waitFor(`return __mock.st.running`, 3000));
  await pressOld({ first: [SOUND_LOW, ...GREEN.slice(1)], next: GREEN });
  check("C19: nor is a yellow line that went", await waitFor(`return __mock.st.running`, 3000));
  // A second press, with the mouse and by keyboard, wherever the focus is.
  await pressOld({ press: async () => { await ev(`document.getElementById("h-start").focus(); return true`); await key("Enter", 13, "\r"); } });
  const second = await calls("check_ready");
  await ev(`document.getElementById("h-start").click(); document.getElementById("h-again").click(); return true`);
  await key("Enter", 13, "\r");
  await key(" ", 32, " ");
  await waitFor(`return __mock.st.running`, 3000);
  await sleep(500);
  check("C19: a second press meanwhile does nothing: one check, one start", (await starts()) === 1 && (await calls("check_ready")) === second, `${await starts()} starts, ${(await calls("check_ready")) - second} more checks`);
  // What cancels it.
  await nothing("Not now", () => click("#h-close"));
  await nothing("Esc", () => key("Escape", 27));
  await nothing("the STOP key", () => ev(`__mock.hold(3, 0); return true`));
  p = await page();
  check("C19: after a STOP the page stays with the check's answer, and says that the key works", (await visible("#health")) && p.start && p.rows.includes("ok | Pedal or key | It works. Press it any time to stop me."), JSON.stringify(p));
  await click("#h-start");
  check("C19: and a press starts", await waitFor(`return __mock.st.running`, 3000));
  await nothing("a STOP from another program", () => ev(`__mock.hold(3, 1); return true`));
  await nothing("a STOP on the screen", () => ev(`__mock.follow(3, 2); return true`));
  await nothing("STOP in the tray", () => ev(`__mock.emit("tray-stop"); return true`));
  await nothing("Turn off voxxa in the tray", () => ev(`__mock.emit("tray-turn-off"); return true`));
  await nothing("other songs", () => ev(`__mock.st.songs = JSON.parse(JSON.stringify(__mock.st.songs)).slice(0, 2); __mock.emit("set-refreshed", __mock.st.songs); return true`));
  check("C19: the other songs are checked, and their answer waits for a press", (await visible("#health")) && (await page()).start && (await ev(`return __mock.st.health.asked.songs`)) === 2, JSON.stringify(await page()));
  await nothing("a Stream Deck start, whose own check answers it", () => ev(`__mock.st.emitted = []; __mock.emit("gate-check", { ticket: 61 }); return true`));
  check("C19: the Stream Deck's start is answered once", (await verdicts()).map((x) => `${x.ticket} ${x.ready}`).join() === "61 true" && !(await visible("#health")), JSON.stringify(await verdicts()));
  // The ticket's own check can run without the page (Manual), and voxxa can be slow to say how it stands: the press is over at once.
  for (const [what, o] of [["in Manual", { begin: manual, into: openCheck }], ["while voxxa answers late", { press: async () => { await ev(`__mock.st.statusDelay = 1500; return true`); await click("#h-start"); } }]]) {
    await pressOld(o);
    const during = isChecking(await page());
    await ev(`__mock.st.emitted = []; __mock.emit("gate-check", { ticket: 62 }); return true`);
    await sleep(3500);
    check(`C19: a Stream Deck start ${what}: the page starts nothing, and the ticket has its one answer`, during && (await starts()) === 0 && (await verdicts()).map((x) => `${x.ticket} ${x.ready}`).join() === "62 true", `${during} ${await starts()} ${JSON.stringify(await verdicts())}`);
  }
  await nothing("the page left and opened again within that check", async () => { await click("#h-close"); await open(); });
  check("C19: opened again it has a check of its own, whose answer waits for a press", (await visible("#health")) && (await page()).start, JSON.stringify(await page()));
  for (const [what, next] of [["a new yellow line", [SOUND_LOW, ...GREEN.slice(1)]], ["a new red line that leaves the button on", [[3, -90, 0], ...GREEN.slice(1)]], ["a new red line that turns it off", APP_RED]]) {
    await nothing(what, () => sleep(0), { next });
    p = await page();
    check(`C19: ${what}: the page stays and shows it first`, (await visible("#health")) && /^(a note|a problem) /.test(p.rows[0]) && p.start === (next !== APP_RED) && (await focused()) === "health", JSON.stringify(p));
  }
  await nothing("a yellow line with another reason than at the press", () => sleep(0), { first: [SOUND_LOW, ...GREEN.slice(1)], next: [[5, -12, 0], ...GREEN.slice(1)] });
  await click("#h-start");
  check("C19: read, and pressed again: voxxa starts", await waitFor(`return __mock.st.running`, 3000));
  await nothing("a new red line for the tech lead", () => sleep(0), { more: { hidden: [["cpu", 1, 71]] }, press: async () => { await script({ result: { hidden: [["cpu", 3, 99]] } }); await click("#h-start"); } });
  await nothing("the graphics card tried meanwhile", async () => { await ev(`__mock.st.gettingReady = 4000; return true`); await sleep(1500); await ev(`__mock.st.gettingReady = null; return true`); }, { delay: 1300 });
  await nothing("a check that fails", () => sleep(0), { press: async () => { await script({ error: "check_timed_out" }); await click("#h-start"); } });
  await script({ error: null });
  // No check that anything else began starts voxxa: opening the page, Check again, a check after the press was cancelled.
  await nothing("Check again after Esc", async () => { await key("Escape", 27); await open(); await waitChecked(); await click("#h-again"); });
  await fresh();
  await script({ delay: 50, result: { rows: GREEN } });
  await open();
  await waitChecked();
  await hour();
  await click("#h-again");
  await sleep(600);
  check("C19: Check again on an old answer starts nothing", (await starts()) === 0 && (await visible("#health")));
  await click("#h-close");

  // --- C20: whoever opened the check, and whoever asked for it again meanwhile: one press starts voxxa once ---
  const pressed = async () => { await waitChecked(); await click("#h-start"); await waitFor(`return __mock.st.running`, 3000); await sleep(600); return { starts: await starts(), refused: await ev(`return document.querySelectorAll(".toast-error").length`), open: await visible("#health") }; };
  const once = (got) => got.starts === 1 && got.refused === 0 && !got.open;
  for (const [what, into] of [["Songs", open], ["the big button in Advanced", async () => { await click("#s-advanced"); await click("#listen-btn"); }], ["a message", openCheck]]) {
    await fresh();
    await script({ delay: 50, result: { rows: GREEN } });
    await into();
    await waitChecked();
    checked = await calls("check_ready");
    await openCheck(); // a message's "Open the check": its layer stands above the page
    const got = await pressed();
    check(`C20: opened by ${what}, and again by a message: it checks again, and one press starts once`, once(got) && (await calls("check_ready")) === checked + 1, `${JSON.stringify(got)} ${(await calls("check_ready")) - checked} checks`);
  }
  await fresh();
  await script({ delay: 50, result: { rows: APP_RED } });
  await ev(`__mock.st.emitted = []; __mock.emit("gate-check", { ticket: 71 }); return true`);
  await says(ONE);
  await script({ result: { rows: GREEN } });
  await click("#h-again");
  await sleep(100);
  const mended = await pressed();
  check("C20: opened by a Stream Deck start that was not ready: mended and checked again, the button starts voxxa", once(mended) && (await verdicts()).map((x) => `${x.ticket} ${x.ready}`).join() === "71 false", `${JSON.stringify(mended)} ${JSON.stringify(await verdicts())}`);

  // --- C21: a start that is refused while voxxa is off: Simple mode has no "Let voxxa change slides", so the check comes back ---
  const FIRST = "I need to check everything first. Press “Let voxxa change slides” and I'll do that.";
  const toasts = () => ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ")`);
  const refusedFrom = async (o = {}) => {
    await fresh();
    await script({ delay: 50, result: { rows: GREEN } });
    if (o.advanced) await click("#s-advanced");
    if (o.advanced) await click("#listen-btn"); else await open();
    await waitChecked();
    await ev(`Object.assign(__mock.st, ${JSON.stringify({ startError: FIRST, startDelay: 300, ...o.st })}); return true`);
    checked = await calls("check_ready");
    await click("#h-start");
    if (o.then) await o.then();
    await sleep(1200);
  };
  await refusedFrom();
  await waitChecked();
  // The middle of the button is the button's own: the notice stands above it.
  const free = await ev(`const r = document.getElementById("h-start").getBoundingClientRect(), t = document.querySelector(".toast").getBoundingClientRect(), a = document.getElementById("h-why").getBoundingClientRect(); return document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)?.id === "h-start" && t.bottom <= a.top ? "free" : [t.bottom, a.top, r.top].join(" ")`);
  check("C21: Simple mode: the notice, and the check is back with the button it names in reach", (await toasts()) === `I couldn't start. ${FIRST}` && (await visible("#simple #health")) && (await page()).start && free === "free" && (await starts()) === 1 && (await calls("check_ready")) === checked + 1, `${await toasts()} ${free} ${await starts()} starts, ${(await calls("check_ready")) - checked} checks`);
  await shot("check-after-refusal");
  await sleep(1500);
  check("C21: nothing starts by itself", (await starts()) === 1 && !(await ev(`return __mock.st.running`)), String(await starts()));
  await ev(`__mock.st.startError = null; return true`);
  await click("#h-start");
  check("C21: and its button starts voxxa", (await waitFor(`return __mock.st.running && !document.getElementById("health").checkVisibility()`, 3000)) && (await starts()) === 2, String(await starts()));
  await refusedFrom({ advanced: true });
  check("C21: Advanced has the button: the notice alone", (await toasts()) === `I couldn't start. ${FIRST}` && !(await visible("#health")) && (await visible("#listen-btn")), await toasts());
  await refusedFrom({ st: { startDelay: 900 }, then: async () => { await sleep(200); await click('[data-mode="off"]'); } });
  check("C21: turned off meanwhile: no notice and no check", (await toasts()) === "" && !(await visible("#health")), await toasts());
  await refusedFrom({ st: { startError: "I'm already following." }, then: () => ev(`__mock.st.running = true; return true`) });
  check("C21: voxxa runs already, started from elsewhere: the notice alone", (await toasts()).startsWith("I couldn't start. I'm already following.") && !(await visible("#health")), await toasts());

  // --- C22: "Read these lines first": what makes the band yellow stands first, also when no row of the six is yellow ---
  await fresh();
  await script({ delay: 50, result: { rows: GREEN } });
  await open();
  await waitChecked();
  check("C22: the pedal's question alone: first of the lines", (await page()).rows[0].startsWith("not yet | Pedal or key | Did someone show you") && (await page()).rows[1].startsWith("ok | Sound"), JSON.stringify((await page()).rows));
  await ev(`const b = document.getElementById("h-stop"); b.focus(); b.click(); return true`);
  check("C22: answered, it goes back to its place and keeps the focus", (await page()).rows[4].startsWith("ok | Pedal or key") && (await page()).band === "Everything's ready." && (await ev(`return document.activeElement.id`)) === "h-stop", JSON.stringify(await page()));
  const lines = () => ev(`const y = (id) => { const e = document.getElementById(id); return e.checkVisibility() ? Math.round(e.getBoundingClientRect().top) : null; }; return { band: document.getElementById("h-top-line").textContent, rows: y("h-rows"), pass: y("h-pass"), tech: y("h-hidden") }`);
  const checkedWith = async (o) => { await script(o); await click("#h-again"); await sleep(100); await waitChecked(); return lines(); };
  const slow = await checkedWith({ result: { pass_p95: 3500 } });
  check("C22: a slow PC alone: its line stands above the green ones", slow.band === "Read these lines first. Then you're ready." && slow.pass !== null && slow.pass < slow.rows, JSON.stringify(slow));
  await shot("check-slow-pc-alone");
  const low = await checkedWith({ result: { rows: APP_RED } });
  check("C22: with a red line it stands under the lines", low.pass > low.rows, JSON.stringify(low));
  const tech = await checkedWith({ result: { rows: GREEN, pass_p95: 800, hidden: [["pending_reboot", 1, 1]] } });
  check("C22: a tech lead's line alone: its part is open", tech.band === "Read these lines first. Then you're ready." && tech.tech !== null && tech.pass > tech.rows, JSON.stringify(tech));
  await shot("check-tech-lead-alone");

  // --- C23: an app that voxxa connects to is saved and does not answer: nothing starts, whichever way it is asked for ---
  const keysOnly = (f) => ev(`localStorage.setItem("voxxa.presenterForm", JSON.stringify(${JSON.stringify(f)})); Object.assign(__mock.st, { connectError: "refused", emitted: [], presenter: { kind: "keystroke", display_name: "Keystroke (any app)", connected: true } }); return true`);
  const tray = () => ev(`__mock.emit("tray-listen"); return true`), deck = () => ev(`__mock.emit("gate-check", { ticket: 81 }); return true`);
  for (const kind of ["pro_presenter7_rest", "pro_presenter7_ws", "open_lp_v2", "open_song"]) {
    const got = [];
    for (const [what, begin, into] of [["Songs", fresh, open], ["the big button", fresh, async () => { await click("#s-advanced"); await click("#listen-btn"); }], ["the tray", fresh, tray], ["a Stream Deck", fresh, deck], ["the tray in Manual", manual, tray], ["a Stream Deck in Manual", manual, deck]]) {
      await begin();
      await script({ delay: 50, result: { rows: GREEN } });
      await keysOnly({ kind, host: "127.0.0.1", port: 5505 });
      await into();
      const red = (await waitFor(`return document.getElementById("h-top-line")?.textContent === ${JSON.stringify(ONE)}`, 3000)) && !(await page()).start, told = await verdicts();
      await ev(`document.getElementById("h-start")?.click(); return true`);
      await sleep(200);
      if (!red || (await starts()) !== 0 || told.map((x) => x.ready).join() !== (into === deck ? "false" : "")) got.push(`${what}: ${await starts()} starts ${JSON.stringify(told)}`);
    }
    check(`C23: ${kind} was not reached: no way starts voxxa on arrow keys`, got.length === 0, got.join(" || "));
  }
  await shot("check-app-not-reached");
  await fresh();
  await script({ delay: 50, result: { rows: GREEN } });
  await keysOnly({ kind: "keystroke", keystroke_profile: "easy_worship" });
  await open();
  await waitChecked();
  await click("#h-start");
  check("C23: an app that is meant to get key presses starts as it did", await waitFor(`return __mock.st.running`, 3000), JSON.stringify(await page()));
  await ev(`__mock.st.connectError = null; return true`);

  // --- C24: the chosen microphone is not plugged in when voxxa opens, and is there later: voxxa listens to that one or to none ---
  const STAGE = "Placeholder stage input";
  await fresh(STAGE);
  await script({ delay: 50, result: { rows: GREEN } });
  check("C24: the program has the chosen input's name from the start", (await ev(`return __mock.st.device`)) === STAGE, await ev(`return String(__mock.st.device)`));
  await open();
  await waitChecked();
  await click("#h-start");
  const lost = "I couldn't start. I can't find the microphone you chose. Check its cable to this PC, then try again.";
  check("C24: a start without it says so, once, and listens to no other", (await waitFor(`return [...document.querySelectorAll(".toast-error")].some((t) => t.textContent.includes(${JSON.stringify(lost)}) && !t.textContent.includes("“Let voxxa change slides”"))`, 3000)) && !(await ev(`return __mock.st.running`)), await ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" || ") + " | hears " + __mock.st.hears`));
  await shot("chosen-microphone-missing");
  await click("#s-advanced");
  await click('.tab[data-tab="settings"]');
  check("C24: Settings names the input that is chosen, though it is not plugged in", await waitFor(`return document.getElementById("select-device").value === ${JSON.stringify(STAGE)}`, 3000), await ev(`return document.getElementById("select-device").value`));
  await click("#s-simple");
  await ev(`__mock.st.devices = [...__mock.st.devices, ${JSON.stringify(STAGE)}]; return true`);
  await open();
  await waitChecked();
  await click("#h-start");
  check("C24: plugged in after that, a start listens to it", (await waitFor(`return __mock.st.running`, 3000)) && (await ev(`return __mock.st.hears`)) === STAGE, await ev(`return String(__mock.st.hears)`));
  await click("#s-advanced");
  await click('.tab[data-tab="home"]');
  await click('.tab[data-tab="settings"]');
  await sleep(300);
  check("C24: opening Settings while voxxa listens is no change of microphone", !(await ev(`return __mock.st.micChanged`)) && (await ev(`return document.querySelectorAll("#select-device option:checked").length === 1 && [...document.getElementById("select-device").options].filter((o) => o.value === ${JSON.stringify(STAGE)}).length === 1`)), await ev(`return String(__mock.st.micChanged)`));

  // --- C9: both sizes, both looks ---
  await fresh();
  await script({ delay: 4000 });
  await open();
  for (const name of ["dark", "day"]) {
    await look(name);
    await metrics(210, 300, 2);
    await sleep(150);
    check(`C9 (${name}): no sideways scroll at 210 × 300 while checking`, await ev(`const h = document.getElementById("health"); return h.scrollWidth <= h.clientWidth`), await ev(`const h = document.getElementById("health"); return h.scrollWidth + " of " + h.clientWidth`));
    await shot(`check-${name}-210-checking`);
    await metrics(420, 600, 1);
    await sleep(100);
    if (name === "day") await shot("check-day-420-checking");
  }
  p = await page();
  check("C9 (day): the band is the Day surface with an idle dot", p.band === BAND && p.bg === (await token("--surface")) && p.dot === (await token("--idle")), JSON.stringify(p));
  await look("dark");
  await click("#h-close");
  await script({ delay: 50 });

  // --- S1: the cards over the page. In Day they have the Simple page's own card edge; in dark, the edge they had ---
  const CARDS = ["#firstrun .fr-card", "#help .fr-card", "#resume .card", "#suggest .card", "#off-confirm .card", "#rehearsal .card", "#diag-overlay .modal-card"];
  const edge = (sel) => ev(`const s = getComputedStyle(document.querySelector(${JSON.stringify(sel)})); return [s.borderTopWidth, s.borderTopStyle, s.borderTopColor, s.borderRadius, s.boxShadow].join(" | ")`);
  await look("day");
  const own = await edge(".s-status");
  for (const sel of CARDS) check(`(day) ${sel} has the status card's edge, corners and shadow`, (await edge(sel)) === own && own.includes(await token("--text")), `${await edge(sel)} against ${own}`);
  await look("dark");
  for (const sel of CARDS) check(`(dark) ${sel} keeps its thin edge and even corners`, (await edge(sel)).startsWith(`1px | solid | ${await token("--border")} | 12px | `), await edge(sel));

  // --- S5: at 210 × 300 every card stays inside the window, and what does not fit scrolls ---
  await ev(`document.getElementById("resume-line").textContent = "Placeholder line of a slide that runs on a little"; return true`);
  for (const name of ["day", "dark"]) {
    await look(name);
    await metrics(210, 300, 2);
    for (const box of ["resume", "suggest", "off-confirm", "rehearsal", "diag-overlay"]) {
      const got = await ev(`const o = document.getElementById("${box}"), c = o.firstElementChild; o.hidden = false; c.scrollTop = 0; const r = c.getBoundingClientRect(), q = c.firstElementChild.getBoundingClientRect(); c.scrollTop = 1e4; const last = [...c.querySelectorAll("button")].pop().getBoundingClientRect(); return { top: Math.round(r.top), bottom: Math.round(r.bottom), first: Math.round(q.top), last: Math.round(last.bottom) }`);
      await sleep(100);
      if (box === "resume" || box === "diag-overlay") await shot(`${box}-${name}-210`);
      await ev(`document.getElementById("${box}").hidden = true; return true`);
      check(`(${name}) #${box} fits at 210 × 300, its first line and last button in reach`, got.top >= 0 && got.bottom <= 300 && got.first >= 0 && got.last <= 300, JSON.stringify(got));
    }
    await metrics(420, 600, 1);
  }
  await look("dark");

  // --- C25: a hand-back whose check ran out of time: the page says so at once, and no second check keeps the person waiting ---
  for (const [what, into, told] of [["a Stream Deck", () => ev(`__mock.emit("gate-check", { ticket: 91 }); return true`), "91 false true"], ["the big button", () => click("#run-stop"), ""]]) {
    await manual();
    await sleep(800); // a press within a second of the flip was meant for STOP
    await script({ delay: 300, error: "check_timed_out" });
    await ev(`__mock.st.emitted = []; return true`);
    const ran = await calls("check_ready");
    await into();
    const said = await waitFor(`return !!document.getElementById("health")?.checkVisibility() && document.getElementById("h-rows").textContent.includes("The check didn't finish. Press “Check again”.")`, 3000);
    await sleep(800);
    const answers = (await verdicts()).map((x) => `${x.ticket} ${x.ready} ${x.timed_out}`).join();
    check(`C25: the check of ${what} ran out of time: one check, and the page says it`, said && (await calls("check_ready")) === ran + 1 && (await starts()) === 0 && answers === told, `${said}, ${(await calls("check_ready")) - ran} checks, ${await starts()} starts, ${answers}`);
  }
  await script({ delay: 50, error: null, result: { rows: GREEN } });
  await click("#h-again");
  await waitChecked();
  await click("#h-start");
  check("C25: “Check again” there runs one, and its button lets voxxa back", await waitFor(`return __mock.st.running && __mock.st.following === 0 && !document.getElementById("health").checkVisibility()`, 3000), JSON.stringify(await page()));
}
