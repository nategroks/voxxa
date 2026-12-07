// Test-only Tauri backend for tests/gui/e2e.mjs (ADR-017 § 6). The e2e server injects it
// before the app's scripts; it is never part of the shipped bundle. Every command the GUI
// calls is scripted here, and window.__mock lets the test emit backend events.
// No microphone, no presenter, no network: placeholder data only.
(() => {
  const listeners = {};
  const calls = [];
  const models = [["Tiny", "75MB"], ["Base", "142MB"], ["Small", "466MB"]].map(([name, size]) => ({ name, display_name: `${name} (${size})`, downloaded: false, loaded: false }));
  const st = {
    running: false, songs: null, current: null, machine: null, isBlank: false,
    presenter: { kind: "keystroke", display_name: "Keystroke (any app)", connected: true },
    devices: ["Desk USB input", "Laptop microphone"], found: [], startError: null,
    startDelay: 300, // ms start_listening takes, like loading the model and opening the device
    clearLag: 0, // ms the probe's session-started (the flags' session clear) trails the start's return; 0: before it
    help: { words: "Words Voxxa heard in the last 2 minutes of session-20261119-1000.jsonl, in seconds from its start.\n\n60.0 s  alpha bravo charlie delta\n",
      previewDelay: 200, writeDelay: 200, writeError: null, openError: null, pending: null, written: [], opened: 0, storage: null },
    runbooks: [],
    // The health check (ADR-034 § 4): the page reads codes and numbers, never sentences; `error` makes
    // the command throw. Rows: Sound, Slides app, Songs, Practice, HOLD test, Log as [code, value, extra].
    health: { result: { rows: [[0, -12, 0], [0, 1, 0], [0, 5, 0], [0, 1, 0], [5, 0, 0], [0, 1, 0]], hidden: [["remote_session", 0, 0], ["pending_reboot", 0, 0], ["vram_mib", 0, null], ["canary_ms", 0, null], ["manifest", 0, 0]], today: { moves: 5, suggests: 0 }, health: 2, pass_p95: null, pass_slow_ms: 4000 }, error: null }, // V21: pass p95 and the slow threshold
    // Check for updates (ADR-020 § 1): scripted answers only, never a network call. `error` makes
    // the next check or install throw it; `delay` keeps the busy state visible for a moment.
    update: { check: { status: "up_to_date", current: "0.1.0" }, install: { status: "listening" }, error: null, delay: 200 },
  };
  // A CSP violation (ADR-020 § 4) goes to the console, where tests/gui/e2e.mjs counts it.
  document.addEventListener("securitypolicyviolation", (e) => console.error(`CSP violation: ${e.violatedDirective} ${e.blockedURI || "inline"}`));
  const emit = (event, payload) => { for (const fn of [...(listeners[event] || [])]) fn({ event, payload }); };
  const total = () => (st.songs ? st.songs.reduce((n, s) => n + s.slides.length, 0) : 0);
  const titleAt = (i) => { let n = 0; for (const s of st.songs || []) { n += s.slides.length; if (i < n) return s.title; } return null; };
  const presenterOf = (kind) => ({ keystroke: "Keystroke (any app)", pro_presenter7_rest: "ProPresenter 7.9+ (REST API)", free_show: "FreeShow", open_lp_v2: "OpenLP (Web Remote v2)" }[kind] || kind);

  const handlers = {
    get_status: () => ({
      is_running: st.running, model_loaded: models.some((m) => m.loaded), current_slide: st.current,
      total_slides: total(), song_title: st.current === null ? null : titleAt(st.current),
      machine_state: st.songs ? st.machine || "listening" : null, is_blank: st.songs ? st.isBlank : null,
      following: st.following || 0, position_uncertain: !!st.uncertain, // V14: Sent::following and ADR-025 § 2's flag
      sent_slide: st.sent ?? st.current, // Sent::global: `st.sent` scripts a count that trails the conductor's slide
      hold_reason: st.holdReason || 0, heard_voice: st.heardVoice !== false, // V21: the named hold and "heard anything yet"
    }),
    get_presenter_info: () => ({ ...st.presenter, capabilities: st.presenter.capabilities || {} }),
    list_presenters: () => ["keystroke", "pro_presenter7_rest", "free_show", "open_lp_v2"].map((kind) => ({ kind, display_name: presenterOf(kind) })),
    // The WorshipTools profile has no blank key (ADR-019 § 4), so it reports can_blank false. T-03 (Sent::may_reconnect):
    // refused while a session runs and voxxa follows (not in Manual), before anything connects.
    connect_presenter: ({ args }) => {
      if (st.running && (st.following || 0) < 2) throw "Stop following first, then connect.";
      return (st.presenter = { kind: args.kind, display_name: presenterOf(args.kind), connected: true,
        capabilities: args.keystroke_profile === "worship_tools_presenter" ? { can_blank: false, can_goto_slide: false, can_query_state: false } : {} }) && { ...st.presenter };
    },
    discover_presenters: async () => { await new Promise((r) => setTimeout(r, 300)); return st.found; },
    list_audio_devices: () => st.devices,
    select_audio_device: () => null,
    get_model_status: () => models.map((m) => ({ ...m })),
    load_model: ({ modelName }) => { const m = models.find((x) => x.name === modelName); if (!m || !m.downloaded) throw "model file missing"; models.forEach((x) => (x.loaded = x === m)); },
    download_model: async ({ modelName }) => {
      for (const percent of [10, 40, 75, 100]) { emit("download-progress", { downloaded: percent, total: 100, percent }); await new Promise((r) => setTimeout(r, 100)); }
      const m = models.find((x) => x.name === modelName);
      m.downloaded = true;
      if (!models.some((x) => x.loaded)) m.loaded = true;
    },
    set_language: () => null, get_language: () => null,
    // With no JSON, today's set at launch (V22, setsource::today_app): the songs the test seeded under the
    // test-only localStorage key "__mock.today" (it must be there before the page loads), none when a set is loaded.
    load_setlist: ({ setlistJson }) => {
      const today = setlistJson === undefined ? (st.songs ? [] : JSON.parse(localStorage.getItem("__mock.today") || "[]")) : null;
      if (today && !today.length) return today;
      st.songs = today || JSON.parse(setlistJson).setlist; st.current = null; st.machine = null; st.isBlank = false; return st.songs;
    },
    // Planning Center (V22's saved pair): placeholder answers only, never a network call.
    pco_verify: ({ appId, secret }) => { st.pco = { appId, secret }; return "Placeholder account"; },
    pco_list_service_types: () => [],
    start_listening: async () => {
      await new Promise((r) => setTimeout(r, st.startDelay));
      if (st.startError) throw st.startError;
      if (!st.songs) throw "No setlist loaded. Load a setlist first.";
      if (!models.some((m) => m.loaded)) throw "No Whisper model loaded. Download one from the Models tab first.";
      if (st.running) throw "Already running";
      st.running = true; st.machine = "listening"; st.isBlank = true;
      window.__mock.follow(4, 2); // Off then Songs re-arms (the operator trace 4), as start_listening_with_state does
      // T-03: the new session's probe sends the flags' session clear before its first ask.
      if (st.clearLag) setTimeout(() => emit("session-started"), st.clearLag); else emit("session-started");
    },
    stop_listening: () => { if (st.running) { st.running = false; setTimeout(() => emit("listening-stopped", { disconnected: false }), 20); } },
    get_smart_config: () => ({ silence_to_blank_secs: 3, unrecognized_speech_to_blank_secs: 5, song_confidence_floor: 0.6, min_song_dwell_secs: 8 }),
    set_smart_config: () => null,
    get_network_stats: () => ({ outbound_requests: 0 }),
    get_http_api_status: () => ({ running: false, port: 7575 }),
    generate_diagnostic_report: () => ({ note: "mock report" }),
    // Call for help (ADR-018). The mock writes nothing and opens nothing: it records the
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
      if (!st.help.pending) throw "Press Call for help again";
      st.help.written.push(st.help.pending.filter((f) => includeWords || f[0] !== "words-last-2-minutes.txt").map((f) => f[0]));
      st.help.pending = null;
      return "C:\\Users\\booth\\Desktop\\voxxa-help-20261119-101500.zip";
    },
    open_help_email: () => { st.help.opened += 1; if (st.help.openError) throw st.help.openError; },
    open_runbook: ({ name }) => { st.runbooks.push(name); },
    check_ready: async ({ device, profile, songs }) => { await new Promise((r) => setTimeout(r, 50)); st.health.asked = { device, profile, songs: (songs || []).length }; if (st.health.error) throw st.health.error; return JSON.parse(JSON.stringify(st.health.result)); },
    release_hotkeys: () => { st.health.released = (st.health.released || 0) + 1; },
    // ADR-038: the set re-sliced from FreeShow's slides; the mock hands the loaded songs back.
    refresh_set_from_freeshow: () => { st.refreshed = (st.refreshed || 0) + 1; if (!st.songs) throw "No setlist loaded"; return st.songs; },
    check_for_update: async () => { await new Promise((r) => setTimeout(r, st.update.delay)); if (st.update.error) throw st.update.error; return st.update.check; },
    install_update: async () => { await new Promise((r) => setTimeout(r, st.update.delay)); if (st.update.error) throw st.update.error; return st.update.install; },
    toggle_stage_display: () => false,
    // `st.stepError` scripts a refused Next/Prev (the WorshipTools guard's sentence, say). A step that went moves the
    // slide when a song is on screen and writes the operator trace 7 (Next) or 8 (Back one), as commands::manual_step does.
    step_manual: ({ delta }) => { if (st.stepError) throw st.stepError; if (st.current !== null && st.running) window.__mock.goto(Math.max(0, Math.min(total() - 1, st.current + delta))); window.__mock.hold(delta > 0 ? 7 : 8, 2); return null; },
    // V14's screen commands: HOLD / STOP FOLLOWING (Sent::follow's codes; 0 toggles HOLD) and the Resume card's answer
    // (the count moves by the answer, the flag clears, the trace 9 / 10 / 11 goes out; no key).
    follow: ({ stop }) => window.__mock.follow(stop ? 3 : 0, 2),
    // Sent::resume: only while uncertain and only by one slide; a late answer changes nothing and writes no trace.
    confirm_position: ({ delta }) => { if (!st.uncertain || ![-1, 0, 1].includes(delta)) return; st.sent = (st.sent ?? st.current) + delta; st.uncertain = false; window.__mock.hold(delta < 0 ? 10 : delta > 0 ? 11 : 9, 2); },
    blank_manual: () => null,
    // With `st.askOnSongChange` (WorshipTools, ADR-019 § 3) the backend sends no key: it records the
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
    goto(index) {
      st.current = index; this.machine("singing", false);
      emit("slide-advanced", { slide_index: index, total_slides: total(), slide_text: "alpha bravo", next_slide_text: null, song_title: titleAt(index) });
    },
    micLost() { st.running = false; emit("listening-stopped", { disconnected: true }); },
    presenterError(msg) { emit("presenter-error", msg); },
    hear(rms, text) { emit("mic-level", { peak: rms * 2, rms }); if (text) emit("transcription", { text }); },
    // A real F15 or /pause as the backend reports it: the operator trace 1 (HOLD on) then 2 (HOLD off).
    hold(code, source = 0) { emit("trace", { kind: "operator", t: Date.now(), kind_code: code, source }); },
    // Sent::follow as the backend keeps it: 0 toggles HOLD, 1 on, 2 off (a Resume never releases a stop), 3 STOP
    // FOLLOWING, 4 re-arm; the code applied goes out as the operator trace.
    follow(op, source = 0) {
      const f = st.following || 0, code = op === 0 ? (f === 1 ? 2 : 1) : op;
      st.following = code === 1 ? 1 : code === 2 ? (f === 2 ? 2 : 0) : code === 3 ? 2 : code === 4 ? 0 : f;
      this.hold(code, source);
    },
    // The off-thread watchdog (ADR-034 § 3): its hold (action 1) or clear (0), numbers only.
    watchdog(action, reason_code = 3) { st.following = action ? 1 : st.following === 2 ? 2 : 0; emit("trace", { kind: "watchdog", t: Date.now(), reason_code, value: action ? 1800 : 10000, action }); },
  };
  window.__TAURI__ = { core: { invoke }, event: { listen } };
})();
