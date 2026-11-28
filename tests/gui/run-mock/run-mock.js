// tests/gui/run-mock/run-mock.js: the Run-screen clickable mock (plan V10, Phase 3 design; round-3 block R16;
// FA-58, FA-60, FA-61, FA-62). Never shipped. It runs in the GUI test harness (tests/gui/e2e.mjs serves it with
// the app's CSP) or as a static page opened from disk; the backend is tests/gui/mock-tauri.js and every state
// comes from a scripted event, as V14's screen will read them (slide-advanced, get_presenter_info, and the
// numbers-only `trace` line of ADR-003 amendment 1 mirrored as a GUI event). Made-up words only: public-domain
// hymn titles, placeholder slide lines, no heard words. Lower-case "voxxa" (V16).
// The parts between @run-card-begin and @run-card-end are what V14 ports into src/run/ (the Run row, 350);
// @health-* is V13s's page (src/health/, row 450); @stage-* is V14's stage strip. The rest is the walkthrough
// harness (the step list) and the mock backend's stand-ins, and is not counted.
(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const mock = window.__mock;
  const $ = (id) => document.getElementById(id);
  const put = (el, t) => { if (el.textContent !== t) el.textContent = t; };

  // --- the made-up service: five public-domain hymn titles, placeholder words as slide lines ---
  const WORDS = "alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike november oscar papa quebec romeo sierra tango uniform victor whiskey xray yankee zulu".split(" ");
  const SONGS = [
    ["Amazing Grace", "V1 V1 V2 V2 V3 V3", true],
    ["It Is Well", "V1 V2 C C V3 V3 C C", true],
    ["Be Thou My Vision", "V1 V1 V2 V2 V3", false],
    ["Holy, Holy, Holy", "V1 V2 V3 V4", true],
    ["Abide with Me", "V1 V1 V2 V2 V3", true],
  ].map(([title, parts, rehearsed]) => ({ title, parts: parts.split(" "), rehearsed }));
  const line = (i) => `${WORDS[i % 26]} ${WORDS[(i * 7 + 3) % 26]} ${WORDS[(i * 11 + 5) % 26]}`;
  let n = 0;
  const setlist = { setlist: SONGS.map((s) => ({ title: s.title, slides: s.parts.map(() => ({ id: n, text: line(n++) })) })) };
  const TOTAL = n;
  const globalOf = (song, slide) => SONGS.slice(0, song - 1).reduce((t, s) => t + s.parts.length, 0) + slide - 1; // 1-based in, 0-based out

  // @run-card-begin: the states and sentences as one pure function beside statusLight (V14 task 1b)
  const BADGE = { moves: ["▶", "voxxa moves it"], suggests: ["?", "voxxa suggests"], you: ["✋", "You move it"] };
  const WHY = { 1: "heard the words", 2: "by pace (words unclear)", 3: "you pressed Next", 4: "you pressed Back" };
  const STRIP = { following: "▶ voxxa following", holding: "‖ voxxa holding", driving: "✋ You're driving" };
  // Global slide index -> position inside its song (1-based), as src/simple/logic.js songPosition does, plus the part label.
  function songPosition(songs, index) {
    let start = 0;
    for (let i = 0; i < songs.length; i++) {
      const m = songs[i].parts.length;
      if (index < start + m) return { song: i + 1, songs: songs.length, title: songs[i].title, slide: index - start + 1, slides: m, part: songs[i].parts[index - start], rehearsed: songs[i].rehearsed };
      start += m;
    }
    return null;
  }
  // s.certainty: 0 lost, 1 not sure, 2 sure. s.manual: windows left on the "You moved it" sentence (2 after a move).
  // The badge: a confirmed practice run with the follower on and a Tier A app -> moves; no confirmed run or any
  // Tier B app -> suggests; after STOP FOLLOWING or while position_uncertain -> You move it. A manual move does
  // not change it (FA-61 as answered). First matching row wins, as statusLight.
  function runState(s) {
    const p = s.pos, at = `slide ${p.slide} of ${p.slides}`;
    const badge = s.stopped || s.uncertain ? "you" : s.tier === "B" || !p.rehearsed ? "suggests" : "moves";
    const r = { badge, chip: { moves: "green", suggests: "amber", you: "grey" }[badge], strip: badge === "you" ? "driving" : "following", next: "?" };
    const hold = (sentence) => Object.assign(r, { light: "amber", sentence, strip: badge === "you" ? "driving" : "holding", chip: badge === "you" ? "grey" : "amber" });
    if (s.stopped) return Object.assign(r, { light: "red", sentence: "Stopped. You move every slide today. voxxa still listens and keeps its log." });
    if (s.watchdog) return hold(`voxxa is slow right now. Holding ${at}.`);
    if (s.holding) return hold(`Holding ${at}. Press HOLD again to let voxxa move.`);
    if (s.uncertain || s.certainty === 1) return hold(`Not sure. Holding ${at}.`);
    if (s.certainty === 0) return hold(`Lost the place. Holding ${at}.`);
    r.light = "green";
    if (p.rehearsed && badge === "moves") r.next = "likely";
    r.sentence = s.manual > 0 ? "You moved it. voxxa is following from here." : `Following ${p.title}, ${at}.`;
    return r;
  }
  const reasonLine = (s) => `Last move: ${WHY[s.why]}. ${(s.agoMs / 1000).toFixed(1)} s ago.`;

  // What the card knows, from existing signals and the trace events; nothing from the follower's internals.
  const s = { pos: null, global: 0, tier: "A", stopped: false, holding: false, watchdog: false, uncertain: false, certainty: 2, manual: 0, why: 1, agoMs: 300, shadow: false, firstLine: false }; // firstLine: FA-21
  function renderRun() {
    if (!s.pos) return;
    const r = runState(s), p = s.pos;
    $("s-light").className = `s-light ${r.light}`;
    put($("s-sentence"), r.sentence);
    put($("run-song"), `Song ${p.song} of ${p.songs} · ${p.title}`);
    $("run-badge").className = `run-badge chip-${r.chip}`;
    put($("run-badge-symbol"), BADGE[r.badge][0]);
    put($("run-badge-word"), BADGE[r.badge][1]);
    $("run-badge-note").hidden = p.rehearsed;
    put($("run-now-pos"), `${p.part} · slide ${p.slide} of ${p.slides}`);
    const np = p.slide < p.slides ? songPosition(SONGS, s.global + 1) : null;
    put($("run-next-pos"), r.next === "likely" && np ? `${np.part} · slide ${np.slide} of ${np.slides} · likely` : np ? "?" : "End of song");
    $("run-now-line").hidden = $("run-next-line").hidden = !s.firstLine;
    put($("run-now-line"), line(s.global));
    put($("run-next-line"), np ? line(s.global + 1) : "");
    put($("run-reason"), reasonLine(s));
    $("run-hold").setAttribute("aria-pressed", String(s.holding));
    $("run-stop").disabled = s.stopped;
    for (const el of $("run-card").children) el.hidden = el.id === "run-shadow" ? !s.shadow : s.shadow; // shadow (FA-52): one line, nothing else
    $("run-keys-note").hidden = s.shadow || s.tier !== "B";
    renderStrip(r);
  }
  listen("slide-advanced", (e) => { s.global = e.payload.slide_index; s.pos = songPosition(SONGS, s.global); renderRun(); });
  // The trace line of ADR-003 amendment 1 as the GUI sees it: numbers only. follow {why, certainty, ago_ms};
  // operator {action: 1 HOLD on, 2 HOLD off, 3 Next, 4 Back one, 5 STOP FOLLOWING, 6 confirm, 7 screen is behind, 8 screen is ahead};
  // watchdog {action: 1 hold, 0 clear}; verify {uncertain: 0 | 1}.
  listen("trace", (e) => {
    const t = e.payload;
    if (t.kind === "follow") { Object.assign(s, { why: t.why, certainty: t.certainty, agoMs: t.ago_ms }); if (s.manual > 0) s.manual -= 1; }
    if (t.kind === "operator" && t.action === 1) s.holding = true;
    if (t.kind === "operator" && t.action === 2) { s.holding = false; s.watchdog = false; }
    if (t.kind === "operator" && t.action >= 3 && t.action <= 4) Object.assign(s, { manual: 2, why: t.action, agoMs: 0, uncertain: false, certainty: 2 });
    if (t.kind === "operator" && t.action === 5) s.stopped = true;
    if (t.kind === "operator" && t.action >= 6) Object.assign(s, { uncertain: false, certainty: 2 });
    if (t.kind === "watchdog") s.watchdog = t.action === 1;
    if (t.kind === "verify") s.uncertain = t.uncertain === 1;
    renderRun();
  });
  // The presenter decides the tier (ADR-032): keys only is Tier B.
  const refresh = () => invoke("get_presenter_info").then((p) => { s.tier = p.kind === "keystroke" ? "B" : "A"; renderRun(); });
  // The live controls (44 px; F15 / F14 / F13 / F20; Space toggles HOLD only when voxxa's window is in front).
  $("run-hold").onclick = () => operator(s.holding ? 2 : 1);
  $("run-back").onclick = () => operator(4);
  $("run-next-btn").onclick = () => operator(3);
  $("run-stop").onclick = () => operator(5);
  document.addEventListener("keydown", (e) => {
    const a = { F15: s.holding ? 2 : 1, F14: 4, F13: 3, F20: 5, F19: 7, F18: 8 }[e.key];
    if (a) { e.preventDefault(); operator(a); }
    if (e.key === " " && e.target === document.body) { e.preventDefault(); operator(s.holding ? 2 : 1); }
  });
  // The keys-only Resume card, both forms, and the suggestion card: no default button, focus on nothing (S-14).
  const closeCards = () => { for (const id of ["resume-a", "resume-b", "suggest"]) $(id).hidden = true; };
  $("resume-a-ok").onclick = $("resume-b-yes").onclick = () => { closeCards(); operator(6); };
  $("resume-a-hold").onclick = $("suggest-no").onclick = closeCards;
  $("resume-a-behind").onclick = $("resume-b-behind").onclick = () => { closeCards(); operator(7); };
  $("resume-a-ahead").onclick = $("resume-b-ahead").onclick = () => { closeCards(); operator(8); };
  $("suggest-yes").onclick = () => { closeCards(); mock.goto(globalOf(s.pos.song + 1, 1)); };
  function showResume(form) {
    closeCards();
    $(form).hidden = false;
    put($("resume-a-m"), String(s.pos.slides));
    $("resume-a-n").value = "";
    put($("resume-b-line"), line(s.global));
    document.activeElement.blur();
  }
  function showSuggestion() {
    closeCards();
    const next = songPosition(SONGS, globalOf(s.pos.song + 1, 1));
    put($("suggest-q"), `Next: ${next.title} (song ${next.song} of ${next.songs}). voxxa suggests putting it live now.`);
    $("suggest").hidden = false;
    document.activeElement.blur();
  }
  // @run-card-end

  // @health-begin: six rows and one top line (44 § 2.2; ADR-034 § 4). A row's code picks its colour, symbol and
  // sentence, as `voxxad --check-ready` prints "code, number and colour" per item: 0 ok, 1-2 a note, 3-4 a problem,
  // 5 the row's other form (Songs: one not rehearsed; HOLD test: not pressed yet).
  const HEALTH = [
    ["Sound", { 0: ["green", "●", "Hearing the singers' mic. Level good, line clean."], 1: ["amber", "◐", "The mic is quiet. Ask the sound desk to turn up voxxa's feed."], 2: ["amber", "◐", "There is a hum on the line. voxxa may be late on soft starts."], 3: ["red", "✕", "Can't hear the mic. Check the cable, then press Check again."] }],
    ["Slides app", { 0: ["green", "●", "FreeShow is open and answering."], 1: ["amber", "◐", "Presenter is open. Keep it in front all service."], 3: ["red", "✕", "FreeShow is not answering. Open it, then press Check again."], 4: ["red", "✕", "Presenter runs as administrator; voxxa's keys can't reach it."] }],
    ["Songs", { 0: ["green", "●", "5 songs loaded for today."], 1: ["amber", "◐", "2 of 5 not rehearsed: voxxa suggests on them, you move them."], 2: ["amber", "◐", "This looks like last week's plan. Check the date in Advanced."], 3: ["red", "✕", "No songs loaded. Load today's plan in Advanced first."], 5: ["amber", "◐", "1 not rehearsed: voxxa suggests on it, you move."] }],
    ["Practice", { 0: ["green", "●", "Learned yesterday (Sat)."], 1: ["amber", "◐", "Learned 3 weeks ago. Words changed on 1 song: voxxa suggests on it."] }],
    ["HOLD test", { 0: ["green", "●", "HOLD works."], 1: ["amber", "◐", "HOLD not pressed yet. Press it once so we know it works."], 3: ["red", "✕", "HOLD did not arrive. Use the button on screen today and tell the tech lead."], 5: ["grey", "○", "Press HOLD once now."] }],
    ["Log", { 0: ["green", "●", "voxxa can write its log."], 3: ["red", "✕", "voxxa can't save its log (disk full?). It will still follow. Tell the tech lead."] }],
  ];
  const TOP = { green: "Ready for today", amber: "Ready, with a note", red: "Not ready" };
  const RANK = { green: 0, grey: 1, amber: 1, red: 2 };
  // The worst colour wins (a "not yet" row is a note); "Ready, with a note" may start; only a red Slides-app row blocks (FA-62).
  function healthState(codes) {
    const rows = codes.map((c, i) => HEALTH[i][1][c]);
    const worst = rows.reduce((w, r) => (RANK[r[0]] > RANK[w] ? r[0] : w), "green");
    const colour = worst === "grey" ? "amber" : worst;
    return { rows, colour, top: TOP[colour], canStart: rows[1][0] !== "red" };
  }
  const h = { codes: [0, 0, 0, 0, 0, 0], today: null, shadow: false };
  const todayLine = (t) => (t.suggests ? `Today: voxxa moves ${t.moves} songs, suggests ${t.suggests}.` : `Today: voxxa moves ${t.moves} songs.`);
  function renderHealth() {
    const r = healthState(h.codes);
    $("health-top").dataset.colour = r.colour;
    put($("health-top-line"), r.top);
    $("health-shadow").hidden = !h.shadow;
    const ul = $("health-rows");
    ul.replaceChildren(...r.rows.map(([colour, symbol, sentence], i) => {
      const li = document.createElement("li");
      const dot = document.createElement("span"), name = document.createElement("span"), text = document.createElement("span");
      dot.className = "health-dot"; dot.dataset.colour = colour; dot.textContent = symbol; dot.setAttribute("aria-label", { green: "ok", amber: "a note", red: "a problem", grey: "not yet" }[colour]);
      name.className = "health-name"; name.textContent = HEALTH[i][0];
      text.className = "health-text"; text.textContent = sentence;
      li.append(dot, name, text);
      return li;
    }));
    $("health-today").hidden = !h.today;
    put($("health-today"), h.today ? todayLine(h.today) : "");
    $("health-start").disabled = !r.canStart;
  }
  listen("health", (e) => { Object.assign(h, { codes: e.payload.codes, today: e.payload.today || null, shadow: !!e.payload.shadow }); renderHealth(); });
  $("health-start").onclick = () => { $("health").hidden = true; };
  $("health-again").onclick = () => mock.emit("health", { ...h });
  // @health-end

  // @stage-begin: the leader's strip, three states, colour + symbol + two words; no heard words (FA-60).
  function renderStrip(r) {
    $("stage-strip").dataset.state = r.strip;
    put($("stage-chip"), STRIP[r.strip]);
    put($("stage-pos"), `${s.pos.title} · ${s.pos.part} · ${s.pos.slide} of ${s.pos.slides}`);
  }
  // @stage-end

  // ---------------------------------------------------------------------------------------------------------
  // The mock backend's stand-ins: what voxxa's backend would do on an operator action (V13a routes and hotkeys,
  // V8-lite's confirm), scripted through tests/gui/mock-tauri.js so the card above only ever reads events.
  function operator(action) {
    if (!s.pos) return;
    if (action === 3 || action === 8) mock.goto(Math.min(TOTAL - 1, s.global + 1));
    if (action === 4 || action === 7) mock.goto(Math.max(0, s.global - 1));
    if (!$("health").hidden && (action === 1 || action === 2)) { h.codes[4] = 0; mock.emit("health", { ...h }); }
    mock.emit("trace", { kind: "operator", action, t: Date.now() });
  }
  const FREESHOW = { kind: "free_show", display_name: "FreeShow", connected: true };
  const PRESENTER = { kind: "keystroke", display_name: "Keystroke (any app)", connected: true, capabilities: { can_blank: false, can_goto_slide: false, can_query_state: false } };
  const follow = (why, certainty, agoMs) => mock.emit("trace", { kind: "follow", why, certainty, ago_ms: agoMs, t: Date.now() });
  // A scripted scene: the slide on screen, the follower's last word on it, the app.
  function scene({ song = 2, slide = 4, why = 1, certainty = 2, agoMs = 300, presenter = FREESHOW } = {}) {
    Object.assign(s, { stopped: false, holding: false, watchdog: false, uncertain: false, manual: 0, shadow: false });
    mock.st.presenter = presenter;
    closeCards();
    $("health").hidden = true;
    mock.goto(globalOf(song, slide));
    follow(why, certainty, agoMs);
  }
  const health = (codes, today, shadow) => { $("health").hidden = false; mock.emit("health", { codes, today, shadow }); };

  // ---------------------------------------------------------------------------------------------------------
  // The walkthrough: every state of plan V10 task 1, in order. `expect` lists the words the e2e smoke test must
  // see in the window (or on the strip) once the step is applied.
  const steps = [
    { group: "Run screen (44 § 2.1)" },
    { id: "following", title: "Following · ▶ voxxa moves it · NEXT likely", note: "The default: a rehearsed song on FreeShow (Tier A). The light and sentence are Simple mode's row 9, unchanged. NOW is firm, NEXT is provisional with the word \"likely\" because this song has a confirmed practice run. The reason line is the follower's `why`.",
      apply: () => scene(), expect: ["Following It Is Well, slide 4 of 8.", "▶", "voxxa moves it", "NOW", "C · slide 4 of 8", "NEXT", "V3 · slide 5 of 8 · likely", "Last move: heard the words. 0.3 s ago."] },
    { id: "pace", title: "A move by pace (words unclear)", note: "The second reason of the spec § 4.7 `why` table. Nothing else changes.",
      apply: () => scene({ slide: 5, why: 2, agoMs: 1200 }), expect: ["Following It Is Well, slide 5 of 8.", "Last move: by pace (words unclear). 1.2 s ago."] },
    { id: "not-sure", title: "Not sure (amber hold)", note: "44 F6: the amber sentence names what voxxa holds and asks nothing of the minder. The badge keeps its word but takes the amber chip; NEXT shows \"?\" with no label. No countdown, no percentage.",
      apply: () => scene({ slide: 5, certainty: 1 }), expect: ["Not sure. Holding slide 5 of 8.", "voxxa moves it"], nextIs: "?" },
    { id: "lost", title: "Lost (amber)", note: "The follower lost the place for more than 20 s while singing: the slide is kept, never blanked (spec § 6).",
      apply: () => scene({ slide: 5, certainty: 0 }), expect: ["Lost the place. Holding slide 5 of 8."], nextIs: "?" },
    { id: "back-one", title: "Back one (F14): a manual move re-anchors", note: "FA-61 as answered 2026-11-27: a manual Next or Back re-anchors the follower, which keeps going from the operator's slide. The badge stays \"voxxa moves it\" (live); the green sentence says so for two windows. Re-confirm FA-61 here.",
      apply: () => { scene({ slide: 5 }); operator(4); }, expect: ["You moved it. voxxa is following from here.", "voxxa moves it", "C · slide 4 of 8", "Last move: you pressed Back. 0.0 s ago."] },
    { id: "hold-on", title: "Pause = HOLD on (F15, or Space in voxxa's window)", note: "The plan's Pause is round 3's HOLD (V14): a toggle that pauses following while voxxa keeps listening and logging. The button shows pressed; the strip says holding. Re-confirm FA-58 (F15 HOLD, F20 STOP, F14 Back one; no Escape; Off only in the mode switch).",
      apply: () => { scene(); operator(1); }, expect: ["Holding slide 4 of 8. Press HOLD again to let voxxa move."], holdPressed: true },
    { id: "hold-off", title: "HOLD pressed again: following resumes", note: "The second press releases the hold; the sentence returns to row 9.",
      apply: () => { scene(); operator(1); operator(2); }, expect: ["Following It Is Well, slide 4 of 8."], holdPressed: false },
    { id: "watchdog", title: "Watchdog hold (voxxa is slow)", note: "ADR-034 § 2: the off-thread watchdog holds following when the decoder stalls; the words are V13s's, approved here.",
      apply: () => { scene(); mock.emit("trace", { kind: "watchdog", action: 1, reason_code: 3, t: Date.now() }); }, expect: ["voxxa is slow right now. Holding slide 4 of 8."] },
    { id: "suggests", title: "? voxxa suggests: a song without a confirmed practice run", note: "No confirmed practice run, so voxxa suggests and the minder moves (FA-47 tiers, ADR-023). NEXT shows \"?\", never \"likely\". The small note under the badge is spec § 6's sentence.",
      apply: () => scene({ song: 3, slide: 1 }), expect: ["Following Be Thou My Vision, slide 1 of 5.", "voxxa suggests", "Not rehearsed: voxxa may be a little late."], nextIs: "?" },
    { id: "suggestion-card", title: "The suggestion card between items", note: "ADR-024 § 5: suggestion cards show only between items; F16 accepts, F17 dismisses (ADR-024 § 6). The words are this lane's proposal for the founder.",
      apply: () => { scene({ song: 3, slide: 5 }); showSuggestion(); }, expect: ["Next: Holy, Holy, Holy (song 4 of 5). voxxa suggests putting it live now.", "Put it live", "Not now", "End of song"] },
    { id: "presenter", title: "Presenter (keys only, Tier B): voxxa suggests, pedal only", note: "On a keys-only app every song is suggest-only (FA-44 e) and a click in voxxa's window takes the keys away from Presenter (44 F4), so the card says so under the buttons. FA-17 is asked here: pedal or Stream Deck sending F13–F24 plus the HTTP API (a), keyboard F-keys after a conflict check (b), or both (c).",
      apply: () => scene({ presenter: PRESENTER }), expect: ["voxxa suggests", "Pedal or Stream Deck only while Presenter is in front; if you click here, click back into Presenter."], nextIs: "?" },
    { id: "uncertain", title: "A key failed part-way: position uncertain → You move it", note: "ADR-025 § 2 (built in V8-lite): a key sequence failed after one key went, so no automatic move until the operator confirms. V14 shows it as the amber hold with the badge \"You move it\"; the Resume card (next two steps) is the confirm.",
      apply: () => { scene({ presenter: PRESENTER }); mock.emit("trace", { kind: "verify", uncertain: 1, t: Date.now() }); }, expect: ["Not sure. Holding slide 4 of 8.", "You move it"] },
    { id: "resume-a", title: "Resume card, form A: \"slide __ of __\"", note: "Spec § 4.7 / S-14: the keys-only Resume card asks in the app's terms with no default button and nothing focused. The two small buttons are the off-by-one keys F18 / F19. On Tier A apps the card never appears: read-back answers it.",
      apply: () => { scene({ presenter: PRESENTER }); mock.emit("trace", { kind: "verify", uncertain: 1, t: Date.now() }); showResume("resume-a"); }, expect: ["Presenter shows slide", "of 8 (not counting its blank)?", "Resume here", "Keep holding", "Screen is behind", "Screen is ahead"], noFocus: true },
    { id: "resume-b", title: "Resume card, form B (FA-21 yes): \"Is the projector showing this line?\"", note: "44 F5: with FA-21 yes the card asks a yes / no with the first line of the slide voxxa thinks is up (made-up words here), three equal buttons, no default. FA-21 is asked here: show the first line of the current and next slide on Run (operator window only; amends ADR-017; ADR-011 allows operator previews).",
      apply: () => { scene({ presenter: PRESENTER }); mock.emit("trace", { kind: "verify", uncertain: 1, t: Date.now() }); setFirstLine(true); showResume("resume-b"); }, expect: ["Is the projector showing this line?", "Yes", "No, it is behind", "No, it is ahead"], noFocus: true },
    { id: "stop", title: "STOP FOLLOWING (F20): the post-stop state", note: "FA-58: no confirm; dispatch off for the rest of the service; listening and logging go on; the current slide is held; every badge turns \"You move it\"; recovery is Off, then Songs after a green check (ADR-034 § 2). Red light, white 20 px bold on the red button (44 F8).",
      apply: () => { scene(); operator(5); }, expect: ["Stopped. You move every slide today. voxxa still listens and keeps its log.", "You move it"] },
    { id: "shadow", title: "Shadow day: one line", note: "FA-52 as answered: in shadow mode voxxa shows one line, raises no card, sound or window, and sends nothing; the volunteer sees it only by opening voxxa.",
      apply: () => { scene(); s.shadow = true; renderRun(); }, expect: ["Following It Is Well, slide 4 of 8.", "Shadow today: voxxa listens and logs, moves nothing."], hidden: ["voxxa moves it", "HOLD", "NOW"] },
    { group: "Health check (44 § 2.2; FA-62)" },
    { id: "health-red", title: "Not ready: the red rows", note: "Every red sentence of § 2.2 but one. Only the red Slides-app row disables Start Songs (FA-62); a red Log or HOLD row would not. Practice is never red.",
      apply: () => health([3, 3, 3, 1, 3, 3], null), expect: ["Not ready", "Can't hear the mic. Check the cable, then press Check again.", "FreeShow is not answering. Open it, then press Check again.", "No songs loaded. Load today's plan in Advanced first.", "Learned 3 weeks ago. Words changed on 1 song: voxxa suggests on it.", "HOLD did not arrive. Use the button on screen today and tell the tech lead.", "voxxa can't save its log (disk full?). It will still follow. Tell the tech lead.", "Tell the tech lead if a line is red."], startDisabled: true },
    { id: "health-admin", title: "Not ready: Presenter runs as administrator", note: "The other red Slides-app sentence (the existing one, ADR-025 § 3). Everything else green, and Start Songs still disabled.",
      apply: () => health([0, 4, 0, 0, 0, 0], { moves: 4, suggests: 1 }), expect: ["Not ready", "Presenter runs as administrator; voxxa's keys can't reach it.", "Today: voxxa moves 4 songs, suggests 1."], startDisabled: true },
    { id: "health-notes-1", title: "Ready, with a note: quiet mic, Presenter, two unrehearsed", note: "Amber sentences, first set. \"Ready, with a note\" may start Songs.",
      apply: () => health([1, 1, 1, 1, 1, 0], { moves: 3, suggests: 2 }), expect: ["Ready, with a note", "The mic is quiet. Ask the sound desk to turn up voxxa's feed.", "Presenter is open. Keep it in front all service.", "2 of 5 not rehearsed: voxxa suggests on them, you move them.", "HOLD not pressed yet. Press it once so we know it works.", "voxxa can write its log.", "Today: voxxa moves 3 songs, suggests 2."], startDisabled: false },
    { id: "health-notes-2", title: "Ready, with a note: hum, last week's plan, HOLD not yet", note: "Amber sentences, second set, and the HOLD row before any press (the wireframe's ○ form).",
      apply: () => health([2, 0, 2, 0, 5, 0], { moves: 5, suggests: 0 }), expect: ["Ready, with a note", "There is a hum on the line. voxxa may be late on soft starts.", "FreeShow is open and answering.", "This looks like last week's plan. Check the date in Advanced.", "Learned yesterday (Sat).", "Press HOLD once now.", "Today: voxxa moves 5 songs."], startDisabled: false },
    { id: "health-one-note", title: "The wireframe page: one song not rehearsed, HOLD test pending", note: "44 § 2.2 as drawn. Press HOLD now (the button, F15 or Space): the HOLD row turns \"● HOLD works.\" and the page is re-read.",
      apply: () => health([0, 0, 5, 0, 5, 0], { moves: 4, suggests: 1 }), expect: ["Ready, with a note", "Hearing the singers' mic. Level good, line clean.", "1 not rehearsed: voxxa suggests on it, you move.", "Press HOLD once now.", "Today: voxxa moves 4 songs, suggests 1."], startDisabled: false },
    { id: "health-green", title: "Ready for today: the HOLD press arrived", note: "All six rows green; the top line in its green form.",
      apply: () => { health([0, 0, 0, 0, 5, 0], { moves: 5, suggests: 0 }); operator(1); operator(2); }, expect: ["Ready for today", "HOLD works.", "5 songs loaded for today.", "Today: voxxa moves 5 songs."], startDisabled: false },
    { id: "health-shadow", title: "Shadow day: the seventh line", note: "A shadow day shows the seventh line at the top of the page (44 § 2.2; FA-52).",
      apply: () => health([0, 0, 0, 0, 0, 0], { moves: 5, suggests: 0 }, true), expect: ["Shadow today: voxxa listens and logs, moves nothing.", "Ready for today"], startDisabled: false },
    { group: "Stage strip (44 § 2.4; FA-60)" },
    { id: "strip-following", title: "▶ voxxa following (green)", note: "The leader's strip: one state, colour + symbol + two words, the song, part and slide. No heard words (FA-60), no percentage, no animation beyond a 300 ms fade (none under reduced motion). Re-confirm FA-60 here.",
      apply: () => scene(), strip: "▶ voxxa following", expect: ["It Is Well · C · 4 of 8"] },
    { id: "strip-holding", title: "‖ voxxa holding (amber)", note: "Shown while voxxa holds: HOLD, Not sure, Lost, the watchdog.",
      apply: () => { scene(); operator(1); }, strip: "‖ voxxa holding", expect: [] },
    { id: "strip-driving", title: "✋ You're driving (grey)", note: "After STOP FOLLOWING, or while the position is uncertain. A manual move no longer shows it (FA-61 as answered: voxxa keeps following).",
      apply: () => { scene(); operator(5); }, strip: "✋ You're driving", expect: [] },
  ];
  const states = steps.filter((st) => st.id);
  let current = -1;
  function setFirstLine(on) { s.firstLine = on; $("rm-firstline").checked = on; renderRun(); }
  async function go(i) {
    const st = states[i];
    if (!st) return;
    current = i;
    setFirstLine(false);
    st.apply();
    await refresh();
    document.body.dataset.step = String(i);
    put($("rm-note"), `${i + 1}. ${st.title} — ${st.note}`);
    put($("rm-count"), `${i + 1} / ${states.length}`);
    $("rm-prev").disabled = i === 0;
    $("rm-next").disabled = i === states.length - 1;
    for (const li of $("rm-list").children) li.classList.toggle("current", li.dataset.index === String(i));
  }
  // The step list.
  let index = 0;
  for (const st of steps) {
    const li = document.createElement("li");
    if (st.group) { li.className = "rm-group"; li.textContent = st.group; }
    else { const b = document.createElement("button"); const i = index++; b.textContent = `${i + 1}. ${st.title}`; b.onclick = () => go(i); li.dataset.index = String(i); li.append(b); }
    $("rm-list").append(li);
  }
  $("rm-prev").onclick = () => go(current - 1);
  $("rm-next").onclick = () => go(current + 1);
  $("rm-firstline").onchange = (e) => { s.firstLine = e.target.checked; renderRun(); };
  // The mode switch, Call for help and Advanced are Simple mode's own and do nothing in the mock.
  for (const id of ["s-help", "s-advanced"]) $(id).onclick = () => put($("rm-note"), "Simple mode's own control: unchanged by V14, not part of this mock.");
  window.__runMock = { steps: states, go, state: s, health: h };

  // Load the made-up service into the mocked backend and start on the first state.
  (async () => {
    await invoke("load_setlist", { setlistJson: JSON.stringify(setlist) });
    mock.st.running = true;
    await go(0);
  })();
})();
