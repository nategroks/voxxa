// The set-up guide's rows (first-run flow), cut out of e2e.mjs and check_rows.mjs as they stood, so a
// change to the guide touches this file alone. e2e.mjs calls each function where its rows were, on the page as the rows before
// left it, so their order counts. Placeholder words only.
const SONGS = [1, 2, 3].map((n) => ({ title: `Placeholder song ${n}`, slides: [1, 2].map((k) => ({ text: `Song ${n} line ${k}`, section: `Verse ${k}` })) }));
const stepShown = (waitFor) => (n) => waitFor(`return document.getElementById("fr-step").textContent === "Step ${n} of 4"`, 3000);
// A choice in one of the guide's lists, as a person makes it: the list tells the page.
const choose = async ({ ev, waitFor }, id, text) => {
  await waitFor(`return !!document.getElementById("${id}")`, 3000);
  await ev(`const e = document.getElementById("${id}"); [...e.options].find((o) => o.textContent === ${JSON.stringify(text)}).selected = true; e.dispatchEvent(new Event("change")); return true`);
};

export async function firstOpen({ ev, click, waitFor, load, shot, check, visible, calls, keyOnBody }) {
  // 1. Fresh profile: the first-run flow opens over Simple mode.
  await load();
  check("first run opens on a fresh profile", await visible("#firstrun"));
  check("first run step 1 is the microphone", (await ev(`return document.getElementById("fr-title").textContent`)) === "Let me hear the singers");
  check("the guide begins with who speaks, above the title", (await ev(`const e = document.getElementById("fr-hello"), t = document.getElementById("fr-title"); return !!e && e.checkVisibility() && e.getBoundingClientRect().bottom <= t.getBoundingClientRect().top && e.textContent`)) === "I'm voxxa. I listen to the singing and teaching, and change the slides for you.");
  check("Skip is visible on step 1", await visible("#fr-skip"));
  await waitFor(`return !!document.querySelector("#fr-extra button")`, 3000);
  const fits = () => ev(`const c = document.querySelector("#firstrun .fr-card"); return c.scrollHeight + " in " + c.clientHeight + " of " + innerWidth + " x " + innerHeight + (c.scrollHeight <= c.clientHeight + 1 ? " fits" : "")`);
  check("step 1 fits the window, with its buttons in sight", (await fits()).endsWith("fits"), await fits());
  await shot("01-first-run-device");
  await click("#fr-skip");
  check("Skip closes it", !(await visible("#firstrun")));
  check("Skip is remembered", (await ev(`return localStorage.getItem("voxxa.firstLaunchDone")`)) === "1");
  const stageAfterSkip = await calls("toggle_stage_display");
  await keyOnBody("s");
  await new Promise((r) => setTimeout(r, 300));
  check("guide closed: s reaches main.js again", (await calls("toggle_stage_display")) === stageAfterSkip + 1);
  await keyOnBody("s"); // close the stage window again
}

export async function guide({ ev, click, clickButton, waitFor, load, shot, sleep, check, visible, calls, checkOpen, onlySimple, space, keyOnBody, setlist }) {
  // 3. Reload: the first run stays closed; re-open it from Advanced.
  await load();
  check("first run remembered after reload", !(await visible("#firstrun")));
  await onlySimple("after a reload");
  await click("#s-advanced");
  check("Advanced: one click shows the old window", (await visible("#app")) && !(await visible("#simple")));
  await click("#s-guide");
  check("Set-up re-opens the first run", await visible("#firstrun"));

  // The guide stops main.js's shortcut keys wherever focus is.
  const stageBefore = await calls("toggle_stage_display");
  const startsBeforeBody = await calls("start_listening");
  await keyOnBody(" ");
  await keyOnBody("s");
  await new Promise((r) => setTimeout(r, 300));
  check("guide open, focus on the page: Space starts nothing", (await calls("start_listening")) === startsBeforeBody && !(await ev(`return __mock.st.running`)));
  check("guide open, focus on the page: s opens no stage window", (await calls("toggle_stage_display")) === stageBefore);

  // 4. First-run flow: microphone.
  check("the real inputs first, Default last", (await waitFor(`return [...document.querySelectorAll("#fr-device option")].map((o) => o.textContent).join("|")`)) === "Choose…|Desk USB input|Laptop microphone|Default");
  await choose({ ev, waitFor }, "fr-device", "Desk USB input");
  const startsBeforeSpace = await calls("start_listening");
  await space("#fr-next"); // Space presses Next; it must not reach main.js's Listen shortcut
  check("Space on Next: step 2", await waitFor(`return document.getElementById("fr-step").textContent === "Step 2 of 4"`));
  check("who speaks is said once, on step 1", (await ev(`return !!document.getElementById("fr-hello")`)) && !(await visible("#fr-hello")));
  check("Skip is visible on step 2", await visible("#fr-skip"));
  check("Space on Next: no start_listening", (await calls("start_listening")) === startsBeforeSpace && !(await ev(`return __mock.st.running`)));
  check("device saved for Settings", (await waitFor(`return localStorage.getItem("voxxa.audioDevice")`)) === '"Desk USB input"');
  check("select_audio_device called with it", await ev(`return __mock.calls.some((c) => c.cmd === "select_audio_device" && c.args.device === "Desk USB input")`));

  // Presenter: nothing found first, then the mock app.
  check("presenter step: nothing found asks which app it is", await waitFor(`return document.getElementById("fr-msg").textContent === "I can't find your slides app. Open it and press “Search again”, or choose it here."`, 3000));
  await shot("04-first-run-no-presenter");
  await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "127.0.0.1", port: 1025, name: "ProPresenter on this computer", source: "localhost" }]; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("presenter step: app found", await waitFor(`return !!document.querySelector("#fr-extra .discovered-row")`, 3000));
  await shot("05-first-run-presenter-found");
  await click("#fr-extra .discovered-row");
  check("connect_presenter called with the found app", await waitFor(`return __mock.calls.some((c) => c.cmd === "connect_presenter" && c.args.args.port === 1025)`));
  check("presenter form saved for Settings", JSON.parse(await ev(`return localStorage.getItem("voxxa.presenterForm")`) || "{}").kind === "pro_presenter7_rest");
  await click("#fr-next");

  // Model: download Tiny with progress.
  check("Skip is visible on step 3", await visible("#fr-skip"));
  check("model step offers the download", await waitFor(`return document.getElementById("fr-msg").textContent === "I need one file so I can understand singing and teaching. Press “Download”. You only do this once."`));
  await clickButton("#fr-extra", /^Download$/);
  check("progress bar shown", await waitFor(`return !!document.querySelector("#fr-extra progress")`));
  check("model ready after download", await waitFor(`return /^I have the file\. Press “Next”\.$/.test(document.getElementById("fr-msg").textContent)`, 3000));
  check("download_model called for Tiny", await ev(`return __mock.calls.some((c) => c.cmd === "download_model" && c.args.modelName === "Tiny")`));
  await shot("06-first-run-model-ready");
  await click("#fr-next");

  // Test: songs first, then a silent test (fail), then a test with sound and words (pass).
  check("Skip is visible on step 4", await visible("#fr-skip"));
  check("test step asks for songs first", await waitFor(`return /^I need today's songs first\. Press “Choose song files”\.$/.test(document.getElementById("fr-msg").textContent)`));
  await shot("07-first-run-needs-songs");
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true }; return true`);
  await ev(`const input = document.getElementById("file-input"); const dt = new DataTransfer();
    dt.items.add(new File([${JSON.stringify(JSON.stringify(setlist))}], "placeholder.json", { type: "application/json" }));
    input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  check("songs loaded through the existing file input", await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000));
  const front = () => waitFor(`return document.querySelector("#fr-extra p")?.textContent`, 2000);
  await ev(`window.__form = localStorage.getItem("voxxa.presenterForm"); return true`);
  // The app that was set up, by its name; with any app's arrow keys nobody told voxxa which app that is.
  for (const [profile, name] of [["easy_worship", "EasyWorship"], ["universal", "your slides app"]]) {
    await ev(`localStorage.setItem("voxxa.presenterForm", '{"kind":"keystroke","keystroke_profile":"${profile}"}'); return true`);
    await click("#fr-back");
    await waitFor(`return /^I have the file/.test(document.getElementById("fr-msg").textContent)`, 3000);
    await click("#fr-next");
    check(`key presses: click the top of ${name}'s window`, (await front()) === `Right after you start, click the top of ${name}'s window. I can only change slides while it's in front.`, await front());
  }
  await ev(`localStorage.setItem("voxxa.presenterForm", window.__form); __mock.st.presenter = { kind: "pro_presenter7_rest", display_name: "ProPresenter 7.9+ (REST API)", connected: true }; return true`);
  const startsBeforeTest = await calls("start_listening");
  await clickButton("#fr-extra", /20-second/);
  check("The guide's test opens the check above the guide; 0 starts until its button", (await checkOpen()) && (await ev(`return !!document.querySelector("#firstrun #health")`)) && (await calls("start_listening")) === startsBeforeTest);
  await shot("08a-first-run-test-check");
  await click("#h-start");
  check("test starts listening after the check's big button", await waitFor(`return __mock.st.running`, 2000));
  await shot("08-first-run-test-running");
  const stopsDuringTest = await calls("stop_listening");
  const stageDuringTest = await calls("toggle_stage_display");
  await keyOnBody(" ");
  await keyOnBody("s");
  await new Promise((r) => setTimeout(r, 300));
  check("20-second test, focus on the page: Space does not stop it", (await ev(`return __mock.st.running`)) && (await calls("stop_listening")) === stopsDuringTest);
  check("20-second test, focus on the page: s opens no stage window", (await calls("toggle_stage_display")) === stageDuringTest);
  check("silent test fails", await waitFor(`return document.getElementById("firstrun").dataset.verdict === "fail"`, 25000), await ev(`return document.getElementById("fr-msg").textContent`));
  check("test stopped listening", !(await ev(`return __mock.st.running`)) && (await calls("stop_listening")) === 1);
  await shot("09-first-run-test-silent-fail");
  // Try again, then Back on the check: the step again with its button, and nothing started.
  const startsBeforeBack = await calls("start_listening");
  await clickButton("#fr-extra", /^Try again$/);
  await checkOpen();
  await click("#h-close");
  check("Back from the check: the test's step again, nothing started", (await waitFor(`return !document.getElementById("health").checkVisibility() && [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000)) && (await calls("start_listening")) === startsBeforeBack && !(await ev(`return __mock.st.running`)));
  // A start that is refused after a while (the device is busy): "didn't start", nothing listening.
  await ev(`__mock.st.startDelay = 1600; __mock.st.startError = "I need to check everything first. Press “Let voxxa change slides” and I'll do that."; return true`);
  await clickButton("#fr-extra", /20-second/);
  await checkOpen();
  await click("#h-start");
  check("slow refused start: didn't start", await waitFor(`return document.getElementById("firstrun").dataset.verdict === "fail" && /didn't start/.test(document.getElementById("fr-msg").textContent)`, 8000), await ev(`return document.getElementById("fr-msg").textContent`));
  const notice = await ev(`return [...document.querySelectorAll(".toast-error")].map((t) => t.textContent).join(" | ")`);
  check("slow refused start: the notice names no button that is not in the guide, and the guide stays in front", notice === "I couldn't start. I need to check everything first." && !(await visible("#health")), notice);
  await sleep(1000);
  check("slow refused start: nothing listening", !(await ev(`return __mock.st.running`)) && !(await ev(`return document.getElementById("listen-btn").classList.contains("active")`)));
  // A start slower than a second (some USB or Bluetooth inputs): the test waits for it, runs,
  // and stops it; nothing is left listening after the verdict.
  await ev(`__mock.st.startError = null; delete document.getElementById("firstrun").dataset.verdict; return true`);
  const stopsBeforeSlow = await calls("stop_listening");
  await ev(`const msg = document.getElementById("fr-msg"); window.__said = [];
    new MutationObserver(() => window.__said.push([msg.textContent, __mock.st.running])).observe(msg, { childList: true }); return true`);
  await clickButton("#fr-extra", /^Try again$/);
  await checkOpen();
  await click("#h-start");
  check("slow start: the test waits for it", await waitFor(`return document.getElementById("firstrun").dataset.verdict === "fail"`, 30000) && !/didn't start/.test(await ev(`return document.getElementById("fr-msg").textContent`)), await ev(`return document.getElementById("fr-msg").textContent`));
  const said = await ev(`return window.__said`);
  check("slow start: “Starting…” until voxxa listens, and only then the 20 seconds", said[0][0] === "Starting…" && !said[0][1]
    && said[1][0] === "Listening… 20 s" && said.every(([text, running]) => running || !/^Listening/.test(text)), said.slice(0, 3));
  await sleep(2500);
  check("slow start: nothing listening after the verdict", !(await ev(`return __mock.st.running`)) && !(await ev(`return document.getElementById("listen-btn").classList.contains("active")`)) && (await calls("stop_listening")) === stopsBeforeSlow + 1);
  // An app that is moved step by step: the first song is only noted, no key goes out, so this is no slide change.
  const sing = async (move) => { for (let i = 0; i < 6; i++) { await sleep(1500); await ev(`__mock.hear(0.2, "alpha bravo"); ${i === 3 ? move : ""}return true`); } };
  const verdict = (v) => waitFor(`return document.getElementById("firstrun").dataset.verdict === "${v}"`, 25000);
  await ev(`__mock.st.startDelay = 300; delete document.getElementById("firstrun").dataset.verdict; return true`);
  await clickButton("#fr-extra", /^Try again$/);
  await checkOpen();
  await click("#h-start");
  await waitFor(`return __mock.st.running`, 2000);
  await sing("__mock.goto(0, false); ");
  check("a first song that is only noted: not passed", (await verdict("fail")) && (await ev(`return document.getElementById("fr-msg").textContent`)) === "I knew the song, but the slide didn't change. Press “Try again”, then click on your slides app right away.", await ev(`return document.getElementById("fr-msg").textContent`));
  await clickButton("#fr-extra", /^Try again$/);
  await checkOpen();
  await click("#h-start");
  await waitFor(`return __mock.st.running`, 2000);
  // Sound, words, and the conductor's slide change reaching the presenter (slide-advanced).
  await sing("__mock.goto(0); ");
  check("test with sound and words passes, and asks what the big screen shows", (await verdict("pass")) && (await ev(`return document.getElementById("fr-msg").textContent`)) === "I heard the song. Is its slide on the big screen? Then you're ready. If not, press “Try again”.", await ev(`return document.getElementById("fr-msg").textContent`));
  check("the good end: “Try again” and “Finish”", (await ev(`return [document.getElementById("fr-extra").textContent, document.getElementById("fr-next").textContent].join("|")`)) === "Try again|Finish");
  check("no heard text shown in the verdict", !(await ev(`return document.getElementById("firstrun").textContent.includes("alpha bravo")`)));
  await shot("10-first-run-test-pass");
  await click("#fr-next");
  check("Finish closes the first run", !(await visible("#firstrun")) && (await ev(`return localStorage.getItem("voxxa.firstLaunchDone")`)) === "1");
  check("Finish lets Tab back into Simple mode", !(await ev(`return document.getElementById("simple").inert`)));
  await click("#s-simple");
}

export async function worshipToolsFound({ ev, click, clickButton, waitFor, shot, check, WT }) {
  const WT_SAYS = "I found WorshipTools Presenter, your slides app. During the service, keep its window in front. I only work while it's there.";
  const wtConnects = () => ev(`return __mock.calls.filter((c) => c.cmd === "connect_presenter" && c.args.args.kind === "keystroke" && c.args.args.keystroke_profile === "worship_tools_presenter" && !("host" in c.args.args)).length`);
  // Connect is refused while voxxa follows, so section 8's session ends before the guide connects.
  await ev(`__mock.st.running = false; __mock.st.found = [${JSON.stringify(WT)}]; return true`);
  await click("#s-advanced");
  await click("#s-guide");
  await click("#fr-next");
  check("WorshipTools: step 2 names it in plain words", await waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(WT_SAYS)}`, 3000), await ev(`return document.getElementById("fr-msg").textContent`));
  check("WorshipTools: used at once with its key profile, no host", (await wtConnects()) === 1 && (await ev(`return __mock.st.presenter.capabilities.can_blank`)) === false);
  check("WorshipTools: saved for the next start", JSON.stringify(JSON.parse(await ev(`return localStorage.getItem("voxxa.presenterForm")`))) === JSON.stringify({ kind: "keystroke", keystroke_profile: "worship_tools_presenter" }));
  await shot("27-first-run-worshiptools-found");
  // Found next to a network app: a pick, its button without host:port, and the same sentence.
  await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "127.0.0.1", port: 1025, name: "ProPresenter on this computer", source: "localhost" }, ${JSON.stringify(WT)}]; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("WorshipTools next to another app: a pick", (await waitFor(`return [...document.querySelectorAll("#fr-extra .discovered-row")].map((b) => b.textContent).join("|")`, 3000)) === "ProPresenter on this computer · 127.0.0.1:1025|WorshipTools Presenter");
  await clickButton("#fr-extra", /^WorshipTools Presenter$/);
  check("WorshipTools picked: the same sentence", await waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(WT_SAYS)}`, 2000) && (await wtConnects()) === 2);
  await click("#fr-skip");
}

export async function cardBeingTried({ ev, click, waitFor, check, visible }) {
  // The card is tried with the file, so the guide's step about the file is over by then, and offers nothing meanwhile.
  await ev(`__mock.st.gettingReady = 1500; return true`);
  if (await visible("#simple")) await click("#s-advanced");
  await click("#s-guide");
  for (const step of [2, 3]) { await click("#fr-next"); await waitFor(`return document.getElementById("fr-step").textContent === "Step ${step} of 4"`, 3000); }
  check("ears: the set-up guide has the file and offers no other model meanwhile", (await waitFor(`return /^I have the file\\./.test(document.getElementById("fr-msg").textContent)`, 3000)) && (await ev(`return document.querySelectorAll("#fr-extra button").length`)) === 0, await ev(`return document.getElementById("fr-msg").textContent`));
  await ev(`__mock.st.gettingReady = null; return true`);
  await click("#fr-skip");
}

export async function sizes({ ev, click, clickButton, waitFor, load, shot, sleep, check, visible, style, metrics, tall, reachable, loadSetlist, freshProfile }) {
  const frStep = stepShown(waitFor);
  // The first run, every step, at 420 px and at 200 % (two shots at 200 %: the card's top and its actions row); Next at 200 % on
  // steps 1 and 2 and Skip at the end pass the click guard; the 20-second test button is reachable by scrolling the card.
  const frShots = async (name) => { await shot(`guide-420-${name}`); await metrics(210, 300, 2); await sleep(200); await ev(`document.querySelector("#firstrun .fr-card").scrollTop = 0; return true`); await shot(`guide-200pct-${name}-top`); await ev(`document.querySelector("#firstrun .fr-card").scrollTop = 1e4; return true`); await shot(`guide-200pct-${name}-actions`); await metrics(420, 600, 1); await sleep(200); };
  await freshProfile();
  await load();
  await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "localhost", port: 1025, name: "ProPresenter on this computer", source: "localhost" }]; return true`);
  await choose({ ev, waitFor }, "fr-device", "Desk USB input");
  await tall("the first run, step 1");
  // The lockup on a light tile above the heading, on the first open's device step only.
  check("The lockup tile shows on the first open's device step, on the light tile", (await visible("#fr-lockup")) && (await style("#fr-lockup", "backgroundColor")) === "rgb(229, 237, 238)", await style("#fr-lockup", "backgroundColor"));
  check("The tile sits above the step line and the heading", await ev(`const t = document.getElementById("fr-lockup").getBoundingClientRect(), s = document.getElementById("fr-step").getBoundingClientRect(); return t.bottom <= s.top`));
  await frShots("step-1");
  await metrics(210, 300, 2);
  await click("#fr-next");
  check("200 %: Next on step 1 passes the click guard, step 2 shows", await frStep(2));
  await metrics(420, 600, 1);
  check("the first run, step 2: the found app", await waitFor(`return !!document.querySelector("#fr-extra .discovered-row")`, 4000));
  check("The tile is gone on step 2", !(await visible("#fr-lockup")));
  await tall("the first run, step 2");
  await frShots("step-2");
  await click("#fr-extra .discovered-row");
  await metrics(210, 300, 2);
  await click("#fr-next");
  check("200 %: Next on step 2 passes the click guard, step 3 shows", await frStep(3));
  await metrics(420, 600, 1);
  await waitFor(`return document.getElementById("fr-msg").textContent === "I need one file so I can understand singing and teaching. Press “Download”. You only do this once."`);
  await tall("the first run, step 3");
  await frShots("step-3");
  await clickButton("#fr-extra", /^Download$/);
  check("the first run, step 3: the model downloads", await waitFor(`return /^I have the file\. Press “Next”\.$/.test(document.getElementById("fr-msg").textContent)`, 4000));
  await click("#fr-next");
  check("the first run, step 4 asks for songs", await frStep(4) && (await waitFor(`return /^I need today's songs first\. Press “Choose song files”\.$/.test(document.getElementById("fr-msg").textContent)`)));
  await loadSetlist();
  check("the first run, step 4: the 20-second test button", await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000));
  await tall("the first run, step 4");
  await frShots("step-4");
  await metrics(210, 300, 2);
  check("200 %: the 20-second test button is reachable by scrolling the card", await reachable("#fr-extra .primary-btn"));
  check("200 %: the actions row wraps inside the card, Next at the right edge", await ev(`const c = document.querySelector("#firstrun .fr-card").getBoundingClientRect(), n = document.getElementById("fr-next").getBoundingClientRect(), b = document.getElementById("fr-back").getBoundingClientRect(); return n.right <= c.right && n.top >= b.bottom`));
  await click("#fr-skip");
  check("200 %: Skip passes the click guard and closes the guide", !(await visible("#firstrun")));
  await metrics(420, 600, 1);
}

export async function resumes({ ev, click, waitFor, load, check, visible, walkIs, reset }) {
  const frStep = stepShown(waitFor);
  // A relaunch with the device and the app saved and the guide unfinished reopens at step 3 (the first step whose key
  // was never written); Back on steps 2-4 runs the step before again; step 1 has no Back; the Set-up link opens at step 1;
  // the step-2 Tab walk is the step's own button → Back → Skip → Next.
  await ev(`localStorage.removeItem("voxxa.firstLaunchDone"); localStorage.removeItem("voxxa.lastModel"); return true`);
  await load();
  check("A relaunch with the device and the app saved reopens at step 3", (await visible("#firstrun")) && (await frStep(3)) && (await ev(`return localStorage.getItem("voxxa.audioDevice") !== null && localStorage.getItem("voxxa.presenterForm") !== null`)), await ev(`return document.getElementById("fr-step").textContent`));
  check("Step 3 shows Back", await visible("#fr-back"));
  await click("#fr-back");
  check("Back from step 3 shows step 2, which searches again", (await frStep(2)) && (await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /^Search again$/.test(b.textContent))`, 4000)));
  await reset();
  await walkIs("the first run step 2: the list → the step's button → Back → Skip → Next", ["fr-app", "Search again", "fr-back", "fr-skip", "fr-next"]);
  await click("#fr-back");
  check("Back from step 2 shows step 1, which has no Back", (await frStep(1)) && !(await visible("#fr-back")));
  await click("#fr-skip");
  await click("#s-advanced");
  await click("#s-guide");
  check("The Set-up link opens at step 1 after setup", (await visible("#firstrun")) && (await frStep(1)));
  check("No tile for a returning tech lead (the guide link after setup)", !(await visible("#fr-lockup")));
  await click("#fr-skip");
  await click("#s-simple");
}

// Step 1: a wrong input is silent until Sunday, so nobody gets one they did not choose.
export async function inputs({ ev, click, clickButton, waitFor, load, shot, sleep, check, reset, walkIs }) {
  const frStep = stepShown(waitFor), at = (name) => choose({ ev, waitFor }, "fr-device", name);
  const list = () => ev(`const e = document.getElementById("fr-device"); return e && { chosen: e.selectedOptions[0].textContent, all: [...e.options].map((o) => o.textContent).join("|"), next: !document.getElementById("fr-next").disabled }`);
  const is = async (want) => { await waitFor(`return !!document.querySelector("#fr-extra button")`, 3000); return JSON.stringify(await list()) === JSON.stringify(want); };
  const says = (text) => waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(text)}`, 3000);
  const saved = () => ev(`return localStorage.getItem("voxxa.audioDevice")`);
  const taken = () => ev(`return JSON.stringify(__mock.calls.filter((c) => c.cmd === "select_audio_device").map((c) => c.args.device))`);
  const NONE = "I can't find a sound board or microphone. Ask your sound person to plug one into this PC. Then press “Search again”.";
  const open = async (devices) => { await ev(`__mock.st.devices = ${JSON.stringify(devices)}; return true`); await click("#s-guide"); };
  await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); return true`);
  await load();
  await click("#s-advanced");
  const TWO = "Choose…|Desk USB input|Laptop microphone|Default";
  await open(["Desk USB input", "Laptop microphone"]);
  check("inputs: none is chosen for the person, and Next waits", await is({ chosen: "Choose…", all: TWO, next: false }), JSON.stringify(await list()));
  check("focus: the guide opens with nothing focused", (await ev(`return document.activeElement === document.body`)), await ev(`return document.activeElement.id`));
  check("inputs: says where to listen", await says("Choose your sound board in this list. Not sure which one it is? Ask your sound person. No sound board? Choose a microphone."));
  check("inputs: the list has a name and the sentence as its description", await ev(`const e = document.getElementById("fr-device"); return e.getAttribute("aria-labelledby") === "fr-title" && e.getAttribute("aria-describedby") === "fr-msg"`));
  await shot("64-first-run-inputs");
  await reset();
  await walkIs("the first run step 1, nothing chosen: the list → Search again → Skip", ["fr-device", "Search again", "fr-skip"]);
  await at("Default");
  check("inputs: Default can be chosen", await is({ chosen: "Default", all: TWO, next: true }), JSON.stringify(await list()));
  // The keyboard: a step drawn again takes the pressed button with it, and Tab goes on from the step's title.
  const press = (sel) => ev(`const e = ${sel}; e.focus(); e.click(); return true`), focused = () => ev(`return document.activeElement.id`);
  await press(`document.querySelector("#fr-extra button")`);
  check("focus: Search again goes with its step: the focus is on the title", (await focused()) === "fr-title", await focused());
  await is({ chosen: "Choose…", all: TWO, next: false });
  check("focus: and it stays there once the list is in", (await focused()) === "fr-title", await focused());
  await walkIs("the first run step 1 after Search again", ["fr-device", "Search again", "fr-skip"]);
  await at("Default");
  await press(`document.getElementById("fr-next")`);
  check("inputs: Default is saved as before", (await frStep(2)) && (await saved()) === '""' && (await taken()) === "[null]", `${await saved()} ${await taken()}`);
  check("focus: Next keeps it", (await focused()) === "fr-next", await focused());
  await press(`document.getElementById("fr-back")`);
  check("focus: Back into step 1, which has none: the focus is on the title", (await focused()) === "fr-title", await focused());
  check("inputs: a saved Default is no choice: the list asks again", await is({ chosen: "Choose…", all: TWO, next: false }), JSON.stringify(await list()));
  await at("Laptop microphone");
  await click("#fr-next");
  await frStep(2);
  await click("#fr-back");
  check("inputs: a saved one is still chosen", await is({ chosen: "Laptop microphone", all: TWO, next: true }), JSON.stringify(await list()));
  await click("#fr-skip");
  // One single input: chosen by itself, saved by Next.
  await ev(`localStorage.removeItem("voxxa.audioDevice"); return true`);
  await open(["Laptop microphone"]);
  check("inputs: a single one is chosen by itself", await is({ chosen: "Laptop microphone", all: "Choose…|Laptop microphone|Default", next: true }), JSON.stringify(await list()));
  await click("#fr-next");
  check("inputs: and Next saves it", (await frStep(2)) && (await saved()) === '"Laptop microphone"', await saved());
  await click("#fr-skip");
  // The guide closed while Next's answer is on its way: the choice stands, and no step opens or looks for an app behind it.
  await ev(`localStorage.removeItem("voxxa.audioDevice"); __mock.st.inputDelay = 700; return true`);
  const looked = await ev(`return __mock.calls.filter((c) => c.cmd === "discover_presenters").length`);
  const step1 = () => ev(`return document.getElementById("fr-step").textContent + ", looked for an app " + (__mock.calls.filter((c) => c.cmd === "discover_presenters").length - ${looked}) + " times"`);
  await open(["Laptop microphone"]);
  await is({ chosen: "Laptop microphone", all: "Choose…|Laptop microphone|Default", next: true });
  await click("#fr-next");
  await click("#fr-skip");
  await sleep(1200);
  check("inputs: closed after Next: the choice is saved and step 2 does not open", (await saved()) === '"Laptop microphone"' && (await step1()) === "Step 1 of 4, looked for an app 0 times", `${await saved()} ${await step1()}`);
  // Closed and opened again: it stays on the step that it was opened on.
  await open(["Laptop microphone"]);
  await is({ chosen: "Laptop microphone", all: "Choose…|Laptop microphone|Default", next: true });
  await click("#fr-next");
  await click("#fr-skip");
  await click("#s-guide");
  await sleep(1200);
  check("inputs: opened again meanwhile: step 1 stays", (await step1()) === "Step 1 of 4, looked for an app 0 times", await step1());
  await ev(`delete __mock.st.inputDelay; return true`);
  await click("#fr-skip");
  // None: a sentence, no list; Next goes on and saves nothing, so an unfinished guide opens here again.
  await ev(`localStorage.removeItem("voxxa.audioDevice"); return true`);
  const before = await taken();
  await open([]);
  check("inputs: none at all: what to do, and no list", (await says(NONE)) && (await list()) === null);
  await shot("65-first-run-no-input");
  await click("#fr-next");
  check("inputs: none at all: Next goes on and saves nothing", (await frStep(2)) && (await saved()) === null && (await taken()) === before, `${await saved()}`);
  await click("#fr-back");
  await says(NONE);
  await ev(`__mock.st.devices = ["Desk USB input"]; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("inputs: Search again finds the desk that was plugged in", await is({ chosen: "Desk USB input", all: "Choose…|Desk USB input|Default", next: true }), JSON.stringify(await list()));
  await ev(`__mock.st.devicesError = "mock: the sound service does not answer"; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("inputs: a list that fails says the same, without the program's error", (await says(NONE)) && (await list()) === null);
  await click("#fr-skip");
  await ev(`localStorage.clear(); return true`);
}

// Step 3 without the internet: a sentence that says what to do, and the same button once more.
export async function download({ ev, click, clickButton, waitFor, load, shot, check }) {
  const says = (text) => waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(text)}`, 4000);
  const said = () => ev(`return document.getElementById("fr-msg").textContent`);
  const extra = () => ev(`return [...document.getElementById("fr-extra").children].map((e) => e.tagName + (e.disabled ? " off" : "") + (document.activeElement === e ? " focus" : "") + " " + e.textContent).join("|")`);
  await ev(`localStorage.clear(); localStorage.setItem("voxxa.audioDevice", '"Desk USB input"'); localStorage.setItem("voxxa.presenterForm", '{"kind":"keystroke","keystroke_profile":"easy_worship"}'); return true`);
  await load();
  await ev(`__mock.st.downloadError = "network error: mock, no route to the host"; return true`);
  await waitFor(`return !!document.querySelector("#fr-extra button")`, 4000);
  // The PC, not the internet: the model could not be written.
  await ev(`__mock.st.downloadError = "Failed to write chunk"; return true`);
  await clickButton("#fr-extra", /^Download$/);
  check("download not saved: says that the PC may be full", await says("This PC may be full, so I couldn't save the file. Make some room, then press “Download” again."), await said());
  check("download not saved: Download stands ready", (await extra()) === "BUTTON focus Download", await extra());
  await ev(`__mock.st.downloadError = "network error: mock, no route to the host"; return true`);
  for (const time of ["", ", the second time too"]) {
    await clickButton("#fr-extra", /^Download$/);
    check(`download: the bar shows, under what I'm doing${time}`, (await waitFor(`return document.querySelectorAll("#fr-extra progress").length === 1`, 2000)) && (await said()) === "I'm getting my file. This can take a few minutes.", await said());
    check(`download failed: what to do, without the program's error${time}`, await says("The download didn't finish. Check the internet, then press “Download” again."), await said());
    check(`download failed: no bar, and Download stands ready${time}`, (await extra()) === "BUTTON focus Download", await extra());
  }
  check("download failed: no model is saved, so the guide opens here again", (await ev(`return localStorage.getItem("voxxa.lastModel")`)) === null);
  await shot("69-first-run-download-failed");
  await ev(`__mock.st.downloadError = null; return true`);
  await clickButton("#fr-extra", /^Download$/);
  check("download: the next try gets it", await waitFor(`return /^I have the file\. Press “Next”\.$/.test(document.getElementById("fr-msg").textContent)`, 4000), await said());
  check("download: Download went, and the focus is on the step's title", (await ev(`return document.activeElement.id`)) === "fr-title", await ev(`return document.activeElement.id`));
  // Step 4 without songs: a file that can't be read is said here, not only on the page behind the guide.
  const ASK = "I need today's songs first. Press “Choose song files”.";
  const pick = (name, body) => ev(`const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(body)}], ${JSON.stringify(name)}));
    input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  await click("#fr-next");
  check("songs in the guide: asks for them", await says(ASK), await said());
  for (const name of ["placeholder.pptx", "other.pptx"]) {
    await pick(name, "made up");
    check(`songs in the guide: ${name} can't be read, and the guide says so`, (await waitFor(`const t = document.getElementById("fr-msg").textContent; return t.includes("${name}") && t === document.getElementById("import-error").textContent`, 3000)) && (await ev(`return document.getElementById("fr-msg").ariaLive`)) === "polite", await said());
  }
  await shot("71-first-run-song-file-refused");
  await pick("placeholder.json", JSON.stringify({ setlist: [{ title: "Placeholder song", slides: [{ id: 0, text: "made up" }] }] }));
  check("songs in the guide: a file that can be read goes on to the test", await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent)) && /^This moves your real slides/.test(document.getElementById("fr-msg").textContent)`, 3000), await said());
  await click("#fr-back");
  await waitFor(`return document.getElementById("fr-step").textContent === "Step 3 of 4"`, 3000);
  // The model is on the PC and does not load: the internet is not the cause, so that sentence stays away.
  await ev(`__mock.models[0].loaded = __mock.models[0].downloaded = false; return true`);
  await click("#fr-back");
  await waitFor(`return document.getElementById("fr-step").textContent === "Step 2 of 4"`, 3000);
  await ev(`__mock.models[0].downloaded = true; return true`);
  await click("#fr-next");
  await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => b.textContent === "Use it")`, 3000);
  await ev(`__mock.models[0].downloaded = false; return true`);
  await clickButton("#fr-extra", /^Use it$/);
  check("a model that is here and does not load: the reason, not the internet", await says("I couldn't open the file. Press “Use it” again. If that doesn't help, tell the person who looks after this PC."), await said());
  await click("#fr-next");
  check("the test without the file: leads back to step 3", (await says("I don't have my file yet. Press “Back to step 3”.")) && (await clickButton("#fr-extra", /^Back to step 3$/), await waitFor(`return document.getElementById("fr-step").textContent === "Step 3 of 4"`, 3000)), await said());
  await click("#fr-skip");
  await ev(`localStorage.clear(); return true`);
}

// The moving wave (src/wave.js): the light look shows the download and the sound with it, the dark look keeps its bar.
export async function waves({ ev, click, clickButton, waitFor, load, shot, sleep, check, look, checkOpen, metrics, motion }) {
  // The wave as a person sees it: null when it is not on the screen; else where its ink line stands (a part of the width, null without
  // one), whether the paper right of the line is blank, and a mark of the whole picture, which is another one when anything moved.
  const seen = (sel) => ev(`const c = document.querySelector(${JSON.stringify(sel)}); if (!c?.checkVisibility()) return null;
    const { width: w, height: h } = c, d = c.getContext("2d").getImageData(0, 0, w, h).data, at = (x, y) => [0, 1, 2].map((i) => d[(y * w + x) * 4 + i]);
    const ink = (p) => p[0] < 70 && p[1] < 80 && p[2] < 82, rows = [1, h >> 1, h - 2], line = [...Array(w).keys()].filter((x) => rows.every((y) => ink(at(x, y))));
    const blank = (x) => rows.every((y) => at(x, y)[0] > 215); let mark = 0; for (let i = 0; i < d.length; i += 4) mark = (mark * 31 + d[i] + d[i + 1]) % 1000003;
    return { line: line.length ? line.reduce((a, b) => a + b) / line.length / w : null, blank: blank(Math.round(w * 0.6)) && blank(w - 8), coloured: !blank(8), mark, height: Math.round(c.getBoundingClientRect().height) };`);
  const moves = async (sel) => { const a = await seen(sel); await sleep(150); return a?.mark !== (await seen(sel))?.mark; };
  const bar = () => ev(`const p = document.querySelector("#fr-extra progress"); return p && { value: p.getAttribute("value"), name: p.getAttribute("aria-label"), wide: p.getBoundingClientRect().width > 100 }`);
  const says = (text) => waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(text)}`, 4000);
  const BAR = "#fr-extra canvas.wave", BAND = "#fr-extra canvas.wave-band";
  const atFile = async (name, set = "") => {
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.audioDevice", '"Desk USB input"'); localStorage.setItem("voxxa.presenterForm", '{"kind":"keystroke","keystroke_profile":"easy_worship"}'); return true`);
    await load();
    await look(name);
    await ev(`${set}; return true`);
    await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => b.textContent === "Download")`, 4000);
    await clickButton("#fr-extra", /^Download$/);
  };
  const HOLD = `__mock.st.downloadSteps = [5, 20, 37, 100]; __mock.st.downloadHold = 37`;
  for (const name of ["day", "dark"]) {
    await atFile(name, HOLD);
    check(`wave (${name}): while the file comes the guide says so`, await says("I'm getting my file. This can take a few minutes."), await ev(`return document.getElementById("fr-msg").textContent`));
    await waitFor(`return document.querySelector("#fr-extra progress")?.value === 37`, 2000);
    if (name === "dark") {
      check("wave (dark): today's bar, and no wave", (await seen(BAR)) === null && JSON.stringify(await bar()) === JSON.stringify({ value: "37", name: "Download", wide: true }), JSON.stringify(await bar()));
    } else {
      check("wave (day): it moves while the file comes in", await moves(BAR));
      await sleep(1200);
      const now = await seen(BAR);
      check("wave (day): at 37 % it is uncovered up to 37 %, with the ink line there and blank paper behind it", Math.abs(now.line - 0.37) < 0.006 && now.coloured && now.blank && now.height === 28, JSON.stringify(now));
      check("wave (day): a second after the last number it stands", !(await moves(BAR)));
      check("wave (day): the real bar is there for a screen reader, with its name and number, and not for the eye", JSON.stringify(await bar()) === JSON.stringify({ value: "37", name: "Download", wide: false }) && (await ev(`return document.querySelector("#fr-extra canvas").getAttribute("aria-hidden")`)) === "true", JSON.stringify(await bar()));
    }
    await shot(`wave-download-${name}`);
    await ev(`__mock.st.downloadHold = null; return true`);
    check(`wave (${name}): the bar goes when the file is there`, (await says("I have the file. Press “Next”.")) && (await seen(BAR)) === null && (await bar()) === null);
  }
  // The animations of the PC off: the number still shows, and at once.
  await motion("reduce");
  await atFile("day", HOLD);
  await waitFor(`return document.querySelector("#fr-extra progress")?.value === 37`, 2000);
  await sleep(50);
  const still = await seen(BAR);
  await ev(`__mock.emit("download-progress", { downloaded: 37, total: 100, percent: 37 }); return true`);
  check("wave, animations off: uncovered up to 37 % at once, and nothing slides", Math.abs(still.line - 0.37) < 0.006 && !(await moves(BAR)), JSON.stringify(still));
  await motion("no-preference");
  // Nobody knows how big the file is: no line and no number that would say how far it is.
  await atFile("day", `${HOLD}; __mock.st.noSize = true`);
  await sleep(400);
  const whole = await seen(BAR);
  check("wave, no size known: the whole wave, no line, and a bar without a number", whole.line === null && !whole.blank && whole.coloured && (await bar()).value === null, JSON.stringify([whole, await bar()]));
  // A download that fails takes its wave with it.
  await atFile("day", `__mock.st.downloadError = "network error: mock"`);
  check("wave: a download that failed: no bar, no wave", (await says("The download didn't finish. Check the internet, then press “Download” again.")) && (await seen(BAR)) === null && (await bar()) === null);
  // 200 % text in the window's own size: the bar comes into sight by itself, and it is lower.
  await metrics(210, 300, 2);
  await atFile("day", HOLD);
  await sleep(300);
  check("wave, 200 %: the bar is in sight without scrolling, 20 px high", (await seen(BAR)).height === 20 && (await ev(`const c = document.querySelector("#firstrun .fr-card").getBoundingClientRect(), b = document.querySelector("${BAR}").getBoundingClientRect(); return b.top >= c.top && b.bottom <= c.bottom`)));
  await shot("wave-download-200pct");
  await metrics(420, 600, 1);
  // The 20-second test: the sound lifts the wave, silence lets it rest, and it is there only while voxxa listens.
  for (const name of ["day", "dark"]) {
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.audioDevice", '"Desk USB input"'); localStorage.setItem("voxxa.presenterForm", '{"kind":"free_show"}'); localStorage.setItem("voxxa.lastModel", '"Tiny"'); return true`);
    await load();
    await look(name);
    await ev(`__mock.models[0].loaded = true; __mock.st.startDelay = 600; const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify({ setlist: SONGS }))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
    await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 4000);
    await clickButton("#fr-extra", /20-second/);
    await checkOpen();
    await click("#h-start");
    await waitFor(`return document.getElementById("fr-msg").textContent === "Starting…"`, 2000);
    check(`wave, the test (${name}): none before voxxa listens`, (await seen(BAND)) === null);
    await waitFor(`return /^Listening/.test(document.getElementById("fr-msg").textContent)`, 4000);
    const hear = (rms) => ev(`__mock.hear(${rms}); return true`);
    if (name === "dark") { await hear(0.2); check("wave, the test (dark): none", (await seen(BAND)) === null); await shot("wave-test-dark"); await click("#fr-skip"); continue; }
    const quiet = await seen(BAND);
    for (let i = 0; i < 10; i++) { await hear(0.2); await sleep(50); }
    check("wave, the test: the singing lifts it and moves it", quiet?.height === 56 && (await moves(BAND)), JSON.stringify(quiet));
    await shot("wave-test-day");
    for (let i = 0; i < 24; i++) { await hear(0.004); await sleep(50); }
    check("wave, the test: silence lets it rest", !(await moves(BAND)));
    await shot("wave-test-day-silence");
    await waitFor(`return document.getElementById("firstrun").dataset.verdict === "fail"`, 25000);
    check("wave, the test: gone with the verdict", (await seen(BAND)) === null);
    await click("#fr-skip");
  }
  await look("dark");
  await ev(`localStorage.clear(); return true`);
}

// One button stands out in every state of the guide: the one that its sentence names, or Next (on the last step "Finish anyway")
// when that button is not there. The mock wrote down every state that the rows above went through (mock-tauri.js).
// The opening: the mark turns its last bit into place once per start, on the guide's first step and on the Off page, and stands still
// within 1.2 s. Every turn that begins or ends is noted from the page's first moment on.
export async function opening({ ev, click, waitFor, load, shot, sleep, send, check, visible, look, metrics, motion }) {
  const { result } = await send("Page.addScriptToEvaluateOnNewDocument", { source: `window.__turns = []; for (const k of ["animationstart", "animationend"])
    addEventListener(k, (e) => e.animationName === "s-place" && __turns.push([k.slice(9), e.target.closest("#firstrun") ? "guide" : "off page", Math.round(performance.now()), Number(e.elapsedTime.toFixed(2))]), true);` });
  const turns = () => ev(`return __turns.map(([k, where, , took]) => k + " " + where + (k === "end" ? " " + took : "")).join(", ")`);
  const pictures = (sel) => ev(`return (await Promise.all([...document.querySelectorAll(${JSON.stringify(sel)})].map(async (e) => { const i = new Image(); i.src = e.getAttribute("href") || e.src; await i.decode(); return i.src.split("/").pop() + " " + i.naturalWidth; }))).join(", ")`);
  await motion("no-preference");
  for (const theme of ["dark", "day"]) {
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.theme", ${JSON.stringify(JSON.stringify(theme))}); return true`);
    await load();
    await sleep(100);
    await shot(`opening-guide-${theme}-turning`);
    await sleep(1200);
    const first = (await turns()).split(", ").sort().join(", ");
    check(`the opening, ${theme}: on a first start the mark turns once in the guide and once behind it, 0.9 s`, first === "end guide 0.9, end off page 0.9, start guide, start off page", first);
    check(`the opening, ${theme}: nothing moves 1.2 s after it began`, await ev(`return document.getAnimations().filter((a) => a.playState === "running").length === 0 && !document.querySelector(".s-enter") && getComputedStyle(document.querySelector("#fr-lockup .s-in")).transform === "none"`));
    check(`the opening, ${theme}: the guide shows the mark over the same mark with its word`, (await pictures("#fr-lockup image")) === "voxxa-lockup.png 480, voxxa-mark.png 256", await pictures("#fr-lockup image"));
    await shot(`opening-guide-${theme}`);
    await choose({ ev, waitFor }, "fr-device", "Desk USB input");
    await click("#fr-next");
    await waitFor(`return document.getElementById("fr-back").checkVisibility()`, 3000);
    check(`the opening, ${theme}: the second step has no mark`, !(await visible("#fr-lockup")));
    await click("#fr-back");
    await waitFor(`return document.getElementById("fr-lockup").checkVisibility()`, 3000);
    check(`the opening, ${theme}: Back to the first step does not play it again`, (await turns()).split(", ").length === 4, await turns());
    await ev(`localStorage.setItem("voxxa.firstLaunchDone", "1"); return true`);
    await load();
    const over = await ev(`const p = document.getElementById("simple"), turn = document.getAnimations().find((a) => a.animationName === "s-place"); if (!turn) return "no turn";
      turn.pause(); turn.currentTime = 0; const least = p.scrollHeight - p.clientHeight; turn.play(); return least;`);
    check(`the opening, ${theme}: the turning mark makes the page no longer, so no scroll bar comes and goes`, over === 0, over);
    await load();
    await sleep(1300);
    check(`the opening, ${theme}: on every other start it plays on the Off page alone`, (await turns()) === "start off page, end off page 0.9" && (await visible(".s-mark")), await turns());
    check(`the opening, ${theme}: the Off page shows the mark as one picture, for the eye only`, (await pictures(".s-mark image")) === "voxxa-mark.png 256" && (await ev(`return document.querySelector(".s-mark").getAttribute("aria-hidden") === "true"`)), await pictures(".s-mark image"));
    for (const [w, h, scale] of [[360, 420, 1], [420, 600, 1], [280, 400, 1.5], [420, 600, 2], [900, 700, 1]]) {
      await metrics(w, h, scale); await sleep(150); await shot(`opening-off-${theme}-${w}x${h}-${scale}`);
      const high = await ev(`return Math.round(document.querySelector(".s-mark").getBoundingClientRect().height)`);
      check(`the opening, ${theme}: at ${w} × ${h} the mark is seen whole or not at all`, high === 0 || (high >= 60 && high <= 256), high);
    }
    await metrics(420, 600, 1);
    await ev(`const m = document.querySelector(".s-mark"); m.style.display = "none"; m.offsetWidth; m.style.display = ""; m.offsetWidth; return true`); await sleep(100); // as Songs on, then Off
    check(`the opening, ${theme}: the page that comes back after Songs shows it standing`, (await turns()).split(", ").length === 2, await turns());
  }
  await motion("reduce");
  await load();
  await sleep(100);
  check("the opening with animations off: the mark stands from the start", await ev(`return document.getAnimations().length === 0 && getComputedStyle(document.querySelector(".s-mark .s-in")).transform === "none"`));
  await motion("no-preference"); // the suite's baseline: "" would take this PC's own setting
  await send("Page.removeScriptToEvaluateOnNewDocument", { identifier: result.identifier });
  await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); return true`);
  await load();
}

// The look a PC gets by itself: light at its first start of all, and from then on. A PC that has used voxxa keeps what it has.
export async function firstLook({ ev, click, load, shot, check }) {
  const start = async (kept) => { await ev(`localStorage.clear(); localStorage.setItem("__e2e.anyLook", "1"); for (const [k, v] of Object.entries(${JSON.stringify(kept)})) localStorage.setItem(k, JSON.stringify(v)); return true`); await load(); };
  const seen = () => ev(`return (document.documentElement.dataset.theme || "dark") + ", choice " + document.getElementById("select-theme").value + ", kept " + localStorage.getItem("voxxa.theme")`);
  await start({});
  check("the first start of all is light, and that is kept", (await seen()) === 'day, choice day, kept "day"', await seen());
  await shot("first-start-light");
  await click("#fr-skip");
  await load();
  check("the start after it is light too", (await seen()) === 'day, choice day, kept "day"', await seen());
  for (const [who, kept] of [["used voxxa without choosing a look", { "voxxa.firstLaunchDone": 1 }], ["left the guide at its first step", { "voxxa.audioDevice": "Desk USB input" }]]) {
    await start(kept);
    check(`a PC that ${who} stays dark, and nothing is written`, (await seen()) === "dark, choice dark, kept null", await seen());
  }
  await start({ "voxxa.theme": "dark" });
  check("a PC that chose dark stays dark", (await seen()) === 'dark, choice dark, kept "dark"', await seen());
  await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); return true`);
  await load();
}

export async function oneFilled({ ev, check }) {
  const states = (await ev(`return JSON.parse(sessionStorage.getItem("__mock.filled")) || []`)).map((line) => JSON.parse(line));
  const NAMED = [
    [/^Choose your sound board/, "Next"], [/^I can't find a sound board/, "Search again"],
    [/^Looking for /, "Next"], [/^I (still )?can't find /, "Search again"], [/^(I'll press |I found |Found\. |Connected to )/, "Next"],
    [/^(I need FreeShow's own password|That password didn't work)/, "Connect"], [/^FreeShow needs a password/, "Search again"],
    [/^I couldn't connect to FreeShow/, "Connect", "Search again"], [/^I couldn't connect to WorshipTools/, "Search again"], [/^(I couldn't connect to |Stop following first)/, "Next"],
    [/^(I need one file|I'm getting my file|The download didn't finish|This PC may be full)/, "Download"], [/^(Tiny .*is on this computer|I couldn't open the file)/, "Use it"],
    [/^(I'm getting ready|I have the file)/, "Next"],
    [/^(I need today's songs first|No songs imported)/, "Choose song files"], [/^I don't have my file yet/, "Back to step 3"],
    [/^(This moves your real slides|I didn't start\.)/, "Start the 20-second test"], [/^(Starting…|Listening…)/, "Finish anyway"],
    [/^(I run much better with a graphics card\. Let me|Checking graphics drivers|Your graphics card works)/, "Next", "Back"], [/^This PC has a graphics card/, "Get the driver"],
    [/^(I run much better with a graphics card, and|This PC's graphics card is too slow)/, "Go on without it"], [/^I couldn't finish the check/, "Check again"],
    [/^I heard the song\./, "Finish"], [/press “Try again”/i, "Try again"],
  ];
  const wrong = states.filter(([says, all, filled]) => {
    const [, ...want] = NAMED.find(([re]) => re.test(says)) || [];
    return filled.length !== 1 || (says && !want.length) || (says && filled[0] !== (want.find((name) => all.includes(name)) ?? all.at(-1)));
  });
  check("the guide: one filled button in every state, the one its sentence names", states.length > 40 && !wrong.length, `${states.length} states; wrong: ${JSON.stringify(wrong)}`);
  const missed = NAMED.filter(([re]) => !states.some(([says]) => re.test(says))).map(([re]) => String(re));
  check("the guide: and the rows went through all of its sentences", !missed.length, missed.join("  "));
}

// Step 2 with no app found: the list of apps, by name.
export async function appList({ ev, click, clickButton, waitFor, load, shot, sleep, check }) {
  const frStep = stepShown(waitFor), at = (name) => choose({ ev, waitFor }, "fr-app", name);
  const says = (text) => waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(text)}`, 3000);
  const said = () => ev(`return document.getElementById("fr-msg").textContent`);
  const chosen = async () => { await waitFor(`return !!document.getElementById("fr-app")`, 3000); return ev(`return document.getElementById("fr-app")?.selectedOptions[0].textContent`); };
  const connects = () => ev(`return JSON.stringify(__mock.calls.filter((c) => c.cmd === "connect_presenter").map((c) => c.args.args))`);
  const saved = () => ev(`return localStorage.getItem("voxxa.presenterForm")`);
  const PICK = "I can't find your slides app. Open it and press “Search again”, or choose it here.";
  const EASY = JSON.stringify({ kind: "keystroke", keystroke_profile: "easy_worship" });
  await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); localStorage.setItem("voxxa.audioDevice", '"Desk USB input"'); return true`);
  await load();
  await click("#s-advanced");
  await click("#s-guide");
  await click("#fr-next");
  check("no app found: asks which one, and chooses none", (await says(PICK)) && (await chosen()) === "Choose…", `${await said()} ${await chosen()}`);
  check("no app found: the apps by name, any other last", (await ev(`return [...document.querySelectorAll("#fr-app option")].map((o) => o.textContent).join("|")`)) === "Choose…|ProPresenter|EasyWorship|OpenLP|MediaShout|SongShow Plus|PowerPoint|Keynote|VideoPsalm|WorshipTools Presenter|Proclaim|FreeShow|Another app (arrow keys)");
  await shot("66-first-run-app-list");
  await click("#fr-next");
  check("no app found, none chosen: Next goes on and saves nothing", (await frStep(3)) && (await saved()) === null && (await connects()) === "[]", `${await saved()} ${await connects()}`);
  await click("#fr-back");
  await at("EasyWorship");
  check("an app of the list: says what I'll do, and nothing is connected yet", (await says("I'll press EasyWorship's keys for you. Keep it in front all service.")) && (await connects()) === "[]", await said());
  await shot("67-first-run-app-chosen");
  // A refusal keeps the step and the choice.
  await ev(`__mock.st.connectError = "network error: placeholder 401"; return true`);
  await click("#fr-next");
  check("an app of the list: a refusal stays on the step, without the reason's own words", (await says("I couldn't connect to EasyWorship. Check that it's open, then press “Next”.")) && (await frStep(2)) && (await chosen()) === "EasyWorship" && (await saved()) === null, await said());
  await ev(`__mock.st.connectError = "Stop following first, then connect."; return true`);
  await click("#fr-next");
  check("an app of the list: what voxxa itself refuses is said as it is", await says("Stop following first, then connect."), await said());
  await ev(`__mock.st.connectError = null; __mock.calls.length = 0; return true`);
  await click("#fr-next");
  check("an app of the list: Next connects it with its own keys, saves it and goes on", (await frStep(3)) && (await connects()) === `[${EASY}]` && (await saved()) === EASY, `${await connects()} ${await saved()}`);
  await click("#fr-back");
  check("an app of the list: it stands chosen the next time", (await says(PICK)) && (await chosen()) === "EasyWorship", await chosen());
  await click("#fr-next");
  check("an app of the list: unchanged, Next connects nothing again", (await frStep(3)) && (await connects()) === `[${EASY}]`, await connects());
  await click("#fr-back");
  await at("Another app (arrow keys)");
  check("any other app: the arrow keys", await says("I'll press the arrow keys for you. Keep your slides app in front all service."), await said());
  await click("#fr-next");
  await frStep(3);
  check("any other app: saved as Advanced's universal keys", (await saved()) === JSON.stringify({ kind: "keystroke", keystroke_profile: "universal" }), await saved());
  // FreeShow was only closed. Its saved form, password and all, is not swapped for keys.
  await ev(`localStorage.setItem("voxxa.presenterForm", '{"kind":"free_show","host":"127.0.0.1","port":5506,"password":"made-up-7"}'); __mock.calls.length = 0; return true`);
  await click("#fr-back");
  const CLOSED = "I still can't find FreeShow. Open it, then press “Search again”.";
  check("a saved FreeShow that is closed is named as not found, and stands chosen", (await says(CLOSED)) && (await chosen()) === "FreeShow", `${await said()} ${await chosen()}`);
  await shot("70-first-run-saved-app-closed");
  await at("EasyWorship");
  await at("FreeShow");
  check("chosen again it is still the saved one: no word of keys", await says(CLOSED), await said());
  await click("#fr-next");
  check("and Next leaves its form as it is", (await frStep(3)) && JSON.parse(await saved()).password === "made-up-7" && (await connects()) === "[]", await connects());
  await ev(`localStorage.removeItem("voxxa.presenterForm"); return true`);
  await click("#fr-back");
  await at("FreeShow");
  check("an app that I can talk to: open it and search again", await says("I still can't find FreeShow. Open it, then press “Search again”. Until then I'll press its keys, so keep it in front."), await said());
  await shot("68-first-run-app-with-a-remote");
  await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "127.0.0.1", port: 1025, name: "ProPresenter on this computer", source: "localhost" }]; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("the app was opened: Search again finds it, and the list is gone", await waitFor(`return document.querySelectorAll("#fr-extra .discovered-row").length === 1 && !document.getElementById("fr-app")`, 3000));
  await ev(`__mock.st.connectError = "network error: placeholder 401"; return true`);
  await click("#fr-extra .discovered-row");
  check("an app of the search that does not connect: by its name, without its address or the reason", await says("I couldn't connect to ProPresenter. Check that it's open, then press its button again."), await said());
  await click("#fr-back");
  await frStep(1);
  await ev(`__mock.st.found = [{ kind: "keystroke", keystroke_profile: "worship_tools_presenter", name: "WorshipTools Presenter", source: "process" }]; return true`);
  await click("#fr-next");
  check("Presenter alone, and it does not connect: the same words", await says("I couldn't connect to WorshipTools Presenter. Check that it's open, then press “Search again”."), await said());
  await ev(`__mock.st.connectError = null; return true`);
  await click("#fr-skip");
  await ev(`localStorage.clear(); return true`);
}

// Step 2 with a FreeShow: its password is asked for, tried, saved with its form, and nowhere else.
export async function freeShow({ ev, click, clickButton, waitFor, load, shot, sleep, send, check, visible, reset, walkIs }) {
  const frStep = stepShown(waitFor);
  const FOUND = { kind: "free_show", host: "127.0.0.1", port: 5506, name: "FreeShow on 127.0.0.1", source: "localhost" };
  const PASSWORD = "made-up-7", ASK = "I need FreeShow's own password. In FreeShow, open “Settings”, then “Connections”. Type the password here and press “Connect”.";
  const says = (text) => waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(text)}`, 3000);
  const said = () => ev(`return document.getElementById("fr-msg").textContent`);
  const connects = () => ev(`return __mock.calls.filter((c) => c.cmd === "connect_presenter").map((c) => c.args.args)`);
  const saved = () => ev(`return JSON.parse(localStorage.getItem("voxxa.presenterForm"))`);
  const field = () => ev(`const e = document.getElementById("fr-password"); return e && { type: e.type, value: e.value, focus: document.activeElement === e, chosen: e.selectionEnd - e.selectionStart, invalid: e.getAttribute("aria-invalid") }`);
  const type = async (text) => { await ev(`const e = document.getElementById("fr-password"); e.focus(); e.select(); return true`); await send("Input.insertText", { text }); };
  const enter = async () => { const k = { key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, nativeVirtualKeyCode: 13 }; await send("Input.dispatchKeyEvent", { type: "keyDown", text: "\r", ...k }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...k }); };
  await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); localStorage.setItem("voxxa.audioDevice", '"Desk USB input"'); return true`);
  await load();
  // Everything the page writes to the console from here on.
  await ev(`window.__lines = []; for (const k of ["log", "info", "warn", "error", "debug"]) { const f = console[k]; console[k] = (...a) => { __lines.push(a.map((x) => typeof x === "string" ? x : JSON.stringify(x)).join(" ")); f.apply(console, a); }; } return true`);
  await ev(`__mock.st.found = [${JSON.stringify(FOUND)}]; __mock.st.freeShowPassword = ${JSON.stringify(PASSWORD)}; return true`);
  await click("#s-advanced");
  await click("#s-guide");
  await click("#fr-next");
  check("FreeShow with a password: found, and asked for it in plain words", await says(ASK), await said());
  check("FreeShow: asked once without a password, with its address", JSON.stringify(await connects()) === JSON.stringify([{ kind: "free_show", host: "127.0.0.1", port: 5506 }]), JSON.stringify(await connects()));
  check("FreeShow: the field is empty, masked and has the focus", JSON.stringify(await field()) === JSON.stringify({ type: "password", value: "", focus: true, chosen: 0, invalid: null }), JSON.stringify(await field()));
  check("FreeShow: the field has a name and the sentence as its description", await ev(`const e = document.getElementById("fr-password"); return e.labels.length === 1 && e.labels[0].checkVisibility() && e.labels[0].textContent === "Password" && e.getAttribute("aria-describedby") === "fr-msg" && document.getElementById("fr-msg").getAttribute("aria-live") === "polite"`));
  check("FreeShow: the field looks like the card's other controls: 44 px, 16 px text", await ev(`const cs = getComputedStyle(document.getElementById("fr-password")), r = document.getElementById("fr-password").getBoundingClientRect(); return r.height >= 44 && parseFloat(cs.fontSize) >= 16 && cs.borderTopWidth === "1px"`), await ev(`const cs = getComputedStyle(document.getElementById("fr-password")); return document.getElementById("fr-password").getBoundingClientRect().height + " " + cs.fontSize`));
  await shot("60-first-run-freeshow-password");
  await reset();
  await walkIs("the first run step 2, FreeShow: the field → Connect → Search again → Back → Skip → Next", ["fr-password", "Connect", "Search again", "fr-back", "fr-skip", "fr-next"]);
  // A wrong one, by Enter: the sentence says so, the field stays, ready to be typed over; nothing is saved.
  await type("not-this-one");
  await enter();
  check("FreeShow, a wrong password: it says so", await says("That password didn't work. Check it in FreeShow and type it again."), await said());
  check("FreeShow, a wrong password: the field stays, its text chosen, marked wrong", JSON.stringify(await field()) === JSON.stringify({ type: "password", value: "not-this-one", focus: true, chosen: 12, invalid: "true" }), JSON.stringify(await field()));
  check("FreeShow, a wrong password: nothing is saved", (await saved()) === null);
  await shot("61-first-run-freeshow-wrong");
  // Next with a wrong one stays on the step.
  await click("#fr-next");
  await sleep(300);
  check("FreeShow: Next with a wrong password stays", (await frStep(2)) && !!(await field()) && (await connects()).length === 3, `${(await connects()).length}`);
  // No answer at all: the field and what was typed stay. While it waits, more presses do nothing.
  await type(PASSWORD);
  await ev(`__mock.st.connectDelay = 500; __mock.st.connectError = "network error: no reply in time"; return true`);
  await clickButton("#fr-extra", /^Connect$/);
  check("FreeShow: Connect is off while it waits", await ev(`return [...document.querySelectorAll("#fr-extra button")].find((b) => b.textContent === "Connect").disabled`));
  await enter();
  await click("#fr-next");
  check("FreeShow: no reply says so and keeps what was typed", (await says("I couldn't connect to FreeShow. Check that it's open, then press “Connect”.")) && (await field()).value === PASSWORD, await said());
  check("FreeShow: one press, one try", (await connects()).length === 4 && (await frStep(2)), `${(await connects()).length}`);
  // The right one, by Next: connected, saved as Advanced saves it, and on to step 3.
  await ev(`__mock.st.connectDelay = 0; __mock.st.connectError = null; return true`);
  await click("#fr-next");
  check("FreeShow: Next with the right password connects and goes on", await frStep(3));
  check("FreeShow: its password is saved with its form, as Advanced saves it", JSON.stringify(await saved()) === JSON.stringify({ kind: "free_show", host: "127.0.0.1", port: 5506, password: PASSWORD }), JSON.stringify(Object.keys((await saved()) || {})));
  // Back: the saved one is tried first, so nobody is asked again.
  await click("#fr-back");
  check("FreeShow with its password saved: connected without a question", (await says("Connected to FreeShow on 127.0.0.1.")) && (await field()) === null, await said());
  await shot("62-first-run-freeshow-connected");
  // The password was changed in FreeShow: it asks, and shows nothing of the old one.
  await ev(`__mock.st.freeShowPassword = "made-up-8"; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  check("FreeShow with a new password: asked again, the old one is not shown", (await says(ASK)) && (await field()).value === "", await said());
  await click("#fr-next");
  check("FreeShow: Next with nothing typed goes on, as before", await frStep(3));
  await click("#fr-back");
  await says(ASK);
  await type("made-up-8");
  await clickButton("#fr-extra", /^Connect$/);
  check("FreeShow: Connect connects, and the field is gone", (await says("Connected to FreeShow on 127.0.0.1.")) && (await field()) === null, await said());
  await click("#fr-next");
  check("FreeShow: then Next goes on", await frStep(3));
  // No password set in FreeShow: a sentence of its own, and no field.
  await ev(`__mock.st.freeShowPassword = null; return true`);
  await click("#fr-back");
  check("FreeShow without a password: what to do", (await says("FreeShow needs a password before I can change its slides. In FreeShow, open “Settings”, then “Connections”, and make one up. Then press “Search again”.")) && (await field()) === null, await said());
  await shot("63-first-run-freeshow-no-password");
  // Beside another app: a pick, then the same question.
  await ev(`localStorage.removeItem("voxxa.presenterForm"); __mock.st.freeShowPassword = ${JSON.stringify(PASSWORD)}; __mock.st.found = [{ kind: "open_song", host: "127.0.0.1", port: 8082, name: "OpenSong on 127.0.0.1", source: "localhost" }, ${JSON.stringify(FOUND)}]; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  await waitFor(`return document.querySelectorAll("#fr-extra .discovered-row").length === 2`, 3000);
  await clickButton("#fr-extra", /^FreeShow/);
  check("FreeShow beside another app: picked, then asked", (await says(ASK)) && (await field()).focus, await said());
  // It does not answer at all: no field, since nobody knows yet whether it wants a password.
  await ev(`__mock.st.connectError = "network error: no reply in time"; return true`);
  await clickButton("#fr-extra", /^Search again$/);
  await waitFor(`return document.querySelectorAll("#fr-extra .discovered-row").length === 2`, 3000);
  await clickButton("#fr-extra", /^FreeShow/);
  check("FreeShow that does not answer: what to do, and no field", (await says("I couldn't connect to FreeShow. Check that it's open, then press “Search again”.")) && (await field()) === null, await said());
  await ev(`__mock.st.connectError = null; return true`);
  // Back and Next while the first search still runs: the apps are listed once.
  await click("#fr-back");
  await click("#fr-next");
  await click("#fr-back");
  await click("#fr-next");
  await sleep(900);
  check("Back and Next during a search: each app is listed once", (await ev(`return document.querySelectorAll("#fr-extra .discovered-row").length`)) === 2, `${await ev(`return document.querySelectorAll("#fr-extra .discovered-row").length`)}`);
  // The password is nowhere but in the saved form and in the calls.
  check("FreeShow: no password in the page's text or its marks, or in a console line", await ev(`const all = document.getElementById("firstrun").outerHTML + document.body.innerText + __lines.join(" "); return !/made-up-|not-this-one/.test(all)`));
  await click("#fr-skip");
  await ev(`localStorage.clear(); return true`);
}

export async function looks({ ev, click, waitFor, load, shot, sleep, check, look, token }) {
  // --- S2 to S4: the guide, step by step, in both looks ---
  const css = (sel, prop) => ev(`return getComputedStyle(document.querySelector(${JSON.stringify(sel)})).${prop}`);
  const fits = async (name, step) => check(`(${name}) The guide's step ${step} fits at 420 × 600`, await ev(`const c = document.querySelector("#firstrun .fr-card"), r = c.getBoundingClientRect(); return c.scrollHeight <= c.clientHeight && r.top >= 0 && r.bottom <= innerHeight && document.getElementById("fr-step").textContent === "Step ${step} of 4"`), await ev(`const c = document.querySelector("#firstrun .fr-card"); return c.scrollHeight + " of " + c.clientHeight + ", " + document.getElementById("fr-step").textContent`));
  const button = (re) => ev(`[...document.querySelectorAll("#fr-extra button")].find((b) => ${re}.test(b.textContent)).click(); return true`);
  for (const name of ["day", "dark"]) {
    await load();
    await ev(`localStorage.clear(); return true`);
    await load();
    await look(name);
    await ev(`__mock.st.found = [{ kind: "pro_presenter7_rest", host: "localhost", port: 1025, name: "ProPresenter on this computer", source: "localhost" }, { kind: "free_show", host: "localhost", port: 5505, name: "FreeShow on this computer", source: "localhost" }]; return true`);
    await waitFor(`return document.getElementById("firstrun").checkVisibility()`, 3000);
    check(`(${name}) The cards' headings are the title size, 20 px`, (await css("#fr-title", "fontSize")) === "20px" && (await css("#help-title", "fontSize")) === "20px", `${await css("#fr-title", "fontSize")} ${await css("#help-title", "fontSize")}`);
    await choose({ ev, waitFor }, "fr-device", "Desk USB input");
    await fits(name, 1);
    await shot(`guide-look-${name}-1`);
    await click("#fr-next");
    await waitFor(`return document.querySelectorAll("#fr-extra .discovered-row").length === 2`, 5000);
    check(`(${name}) A found app's row has a button's edge`, (await css("#fr-extra .discovered-row", "borderTopColor")) === (await token("--border-strong")), `${await css("#fr-extra .discovered-row", "borderTopColor")} ${await token("--border-strong")}`);
    await fits(name, 2);
    await shot(`guide-look-${name}-2`);
    await click("#fr-next");
    await waitFor(`return /Tiny/.test(document.getElementById("fr-msg").textContent)`, 3000);
    await button(/^Download$/);
    await waitFor(`return !!document.querySelector("#fr-extra progress")`, 2000);
    check(`(${name}) The download bar is the app's teal`, (await css("#fr-extra progress", "accentColor")) === (await token("--accent")), `${await css("#fr-extra progress", "accentColor")} ${await token("--accent")}`);
    await fits(name, 3);
    await shot(`guide-look-${name}-3`);
    await waitFor(`return /^I have the file\. Press “Next”\.$/.test(document.getElementById("fr-msg").textContent)`, 6000);
    await click("#fr-next");
    await ev(`const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify({ setlist: SONGS }))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
    await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 4000);
    await fits(name, 4);
    await shot(`guide-look-${name}-4`);
    await click("#fr-skip");
    // The other four cards, for the eye.
    if (name !== "day") continue;
    await click("#s-help");
    await waitFor(`return !!document.querySelector("#help input[type=checkbox]")`, 3000);
    check("(day) The help card's tick box is the app's teal", (await css("#help input[type=checkbox]", "accentColor")) === (await token("--accent")), await css("#help input[type=checkbox]", "accentColor"));
    await sleep(200);
    await shot("guide-help-day");
    await click("#help-cancel");
    // voxxa is off here, and its poll puts every card away once a second (run.js, render): a picture counts only when the card still
    // stands after it. The cards' buttons are pressed in e2e.mjs and advanced_rows.mjs.
    for (const id of ["suggest", "resume", "off-confirm"]) {
      const up = () => ev(`return document.getElementById("${id}").checkVisibility()`);
      let there = false;
      for (let tries = 0; tries < 8 && !there; tries++) {
        await ev(id === "suggest" ? `__mock.emit("suggestion", { song: 1 }); return true` : `document.getElementById("${id}").hidden = false; return true`);
        await waitFor(`return document.getElementById("${id}").checkVisibility()`, 500);
        await shot(`guide-${id}-day`);
        there = await up();
      }
      check(`(day) the picture of the card ${id} has the card in it`, there);
      await waitFor(`return !document.getElementById("${id}").checkVisibility()`, 3000);
    }
  }
  await look("dark");
}
