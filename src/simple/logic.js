// Pure Simple-mode logic (ADR-017): no DOM, no Tauri, so tests/gui runs it in Node.

// "ProPresenter 7.9+ (REST API)" -> "ProPresenter 7.9+".
export const appName = (p) => ((p && p.display_name) || "Your presentation app").replace(/\s*\(.*\)\s*$/, "");

// The runbook a row links to (ADR-018 § 7): docs/runbooks/<name>.md, opened on GitHub by the backend.
export const RUNBOOKS = { mic: "no-audio-device", app: "presentation-app-not-reachable", model: "model-missing" };

// ADR-019 §§ 2-3: the WorshipTools guard and the song-change ask come back as the dispatch error,
// as do FreeShow's read-back hold and its other-song ask (ADR-032 Decision 7; V3e ticket 2).
// They are the operator's next step, not a failure: shown amber, word for word.
export const AMBER_ASKS = /^(Bring WorshipTools Presenter to the front\.|Put ".*" live in Presenter\.|FreeShow shows a different slide\.|FreeShow shows another song: .*)$/;
// A profile without a blank key (ADR-019 § 4) leaves the screen as it is, so the blank rows say so.
const noBlank = (s) => `Voxxa can't clear ${s.profile === "worship_tools_presenter" ? "WorshipTools Presenter" : appName(s.presenter)}'s screen, so the slide stays up.`;

// The status light: ADR-017 § 2, first matching row wins: [colour, sentence, runbook (rows 1, 3, 5, 6)].
export function statusLight(s) {
  const following = s.state === "singing" || s.state === "inter_verse_silence";
  const canBlank = !(s.presenter && s.presenter.capabilities && s.presenter.capabilities.can_blank === false);
  if (s.micLost) return ["red", "Can't hear the mic. Check the cable, then choose Songs again.", RUNBOOKS.mic];
  if (!s.running && !s.setlist) return ["grey", "Off. Load this week's songs in Advanced first."];
  if (!s.running && !s.model) return ["grey", "Off. Download the voice model in Advanced first.", RUNBOOKS.model];
  if (!s.running) return ["grey", "Off. Choose Songs to start following."];
  if (s.presenterError) {
    const why = typeof s.presenterError === "string" && s.presenterError.trim();
    if (why && AMBER_ASKS.test(why)) return ["amber", why];
    return ["red", why ? `${appName(s.presenter)} didn't take the last slide change: ${why.replace(/\.?$/, ".")}` : `${appName(s.presenter)} didn't take the last slide change. Check that it is open.`, RUNBOOKS.app];
  }
  // Connected, and to the app last chosen: a failed reconnect leaves the keystroke default.
  const chosenOk = !s.chosen || (!!s.presenter && s.presenter.kind === s.chosen);
  if (!s.presenter || !s.presenter.connected || !chosenOk) return ["red", `${appName(chosenOk ? s.presenter : null)} not found. Voxxa can't change slides.`, RUNBOOKS.app];
  // V21, T-06 (FD-28): before any voice is heard (heardVoice false, from get_status), every following state says so
  // plainly, with the mic runbook: the slide is held, not "talking" or "following".
  if ((following || s.state === "blank_hold") && s.heardVoice === false) return ["amber", "No audio source detected yet.", RUNBOOKS.mic];
  if (s.state === "blank_hold") return ["amber", `Hearing talking, not a song. ${canBlank ? "The screen stays blank." : noBlank(s)}`];
  if (following && s.isBlank) return ["amber", canBlank ? "The screen is blank. It comes back when the song does." : noBlank(s)];
  if (following && s.song && s.song.slides) return ["green", `Following ${s.song.title}, slide ${s.song.slide} of ${s.song.slides}.`];
  if (following) return ["green", "Following the song."];
  return ["amber", "Listening. Waiting for a song from the list."];
}

// Global slide index -> position inside its song (1-based), or null.
export function songPosition(songs, index, fallbackTitle) {
  if (index === null || index === undefined || index < 0) return null;
  let start = 0;
  for (let i = 0; i < (songs || []).length; i++) {
    const n = songs[i].slides.length;
    if (index < start + n) {
      return { song: i + 1, songs: songs.length, title: songs[i].title || fallbackTitle || `Song ${i + 1}`, slide: index - start + 1, slides: n };
    }
    start += n;
  }
  return fallbackTitle ? { song: 0, songs: 0, title: fallbackTitle, slide: 0, slides: 0 } : null;
}

// The 20-second test (ADR-017 § 4). Counts only: no heard text is kept. Green needs a slide
// change that reached the presenter inside the window (`slide-advanced`), not only words.
export const SOUND_RMS = 0.01;
export function testVerdict(t) {
  if (!t.started) return [false, "Listening didn't start. Read the message at the bottom of the window, then try again."];
  if (t.lost) return [false, "The microphone stopped. Check the cable and try again."];
  if (t.maxRms < SOUND_RMS) return [false, "I couldn't hear anything. Check the microphone (step 1) and its volume."];
  if (t.words < 1) return [false, "I hear sound but no words. Move the mic closer to the speakers or turn it up."];
  if (!(t.advanced >= 1) && t.refused > 0) return [false, "Voxxa recognised the song, but your presentation app didn't take the slide. Click into your presentation app right after you start (and check that it is open), then try again."];
  if (!(t.advanced >= 1)) return [false, "I hear words but didn't recognise a song from the list. Play a song that is loaded."];
  return [true, "Voxxa followed the song and changed the slide. You're ready."];
}
