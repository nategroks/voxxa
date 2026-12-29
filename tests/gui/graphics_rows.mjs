// The set-up guide's step about the graphics card, and the way to it from the check page. Only a build with the card has it: the
// stand-in backend is such a build while the test-only key "__mock.card" is set. e2e.mjs calls each function. Placeholder words only.
const NAME = "Placeholder Graphics 960";
const LOOKING = "I run much better with a graphics card. Let me see if this PC has one I can use.";
const LONGER = "Checking graphics drivers... This takes about 30 seconds, only once.";
const NONE_MORE = "Thinking of getting one? I was tested on an NVIDIA GeForce GTX 960 with 2 GB. Ask the person who looks after your PCs.";
// What the trial says: the sentence, the card's name, the two bars, the line under them, and the buttons, the filled one first.
const STATES = {
  works: ["Your graphics card works. I'll use it, so I can keep up with the singers.", true, false, "", ["Next"]],
  driver: ["This PC has a graphics card, but I can't use it yet. It probably needs a new driver. Press “Get the driver”, install it and restart this PC. Then open me again.", true, true, "Still not working after that? Then the card is too old for me.", ["Get the driver", "Check again", "Go on without it"]],
  none: ["I run much better with a graphics card, and this PC doesn't have one I can use. I still work without it, but slides will change late.", false, true, NONE_MORE, ["Go on without it"]],
  slow: ["This PC's graphics card is too slow for me. I still work without it, but slides will change late.", true, true, "", ["Go on without it"]],
  busy: ["I couldn't finish the check. Close your other programs, then press “Check again”.", false, false, "", ["Check again", "Go on without it"]],
};
const SONGS = [1, 2].map((n) => ({ title: `Placeholder song ${n}`, slides: [1, 2].map((k) => ({ text: `Song ${n} line ${k}`, section: `Verse ${k}` })) }));
const NO_FILE = "I don't have my file yet. Press “Back to step 3”.";

// The step as a person sees it.
const SEEN = `const card = document.querySelector("#firstrun .fr-card"), here = (e) => !!e && e.checkVisibility(), text = (s) => { const e = card.querySelector(s); return here(e) ? e.textContent : ""; };
  const buttons = [...card.querySelectorAll("#fr-extra button, #fr-next")].filter(here);
  return { step: text("#fr-step"), title: text("#fr-title"), says: text("#fr-msg"), name: text(".fr-gpu"), bars: text(".fr-speed").replace(/\\s+/g, " ").trim(), more: text(".fr-more"),
    buttons: buttons.map((b) => b.textContent), filled: buttons.filter((b) => b.classList.contains("primary-btn")).map((b) => b.textContent),
    links: [...card.querySelectorAll(".s-link")].filter(here).map((b) => b.textContent), wave: here(card.querySelector("canvas.wave")), focus: document.activeElement.id || document.activeElement.tagName };`;
const BARS = "How long I need for one listen, on our test PC With a card 0.2 s Without one 1.5 s";

const tools = ({ ev, waitFor, load, look }) => {
  const seen = () => ev(SEEN);
  const says = (text, ms = 3000) => waitFor(`return document.getElementById("fr-msg").textContent === ${JSON.stringify(text)}`, ms);
  // A launch in a build with the card: `card` is how its trial ends, `keys` what the guide saved before.
  const launch = async (card, keys = {}, name = "day") => {
    const saved = { "voxxa.audioDevice": "Desk USB input", "voxxa.presenterForm": { kind: "keystroke", keystroke_profile: "easy_worship" }, ...keys };
    await ev(`localStorage.clear(); ${card ? `localStorage.setItem("__mock.card", ${JSON.stringify(JSON.stringify({ name: NAME, ...card }))});` : ""} for (const [k, v] of Object.entries(${JSON.stringify(saved)})) localStorage.setItem(k, JSON.stringify(v)); return true`);
    await load();
    await look(name);
  };
  return { seen, says, launch };
};
const HERE = { "voxxa.lastModel": "Tiny", "__mock.downloaded": ["Tiny"] };

export async function cardStep(kit) {
  const { ev, click, clickButton, waitFor, shot, sleep, check, calls, metrics } = kit, { seen, says, launch } = tools(kit);
  const is = (got, state, step = "Step 4 of 5") => {
    const [text, name, bars, more, buttons] = STATES[state];
    return got.step === step && got.title === "Check the graphics card" && got.says === text && got.name === (name ? NAME : "") && got.bars === (bars ? BARS : "") && got.more === more && got.buttons.join() === buttons.join() && got.filled.join() === buttons[0] && !got.wave;
  };
  // The file comes in, and the card is tried as soon as it is there: step 3 is over by then, and step 4 shows the trial.
  await launch({ says: "works", takes: 12000 });
  await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => b.textContent === "Download")`, 4000);
  check("card: five steps in a build with the graphics card", (await seen()).step === "Step 3 of 5", (await seen()).step);
  await clickButton("#fr-extra", /^Download$/);
  check("card: step 3 ends with the file, not with the check of the card", (await says("I have the file. Press “Next”.", 4000)) && !(await seen()).wave && (await ev(`return __mock.st.gettingReady !== null`)));
  await click("#fr-next");
  check("card: it looks, and says so", await says(LOOKING), JSON.stringify(await seen()));
  const looks = await seen();
  check("card, looking: no button, Back and Skip stay, the title has the focus", looks.step === "Step 4 of 5" && looks.buttons.length === 0 && looks.links.join() === "Back,Skip setup" && looks.focus === "fr-title" && looks.wave, JSON.stringify(looks));
  const picture = () => ev(`return document.querySelector("#fr-extra canvas.wave").toDataURL()`);
  const one = await picture();
  await sleep(1300); // longer than a wave without news moves
  const two = await picture();
  await sleep(150);
  check("card, looking: the wave goes on as long as the check runs", one !== two && two !== (await picture()));
  await shot("card-looking-day");
  check("card, looking: after 10 s it says how long it takes", (await says(LONGER, 11000)) && (await seen()).buttons.length === 0);
  await shot("card-looking-longer-day");
  await waitFor(`return !document.querySelector("#fr-extra canvas")`, 6000);
  const works = await seen();
  check("card, works: the sentence, the card's name, and Next", is(works, "works") && works.focus === "fr-title", JSON.stringify(works));
  await shot("card-works-day");
  const loads = await calls("load_model");
  await click("#fr-next");
  check("card, works: Next goes to the song", await waitFor(`return document.getElementById("fr-step").textContent === "Step 5 of 5" && document.getElementById("fr-title").textContent === "Try it with a song"`, 3000));
  await click("#fr-back");
  check("card: back on the step the answer still stands, and nothing is tried again", (await says(STATES.works[0])) && is(await seen(), "works") && (await calls("load_model")) === loads);

  // The other answers, in both looks and three sizes. The trial begins at the launch here, and the guide opens at its step.
  for (const look of ["day", "dark"]) {
    for (const state of ["works", "driver", "none", "slow", "busy"]) {
      await launch({ says: state, takes: state === "none" ? 3000 : 700 }, HERE, look);
      const looked = await says(LOOKING);
      if (state === "none") check(`card (${look}): opened again in the middle, the guide is at this step`, looked && (await seen()).step === "Step 4 of 5" && (await seen()).wave === (look === "day"), JSON.stringify(await seen()));
      if (look === "dark" && state === "none") await shot("card-looking-dark");
      check(`card, ${state} (${look}): its sentence, its lines and its buttons`, (await says(STATES[state][0], 6000)) && is(await seen(), state), JSON.stringify(await seen()));
      for (const [size, w, h, scale] of [["420", 420, 600, 1], ["360", 360, 420, 1], ["200pct", 210, 300, 2]]) {
        await metrics(w, h, scale);
        await sleep(120);
        const cut = await ev(`const card = document.querySelector("#firstrun .fr-card"), box = card.getBoundingClientRect(), all = [...card.querySelectorAll("*")].filter((e) => e.checkVisibility() && !e.closest("svg"));
          const wide = all.filter((e) => { const r = e.getBoundingClientRect(); return r.left < box.left - 0.5 || r.right > box.right + 0.5 || (e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).display !== "inline"); }).map((e) => e.id || e.className || e.tagName);
          const small = [...card.querySelectorAll("button")].filter((b) => b.checkVisibility() && b.getBoundingClientRect().height < 43.5).map((b) => b.textContent);
          card.scrollTop = 1e5; const end = document.getElementById("fr-next").getBoundingClientRect().bottom <= card.getBoundingClientRect().bottom; return { wide, small, end, over: card.scrollHeight - card.clientHeight };`);
        check(`card, ${state} (${look}, ${size}): nothing cut off, 44 px, the last button in reach`, !cut.wide.length && !cut.small.length && cut.end, JSON.stringify(cut));
        if (size === "420") check(`card, ${state} (${look}): in the window's own size it stands whole, without a scroll`, cut.over <= 0, `${cut.over} px too tall`);
        else await shot(`card-${state}-${look}-${size}-end`);
        await ev(`document.querySelector("#firstrun .fr-card").scrollTop = 0; return true`);
        await shot(`card-${state}-${look}-${size}`);
      }
      await metrics(420, 600, 1);
    }
  }

  // "Check again" throws the last answer away and tries again, however slow the first word of the backend is.
  await launch({ says: "driver", takes: 300 }, HERE);
  await says(STATES.driver[0], 5000);
  await clickButton("#fr-extra", /^Get the driver$/);
  check("card: “Get the driver” asks the backend for the page, once, and names no address", (await calls("open_driver_page")) === 1 && (await ev(`return JSON.stringify(__mock.calls.find((c) => c.cmd === "open_driver_page").args ?? {})`)) === "{}" && is(await seen(), "driver"));
  const before = await calls("load_model");
  await ev(`Object.assign(__mock.st.card, { says: "works", takes: 1500, late: 700 }); return true`);
  await clickButton("#fr-extra", /^Check again$/);
  const again = [(await says(LOOKING)) && (await seen())];
  await sleep(500);
  again.push(await seen());
  check("card: “Check again” forgets the last answer and looks again", again.every((g) => g.says === LOOKING && g.buttons.length === 0 && g.focus === "fr-title"), JSON.stringify(again));
  check("card: and a card that works now is used", (await says(STATES.works[0], 5000)) && is(await seen(), "works") && (await calls("load_model")) === before + 1);
  // A try that the backend refuses ends too.
  await launch({ says: "busy", takes: 300 }, HERE);
  await says(STATES.busy[0], 5000);
  await ev(`__mock.st.loadRefused = "Turn Songs off first, then change the model."; return true`);
  await clickButton("#fr-extra", /^Check again$/);
  await sleep(300);
  check("card: a try that does not begin leaves what was known", (await says(STATES.busy[0])) && is(await seen(), "busy"), JSON.stringify(await seen()));
  // "Go on without it" is an answer: the guide opens after this step the next time.
  await click("#fr-next");
  await waitFor(`return document.getElementById("fr-step").textContent === "Step 5 of 5"`, 3000);
  await kit.load();
  check("card: gone on without it, the guide opens at the last step", await waitFor(`return document.getElementById("fr-step").textContent === "Step 5 of 5"`, 3000), (await seen()).step);
  check("card: and Back and Skip are there", (await seen()).links.join() === "Back,Skip setup");
  // The card is tried at every launch, so the last step can come before its answer: then the file is not missing.
  const songsIn = () => ev(`await window.__TAURI__.core.invoke("load_setlist", { setlistJson: ${JSON.stringify(JSON.stringify({ setlist: SONGS }))} }); document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: __mock.st.songs })); return true`);
  await ev(`__mock.st.gettingReady = 1500; __mock.models[0].loaded = false; return true`);
  await songsIn();
  check("card: the last step waits for a card that is being tried", (await says("I'm getting ready. One moment.")) && (await seen()).buttons.join() === "Finish anyway", JSON.stringify(await seen()));
  await ev(`__mock.st.gettingReady = null; __mock.models[0].loaded = true; return true`);
  check("card: and goes on with the answer", await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 3000), JSON.stringify(await seen()));
  // Without the file nothing was tried.
  await launch({ says: "works" });
  await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => b.textContent === "Download")`, 4000);
  await click("#fr-next");
  const noFile = (await says(NO_FILE)) && (await seen());
  check("card, no file: back to step 3, as the last step says it", noFile && noFile.buttons.join() === "Back to step 3,Next" && noFile.filled.join() === "Back to step 3", JSON.stringify(noFile));
  await clickButton("#fr-extra", /^Back to step 3$/);
  check("card, no file: the button goes there", await waitFor(`return document.getElementById("fr-title").textContent === "Download one file"`, 3000));
  await click("#fr-next");
  await says(NO_FILE);
  await click("#fr-next");
  await songsIn();
  check("card, no file: the last step says it too", (await seen()).step === "Step 5 of 5" && (await says(NO_FILE)), JSON.stringify(await seen()));
  await clickButton("#fr-extra", /^Back to step 3$/);
  check("card, no file: and its button goes to step 3 as well, past the card", (await seen()).title === "Download one file", (await seen()).title);
}

// Next, Back or Skip while the file is still on its way: every step that needs it knows of it, and it is fetched once.
export async function fileOnItsWay(kit) {
  const { ev, click, clickButton, waitFor, shot, sleep, check, calls, metrics } = kit, { seen, says, launch } = tools(kit);
  const GETTING = "I'm getting my file. This can take a few minutes.";
  const bar = () => ev(`const p = document.querySelector("#fr-extra progress"), b = [...document.querySelectorAll("#fr-extra button")].find((x) => x.textContent === "Download"); return (p ? p.getAttribute("value") + " " + p.getAttribute("aria-label") : "no bar") + ", " + (b ? (b.disabled ? "Download off" : "Download on") : "no button")`);
  const at = (n) => waitFor(`return document.getElementById("fr-step").textContent.startsWith("Step ${n} of")`, 3000);
  const songsIn = () => ev(`await window.__TAURI__.core.invoke("load_setlist", { setlistJson: ${JSON.stringify(JSON.stringify({ setlist: SONGS }))} }); document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: __mock.st.songs })); return true`);
  const go = () => ev(`__mock.st.downloadHold = null; return true`), bad = () => ev(`return window.__bad.join(" | ")`);
  // Step 3 with the download standing at 37 %.
  const begun = async (card, error = null) => {
    await launch(card);
    await ev(`Object.assign(__mock.st, { downloadSteps: [5, 37, 100], downloadHold: 37, downloadError: ${JSON.stringify(error)} }); window.__bad = []; addEventListener("unhandledrejection", (e) => window.__bad.push(String(e.reason))); return true`);
    await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => b.textContent === "Download")`, 4000);
    await clickButton("#fr-extra", /^Download$/);
    await waitFor(`return document.querySelector("#fr-extra progress")?.value === 37`, 3000);
  };
  await begun({ says: "works", takes: 1500 });
  await sleep(1200); // the wave rests: no news for a second
  await click("#fr-next");
  await at(4);
  const waits = (await says(GETTING)) && (await seen());
  check("file on its way: the card's step says so, with its bar", waits && waits.step === "Step 4 of 5" && waits.wave && waits.buttons.join() === "Next" && waits.filled.join() === "Next" && waits.links.join() === "Back,Skip setup" && (await bar()) === "37 Download, no button", `${JSON.stringify(await seen())} ${await bar()}`);
  const picture = () => ev(`return document.querySelector("#fr-extra canvas.wave")?.toDataURL()`), one = await picture();
  await sleep(150);
  check("file on its way: an old number is no news, so the wave stands", !!one && one === (await picture()));
  for (const [size, w, h, scale] of [["100", 420, 600, 1], ["150", 420, 600, 1.5], ["200pct", 210, 300, 2]]) { await metrics(w, h, scale); await sleep(150); await shot(`file-on-its-way-card-${size}`); }
  await metrics(420, 600, 1);
  await ev(`__mock.emit("download-progress", { downloaded: 60, total: 100, percent: 60 }); return true`);
  check("file on its way: the next number shows here", (await bar()) === "60 Download, no button", await bar());
  await click("#fr-back");
  check("file on its way: back on step 3 its bar is there, and no second Download", (await at(3)) && (await says(GETTING)) && (await bar()) === "60 Download, Download off", `${JSON.stringify(await seen())} ${await bar()}`);
  await shot("file-on-its-way-step-3");
  // The guide closed and opened again.
  await click("#fr-skip");
  await click("#s-advanced");
  await click("#s-guide");
  for (const n of [2, 3]) { await click("#fr-next"); await at(n); }
  check("file on its way: so it is in a guide that was closed and opened again", (await says(GETTING)) && (await bar()) === "60 Download, Download off", `${JSON.stringify(await seen())} ${await bar()}`);
  await click("#fr-next");
  await at(4);
  await go();
  check("file on its way: with the file the card's step goes on by itself", (await says(LOOKING)) && (await bar()) === "no bar, no button" && (await says(STATES.works[0], 5000)), `${JSON.stringify(await seen())} ${await bar()}`);
  check("file on its way: fetched once, and remembered", (await calls("download_model")) === 1 && (await ev(`return localStorage.getItem("voxxa.lastModel")`)) === '"Tiny"', String(await calls("download_model")));
  // It fails while the person is on another step: that one says that it has no file, and step 3 offers it again.
  await begun({ says: "works" }, "network error: mock");
  await click("#fr-next");
  await says(GETTING);
  await go();
  check("file on its way, failed on the card's step: no file, no bar, back to step 3", (await says(NO_FILE, 5000)) && (await bar()) === "no bar, no button" && (await seen()).buttons.join() === "Back to step 3,Next", JSON.stringify(await seen()));
  await clickButton("#fr-extra", /^Back to step 3$/);
  check("file on its way, failed: step 3 offers it again", (await at(3)) && (await waitFor(`return /^I need one file/.test(document.getElementById("fr-msg").textContent)`, 3000)) && (await bar()) === "no bar, Download on", await bar());
  // And while the person is back on step 3: there it says why.
  await begun({ says: "works" }, "network error: mock");
  await click("#fr-next");
  await says(GETTING);
  await click("#fr-back");
  await says(GETTING);
  await go();
  check("file on its way, failed on step 3: why, and Download once more", (await says("The download didn't finish. Check the internet, then press “Download” again.")) && (await bar()) === "no bar, Download on" && !(await seen()).wave, `${JSON.stringify(await seen())} ${await bar()}`);
  check("file on its way: no fault of the program behind it", (await bad()) === "", await bad());
  // A build without the card: the last step waits for it the same way.
  for (const error of [null, "network error: mock"]) {
    await begun(null, error);
    await click("#fr-next");
    await at(4);
    await songsIn();
    check(`file on its way, no card in the build: the last step says so${error ? " (it will fail)" : ""}`, (await says(GETTING)) && (await bar()) === "37 Download, no button" && (await seen()).buttons.join() === "Finish anyway", `${JSON.stringify(await seen())} ${await bar()}`);
    await go();
    if (error) check("file on its way, no card, failed: no file, back to step 3", (await says(NO_FILE, 5000)) && (await bad()) === "", `${JSON.stringify(await seen())} ${await bad()}`);
    else check("file on its way, no card: and goes on to the test", (await waitFor(`return [...document.querySelectorAll("#fr-extra button")].some((b) => /20-second/.test(b.textContent))`, 4000)) && (await bar()) === "no bar, no button", JSON.stringify(await seen()));
    await click("#fr-skip");
  }
  await ev(`localStorage.clear(); return true`);
  await kit.look("dark");
}

// A build without the card: the guide has its four steps and no word about graphics cards.
export async function noCard(kit) {
  const { ev, click, waitFor, check } = kit, { launch } = tools(kit);
  await launch(null, HERE);
  await waitFor(`return document.getElementById("fr-step").textContent === "Step 4 of 4"`, 3000);
  const steps = [];
  for (let i = 0; i < 4; i++) {
    steps.push(await ev(`return document.getElementById("fr-step").textContent + " " + document.getElementById("fr-title").textContent + ": " + document.querySelector("#firstrun .fr-card").innerText`));
    if (i < 3) { await click("#fr-back"); await waitFor(`return document.getElementById("fr-step").textContent === "Step ${3 - i} of 4"`, 3000); }
  }
  check("no card in the build: four steps, and no word about graphics cards", /^Step 4 of 4 Try it/.test(steps[0]) && /^Step 3 of 4 Download/.test(steps[1]) && !steps.some((t) => /graphics|driver/i.test(t)), steps.map((t) => t.slice(0, 40)).join(" | "));
  await click("#fr-skip");
}

// From the check page: the line about the card has a button, which opens the step alone over the check and comes back to it.
export async function fromCheck(kit) {
  const { ev, click, waitFor, shot, sleep, check, calls, checkOpen } = kit, { seen, says, launch } = tools(kit);
  const LATE = "I can't use this PC's graphics card, so I'll be late. Tell the person who looks after this PC.";
  const row = () => ev(`const r = [...document.querySelectorAll("#h-rows li")].find((l) => l.querySelector(".h-name").textContent === "Understanding"); return r ? r.querySelector(".h-text").innerText + " | " + (document.activeElement.id || document.activeElement.tagName) : null`);
  // A Companion start, and what it is told.
  const deck = async (ticket) => {
    await ev(`__mock.st.emitted = []; __mock.emit("gate-check", { ticket: ${ticket} }); return true`);
    await waitFor(`return __mock.st.emitted.some((e) => e.event === "gate-verdict")`, 3000);
    return ev(`return __mock.st.emitted.filter((e) => e.event === "gate-verdict").map((e) => e.payload)`);
  };
  for (const look of ["day", "dark"]) {
    await launch({ says: "driver", takes: 200 }, { ...HERE, "voxxa.firstLaunchDone": 1 }, look);
    await sleep(600);
    await ev(`__mock.st.health.result.ears = { model: "Tiny", backend: "cpu" };
      await window.__TAURI__.core.invoke("load_setlist", { setlistJson: ${JSON.stringify(JSON.stringify({ setlist: SONGS }))} }); document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: __mock.st.songs })); return true`);
    await click('[data-mode="songs"]');
    await checkOpen();
    check(`the check's line about the card has a button (${look})`, (await waitFor(`return !!document.getElementById("to-card")`, 3000)) && (await row())?.startsWith(`${LATE} What can I do?`), await row());
    await shot(`card-from-check-line-${look}`);
    await click("#to-card");
    check(`it opens the step alone, over the check (${look})`, await says(STATES.driver[0], 3000));
    const alone = await seen();
    check(`and there Back is the way out, and nothing of the guide (${look})`, alone.step === "" && alone.links.length === 0 && alone.buttons.join() === "Get the driver,Check again,Back" && alone.filled.join() === "Get the driver" && alone.name === NAME && alone.bars === BARS, JSON.stringify(alone));
    await shot(`card-from-check-${look}`);
    await click("#fr-next");
    check(`Back leads to the check as it was (${look})`, (await waitFor(`return document.getElementById("firstrun").hidden && document.getElementById("health").checkVisibility()`, 2000)) && (await row())?.endsWith("| to-card"), await row());
    if (look === "dark") break;
    // A start from outside (a Stream Deck) is not told to finish a guide that nobody opened: this page goes, and the check answers.
    await click("#to-card");
    await says(STATES.driver[0], 3000);
    const starts = await calls("start_listening"), outside = await deck(101);
    check("a start from outside closes the card's page, and the check under it answers", outside.length === 1 && outside[0].ticket === 101 && outside[0].ready === true && (await waitFor(`return document.getElementById("firstrun").hidden && document.getElementById("health").hidden`, 2000)) && (await calls("start_listening")) === starts, JSON.stringify(outside));
    await click('[data-mode="songs"]');
    await checkOpen();
    await waitFor(`return !!document.getElementById("to-card")`, 3000);
    // After a fault a card comes back by itself, without a trial: the step says so, and the check under it is not left with the old line.
    await ev(`__mock.st.card.now = "works"; return true`);
    await click("#to-card");
    const back = await says(STATES.works[0], 3000);
    await ev(`__mock.st.health.result.ears = { model: "Tiny", backend: "vulkan" }; return true`);
    await click("#fr-next");
    check("a card that came back by itself: the check looks again, and the line is gone", back && (await waitFor(`return !document.getElementById("to-card") && !document.getElementById("h-start").disabled`, 4000)) && (await row()) === null, String(await row()));
    await ev(`__mock.st.card.now = "driver"; __mock.st.health.result.ears = { model: "Tiny", backend: "cpu" }; return true`);
    await click("#h-again");
    await waitFor(`return !!document.getElementById("to-card")`, 4000);
    // A new trial from here: the check follows it by itself.
    await click("#to-card");
    await says(STATES.driver[0], 3000);
    await ev(`Object.assign(__mock.st.card, { says: "works", takes: 1500 }); __mock.st.health.result.ears = { model: "Tiny", backend: "vulkan" }; return true`);
    const checks = await calls("check_ready");
    await kit.clickButton("#fr-extra", /^Check again$/);
    const trying = (await says(LOOKING)) && (await seen());
    check("while it looks, Back is there", trying && trying.buttons.join() === "Back", JSON.stringify(trying));
    check("a card that works now says so here too", (await says(STATES.works[0], 5000)) && (await seen()).buttons.join() === "Back" && (await seen()).filled.join() === "Back");
    await click("#fr-next");
    check("and the check has looked again: the line is gone", (await waitFor(`return __mock.calls.filter((c) => c.cmd === "check_ready").length > ${checks}`, 4000)) && (await checkOpen()) && (await row()) === null, String(await row()));
    check("a visit from the check answers nothing in the guide", (await ev(`return localStorage.getItem("voxxa.cardSeen")`)) === null);
    await click("#h-close");
  }
  // While voxxa changes slides the line has no button: the page would lie over STOP, and no card is tried in a session.
  await click("#h-start");
  await waitFor(`return document.getElementById("health").hidden && __mock.st.running`, 4000);
  await waitFor(`return document.getElementById("run-check").checkVisibility()`, 3000);
  await click("#run-check");
  check("in a session the check says the same, and has no button for the card", (await waitFor(`return [...document.querySelectorAll("#h-rows li .h-text")].some((e) => e.innerText === ${JSON.stringify(LATE)})`, 4000)) && (await ev(`return !document.getElementById("to-card")`)), await row());
  await click("#h-close");
  await click('[data-mode="off"]');
  await waitFor(`return !__mock.st.running`, 3000);
  await ev(`localStorage.clear(); return true`);
  await kit.look("dark");
}
