// The set-up guide's sentences and its decisions. No DOM and no Tauri.

// What the set-up guide (firstrun.js) says, in one place.
export const SAYS = {
  getting: "I'm getting my file. This can take a few minutes.",
  micPick: "Choose your sound board in this list. Not sure which one it is? Ask your sound person. No sound board? Choose a microphone.",
  micNone: "I can't find a sound board or microphone. Ask your sound person to plug one into this PC. Then press “Search again”.",
  appPick: "I can't find your slides app. Open it and press “Search again”, or choose it here.",
  found: (app) => `I found ${app}, your slides app. During the service, keep its window in front. I only work while it's there.`,
  keys: (app) => `I'll press ${app}'s keys for you. Keep it in front all service.`,
  arrows: "I'll press the arrow keys for you. Keep your slides app in front all service.",
  closed: (app) => `I still can't find ${app}. Open it, then press “Search again”.`,
  notFound: (app) => `${SAYS.closed(app)} Until then I'll press its keys, so keep it in front.`,
  fsPassword: "I need FreeShow's own password. In FreeShow, open “Settings”, then “Connections”. Type the password here and press “Connect”.",
  fsNone: "FreeShow needs a password before I can change its slides. In FreeShow, open “Settings”, then “Connections”, and make one up. Then press “Search again”.",
  fsWrong: "That password didn't work. Check it in FreeShow and type it again.",
  model: "I need one file so I can understand singing and teaching. Press “Download”. You only do this once.",
  download: "The download didn't finish. Check the internet, then press “Download” again.",
  noLoad: "I couldn't open the file. Press “Use it” again. If that doesn't help, tell the person who looks after this PC.",
  noRoom: "This PC may be full, so I couldn't save the file. Make some room, then press “Download” again.",
  test: "This moves your real slides, so do it when nobody is watching. Play one of today's songs out loud. When the singing starts, press this button, then “Let voxxa change slides”.",
};

// The step about the graphics card, by what the backend found: the sentence; whether the card's `name` and the two bars of `speed` stand
// under it; what stands under those (`more`); and whether there are the buttons "Get the driver" and "Check again".
export const CARD = {
  works: { says: "Your graphics card works. I'll use it, so I can keep up with the singers.", name: true },
  driver: {
    says: "This PC has a graphics card, but I can't use it yet. It probably needs a new driver. Press “Get the driver”, install it and restart this PC. Then open me again.",
    name: true, speed: true, more: "Still not working after that? Then the card is too old for me.", driver: true, again: true,
  },
  none: {
    says: "I run much better with a graphics card, and this PC doesn't have one I can use. I still work without it, but slides will change late.",
    speed: true, more: "Thinking of getting one? I was tested on an NVIDIA GeForce GTX 960 with 2 GB. Ask the person who looks after your PCs.",
  },
  slow: { says: "This PC's graphics card is too slow for me. I still work without it, but slides will change late.", name: true, speed: true },
  busy: { says: "I couldn't finish the check. Close your other programs, then press “Check again”.", again: true },
};
export const cardLooking = (ms) => ms < 10000 ? "I run much better with a graphics card. Let me see if this PC has one I can use." : "Checking graphics drivers... This takes about 30 seconds, only once.";

// The input that stands chosen when step 1 opens; null: the person has to choose. A saved "" was the Default nobody had chosen.
export function inputChoice(devices, saved) {
  if (devices.length === 1) return devices[0];
  return saved && devices.includes(saved) ? saved : null;
}

// Step 2 with no app found lists Advanced's own key profiles, [value, name]: any other app stands last, named for what it is.
export const appChoices = (profiles) => [...profiles.filter(([value]) => value !== "universal"), ["universal", "Another app (arrow keys)"]];

// The profiles of apps that voxxa can also talk to: chosen from the list, the app was only closed, or its network is off.
const TALKS = ["pro_presenter", "open_lp", "free_show"];
export const appLine = (value, name) => value === "universal" ? SAYS.arrows : TALKS.includes(value) ? SAYS.notFound(name) : SAYS.keys(name);

// The profile of the app that is saved, however voxxa reaches it; null: none is, or it has no profile.
export function savedApp(form) {
  if (form?.kind === "keystroke") return form.keystroke_profile || "universal";
  return TALKS.find((value) => form?.kind?.startsWith(value)) ?? null;
}

// What step 2 says over the list when its search, on this PC, found nothing: the saved app by name if it is one the search
// looks for. OpenSong has no key profile, so it is not in the list; Presenter only gets keys, and none while it is closed.
export function nothingFound(form, apps) {
  if (form?.host && form.host !== "localhost" && !form.host.startsWith("127.")) return SAYS.appPick;
  if (form?.kind === "open_song") return SAYS.closed("OpenSong");
  const value = savedApp(form), name = apps.find(([v]) => v === value)?.[1];
  if (value === "worship_tools_presenter" || (TALKS.includes(value) && form.kind !== "keystroke")) return SAYS.closed(name);
  return TALKS.includes(value) ? SAYS.notFound(name) : SAYS.appPick;
}

// Why a download failed, in the backend's words (transcription/mod.rs): the file could not be written, or it did not arrive.
const NOT_WRITTEN = ["Failed to create model directory", "Failed to create model file", "Failed to write chunk", "Failed to finish the model file"];
export const downloadFailed = (err) => NOT_WRITTEN.some((why) => err.startsWith(why)) ? SAYS.noRoom : SAYS.download;

// connect_presenter's refusal while voxxa follows (Sent::may_reconnect), word for word.
export const FOLLOWING_REFUSAL = "Stop following first, then connect.";
// An app that did not connect: the person gets what to do, and the reason is in the log (presenters/mod.rs, logged). What voxxa itself
// refuses is not the app's fault, so it is said as it is. The search names an app with its address ("FreeShow on …"): that part goes.
export const noConnect = (app, err, press) => (String(err) === FOLLOWING_REFUSAL ? FOLLOWING_REFUSAL : `I couldn't connect to ${app.split(" on ")[0]}. Check that it's open, then press ${press}.`);

// FreeShow's refusal, in the driver's words (presenters/mod.rs AuthRequired, freeshow.rs NO_PASSWORD): what to say, and
// whether the password field stays. `typed`: the person's own password was refused, not a first try.
export const WRONG_PASSWORD = "authentication required";
export function freeShowRefusal(err, typed) {
  if (err === WRONG_PASSWORD) return [typed ? SAYS.fsWrong : SAYS.fsPassword, true];
  if (err.startsWith("FreeShow's API has no password.")) return [SAYS.fsNone, false];
  return [noConnect("FreeShow", err, typed ? "“Connect”" : "“Search again”"), typed];
}

// Did the app answer, and want a password that voxxa does not have? Then trying again helps nobody.
export const wantsPassword = (err) => err === WRONG_PASSWORD || err.startsWith("FreeShow's API has no password.");

// The password saved with FreeShow's form, for that same FreeShow only.
export function savedPassword(form, svc) {
  const at = (s) => [s.kind, s.host === "localhost" ? "127.0.0.1" : s.host, Number(s.port)].join();
  return form && form.password && at(form) === at(svc) ? form.password : undefined;
}
