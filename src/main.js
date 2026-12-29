import { AMBER_ASKS, KEY_SAYS, badgeWord, badgeClass } from "./simple/logic.js";
import { covered } from "./simple/cover.js";
import { HOLD } from "./health/logic.js";
import { WINDOW_KEYS, KEY_GROUPS, shortcutLine } from "./keys.js";
import { FACE_HOLD_MS, NOT_STARTED } from "./run/logic.js";
import { SONGS, addSong, dayOf, putIn, remember, songKey } from "./songs.js";
import { FOLLOWING_REFUSAL } from "./setup/logic.js";

// The Look setting: "dark" or "day" (src/styles/day.css
// behind data-theme="day" on <html>), stored as voxxa.theme and applied here, before the first poll and before Simple mode
// renders. Any other stored value, or none, leaves the dark set on. The first start of all chooses "day" and keeps it: nothing of
// voxxa's is stored yet. A PC that has used voxxa keeps the look it had.
const THEME_KEY = "voxxa.theme", THEMES = ["dark", "day"];
export function applyTheme(value) {
  const v = THEMES.includes(value) ? value : "dark";
  if (v === "day") document.documentElement.dataset.theme = "day"; else delete document.documentElement.dataset.theme;
  return v;
}
try { if (!Object.keys(localStorage).some((k) => k.startsWith("voxxa."))) writeJsonStorage(THEME_KEY, "day"); } catch {} // no storage: dark, as ever
const themeSelect = document.getElementById("select-theme");
themeSelect.value = applyTheme(readJsonStorage(THEME_KEY));
themeSelect.addEventListener("change", () => { writeJsonStorage(THEME_KEY, themeSelect.value); applyTheme(themeSelect.value); });

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

// --- State ---
let isListening = false;
let slides = [];
let currentSlideIndex = 0;
// Full setlist (array of {title, slides: [...]}) — kept so we can re-export
// what was loaded.
let currentSongs = [];

// --- DOM ---
const statusBadge = document.getElementById("status-badge");
const setlistLoader = document.getElementById("setlist-loader");
const slideView = document.getElementById("slide-view");
const songTitle = document.getElementById("song-title");
const currentSlideText = document.getElementById("current-slide-text");
const nextSlideText = document.getElementById("next-slide-text");
const slideCounter = document.getElementById("slide-counter");
const slideProgressFill = document.getElementById("slide-progress-fill");
const heardText = document.getElementById("heard-text");
const listenBtn = document.getElementById("listen-btn");
const driveLine = document.getElementById("drive-line");
const advOff = document.getElementById("adv-off");
driveLine.textContent = HOLD.stopped().slice(1, 3).join(". "); // Manual, as the status card says it
const prevBtn = document.getElementById("prev-btn");
const nextBtn = document.getElementById("next-btn");
const fileInput = document.getElementById("file-input");
document.getElementById("file-btn").onclick = () => fileInput.click(); // the picker by keyboard too
const tabs = document.querySelectorAll(".tab");
const modelList = document.getElementById("model-list");
const blankBtn = document.getElementById("blank-btn");
const selectPresenter = document.getElementById("select-presenter");
const presenterKeystrokeConfig = document.getElementById("presenter-keystroke-config");
const presenterRestConfig = document.getElementById("presenter-rest-config");
const presenterOpenLpConfig = document.getElementById("presenter-openlp-config");
const presenterOpenSongConfig = document.getElementById("presenter-opensong-config");
const selectKeystrokeProfile = document.getElementById("select-keystroke-profile");
const inputPresenterHost = document.getElementById("input-presenter-host");
const inputPresenterPort = document.getElementById("input-presenter-port");
const inputPresenterPassword = document.getElementById("input-presenter-password");
const presenterPasswordLabel = document.getElementById("presenter-password-label");
const restHelper = document.getElementById("rest-helper");
const inputOpenLpHost = document.getElementById("input-openlp-host");
const inputOpenLpPort = document.getElementById("input-openlp-port");
const inputOpenLpUsername = document.getElementById("input-openlp-username");
const inputOpenLpPassword = document.getElementById("input-openlp-password");
const inputOpenSongHost = document.getElementById("input-opensong-host");
const inputOpenSongPort = document.getElementById("input-opensong-port");
const inputOpenSongKey = document.getElementById("input-opensong-key");
const presenterPro7WsConfig = document.getElementById("presenter-pro7ws-config");
const inputPro7WsHost = document.getElementById("input-pro7ws-host");
const inputPro7WsPort = document.getElementById("input-pro7ws-port");
const inputPro7WsPassword = document.getElementById("input-pro7ws-password");
const connectPresenterBtn = document.getElementById("connect-presenter-btn");
const discoverBtn = document.getElementById("discover-btn");
const discoveredList = document.getElementById("discovered-list");
const presenterStatus = document.getElementById("presenter-status");

// --- Setlist Loading ---
const importError = document.getElementById("import-error");

// Hymnary.org public-domain hymn lookup.
const hymnaryInput = document.getElementById("hymnary-q");
const hymnarySearchBtn = document.getElementById("hymnary-search-btn");
const hymnaryResults = document.getElementById("hymnary-results");

if (hymnarySearchBtn) {
  hymnarySearchBtn.addEventListener("click", runHymnarySearch);
}
if (hymnaryInput) {
  hymnaryInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      runHymnarySearch();
    }
  });
}

async function runHymnarySearch() {
  const q = (hymnaryInput?.value || "").trim();
  if (!q) return;
  hymnaryResults.innerHTML = '<div class="discovered-empty">Searching…</div>';
  hymnarySearchBtn.disabled = true;
  try {
    const results = await invoke("hymnary_search", { query: q });
    renderHymnaryResults(results || []);
  } catch (err) {
    console.error("hymnary_search:", err);
    hymnaryResults.innerHTML =
      '<div class="discovered-empty">Search failed: ' + escapeHtml(String(err)) + "</div>";
  } finally {
    hymnarySearchBtn.disabled = false;
  }
}

function renderHymnaryResults(results) {
  hymnaryResults.innerHTML = "";
  if (!results.length) {
    hymnaryResults.innerHTML =
      '<div class="discovered-empty">No matches. Try a shorter query.</div>';
    return;
  }
  for (const r of results.slice(0, 20)) {
    const row = document.createElement("button");
    row.className = "discovered-row";
    const meta = [r.author, r.year].filter(Boolean).join(" · ");
    row.innerHTML =
      '<div class="discovered-name">' + escapeHtml(r.title) + "</div>" +
      (meta ? '<div class="discovered-meta">' + escapeHtml(meta) + "</div>" : "");
    row.addEventListener("click", () => loadHymnaryHymn(r));
    hymnaryResults.appendChild(row);
  }
}

// A hymn goes after the songs that are there. One at a time: the next one is added to the set with this one in it.
let adding = Promise.resolve();
const hymns = new Set(); // the hymns added, as Hymnary gave them: in the set the slides app's own words may stand by now
function loadHymnaryHymn(result) {
  adding = adding.then(async () => {
    try {
      const song = await invoke("hymnary_fetch", { slug: result.slug });
      if (!song) return;
      const key = songKey(song), known = hymns.has(key) && currentSongs.some((s) => s.title === song.title);
      const next = known ? currentSongs : addSong(currentSongs, song);
      if (next === currentSongs) return closeSongs();
      if (await loadSongs(next, songsDay)) hymns.add(key);
    } catch (err) {
      console.error("hymnary_fetch:", err);
      toast("Couldn't load this hymn: " + err, "error");
    }
  });
}

// Planning Center. The pair is saved once it connects (as voxxa.presenterForm keeps FreeShow's
// key) and restored at launch; the help bundle redacts appId and secret (help::redact); Forget clears it.
const PCO_STORAGE_KEY = "voxxa.pcoForm";
const pcoAppId = document.getElementById("pco-app-id");
const pcoSecret = document.getElementById("pco-secret");
const pcoConnectBtn = document.getElementById("pco-connect-btn");
const pcoStatus = document.getElementById("pco-status");
const pcoStepService = document.getElementById("pco-step-service");
const pcoServiceType = document.getElementById("pco-service-type");
const pcoStepPlan = document.getElementById("pco-step-plan");
const pcoPlan = document.getElementById("pco-plan");
const pcoImportBtn = document.getElementById("pco-import-btn");
const pcoForget = document.getElementById("pco-forget");
let pcoCreds = null;

const savedPco = readJsonStorage(PCO_STORAGE_KEY);
if (savedPco && pcoAppId && pcoSecret) {
  pcoAppId.value = savedPco.appId || "";
  pcoSecret.value = savedPco.secret || "";
  pcoForget.hidden = false;
}
pcoForget?.addEventListener("click", () => {
  try { localStorage.removeItem(PCO_STORAGE_KEY); } catch {}
  pcoAppId.value = pcoSecret.value = "";
  pcoCreds = null;
  pcoForget.hidden = true;
  setPcoStatus("Forgotten. Enter them again to import a plan.");
});
if (pcoConnectBtn) {
  pcoConnectBtn.addEventListener("click", pcoConnect);
}
if (pcoServiceType) {
  pcoServiceType.addEventListener("change", pcoLoadPlans);
}
if (pcoImportBtn) {
  pcoImportBtn.addEventListener("click", pcoImportSelectedPlan);
}

async function pcoConnect() {
  const appId = (pcoAppId?.value || "").trim();
  const secret = pcoSecret?.value || "";
  if (!appId || !secret) {
    setPcoStatus("Enter both an application ID and secret.", "err");
    return;
  }
  pcoConnectBtn.disabled = true;
  setPcoStatus("Verifying...");
  try {
    const name = await invoke("pco_verify", { appId, secret });
    pcoCreds = { appId, secret };
    writeJsonStorage(PCO_STORAGE_KEY, pcoCreds);
    if (pcoForget) pcoForget.hidden = false;
    setPcoStatus(`Connected as ${name}`, "ok");
    const types = await invoke("pco_list_service_types", { appId, secret });
    pcoServiceType.innerHTML = "";
    if (!types.length) {
      setPcoStatus("No service types on this account.", "err");
      return;
    }
    for (const t of types) {
      const opt = document.createElement("option");
      opt.value = t.id;
      opt.textContent = t.name;
      pcoServiceType.appendChild(opt);
    }
    pcoStepService.hidden = false;
    await pcoLoadPlans();
  } catch (err) {
    console.error("PCO connect:", err);
    setPcoStatus("Failed: " + err, "err");
  } finally {
    pcoConnectBtn.disabled = false;
  }
}

async function pcoLoadPlans() {
  if (!pcoCreds || !pcoServiceType.value) return;
  pcoStepPlan.hidden = true;
  pcoPlan.innerHTML = "";
  setPcoStatus("Loading plans...");
  try {
    const plans = await invoke("pco_list_plans", {
      appId: pcoCreds.appId,
      secret: pcoCreds.secret,
      serviceTypeId: pcoServiceType.value,
    });
    if (!plans.length) {
      setPcoStatus("No future plans on this service type.", "err");
      return;
    }
    for (const p of plans) {
      const opt = document.createElement("option");
      opt.value = p.id;
      opt.dataset.dates = p.dates;
      const label = p.dates ? `${p.dates} — ${p.title || "(untitled)"}` : (p.title || p.id);
      opt.textContent = label;
      pcoPlan.appendChild(opt);
    }
    pcoStepPlan.hidden = false;
    setPcoStatus(`${plans.length} plan${plans.length === 1 ? "" : "s"} found.`, "ok");
  } catch (err) {
    console.error("PCO plans:", err);
    setPcoStatus("Failed: " + err, "err");
  }
}

async function pcoImportSelectedPlan() {
  if (!pcoCreds || !pcoServiceType.value || !pcoPlan.value) return;
  pcoImportBtn.disabled = true;
  const day = dayOf(pcoPlan.selectedOptions[0].dataset.dates); // of the plan asked for, whatever is chosen when it arrives
  setPcoStatus("Importing songs...");
  try {
    const { songs, left_out: wordless } = await invoke("pco_import_plan", {
      appId: pcoCreds.appId,
      secret: pcoCreds.secret,
      serviceTypeId: pcoServiceType.value,
      planId: pcoPlan.value,
    });
    if (!songs.length) {
      setPcoStatus("Plan imported but contained no usable songs.", "err");
      return;
    }
    const loaded = await loadSongs(songs, day);
    const line = loaded ? putIn(songs.length, wordless) : ""; // a load that failed says why above
    setPcoStatus(line, "ok");
    if (line && wordless.length) toast(line, "info", 10_000); // the loader has closed by now, as with files
  } catch (err) {
    console.error("PCO import:", err);
    setPcoStatus("Failed: " + err, "err");
  } finally {
    pcoImportBtn.disabled = false;
  }
}

function setPcoStatus(msg, kind) {
  if (!pcoStatus) return;
  pcoStatus.textContent = msg;
  pcoStatus.classList.remove("ok", "err");
  if (kind) pcoStatus.classList.add(kind);
}

fileInput.addEventListener("change", async (e) => {
  await importFiles(Array.from(e.target.files || []));
  // Clear the input so the same file can be re-selected.
  fileInput.value = "";
});

setlistLoader.addEventListener("dragover", (e) => {
  e.preventDefault();
  setlistLoader.style.borderColor = "var(--accent)";
});
setlistLoader.addEventListener("dragleave", () => {
  setlistLoader.style.borderColor = "";
});
setlistLoader.addEventListener("drop", async (e) => {
  e.preventDefault();
  setlistLoader.style.borderColor = "";
  await importFiles(Array.from(e.dataTransfer.files || []));
});

async function importFiles(files) {
  if (!files.length) return;
  showImportError("");

  // Single .json or .voxxa-set replaces the entire setlist via the existing
  // path. Both formats are JSON; .voxxa-set just adds a wrapping envelope.
  if (files.length === 1) {
    const lower = files[0].name.toLowerCase();
    if (lower.endsWith(".json") || lower.endsWith(".voxxa-set")) {
      const text = await files[0].text();
      await loadSetlist(unwrapVoxxaSet(text));
      return;
    }
    // EasyWorship 6 .db files are whole multi-song libraries; route to the
    // dedicated import_easyworship_db command which returns Vec<Song>.
    if (lower.endsWith(".db")) {
      try {
        const bytesB64 = await readFileAsBase64(files[0]);
        const songs = await invoke("import_easyworship_db", { bytesB64 });
        if (songs && songs.length) {
          await loadSongs(songs);
          return;
        }
        showImportError("EasyWorship database contained no usable songs.");
      } catch (err) {
        showImportError("EasyWorship import failed: " + err);
      }
      return;
    }
  }

  const collected = [];
  const failures = [];
  for (const file of files) {
    try {
      const song = await parseOneFile(file); // a .json set among others gives its songs, a list
      if (song) collected.push(...[song].flat());
    } catch (err) {
      console.error(`Failed to parse ${file.name}:`, err);
      failures.push(`${file.name}: ${err}`);
    }
  }
  if (!collected.length) {
    showImportError(`No songs imported. ${failures.join("; ") || ""}`);
    return;
  }
  // The loader has closed by now, so the files left out are named over the page.
  if ((await loadSongs(collected)) && failures.length) {
    toast(`Imported ${collected.length}, skipped: ${failures.join("; ")}`, "info", 10_000);
  }
}

async function parseOneFile(file) {
  const lower = file.name.toLowerCase();
  const fallbackTitle = file.name.replace(/\.[^.]+$/, "");

  if (lower.endsWith(".pptx") || lower.endsWith(".pdf") || lower.endsWith(".pro7")) {
    const bytesB64 = await readFileAsBase64(file);
    let fmt;
    if (lower.endsWith(".pdf")) fmt = "pdf";
    else if (lower.endsWith(".pro7")) fmt = "pro7";
    else fmt = "pptx";
    return invoke("parse_song_bytes", {
      bytesB64,
      format: fmt,
      fallbackTitle,
    });
  }

  // Single .json file shouldn't get here, but multiple-with-json means treat
  // each .json as a Song-shaped or Setlist-shaped object.
  if (lower.endsWith(".json")) {
    const text = await file.text();
    const parsed = JSON.parse(text);
    if (parsed.setlist && Array.isArray(parsed.setlist)) {
      // Flatten into one virtual song — usually .json shouldn't be combined
      // with other files, but if the user does it, treat each contained song
      // as its own entry.
      return parsed.setlist;
    }
    if (parsed.title && Array.isArray(parsed.slides)) {
      return parsed;
    }
    throw new Error("unrecognised JSON shape");
  }

  const text = await file.text();
  let format;
  if (lower.endsWith(".txt")) {
    format = "txt";
  } else if (lower.endsWith(".openlyrics")) {
    format = "open_lyrics";
  } else if (lower.endsWith(".pro") && text.includes("{\\rtf")) {
    // ProPresenter 7's own document has the same ending as ChordPro: bytes, with the words as RTF in them.
    return invoke("parse_song_bytes", { bytesB64: await readFileAsBase64(file), format: "pro7", fallbackTitle });
  } else if (lower.endsWith(".pro") && /[\0-\x08\x0e-\x19]/.test(text)) {
    throw new Error("I can't read this kind of file"); // bytes, and no words that voxxa knows in them
  } else if (lower.endsWith(".cho") || lower.endsWith(".chordpro") || lower.endsWith(".pro")) {
    format = "chord_pro";
  } else if (lower.endsWith(".xml")) {
    // Disambiguate by namespace / root element.
    format = sniffXmlFormat(text);
  } else {
    throw new Error("unknown extension");
  }
  return invoke("parse_song_text", {
    content: text,
    format,
    fallbackTitle,
  });
}

function sniffXmlFormat(xml) {
  const head = xml.slice(0, 1024).toLowerCase();
  if (head.includes("openlyrics.info")) return "open_lyrics";
  // OpenSong files have a bare `<song>` root with no namespace.
  if (/\<song(\s|>)/.test(head)) return "open_song";
  // Default to OpenLyrics — at least it has a stricter parser.
  return "open_lyrics";
}

function readFileAsBase64(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      // FileReader's data URL is "data:...;base64,XXXX"; strip the prefix.
      const url = reader.result;
      const comma = url.indexOf(",");
      resolve(comma >= 0 ? url.slice(comma + 1) : url);
    };
    reader.onerror = () => reject(reader.error || new Error("read failed"));
    reader.readAsDataURL(file);
  });
}

// Why nothing was loaded, in the loader and read out; "" takes it away.
function showImportError(msg) {
  importError.textContent = msg;
  importError.hidden = !msg;
}

// `songs` with their slides numbered through, so the conductor's ids line up with the window's flat view.
function loadSongs(songs, day) {
  songs.flatMap((song) => song.slides).forEach((slide, id) => (slide.id = id));
  return loadSetlist(JSON.stringify({ setlist: songs }), day);
}

// The one way a set goes in from the loader. True when it did; a set that is refused leaves the old one, its slide and the
// session as they are, and the loader open. Getting the songs from the slides app can take seconds: meanwhile the loader is busy.
let loading = 0;
const setLoading = (by) => {
  loading += by;
  setlistLoader.ariaBusy = loading ? "true" : null;
  for (const row of recentList.children) row.disabled = loading > 0;
};
// `day`: the day the songs are for, when their source says it (the check page tells when that is not today); it is kept nowhere.
export let songsDay = null;
async function loadSetlist(jsonText, day = null) {
  showImportError("");
  setLoading(1);
  try {
    const songs = await invoke("load_setlist", { setlistJson: jsonText });
    songsDay = day;
    if (!applySongs(songs)) toast(SONGS.full, "info", 8000);
    closeSongs();
    await keepPlace();
    return true;
  } catch (err) {
    console.error("Failed to load setlist:", err);
    showImportError("Failed to load setlist: " + err);
    return false;
  } finally {
    setLoading(-1);
  }
}

// With a session running the backend is in Manual when a set goes in, and it kept its place if the slide is in this set too.
async function keepPlace() {
  await repaint();
  if (shown !== "manual") return;
  currentSlideIndex = last.current_slide ?? -1; // -1: what is up is on no slide of this set
  updateSlideDisplay();
}

// The songs the backend holds become the window's: the strip, the slide view, Simple mode
// and the recent-setlist snapshot. A load returns them re-sliced from FreeShow when it is the
// presenter, and the health page's Refresh from FreeShow hands them back the same way.
// False when Recent setlists had no room for the set.
function applySongs(songs) {
  editing?.end(false); // its slide may not be in the set any more
  currentSongs = songs;
  slides = [];
  songOffsets = [];
  const title = songs.length ? songs[0].title : "";
  for (const song of songs) {
    songOffsets.push(slides.length);
    for (const slide of song.slides) {
      slides.push(slide);
    }
  }
  currentSlideIndex = 0;
  document.dispatchEvent(new CustomEvent("voxxa-setlist", { detail: songs })); // Simple mode
  songTitle.textContent = songs.length > 1
    ? `${songs.length} songs · starting ${title}`
    : title;
  slideView.hidden = false;
  paintLoader();
  renderSongStrip();
  updateSlideDisplay();
  // Persist a snapshot so a restart mid-service can pick up where we
  // were — file paths or Planning Center sessions may not be reachable
  // by then. Skip empty setlists.
  return !songs.length || saveRecentSetlist(songs);
}
document.addEventListener("voxxa-set-refreshed", (e) => { applySongs(e.detail || []); keepPlace(); });
// The check page leaves a song out that FreeShow does not have: today's set goes in again without it. One at a time, since
// the place is one in the set that is loaded now.
document.addEventListener("voxxa-leave-out", async (e) => {
  if (loading) return;
  if (!(await loadSetlist(JSON.stringify({ setlist: currentSongs.filter((_, i) => i !== e.detail) }), songsDay))) toast(importError.textContent, "error", 6000);
});

// --- Changing the songs ---
// One loader for both pages. With nothing loaded it is the Slides tab; with a set it opens under the slides, so the old songs
// and STOP stay until the new set is in. `songsBack` takes the user back to where the loader was opened, and says it is open.
const changeSongsBtn = document.getElementById("change-songs-btn");
const loaderTitle = document.getElementById("loader-title");
const loaderClose = document.getElementById("loader-close");
let songsBack = null;
changeSongsBtn.textContent = SONGS.change;
changeSongsBtn.onclick = () => openSongs(() => changeSongsBtn.focus());
loaderClose.onclick = () => closeSongs();
paintLoader();

function paintLoader() {
  const loaded = currentSongs.length > 0;
  setlistLoader.hidden = loaded && !songsBack;
  loaderTitle.textContent = loaded ? SONGS.change : SONGS.choose;
  loaderClose.hidden = !songsBack;
}
export function openSongs(back) {
  songsBack = back;
  showImportError("");
  document.querySelector('.tab[data-tab="home"]').click();
  paintLoader();
  const page = document.getElementById("section-home");
  const top = last.is_running ? listenBtn.parentElement : setlistLoader; // in a session STOP, Next and Back one stay in sight over it
  page.scrollTop += top.getBoundingClientRect().top - page.getBoundingClientRect().top;
  loaderTitle.focus({ preventScroll: true });
}
export function closeSongs() {
  const back = songsBack;
  songsBack = null;
  paintLoader();
  if (back) back();
}

// --- Recent setlists ---
// Every set that went in, newest first, by `remember`. No "clear": a church's songs are never thrown away.
const RECENT_KEY = "voxxa.recentSetlists";
const recentSection = document.getElementById("recent-section");
const recentList = document.getElementById("recent-list");

function saveRecentSetlist(songs, was) {
  try {
    const summary = songs.length === 1
      ? songs[0].title
      : `${songs.length} songs · ${songs[0].title}…`;
    const entry = {
      summary,
      saved_at: Date.now(),
      setlist: songs,
    };
    const list = readJsonStorage(RECENT_KEY) || [], next = remember(list, entry, was);
    writeJsonStorage(RECENT_KEY, next);
    renderRecentSetlists();
    return next !== list;
  } catch (err) {
    console.warn("saveRecentSetlist:", err);
    return false;
  }
}

function renderRecentSetlists() {
  if (!recentList || !recentSection) return;
  const stored = readJsonStorage(RECENT_KEY) || [];
  if (!stored.length) {
    recentSection.hidden = true;
    return;
  }
  recentSection.hidden = false;
  recentList.innerHTML = "";
  for (const entry of stored) {
    const row = document.createElement("button");
    row.className = "recent-row";
    const when = new Date(entry.saved_at).toLocaleString();
    row.innerHTML =
      '<div class="recent-row-title">' + escapeHtml(entry.summary) + "</div>" +
      '<div class="recent-row-when">' + escapeHtml(when) + "</div>";
    row.addEventListener("click", async () => {
      if (!(await loadSetlist(JSON.stringify({ setlist: entry.setlist })))) row.focus(); // it was off while the load ran
    });
    recentList.appendChild(row);
  }
}

renderRecentSetlists();

// Song-jump strip: one button per song in the loaded setlist. Hidden for
// single-song setlists since there's nothing to navigate.
const songStripEl = document.getElementById("song-strip");
let songOffsets = [];

function renderSongStrip() {
  if (!songStripEl) return;
  songStripEl.innerHTML = "";
  if (currentSongs.length <= 1) {
    songStripEl.hidden = true;
    return;
  }
  songStripEl.hidden = false;
  currentSongs.forEach((song, idx) => {
    const btn = document.createElement("button");
    btn.className = "song-chip";
    btn.textContent = song.title || `Song ${idx + 1}`;
    btn.title = `Jump to ${song.title}`;
    btn.dataset.songIdx = String(idx);
    btn.addEventListener("click", () => jumpToSong(idx));
    songStripEl.appendChild(btn);
  });
  highlightActiveSong();
}

function highlightActiveSong() {
  if (!songStripEl) return;
  // Active song = the song whose offset range contains currentSlideIndex.
  let active = Math.min(currentSlideIndex, 0); // -1: none
  for (let i = 0; i < songOffsets.length; i++) {
    if (songOffsets[i] <= currentSlideIndex) active = i;
    else break;
  }
  Array.from(songStripEl.children).forEach((el, i) => {
    el.classList.toggle("active", i === active);
  });
}

async function jumpToSong(songIndex) {
  try {
    await invoke("jump_to_song", { songIndex });
    // Local state will sync via the slide-advanced event the dispatcher emits.
  } catch (err) {
    console.error("jump_to_song:", err);
    slideRefused(err, "Failed to jump: ");
  }
}

// A slide change or a Blank that was refused, whoever asked for it. The slides app's own words (an address, a status number) are for Advanced mode,
// and the log has them (presenters/mod.rs, logged): the other pages say it in our words (simple.js), and the set-up guide's test by its
// verdict. What voxxa itself says about a key (KEY_SAYS, dispatch.rs's FOCUS_MSG) stands nowhere else, so it shows everywhere.
// The two asks are the operator's next step, not a failure: the bare sentence, as info.
const inCheck = () => document.getElementById("health")?.hidden === false;
const inTest = () => document.getElementById("firstrun").dataset.testing !== undefined; // the guide's 20-second test (firstrun.js, run)
const inAdvanced = () => !document.getElementById("app").hidden && !inGuide() && !inCheck();
export function slideRefused(err, what = "", elsewhere = "voxxa-refused") {
  const text = String(err), ask = AMBER_ASKS.test(text);
  if (KEY_SAYS.test(text) || text.startsWith("Click your slides app first")) return toast(text, "error", 6000);
  if (inTest()) return;
  if (inAdvanced()) return toast(ask ? text : what + text, ask ? "info" : "error", ask || !what ? 6000 : 4000);
  document.dispatchEvent(new CustomEvent(elsewhere, { detail: text }));
}

// --- Setlist export (.voxxa-set) ---
const exportSetlistBtn = document.getElementById("export-setlist-btn");
exportSetlistBtn.title = SONGS.save;
exportSetlistBtn.addEventListener("click", exportCurrentSetlist);

function exportCurrentSetlist() {
  if (!currentSongs.length) return;
  const payload = {
    voxxa_set_version: 1,
    exported_at: new Date().toISOString(),
    setlist: currentSongs,
  };
  const blob = new Blob([JSON.stringify(payload, null, 2)], {
    type: "application/json",
  });
  const a = document.createElement("a");
  const stamp = new Date().toISOString().slice(0, 10);
  const stem = currentSongs.length === 1
    ? sanitizeFileName(currentSongs[0].title)
    : `setlist-${stamp}`;
  a.href = URL.createObjectURL(blob);
  a.download = `${stem}.voxxa-set`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  // Releasing the object URL frees the in-memory blob once the download
  // dialog has consumed it.
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

function sanitizeFileName(name) {
  return (name || "setlist").replace(/[^a-z0-9_\- ]/gi, "").trim() || "setlist";
}

// Strip the .voxxa-set envelope and return the inner setlist JSON unchanged.
// A bare {setlist:[...]} (the original format) passes through.
function unwrapVoxxaSet(text) {
  try {
    const parsed = JSON.parse(text);
    if (parsed && parsed.voxxa_set_version && parsed.setlist) {
      return JSON.stringify({ setlist: parsed.setlist });
    }
  } catch {
    // Not JSON or malformed — let the backend error.
  }
  return text;
}

// The next slide that can come up: one that is switched off in FreeShow never does.
const nextIndex = () => slides.findIndex((slide, i) => i > currentSlideIndex && slide.kind !== "off");

function updateSlideDisplay() {
  const curr = slides[currentSlideIndex];
  const next = slides[nextIndex()];
  const unknown = currentSlideIndex < 0; // no slide of this set is known to be up, so there is no next one either

  if (editing?.el !== currentSlideText) currentSlideText.textContent = curr ? curr.text : "—";
  if (editing?.el !== nextSlideText) nextSlideText.textContent = unknown ? "—" : next ? next.text : "(End of setlist)";
  slideCounter.textContent = `${unknown ? "—" : currentSlideIndex + 1} / ${slides.length}`;

  const pct = unknown ? 0 : slides.length > 1
    ? (currentSlideIndex / (slides.length - 1)) * 100
    : 100;
  slideProgressFill.style.width = `${pct}%`;
  highlightActiveSong();
}

// --- Inline slide editor ---
// The one edit that is open: its element, and how it ends. voxxa may move on under it: the element keeps the words under the
// hand, and they go to the slide they were typed on. Only typed words are saved.
let editing = null;
function attachSlideEditor(el) {
  if (!el) return;
  el.addEventListener("dblclick", () => beginEditSlide(el));
}
attachSlideEditor(currentSlideText);
attachSlideEditor(nextSlideText);

function beginEditSlide(el) {
  const shown = () => (el === nextSlideText ? nextIndex() : currentSlideIndex);
  const slideIdx = shown();
  const slide = slides[slideIdx];
  if (!slide || currentSlideIndex < 0 || loading || editing?.el === el) return; // a double-click in the open edit picks a word

  const refused = el.textContent !== slide.text; // typed before and not saved: Enter sends them again
  el.contentEditable = "true";
  el.classList.add("editing");
  // Place the caret at the end of the existing text.
  el.focus();
  const range = document.createRange();
  range.selectNodeContents(el);
  range.collapse(false);
  const sel = window.getSelection();
  sel.removeAllRanges();
  sel.addRange(range);

  const read = () => el.innerText.replace(/\u00a0/g, " ");
  const before = read();
  const finish = async (commit) => {
    el.removeEventListener("blur", onBlur);
    el.removeEventListener("keydown", onKey);
    const text = read();
    el.contentEditable = "false";
    el.classList.remove("editing");
    editing = null;
    const typed = commit && text.trim() && (refused || text !== before);
    const stays = typed && !(await saveSlideEdit(slide, slideIdx, text.trim()));
    if (!stays || slides[shown()] !== slide) updateSlideDisplay();
  };

  const onBlur = () => finish(true);
  const onKey = (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      finish(false);
    } else if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      finish(true);
    }
  };
  el.addEventListener("blur", onBlur);
  el.addEventListener("keydown", onKey);
  editing = { el, end: finish };
}

// Update the edited slide in place; the conductor keeps its position.
// The backend keeps the new words in the set and its file, and Recent setlists gets them too, above the set as it was: a restart
// shows them, whichever way the set comes back. Refused (false), the typed words stay up while their slide does, and Enter sends them again.
async function saveSlideEdit(slide, globalIndex, text) {
  const was = structuredClone(currentSongs);
  try {
    await invoke("update_slide_text", { globalIndex, text });
    slide.text = text; // currentSongs holds the same slide
    if (!saveRecentSetlist(currentSongs, was)) toast(SONGS.full, "info", 8000);
    return true;
  } catch (err) {
    console.error("Failed to apply slide edit:", err);
    toast("Failed to save edit: " + err, "error");
    return false;
  }
}

// --- The big button (`Let voxxa change slides`), STOP, and the end of a session ---
// One function per intent, so each command has one call site: `startNow()` start_listening, `stopFollowing()` STOP
// (`follow`), `endSession()` stop_listening, and `listenPress()` what the big button does from the pill, the tray and a
// flag. Off: the check page runs in full and its big button starts. Manual: the check without the page, then
// the re-arm in place on Ready; the page opens only on Not ready, or on a refusal while still in Manual. After a
// mic change in the session the page runs the full check on the new mic, and its big button begins the new session
// there. The pill and the badge read the backend (`get_status`), never what the page last asked for. The
// check page is imported when used, so its stylesheet keeps its place after Simple mode's.
const check = () => import("./health/health.js");
let shown = "ready", pressing = null, micChanged = false;
let faceSince = 0; // when the control last changed its face (FACE_HOLD_MS)
let starting = null, ended = null; // the start_listening on its way, and the one an Off has ended while it loads
// The Offs and STOPs so far, from wherever they come: one ends a press of the big button before it.
let offs = 0, stops = 0;
export let acts = 0; // the backend's yeses to a start, a STOP or an Off: a status asked for before the last one is old news
const status = () => invoke("get_status").catch(() => ({}));
const following = (st) => !!st.is_running && st.following !== 2;
const inGuide = () => !document.getElementById("firstrun").hidden;
// The backend's reason often ends with what to press already: said once, not twice. The set-up guide does not have that button, and
// its own line says how to go on: there the notice is the reason alone. A start that the person's own STOP ended is no error.
const shout = (err) => {
  const why = String(err).replace(/\.?$/, "."), names = (text) => text.includes("“Let voxxa change slides”"), stopped = why.startsWith("You pressed “STOP”");
  const text = inGuide() ? why.split(/(?<=\.) /).filter((sentence) => !names(sentence)).join(" ") : `${why}${names(why) || why.endsWith("try again.") ? "" : " Press “Let voxxa change slides” to try again."}`;
  toast(`${/\bI didn't start\b/.test(why) ? "" : NOT_STARTED}${text}`, stopped ? "info" : "error", 6000);
  return !stopped;
};

// The press does what the control says. STOP goes out at once: `get_status` can wait for a
// send to the slides app, and voxxa may move a slide until STOP lands. A press just after the flip to Manual was meant for STOP.
listenBtn.addEventListener("click", () => {
  if (isListening) return stopFollowing();
  if (shown !== "manual" || Date.now() - faceSince >= FACE_HOLD_MS) return listenPress();
});

// A second press joins the one in flight: one check_ready and one start_listening, never a second page.
function listenPress() {
  if (pressing && songsBack) closeSongs(); // the check of that press was set aside for the songs loader: back to it
  pressing ||= pressed().finally(async () => {
    pressing = null;
    delete document.body.dataset.rearm;
    await repaint(true); // the badge's class written on every end: a flag's big button comes back
  });
  return pressing;
}
async function pressed() {
  const before = offs, stopped = stops, over = () => offs !== before || stops !== stopped; // a STOP or an Off ends the press before it, from Off too
  const { openHealth, healthOpen, askCheck, unfinished } = await check();
  if (healthOpen() || inGuide()) return; // the page already open, or the guide's own
  const st = await status();
  if (over()) return;
  if (following(st)) return showState(st);
  if (!st.is_running || micChanged) {
    if (!(await openHealth(currentSongs))) return;
    return startNow();
  }
  document.body.dataset.rearm = "1"; // STOP stays live while the re-arm is in flight: the tray's and #run-stop
  const result = await askCheck(currentSongs).catch(unfinished);
  if (over() || (result && result.can_start && (await startNow()))) return;
  const manual = (await status()).following === 2; // the backend keeps the 2 after an Off
  if (!over() && manual && (await openHealth(currentSongs, false, null, result))) await startNow();
}

async function startNow() {
  const before = offs, stopped = stops, was = last.is_running, mine = (starting = invoke("start_listening"));
  let refused = false;
  advOff.disabled = false; // Turn off voxxa ends a start that still loads, too
  if (last.is_running) document.body.dataset.rearm = "1"; // over a session, whatever made the start (the hand-back, a flag's Open the check): STOP stays live
  try {
    await mine;
    micChanged = false;
    if (offs === before && stops === stopped) landed({ is_running: true, following: 0 }, true);
    // A STOP by key that the backend took just before this start is told here after it: voxxa is then as that STOP would have left it.
    else if (offs === before && following(await status()) && starting === mine) await (was ? stopFollowing() : endSession());
    return true;
  } catch (err) {
    console.error("start_listening:", err);
    refused = offs === before && shout(err); // after an Off nothing is said: that is what was asked for
    return false;
  } finally {
    if (starting === mine) starting = null;
    delete document.body.dataset.rearm;
    await repaint(true); // a refusal writes the badge's class too (flags.js reads it)
    // Simple mode has no button of that name while voxxa is off, only the check has: back to it. It starts nothing by itself.
    if (refused && offs === before && !last.is_running && document.getElementById("app").hidden && !inGuide()) document.dispatchEvent(new CustomEvent("voxxa-open-check"));
  }
}
async function stopFollowing() {
  stops += 1;
  try {
    await invoke("follow");
    if (last.is_running) landed({ following: 2 });
  } catch (err) {
    toast(String(err), "error", 6000);
  }
  await repaint();
}
// The one way a session ends: Simple mode's Off, the guide's test, the console, Turn off voxxa and the tray. A
// refusal reaches the caller; the window shows what the backend says either way. A start on its way is stopped first: the
// backend refuses a start that a STOP came before, and stop_listening ends one that was already past that.
export async function stopSession() {
  offs += 1;
  const coming = (ended = starting); // read once: `starting` clears when the start settles, and that can be before STOP answers
  if (coming) { await invoke("follow").catch(() => {}); await coming.catch(() => {}); }
  try {
    await invoke("stop_listening");
    landed({ is_running: false, heard_voice: null });
  } finally {
    await repaint();
  }
}
// Is there a session to end? One that is still starting counts, though the backend does not call it running yet; one that
// an Off has ended does not. The second is what the window knows without asking: an Off must not wait for the answer.
export const startComing = () => !!starting && starting !== ended;
export const sessionUp = () => !!last.is_running || startComing();
const endSession = () => stopSession().catch((err) => toast(String(err), "error", 6000));

// What the backend says, painted on #app: the badge (the Simple page's word), the one control, the driving line and
// the Hearing row. `active` on the control means "following: this press is STOP".
const MANUAL_FACE = "Manual: you're driving", NO_VOICE = "No audio source detected yet";
let last = {}, hearing = "";
// The backend's yes, painted now: its status can wait for a send to the slides app. The status read that follows it is dropped
// when another yes came in the meantime.
function landed(change, wrote) {
  acts += 1;
  showState({ ...last, ...change }, wrote);
}
async function repaint(wrote) {
  const at = acts, st = await status();
  showState(at === acts ? st : last, wrote);
}
function showState(st, wrote = false) {
  last = st;
  shown = !st.is_running ? "ready" : st.following === 2 ? "manual" : "listening";
  if (isListening !== (shown === "listening")) { isListening = !isListening; faceSince = Date.now(); }
  listenBtn.classList.toggle("active", isListening);
  if (isListening) listenBtn.setAttribute("aria-keyshortcuts", "F20"); else listenBtn.removeAttribute("aria-keyshortcuts");
  driveLine.hidden = shown !== "manual";
  if (currentSlideIndex < 0 && shown !== "manual") { // a start, or Off: the set from its start
    currentSlideIndex = 0;
    updateSlideDisplay();
  }
  advOff.disabled = !st.is_running && !startComing();
  paintBadge(badgeWord(st), wrote);
  paintHearing(st.heard_voice === false ? NO_VOICE : st.is_running ? "Waiting for audio..." : "—");
}
// Written only when it changed or an answer came back (`wrote`): flags.js reads a write of the class as that answer.
function paintBadge(word, wrote) {
  const text = word === "Manual" ? MANUAL_FACE : word;
  if (text === statusBadge.textContent && statusBadge.dataset.state === shown && !wrote) return;
  statusBadge.className = `status-badge ${badgeClass(word)}`;
  statusBadge.dataset.state = shown;
  statusBadge.textContent = text;
}
// The row's sentence until words come; a poll never writes over words just heard.
function paintHearing(line) {
  if (line !== hearing) heardText.textContent = hearing = line;
}
document.addEventListener("voxxa-start", startNow); // Simple's Songs, after its own check
document.addEventListener("voxxa-off", endSession); // Simple's Off and the guide's test end: never the pill
document.addEventListener("voxxa-listen", () => listenPress()); // a flag's big button
document.addEventListener("voxxa-status", (e) => showState(e.detail)); // Simple's poll, every second
document.addEventListener("voxxa-open-check", async () => { // a flag's Open the check: the check page, in the window that is up
  const [{ openHealth }, st] = await Promise.all([check(), status()]);
  if (await openHealth(currentSongs, following(st))) await startNow();
});

// --- Manual Slide Controls ---
// The slide-advanced event from the backend is the only source of truth for
// currentSlideIndex. With no song active (raw next/prev key) there is no
// preview to move.
prevBtn.addEventListener("click", async () => {
  try {
    await invoke("step_manual", { delta: -1 });
  } catch (err) {
    console.error(err);
    slideRefused(err, "Previous slide failed: ");
  }
});

nextBtn.addEventListener("click", async () => {
  try {
    await invoke("step_manual", { delta: 1 });
  } catch (err) {
    console.error(err);
    slideRefused(err, "Next slide failed: ");
  }
});

if (blankBtn) {
  blankBtn.addEventListener("click", async () => {
    try {
      await invoke("blank_manual");
    } catch (err) {
      console.error(err);
      slideRefused(err, "Blank failed: ", "voxxa-blank-refused"); // the key B works in Simple mode too
    }
  });
}

const helpBtn = document.getElementById("help-btn");
if (helpBtn) helpBtn.addEventListener("click", showShortcutHelp);

const stageBtn = document.getElementById("stage-btn");
if (stageBtn) {
  stageBtn.addEventListener("click", async () => {
    try {
      const visible = await invoke("toggle_stage_display");
      stageBtn.classList.toggle("active", visible);
    } catch (err) {
      console.error("toggle_stage_display:", err);
      if (inAdvanced()) toast("Stage Display failed: " + err, "error");
    }
  });
}

// --- Events ---
const micMeterFill = document.getElementById("mic-meter-fill");
const micMeterPeak = document.getElementById("mic-meter-peak");
let micPeakHold = 0;
let micPeakDecayTimer = null;

const detectSection = document.getElementById("detect-section");
const detectRows = document.getElementById("detect-rows");

function renderDetection(rows) {
  if (!detectSection || !detectRows) return;
  // Show top 3 only — the conductor sends 5; the long tail is noise.
  const top = rows.slice(0, 3);
  if (!top.length) {
    detectSection.hidden = true;
    return;
  }
  detectSection.hidden = false;
  detectRows.innerHTML = "";
  for (const r of top) {
    const row = document.createElement("div");
    row.className = "detect-row";
    const pct = Math.round((r.probability || 0) * 100);
    row.innerHTML =
      '<div class="detect-name">' + escapeHtml(r.song_title || "(untitled)") + "</div>" +
      '<div class="detect-bar"><div class="detect-bar-fill"></div></div>' +
      '<div class="detect-pct">' + pct + "%</div>";
    row.querySelector(".detect-bar-fill").style.width = pct + "%"; // CSSOM: the CSP allows no style=""
    detectRows.appendChild(row);
  }
}

async function setupListeners() {
  await listen("transcription", (event) => {
    const { text } = event.payload;
    if (!text) return;
    hearing = "Waiting for audio..."; // a voice was heard: the next poll's sentence, so it leaves these words alone
    heardText.textContent = text;
  });

  await listen("song-detection", (event) => {
    renderDetection(event.payload.rows || []);
  });

  // Songs re-sliced the set from FreeShow before the microphone opened: the window takes it as a load.
  await listen("set-refreshed", (event) => applySongs(event.payload || []));

  // Audio loop exited — either the operator stopped (clean) or the device
  // dropped out (disconnected: true). The pill reads the backend: a hand-back's old loop
  // says this while the new session begins, so it is not read as Off.
  await listen("listening-stopped", async (event) => {
    showState(await status());
    // Not where a sentence says it already: Simple mode's state, unless the check page or the set-up guide is over it, and the guide's test.
    if (event.payload && event.payload.disconnected && (inAdvanced() || inCheck() || inGuide()) && !inTest()) {
      toast("I lost the sound. Check the microphone's cable.", "error", 6000);
    }
  });

  await listen("mic-level", (event) => {
    const { peak, rms } = event.payload;
    if (micMeterFill) {
      // RMS-based fill maps to perceptual "loudness" better than peak.
      // Visual scale: 0–0.3 covers normal speech.
      const pct = Math.min(rms / 0.3, 1) * 100;
      micMeterFill.style.width = `${pct}%`;
    }
    if (micMeterPeak) {
      // Peak indicator with slow decay so transients are visible.
      if (peak > micPeakHold) {
        micPeakHold = peak;
        clearTimeout(micPeakDecayTimer);
        micPeakDecayTimer = setTimeout(() => {
          micPeakHold = 0;
          if (micMeterPeak) micMeterPeak.style.left = "0%";
        }, 600);
      }
      const peakPct = Math.min(micPeakHold / 0.5, 1) * 100;
      micMeterPeak.style.left = `${peakPct}%`;
    }
  });

  await listen("slide-advanced", (event) => {
    const { slide_index, song_title } = event.payload;
    currentSlideIndex = slide_index;
    if (song_title && songTitle) songTitle.textContent = song_title;
    updateSlideDisplay();
  });

  // The backend's state between two polls: the badge alone moves with it. The rest of `last` may be a second old, and the
  // Hearing row would put its old sentence over words just heard.
  await listen("machine-state", (event) => paintBadge(badgeWord(last = { ...last, machine_state: event.payload.state })));

  await listen("download-progress", (event) => {
    updateDownloadProgress(event.payload.percent);
  });

  // A refused or failed slide command from the listening loop, or from the pedal.
  await listen("presenter-error", (e) => slideRefused(e.payload));

  // The tray: the big button shows the window and takes the pill's path; STOP does STOP, whatever voxxa does: also
  // while it is off, where a start may be on its way that this window does not know of (a Stream Deck's).
  await listen("tray-listen", () => listenPress());
  await listen("tray-stop", () => stopFollowing());
  // F20's and the Stream Deck's STOP reach the window as the operator trace (code 3).
  await listen("trace", (e) => { if (e.payload?.kind === "operator" && e.payload.kind_code === 3) stops += 1; });
  // The tray's Turn off voxxa never asks: the question would open in a window nobody may be looking at.
  // It goes out while voxxa is off too, for a start on its way.
  await listen("tray-turn-off", async () => {
    endSession();
    const { healthOpen, closeHealth } = await check();
    if (healthOpen()) closeHealth();
  });
}

// --- Tab Navigation ---
const homeSection = document.getElementById("section-home");
const modelsSection = document.getElementById("section-models");
const settingsSection = document.getElementById("section-settings");

tabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    tabs.forEach((t) => t.classList.remove("active"));
    tab.classList.add("active");

    const name = tab.dataset.tab;
    homeSection.hidden = name !== "home";
    modelsSection.hidden = name !== "models";
    settingsSection.hidden = name !== "settings";

    if (name === "models") loadModels();
    if (name === "settings") {
      loadSettings();
      loadPresenterPanel();
      loadSmartConfig();
      refreshPrivacyCount();
      refreshHttpApiStatus();
    }
  });
});

// Poll the outbound-request counter while the Settings tab is visible. 5 s is
// generous — the counter only moves when the user triggers an action, so
// faster polling would be wasted IPC.
const privacyCount = document.getElementById("privacy-count");
const privacyCard = document.getElementById("privacy-card");
async function refreshPrivacyCount() {
  if (!privacyCount) return;
  try {
    const stats = await invoke("get_network_stats");
    const n = stats.outbound_requests;
    privacyCount.textContent =
      n === 0
        ? "0 outbound network requests this session"
        : `${n} outbound request${n === 1 ? "" : "s"} this session (all started by you)`;
    if (privacyCard) {
      privacyCard.classList.toggle("zero", n === 0);
    }
  } catch (err) {
    console.error("get_network_stats:", err);
  }
}
setInterval(() => {
  // Only refresh if Settings panel is the visible tab — cheap DOM check.
  if (!settingsSection.hidden) refreshPrivacyCount();
}, 5000);

// --- Models ---
async function loadModels() {
  try {
    const models = await invoke("get_model_status");
    modelList.innerHTML = "";
    models.forEach((model) => {
      const item = document.createElement("div");
      item.className = "model-item";

      const tooBig = model.downloaded && !model.loaded && (readJsonStorage("voxxa.tooBig") || {}).model === model.name;
      const statusText = model.loaded
        ? "In use"
        : tooBig ? "Too big for this graphics card" : (model.downloaded ? "Downloaded" : "Not downloaded");
      const info = document.createElement("div");
      info.innerHTML = `
        <div class="model-name">${escapeHtml(model.display_name)}</div>
        <div class="model-status">${statusText}</div>
        <div class="progress-bar" id="progress-${escapeHtml(model.name)}" hidden>
          <div class="fill"></div>
        </div>
      `;

      const btn = document.createElement("button");
      // Three states: download (not downloaded), use (downloaded but not loaded),
      // in-use (loaded). Each maps to a different label + action.
      if (model.loaded) {
        btn.className = "download-btn downloaded";
        btn.textContent = "In use";
        btn.disabled = true;
      } else if (model.downloaded) {
        btn.className = "download-btn use";
        btn.textContent = tooBig ? "Try again" : "Use";
        btn.disabled = gettingReady;
        btn.addEventListener("click", () => loadModelByName(model.name));
      } else {
        btn.className = "download-btn";
        btn.textContent = "Download";
        btn.addEventListener("click", () => downloadModel(model.name));
      }

      item.appendChild(info);
      item.appendChild(btn);
      modelList.appendChild(item);
    });
  } catch (err) {
    console.error("Failed to load models:", err);
  }
}

// A chosen model that is too big for the graphics card is kept beside the one that fitted, so the next launch
// goes straight to that one (`first`; the choice again if that file is gone). The choice itself (voxxa.lastModel) stays the user's.
export async function useModel(modelName, first = modelName) {
  const load = (name) => invoke("load_model", { modelName: name });
  const used = await load(first).catch((err) => { if (first === modelName) throw err; return load(modelName); });
  // On the processor the card said nothing about size: what is kept stays.
  if (used && used.backend === "vulkan") writeJsonStorage("voxxa.tooBig", used.model === modelName ? null : { model: modelName, fits: used.model });
}

// While the card is tried no other model can be picked; the list is drawn again when it ends.
let gettingReady = false;
document.addEventListener("voxxa-status", (e) => {
  const now = e.detail.getting_ready_ms != null;
  if (now !== gettingReady) { gettingReady = now; loadModels(); }
});

async function loadModelByName(modelName) {
  try {
    await useModel(modelName);
    writeJsonStorage("voxxa.lastModel", modelName);
    await loadModels();
  } catch (err) {
    console.error("load_model:", err);
    toast("Failed to load model: " + err, "error");
  }
}

async function saveLanguageChoice() {
  const sel = document.getElementById("select-language");
  if (!sel) return;
  const language = sel.value || null;
  try {
    await invoke("set_language", { language });
    writeJsonStorage("voxxa.language", sel.value);
  } catch (err) {
    console.error("set_language:", err);
  }
}

// On startup, set the last language again and load the last model again.
async function restoreLastSession() {
  const lang = readJsonStorage("voxxa.language");
  if (typeof lang === "string") {
    try { await invoke("set_language", { language: lang || null }); } catch {}
  }
  const lastModel = readJsonStorage("voxxa.lastModel");
  if (typeof lastModel === "string" && lastModel) {
    // Try to load — silently no-op if the file was deleted.
    const tooBig = readJsonStorage("voxxa.tooBig") || {};
    try { await useModel(lastModel, (tooBig.model === lastModel && tooBig.fits) || lastModel); } catch (e) {
      console.warn("could not restore last model:", e);
    }
  }
}

let currentDownloadModel = null;

async function downloadModel(modelName) {
  currentDownloadModel = modelName;
  const bar = document.getElementById(`progress-${modelName}`);
  if (bar) bar.hidden = false;
  try {
    await invoke("download_model", { modelName });
    // Backend auto-loads the model on first download; reflect that here.
    writeJsonStorage("voxxa.lastModel", modelName);
    loadModels();
  } catch (err) {
    console.error("Download failed:", err);
    toast("Download failed: " + err, "error");
  }
  currentDownloadModel = null;
}

function updateDownloadProgress(percent) {
  if (!currentDownloadModel) return;
  const bar = document.querySelector(`#progress-${currentDownloadModel} .fill`);
  if (bar) bar.style.width = `${percent}%`;
}

// --- Settings ---
async function loadSettings() {
  try {
    const [devices, models, currentLang] = await Promise.all([
      invoke("list_audio_devices"),
      invoke("get_model_status"),
      invoke("get_language"),
    ]);

    const deviceSelect = document.getElementById("select-device");
    deviceSelect.innerHTML = '<option value="">Default</option>';
    const savedDevice = readJsonStorage("voxxa.audioDevice") || "";
    // The chosen one is in the list when it is not plugged in too: it stays the one that voxxa listens to.
    new Set([...devices, savedDevice].filter(Boolean)).forEach((d) => {
      const opt = document.createElement("option");
      opt.value = d;
      opt.textContent = d;
      if (savedDevice === d) {
        opt.selected = true;
      }
      deviceSelect.appendChild(opt);
    });

    // Active model is display-only — the user picks one from the Models tab.
    const modelSelect = document.getElementById("select-model");
    modelSelect.innerHTML = "";
    const loaded = models.find((m) => m.loaded);
    if (loaded) {
      const opt = document.createElement("option");
      opt.value = loaded.name;
      opt.textContent = loaded.display_name;
      opt.selected = true;
      modelSelect.appendChild(opt);
    } else {
      const opt = document.createElement("option");
      opt.textContent = models.some((m) => m.downloaded)
        ? "None loaded — pick one in the Models tab"
        : "No models downloaded";
      opt.disabled = true;
      modelSelect.appendChild(opt);
    }

    const langSelect = document.getElementById("select-language");
    if (langSelect) {
      langSelect.value = currentLang || "";
    }
  } catch (err) {
    console.error("Failed to load settings:", err);
  }
}

// --- Presenter (Connection panel) ---
async function loadPresenterPanel() {
  if (!selectPresenter) return;
  try {
    const [kinds, info] = await Promise.all([
      invoke("list_presenters"),
      invoke("get_presenter_info"),
    ]);

    if (selectPresenter.options.length === 0) {
      kinds.forEach((k) => {
        const opt = document.createElement("option");
        opt.value = k.kind;
        opt.textContent = k.display_name;
        selectPresenter.appendChild(opt);
      });
    }

    // Restore last-used non-secret form fields. Passwords are never persisted
    // and the user re-enters them each session, except FreeShow's API password:
    // kept so the booth reconnects at launch; the help
    // bundle redacts it (help::redact) and the backend never logs it.
    const saved = readJsonStorage(PRESENTER_STORAGE_KEY);
    const kindToShow = (saved && saved.kind) || info.kind;
    selectPresenter.value = kindToShow;
    showPresenterConfigFor(kindToShow); // puts the app's usual port in the field; a saved one takes its place
    if (saved) restorePresenterForm(saved);
    updatePresenterStatus(info);
  } catch (err) {
    console.error("loadPresenterPanel:", err);
  }
}

function restorePresenterForm(saved) {
  if (saved.host) {
    if (inputPresenterHost) inputPresenterHost.value = saved.host;
    if (inputOpenLpHost) inputOpenLpHost.value = saved.host;
    if (inputOpenSongHost) inputOpenSongHost.value = saved.host;
    if (inputPro7WsHost) inputPro7WsHost.value = saved.host;
  }
  if (saved.port) {
    if (inputPresenterPort) inputPresenterPort.value = saved.port;
    if (inputOpenLpPort) inputOpenLpPort.value = saved.port;
    if (inputOpenSongPort) inputOpenSongPort.value = saved.port;
    if (inputPro7WsPort) inputPro7WsPort.value = saved.port;
  }
  if (saved.username && inputOpenLpUsername) {
    inputOpenLpUsername.value = saved.username;
  }
  if (saved.password && inputPresenterPassword) inputPresenterPassword.value = saved.password;
  if (saved.keystroke_profile && selectKeystrokeProfile) {
    selectKeystrokeProfile.value = saved.keystroke_profile;
  }
}

function showPresenterConfigFor(kind) {
  presenterKeystrokeConfig.hidden = kind !== "keystroke";
  // The host/port pair is reused for both ProPresenter REST and FreeShow; the helper
  // copy and the default port are the only differences.
  const usesHostPort = kind === "pro_presenter7_rest" || kind === "free_show";
  presenterRestConfig.hidden = !usesHostPort;
  if (kind === "pro_presenter7_rest") {
    inputPresenterPort.value = "1025";
    if (restHelper) restHelper.textContent = "Set in ProPresenter → Settings → Network. Default 1025.";
  } else if (kind === "free_show") {
    inputPresenterPort.value = "5506";
    if (restHelper) restHelper.textContent = "Enable FreeShow → Settings → Connections and set its API password there; voxxa refuses an API without one. Default 5506 (HTTP).";
  }
  // The password field is FreeShow's only.
  if (inputPresenterPassword) inputPresenterPassword.hidden = kind !== "free_show";
  if (presenterPasswordLabel) presenterPasswordLabel.hidden = kind !== "free_show";
  presenterOpenLpConfig.hidden = kind !== "open_lp_v2";
  if (presenterOpenSongConfig) presenterOpenSongConfig.hidden = kind !== "open_song";
  // Same WS config form (host/port/password) for both Pro7 7.0-7.8 and Pro6.
  if (presenterPro7WsConfig) {
    presenterPro7WsConfig.hidden =
      kind !== "pro_presenter7_ws" && kind !== "pro_presenter6_ws";
  }
}

function updatePresenterStatus(info) {
  if (!presenterStatus) return;
  if (info && info.connected) {
    presenterStatus.textContent = "Connected: " + info.display_name;
    presenterStatus.classList.add("ok");
    presenterStatus.classList.remove("err");
  } else {
    presenterStatus.textContent = "Not connected";
    presenterStatus.classList.remove("ok", "err");
  }
}

if (selectPresenter) {
  selectPresenter.addEventListener("change", () => {
    showPresenterConfigFor(selectPresenter.value);
  });
}

if (discoverBtn) {
  discoverBtn.addEventListener("click", async () => {
    discoverBtn.disabled = true;
    discoverBtn.textContent = "Scanning...";
    discoveredList.hidden = true;
    discoveredList.innerHTML = "";
    try {
      const found = await invoke("discover_presenters", { timeoutMs: 2500 });
      renderDiscovered(found || []);
    } catch (err) {
      console.error("discover_presenters:", err);
      discoveredList.hidden = false;
      discoveredList.innerHTML =
        '<div class="discovered-empty">Discovery failed: ' + escapeHtml(String(err)) + "</div>";
    } finally {
      discoverBtn.disabled = false;
      discoverBtn.textContent = "Auto-detect";
    }
  });
}

function renderDiscovered(found) {
  discoveredList.hidden = false;
  discoveredList.innerHTML = "";
  if (!found.length) {
    discoveredList.innerHTML =
      '<div class="discovered-empty">No presentation apps found. ' +
      "Make sure the app is running and its remote API is enabled.</div>";
    return;
  }
  for (const svc of found) {
    const row = document.createElement("button");
    row.className = "discovered-row";
    row.innerHTML =
      '<div class="discovered-name">' + escapeHtml(svc.name) + "</div>" +
      '<div class="discovered-meta">' +
      (svc.source === "process" ? "" : escapeHtml(svc.host) + ":" + svc.port + " · ") + escapeHtml(svc.source) +
      "</div>";
    row.addEventListener("click", () => useDiscovered(svc));
    discoveredList.appendChild(row);
  }
}

function useDiscovered(svc) {
  selectPresenter.value = svc.kind;
  showPresenterConfigFor(svc.kind);
  if (svc.kind === "pro_presenter7_rest" || svc.kind === "free_show") {
    inputPresenterHost.value = svc.host;
    inputPresenterPort.value = svc.port;
  } else if (svc.kind === "open_lp_v2") {
    inputOpenLpHost.value = svc.host;
    inputOpenLpPort.value = svc.port;
  } else if (svc.kind === "open_song") {
    inputOpenSongHost.value = svc.host;
    inputOpenSongPort.value = svc.port;
  } else if (svc.keystroke_profile && selectKeystrokeProfile) {
    // Found by its process (WorshipTools Presenter): its own key profile.
    selectKeystrokeProfile.value = svc.keystroke_profile;
  }
}

if (connectPresenterBtn) {
  connectPresenterBtn.addEventListener("click", async () => {
    const kind = selectPresenter.value;
    const args = { kind };
    if (kind === "keystroke") {
      args.keystroke_profile = selectKeystrokeProfile.value;
    } else if (kind === "pro_presenter7_rest" || kind === "free_show") {
      args.host = inputPresenterHost.value.trim() || "127.0.0.1";
      args.port = parseInt(inputPresenterPort.value, 10) ||
        (kind === "pro_presenter7_rest" ? 1025 : 5506);
      if (kind === "free_show" && inputPresenterPassword && inputPresenterPassword.value) args.password = inputPresenterPassword.value;
    } else if (kind === "open_lp_v2") {
      args.host = inputOpenLpHost.value.trim() || "127.0.0.1";
      args.port = parseInt(inputOpenLpPort.value, 10) || 4316;
      const user = inputOpenLpUsername.value.trim();
      const pass = inputOpenLpPassword.value;
      if (user) args.username = user;
      if (pass) args.password = pass;
    } else if (kind === "open_song") {
      args.host = inputOpenSongHost.value.trim() || "127.0.0.1";
      args.port = parseInt(inputOpenSongPort.value, 10) || 8082;
      const key = inputOpenSongKey.value;
      if (key) args.password = key;
    } else if (kind === "pro_presenter7_ws" || kind === "pro_presenter6_ws") {
      args.host = inputPro7WsHost.value.trim() || "127.0.0.1";
      args.port = parseInt(inputPro7WsPort.value, 10) || 50001;
      args.password = inputPro7WsPassword.value || "";
    }
    connectPresenterBtn.disabled = true;
    presenterStatus.textContent = "Connecting...";
    presenterStatus.classList.remove("ok", "err");
    try {
      const info = await invoke("connect_presenter", { args });
      updatePresenterStatus(info);
      // Persist non-secret form values so the next launch starts here, plus
      // FreeShow's API password (the one kept secret, see loadPresenterPanel).
      writeJsonStorage(PRESENTER_STORAGE_KEY, {
        kind: args.kind,
        host: args.host,
        port: args.port,
        username: args.username,
        keystroke_profile: args.keystroke_profile,
        password: kind === "free_show" ? args.password : undefined,
      });
      document.dispatchEvent(new CustomEvent("voxxa-app-saved")); // firstrun.js: worth looking for again
    } catch (err) {
      console.error("connect_presenter:", err);
      // The refusal while voxxa follows is a sentence of its own, shown as it is.
      presenterStatus.textContent = err === FOLLOWING_REFUSAL ? err : "Failed: " + err;
      presenterStatus.classList.add("err");
      presenterStatus.classList.remove("ok");
    } finally {
      connectPresenterBtn.disabled = false;
    }
  });
}

// --- Helpers ---
function escapeHtml(str) {
  const div = document.createElement("div");
  div.textContent = str;
  return div.innerHTML;
}

// --- Toast notifications ---
// Mid-service `alert()` blocks the UI thread and pulls focus; for operator
// workflows that's unacceptable. Toast notifications stack non-blocking.
function ensureToastContainer() {
  let c = document.getElementById("toast-container");
  if (!c) {
    c = document.createElement("div");
    c.id = "toast-container";
    document.body.appendChild(c);
  }
  return c;
}

export function toast(message, kind = "info", timeoutMs = 4000) {
  const container = ensureToastContainer();
  const el = document.createElement("div");
  el.className = `toast toast-${kind}`;
  el.textContent = String(message);
  // Click to dismiss early.
  el.addEventListener("click", () => dismissToast(el));
  container.appendChild(el);
  if (timeoutMs > 0) {
    setTimeout(() => dismissToast(el), timeoutMs);
  }
  return el;
}

function dismissToast(el) {
  if (!el || el.classList.contains("fading")) return;
  el.classList.add("fading");
  setTimeout(() => el.remove(), 300);
}

// --- Smart-blanking threshold tuning ---
const smartSilence = document.getElementById("smart-silence");
const smartSilenceVal = document.getElementById("smart-silence-val");
const smartUnrec = document.getElementById("smart-unrecognized");
const smartUnrecVal = document.getElementById("smart-unrecognized-val");
const smartConf = document.getElementById("smart-confidence");
const smartConfVal = document.getElementById("smart-confidence-val");
const smartDwell = document.getElementById("smart-dwell");
const smartDwellVal = document.getElementById("smart-dwell-val");
let smartConfig = null;

async function loadSmartConfig() {
  if (!smartSilence) return;
  try {
    smartConfig = await invoke("get_smart_config");
    // The sliders come back as they were left. Everything else is the backend's, also after an update.
    const stored = sliders(readJsonStorage(SMART_STORAGE_KEY));
    if (Object.keys(stored).length) {
      smartConfig = { ...smartConfig, ...stored };
      // Push back to the backend in case it started with defaults.
      try { await invoke("set_smart_config", { cfg: smartConfig }); } catch {}
    }
    smartSilence.value = smartConfig.silence_to_blank_secs;
    smartUnrec.value = smartConfig.unrecognized_speech_to_blank_secs;
    smartConf.value = Math.round(smartConfig.song_confidence_floor * 100);
    smartDwell.value = smartConfig.min_song_dwell_secs;
    updateSmartLabels();
  } catch (err) {
    console.error("get_smart_config:", err);
  }
}

const SMART_STORAGE_KEY = "voxxa.smartConfig";
const SLIDERS = ["silence_to_blank_secs", "unrecognized_speech_to_blank_secs", "song_confidence_floor", "min_song_dwell_secs"];
// The sliders' own values among these settings; an entry of an older voxxa holds all of them.
const sliders = (cfg) => Object.fromEntries(SLIDERS.filter((k) => Number.isFinite(cfg?.[k])).map((k) => [k, cfg[k]]));
const PRESENTER_STORAGE_KEY = "voxxa.presenterForm";

export function readJsonStorage(key) {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

function writeJsonStorage(key, value) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Storage quota exceeded or disabled — non-fatal.
  }
}

function updateSmartLabels() {
  smartSilenceVal.textContent = parseFloat(smartSilence.value).toFixed(1) + " s";
  smartUnrecVal.textContent = parseFloat(smartUnrec.value).toFixed(1) + " s";
  smartConfVal.textContent = smartConf.value + " %";
  smartDwellVal.textContent = parseFloat(smartDwell.value).toFixed(1) + " s";
}

// Debounce config writes so dragging a slider doesn't flood IPC.
let smartSaveTimer = null;
function saveSmartConfigSoon() {
  updateSmartLabels();
  clearTimeout(smartSaveTimer);
  smartSaveTimer = setTimeout(async () => {
    if (!smartConfig) return;
    const cfg = {
      ...smartConfig,
      silence_to_blank_secs: parseFloat(smartSilence.value),
      unrecognized_speech_to_blank_secs: parseFloat(smartUnrec.value),
      song_confidence_floor: parseInt(smartConf.value, 10) / 100,
      min_song_dwell_secs: parseFloat(smartDwell.value),
    };
    try {
      await invoke("set_smart_config", { cfg });
      smartConfig = cfg;
      writeJsonStorage(SMART_STORAGE_KEY, sliders(cfg));
    } catch (err) {
      console.error("set_smart_config:", err);
    }
  }, 250);
}

[smartSilence, smartUnrec, smartConf, smartDwell].forEach((el) => {
  if (el) el.addEventListener("input", saveSmartConfigSoon);
});

const langSelectOnce = document.getElementById("select-language");
if (langSelectOnce) langSelectOnce.addEventListener("change", saveLanguageChoice);

const deviceSelectOnce = document.getElementById("select-device");
if (deviceSelectOnce) {
  deviceSelectOnce.addEventListener("change", () => chooseDevice(deviceSelectOnce.value).catch((err) => console.error("select_audio_device:", err)));
}
// Settings' pick and the console's `audio <n>`; "" is Windows' default.
export async function chooseDevice(name) {
  await invoke("select_audio_device", { device: name || null });
  micChanged ||= shown !== "ready"; // a new mic in a session: the big button runs the full check
  writeJsonStorage("voxxa.audioDevice", name);
}

// --- Local HTTP API toggle ---
const httpApiToggle = document.getElementById("http-api-toggle");
const httpApiDetail = document.getElementById("http-api-detail");
const httpApiPort = document.getElementById("http-api-port");
const httpApiToken = document.getElementById("http-api-token");
const httpApiStatus = document.getElementById("http-api-status");
const HTTP_API_STORAGE_KEY = "voxxa.httpApi";

async function refreshHttpApiStatus() {
  if (!httpApiStatus) return;
  try {
    const s = await invoke("get_http_api_status");
    httpApiStatus.textContent = s.running
      ? `Listening on http://127.0.0.1:${s.port}`
      : "Off";
    httpApiStatus.classList.toggle("ok", s.running);
    httpApiToggle.checked = s.running;
    httpApiDetail.hidden = !s.running && !httpApiToggle.checked;
  } catch (err) {
    console.error("get_http_api_status:", err);
  }
}

if (httpApiToggle) {
  httpApiToggle.addEventListener("change", async () => {
    httpApiDetail.hidden = !httpApiToggle.checked;
    if (httpApiToggle.checked) {
      const port = parseInt(httpApiPort.value, 10) || 7575;
      const token = httpApiToken.value || null;
      try {
        // Every request needs the token; when blank, voxxa generates one. Show it.
        httpApiToken.value = await invoke("start_http_api", { port, token });
        httpApiToken.type = "text";
        writeJsonStorage(HTTP_API_STORAGE_KEY, { port, enabled: true });
      } catch (err) {
        console.error("start_http_api:", err);
        httpApiStatus.textContent = "Failed: " + err;
        httpApiStatus.classList.add("err");
        httpApiToggle.checked = false;
        httpApiDetail.hidden = true;
      }
    } else {
      try {
        await invoke("stop_http_api");
        writeJsonStorage(HTTP_API_STORAGE_KEY, { port: parseInt(httpApiPort.value, 10) || 7575, enabled: false });
      } catch (err) {
        console.error("stop_http_api:", err);
      }
    }
    await refreshHttpApiStatus();
  });
}

// Restore non-secret HTTP API config — bearer token is intentionally not
// persisted, same policy as presenter passwords.
(function restoreHttpApi() {
  const saved = readJsonStorage(HTTP_API_STORAGE_KEY);
  if (saved && saved.port && httpApiPort) httpApiPort.value = saved.port;
})();

// --- Diagnostics ---
const diagBtn = document.getElementById("diag-btn");
const diagOverlay = document.getElementById("diag-overlay");
const diagClose = document.getElementById("diag-close");
const diagText = document.getElementById("diag-text");
const diagCopy = document.getElementById("diag-copy");

if (diagBtn) {
  diagBtn.addEventListener("click", async () => {
    try {
      const report = await invoke("generate_diagnostic_report");
      diagText.value = JSON.stringify(report, null, 2);
      diagOverlay.hidden = false;
    } catch (err) {
      console.error("diagnostic report:", err);
      toast("Failed to generate report: " + err, "error");
    }
  });
}
if (diagClose) diagClose.addEventListener("click", () => diagOverlay.hidden = true);
if (diagOverlay) {
  diagOverlay.addEventListener("click", (e) => {
    // Click outside the card closes; click inside doesn't.
    if (e.target === diagOverlay) diagOverlay.hidden = true;
  });
}
if (diagCopy) {
  diagCopy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(diagText.value);
      diagCopy.textContent = "Copied";
      setTimeout(() => (diagCopy.textContent = "Copy to clipboard"), 1500);
    } catch (err) {
      // Fallback for environments without async clipboard.
      diagText.select();
      document.execCommand("copy");
    }
  });
}

// --- Keyboard shortcuts ---
// A held Enter is one press of a button: its repeats would press STOP, then the big button once the control has flipped.
window.addEventListener("keydown", (e) => { if (e.repeat && e.key === "Enter" && e.target.tagName === "BUTTON") e.preventDefault(); }, true);
// These fire only when the main window has focus and no text input is active.
// Mid-service operators tend to keep their hands on the keyboard, so every
// button they may need in a hurry has a key.
document.addEventListener("keydown", (e) => {
  // Not while typing, and not under a card: what it covers is inert, so the window's keys are too (simple/cover.js). The pedal's
  // F13 and F14, and F20, are the backend's and work all the time.
  if (covered()) return;
  const target = e.target;
  const tag = target && target.tagName ? target.tagName.toLowerCase() : "";
  if (tag === "input" || tag === "textarea" || tag === "select") return;
  if (target && target.isContentEditable) return;
  // Modifier-key combos belong to the OS / Tauri menus.
  if (e.metaKey || e.ctrlKey || e.altKey) return;

  switch (e.key) {
    case " ": // Space does nothing: no start, no STOP, no scroll; a focused button still presses
      if (tag !== "button") e.preventDefault();
      break;
    case "ArrowRight":
    case "n":
    case "N":
      e.preventDefault();
      nextBtn?.click();
      break;
    case "ArrowLeft":
    case "p":
    case "P":
      e.preventDefault();
      prevBtn?.click();
      break;
    case "b":
    case "B":
    case ".":
      e.preventDefault();
      blankBtn?.click();
      break;
    case "s":
    case "S":
      e.preventDefault();
      stageBtn?.click();
      break;
    case "?":
      e.preventDefault();
      showShortcutHelp();
      break;
  }
});

function showShortcutHelp() {
  // Long-timeout info toast — stays visible long enough to read but doesn't
  // pull focus the way alert() would.
  toast(shortcutLine(), "info", 10000);
}
// The chip on each button and the Keys list, from the one list (keys.js).
for (const [, , id, chip, aria] of WINDOW_KEYS) {
  const button = document.getElementById(id);
  button.setAttribute("aria-keyshortcuts", aria);
  if (chip) button.insertAdjacentHTML("beforeend", `<kbd aria-hidden="true">${chip}</kbd>`);
}
document.getElementById("keys-list").innerHTML = KEY_GROUPS.map(([name, items]) => `<dt>${name}</dt><dd>${items
  .map(([keys, does]) => `<span>${keys.map((k) => `<kbd>${k}</kbd>`).join("")} ${does}</span>`).join("")}</dd>`).join("");

// --- Init ---
setupListeners();
loadPresenterPanel();
restoreLastSession();
