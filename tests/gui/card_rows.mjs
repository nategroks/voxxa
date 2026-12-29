// The Run card's three cards (the Resume card, the suggestion, the Off question) leave STOP, Next and Back at the window's foot in
// sight and working, by mouse and by keyboard, and the page behind them stays out of reach. In a file of its own, so it can run
// alone. Placeholder words only.
import fs from "node:fs";
const LONG = "foxtrot golf hotel india juliet kilo lima mike november oscar papa quebec romeo sierra tango uniform victor whiskey xray yankee zulu";
const SONGS = [
  { title: "Alpha Hymn", slides: [{ id: 0, text: "alpha bravo\ncharlie" }, { id: 1, text: "delta echo" }] },
  { title: "Bravo Hymn", slides: [{ id: 2, text: LONG }, { id: 3, text: "hotel india" }, { id: 4, text: "juliet kilo" }] },
];
const CARDS = ["resume", "suggest", "off-confirm"], GROUP = ["run-back", "run-next-btn", "run-stop"];
// The window's own size at 100, 125, 150 and 200 %, and the smallest one a person can make of it (the text at 100 %).
const { minWidth = 0, minHeight = 0 } = JSON.parse(fs.readFileSync(new URL("../../src-tauri/tauri.conf.json", import.meta.url), "utf8")).app.windows.find((w) => w.label === "main");
const SMALLEST = [minWidth, minHeight], SIZES = [[420, 600, 1], [336, 480, 1.25], [280, 400, 1.5], [210, 300, 2], ...(minWidth ? [[...SMALLEST, 1]] : [])];

export default async function cardRows({ ev, click, waitFor, load, shot, sleep, send, check, calls, checkOpen, metrics, look }) {
  // A page of its own: songs, an app that takes only Next and Back (so its two buttons are live), voxxa on the third line.
  const fresh = async () => {
    await ev(`localStorage.clear(); localStorage.setItem("voxxa.firstLaunchDone", "1"); return true`);
    await load();
    await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true;
      __mock.st.presenter = { kind: "open_song", display_name: "Stand-in", connected: true, capabilities: { can_blank: true, can_goto_slide: false, can_query_state: false } };
      const input = document.getElementById("file-input"), dt = new DataTransfer(); dt.items.add(new File([${JSON.stringify(JSON.stringify({ setlist: SONGS }))}], "placeholder.json", { type: "application/json" })); input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
    await waitFor(`return __mock.st.songs && __mock.st.songs.length === 2`, 3000);
    await click('[data-mode="songs"]'); await checkOpen(); await click("#h-start");
    await waitFor(`return document.getElementById("run-stop").checkVisibility()`, 4000);
    await ev(`__mock.goto(2); return true`);
    return waitFor(`return document.getElementById("run-now-line").textContent.startsWith("foxtrot")`, 3000);
  };
  const up = (id, ms = 3000) => waitFor(`return document.getElementById(${JSON.stringify(id)}).checkVisibility()`, ms);
  const gone = (id, ms = 3000) => waitFor(`return !document.getElementById(${JSON.stringify(id)}).checkVisibility()`, ms);
  // Each card as it comes, and the answer that ends it without another act.
  const ask = {
    resume: async () => { await ev(`__mock.st.uncertain = true; return true`); return up("resume"); },
    suggest: async () => { await ev(`__mock.emit("suggestion", { song: 1 }); return true`); return up("suggest"); },
    "off-confirm": async () => { await ev(`document.querySelector('[data-mode="off"]').click(); return true`); return up("off-confirm"); },
  };
  const end = async (id) => { await ev(`document.getElementById(${JSON.stringify({ resume: "resume-yes", suggest: "suggest-no", "off-confirm": "off-keep" }[id])}).click(); return true`); return gone(id); };
  // What a person's pointer finds in the middle of a control, and a real press there.
  const middle = (id) => ev(`const r = document.getElementById(${JSON.stringify(id)}).getBoundingClientRect(); return { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 }`);
  const under = (id) => ev(`await new Promise((done) => requestAnimationFrame(() => setTimeout(done))); const r = document.getElementById(${JSON.stringify(id)}).getBoundingClientRect(), e = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2); return e ? e.closest("[id]").id : "nothing"`);
  const press = async (id) => { const p = await middle(id); for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, ...p, button: "left", clickCount: 1 }); await sleep(100); };
  const key = async (k, code, vk, text) => { const e = { key: k, code, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk }; await send("Input.dispatchKeyEvent", { type: "keyDown", text, ...e }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...e }); };
  const tab = async () => { await key("Tab", "Tab", 9); return ev(`const e = document.activeElement; return e === document.body ? "" : e.id || e.tagName`); };
  const focused = () => ev(`const e = document.activeElement; return e === document.body ? "body" : e.id || e.tagName`);
  const steps = () => ev(`return __mock.calls.filter((c) => c.cmd === "step_manual").map((c) => c.args.delta).join(",")`);
  const leftover = () => ev(`return [...document.querySelectorAll("[inert]")].map((e) => e.id || e.className || e.tagName).join(" ")`);
  // Every button of the card can be brought into sight inside the card, whole, and takes a press there.
  const reach = (id) => ev(`const card = document.querySelector("#${id} .card"), bad = [];
    for (const b of card.querySelectorAll("button")) {
      b.scrollIntoView({ block: "nearest" });
      const r = b.getBoundingClientRect(), c = card.getBoundingClientRect(), hit = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2);
      if (r.top < Math.max(0, c.top) - 0.5 || r.bottom > Math.min(innerHeight, c.bottom) + 0.5 || r.height < 44 || hit !== b) bad.push(b.id + " " + [r.top, r.bottom, c.top, c.bottom].map(Math.round).join(",") + " " + (hit && hit.id));
    }
    card.scrollTop = 0;
    return bad.join(" | ")`);

  // What the card shows as it opens, before any scroll: its question, and its line where it has one.
  const opensWith = (id) => ev(`const c = document.querySelector("#${id} .card"), box = c.getBoundingClientRect(), says = [...c.querySelectorAll(".card-q, .card-line")];
    return { whole: c.scrollTop === 0 && says.every((e) => { const r = e.getBoundingClientRect(); return r.height > 0 && r.top >= box.top && r.bottom <= box.bottom; }), say: says.map((e) => Math.round(e.getBoundingClientRect().bottom)).join() + " in a card that ends at " + Math.round(box.bottom) }`);

  // --- Seen, and it works: the mouse ---
  // A 1080p screen at 200 % leaves about 460 for the inside of a window.
  check("the window has a smallest size, and it fits on a small screen", minWidth > 0 && minHeight > 0 && minWidth <= 360 && minHeight <= 420, SMALLEST.join(" × "));
  await metrics(420, 600, 1);
  check("cards: voxxa runs on the third line", await fresh());
  for (const id of CARDS) {
    await ask[id]();
    const seen = []; for (const b of GROUP) seen.push(await under(b));
    check(`cards (${id}): STOP, Next and Back are in sight under it`, seen.join() === GROUP.join(), seen.join());
    const before = await calls("follow");
    await press("run-stop");
    check(`cards (${id}): a real click on STOP stops voxxa, and the card is still there to answer`, (await calls("follow")) === before + 1 && (await ev(`return __mock.st.following === 2`)) && (await up(id, 200)), `${await calls("follow")} of ${before + 1}`);
    await end(id);
    await ev(`__mock.follow(4, 2); return true`);
    await waitFor(`return document.getElementById("run-stop").dataset.face === "stop"`, 3000);
  }
  await ask.resume();
  const [n0, moves] = [await steps(), ["1", "-1"]];
  await press("run-next-btn"); await press("run-back");
  check("cards: real clicks on Next and Back one move one line each", (await steps()) === [n0, ...moves].filter(Boolean).join(","), `${n0} -> ${await steps()}`);
  await end("resume");

  // An app that only gets key presses: Next and Back one do nothing in voxxa's own window, so they are off under a card as without one.
  await ev(`__mock.st.presenter = { kind: "keystroke", display_name: "Stand-in", connected: true, capabilities: { can_blank: false } }; return true`);
  await ask.resume(); await sleep(1200); // a poll later
  const [f0, s0] = [await calls("follow"), await steps()];
  await press("run-next-btn"); await press("run-stop");
  check("cards: with key presses only, Next and Back one stay off and STOP works", (await ev(`return document.getElementById("run-back").disabled && document.getElementById("run-next-btn").disabled`)) && (await steps()) === s0 && (await calls("follow")) === f0 + 1, `${await steps()} ${await calls("follow")}`);
  await end("resume");

  // --- The keyboard: Tab goes round the card and the three buttons, never to the page behind; Enter on STOP stops voxxa ---
  for (const id of CARDS) {
    await fresh();
    await ev(`document.getElementById("run-check").focus(); return true`);
    await ask[id]();
    check(`cards (${id}): it opens with ${id === "off-confirm" ? "“Keep voxxa on”" : "no button"} focused, and with its question in sight`, (await ev(`const e = document.activeElement; return e.id || (e.matches("#${id} .card") ? "the card" : e.tagName)`)) === (id === "off-confirm" ? "off-keep" : "the card") && (await ev(`return document.querySelector("#${id} .card").scrollTop === 0`)), await focused());
    const stops = []; for (let i = 0; i < 14; i++) stops.push(await tab());
    const inside = await ev(`return [...document.querySelectorAll("#${id} button")].map((b) => b.id)`);
    check(`cards (${id}): the first Tab goes to its ${id === "off-confirm" ? "other" : "first"} answer, not to Next or Back one`, stops[0] === inside[id === "off-confirm" ? 1 : 0], stops[0]);
    const stray = [...new Set(stops)].filter((s) => s && !inside.includes(s) && !GROUP.includes(s)), missed = [...inside, ...GROUP].filter((s) => !stops.includes(s));
    check(`cards (${id}): Tab reaches the card and the three buttons, and nothing behind it`, stray.length === 0 && missed.length === 0, `behind it: ${stray.join() || "none"}; not reached: ${missed.join() || "none"}`);
    for (let i = 0; i < 14 && (await focused()) !== "run-stop"; i++) await tab();
    const before = await calls("follow");
    await key("Enter", "Enter", 13, "\r"); await sleep(100);
    check(`cards (${id}): Enter on STOP stops voxxa`, (await focused()) === "run-stop" && (await calls("follow")) === before + 1, `${await focused()} ${await calls("follow")} of ${before + 1}`);
    await end(id);
    check(`cards (${id}): nothing stays out of reach once it is gone`, (await leftover()) === "", await leftover());
  }

  // --- Focus: it goes back to where it was; on STOP it stays, before and after ---
  await fresh();
  await ev(`document.getElementById("run-check").focus(); return true`);
  await ask.suggest(); await end("suggest");
  check("cards: focus goes back to the page's control", (await focused()) === "run-check", await focused());
  await ev(`document.getElementById("run-stop").focus(); return true`);
  await ask.resume();
  check("cards: a card does not take the focus from STOP", (await focused()) === "run-stop", await focused());
  await ev(`__mock.st.uncertain = false; return true`);
  check("cards: and leaves it there when it goes by itself", (await gone("resume")) && (await focused()) === "run-stop", await focused());
  await ev(`document.getElementById("run-check").focus(); return true`);
  await ask.resume();
  await ev(`document.getElementById("run-stop").focus(); __mock.st.uncertain = false; return true`);
  check("cards: a card that goes while the focus is on STOP does not take it away", (await gone("resume")) && (await focused()) === "run-stop", await focused());
  await ask.suggest();
  await ev(`document.getElementById("suggest-no").focus(); return true`);
  await key("Escape", "Escape", 27);
  check("cards: Escape in the card closes it", await gone("suggest", 500));
  await ev(`document.getElementById("run-check").focus(); return true`);
  await ask.resume();
  const said = await calls("confirm_position");
  await key("Escape", "Escape", 27);
  check("cards: Escape right after a card opened closes it and answers nothing, and a doubt that goes on asks again", (await gone("resume", 500)) && (await up("resume")) && (await calls("confirm_position")) === said, `${await calls("confirm_position")} of ${said}`);
  await end("resume");
  // One card takes another's place: the focus is in the new one, and goes back to the page's control once the last one is gone.
  await ev(`document.getElementById("run-check").focus(); return true`);
  await ask.resume(); await tab();
  await ev(`__mock.st.uncertain = false; __mock.emit("suggestion", { song: 1 }); return true`);
  check("cards: a card in another's place has the focus, and the first Tab goes to its first answer", (await ev(`return document.activeElement.matches("#suggest .card")`)) && (await tab()) === "suggest-yes", await focused());
  await end("suggest");
  check("cards: and then it goes back to the page's control", (await focused()) === "run-check", await focused());

  // --- Every size, with a long line: the card stands above the group whatever the page's scroll, and its answers are in reach ---
  await fresh();
  const place = () => ev(`const card = document.querySelector(".run-overlay:not([hidden])"), o = card.getBoundingClientRect(), g = document.getElementById("run-bottom").getBoundingClientRect(), s = document.getElementById("run-stop").getBoundingClientRect();
    return { ok: getComputedStyle(card).position === "fixed" && getComputedStyle(card).transform === "none" && o.top === 0 && o.left === 0 && Math.round(o.right) === innerWidth && Math.abs(o.bottom - g.top) <= 1 && s.bottom <= innerHeight, say: [o.top, o.left, o.right, o.bottom, g.top, s.bottom].map(Math.round).join(" ") }`);
  for (const id of CARDS) {
    await ask[id]();
    for (const [w, h, scale] of SIZES) {
      await metrics(w, h, scale); await sleep(250);
      for (const foot of [false, true]) {
        await ev(`document.getElementById("simple").scrollTop = ${foot ? 1e4 : 0}; return true`);
        const p = await place();
        check(`cards (${id}) at ${w} × ${h}${foot ? ", the page scrolled to its foot" : ""}: it ends where the group begins`, p.ok, p.say);
      }
      await ev(`document.getElementById("simple").scrollTop = 0; return true`);
      const seen = []; for (const b of GROUP) seen.push(await under(b));
      check(`cards (${id}) at ${w} × ${h}: the three buttons are in sight`, seen.join() === GROUP.join(), seen.join());
      const bad = await reach(id), opens = await opensWith(id);
      check(`cards (${id}) at ${w} × ${h}: each of its own buttons is in reach`, bad === "", bad);
      if (w >= minWidth) check(`cards (${id}) at ${w} × ${h}: it opens with its question and a long line whole`, opens.whole, opens.say);
      if (id === "resume" || w === 210) for (const theme of ["dark", "day"]) { await look(theme); await sleep(80); await shot(`card-${id}-${w}x${h}-${theme}`); }
      await look("dark");
    }
    await metrics(420, 600, 1); await sleep(200);
    await end(id);
  }

  // --- The whole way of an answer in the smallest window: the card is scrolled to the answer, and comes back at its question ---
  await fresh();
  await metrics(210, 300, 2); await sleep(200);
  const asks = (line) => waitFor(`return document.getElementById("resume").checkVisibility() && document.getElementById("resume-line").textContent === ${JSON.stringify(line)}`, 5000);
  const answer = async (id) => { await ev(`document.getElementById(${JSON.stringify(id)}).scrollIntoView({ block: "nearest" }); return true`); await press(id); };
  await ev(`__mock.st.sent = 2; __mock.st.uncertain = __mock.st.lateKey = true; return true`);
  await asks(LONG);
  await answer("resume-ahead");
  check("cards: No, it's ahead: the card comes back with the next line, and opens at its question", (await asks("hotel india")) && (await under("resume-q")) === "resume-q" && (await ev(`return document.querySelector("#resume .card").scrollTop === 0`)), `${await ev(`return document.getElementById("resume-line").textContent + " " + document.querySelector("#resume .card").scrollTop`)}`);
  // A press on Next under the card moves voxxa's count: the answer is then about a line that is not the counted one any more.
  await ev(`__mock.st.sent = 4; return true`);
  await sleep(1200);
  await answer("resume-yes");
  check("cards: an answer about a line that is no longer counted changes nothing, and the card asks again", (await asks("juliet kilo")) && (await ev(`return __mock.st.uncertain && __mock.st.sent === 4`)), await ev(`return document.getElementById("resume-line").textContent`));
  await answer("resume-yes");
  await sleep(2200); // two polls later
  check("cards: Yes ends it", (await gone("resume", 200)) && (await ev(`return !__mock.st.uncertain && __mock.st.sent === 4`)));
  // The count left the set, and a refused move took the conductor along: no slide is "now" for voxxa, and the doubt goes on.
  await ev(`__mock.st.current = null; __mock.st.sent = -1; __mock.st.uncertain = __mock.st.lateKey = true; return true`);
  check("cards: with no slide at all the card asks all the same, without a line", await asks(""), await ev(`return document.getElementById("resume").checkVisibility() + " " + document.getElementById("resume-line").textContent`));
  await answer("resume-ahead");
  check("cards: and No, it's ahead leads back to the first line", (await asks("alpha bravo")) && (await ev(`return __mock.st.uncertain && __mock.st.sent === 0`)), await ev(`return document.getElementById("resume-line").textContent + " " + __mock.st.sent`));
  await answer("resume-yes");
  check("cards: which Yes ends", await waitFor(`return !__mock.st.uncertain && !document.getElementById("resume").checkVisibility()`, 2000));
  await ev(`__mock.st.sent = undefined; __mock.goto(2); return true`);
  await ask["off-confirm"]();
  check("cards (off-confirm): in the smallest window too it opens at its question", (await under("off-q")) === "off-q" && (await focused()) === "off-keep", `${await under("off-q")} ${await focused()}`);
  await end("off-confirm");
  await metrics(420, 600, 1); await sleep(200);

  // --- A notice over a card: it stands above the group, so it never takes STOP's press ---
  await ask.resume();
  await ev(`__mock.presenterError("let go of Shift, Ctrl, Alt and Win, then press the key again"); return true`);
  await waitFor(`return !!document.querySelector("#toast-container .toast")`, 2000);
  for (const [w, h, scale] of SIZES) {
    await metrics(w, h, scale); await sleep(250);
    check(`cards: a notice over the card leaves STOP free at ${w} × ${h}`, (await ev(`return !!document.querySelector("#toast-container .toast")`)) && (await under("run-stop")) === "run-stop", await under("run-stop"));
  }
  await metrics(420, 600, 1); await sleep(200);
  await end("resume");

  // --- STOP under a card raises its flag: it stands beside the card, never over the question, the line or the three buttons ---
  await fresh();
  const flagged = () => ev(`const r = (e) => e.getBoundingClientRect(), hit = (a, b) => a.top < b.bottom && b.top < a.bottom && a.left < b.right && b.left < a.right;
    const up = [...document.querySelectorAll("#flags .flag:not(.leaving), #flags .flag-more")].filter((e) => !e.hidden).map(r), card = document.querySelector(".run-overlay:not([hidden]) .card");
    return { shown: up.length, over: [card, ...document.querySelectorAll(${JSON.stringify(GROUP.map((id) => `#${id}`).join())})].filter((e) => up.some((f) => hit(f, r(e)))).map((e) => e.id || "the card").join(), say: up.map((f) => Math.round(f.top) + "-" + Math.round(f.bottom)).join(" ") + ", the card " + Math.round(r(card).top) + "-" + Math.round(r(card).bottom) }`);
  for (const id of CARDS) {
    await ask[id]();
    await press("run-stop");
    await ev(`__mock.emit("flag", { kind: "manual", cause: "stop", text: "Manual: juliet kilo.", detail: "Lima mike.", action: "listen" }); return true`);
    for (const [w, h, scale] of SIZES) {
      await metrics(w, h, scale); await sleep(700); // the flags look for their place twice a second
      const f = await flagged();
      check(`cards (${id}): the flag of a STOP stands beside the card at ${w} × ${h}`, f.over === "" && (h < 600 || f.shown === 1), `over ${f.over || "nothing"}; ${f.say}`);
    }
    await metrics(420, 600, 1); await sleep(700);
    await shot(`card-${id}-flag`);
    // Where no room is left beside the card, the flag comes once the card is gone.
    await metrics(336, 480, 1.25);
    await end(id);
    check(`cards (${id}): and it is there once the card is gone`, await waitFor(`return [...document.querySelectorAll("#flags .flag:not(.leaving), #flags .flag-more")].some((e) => !e.hidden && e.checkVisibility())`, 2000));
    await metrics(420, 600, 1); await sleep(200);
    await ev(`__mock.follow(4, 2); return true`);
    await waitFor(`return document.getElementById("run-stop").dataset.face === "stop"`, 3000);
  }

  // --- The check page is over the group: a card over it covers the whole window, and neither gives back what the other still holds ---
  await fresh();
  await click("#run-check");
  await waitFor(`return document.getElementById("health").checkVisibility()`, 4000);
  await ask.suggest();
  const covers = () => ev(`const r = document.querySelector(".run-overlay:not([hidden])").getBoundingClientRect(); return r.top === 0 && Math.round(r.bottom) === innerHeight`);
  const reached = async (n = 12) => { const out = new Set(); for (let i = 0; i < n; i++) out.add(await tab()); return [...out].filter(Boolean); };
  let where = await reached();
  check("cards: over the check page a card covers the window, and Tab stays in it", (await covers()) && where.every((id) => id.startsWith("suggest-")), where.join());
  await end("suggest");
  where = []; for (let i = 0; i < 12; i++) if (await tab()) where.push(await ev(`return document.getElementById("health").contains(document.activeElement) ? "in" : document.activeElement.id`));
  check("cards: gone, Tab stays in the check page", where.length > 0 && where.every((w) => w === "in"), where.join());
  await ask.suggest();
  await ev(`document.getElementById("h-close").click(); return true`); // as an Off from the tray closes the check under the card
  await sleep(200);
  check("cards: the check goes under a card: the three buttons are back in sight, the page is not in reach", !(await covers()) && (await under("run-stop")) === "run-stop" && (await reached()).every((id) => id.startsWith("suggest-") || GROUP.includes(id)), (await reached()).join());
  await end("suggest");
  check("cards: and nothing stays out of reach", (await leftover()) === "", await leftover());

  // The check page can open under a card (a start from a Companion, or the big button after STOP): the card is over it, then it is in front.
  await ask.suggest();
  await ev(`document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
  await waitFor(`return document.getElementById("health").checkVisibility()`, 4000);
  where = await reached();
  check("cards: the check opens under a card: the card covers the window, and Tab stays in it", (await covers()) && where.every((id) => id.startsWith("suggest-")), where.join());
  await end("suggest");
  where = []; for (let i = 0; i < 12; i++) if (await tab()) where.push(await ev(`return document.getElementById("health").contains(document.activeElement) ? "in" : document.activeElement.id`));
  check("cards: then the check is in front, with nothing behind it in reach", where.length > 0 && where.every((w) => w === "in"), where.join());
  await click("#h-close");
  check("cards: and the page is whole again", (await waitFor(`return !document.getElementById("health").checkVisibility()`, 2000)) && (await leftover()) === "", await leftover());

  // --- The check opened under a card has the keys once the card is answered, so Esc closes it. What had them before stands behind it now ---
  for (const [page, before] of [["Simple mode", "run-check"], ["Simple mode", ""], ["Advanced mode", "next-btn"]]) for (const id of ["resume", "suggest"]) {
    await fresh();
    if (page === "Advanced mode") { await ev(`document.getElementById("s-advanced").click(); return true`); await waitFor(`return document.getElementById("listen-btn").checkVisibility()`, 2000); }
    await ev(`document.activeElement.blur(); document.getElementById(${JSON.stringify(before)})?.focus(); return true`);
    const had = await focused();
    await ask[id]();
    await ev(`document.dispatchEvent(new CustomEvent("voxxa-open-check")); return true`);
    await up("health", 4000);
    await waitFor(`return document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000); // its answer takes the focus itself if nothing has it
    await end(id);
    const has = await focused();
    await key("Escape", "Escape", 27);
    check(`cards (${id}) over ${page}: a check opened under it has the keys next, and Esc closes it`, had === (before || "body") && has === "health" && (await gone("health", 1000)) && (await leftover()) === "", `${had} -> ${has} ${await leftover()}`);
  }

  // --- Advanced mode: STOP stands on its Slides page, and works under a card there too ---
  for (const id of CARDS) {
    await fresh();
    if (id === "off-confirm") await ask[id](); // Simple mode's question; the page is changed under it
    await ev(`document.getElementById("s-advanced").click(); return true`);
    await waitFor(`return document.getElementById("listen-btn").checkVisibility()`, 2000);
    if (id !== "off-confirm") { await ev(`document.getElementById("next-btn").focus(); return true`); await ask[id](); }
    await sleep(1200); // a poll later
    check(`cards (${id}) over Advanced mode: STOP is in sight`, (await under("listen-btn")) === "listen-btn", await under("listen-btn"));
    const stops = await reached(), inside = await ev(`return [...document.querySelectorAll("#${id} button")].map((b) => b.id)`);
    check(`cards (${id}) over Advanced mode: Tab reaches the card and STOP, and nothing behind it`, [...stops].sort().join() === [...inside, "listen-btn"].sort().join(), stops.join());
    const at = await steps();
    await press("next-btn"); await ev(`document.activeElement.blur(); return true`); await key("n", "KeyN", 78, "n");
    check(`cards (${id}) over Advanced mode: the page's other controls and its keys do nothing`, (await steps()) === at, `${at} -> ${await steps()}`);
    const before = await calls("follow");
    await press("listen-btn");
    check(`cards (${id}) over Advanced mode: a real click on STOP stops voxxa, and the card is still there`, (await calls("follow")) === before + 1 && (await up(id, 200)), `${await calls("follow")} of ${before + 1}`);
    await ev(`__mock.follow(4, 2); return true`); // following again: the button is STOP in the pictures
    for (const [w, h, scale] of SIZES) {
      await metrics(w, h, scale); await sleep(1200); // a poll later: the button's face is back
      check(`cards (${id}) over Advanced mode at ${w} × ${h}: STOP is in sight, the card above it`, (await under("listen-btn")) === "listen-btn" && (await ev(`return document.querySelector("#${id} .card").getBoundingClientRect().bottom <= document.getElementById("listen-btn").getBoundingClientRect().top`)), await ev(`const r = (e) => { const b = e.getBoundingClientRect(); return Math.round(b.top) + "-" + Math.round(b.bottom); }; return r(document.querySelector("#${id} .card")) + " " + r(document.getElementById("listen-btn"))`));
      const bad = await reach(id), opens = await opensWith(id);
      check(`cards (${id}) over Advanced mode at ${w} × ${h}: each of its own buttons is in reach`, bad === "", bad);
      if (w >= minWidth) check(`cards (${id}) over Advanced mode at ${w} × ${h}: it opens with its question and a long line whole`, opens.whole, opens.say);
      if (id === "resume" || w === 210) for (const theme of ["dark", "day"]) { await look(theme); await sleep(80); await shot(`card-advanced-${id}-${w}x${h}-${theme}`); }
      await look("dark");
    }
    await metrics(420, 600, 1); await sleep(200);
    await end(id);
    check(`cards (${id}) over Advanced mode: nothing stays out of reach once it is gone`, (await leftover()) === "", await leftover());
  }
  // --- Two notices on that page: they stand above STOP too, with a card and without one, so STOP takes the press ---
  await fresh();
  await ev(`document.getElementById("s-advanced").click(); return true`);
  await waitFor(`return document.getElementById("listen-btn").checkVisibility()`, 2000);
  const boxes = () => ev(`const r = (e) => { const b = e.getBoundingClientRect(); return [Math.round(b.top), Math.round(b.bottom)]; }; return { stop: r(document.getElementById("listen-btn")), toasts: [...document.querySelectorAll(".toast")].map(r) }`);
  for (const card of [false, true]) {
    if (card) await ask.resume();
    for (const [w, h, scale] of SIZES) {
      await metrics(w, h, scale);
      await ev(`__mock.follow(4, 2); document.querySelectorAll(".toast").forEach((t) => t.remove()); return true`);
      await sleep(1200); // a poll later: the button is STOP
      await ev(`__mock.presenterError("let go of Shift, Ctrl, Alt and Win, then press the key again"); __mock.presenterError("placeholder: a second notice, about as long as the first"); return true`);
      if (!card) await ev(`document.querySelector(".slide-section").scrollTop = 0; document.getElementById("listen-btn").scrollIntoView({ block: "end" }); return true`); // as a person scrolls to it
      await sleep(250);
      const b = await boxes(), before = await calls("follow");
      await press("listen-btn");
      check(`cards: two notices over Advanced mode's Slides page${card ? " and the card" : ""} at ${w} × ${h}: a real click on STOP stops voxxa, and both stay`, (await calls("follow")) === before + 1 && b.toasts.length === 2 && (await ev(`return document.querySelectorAll(".toast").length`)) === 2, JSON.stringify(b));
      check(`cards: and they are in the window${card ? " (with the card)" : ""} at ${w} × ${h}`, b.toasts.every(([top, bottom]) => top >= 0 && bottom - top >= 44 && bottom <= b.stop[0]), JSON.stringify(b));
    }
  }
  await metrics(420, 600, 1); await sleep(200);
  await end("resume");
  // STOP scrolled out of sight takes no room from them: a notice is read at the window's foot then.
  await ev(`document.querySelector(".slide-section").scrollTop = 1e4; return true`);
  await sleep(250);
  check("cards: with STOP out of sight a notice stands at the window's foot", await ev(`const t = document.querySelector(".toast").parentElement.getBoundingClientRect(); return document.getElementById("listen-btn").getBoundingClientRect().bottom < 0 && Math.round(t.bottom) === innerHeight - 16 && t.top >= 0`), JSON.stringify(await boxes()));
  await ev(`document.querySelector(".slide-section").scrollTop = 0; document.querySelectorAll(".toast").forEach((t) => t.remove()); return true`);
  // Its other pages have no STOP: the card covers them whole, as before.
  await click('.tab[data-tab="models"]');
  await ask.suggest();
  where = await reached();
  check("cards over Advanced mode's Models page: the card covers the window, and Tab stays in it", (await covers()) && where.every((id) => id.startsWith("suggest-")), where.join());
  await end("suggest");
  await click('.tab[data-tab="home"]');
  await click("#s-simple");
}
