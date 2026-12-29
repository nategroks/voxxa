// Test-only Tauri backend for tests/gui/e2e.mjs. The e2e server injects it
// before the app's scripts; it is never part of the shipped bundle. Every command the GUI
// calls is scripted here, and window.__mock lets the test emit backend events.
// No microphone, no presenter, no network: placeholder data only.
(() => {
  const listeners = {};
  const calls = [];
  const models = [["Tiny", "75MB"], ["Base", "142MB"], ["Small", "466MB"]].map(([name, size]) => ({ name, display_name: `${name} (${size})`, downloaded: (JSON.parse(localStorage.getItem("__mock.downloaded")) || []).includes(name), loaded: false })); // the test-only key names the files on disk at launch
  const st = {
    running: false, songs: null, current: null, machine: null, isBlank: false,
    presenter: { kind: "keystroke", display_name: "Keystroke (any app)", connected: true },
    devices: ["Desk USB input", "Laptop microphone"], found: [], startError: null,
    startDelay: 300, // ms start_listening takes, like loading the model and opening the device
    clearLag: 0, // ms the probe's session-started (the flags' session clear) trails the start's return; 0: before it
    help: { words: "Words voxxa heard in the last 2 minutes of session-20261119-1000.jsonl, in seconds from its start.\n\n60.0 s  alpha bravo charlie delta\n",
      previewDelay: 200, writeDelay: 200, writeError: null, openError: null, pending: null, written: [], opened: 0, storage: null },
    runbooks: [],
    // A build with the graphics card has `card` (the test-only key gives it at launch): `says` is how its next trial ends after `takes` ms,
    // `now` what the last one said, `late` the ms before a trial shows; null: a build without it.
    card: JSON.parse(localStorage.getItem("__mock.card")),
    // The health check: the page reads codes and numbers, never sentences; `error` makes
    // the command throw. Rows: Sound, Slides app, Songs, Songs I know, Pedal or key, Saving as [code, value, extra].
    health: { result: { rows: [[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [5, 0, 0], [0, 1, 0]], hidden: [["remote_session", 0, 0], ["pending_reboot", 0, 0], ["vram_mib", 0, null], ["canary_ms", 0, null], ["manifest", 0, 0]], new: [], part: [], health: 2, pass_p95: null }, error: null }, // the last session's pass p95
    // Check for updates: scripted answers only, never a network call. `error` makes
    // the next check or install throw it; `delay` keeps the busy state visible for a moment.
    update: { check: { status: "up_to_date", current: "0.1.0" }, install: { status: "listening" }, error: null, delay: 200 },
  };
  // A CSP violation goes to the console, where tests/gui/e2e.mjs counts it.
  document.addEventListener("securitypolicyviolation", (e) => console.error(`CSP violation: ${e.violatedDirective} ${e.blockedURI || "inline"}`));
  // The set-up guide: every sentence it showed, the buttons under it, and which of them were filled. Kept over a reload, so the last row
  // of the guide can look at all of them (setup_rows.mjs, oneFilled).
  new MutationObserver(() => {
    const guide = document.getElementById("firstrun"), KEY = "__mock.filled";
    if (!guide || guide.hidden) return;
    const all = [...guide.querySelectorAll("#fr-extra button:not(.discovered-row), #fr-next")], names = (list) => list.map((b) => b.textContent);
    const seen = JSON.parse(sessionStorage.getItem(KEY)) || [];
    const now = JSON.stringify([document.getElementById("fr-msg").textContent.replace(/\d+ s$/, "… s"), names(all), names(all.filter((b) => b.classList.contains("primary-btn")))]);
    if (!seen.includes(now)) sessionStorage.setItem(KEY, JSON.stringify([...seen, now]));
  }).observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "hidden"] });
  const emit = (event, payload) => { for (const fn of [...(listeners[event] || [])]) fn({ event, payload }); };
  const total = () => (st.songs ? st.songs.reduce((n, s) => n + s.slides.length, 0) : 0);
  const titleAt = (i) => { let n = 0; for (const s of st.songs || []) { n += s.slides.length; if (i < n) return s.title; } return null; };
  const presenterOf = (kind) => ({ keystroke: "Keystroke (any app)", pro_presenter7_rest: "ProPresenter 7.9+ (REST API)", free_show: "FreeShow", open_lp_v2: "OpenLP (Web Remote v2)" }[kind] || kind);

  // The trial, as the backend runs it with every load: the status counts it, and its answer stands afterwards.
  const tryCard = async () => {
    if (!st.card) return;
    const wait = (ms) => new Promise((r) => setTimeout(r, ms));
    await wait(st.card.late || 0);
    st.gettingReady = 0;
    const began = performance.now(), count = setInterval(() => { st.gettingReady = performance.now() - began; }, 50);
    await wait(st.card.takes || 0);
    clearInterval(count);
    st.card.now = st.card.says;
    st.gettingReady = null;
  };

  const handlers = {
    card_status: () => st.card && { found: st.gettingReady != null ? "looking" : st.card.now || "nofile", name: st.card.name, ms: st.gettingReady ?? null },
    open_driver_page: () => null,
    // `st.statusDelay` holds the answer back: the real one can wait for a send to the slides app.
    get_status: async () => (st.statusDelay && await new Promise((r) => setTimeout(r, st.statusDelay)), {
      is_running: st.running, model_loaded: models.some((m) => m.loaded), current_slide: st.current,
      total_slides: total(), song_title: st.current === null ? null : titleAt(st.current),
      machine_state: st.songs ? st.machine || "listening" : null, is_blank: st.songs ? st.isBlank : null,
      following: st.following || 0, position_uncertain: !!st.uncertain, // Sent::following and the flag
      sent_slide: st.sent ?? st.current, // Sent::global: `st.sent` scripts a count that trails the conductor's slide
      getting_ready_ms: st.gettingReady ?? null, // ms the graphics card has been tried
      hold_reason: st.holdReason || 0, heard_voice: st.heardVoice !== false, // the named hold and "heard anything yet"
      card_failed: !!st.cardFailed, // the processor listens because the graphics card stopped
    }),
    get_presenter_info: async () => (st.presenterDelay && await new Promise((r) => setTimeout(r, st.presenterDelay)), { ...st.presenter, capabilities: st.presenter.capabilities || {} }), // `st.presenterDelay`: the presenter's lock held by a read
    list_presenters: () => ["keystroke", "pro_presenter7_rest", "free_show", "open_lp_v2"].map((kind) => ({ kind, display_name: presenterOf(kind) })),
    // The WorshipTools profile has no blank key, so it reports can_blank false. Reconnecting (Sent::may_reconnect):
    // refused while a session runs and voxxa follows (not in Manual), before anything connects.
    // `st.connectDelay` keeps a connect waiting; `st.connectError` refuses it (the console). `st.freeShowPassword`
    // scripts FreeShow's answer: a text is its password, null an API without one, undefined takes any connect.
    connect_presenter: async ({ args }) => {
      if (st.connectDelay) await new Promise((r) => setTimeout(r, st.connectDelay));
      if (st.connectError) throw st.connectError;
      if (st.running && (st.following || 0) < 2) throw "Stop following first, then connect.";
      if (args.kind === "free_show" && st.freeShowPassword === null) throw "FreeShow's API has no password. Set one in Settings → Connections.";
      if (args.kind === "free_show" && st.freeShowPassword !== undefined && args.password !== st.freeShowPassword) throw "authentication required";
      return (st.presenter = { kind: args.kind, display_name: presenterOf(args.kind), connected: true,
        capabilities: args.keystroke_profile === "worship_tools_presenter" ? { can_blank: false, can_goto_slide: false, can_query_state: false } : {} }) && { ...st.presenter };
    },
    discover_presenters: async () => { await new Promise((r) => setTimeout(r, 300)); return st.found; },
    list_audio_devices: () => { if (st.devicesError) throw st.devicesError; return st.devices; },
    // The gate's mic-changed bit: another device while a session runs; the same one changes nothing.
    select_audio_device: async ({ device }) => { if (st.inputDelay) await new Promise((r) => setTimeout(r, st.inputDelay)); if (st.running && device !== st.device) st.micChanged = true; st.device = device; return null; },
    get_model_status: () => models.map((m) => ({ ...m })),
    load_model: async ({ modelName }) => { if (st.loadRefused) throw st.loadRefused; await tryCard(); const m = models.find((x) => x.name === modelName); if (!m || !m.downloaded) throw "model file missing"; const used = models.find((x) => x.name === (st.fits || modelName)); models.forEach((x) => (x.loaded = x === used)); return st.fits ? { model: used.name, backend: st.backend || "vulkan" } : null; }, // `st.fits`: the model the graphics card runs instead
    // `st.downloadError` stops the download at 40 % (no internet); `st.downloadSteps`: its numbers; `st.downloadHold`: it stands at that
    // one until the test takes it away; `st.noSize`: the server did not say how big the file is.
    download_model: async ({ modelName }) => {
      for (const percent of st.downloadSteps || [10, 40, 75, 100]) {
        if (st.downloadError && percent > 40) throw st.downloadError;
        emit("download-progress", { downloaded: percent, total: st.noSize ? 0 : 100, percent: st.noSize ? 0 : percent });
        do await new Promise((r) => setTimeout(r, 100)); while (st.downloadHold === percent);
      }
      const m = models.find((x) => x.name === modelName);
      m.downloaded = true;
      if (models.some((x) => x.loaded)) return;
      await tryCard();
      m.loaded = true;
    },
    set_language: () => null, get_language: () => null,
    // With no JSON, today's set at launch (setsource::today_app): the songs the test seeded under the
    // test-only localStorage key "__mock.today" (it must be there before the page loads), none when a set is loaded.
    load_setlist: async ({ setlistJson }) => {
      if (setlistJson && st.loadMs) await new Promise((r) => setTimeout(r, st.loadMs)); // the slides app is slow to give its songs
      if (setlistJson && st.loadError) throw st.loadError;
      const today = setlistJson === undefined ? (st.songs ? [] : JSON.parse(localStorage.getItem("__mock.today") || "[]")) : null;
      if (today && !today.length) return today;
      const next = today || JSON.parse(setlistJson).setlist, flat = (songs) => (songs || []).flatMap((s) => s.slides.map((x, i) => JSON.stringify([s.title, i, x.text])));
      // While a session runs a load that is accepted is Manual first, then the place is kept if the slide is in the new set.
      if (st.running && st.following !== 2) window.__mock.follow(3, 2);
      const at = st.running && st.current !== null ? flat(next).indexOf(flat(st.songs)[st.current]) : -1;
      st.songs = next; st.current = at < 0 ? null : at; st.machine = null; st.isBlank = false; return st.songs;
    },
    // A song file: its slides are the parts with an empty line between them, as the importers cut a .txt.
    parse_song_text: ({ content, fallbackTitle }) => ({ title: fallbackTitle, slides: content.split("\n\n").map((text, id) => ({ id, text })) }),
    // A document of a slides app: only the ProPresenter reader is played, with one slide; every other one refuses the file.
    parse_song_bytes: ({ format, fallbackTitle }) => { if (format !== "pro7") throw "placeholder: not readable"; return { title: fallbackTitle, slides: [{ id: 0, text: "from ProPresenter" }] }; },
    // A slide's words put right by hand: in the backend's set, as `setsource::edit_app` does it; `st.editFails`: a refusal.
    update_slide_text: ({ globalIndex, text }) => {
      if (st.editFails) throw "No setlist loaded";
      st.songs.flatMap((s) => s.slides)[globalIndex].text = text;
    },
    // Hymnary: every search finds the hymns of `st.hymns` (made-up ones), each with its words on a fetch; `st.fetchMs`: a slow answer.
    hymnary_search: () => (st.hymns || []).map(({ title }) => ({ slug: title, title, author: "", year: "" })),
    hymnary_fetch: async ({ slug }) => { const h = st.hymns.find((x) => x.title === slug); if (st.fetchMs) await new Promise((r) => setTimeout(r, st.fetchMs)); return JSON.parse(JSON.stringify(h)); },
    // Planning Center (the saved pair): placeholder answers only, never a network call.
    pco_verify: ({ appId, secret }) => { st.pco = { appId, secret }; return "Placeholder account"; },
    // `st.plans`: the plans of the account's one kind of service, as the backend hands them over; `st.planSongs`: the songs in any of them; `st.planWordless`: the titles in it without words.
    pco_list_service_types: () => (st.plans ? [{ id: "1", name: "Placeholder service" }] : []),
    pco_list_plans: () => st.plans,
    pco_import_plan: () => JSON.parse(JSON.stringify({ songs: st.planSongs, left_out: st.planWordless || [] })),
    // As the backend answers: following refuses (FOLLOWING_MSG); Manual re-arms in place on the session's own
    // mic (op 4, no new session); after a mic change in the session (`st.micChanged`, set by select_audio_device while a
    // session runs) the old session ends, its loop's tail emits `listening-stopped` (before the start returns, or after
    // it with `st.handbackStop = "after"`), and a new session begins. `st.startError` scripts a refusal; a
    // STOP or an Off since the start began refuses it, as the backend's note of the press does ("STOP came first").
    start_listening: async () => {
      const noted = st.stops || 0, offs = st.offs;
      await new Promise((r) => setTimeout(r, st.startDelay));
      if (st.startError) throw st.startError;
      if (!st.songs) throw "No setlist loaded. Load a setlist first.";
      if (!models.some((m) => m.loaded)) throw "No Whisper model loaded. Download one from the Models tab first.";
      if (st.running && (st.following || 0) !== 2) throw "I'm already following.";
      const stopped = (st.stops || 0) !== noted || st.offs !== offs || (st.running && (st.stops || 0) !== (st.checkedStops || 0));
      if (stopped) throw "You pressed “STOP”, so I didn't start. When you want me, press “Let voxxa change slides”.";
      const handback = st.running && st.micChanged;
      if ((!st.running || handback) && st.device && !st.devices.includes(st.device)) throw "I can't find the microphone you chose. Check its cable to this PC, then try again.";
      window.__mock.follow(4, 2); // the counted op 4 (the operator trace 4), as start_listening_with_state does
      if (st.running && !handback) return; // the re-arm in place
      if (handback) {
        const stopped = () => { st.stoppedAt = Date.now(); emit("listening-stopped", { disconnected: false }); };
        st.running = false;
        if (st.handbackStop === "after") setTimeout(stopped, 50); else { stopped(); await new Promise((r) => setTimeout(r, 50)); }
      }
      st.running = true; st.micChanged = false; st.machine = "listening"; st.isBlank = true; st.hears = st.device || "Default";
      // The new session's probe sends the flags' session clear before its first ask.
      if (st.clearLag) setTimeout(() => emit("session-started"), st.clearLag); else emit("session-started");
    },
    // One line of the console, numbers and verbs only; a real one is session/mod.rs's.
    log_console: () => null,
    stop_listening: () => { st.offs = (st.offs || 0) + 1; if (st.stopError) throw st.stopError; st.micChanged = false; if (st.running) { st.running = false; setTimeout(() => emit("listening-stopped", { disconnected: false }), 20); } },
    get_smart_config: () => ({ silence_to_blank_secs: 3, unrecognized_speech_to_blank_secs: 5, song_confidence_floor: 0.6, min_song_dwell_secs: 8, slide_advance_debounce_ms: 700 }),
    set_smart_config: () => null,
    get_network_stats: () => ({ outbound_requests: 0 }),
    get_http_api_status: () => ({ running: false, port: 7575 }),
    generate_diagnostic_report: () => ({ note: "mock report" }),
    // Make a help file. The mock writes nothing and opens nothing: it records the
    // calls; `st.help` scripts the files, the delays and a refused save.
    help_bundle_preview: async ({ storage }) => {
      await new Promise((r) => setTimeout(r, st.help.previewDelay));
      st.help.storage = storage;
      st.help.pending = [["diagnostic-report.json", '{\n  "voxxa_version": "0.1.0"\n}'], ["operator-settings.json", '{\n  "voxxa.language": "en"\n}'],
        ...(st.help.words === null ? [] : [["words-last-2-minutes.txt", st.help.words]])];
      return st.help.pending;
    },
    write_help_bundle: async ({ includeWords }) => {
      await new Promise((r) => setTimeout(r, st.help.writeDelay));
      if (st.help.writeError) throw st.help.writeError;
      if (!st.help.pending) throw "Press “Make a help file” again";
      st.help.written.push(st.help.pending.filter((f) => includeWords || f[0] !== "words-last-2-minutes.txt").map((f) => f[0]));
      st.help.pending = null;
      return "C:\\Users\\booth\\Desktop\\voxxa-help-20261119-101500.zip";
    },
    open_help_email: () => { st.help.opened += 1; if (st.help.openError) throw st.help.openError; },
    open_runbook: ({ name }) => { st.runbooks.push(name); },
    // The result carries `can_start` as the backend's gate::allows reads the rows (Slides app 3 or 4; Songs 3,
    // 6, 7 or 9), unless the test scripts it, and never with an app saved that is not the connected one; `delay` keeps a check
    // running a while. The STOP count it began under is kept: a STOP in a session voids that Ready, so
    // start_listening then refuses.
    check_ready: async ({ device, profile, saved, songs }) => {
      st.checkedStops = st.stops || 0;
      await new Promise((r) => setTimeout(r, st.health.delay ?? 50));
      st.health.asked = { device, profile, saved, songs: (songs || []).length };
      if (st.health.error) throw st.health.error;
      const r = JSON.parse(JSON.stringify(st.health.result));
      if (r.can_start === undefined) r.can_start = ![3, 4].includes(r.rows[1][0]) && ![3, 6, 7, 9].includes(r.rows[2][0]);
      r.can_start &&= !saved || saved === "keystroke" || saved === st.presenter.kind;
      return r;
    },
    release_hotkeys: () => { st.health.released = (st.health.released || 0) + 1; },
    // A rehearsal: `st.rehearsal` is the number of the card whose rehearsal listens; the test sends the events itself.
    // `st.rehearsalError` scripts a refusal (`running`, `check`, `sound` or the sentence about the microphone), or a promise of one that comes late.
    // end_rehearsal is back at once and the last event comes a moment later (`st.endDelay` ms), as after the last pass; `st.unsaved`: a song could
    // not be saved.
    start_rehearsal: async ({ n }) => { if (st.rehearsalError) throw await st.rehearsalError; st.rehearsal = n; },
    end_rehearsal: () => {
      const n = st.rehearsal;
      st.rehearsal = null;
      if (n) setTimeout(() => emit("rehearsal", { n, end: 1, saved: !st.unsaved }), st.endDelay ?? 50);
    },
    // The set re-sliced from FreeShow's slides; the mock hands the loaded songs back, after `st.refreshDelay` ms.
    refresh_set_from_freeshow: async () => { if (st.refreshDelay) await new Promise((r) => setTimeout(r, st.refreshDelay)); st.refreshed = (st.refreshed || 0) + 1; if (st.refreshError) throw st.refreshError; if (!st.songs) throw "No setlist loaded"; return st.songs; },
    check_for_update: async () => { await new Promise((r) => setTimeout(r, st.update.delay)); if (st.update.error) throw st.update.error; return st.update.check; },
    install_update: async () => { await new Promise((r) => setTimeout(r, st.update.delay)); if (st.update.error) throw st.update.error; return st.update.install; },
    toggle_stage_display: () => false,
    // `st.stepError` scripts a refused Next/Prev (the WorshipTools guard's sentence, say). A step that went moves the
    // slide when a song is on screen and writes the operator trace 7 (Next) or 8 (Back one), as commands::manual_step does.
    step_manual: ({ delta }) => { if (st.stepError) throw st.stepError; if (st.current !== null && st.running) window.__mock.goto(Math.max(0, Math.min(total() - 1, st.current + delta))); window.__mock.hold(delta > 0 ? 7 : 8, 2); return null; },
    // The screen commands: STOP (Sent::follow's code 3; `follow` takes no argument) and the
    // Resume card's answer (the count moves by the answer, the trace 9 / 10 / 11 goes out; no key).
    follow: async () => { window.__mock.follow(3, 2); if (st.followDelay) await new Promise((r) => setTimeout(r, st.followDelay)); }, // `st.followDelay`: a late answer
    // Sent::resume: only while uncertain, only about the slide that is counted now and only by one slide; any other answer changes
    // nothing and writes no trace. After a key that the app answered too late (`st.lateKey`) only "Yes" ends the doubt; the other
    // two move the count by one line.
    confirm_position: ({ slide, delta }) => { if (!st.uncertain || slide !== (st.sent ?? st.current) || ![-1, 0, 1].includes(delta)) return; st.sent = slide + delta; st.uncertain = st.lateKey = !!st.lateKey && delta !== 0; window.__mock.hold(delta < 0 ? 10 : delta > 0 ? 11 : 9, 2); },
    blank_manual: () => { if (st.blankError) throw st.blankError; return null; }, // `st.blankError` scripts a refused Blank
    // With `st.askOnSongChange` (WorshipTools) the backend sends no key: it records the
    // song's first slide, tells the GUI (slide-advanced), then returns the amber ask.
    jump_to_song: ({ songIndex }) => {
      if (!st.askOnSongChange) return null;
      window.__mock.goto(st.songs.slice(0, songIndex).reduce((n, s) => n + s.slides.length, 0));
      throw `Put "${st.songs[songIndex].title}" live in Presenter.`;
    },
  };

  async function invoke(cmd, args = {}) {
    calls.push({ cmd, args });
    const h = handlers[cmd];
    if (!h) throw `mock: no handler for ${cmd}`;
    return h(args);
  }
  async function listen(event, fn) {
    (listeners[event] = listeners[event] || new Set()).add(fn);
    return () => listeners[event].delete(fn);
  }

  // What the backend would do, scripted by the test.
  window.__mock = {
    st, models, calls, emit,
    machine(state, isBlank) { st.machine = state; st.isBlank = isBlank; emit("machine-state", { state, is_blank: isBlank }); },
    // `moved` false: a place that is only noted, as the first song in an app that is moved step by step (send_on).
    goto(index, moved = true) {
      st.current = index; this.machine("singing", false);
      emit("slide-advanced", { slide_index: index, total_slides: total(), slide_text: "alpha bravo", next_slide_text: null, song_title: titleAt(index), moved });
    },
    micLost() { st.running = false; emit("listening-stopped", { disconnected: true }); },
    presenterError(msg) { emit("presenter-error", msg); },
    hear(rms, text) { emit("mic-level", { peak: rms * 2, rms }); if (text) emit("transcription", { text }); },
    // One operator trace line as the backend emits it (no key sends 1 or 2 any more).
    hold(code, source = 0) { emit("trace", { kind: "operator", t: Date.now(), kind_code: code, source }); },
    // Sent::follow as the backend keeps it: 3 STOP (counted), 4 re-arm, 2 the stale-hold clear; the
    // codes 0 and 1 hold nothing. The code applied goes out as the operator trace.
    follow(op, source = 0) {
      const f = st.following || 0;
      st.following = op === 3 ? 2 : op === 4 ? 0 : op === 2 && f === 1 ? 0 : f;
      st.stops = (st.stops || 0) + Number(op === 3);
      this.hold(op, source);
    },
    // The off-thread watchdog: its hold (action 1) or clear (0), numbers only.
    watchdog(action, reason_code = 3) { st.following = action ? 1 : st.following === 2 ? 2 : 0; emit("trace", { kind: "watchdog", t: Date.now(), reason_code, value: action ? 1800 : 10000, action }); },
  };
  // An event the page emits to the backend (gate-verdict), recorded in order.
  async function emitBack(event, payload) { (st.emitted = st.emitted || []).push({ event, payload }); }
  window.__TAURI__ = { core: { invoke }, event: { listen, emit: emitBack } };
})();
