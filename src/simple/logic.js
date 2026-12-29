// Pure Simple-mode logic: no DOM, no Tauri, so tests/gui runs it in Node.
import { gettingLine, HOLD, WATCHDOG } from "../health/logic.js";
import { GOT_IT } from "../run/logic.js";
import { SONGS } from "../songs.js";

// "ProPresenter 7.9+ (REST API)" -> "ProPresenter 7.9+".
const YOURS = "your slides app";
export const appName = (p) => ((p && p.display_name) || YOURS).replace(/\s*\(.*\)\s*$/, "");

// A saved app whose password voxxa does not keep (ProPresenter 7.0-7.8, OpenLP with a username): a reconnect without it
// fails every time, so the launch skips it and the console sends the operator to Settings.
export const needsSecret = (form) => /_ws$/.test(form.kind) || !!form.username;
// Can voxxa connect to the saved app by itself? Not when it needs a password, and the universal key profile is what it starts with.
export const canSeek = (form) => !!form && !!form.kind && !(form.kind === "keystroke" && (form.keystroke_profile || "universal") === "universal") && !needsSecret(form);

// The runbook a row links to: docs/runbooks/<name>.md, opened on GitHub by the backend.
export const RUNBOOKS = { mic: "no-audio-device", app: "presentation-app-not-reachable", model: "model-missing" };

// The WorshipTools guard and the song-change ask come back as the dispatch error,
// as do FreeShow's read-back hold and its other-song ask,
// and the ask for a song that voxxa cannot open by itself (presenters/mod.rs, open_song).
// They are the operator's next step, not a failure: shown amber, word for word.
export const AMBER_ASKS = /^(Bring WorshipTools Presenter to the front\.|Put ".*" live in Presenter\.|FreeShow shows a different slide\.|FreeShow shows another song: .*|In [^“]+, open “.*”( and click its first slide\. Then I'll go on|\. Then press “Let voxxa change slides”)\.)$/;
// Said while a person is in charge or voxxa is off: it does not go on by itself then.
export const inManual = (line) => line.replace(/ Then I'll go on\.$/, "");
// What voxxa itself says about a key, before it asked any slides app (hotkeys.rs): it stands nowhere else, so it is a notice on every page.
export const KEY_SAYS = /^(a hotkey is used|let go of )/;

// What the rows below ask. `s` is what the window polls (simple.js), with what the Run card knows (run/logic.js, initial).
const singing = (s) => s.state === "singing" || s.state === "inter_verse_silence";
const noSong = (s) => s.state === "blank_hold" || (singing(s) && s.isBlank);
// An app that only gets key presses: Next and Back one in voxxa's window do nothing there, so its lines name the pedal.
const byKeys = (s) => !!s.presenter && s.presenter.kind === "keystroke";
// The saved app's name (`s.app`), else the connected one's; key presses go to any app, so their driver's name helps nobody.
const named = (s) => s.app || (byKeys(s) ? YOURS : appName(s.presenter));
// Connected means: to the app last chosen. A failed reconnect leaves the key presses.
const gone = (s) => !s.presenter || !s.presenter.connected || (!!s.chosen && s.presenter.kind !== s.chosen);
const why = (s) => String(s.presenterError).trim(); // the app's own words: only an ask is shown, the others are for the log and Advanced mode (main.js, slideRefused)
// An app without a blank key.
const noClear = (s) => s.presenter?.capabilities?.can_blank === false && `I can't empty the screen in ${named(s)}, so the last slide stays up.`;
// The sentence starts with it.
const Named = (s) => named(s)[0].toUpperCase() + named(s).slice(1);
const held = (s) => (!s.watchdog ? 0 : s.holdReason in WATCHDOG ? s.holdReason : 5); // a hold with no reason of its own is the slow PC's

// It is not open, it does not let voxxa in, or it answered and refused voxxa's password: only the last is known for certain (`password`).
const GONE = (s) => ["red", "No slides app", s.password ? `${named(s)} won't take my password, so I can't change slides. Press “Advanced mode”, then “Settings”. Type it again and press “Connect”.` : `I can't reach ${named(s)}, so I can't change slides. Is it open?`, RUNBOOKS.app];

// One state, one voice: every state of the window in the order they speak, [id, does it hold, what it says]. The first that holds
// gives the light's colour, the big word, the line under it and the runbook, so the word and the line never speak of two states.
// The order: voxxa is not running; the person is in charge, before every line that says voxxa goes on by itself; the slides app's
// own trouble; the holds; the song. Of the holds "Just music" is the last: voxxa goes on by itself after it, and that would be
// wrong while the place is lost.
export const STATES = [
  ["mic-gone", (s) => s.micLost, () => ["red", "I've stopped", "I lost the sound, so you're in charge now. Tell your sound person, then press “Songs”.", RUNBOOKS.mic]],
  ["getting", (s) => !s.running && s.getting != null, (s) => ["grey", "One moment", gettingLine(s.getting, "")]],
  ["app-gone", (s) => !s.running && s.looked && gone(s), GONE], // while it is off voxxa looks for the app by itself (simple.js)
  ["off-nosongs", (s) => !s.running && !s.setlist, () => ["grey", "I'm off", SONGS.none]],
  ["x-nofile", (s) => !s.running && !s.model, () => ["grey", "I'm off", "I need one file first. Press “Advanced mode”, then “Set-up”, and do step 3.", RUNBOOKS.model]],
  ["off", (s) => !s.running, () => ["grey", "I'm off", "You're in charge of the slides. To turn me on, open “Songs”."]],
  ["you", (s) => s.following === 2, () => HOLD.stopped()],
  ["app-ask", (s) => AMBER_ASKS.test(why(s)), (s) => ["amber", "I'm waiting", why(s)]],
  ["app-no", (s) => s.presenterError, (s) => ["red", "Please take over", byKeys(s) ? `${Named(s)} didn't change the slide. Click the top of its window, then use your pedal.` : `${Named(s)} didn't change the slide. If it's open, use “Next” or “Back one”.`, RUNBOOKS.app]],
  ["app-gone", gone, GONE],
  ["hold", (s) => held(s) && held(s) !== 6, (s) => WATCHDOG[held(s)](null, byKeys(s))],
  ["unsure", (s) => s.uncertain || s.certainty === 1, (s) => ["amber", "Please take over", byKeys(s) ? "This slide may be wrong, so I've stopped. Use your pedal when it needs to change." : "This slide may be wrong, so I've stopped. Press “Next” or “Back one” when it needs to change."]],
  ["lost", (s) => s.certainty === 0, (s) => ["amber", "Please take over", byKeys(s) ? "I've lost my place, so I've stopped. Use your pedal." : "I've lost my place, so I've stopped. Use “Next” and “Back one”."]],
  ["music", held, (s) => WATCHDOG[6](s.isBlank ? null : s.song)], // an empty screen shows no slide to name
  // No voice heard yet (get_status's heard_voice), so the slide is held and nobody talks.
  ["wait-nosound", (s) => (singing(s) || s.state === "blank_hold") && s.heardVoice === false, () => ["amber", "No sound yet", "That's fine until they sing. If they're singing now, tell your sound person.", RUNBOOKS.mic]],
  // An app without a blank key leaves the screen as it is.
  ["x-noclear", (s) => noSong(s) && noClear(s), (s) => ["amber", "No song right now", noClear(s)]],
  ["x-empty", (s) => noSong(s) && singing(s), () => ["amber", "I'm waiting", "The big screen is empty. The words come back when they sing."]],
  ["talk", noSong, () => ["amber", "No song right now", "The big screen stays empty until I hear one of today's songs. That's normal."]],
  ["got-it", (s) => s.manual > 0, () => ["green", "I'm changing slides", GOT_IT]],
  // Only in FreeShow voxxa puts a song up itself.
  ["wait", (s) => !singing(s), (s) => ["amber", "I'm ready", s.presenter.kind === "free_show" ? "When they sing one of today's songs, I'll change the slides." : "Put the first song up. When they sing it, I'll change the slides."]],
  // The processor listens instead, and that is slower.
  ["card-gone", (s) => s.cardFailed, () => ["amber", "I'm changing slides", "My graphics card stopped, so I'm going on without it. Slides may change later as a result."]],
  // Green too: voxxa changes the slides of that song as well, and an amber light for every song of a church's first Sunday would teach
  // people to look past it. `unsure` comes from the last check (health.js).
  ["work-new", (s) => s.unsure, () => ["green", "I'm changing slides", "I don't know this song well yet, so keep an eye on the screen."]],
  ["work", () => true, ({ song }) => ["green", "I'm changing slides", !song ? "" : song.slides ? `${song.title}, slide ${song.slide} of ${song.slides}` : song.title]],
];
// The state that speaks: its id, then what it says.
export function stateOf(s) {
  const [id, , says] = STATES.find(([, holds]) => holds(s));
  return [id, ...says(s)];
}

// A refused change as a notice, [text, look], for where the light does not say it. “Next” and “Back one” are not there, so it names no button.
export const refusedNotice = (s) => (AMBER_ASKS.test(why(s)) ? [s.running && s.following !== 2 ? why(s) : inManual(why(s)), "info"] : [`${Named(s)} didn't change the slide. Is it open?`, "error"]);
// The same for a refused Blank, which the light never says: the slide that is up is not wrong.
export const blankNotice = (s) => (AMBER_ASKS.test(why(s)) ? refusedNotice(s) : [noClear(s) || `${Named(s)} didn't empty the screen. Is it open?`, "error"]);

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

// The 20-second test. Counts only: no heard text is kept. Green needs a slide
// change that went out to the app inside the window (`slide-advanced` with `moved`), not only words. An app that is
// moved step by step gets no key for the first song: voxxa only notes the place, and nothing changes on the screen.
export const SOUND_RMS = 0.01;
export function testVerdict(t) {
  if (!t.started) return [false, "The test didn't start. Read the message at the bottom of the window. Then press “Try again”."];
  if (t.lost) return [false, "I lost the microphone. Check the cable, then press “Try again”."];
  if (t.maxRms < SOUND_RMS) return [false, "I didn't hear anything. Turn the sound up and press “Try again”. Still nothing? Go back to step 1 and choose another name."];
  if (t.words < 1) return [false, "I heard sound but no words. Play it louder, or skip to the singing. Then press “Try again”."];
  if (!(t.advanced >= 1) && t.refused + t.noted > 0) return [false, "I knew the song, but the slide didn't change. Press “Try again”, then click on your slides app right away."];
  if (!(t.advanced >= 1)) return [false, "I heard words, but not one of today's songs. Play a song from today's list and press “Try again”."];
  return [true, "I heard the song. Is its slide on the big screen? Then you're ready. If not, press “Try again”."];
}

// The working mark: the paper disc after the big word bobs in row 10
// only while sound was heard in the last SOUND_WINDOW_MS and no song is caught, and never past MARK_MAX_MS of one
// wait (a wait never animates for more than 30 s without a result). Pure: simple.js passes the clock.
export const SOUND_WINDOW_MS = 2000;
export const MARK_MAX_MS = 30000;
export const markMoving = (now, lastSoundAt, listeningSince) => lastSoundAt !== null && lastSoundAt !== undefined && now - lastSoundAt <= SOUND_WINDOW_MS && now - listeningSince < MARK_MAX_MS;

// Advanced mode's badge and the console's state (the badgeWord, with Off for the
// not-running state): their own words, which the main window does not use. get_status's shape: Manual first, then Off, the aligner's two
// hold states, the watchdog's hold by reason (3 audio_gap and under: no signal; 4 and over: interpreting), Following, Listening.
export function badgeWord(s) {
  if (!s.is_running) return "Off";
  if (s.following === 2) return "Manual";
  if (s.machine_state === "blank_hold") return s.heard_voice === false ? "Holding (no signal)" : "Holding (interpreting signal)";
  if (s.machine_state === "inter_verse_silence") return "Holding (no signal)";
  if (s.following === 1) return (s.hold_reason || 0) < 4 ? "Holding (no signal)" : "Holding (interpreting signal)";
  return s.machine_state === "singing" ? "Following" : "Listening";
}
// The badge's look on #app: Off is the ready chip, Following and Listening the accent, every hold amber.
export function badgeClass(word) {
  if (word === "Off") return "ready";
  if (word === "Following" || word === "Listening") return "listening";
  return "hold";
}
