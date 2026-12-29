// Changing the songs in headless Edge against the scripted backend: the button on both pages, the one loader
// behind it, and what stays as it was. Its own file, so the page can be tested alone. The expected words are typed here
// from the agreed list. Placeholder titles and words only.
const CHANGE = "Change today's songs", CHOOSE = "Choose today's songs";
const SAVE = "Saves today's songs on this PC. The words are licensed, so keep the file inside your church.";
const LEAVE = "I'll do this song";
const FULL = "Your list of saved song sets is full. Press “Export” to keep this one.";

export default async function songsRows({ ev, click, waitFor, load, shot, send, sleep, look, check, visible, calls, metrics, setlist, walkIs }) {
  // Files through the file field, as the picker hands them over: [name, text or set].
  const pickAll = (files) => ev(`const input = document.getElementById("file-input"), dt = new DataTransfer();
    for (const [name, body] of ${JSON.stringify(files.map(([name, body]) => [name, typeof body === "string" ? body : JSON.stringify(body)]))}) dt.items.add(new File([body], name));
    input.files = dt.files; input.dispatchEvent(new Event("change")); return true`);
  const pick = (set, name = "placeholder.json") => pickAll([[name, set]]);

  const text = (sel) => ev(`return document.querySelector(${JSON.stringify(sel)})?.textContent.trim() ?? "(none)"`);
  const focused = () => ev(`return document.activeElement.id`);
  const strip = () => ev(`return [...document.querySelectorAll("#song-strip .song-chip")].map((c) => c.textContent).join("|")`);
  const other = { setlist: [
    { title: "Delta Hymn", slides: [{ id: 0, text: "mike november" }, { id: 1, text: "oscar papa" }] },
    { title: "Echo Hymn", slides: [{ id: 2, text: "quebec romeo" }] },
  ] };

  // Advanced with nothing loaded: the loader is the page, under its own heading; there is nothing to go back to.
  await load();
  await click("#s-advanced");
  check("songs: with nothing loaded the loader is open and says Choose", (await visible("#setlist-loader")) && (await text("#loader-title")) === CHOOSE, await text("#loader-title"));
  check("songs: with nothing loaded there is no Change button and no Not now", !(await visible("#change-songs-btn")) && !(await visible("#loader-close")));
  await pick(setlist);
  check("songs: a set is on the page", await waitFor(`return document.getElementById("slide-view").checkVisibility()`, 3000));
  const tip = await ev(`return document.getElementById("export-setlist-btn").title`);
  check("songs: Export says where the file goes, and not to share it", tip === SAVE, tip);

  // With a set: the button beside Export opens the same loader under the slides. Nothing goes, nothing is asked.
  check("songs: the button beside Export says Change", (await visible("#change-songs-btn")) && (await text("#change-songs-btn")) === CHANGE, await text("#change-songs-btn"));
  const box = await ev(`const a = document.getElementById("change-songs-btn").getBoundingClientRect(), b = document.getElementById("export-setlist-btn").getBoundingClientRect(), t = document.getElementById("song-title").getBoundingClientRect();
    return { tall: Math.min(a.height, b.height), row: Math.abs(a.top - b.top) < 1, whole: a.right <= b.left + 0.5 && b.right <= innerWidth && t.right <= a.left + 0.5, title: Math.round(t.width) }`);
  check("songs: at 420 px the title, Change and Export share one row, the buttons whole and 44 px high", box.tall >= 44 && box.row && box.whole && box.title > 60, JSON.stringify(box));
  // At 200 % the title keeps its line and the buttons go under it: whole, inside the page, no box over another.
  await metrics(210, 300, 2);
  await sleep(200);
  const small = await ev(`const p = document.getElementById("section-home"), box = (id) => document.getElementById(id).getBoundingClientRect();
    const [t, a, b] = [box("song-title"), box("change-songs-btn"), box("export-setlist-btn")], edge = p.getBoundingClientRect().left + p.clientWidth;
    return { title: Math.round(t.width), over: Math.round(Math.max(a.right, b.right) - edge), apart: Math.round(b.top - a.bottom), under: a.top >= t.top, tall: Math.min(a.height, b.height) }`);
  check("songs: at 200 % the title, Change and Export stand under each other, whole", small.title > 90 && small.over <= 0 && small.apart >= 0 && small.under && small.tall >= 44, JSON.stringify(small));
  await metrics(420, 600, 1);
  await sleep(200);
  const loads = await calls("load_setlist");
  await click("#change-songs-btn");
  check("songs: the loader opens with the focus on its heading, which says Change", (await visible("#setlist-loader")) && (await text("#loader-title")) === CHANGE && (await focused()) === "loader-title", `${await text("#loader-title")} | ${await focused()}`);
  check("songs: the heading is in the window", await ev(`const r = document.getElementById("loader-title").getBoundingClientRect(); return r.top >= 0 && r.bottom <= innerHeight`));
  check("songs: the old set and STOP's button stay on the page while the loader is open", (await visible("#slide-view")) && (await visible("#listen-btn")) && (await strip()) === "Alpha Hymn|Bravo Hymn|Charlie Hymn", await strip());
  await walkIs("the loader with a set loaded: the heading → Not now → Choose files", ["loader-close", "file-btn"]);
  await click("#loader-close");
  check("songs: Not now closes it, the focus is back on the button, and nothing was loaded", !(await visible("#setlist-loader")) && (await focused()) === "change-songs-btn" && (await calls("load_setlist")) === loads && (await strip()) === "Alpha Hymn|Bravo Hymn|Charlie Hymn", await focused());

  // Another set takes its place, and the loader goes.
  await click("#change-songs-btn");
  await pick(other);
  check("songs: the new set is on the page and the loader is gone", (await waitFor(`return document.getElementById("setlist-loader").hidden && document.querySelectorAll("#song-strip .song-chip").length === 2`, 3000)) && (await strip()) === "Delta Hymn|Echo Hymn", await strip());
  check("songs: the backend has the new set, and the focus is back on the button", (await ev(`return __mock.st.songs.length`)) === 2 && (await focused()) === "change-songs-btn", await focused());

  // Simple mode, Off, nothing loaded: Choose opens the same loader, the set goes in, and the user is back on the Simple page.
  await load();
  check("songs: Simple mode with nothing loaded says Choose", (await visible("#s-songs")) && (await text("#s-songs")) === CHOOSE, await text("#s-songs"));
  check("songs: Simple mode's button is 44 px high and inside its card", await ev(`const r = document.getElementById("s-songs").getBoundingClientRect(), c = document.querySelector(".s-now").getBoundingClientRect(); return r.height >= 44 && r.left >= c.left && r.right <= c.right && r.bottom <= c.bottom`));
  await click("#s-songs");
  check("songs: from Simple mode the same loader opens on its heading, with a way back", (await visible("#setlist-loader")) && !(await visible("#simple")) && (await focused()) === "loader-title" && (await text("#loader-title")) === CHOOSE && (await visible("#loader-close")), await focused());
  await click("#loader-close");
  check("songs: Not now goes back to Simple mode, the focus on its button", (await visible("#simple")) && (await focused()) === "s-songs", await focused());
  await click("#s-songs");
  await pick(setlist);
  check("songs: a set goes in and Simple mode is back, the focus on its button", (await waitFor(`return document.getElementById("simple").checkVisibility()`, 3000)) && (await focused()) === "s-songs", await focused());
  check("songs: with a set Simple mode says Change", await waitFor(`return document.getElementById("s-songs").textContent === ${JSON.stringify(CHANGE)}`, 3000), await text("#s-songs"));
  await click("#s-songs");
  check("songs: Change from Simple mode shows the old songs above the loader", (await visible("#slide-view")) && (await visible("#setlist-loader")) && (await text("#loader-title")) === CHANGE && (await strip()) === "Alpha Hymn|Bravo Hymn|Charlie Hymn", await strip());
  await click("#s-simple");
  await click("#s-advanced");
  check("songs: Simple mode in the header closes the loader too", (await visible("#slide-view")) && !(await visible("#setlist-loader")));
  await click("#s-simple");
  // While voxxa follows the card with the button is away: the page is the Run card's (STOP, Next, Back).
  await ev(`__mock.st.running = true; __mock.st.following = 0; return true`);
  check("songs: with Songs on, Simple mode has no such button", await waitFor(`return !document.getElementById("s-songs").checkVisibility()`, 3000));
  await ev(`__mock.st.running = false; return true`);
  await waitFor(`return document.getElementById("s-songs").checkVisibility()`, 3000);
  for (const name of ["dark", "day"]) {
    await look(name);
    const ratio = await ev(`const e = document.getElementById("s-songs"), rgb = (c) => c.match(/[\\d.]+/g).slice(0, 3).map(Number);
      const lum = (c) => rgb(c).map((v) => (v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4).reduce((n, v, i) => n + v * [0.2126, 0.7152, 0.0722][i], 0);
      const [a, b] = [lum(getComputedStyle(e).color), lum(getComputedStyle(e.closest(".s-now")).backgroundColor)]; return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05)`);
    check(`songs: the button reads at 4.5 to 1 or more on its card (${name})`, ratio >= 4.5, String(ratio));
  }
  await look("dark");

  // A file that is no set, picked while voxxa follows: the loader says why, and nothing else changes.
  const state = () => ev(`const m = __mock.st; return JSON.stringify([m.songs.map((s) => s.title), m.running, m.following || 0, m.current, m.stops || 0])`);
  const error = () => ev(`const e = document.getElementById("import-error"); return e.checkVisibility() ? e.textContent : ""`);
  await ev(`__mock.st.running = true; __mock.st.following = 0; __mock.goto(3); return true`);
  await waitFor(`return document.getElementById("slide-counter").textContent === "4 / 6"`, 3000);
  const before = await state();
  await click("#s-advanced");
  await click("#change-songs-btn");
  await pick("no set at all");
  check("songs: a file that is no set: the loader stays open and says so, read out", (await waitFor(`return document.getElementById("import-error").checkVisibility()`, 3000)) && /Failed to load setlist/.test(await error()) && (await ev(`return document.getElementById("import-error").getAttribute("role")`)) === "alert", await error());
  check("songs: the old set, the slide and the following are as they were", (await state()) === before && (await strip()) === "Alpha Hymn|Bravo Hymn|Charlie Hymn" && (await text("#slide-counter")) === "4 / 6", `${await state()} before ${before}`);
  await click("#loader-close");
  await click("#change-songs-btn");
  check("songs: the error is gone when the loader opens again", (await error()) === "", await error());
  await ev(`__mock.st.running = false; return true`);

  // Many files at once: whole sets and single songs go in together; a file that cannot be read is named, and the others go in.
  await pickAll([["one.json", setlist], ["two.json", other]]);
  check("songs: two sets picked together are one set", (await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 5`, 3000)) && (await strip()) === "Alpha Hymn|Bravo Hymn|Charlie Hymn|Delta Hymn|Echo Hymn", `${await strip()} | ${await error()}`);
  check("songs: their slides are numbered through", (await ev(`return JSON.stringify(__mock.st.songs.flatMap((s) => s.slides).map((s) => s.id))`)) === "[0,1,2,3,4,5,6,7,8]");
  await click("#change-songs-btn");
  await pickAll([["Foxtrot Hymn.txt", "sierra tango\n\nuniform victor"], ["notes.odt", "whiskey"]]);
  check("songs: a file left out is named after the loader closed", await waitFor(`return !document.getElementById("setlist-loader").checkVisibility() && [...document.querySelectorAll(".toast")].some((t) => t.textContent.includes("notes.odt"))`, 3000), await ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ")`));
  check("songs: the song that could be read is in", (await text("#song-title")) === "Foxtrot Hymn", await text("#song-title"));

  // `.pro` is two kinds of file: ProPresenter 7's own document (bytes, with RTF in them) and ChordPro text. One that is neither
  // is left out by its name.
  await click("#change-songs-btn");
  await pickAll([["Golf Hymn.pro", "\n\u0012\u0008{\\rtf0\\ansi made up}\u0000"], ["Hotel Hymn.pro", "{title: Hotel Hymn}\n[G]xray yankee"], ["India Hymn.PRO", "\n\u0012\u0008\u0001 no words\u0000"], ["Juliet Hymn.pro", "kilo lima\u001a"]]);
  await waitFor(`return !document.getElementById("setlist-loader").checkVisibility()`, 3000);
  const read = await ev(`return JSON.stringify(__mock.st.songs.map((s) => [s.title, s.slides[0].text]))`);
  check("songs: a ProPresenter .pro goes to its own reader, every other .pro is ChordPro as before", read === JSON.stringify([["Golf Hymn", "from ProPresenter"], ["Hotel Hymn", "{title: Hotel Hymn}\n[G]xray yankee"], ["Juliet Hymn", "kilo lima\u001a"]]), read);
  const UNREAD = "Imported 3, skipped: India Hymn.PRO: Error: I can't read this kind of file";
  check("songs: a .pro that is neither is left out, by its name", (await ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).at(-1)`)) === UNREAD, await ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ")`));
  await click("#change-songs-btn");
  await pickAll([["India Hymn.pro", "\n\u0012\u0008\u0001 no words\u0000"]]);
  check("songs: alone it is refused in the loader, and the old songs stay", (await waitFor(`return document.getElementById("import-error").checkVisibility()`, 3000)) && (await error()) === "No songs imported. India Hymn.pro: Error: I can't read this kind of file" && (await strip()) === "Golf Hymn|Hotel Hymn|Juliet Hymn", `${await error()} | ${await strip()}`);
  await shot("pro-file-refused");
  await click("#loader-close");

  // Hymns from the search: each goes after the songs that are there. Two picked fast are both in, the same one twice is one,
  // also when the slides app's own words stand in the set by then.
  const hymn = async (title) => {
    if (!(await visible("#setlist-loader"))) await click("#change-songs-btn");
    await ev(`document.getElementById("hymnary-section").open = true; document.getElementById("hymnary-q").value = "placeholder"; document.getElementById("hymnary-search-btn").click(); return true`);
    await waitFor(`return document.querySelectorAll("#hymnary-results .discovered-row").length === 3`, 3000);
    await ev(`[...document.querySelectorAll("#hymnary-results .discovered-row")].find((b) => b.textContent.includes(${JSON.stringify(title)})).click(); return true`);
  };
  await ev(`__mock.st.hymns = [["Golf Hymn", "xray yankee"], ["Hotel Hymn", "zulu one"], ["India Hymn", "two three"]].map(([title, text]) => ({ title, slides: [{ id: 0, text }] })); return true`);
  await click("#change-songs-btn");
  await pick(setlist);
  await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 3`, 3000);
  await hymn("Golf Hymn");
  check("songs: a hymn is added after the songs that are there", (await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 4`, 3000)) && (await strip()) === "Alpha Hymn|Bravo Hymn|Charlie Hymn|Golf Hymn", await strip());
  check("songs: the backend holds all four, numbered through", (await ev(`return JSON.stringify(__mock.st.songs.flatMap((s) => s.slides).map((s) => s.id))`)) === "[0,1,2,3,4,5,6]");
  await ev(`__mock.st.loadMs = 400; return true`);
  await hymn("Hotel Hymn");
  await hymn("India Hymn");
  check("songs: two hymns picked fast are both in", (await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 6`, 4000)) && (await strip()).endsWith("Golf Hymn|Hotel Hymn|India Hymn"), await strip());
  await ev(`__mock.st.loadMs = 0; return true`);
  const sets = await calls("load_setlist");
  await ev(`__mock.emit("set-refreshed", JSON.parse(JSON.stringify(__mock.st.songs)).map((s) => (s.title === "Golf Hymn" ? { ...s, slides: [{ id: 6, text: "the slides app's own words" }] } : s))); return true`);
  await hymn("Golf Hymn");
  check("songs: a hymn picked again is not a second one, and nothing is loaded", (await waitFor(`return !document.getElementById("setlist-loader").checkVisibility()`, 3000)) && (await strip()).split("|").length === 6 && (await calls("load_setlist")) === sets, await strip());

  // Recent setlists: every set that went in is still there, and each comes back by a click. The list scrolls in its box.
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`);
  await load();
  await click("#s-advanced");
  for (let n = 1; n <= 10; n++) {
    if (n > 1) await click("#change-songs-btn");
    await pick({ setlist: [{ title: "Same Hymn", slides: [{ id: 0, text: `words of week ${n}` }] }] });
    await waitFor(`return document.getElementById("current-slide-text").textContent === "words of week ${n}" && !document.getElementById("setlist-loader").checkVisibility()`, 3000);
  }
  await click("#change-songs-btn");
  check("songs: ten weeks with the same first song and count are ten recent sets", (await ev(`return document.querySelectorAll("#recent-list .recent-row").length`)) === 10, String(await ev(`return document.querySelectorAll("#recent-list .recent-row").length`)));
  check("songs: the list scrolls inside its own box", await ev(`const l = document.getElementById("recent-list"); return l.clientHeight <= 240 && l.scrollHeight > l.clientHeight`), await ev(`const l = document.getElementById("recent-list"); return l.clientHeight + " of " + l.scrollHeight`));
  await ev(`[...document.querySelectorAll("#recent-list .recent-row")].at(-1).click(); return true`);
  check("songs: the oldest comes back", await waitFor(`return document.getElementById("current-slide-text").textContent === "words of week 1"`, 3000), await text("#current-slide-text"));
  await click("#change-songs-btn");
  check("songs: loading it again adds no eleventh", (await ev(`return document.querySelectorAll("#recent-list .recent-row").length`)) === 10);
  // A slow slides app: while one set is on its way no row asks for a second one, and no slide is opened for an edit.
  const busy = () => ev(`const l = document.getElementById("setlist-loader"), rows = [...document.querySelectorAll("#recent-list .recent-row")]; return [l.getAttribute("aria-busy"), rows.filter((b) => b.disabled).length].join(" ")`);
  const one = await calls("load_setlist");
  await ev(`__mock.st.loadMs = 600; const rows = document.querySelectorAll("#recent-list .recent-row"); rows[1].click(); rows[2].click(); return true`);
  check("songs: while a recent set loads, the rows are off and the loader says busy", (await busy()) === "true 10", await busy());
  check("songs: no slide of the set that goes is opened for an edit", !(await ev(`document.getElementById("current-slide-text").dispatchEvent(new MouseEvent("dblclick", { bubbles: true })); return !!document.querySelector(".slide-text.editing")`)));
  check("songs: two rows pressed one after the other: the first goes in, once", (await waitFor(`return !document.getElementById("setlist-loader").checkVisibility()`, 3000)) && (await calls("load_setlist")) === one + 1, `${(await calls("load_setlist")) - one} loads`);
  await click("#change-songs-btn");
  check("songs: then the rows are on again", (await busy()) === " 0", await busy());
  await ev(`__mock.st.loadMs = 200; __mock.st.loadError = "mock: the slides app does not answer"; document.querySelector("#recent-list .recent-row:last-child").focus(); document.activeElement.click(); return true`);
  check("songs: a load that fails turns them on again, the focus on the row that was pressed", (await waitFor(`return document.getElementById("import-error").checkVisibility()`, 3000)) && (await busy()) === " 0" && (await ev(`return document.activeElement === document.querySelector("#recent-list .recent-row:last-child")`)), `${await busy()} ${await focused()}`);
  await ev(`__mock.st.loadMs = 0; __mock.st.loadError = null; return true`);

  // Changing the songs while voxxa follows: Manual first, no slide asked for, and the place is kept when the slide is in the new set.
  const asked = async () => { let n = 0; for (const c of ["step_manual", "jump_to_song", "start_listening", "stop_listening", "blank_manual"]) n += await calls(c); return n; };
  const face = () => ev(`return [document.getElementById("status-badge").textContent, document.getElementById("listen-btn").textContent.trim(), document.getElementById("slide-counter").textContent].join(" | ")`);
  await click("#change-songs-btn");
  await pick(setlist);
  await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 3`, 3000);
  await ev(`__mock.st.running = true; __mock.st.following = 0; __mock.st.stops = 0; __mock.goto(3); return true`);
  await waitFor(`return document.getElementById("listen-btn").classList.contains("active") && document.getElementById("slide-counter").textContent === "4 / 6"`, 3000);
  const moves = await asked();
  await click("#change-songs-btn");
  // Seen and clicked, not only inside the window: the page scrolls under the tabs, and what is there is out of sight.
  const reach = (sel) => ev(`const el = document.querySelector(${JSON.stringify(sel)}), r = el.getBoundingClientRect(); return [[r.left + r.width / 2, r.top + 2], [r.left + r.width / 2, r.bottom - 2]].every(([x, y]) => el.contains(document.elementFromPoint(x, y)))`);
  for (const [w, h] of [[900, 700], [420, 600]]) {
    await metrics(w, h, 1);
    await click("#loader-close");
    await click("#change-songs-btn");
    const seen = await Promise.all(["#listen-btn", "#next-btn", "#loader-title", "#file-btn"].map(reach));
    check(`songs: while voxxa follows, STOP and Next stay in sight above the open loader at ${w} px`, seen.every(Boolean), seen.join(" "));
  }
  check("songs: opening the loader stops nothing", (await ev(`return __mock.st.stops`)) === 0 && (await ev(`return __mock.st.following`)) === 0);
  await pick({ setlist: [{ title: "Zero Hymn", slides: [{ id: 0, text: "first of all" }] }, ...setlist.setlist] });
  check("songs: the new set is in, voxxa is in Manual, and the window shows the slide that is up", await waitFor(`return /^Manual/.test(document.getElementById("status-badge").textContent) && document.getElementById("slide-counter").textContent === "5 / 7"`, 3000), await face());
  check("songs: one STOP, and no slide, blank, start or end was asked for", (await ev(`return __mock.st.stops`)) === 1 && (await ev(`return __mock.st.running`)) && (await asked()) === moves, `${await ev(`return __mock.st.stops`)} STOP, ${(await asked()) - moves} asked`);
  await click("#change-songs-btn");
  await pick(other);
  // What is up in the slides app is on no slide of this set, so the window names none, until a move or a start.
  const place = () => ev(`return ["current-slide-text", "next-slide-text", "slide-counter"].map((id) => document.getElementById(id).textContent).join(" | ") + " | " + document.querySelectorAll("#song-strip .active").length`);
  const placeIs = (want) => waitFor(`return (${`["current-slide-text", "next-slide-text", "slide-counter"].map((id) => document.getElementById(id).textContent).join(" | ") + " | " + document.querySelectorAll("#song-strip .active").length`}) === ${JSON.stringify(want)}`, 3000);
  check("songs: in Manual already, a set without that slide goes in, with no slide named as the one that is up and no second STOP", (await placeIs("— | — | — / 3 | 0")) && (await ev(`return __mock.st.stops`)) === 1 && (await asked()) === moves, `${await place()} | ${await face()}`);
  await sleep(1300); // a poll later
  check("songs: and it stays so while voxxa is in Manual", (await place()) === "— | — | — / 3 | 0", await place());
  check("songs: there is nothing to edit then", !(await ev(`for (const id of ["current-slide-text", "next-slide-text"]) document.getElementById(id).dispatchEvent(new MouseEvent("dblclick", { bubbles: true })); return !!document.querySelector(".slide-text.editing")`)));
  await ev(`__mock.goto(1); return true`);
  check("songs: the first move names the slide", await placeIs("oscar papa | quebec romeo | 2 / 3 | 1"), await place());
  // The press that hands back finds that FreeShow has other words. Refresh mends it in Manual; the slide that is up stays the one the window names.
  await ev(`__mock.st.health.was = JSON.stringify(__mock.st.health.result); __mock.st.health.result.rows[2] = [7, 1, 0]; return true`);
  await click("#listen-btn");
  check("songs: in Manual the press that hands back opens the check on a set FreeShow has other words for, with Refresh", await waitFor(`return !!document.getElementById("h-refresh")?.checkVisibility()`, 3000), await face());
  await ev(`__mock.st.health.result = JSON.parse(__mock.st.health.was); return true`);
  await click("#h-refresh");
  check("songs: Refresh in Manual checks again, and voxxa can go on", await waitFor(`const b = document.getElementById("h-start"); return b.checkVisibility() && !b.disabled`, 3000));
  await click("#h-close");
  check("songs: after it voxxa is still in Manual, and the window names the slide that is up", (await placeIs("oscar papa | quebec romeo | 2 / 3 | 1")) && /^Manual/.test(await face()), `${await place()} | ${await face()}`);
  await click("#change-songs-btn");
  await pick({ setlist: [{ title: "Lima Hymn", slides: [{ id: 0, text: "three four" }, { id: 1, text: "five six" }] }] });
  await placeIs("— | — | — / 2 | 0");
  await ev(`__mock.st.following = 0; return true`);
  check("songs: voxxa following again shows the set from its start, as a start from Off does", await placeIs("three four | five six | 1 / 2 | 0"), await place());
  await ev(`__mock.st.running = false; __mock.st.following = 0; return true`);

  // A slide's words put right by hand are there after a restart, in the same recent set; a refusal keeps the typed words up.
  const type = async (words) => {
    await ev(`const s = document.getElementById("current-slide-text"); s.dispatchEvent(new MouseEvent("dblclick", { bubbles: true })); s.textContent = ${JSON.stringify(words)}; s.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); return true`);
    await sleep(100);
  };
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`);
  await load();
  await click("#s-advanced");
  await pick(setlist);
  await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 3`, 3000);
  await type("words put right");
  check("songs: an edited slide goes to the backend and shows", (await text("#current-slide-text")) === "words put right" && (await ev(`return __mock.st.songs[0].slides[0].text`)) === "words put right", await text("#current-slide-text"));
  await ev(`__mock.st.editFails = true; return true`);
  await type("typed and refused");
  check("songs: an edit that is refused says so and leaves the typed words to press Enter on again", (await text("#current-slide-text")) === "typed and refused" && (await waitFor(`return document.querySelector(".toast-error") !== null`, 1000)));
  await ev(`__mock.st.editFails = false; return true`);
  await type("typed and refused");
  check("songs: Enter on the same words sends them again", (await ev(`return __mock.st.songs[0].slides[0].text`)) === "typed and refused");
  await type("words put right");

  // A slide that is switched off in FreeShow never comes up, so the card of the next slide shows the one behind it, and an edit there is that one's.
  await click("#change-songs-btn");
  await pick({ setlist: [{ title: "Lima Hymn", slides: ["on one", "off two", "on three", "off four"].map((text, id) => ({ id, text, ...(id % 2 ? { kind: "off" } : {}) })) }] });
  await ev(`__mock.goto(0); return true`);
  check("songs: the next slide is the next one that is on", await placeIs("on one | on three | 1 / 4 | 0"), await place());
  await ev(`const s = document.getElementById("next-slide-text"); s.dispatchEvent(new MouseEvent("dblclick", { bubbles: true })); s.textContent = "put right"; s.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); return true`);
  check("songs: an edit of the next slide goes to the slide that the card shows", await waitFor(`return __mock.st.songs[0].slides.map((s) => s.text).join(" | ") === "on one | off two | put right | off four"`, 2000), await ev(`return __mock.st.songs[0].slides.map((s) => s.text).join(" | ")`));
  await ev(`__mock.goto(2); return true`);
  check("songs: with only an off slide behind it the set is at its end", await placeIs("put right | (End of setlist) | 3 / 4 | 0"), await place());
  await click("#change-songs-btn");
  await pick(setlist);
  await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 3`, 3000);
  await type("words put right"); // the set of before is loaded anew, without its edit

  // An edit and a slide that moves under it: only typed words are saved, and only on the slide they were typed on.
  const words = () => ev(`return JSON.stringify(__mock.st.songs.flatMap((s) => s.slides).map((s) => s.text))`);
  const open = (id) => ev(`document.getElementById("${id}").dispatchEvent(new MouseEvent("dblclick", { bubbles: true })); return document.getElementById("${id}").isContentEditable`);
  const put = (id, text) => ev(`document.getElementById("${id}").textContent = ${JSON.stringify(text)}; return true`);
  const elsewhere = async () => { await ev(`document.activeElement.blur(); return true`); await sleep(100); };
  const shows = () => ev(`return [document.getElementById("current-slide-text").textContent, document.getElementById("next-slide-text").textContent, document.getElementById("slide-counter").textContent].join(" | ")`);
  await send("Emulation.setFocusEmulationEnabled", { enabled: true }); // a page without the focus sends no blur
  const kept = await words(), edits = await calls("update_slide_text");
  await open("current-slide-text");
  await ev(`__mock.goto(1); return true`);
  await elsewhere();
  check("songs: a slide opened for an edit, nothing typed, and voxxa moves on: no words are saved", (await calls("update_slide_text")) === edits && (await words()) === kept, `${(await calls("update_slide_text")) - edits} saved`);
  check("songs: and the window shows the slide that is up", (await shows()) === "charlie delta | echo foxtrot | 2 / 6", await shows());
  await open("current-slide-text");
  await put("current-slide-text", "typed on two");
  await ev(`__mock.goto(2); return true`);
  check("songs: typed words stay under the hand while voxxa moves on", (await shows()) === "typed on two | golf hotel | 3 / 6", await shows());
  await elsewhere();
  check("songs: they are saved on the slide they were typed on, and the window shows the slide that is up", (await words()) === kept.replace("charlie delta", "typed on two") && (await shows()) === "echo foxtrot | golf hotel | 3 / 6", `${await words()} ${await shows()}`);
  await open("next-slide-text");
  await put("next-slide-text", "typed and refused");
  await ev(`__mock.st.editFails = true; __mock.goto(3); return true`);
  await elsewhere();
  check("songs: refused after the move, they do not stand on another slide", (await shows()) === "golf hotel | india juliet | 4 / 6", await shows());
  await ev(`__mock.st.editFails = false; return true`);
  const before2 = await words();
  await open("current-slide-text");
  await put("current-slide-text", "typed on the old set");
  await ev(`__mock.emit("set-refreshed", JSON.parse(JSON.stringify(__mock.st.songs))); return true`);
  check("songs: a set that comes in ends the edit and saves nothing", !(await ev(`return document.getElementById("current-slide-text").isContentEditable`)) && (await shows()) === "words put right | typed on two | 1 / 6" && (await words()) === before2, await shows());
  // The lines of a slide are its words too: an edit that is only looked at changes nothing, and a typed one keeps them.
  await click("#change-songs-btn");
  await pick({ setlist: [{ title: "Lines Hymn", slides: [{ id: 0, text: "alpha bravo\ncharlie  delta " }] }] });
  await waitFor(`return document.getElementById("song-title").textContent === "Lines Hymn"`, 3000);
  const looked = await calls("update_slide_text");
  await open("current-slide-text");
  await elsewhere();
  check("songs: a slide of two lines, opened and left: no words are saved", (await calls("update_slide_text")) === looked, await words());
  await open("current-slide-text");
  await ev(`document.execCommand("insertText", false, "s"); return true`);
  await elsewhere();
  check("songs: a letter typed at its end keeps its lines", (await words()) === JSON.stringify(["alpha bravo\ncharlie  delta s"]), await words());
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`);
  await click("#change-songs-btn");
  await pick(setlist);
  await waitFor(`return document.querySelectorAll("#song-strip .song-chip").length === 3`, 3000);
  await type("words put right");
  await load();
  await click("#s-advanced");
  const listed = () => ev(`return JSON.stringify((JSON.parse(localStorage.getItem("voxxa.recentSetlists")) || []).map((e) => e.setlist[0].slides[0].text))`);
  check("songs: after a restart the set is listed with its new words, and as it was before", (await ev(`return document.querySelectorAll("#recent-list .recent-row").length`)) === 2 && (await listed()) === JSON.stringify(["words put right", "alpha bravo"]), await listed());
  await click("#recent-list .recent-row");
  check("songs: the first row has the words put right last", await waitFor(`return document.getElementById("current-slide-text").textContent === "words put right"`, 3000), await text("#current-slide-text"));
  await type("w");
  check("songs: a stray key in it takes no words away: the set as it was is still there", (await listed()) === JSON.stringify(["w", "alpha bravo"]), await listed());
  await click("#change-songs-btn");
  await ev(`[...document.querySelectorAll("#recent-list .recent-row")].at(-1).click(); return true`);
  check("songs: and comes back by a click", await waitFor(`return document.getElementById("current-slide-text").textContent === "alpha bravo"`, 3000), await text("#current-slide-text"));

  // The check page over the page it belongs to: what is behind it is out of reach, so the songs cannot change under it by a key.
  // A set that comes in all the same (the slides app hands its songs over) is checked at once.
  const reachable = () => ev(`return ["#s-songs", '#simple [data-mode="off"]', "#change-songs-btn", "#listen-btn"].filter((q) => !document.querySelector(q).closest("[inert]")).join(" ")`);
  const pageUp = () => waitFor(`return !!document.getElementById("health")?.checkVisibility() && document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000);
  const all = await reachable();
  await ev(`__mock.models[0].downloaded = __mock.models[0].loaded = true; return true`);
  await click("#s-simple");
  await click('[data-mode="songs"]');
  await pageUp();
  check("songs: over Simple mode the check page leaves nothing behind it in reach", (await reachable()) === "#change-songs-btn #listen-btn" && !(await ev(`return document.getElementById("health").closest("[inert]")`)), await reachable());
  await ev(`document.getElementById("h-close").focus(); return true`);
  await walkIs("the check page over Simple mode: past Not now, round again", ["h-stop"], 4);
  const checks = await calls("check_ready");
  await ev(`__mock.st.songs = JSON.parse(JSON.stringify(__mock.st.songs)).slice(0, 2); __mock.emit("set-refreshed", __mock.st.songs); return true`);
  check("songs: a set that comes in while the check page is open is checked, once", (await waitFor(`return __mock.st.health.asked?.songs === 2`, 3000)) && (await sleep(400), await calls("check_ready")) === checks + 1, `${(await calls("check_ready")) - checks} checks, ${await ev(`return __mock.st.health.asked.songs`)} songs`);
  await click("#h-close");
  check("songs: Not now gives the page back", (await reachable()) === all, await reachable());

  // A song the slides app does not have blocks Start, and Refresh cannot make it: the row names it, and it can be left out.
  const answer = (rows, missing) => ev(`Object.assign(__mock.st.health.result, ${JSON.stringify({ missing, can_start: !missing.length })}); __mock.st.health.result.rows[2] = ${JSON.stringify(rows)}; return true`);
  const songsRow = () => ev(`const li = [...document.querySelectorAll("#h-rows > li")].find((r) => r.querySelector(".h-name").textContent === "Songs");
    return [...li.querySelectorAll(".h-songs li")].map((s) => s.textContent).join("|")`);
  const leaveOut = (n = 0) => ev(`[...document.querySelectorAll("#h-rows .h-songs button")][${n}].click(); return true`);
  const three = { setlist: ["Papa Hymn", "Quebec Hymn", "Romeo Hymn"].map((title, id) => ({ title, slides: [{ id, text: "sierra tango" }] })) };
  await pick(three);
  await waitFor(`return __mock.st.songs.length === 3`, 3000);
  await answer([6, 2, 0], [0, 2]);
  await click('[data-mode="songs"]');
  await pageUp();
  check("songs: the check names the songs it can't find, each with a button that leaves it out", (await songsRow()) === `Papa Hymn ${LEAVE}|Romeo Hymn ${LEAVE}` && (await ev(`return document.getElementById("h-start").disabled`)), await songsRow());
  check("songs: a screen reader hears which song a button leaves out", (await ev(`return [...document.querySelectorAll("#h-rows .h-songs button")].map((b) => b.getAttribute("aria-label")).join("|")`)) === `${LEAVE}: Papa Hymn|${LEAVE}: Romeo Hymn`);
  await shot("72-health-song-missing");
  await metrics(210, 300, 2);
  await sleep(200);
  check("songs: at 200 % a title and its button stay inside the page", await ev(`const edge = document.getElementById("health").clientWidth; return [...document.querySelectorAll("#h-rows .h-songs *")].every((e) => { const r = e.getBoundingClientRect(); return r.left >= 0 && r.right <= edge + 0.5; })`));
  await ev(`document.querySelector("#h-rows .h-songs").scrollIntoView(); return true`);
  await shot("72-health-song-missing-200pct");
  await metrics(420, 600, 1);
  await sleep(200);
  await ev(`__mock.st.loadError = "Mock: this set can't go in"; return true`);
  await leaveOut();
  check("songs: a refusal is said on the check page, and the songs stay", (await waitFor(`return [...document.querySelectorAll(".toast")].some((t) => t.textContent.includes("this set can't go in"))`, 3000)) && (await ev(`return __mock.st.songs.length`)) === 3 && (await songsRow()) === `Papa Hymn ${LEAVE}|Romeo Hymn ${LEAVE}` && (await ev(`return !document.querySelector("#h-rows .h-songs button").disabled`)), await songsRow());
  await answer([6, 1, 0], [1]);
  await ev(`__mock.st.loadError = null; return true`);
  await leaveOut();
  check("songs: left out, the set is loaded without it and checked again", (await waitFor(`return __mock.st.health.asked?.songs === 2 && document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000)) && (await strip()) === "Quebec Hymn|Romeo Hymn" && (await songsRow()) === `Romeo Hymn ${LEAVE}`, `${await strip()} // ${await songsRow()}`);
  check("songs: the check page keeps the focus", await ev(`return document.getElementById("health").contains(document.activeElement)`), await focused());
  await answer([6, 1, 0], [0]);
  await leaveOut();
  check("songs: the last song has no such button, since a set needs a song", (await waitFor(`return __mock.st.health.asked?.songs === 1 && document.getElementById("h-again").getAttribute("aria-disabled") === "false"`, 4000)) && (await songsRow()) === "Quebec Hymn", await songsRow());
  check("songs: and its sentence names no such button", (await ev(`return [...document.querySelectorAll("#h-rows .h-text")].filter((e) => e.textContent.includes("I can't find the words to this song in FreeShow. Ask the person who adds songs.")).map((e) => e.firstChild.textContent).join()`)) === "I can't find the words to this song in FreeShow. Ask the person who adds songs.");
  await answer([0, 1, 0], []);
  await click("#h-close");
  check("songs: the set with every song is still under Recent setlists", (await ev(`return JSON.parse(localStorage.getItem("voxxa.recentSetlists")).some((e) => e.setlist.length === 3 && e.setlist[0].title === "Papa Hymn")`)));
  // The same over Advanced; and a start that is refused with a whole sentence ends in one full stop.
  await click("#s-advanced");
  await click("#listen-btn");
  await pageUp();
  check("songs: the same over Advanced", (await reachable()) === `#s-songs #simple [data-mode="off"]`, await reachable());
  await ev(`__mock.st.startError = "Mock: this is the reason."; return true`);
  await click("#h-start");
  check("songs: a refusal that ends in a full stop keeps one", await waitFor(`return [...document.querySelectorAll(".toast")].some((t) => t.textContent === "I couldn't start. Mock: this is the reason. Press “Let voxxa change slides” to try again.")`, 3000), await ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ")`));
  check("songs: and Advanced is in reach again", (await reachable()) === all, await reachable());
  await ev(`__mock.st.startError = null; return true`);

  // The recent list as long as it may get: a further set goes in and is not listed, the old one stays, and settings still save.
  await ev(`localStorage.setItem("voxxa.recentSetlists", JSON.stringify([{ summary: "A whole library", saved_at: 1, setlist: [{ title: "Library Hymn", slides: [{ id: 0, text: "a".repeat(4_480_000) }] }] }])); return true`);
  await load();
  await click("#s-advanced");
  await pick({ setlist: [{ title: "Late Hymn", slides: [{ id: 0, text: "b ".repeat(20_000) }] }] });
  check("songs: with the recent list full a set still goes in, and the old one stays listed", (await waitFor(`return document.getElementById("song-title").textContent === "Late Hymn"`, 3000)) && (await ev(`return JSON.parse(localStorage.getItem("voxxa.recentSetlists")).map((e) => e.summary).join()`)) === "A whole library");
  const toasts = () => ev(`return [...document.querySelectorAll(".toast")].map((t) => t.textContent).join(" | ")`);
  check("songs: and the window says that it is not listed", await waitFor(`return [...document.querySelectorAll(".toast")].some((t) => t.textContent === ${JSON.stringify(FULL)})`, 1000), await toasts());
  await ev(`document.getElementById("toast-container").replaceChildren(); return true`);
  await type("c ".repeat(20_000));
  check("songs: an edit that finds no room says so too", (await ev(`return __mock.st.songs[0].slides[0].text.length`)) === 39_999 && (await toasts()) === FULL, await toasts());
  check("songs: and there is room for the settings", await ev(`try { localStorage.setItem("probe", "x".repeat(500_000)); return true; } catch { return false; } finally { localStorage.removeItem("probe"); }`));
  await ev(`localStorage.removeItem("voxxa.recentSetlists"); return true`);
  await load();
}
