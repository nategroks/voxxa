// The rules src-tauri/tests/help_bundle.rs holds for the user docs, run with the GUI's tests: a page change breaks here first,
// also on a PC that builds no Rust.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const DOCS = fileURLToPath(new URL("../../docs/", import.meta.url));
const read = (name) => fs.readFileSync(path.join(DOCS, name), "utf8").replace(/\r\n/g, "\n");
const PLAYBOOKS = [...fs.readdirSync(path.join(DOCS, "playbooks")).map((n) => `playbooks/${n}`), "hardware.md"];

test("the quick-start fits one printed page and each volunteer card one screen, in lines of 100 characters", () => {
  const cards = ["sunday-morning", "during-the-service", "when-something-goes-wrong"].map((n) => [`playbooks/${n}.md`, 40]);
  for (const [page, most] of [["quick-start.md", 50], ...cards]) {
    const lines = read(page).trimEnd().split("\n");
    assert.ok(lines.length <= most, `${page}: ${lines.length} lines`);
    assert.deepEqual(lines.filter((l) => [...l].length > 100), [], page);
  }
});

test("every relative link in the user docs opens a file", () => {
  const pages = ["quick-start.md", "advanced-mode.md", "SETLIST_FORMATS.md", "framework-files.md", "releases/voxxad-cli-preview.md", ...PLAYBOOKS, ...fs.readdirSync(path.join(DOCS, "runbooks")).map((n) => `runbooks/${n}`)];
  const broken = pages.flatMap((page) => [...read(page).matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1])
    .filter((l) => !/^(http|#|mailto:)/.test(l) && !fs.existsSync(path.join(DOCS, path.dirname(page), l.split("#")[0]))).map((l) => `${page}: ${l}`));
  assert.deepEqual(broken, []);
});

test("every relative link in the README opens a file", () => {
  const links = [...read("../README.md").matchAll(/\]\(([^)]*)\)/g)].map((m) => m[1]).filter((l) => !/^(http|#|mailto:)/.test(l));
  assert.ok(links.length > 2, `${links.length} links`);
  assert.deepEqual(links.filter((l) => !fs.existsSync(path.join(DOCS, "..", l.split("#")[0]))), []);
});

// A click in voxxa's window takes the keyboard from an app that gets keys, and Next and
// Back one are refused until it has it again (`dispatch::refuse_if_focused`).
test("a page that has a person press the big button sends them back into an app that gets keys", () => {
  const pages = ["sunday-morning", "during-the-service", "when-something-goes-wrong", "before-the-first-sunday", "new-church-set-up-day"];
  assert.deepEqual(pages.filter((n) => !/click (back )?into (it|that app|your\s+presentation\s+app)/i.test(read(`playbooks/${n}.md`))), []);
});

// Only FreeShow's slide is read when voxxa takes over (`anchor_here`); for the others voxxa counts from its own last move.
const sentences = (page) => read(page).split(/\n\s*\n|\n(?=\s*(?:[-|]|\d+\.) ?)|(?<=[.!?])\s+/);
const goesOn = /\b(goes on|hands? back|picks? back up)\s+from\s+(the|that)\s+slide/i;
test("a page that says voxxa goes on from the slide says for which app, or by which buttons", () => {
  const pages = [...PLAYBOOKS, "INTEGRATIONS.md"];
  assert.deepEqual(pages.flatMap((page) => sentences(page).filter((s) => goesOn.test(s) && !/FreeShow|Back one/.test(s)).map((s) => `${page}: ${s}`)), []);
});

// WorshipTools Presenter only gets key presses, and voxxa counts them (`step_from` in presenters/mod.rs). After a click there its count
// is off, so the next key puts the wrong slide up: STOP and the slide before the click, on every page that speaks of one.
test("a page that has a person click a slide in WorshipTools Presenter says that voxxa cannot see it", () => {
  const pages = ["playbooks/during-the-service.md", "runbooks/presentation-app-not-reachable.md", "../kit/templates/minder-role-card.md"];
  const says = /(cannot|can't)\s+see\s+a\s+slide\s+that\s+you\s+click[\s\S]*?\*\*STOP\*\*\s+and\s+go\s+back\s+to\s+the\s+slide\s+that\s+was\s+up\s+before\s+it\.\s+Then\s+press\s+\*\*Let\s+voxxa\s+change\s+slides\*\*/;
  assert.deepEqual(pages.filter((page) => !says.test(read(page))), []);
  assert.deepEqual(pages.filter((page) => /follows\s+(on\s+)?from|voxxa\s+carries\s+on/i.test(read(page))), []);
});

// [page, what it says, the source it comes from, the line there]. When the source changes, read the page again.
const SAID = [
  ["playbooks/sunday-morning.md", /\*\*I don't know … well yet, so I may miss a slide\.\*\*[\s\S]*voxxa\s+moves\s+those\s+songs\s+too/, "src/health/logic.js", /songs`\} well yet, so I may miss a slide\./],
  // The card of a rehearsal that ended by itself stands until somebody presses Done, and covers the first page.
  ["playbooks/sunday-morning.md", /Does\s+a\s+card\s+about\s+a\s+rehearsal\s+cover\s+the\s+page\?\s+Press\s+\*\*Done\*\*/, "src/rehearsal/rehearsal.js", /if \(p\.end === 1 && p\.saved\) return closeCard\(\);/],
  ["playbooks/sunday-morning.md", /Leave\s+\*\*Start\s+rehearsal\*\*\s+alone,\s+unless\s+the\s+band\s+is\s+practicing\s+now\./, "src/health/logic.js", /Press “Start rehearsal” and have the singers sing/],
  ["playbooks/before-the-first-sunday.md", /even when that app is\s+closed/, "src-tauri/src/readiness/gui.rs", /PresenterKind::Keystroke => None/],
  // The app learns in each session and reads it again at each load and start; a song is known when most of its slides were heard.
  ["framework-files.md", /The\s+voxxa\s+app\s+learns\s+by\s+itself\s+whenever\s+it\s+listens/, "src-tauri/src/commands/mod.rs", /learn\(now, &event, &sessions\.set\);/],
  ["playbooks/before-the-first-sunday.md", /seven\s+in\s+ten\s+of\s+its\s+slides/, "src-tauri/src/practice/carry.rs", /10 \* heard >= 7 \* of;/],
  ["playbooks/rehearsal.md", /seven\s+in\s+ten\s+of\s+the\s+song's\s+slides/, "src-tauri/src/practice/carry.rs", /10 \* heard >= 7 \* of;/],
  // Before Sunday the check asks about the day of the songs, above the button: a careful reader would take out the songs to rehearse.
  ["playbooks/rehearsal.md", /\*\*These songs are for …\*\*\? If that is the service you rehearse for, go on and leave the songs as they are\./, "src/health/logic.js", /`These songs are for \$\{s\.day\}\. If that isn't today, press “Change today's songs”\.`/],
  // The check names the songs that it does not know well; the others it does not name.
  ["playbooks/rehearsal.md", /On Sunday the check names the songs voxxa does not know well yet\./, "src/health/logic.js", /1: \(v, x\) => \["amber", newSongs\(v, x\)\], \/\/ the titles stand under it/],
  ["playbooks/rehearsal.md", /The singers sing each song once, some songs twice, and voxxa learns them\./, "src-tauri/src/practice/carry.rs", /10 \* heard >= 7 \* of;/],
  ["framework-files.md", /voxxa\s+knows\s+a\s+song\s+when\s+it\s+has\s+heard\s+at\s+least\s+seven\s+in\s+ten\s+of\s+its\s+slides\./, "src-tauri/src/practice/carry.rs", /10 \* heard >= 7 \* of;/],
  ["playbooks/rehearsal.md", /After\s+20\s+minutes\s+without\s+one\s+of\s+the\s+songs/, "src-tauri/src/rehearsal.rs", /QUIET_MS: u64 = 20 \* 60_000;/],
  ["playbooks/before-the-first-sunday.md", /learns\s+on\s+after\s+\*\*STOP\*\*/, "src-tauri/src/commands/mod.rs", /What is sung teaches the order of each song, also in Manual\./],
  ["playbooks/new-church-set-up-day.md", /\*\*Keystroke \(any app\)\*\*[\s\S]*\*\*Key profile\*\*/, "index.html", /<option value="easy_worship">/],
  ["playbooks/new-church-set-up-day.md", /With\s+FreeShow,\s+type\s+its\s+password\s+there\s+and\s+press\s+\*\*Connect\*\*/, "src/setup/firstrun.js", /button\("Connect"\)/],
  ["playbooks/new-church-set-up-day.md", /\*\*I\s+can't\s+find\s+your\s+slides\s+app\.[\s\S]*voxxa\s+presses\s+its\s+keys/, "src/setup/firstrun.js", /nothingFound\(savedPresenter\(\), apps\)/],
  ["quick-start.md", /FreeShow\s+asks\s+for\s+its\s+password/, "src/setup/logic.js", /fsPassword: "I need FreeShow's own password\./],
  ["runbooks/presentation-app-not-reachable.md", /keeps\s+only\s+FreeShow's/, "src/main.js", /password: kind === "free_show" \? args\.password : undefined/],
  ["playbooks/new-church-set-up-day.md", /\*\*Start\s+the\s+20-second\s+test\*\*\.\s+The\s+check\s+opens[\s\S]*\*\*Let\s+voxxa\s+change\s+slides\*\*/, "src/setup/firstrun.js", /await openHealth\(null\)/],
  ["playbooks/new-church-set-up-day.md", /the check cannot see that app[\s\S]*\*\*Is … open\?\*\*/, "src/health/logic.js", /5: \(v, x, s\) => \["amber", `Is \$\{s\.app \|\| YOURS\} open\?/],
  ["playbooks/support-answers.md", /older than 7\.9 that was closed also needs \*\*Connect\*\* again/, "src-tauri/src/presenters/propresenter7_ws.rs", /self\.is_connected\(\)/],
  // The window names its own version without being asked for an update. Windows' list has the plain number.
  ["playbooks/support-answers.md", /beside\s+\*\*Check for updates\*\*[\s\S]*Installed apps[\s\S]*101\.2\.0\s+is\s+R101\.2/, "src/updates.js", /`voxxa \$\{shown\(version\)\}`/],
  ["runbooks/watchdog-tripped.md", /gap 2,000 ms, stall 20,000 ms, slow 4,000 ms[\s\S]*30 s[\s\S]*10 dB[\s\S]*clear 10 s/, "src-tauri/src/readiness/watchdog.rs",
    /gap_ms: 2000,[\s\S]*stall_ms: 20_000,\s+slow_p95_ms: 4000,\s+p95_window_ms: 30_000,\s+sound_no_words_ms: 30_000,\s+sound_over_floor_db: 10\.0,\s+clear_ms: 10_000,/],
  ["hardware.md", /cannot move the\s+slides/, "src-tauri/src/commands/mod.rs", /refuse_keys_from_voxxa\(state, app\)\.await\?/],
  ["SETLIST_FORMATS.md", /whole set[\s\S]*load it\s+alone/, "src/main.js", /files\.length === 1/],
  ["playbooks/week-by-week.md", /\*\*Change today's songs\*\*[\s\S]*stay until the new ones are in/, "src/main.js", /setlistLoader\.hidden = loaded && !songsBack/],
  ["playbooks/week-by-week.md", /hymn[\s\S]*goes in after the songs/, "src/main.js", /addSong\(currentSongs, song\)/],
  // The two lines about speed have nothing there, and neither has the usual model without a card.
  ["playbooks/week-by-week.md", /For the last two, \*\*For the tech lead\*\* [^.]* which model runs, unless it is Tiny on the processor\./, "src/health/logic.js", /if \(late\(ears\)\) return ears\.model === "Tiny" \? null :/],
  ["playbooks/week-by-week.md", /\*\*Recent setlists\*\* keeps every list/, "src/songs.js", /nothing ever falls off the end/],
  ["playbooks/week-by-week.md", /about 4\.5 million letters[\s\S]*not in the list[\s\S]*\*\*Export\*\*/, "src/songs.js", /ROOM = 4_500_000/],
  ["SETLIST_FORMATS.md", /about 4\.5 million letters[\s\S]*not in the list[\s\S]*Export/, "src/songs.js", /ROOM = 4_500_000/],
  ["playbooks/week-by-week.md", /following a song[\s\S]*voxxa stops first[\s\S]*\*\*Manual/, "src-tauri/src/commands/mod.rs", /follow\(&app, 3, 2, crate::flags::ManualBy::Songs\)/],
  ["playbooks/sunday-morning.md", /\*\*Choose\s+today's\s+songs\*\*[\s\S]*\*\*Recent setlists\*\*/, "src/songs.js", /choose: "Choose today's songs"/],
  ["quick-start.md", /\*\*Change today's songs\*\*[\s\S]*stay until the new ones are in/, "src/songs.js", /change: "Change today's songs"/],
  ["../README.md", /\*\*Make a help file\*\*[\s\S]*sends\s+nothing/, "src-tauri/src/help/mod.rs", /voxxa-help-\{stamp\}\.zip/],
  // Two setup files can be made today, and only the one without the card is for churches.
  ...["../README.md", "hardware.md"].map((page) =>
    [page, /setup\s+file\s+for\s+churches[\s\S]{0,120}\[only\s+to\s+try\]\((docs\/)?RELEASING\.md#8-/, "scripts/release/build_local.py", /"--card",.*the voxxa that can use a graphics card;.*not to hand on/]),
  ["SETLIST_FORMATS.md", /Two\s+or\s+three\s+lines[\s\S]*A\s+slide\s+may\s+have\s+more/, "src/health/logic.js", /2 or 3 lines work best\./],
  ["../kit/templates/service-day-checklist.md", /If you have none, press\s+\*\*No, or not sure\*\*[\s\S]*New songs[\s\S]*press Next, then\s+\*\*Let\s+voxxa\s+change\s+slides\*\*/, "src/health/logic.js", /Did someone show you a pedal or key that stops me\?/],
  // Whoever asks when the microphone is open gets every answer: a service, a rehearsal, the check, the guide's test.
  ["runbooks/no-audio-device.md", /listens\s+only\s+while\s+the\s+switch\s+is\s+on\s+\*\*Songs\*\*,\s+in\s+a\s+rehearsal\s+that\s+you\s+started,\s+for\s+a\s+few\s+seconds\s+in\s+the\s+check,\s+and\s+in\s+the\s+set-up\s+guide's\s+20-second\s+test\./, "src-tauri/src/readiness/gui.rs", /let rx = audio\.start\(\)\.ok\(\)\?;/],
  // One press is enough, also on an old check.
  ["playbooks/sunday-morning.md", /more than a minute[\s\S]*starts\s+by\s+itself/, "src/health/health.js", /if \(start\) leave\(true\); else answer\(h\);/],
  ["playbooks/during-the-service.md", /\*\*I'm ready\*\*[\s\S]*put\s+the\s+first\s+song\s+up/, "src/simple/logic.js", /kind === "free_show" \? "When they sing[^:]*: "Put the first song up\./],
  // voxxa says nothing after the last song, so this stands by itself and not under what voxxa says.
  ["playbooks/during-the-service.md", /\n\nAfter the last song choose \*\*Off\*\*\./, "src/simple/simple.js", /data-mode="off">Off<\/button>/],
  ["../kit/prompts/06-live-readiness.md", /"Fix the first line if you can\. You can still start\."/, "src/health/logic.js", /"Fix the first line if you can\. You can still start\."/],
  // Green, and all the same there is something to do.
  ["playbooks/during-the-service.md", /\| You: this, and what the line under it says \|/, "src/simple/logic.js", /\["work-new", .*"I don't know this song well yet, so keep an eye on the screen\."/],
  ["quick-start.md", /\*\*Green:\*\* "I'm changing slides"\. Nothing to do, unless the line asks you to watch the screen\./, "src/simple/logic.js", /\["work-new", .*"green"/],
  ["../kit/templates/minder-role-card.md", /\*\*Green:\*\* "I'm changing slides"\. Nothing to do, unless the line asks you to watch the screen\./, "src/simple/logic.js", /\["work-new", .*"green"/],
  // Amber, and voxxa goes on: the graphics card stopped.
  ["quick-start.md", /\*\*Amber:\*\* voxxa waits, asks you to take over, or goes on without its graphics card\. The\s+line\s+under\s+the\s+big\s+words\s+says\s+which\./, "src/simple/logic.js", /My graphics card stopped, so I'm going on without it\./],
  ...["playbooks/during-the-service.md", "playbooks/when-something-goes-wrong.md"].map((page) =>
    [page, /\*\*My graphics card stopped\*\*[^\n]*[Nn]othing[^\n]*Slides too late for you\? \*\*STOP\*\*, go on by hand/, "src/simple/logic.js", /My graphics card stopped, so I'm going on without it\./]),
  ["runbooks/sunday-window.md", /\| 18 \|[^\n]*"My graphics card stopped, so I'm going on without it…"[^\n]*tries the card again by itself[^\n]*press STOP and change them yourself \|/, "src/simple/logic.js", /My graphics card stopped, so I'm going on without it\./],
  ["playbooks/new-church-set-up-day.md", /\*\*Download one file\*\*[\s\S]*A\s+step\s+about\s+the\s+graphics\s+card\s+may\s+come\s+too:\s+press\s+\*\*Next\*\*,\s+or\s+\*\*Go\s+on\s+without\s+it\*\*\.[\s\S]*\*\*Try it with a song\*\*/, "src/setup/firstrun.js", /STEPS\.splice\(FILE \+ 1, 0, \["card", /],
  // voxxa goes on after a change that the slides app refused, so these big words do not say that it has stopped.
  ["playbooks/during-the-service.md", /\*\*Please take over\*\* \| the slide may be wrong, or stuck \|/, "src/simple/logic.js", /\["app-no", .*"Please take over"/],
  // Only FreeShow gives voxxa its own slides (`setsource`). Every other app is moved by a count, so one slide more on one side puts
  // the wrong slide up from there on; the blank slide that Presenter opens a song with is in the count.
  ...["playbooks/new-church-set-up-day.md", "playbooks/week-by-week.md", "SETLIST_FORMATS.md"].map((page) =>
    [page, /every\s+other\s+app[\s\S]*same\s+slides,\s+in\s+the\s+same\s+order[\s\S]*(?<!\p{L})[Cc]ount\s+the\s+slides\s+of\s+each\s+song\s+in\s+both[\s\S]*step\s+through\s+each\s+song\s+once/u, "src-tauri/src/presenters/mod.rs", /let blank = target - i64::from\(slide\) - 1;/]),
  ["../kit/templates/church-setup-checklist.md", /Every\s+app\s+but\s+FreeShow:\s+`presenter_slides`/, "src-tauri/src/presenters/mod.rs", /if !p\.songs_open_on_blank\(\) \{\s+return Ok\(sent\.global\);/],
  ["SETLIST_FORMATS.md", /slide\s+without\s+text[\s\S]*stays\s+in\s+the\s+set\s+as\s+an\s+empty\s+slide/, "src-tauri/src/importers/pptx.rs", /stay as empty slides so the/],
  ["SETLIST_FORMATS.md", /Two\s+slides\s+in\s+a\s+row\s+with\s+the\s+same\s+words\s+become\s+one/, "src-tauri/src/importers/pro7.rs", /if key == previous \{/],
  // Next and Back one are counted, also while a person drives; a click in the app is not. After a reading that somebody clicked, the
  // count is right only from the slide that was up before it. An item between two songs is not counted either: nobody asks, and the
  // keys for the next song would walk into it, so it stands behind the last song.
  ["playbooks/during-the-service.md", /not\s+on\s+the\s+list[\s\S]*any\s+other\s+app\s+but\s+FreeShow,\s+first\s+go\s+back\s+to\s+the\s+slide\s+that\s+was\s+up\s+before[\s\S]*not\s+your\s+clicks:\s+go\s+back\s+the\s+same\s+way\s+you\s+left/, "src-tauri/src/dispatch.rs", /if let Some\(g\) = sent\.global\.as_mut\(\) \{\s+\*g \+= i64::from\(delta\.signum\(\)\);/],
  // In ProPresenter voxxa jumps, and at a new song it asks only which one is open: the slide of the old song would be put up for nothing.
  // Open means that its first slide was clicked: a song that is only selected is not yet the one that voxxa sees.
  ["playbooks/during-the-service.md", /When\s+one\s+of\s+today's\s+songs\s+begins:\s+in\s+ProPresenter,\s+open\s+it\s+and\s+click\s+its\s+first\s+slide;/, "src-tauri/src/presenters/propresenter7_rest.rs", /Capabilities::FULL/],
  ["runbooks/sunday-window.md", /With\s+ProPresenter\s+7\.9\s+or\s+later,\s+open\s+the\s+song\s+that\s+begins\s+and\s+click\s+its\s+first\s+slide\s+instead/, "src-tauri/src/presenters/propresenter7_rest.rs", /Capabilities::FULL/],
  ["../kit/prompts/06-live-readiness.md", /Nothing\W+may\W+stand\W+between\W+two\W+songs[\s\S]*behind\W+the\W+last\W+song[\s\S]*slide\W+that\W+was\W+up\W+before\W+the\W+same\W+way\W+they\W+left\W+it[\s\S]*pedal\W+presses\W+are\W+counted\W+clicks\W+are\W+not/, "src-tauri/src/presenters/mod.rs", /if s \+ 1 == song => Ok\(Some\(g - 1\)\)/],
  ["../kit/templates/service.template.json", /nothing may stand between two songs[^"]*behind the last song/, "src-tauri/src/presenters/mod.rs", /if s \+ 1 == song => Ok\(Some\(g - 1\)\)/],
  ...["playbooks/new-church-set-up-day.md", "playbooks/week-by-week.md"].map((page) =>
    [page, /app's\s+list\s+the\s+songs\s+stand\s+in\s+the\s+same\s+order\s+as\s+in\s+voxxa,\s+and\s+nothing\s+stands\s+between\s+two\s+of\s+them[\s\S]*behind\s+the\s+last\s+song/, "src-tauri/src/presenters/mod.rs", /if s \+ 1 == song => Ok\(Some\(g - 1\)\)/]),
  ...["playbooks/new-church-set-up-day.md", "playbooks/week-by-week.md"].map((page) =>
    [page, /Only\s+ProPresenter\s+7\.9\s+and\s+later\s+needs\s+neither/, "src-tauri/src/presenters/propresenter7_ws.rs", /can_goto_slide: false/]),
  ["playbooks/when-something-goes-wrong.md", /\*\*Put "…" live in Presenter\.\*\*[^\n]*blank slide/, "src-tauri/src/presenters/mod.rs", /"Put \\"\{title\}\\" live in Presenter\."/],
  // voxxa jumps inside the song that is up in ProPresenter and cannot put another one up: it compares the names and waits.
  ["playbooks/new-church-set-up-day.md", /With\s+ProPresenter,\s+open\s+each\s+song\s+there\s+yourself\s+when\s+the\s+one\s+before\s+it\s+ends,\s+and\s+click\s+its\s+first\s+slide[\s\S]*name\s+in\s+ProPresenter\s+must\s+contain\s+the\s+song's\s+title/, "src-tauri/src/dispatch.rs", /!want\.is_empty\(\) && norm_name\(&name\)\.contains\(&want\)/],
  // The guide looks at this PC, and beyond it only for a ProPresenter that names itself. Next without a choice changes nothing.
  ["playbooks/new-church-set-up-day.md", /app\s+on\s+another\s+computer,\s+and\s+the\s+guide\s+does\s+not\s+find\s+it\?\s+Choose\s+nothing,\s+press\s+\*\*Next\*\*\s+and\s+do\s+part\s+5/, "src/setup/firstrun.js", /if \(!sel\.value \|\| sel\.value === was\) return go\(i \+ 1\);/],
  ["playbooks/new-church-set-up-day.md", /Settings > Network: turn it on; it shows its port there \| often 1025 \|[\s\S]*type\s+the\s+port\s+that\s+stands\s+there[\s\S]*type\s+that\s+PC's\s+address\s+as\s+\*\*Host\*\*/, "src-tauri/src/presenters/propresenter7_rest.rs", /The port is user-configurable in ProPresenter/],
  // "I'm waiting" also stands there in the middle of a song, over an empty screen: another song opened then puts up a slide of that
  // one, because voxxa looks at the name only when the song changes.
  ["playbooks/during-the-service.md", /\*\*I'm waiting\*\* \|[^|\n]*\| do what it says \|\n/, "src/simple/logic.js", /"I'm waiting", "The big screen is empty\./],
  ["playbooks/during-the-service.md", /Song over\? ProPresenter: open the next/, "src-tauri/src/dispatch.rs", /match new_song && !selected \{\s+true => not_up\(p, title, operator\)\.await,/],
  ["../README.md", /\| ProPresenter 7\.9 and later \|[^\n]*you open each song yourself \|/, "src-tauri/src/presenters/mod.rs", /_title: &str, _conductor: bool\) -> Result<bool, CtlError> \{\s+Ok\(false\)/],
  ["playbooks/when-something-goes-wrong.md", /\*\*In …, open “…” and click its first slide\.\*\*[^\n]*Do both/, "src-tauri/src/presenters/mod.rs", /"In \{app\}, open “\{title\}” and click its first slide\. Then I'll go on\."/],
  // What voxxa learns of a song stands beside the song's own words, so those files are as private as the songs.
  ...["playbooks/README.md", "playbooks/week-by-week.md", "playbooks/new-church-set-up-day.md", "SETLIST_FORMATS.md"].map((page) =>
    [page, /[Ff]ramework\s+file[\s\S]*title\s+and\s+the\s+words\s+of\s+the\s+songs[\s\S]*as\s+private\s+as\s+the\s+songs[\s\S]*framework-files\.md\)/, "src-tauri/src/practice/store.rs", /The words of every slide of the song, as the set had them that day\./]),
  ["../kit/templates/recording-consent.template.md", /## 2\. Why[\s\S]*which\s+words\s+of\s+the\s+song\s+were\s+heard\s+and\s+when[\s\S]*## 3\.[\s\S]*## 6\.[\s\S]*What voxxa learned about a song stays[\s\S]*## 7\./, "src-tauri/src/practice/store.rs", /Which of its words were heard/],
  ["../kit/private-folder.md", /sung-<yyyy-mm-dd>-<number>\.jsonl[^\n]*PRIVATE/, "src-tauri/src/practice/store.rs", /format!\("sung-\{\}-\{ms\}\.jsonl", now\.date\(\)\)/],
  ["../kit/private-folder.md", /With\s+any\s+app[\s\S]*every\s+set\s+you\s+loaded[\s\S]*`sets\\`/, "src-tauri/src/setsource/mod.rs", /A set that goes in has a file, with FreeShow or without/],
  ["../kit/README.md", /`voxxad` writes a practice file/, "src-tauri/src/cli/voxxad/main.rs", /\(None, "device"\) => store::this_pc\(\)\.map\(Some\)/],
  // The three folders of voxxa on a PC. The uninstaller's box takes only the first, the one with the name of the app's identifier.
  ["playbooks/week-by-week.md", /If\s+your\s+church\s+folder\s+stands\s+somewhere\s+else,\s+a\s+file\s+in\s+the\s+first\s+one\s+says\s+where:\s+look\s+before\s+you\s+delete/, "src-tauri/src/practice/store.rs", /roaming\.join\("voxxa"\)\.join\("church\.json"\)/],
  ["signing-policy.md", /If\s+your\s+church\s+folder\s+stands\s+somewhere\s+else,\s+`church\.json`\s+in\s+`%APPDATA%\\voxxa`\s+says\s+where:\s+look\s+before\s+you\s+delete/, "src-tauri/src/practice/store.rs", /roaming\.join\("voxxa"\)\.join\("church\.json"\)/],
  ["signing-policy.md", /## Uninstalling[\s\S]*%LOCALAPPDATA%\\com\.voxxa\.app[\s\S]*%APPDATA%\\voxxa`[\s\S]*%LOCALAPPDATA%\\voxxa-church[\s\S]*leave\s+the\s+box\s+empty[\s\S]*copy\s+the\s+songs\s+you\s+need/, "src-tauri/tauri.conf.json", /"identifier": "com\.voxxa\.app"/],
  ["playbooks/week-by-week.md", /only\s+one\s+of\s+them\s+has\.\s+The\s+blank\s+on\s+which\s+WorshipTools\s+Presenter\s+opens\s+a\s+song\s+is\s+right/, "src-tauri/src/presenters/mod.rs", /When songs open on a blank \(WorshipTools Presenter/],
  ["playbooks/week-by-week.md", /leaves\s+the\s+church[\s\S]*copy\s+the\s+songs\s+you\s+need[\s\S]*%APPDATA%\\voxxa`[\s\S]*%LOCALAPPDATA%\\voxxa-church/, "src-tauri/src/practice/store.rs", /local\.join\("voxxa-church"\)/],
  ["../kit/private-folder.md", /com\.voxxa\.app\\`\.\s+The\s+uninstaller's\s+box\s+"Delete\s+the\s+application\s+data"\s+removes\s+that\s+last\s+folder/, "src-tauri/src/help/mod.rs", /dirs::data_dir\(\)\.map\(\|d\| d\.join\("voxxa"\)\)/],
  // What voxxa does and does not do, where a page once promised more: the songs come from files or a plan, a stepping app is stepped
  // all the way, FreeShow's words are read and kept, and only the listening stops an update.
  ["index.html", /<h4>Load today's setlist<\/h4>\s*<p>[^<]*from your song files[^<]*Planning Center Services plan/, "src-tauri/src/planning_center/mod.rs", /pub async fn /],
  ["SETLIST_FORMATS.md", /program\s+without\s+an\s+export[\s\S]*plain\s+`\.txt`\s+file\s+for\s+each\s+song/, "src-tauri/src/importers/txt.rs", /Plain-text song parser/],
  ["INTEGRATIONS.md", /as\s+many\s+slides\s+as\s+it\s+takes,\s+in\s+both\s+directions,\s+and\s+every\s+slide\s+in\s+between\s+is\s+seen/, "src-tauri/src/dispatch.rs", /for i in 0\.\.delta\.unsigned_abs\(\) \{/],
  ["INTEGRATIONS.md", /reads\s+the\s+words\s+of\s+today's\s+songs\s+from\s+FreeShow[\s\S]*`get_show`[\s\S]*\*\*Refresh from FreeShow\*\*[\s\S]*keeps\s+them\s+on\s+this\s+PC/, "src-tauri/src/presenters/freeshow.rs", /send_action\("get_show", /],
  ["../kit/README.md", /refuses\s+an\s+update\s+only\s+while\s+it\s+is\s+listening[\s\S]*week-by-week\.md/, "src-tauri/src/updater/mod.rs", /listening\.then_some\(Outcome::Listening\)/],
  ["../README.md", /\| FreeShow \| Native \(network API\): drives and blanks slides, opens the next song, reads the current slide \|/, "src-tauri/src/presenters/freeshow.rs", /Capabilities::FULL/],
  ["LINUX.md", /Proclaim\s+has\s+no\s+driver[\s\S]*OpenSong[\s\S]*not\s+ready\s+for\s+a\s+service/, "src-tauri/src/presenters/keystroke.rs", /^\s+Proclaim,$/m],
  // The churches a page could forget: no sound desk, slides on a Mac (voxxa's setup file is for Windows), songs in two languages, and a
  // person who may not say yes when Windows asks about Microsoft's helper file.
  ...["hardware.md", "playbooks/new-church-set-up-day.md"].map((page) =>
    [page, /USB\s+microphone\s+near\s+the\s+singers\s+\(not\s+measured\)/, "src/setup/logic.js", /I need one file so I can understand singing/]),
  ["hardware.md", /slides\s+app\s+runs\s+on\s+Windows[\s\S]*on\s+a\s+Mac[\s\S]*a\s+Windows\s+PC\s+on\s+the\s+same\s+network/, "src-tauri/src/presenters/mod.rs", /ProPresenter 7\.9\+ official HTTP REST API/],
  ["hardware.md", /\| Internet \| once, for the installation and the voice model/, "src-tauri/installer/cxx-library.nsh", /voxxa needs a free helper file from Microsoft/],
  ["playbooks/new-church-set-up-day.md", /## Before you start[\s\S]*administrator\s+of\s+this\s+PC[\s\S]*free\s+helper\s+file\s+from\s+Microsoft[\s\S]*## 1\./, "src-tauri/installer/cxx-library.nsh", /Windows will ask if that's OK/],
  ["playbooks/new-church-set-up-day.md", /two\s+languages[\s\S]*not\s+measured[\s\S]*\*\*Auto-detect\*\*[\s\S]*one\s+such\s+song\s+today/, "index.html", /<option value="">Auto-detect<\/option>/],
  // The app's reader has its own rule for another song, and the two sliders do not reach it. `reader_conductor.rs` holds what each does.
  ["../index.html", /I may still go to another song sooner than these two sliders say\.<\/p>\s*<label for="smart-confidence">[\s\S]*<label for="smart-dwell">/, "src-tauri/src/aligner/mod.rs", /pub fn for_app\(mut self\) -> Self \{\s+let reader = self\.reader\.insert\(ReaderConfig::default\(\)\);/],
  // A voxxa that was opened again has sent nothing yet: it takes the song that is sung to be on its blank slide.
  ["playbooks/when-something-goes-wrong.md", /With\s+WorshipTools\s+Presenter,\s+first\s+put\s+the\s+next\s+song\s+on\s+its\s+blank\s+slide,\s+then\s+open\s+voxxa/, "src-tauri/src/presenters/mod.rs", /_ => Ok\(Some\(blank\)\),/],
];
test("each fact that was missing once is on its page, and still in the source it comes from", () => {
  const lost = SAID.flatMap(([page, says, source, line]) => [[page, says], [`../${source}`, line]]).filter(([file, words]) => !words.test(read(file)));
  assert.deepEqual(lost.map(([file, words]) => `${file}: ${words}`), []);
});

// The example keeps the rule that its note gives.
test("the songs of the example service follow each other in the list of an app that gets keys", () => {
  const songs = JSON.parse(read("../kit/templates/service.template.json")).items.filter((item) => item.type === "song");
  const at = songs.map((song) => song.app["keystroke.worshiptools_presenter"].service_position);
  assert.ok(at.length > 2, `${at.length} songs`);
  assert.deepEqual(at, at.map((_, i) => at[0] + i));
});

test("the sentences that were wrong once stay out", () => {
  const wrong = /no\s+button\s+(?:that\s+swaps|to\s+swap)|buttons on the screen do the same|use the buttons on the screen|You need no pedal|your Windows version|Call for help sending|go back to the slide voxxa shows/g;
  assert.deepEqual([...PLAYBOOKS, "../README.md"].flatMap((page) => [...read(page).matchAll(wrong)].map((m) => `${page}: ${m[0]}`)), []);
  // The check's old sentences: voxxa moves every song, and a slide of any length; what it learned about a song it keeps.
  const old = /No\s+presentation\s+app\s+found|does\s+not\s+find\s+a\s+FreeShow|never\s+saves\s+passwords|which\s+voxxa\s+never\s+saves|I'll\s+suggest|aren't\s+rehearsed|no\s+rehearsal\s+on\s+record|run\s+the\s+formatter|longer\s+than\s+3\s+lines|FreeShow\s+is\s+open\s+and\s+answering|FreeShow\s+isn't\s+answering|tiny\s+model\.\*\*|I'll\s+be\s+late\.\*\*|be\s+a\s+little\s+late|red\s+on\s+"Default"|page\s+says\s+are\s+not\s+rehearsed|chorus\s+per\s+slide|voxxa\s+suggests,\s+steps|until\s+the\s+song\s+is\s+deleted/gi;
  // What the window, the messages and the guide said before they spoke to a person on their first day.
  const before = /Good\s+to\s+go|Put\s+it\s+live|too\s+big\s+for\s+this\s+graphics|closed\s+at\s+the\s+booth|Voice\s+model\s+ready|focus\s+your\s+presentation\s+app|Hearing\s+the\s+singers'|I\s+can't\s+(hear\s+the\s+mic|check|reach\s+(…|FreeShow|`<app>`)(?!,\s+so\s+I)|find\s+(…|FreeShow|`<app>`),\s+so\s+I\s+can't)|I've\s+lost\s+the\s+sound|Is\s+it\s+open\?\s+Then\s+take\s+over|The\s+mic\s+is\s+quiet|a\s+hum\s+on\s+the\s+line|listening\s+to\s+the\s+wrong\s+mic|Keep\s+it\s+in\s+front\s+all\s+service|leave\s+it\s+in\s+front\.["*]|set\s+to\s+type\s+keystrokes|today's\s+plan\s+in\s+Advanced|since\s+I\s+built|songs\s+are\s+new\s+to\s+me\.|save\s+my\s+log|My\s+passes\s+take|I'm\s+running\s+(slow|on\s+the)|finish\s+the\s+check\s+in|fix\s+the\s+red\s+row|STOP\s+works\.|(Can't|can't)\s+hear\s+the\s+mic\.|didn't\s+take\s+the\s+last|Lost\s+connection|refused\s+my\s+API|Audio\s+input\s+source|lost\s+the\s+(sound\s+feed|place\.)|make\s+out\s+the\s+singing|no\s+singing\.["*]|Not\s+sure\s+where\s+we|Holding\s+slide|when\s+the\s+song\s+does|I\s+heard\s+singing\s+in|You're\s+driving|this\s+week's\s+songs|Choose\s+Songs\s+to\s+start|model\s+in\s+Advanced|Waiting\s+for\s+a\s+song|Use\s+the\s+pedal\s+or\s+Stream\s+Deck\s+while|"Checking…"|\*\*Checking…/g;
  const runbooks = fs.readdirSync(path.join(DOCS, "runbooks")).map((n) => `runbooks/${n}`);
  const kit = fs.readdirSync(path.join(DOCS, "../kit"), { recursive: true }).filter((n) => n.endsWith(".md")).map((n) => `../kit/${n}`.replaceAll("\\", "/"));
  const pages = [...PLAYBOOKS, ...runbooks, ...kit, "quick-start.md", "advanced-mode.md", "SETLIST_FORMATS.md", "INTEGRATIONS.md", "../README.md", "index.html"];
  // What a page promised and voxxa does not do, or does and a page denied.
  const promised = /Nothing\s+to\s+retype|common\s+worship\s+software\s+can\s+export|export\s+your\s+songs\s+to\s+ChordPro|never\s+reads\s+slide\s+words\s+from\s+FreeShow|at\s+most\s+three\s+slides|never\s+installs\s+an\s+update\s+between|timings,\s+no\s+words|It\s+holds\s+no\s+words|%APPDATA%\\com\.voxxa\.app/g;
  assert.deepEqual([...pages, "LINUX.md", "signing-policy.md"].flatMap((page) => [old, before, promised].flatMap((words) => [...read(page).matchAll(words)]).map((m) => `${page}: ${m[0]}`)), []);
});

// What a person can read in voxxa: the window's page, the strings of its scripts, the notices, the tray menu, what the
// drivers of FreeShow and Presenter ask for, why a start failed, and which song a person has to open. Comments are left out, so a control that only a comment still names does not count.
const flat = (s) => s.replace(/\\u00a0/g, " ").replace(/\u2019/g, "'").replace(/\\"/g, '"').replace(/\s+/g, " ").trim();
const tagless = (s) => s.split(/<[^>]*>/);
function shown() {
  const file = (name) => fs.readFileSync(path.join(DOCS, "..", name), "utf8");
  const scripts = fs.readdirSync(path.join(DOCS, "../src"), { recursive: true }).filter((n) => n.endsWith(".js")).map((n) => `src/${n}`);
  const rust = ["audio/mod", "dispatch", "flags", "tray/mod", "presenters/mod", "presenters/freeshow", "presenters/keystroke"].map((n) => `src-tauri/src/${n}.rs`);
  const lines = [...scripts, ...rust].flatMap((n) => file(n).split("\n").map((l) => l.replace(/(^|\s)\/\/.*$/, "")));
  const strings = lines.flatMap((l) => [(l.match(/["'`].*["'`]/) || [""])[0], ...(/<\/?[a-z]/.test(l) ? tagless(l) : [])]);
  return [...tagless(file("index.html").replace(/<!--[\s\S]*?-->/g, "")), ...strings].map(flat).filter(Boolean);
}

// A sentence that comes with the program's next change. Once the source has it, the test below is red until it is taken out here:
// from then on the test guards it like every other.
const SOON = [];
test("the pages say what the program does after its next change", () => {
  const says = {
    "INTEGRATIONS.md": [
      /can\s+connect\s+to\s+and\s+cannot\s+reach\s+is\s+\*\*Not\s+ready\*\*/, // no way to start goes past the saved app
      /show\s+list,\s+which\s+it\s+reads\s+when\s+it\s+connects,\s+when\s+you\s+load\s+a\s+set\s+or\s+press\s+\*\*Refresh\s+from\s+FreeShow\*\*,\s+and\s+again\s+in\s+the\s+check\s+when\s+a\s+title\s+is\s+not\s+there/,
    ],
    "SETLIST_FORMATS.md": [
      /\| `\.pro` \/ `\.pro7` \| ProPresenter 7 file \|/,
      /ChordPro\s+files\s+can\s+end\s+in\s+`\.pro`\s+too:\s+voxxa\s+looks\s+inside/,
      /without\s+words\s+in\s+Planning\s+Center\s+stays\s+out\s+of\s+the\s+set,\s+and\s+voxxa\s+names\s+it/,
    ],
    "playbooks/support-answers.md": [
      /\| \*\*I can't find … in FreeShow\.[^|]*\| [^|]*its show has no words/,
      /\| \*\*FreeShow didn't send me … in time\.\*\* \|[^|]*\| \*\*Check again\*\*/,
      /\| \*\*I can't find the microphone you chose\.\*\* \|/,
    ],
    "playbooks/week-by-week.md": [/voxxa\s+checks\s+the\s+new\s+songs\s+first/, /names\s+each\s+song\s+that\s+has\s+no\s+words\s+in\s+Planning\s+Center/],
    "runbooks/no-audio-device.md": [/"I\s+can't\s+find\s+the\s+microphone\s+you\s+chose\.\s+Check\s+its\s+cable\s+to\s+this\s+PC,\s+then\s+try\s+again\."/],
  };
  assert.deepEqual(Object.entries(says).flatMap(([page, all]) => all.filter((r) => !r.test(read(page))).map((r) => `${page}: ${r}`)), []);
});

test("every word a playbook puts in bold is on voxxa's screen; \u2026 stands for what changes, such as the app's name", () => {
  const words = shown();
  const onScreen = (label) => {
    const parts = flat(label).split("\u2026").map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
    return /\p{L}{2}/u.test(label) && words.some((w) => new RegExp(`(?<!\\p{L})${parts.join(".*?")}(?!\\p{L})`, "u").test(w));
  };
  const labels = PLAYBOOKS.flatMap((page) => [...read(page).matchAll(/\*\*([\s\S]+?)\*\*/g)].map((m) => [page, m[1]]));
  assert.ok(labels.length > 100, `${labels.length} labels`);
  assert.deepEqual(SOON.filter(onScreen), [], "voxxa says it now: take it out of SOON");
  assert.deepEqual([...new Set(labels.filter(([, label]) => !SOON.includes(flat(label)) && !onScreen(label)).map(([page, label]) => `${page}: ${flat(label)}`))], []);
});

// The rehearsal is in the app. No page may send a reader to the commands that were once planned for it, or say that it is still to come.
test("the pages know the rehearsal: the way to it, and nothing of the way that was planned before", () => {
  const under = (folder) => fs.readdirSync(path.join(DOCS, folder), { recursive: true }).map((n) => `${folder}/${n}`.replaceAll("\\", "/")).filter((n) => /\.(md|html|json)$/.test(n));
  for (const page of ["playbooks/README.md", "playbooks/before-the-first-sunday.md"]) assert.ok(read(page).includes("](rehearsal.md)"), page);
  assert.deepEqual([...under("."), ...under("../kit")].filter((page) => /--learn\b|--confirm\b/.test(read(page))), []);
  const planned = (line) => /practice[- ]session|rehearsal learning|steps 7|05 and/i.test(line) && /coming|leave out|not yet|there is no|do not (use|run)/i.test(line);
  assert.deepEqual(under("../kit").flatMap((page) => read(page).split("\n").filter(planned).map((line) => `${page}: ${line}`)), []);
  const three = ["prompts/05-practice-session.md", "skills/voxxa-practice-session/SKILL.md", "templates/practice-session-checklist.md"].map((page) => `../kit/${page}`);
  assert.deepEqual(three.filter((page) => /coming/i.test(read(page)) || !read(page).includes("docs/playbooks/rehearsal.md")), []);
});

// While there is no release, no page sends a reader to an empty download page. The web page shows its buttons only when the
// release list names a file. With the first release, docs/RELEASING.md section 4 says which lines to change.
test("README and the web page say that there is no installer yet, and how to build voxxa", () => {
  const web = read("index.html"), readme = read("../README.md");
  assert.match(readme, /There is no installer yet[\s\S]*\(#development\)/);
  assert.doesNotMatch(readme, /Download from the/);
  assert.match(web, /<p id="no-installer">There is no installer yet\.[\s\S]*?voxxa#development"/);
  assert.match(web, /<div id="installers" hidden>[\s\S]*id="download-btn"[\s\S]*data-os="linux-appimage"/);
  assert.match(web, /if \(!release\.assets\?\.length\) return;[\s\S]*installers\.hidden = false/);
  const shown = new Function(`return ${web.match(/const shown = (.+);/)[1]}`)();
  assert.deepEqual(["v101.2.0", "v101.2.1", "v101.2.10", "v0.1.0"].map(shown), ["R101.2", "R101.2.1", "R101.2.10", "v0.1.0"]);
  assert.ok(web.includes("textContent = shown(release.tag_name)"));
  assert.match(web, /\[hidden\] \{ display: none !important; \}/);
  assert.doesNotMatch(web, /installer above/);
  // On Windows the setup file: it brings Microsoft's C++ library along. The MSI only where a release has no setup file.
  assert.match(web, /os === 'windows' && \(exe \|\| msi\)\) \{[^}]*btn\.href = \(exe \|\| msi\)\.browser_download_url;/);
  assert.match(web, /'windows': exe \|\| msi,/);
  // A plain Tauri build on Windows is slow and made for the processor of that PC: the script of section 8 makes the setup file.
  const way = "RELEASING.md#8-the-local-way-a-windows-setup-file-from-your-own-pc";
  assert.match(read("RELEASING.md"), /^## 8\. The local way: a Windows setup file from your own PC$/m);
  assert.equal(readme.split(`docs/${way}`).length - 1, 3, "README: the setup file with the card, Platforms and Development");
  assert.ok(web.includes(`voxxa/blob/main/docs/${way}"`) && read("quick-start.md").includes(`](${way})`));
  for (const page of [web, readme, read("quick-start.md")]) assert.doesNotMatch(page, /npm run tauri build|npx tauri build +# build installers$/m);
  // Nothing goes to the web by itself: a person starts the workflow.
  assert.doesNotMatch(read("../.github/workflows/pages.yml"), /^\s*push:/m);
});

test("what a stranger needs is there: the copyright, how to run the tests, where to report a hole, no blank left open", () => {
  assert.match(read("../README.md"), /Copyright \(C\) 2025-2026 the voxxa authors/);
  const contributing = read("../CONTRIBUTING.md");
  for (const command of ["npm run build", "npm run test:gui", "npm run test:gui:e2e", "cargo test", "scripts/ci/check_no_lyrics.py", "scripts/loc_budget.py"]) assert.ok(contributing.includes(command), command);
  assert.match(contributing, /\[SECURITY\.md\]\(SECURITY\.md\)/);
  assert.match(read("../SECURITY.md"), /Report a vulnerability/);
  for (const page of ["signing-policy.md", "playbooks/support-answers.md"]) assert.doesNotMatch(read(page), /TODO|[Dd]raft for|not decided yet|settings\/access/, page);
  // The tools a build needs stand in one list, with the LLVM that is too new.
  assert.match(contributing, /\]\(docs\/releases\/voxxad-cli-preview\.md#build-from-source\)/);
  assert.match(read("releases/voxxad-cli-preview.md"), /^## Build from source$[\s\S]*On Windows use LLVM 22 or\s+older/m);
  // Nobody has made a Flatpak of voxxa, so no page says how.
  assert.doesNotMatch(read("LINUX.md"), /flatpak/i);
  // The check in the steps for a private fixture works with a fresh copy: every file it names is in it.
  const check = read("../fixtures/README.md").split("6. **Check the setup**")[1].split("\n7. ")[0];
  const files = [...check.matchAll(/src-tauri\/[\w./-]+\.(?:wav|json|toml)/g)].map((m) => m[0]);
  assert.ok(files.length >= 3 && check.includes("--shadow"), check);
  assert.deepEqual(files.filter((name) => !fs.existsSync(path.join(DOCS, "..", name))), []);
});

// The keys stand in GitHub's environment "release", which lets only tags v* in: a branch or an old workflow file cannot read them.
test("the pages for a release put each key where the workflows look for it", () => {
  const page = read("RELEASING.md"), build = read("../.github/workflows/build.yml"), winget = read("../.github/workflows/winget.yml");
  assert.match(page, /## 1\.[\s\S]*environment\s+`release`[\s\S]*only\s+tags\s+`v\*`[\s\S]*`WINGET_TOKEN`[\s\S]*repository\s+secret[\s\S]*## 2\./);
  assert.match(page, /Do\s+not\s+run\s+"Build and Release"\s+by\s+hand\s+on\s+`main`/);
  assert.equal(build.match(/^ {4}environment: release\b/gm).length, 2);
  assert.match(build, /^# Secrets and variables, all optional, in the environment "release"/m);
  assert.doesNotMatch(build, /the run builds the commit you pick/);
  assert.match(winget, /secrets\.WINGET_TOKEN/);
  assert.doesNotMatch(winget, /environment:/);
  assert.doesNotMatch(read("../SIGNING.md"), /[Rr]epository secrets/);
});

// voxxa has STOP (F20), Next, Back one and one big button. A page that tells a volunteer to press anything else fails them, and
// so does one that calls a button or a step of the guide by its old name.
test("no page and no kit file names a control that is gone", () => {
  const ROOT = path.join(DOCS, "..");
  const pages = ["docs", "kit"].flatMap((dir) => fs.readdirSync(path.join(ROOT, dir), { recursive: true }).map((n) => `${dir}/${n}`.replaceAll("\\", "/")))
    .filter((n) => /\.(md|json|csv|html|toml)$/.test(n));
  assert.ok(pages.length > 60, `${pages.length} pages`);
  const gone = /Start Songs|STOP\s+(?:>\s*)?FOLLOWING|\bHOLD\b|\bF15\b|"pause"|Start\s+Listening|Call\s+for\s+help|I\s+(don't\s+)?have\s+one\b|Leave\s+it\s+out|STOP\s+key\s+test|Practice\s+(line|amber|row)|Which\s+microphone\?|Find\s+your\s+presentation\s+app|Get\s+the\s+voice\s+model/g;
  assert.deepEqual([...pages, "README.md"].flatMap((page) => [...read(`../${page}`).matchAll(gone)].map((m) => `${page}: ${m[0]}`)), []);
});

test("the playbooks keep the agreed words: no em dash, and file formats on one page", () => {
  const hits = (pages, words) => pages.flatMap((page) => [...read(page).matchAll(words)].map((m) => `${page}: ${m[0]}`));
  assert.deepEqual(hits([...PLAYBOOKS, "SETLIST_FORMATS.md"], /\u2014/g), []);
  assert.deepEqual(hits([...PLAYBOOKS, "quick-start.md", "../README.md"], /\.(json|xml|pdf|txt|pptx|pro7?|db)\b|\b(JSON|XML|OpenLyrics|ChordPro)\b/g), []);
});

// The app learns the songs while it listens (`practice::learn::live`), and uses it from the next load or start on.
test("no page says that the app does not learn, or that its framework file is still coming", () => {
  const kit = fs.readdirSync(path.join(DOCS, "../kit"), { recursive: true }).filter((n) => n.endsWith(".md")).map((n) => `../kit/${n}`.replaceAll("\\", "/"));
  const pages = [...PLAYBOOKS, ...kit, "SETLIST_FORMATS.md", "framework-files.md"];
  const denies = /learns\s+nothing\s+from\s+(a|it)\b|does\s+not\s+learn\s+(yet|from)|keeps\s+no\s+(such\s+)?record|says\s+this\s+of\s+every\s+song|every\s+song\s+counts\s+as\s+new/gi;
  assert.deepEqual(pages.flatMap((page) => [...read(page).matchAll(denies)].map((m) => `${page}: ${m[0]}`)), []);
  const paragraphs = pages.flatMap((page) => read(page).split(/\n\s*\n/).map((text) => [page, text]));
  assert.deepEqual(paragraphs.filter(([page, text]) => !page.startsWith("../kit") && /framework file/i.test(text) && /\bcoming\b|will\s+build|will\s+later/i.test(text)), []);
});
