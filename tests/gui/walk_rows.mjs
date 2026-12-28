// The keyboard walk, cut out of e2e.mjs as it stood. `walker` gives the Tab helpers the
// other rows use too; the default export is section 15, the walk over every screen, run by e2e.mjs on the page as it left it.
export const walker = ({ ev, send, check }) => {
  const tab = { key: "Tab", code: "Tab", windowsVirtualKeyCode: 9, nativeVirtualKeyCode: 9 };
  // One Tab press; a stop's name (its id, data attribute, summary text or label) and whether the 2 px accent ring shows on it;
  // a walk of n presses, "body" being the browser's own stop between the page's last element and its first.
  const tabKey = async () => { await send("Input.dispatchKeyEvent", { type: "keyDown", ...tab }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...tab }); };
  const STOP = `const stopName = (e) => !e || e === document.body ? "body" : e.id || e.dataset.mode || e.dataset.tab || (e.tagName === "SUMMARY" ? "summary " + e.textContent.split(" (")[0].trim() : e.textContent.trim());
    const ringOk = (e) => { const cs = getComputedStyle(e); return cs.outlineWidth === "2px" && cs.outlineStyle === "solid" && cs.outlineColor === "rgb(9, 194, 199)" && cs.outlineOffset === "2px"; };`;
  const walk = async (n) => { const stops = []; for (let i = 0; i < n; i++) { await tabKey(); stops.push(await ev(`${STOP} const e = document.activeElement; return stopName(e) + (e === document.body || ringOk(e) ? "" : " (no ring)")`)); } return stops; };
  const walkIs = async (screen, want, n = want.length) => { const got = (await walk(n)).filter((s) => s !== "body"); check(`Tab order, ${screen}`, JSON.stringify(got.slice(0, want.length)) === JSON.stringify(want), got.join(" > ")); };
  // A walk from the top of the page: a blur alone leaves Chrome's Tab starting point at the last focused element (hidden or not),
  // so a click on the page's top-left corner (padding, no control there on any screen) puts it at the document's start.
  const reset = async () => {
    await ev(`if (document.activeElement) document.activeElement.blur(); return true`);
    for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x: 2, y: 2, button: "left", clickCount: 1 });
  };
  return { tab, walk, walkIs, reset };
};

export default async function walkRows({ ev, click, waitFor, load, shot, sleep, send, check, visible, checkOpen, songs, light, setlist, metrics, walk, walkIs, reset, loadSetlist, freshProfile, helpReady, NAME, esc }) {
  // 15. Keyboard and focus order: on every shown screen each button, link, summary
  // and role=button has an accessible name with a letter in it (from its text, aria-label or aria-labelledby; a title does not
  // count); the Tab walk per screen lands on the stops in DOM order, the reading order, with the 2 px ring at every stop; the first
  // run and Make a help file keep Tab inside their card (Simple mode behind them is inert); Escape is blocked on the first run and
  // closes Make a help file and the health page. Screenshots with a stop focused at 420 px and at 200 %, titles only.
  const unnamed = () => ev(`${NAME} const text = (e) => (e.getAttribute("aria-labelledby") || "").split(/\\s+/).filter(Boolean).map((id) => (document.getElementById(id) || {}).textContent || "").join(" ") || e.getAttribute("aria-label") || e.textContent;
    return [...document.querySelectorAll("button, a, summary, [role=button]")].filter((e) => e.checkVisibility() && !/\\p{L}/u.test(text(e))).map(name);`);
  const named = async (screen) => { const u = await unnamed(); check(`names: every control on ${screen} has a name with a letter`, u.length === 0, JSON.stringify(u)); };
  const shots2 = async (name) => { await shot(`walk-420-${name}`); await metrics(210, 300, 2); await sleep(200); await shot(`walk-200pct-${name}`); await metrics(420, 600, 1); await sleep(200); };
  const escape = async () => { await send("Input.dispatchKeyEvent", { type: "keyDown", ...esc }); await send("Input.dispatchKeyEvent", { type: "keyUp", ...esc }); };
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await light("grey", "Ready, grey", /^You're in charge of the slides\. To turn me on, open “Songs”\.$/);
  await named("Simple mode, Off");
  await reset();
  await walkIs("Simple mode, Off: Make a help file → Advanced → Off → Songs → Change today's songs (Songs + Scripture is disabled; the status is not a stop)", ["s-help", "s-advanced", "off", "songs", "s-songs"]);
  await shots2("01-simple-off");
  await songs();
  await light("amber", "listening", /^Put the first song up\. When they sing it, I'll change the slides\.$/);
  await named("Simple mode, Songs on (the Run card)");
  await reset();
  await walk(4); // Off → Songs → NOW → Back (the full order is section 13's row)
  await shots2("02-simple-songs-on");
  await ev(`__mock.micLost(); return true`);
  await light("red", "Mic lost, the red row with What to do", /^I lost the sound, so you're in charge now\./);
  await reset();
  await walkIs("Simple mode, a red row: Make a help file → Advanced → Off → Songs → What to do", ["s-help", "s-advanced", "off", "songs", "s-runbook"]);
  // The first run on a fresh profile (no key of the three steps either, since the guide resumes at the first unfinished step): Simple
  // mode behind it is inert (2e), so Tab goes round the card: device → Search again → Skip → Next → device.
  await freshProfile();
  await load();
  check("the first run makes Simple mode inert", (await visible("#firstrun")) && (await ev(`return document.getElementById("simple").inert`)));
  await named("the first run, step 1");
  await waitFor(`return !!document.getElementById("fr-device")`, 3000);
  await ev(`const e = document.getElementById("fr-device"); e.value = "Desk USB input"; e.dispatchEvent(new Event("change")); return true`); // Next waits for a choice
  await reset();
  const fr = (await walk(10)).filter((s) => s !== "body");
  const FR = ["fr-device", "Search again", "fr-skip", "fr-next"];
  check("Tab order, the first run step 1: device → Search again → Skip → Next, then round again; never Simple mode", JSON.stringify(fr.slice(0, 4)) === JSON.stringify(FR) && fr.length >= 8 && fr.every((s) => FR.includes(s)), fr.join(" > "));
  await shots2("03-first-run-step-1");
  await escape();
  check("the first run: Escape does not close it", await visible("#firstrun"));
  await click("#fr-skip");
  check("Skip lets Tab back into Simple mode", !(await visible("#firstrun")) && !(await ev(`return document.getElementById("simple").inert`)));
  // Make a help file: the files in order with the words box in its row, Cancel, then Save; Escape closes it.
  await click("#s-help");
  await helpReady(3);
  await reset();
  await walkIs("Make a help file: the files in order → the words box → Cancel → Save", ["summary diagnostic-report.json", "summary operator-settings.json", "help-words", "summary words-last-2-minutes.txt", "help-cancel", "help-save"]);
  await escape();
  check("Make a help file: Escape closes it", await waitFor(`return !document.getElementById("help").checkVisibility()`, 2000));
  await ev(`__mock.st.help.words = null; return true`); // the shot without the words record: titles and file names only
  await click("#s-help");
  await helpReady(2);
  await reset();
  await walk(3); // Cancel focused
  await shots2("04-help");
  await click("#help-cancel");
  // Advanced: the header links, the tabs, then the shown panel's first stop (Slides with a setlist, Models, Settings, the loader with
  // both details open); the diagnostic modal's controls are named, and Tab leaves the modal after Copy.
  await load();
  await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await loadSetlist();
  await click("#s-advanced");
  check("Advanced, Slides: the setlist is on screen", await waitFor(`return document.getElementById("slide-view").checkVisibility()`, 3000));
  await named("Advanced, Slides");
  await reset();
  await walkIs("Advanced, Slides: Set-up → Simple mode → the tabs → Change today's songs → Export", ["s-guide", "s-simple", "home", "models", "settings", "change-songs-btn", "export-setlist-btn"]);
  await shots2("05-advanced-slides");
  await click('.tab[data-tab="models"]');
  await named("Advanced, Models");
  await reset();
  await walkIs("Advanced, Models: … → the first live model button (In use is disabled)", ["s-guide", "s-simple", "home", "models", "settings", "Download"]);
  await click('.tab[data-tab="settings"]');
  await named("Advanced, Settings");
  await reset();
  await walkIs("Advanced, Settings: … → the first field", ["s-guide", "s-simple", "home", "models", "settings", "select-presenter"]);
  await click("#diag-btn");
  await waitFor(`return document.getElementById("diag-overlay").checkVisibility()`);
  await named("the diagnostic modal");
  await ev(`document.getElementById("diag-close").focus(); return true`);
  const dm = (await walk(4)).filter((s) => s !== "body");
  check("the diagnostic modal: Close → the report → Copy, then Tab leaves the modal (no trap)", JSON.stringify(dm.slice(0, 2)) === JSON.stringify(["diag-text", "diag-copy"]) && dm.length >= 3 && !["diag-close", "diag-text", "diag-copy"].includes(dm[2]), dm.join(" > "));
  await click("#diag-close");
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`); // the loader without its recent list, so the walk is the same on every run
  await load();
  await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await click("#s-advanced");
  await ev(`document.getElementById("hymnary-section").open = document.getElementById("pco-section").open = true; return true`);
  await named("Advanced, the loader with both details open");
  await reset();
  await walkIs("Advanced, the loader: … → Choose files (a button) → the first summary → its field", ["s-guide", "s-simple", "home", "models", "settings", "file-btn", "summary Or search Hymnary.org for a public-domain hymn", "hymnary-q", "hymnary-search-btn", "summary Or import from Planning Center"]);
  await click("#s-simple");
  // The health page opened by Songs: its focus starts on the page; a red row's What to do, the tech lead's summary, Start Songs,
  // Check again, Not now; the page under it is inert, so the Tab after Not now goes round again; Escape closes it.
  await load();
  await ev(`__mock.st.songs = ${JSON.stringify(setlist.setlist)}; __mock.models[0].downloaded = __mock.models[0].loaded = true; __mock.st.health.result.rows = [[3, -70, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [0, 0, 0], [0, 1, 0]]; return true`);
  await click('[data-mode="songs"]');
  check("the health page opens for the walk", await checkOpen());
  await named("the health page");
  await walkIs("the health page: What to do → No, or not sure → For the tech lead → Start Songs → Check again → Not now", ["do-no-audio-device", "h-stop", "summary For the tech lead", "h-start", "h-again", "h-close"]);
  await shots2("06-health");
  const past = (await walk(2)).filter((s) => s !== "body");
  check("the health page: the Tab after Not now goes round to its own first control, never to the page under it", past[0] === "do-no-audio-device", past.join(" > "));
  await ev(`document.getElementById("h-close").focus(); return true`); // Escape reaches the page's own listener only from a stop inside it
  await escape();
  check("the health page: Escape closes it", await waitFor(`return !document.getElementById("health").checkVisibility()`, 2000));
}
