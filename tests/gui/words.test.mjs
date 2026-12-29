// The words a person reads in voxxa, for somebody on their first day. The button that starts voxxa has one name everywhere,
// and each agreed sentence stands once in the sources, word for word: a second copy would drift away from the first.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const ROOT = new URL("../../", import.meta.url);
const read = (name) => fs.readFileSync(new URL(name, ROOT), "utf8").replace(/\r\n/g, "\n");
const under = (dir, ends) => fs.readdirSync(new URL(dir, ROOT), { recursive: true }).map((n) => `${dir}${n.replaceAll("\\", "/")}`).filter((n) => ends.test(n));
const WINDOW = ["index.html", "stage.html", ...under("src/", /\.(js|css|html)$/)];
const BACKEND = under("src-tauri/src/", /\.rs$/); // the messages, the tray menu, what an HTTP start is refused with

test("no source of the window, the tray or the messages says the button's old name, in a comment neither", () => {
  assert.ok(WINDOW.length > 30 && BACKEND.length > 50, `${WINDOW.length} and ${BACKEND.length} files`);
  assert.deepEqual([...WINDOW, ...BACKEND].filter((name) => /Start\s+Listening/.test(read(name))), []);
});

test("no source of the window says a sentence that went", () => {
  const gone = /new to me|about 4 seconds late/;
  assert.deepEqual(WINDOW.filter((name) => gone.test(read(name))), []);
});

test("the window's buttons, the tray menu and a message's button have the new name", () => {
  const says = (name, words) => assert.ok(read(name).includes(words), `${name}: ${words}`);
  says("index.html", "</svg>Let voxxa change slides</span>");
  says("src/health/health.js", `id="h-start">Let voxxa change slides</button>`);
  says("src/run/run.js", `START_FACE = "▶ Let voxxa change slides"`);
  says("src/flags/logic.js", `listen: "Let voxxa change slides"`);
  says("src/rehearsal/logic.js", `"Let voxxa change slides"`);
  says("src/keys.js", `"Let voxxa change slides"`);
  says("src-tauri/src/tray/mod.rs", `"Let voxxa change slides"`);
});

// What is said, without comments. "…" stands for what the program fills in: `${…}` in a script, `{…}` in a message.
function said() {
  const bare = (name) => read(name).split("\n").map((l) => l.replace(/(^|\s)\/\/.*$/, "")).join("\n");
  const filled = (text, hole) => { for (let was; was !== text;) text = (was = text).replace(hole, "…"); return text; };
  const window = WINDOW.map((n) => filled(bare(n), /\$\{[^${}]*\}/g));
  const backend = BACKEND.map((n) => filled(bare(n).replace(/\\\n\s*/g, ""), /\{[a-z_]*(?::[^{}"]*)?\}/g));
  return [...window, ...backend].join("\n");
}

// A sentence that is not built yet joins this list with the code that says it. A big word can stand over two lines, and
// a line that is put together from parts stands here in its parts.
const SENTENCES = `
Saves today's songs on this PC. The words are licensed, so keep the file inside your church.
Everything's ready.
Read these lines first. Then you're ready.
Fix the first line if you can. You can still start.
Not ready yet. Fix …, then press “Check again”.
I'm still changing slides. When you can, fix the first line.
Wait until the band is done practicing, or the slides will move. Then press “Let voxxa change slides”. To take over, press “STOP” any time.
I'm checking everything. This takes up to 20 seconds.
The check didn't finish. Press “Check again”.
I can hear the sound well.
The sound is very quiet. That's fine if nobody is singing yet. If they are, ask your sound person to turn it up.
I hear a steady hum or music. If nobody is playing, please tell your sound person.
No sound is reaching me, so I can't change slides. Ask your sound person to check the cable to this PC.
I may be using the wrong microphone. Ask your sound person which one is right. Then press “Open Settings” and choose it.
I can't find …. Open it, then press “Check again”.
I can only change slides while its window is in front. After any click here, click the top of its window.
… was opened in a way that keeps me out. Close it and open it again. Then press “Check again”.
I have … songs. The first one is ….
These songs are for …. If that isn't today, press “Change today's songs”.
I can't find the words to … in FreeShow. Ask the person who adds songs.
FreeShow didn't send me … in time. Press “Check again”.
Or press “I'll do this song” and change its slides yourself.
… changed in FreeShow. Press “Refresh from FreeShow” to get the new words.
… more than 3 lines. That's fine for today, but 2 or 3 lines work best.
I know all of today's songs.
I don't know … well yet, so I may miss a slide. Keep an eye on the screen during …:
I don't know today's songs well yet, so I may miss a slide. Keep an eye on the screen while they sing.
I'm getting my file. This can take a few minutes.
Not heard yet
I know part of it
"I know it"
I can learn … first. Press “Start rehearsal” and have the singers sing … once.
Have the singers sing today's songs, in any order. I'll learn them. Your slides won't move.
I can't hear any singing. If they're singing, ask your sound person to check the microphones.
All done. I know all … songs.
I know … of … songs. Sing the other …, or press “Done”.
I don't know today's songs well yet. Sing them, or press “Done”.
I don't know today's song well yet. Sing it, or press “Done”.
I didn't hear today's songs for 20 minutes, so I stopped. Everything I learned is saved.
I've lost the sound. Ask your sound person to check the cable. Then press “Start rehearsal” again.
This PC may be full, so I can't save what I learned. You can still start the service.
I don't know this song well yet, so keep an eye on the screen.
My graphics card stopped, so I'm going on without it. Slides may change later as a result.
Wrong slide? Take over with “Next” or “Back one”. Wrong song? Choose it in ….
Wrong slide? Take over with your pedal.
Did someone show you a pedal or key that stops me? Press it now to test it.
That's fine. The “STOP” button does the same.
It works. Press it any time to stop me.
This PC is slow, so I may change slides late. Keep an eye on the screen while they sing.
The slides will work, but this PC may be full. After the service, tell the person who looks after it.
You're in charge of the slides. To turn me on, open “Songs”.
I don't have today's songs yet. Press “Choose today's songs”.
I put in … of … songs. No words in Planning Center for: ….
I can't read this kind of file
When they sing one of today's songs, I'll change the slides.
That's fine until they sing. If they're singing now, tell your sound person.
The big screen stays empty until I hear one of today's songs. That's normal.
This slide may be wrong, so I've stopped. Press “Next” or “Back one” when it needs to change.
I've lost my place, so I've stopped. Use “Next” and “Back one”.
When they sing again, please wait about 10 seconds for me.
The slide stays up. If they're singing, take over with “Next” and tell your sound person.
This PC is slow right now. If the slide is wrong, take over with “Next”.
Want me back? Get the right slide up, then press “Let voxxa change slides”.
In …, open “…” and click its first slide. Then I'll go on.
In …, open “…”. Then press “Let voxxa change slides”.
"I couldn't start. "
No slides app
I can't reach …, so I can't change slides. Is it open?
… won't take my password, so I can't change slides. Press “Advanced mode”, then “Settings”. Type it again and press “Connect”.
… didn't change the slide. If it's open, use “Next” or “Back one”.
… didn't change the slide. Click the top of its window, then use your pedal.
… didn't change the slide. Is it open?
… didn't empty the screen. Is it open?
I lost the sound, so you're in charge now. Tell your sound person, then press “Songs”.
I lost the sound. Check the microphone's cable.
I can't find the microphone you chose. Check its cable to this PC, then try again.
"One moment"
I heard singing a few minutes ago. Turn me off anyway?
“Next” here doesn't work with …. Use your pedal. After any click here, click the top of its window.
When the slide is right, press “Let voxxa change slides” and I'll go on.
Click your slides app first. I can only change its slides while its window is in front.
I've stopped. You're in charge now.
… seems to have closed, so I've stopped.
Open it again, or ask for help. I'll tell you here when it's back.
… isn't responding, so I've stopped.
Wait a minute. Still stuck? Ask for help to close it and open it again.
Put the right slide up. Then press “Let voxxa change slides”.
The microphone was changed to ….
Press “Open the check”, and I'll see if I can hear with it.
You chose …, but I still use the old microphone.
To switch, press “STOP”, then “Let voxxa change slides”.
I'm voxxa. I listen to the singing and teaching, and change the slides for you.
Let me hear the singers
Choose your sound board in this list. Not sure which one it is? Ask your sound person. No sound board? Choose a microphone.
I can't find a sound board or microphone. Ask your sound person to plug one into this PC. Then press “Search again”.
Find your slides app
I can't find your slides app. Open it and press “Search again”, or choose it here.
I need FreeShow's own password. In FreeShow, open “Settings”, then “Connections”. Type the password here and press “Connect”.
FreeShow needs a password before I can change its slides. In FreeShow, open “Settings”, then “Connections”, and make one up. Then press “Search again”.
That password didn't work. Check it in FreeShow and type it again.
I couldn't connect to …. Check that it's open, then press ….
I couldn't open the file. Press “Use it” again. If that doesn't help, tell the person who looks after this PC.
I found …, your slides app. During the service, keep its window in front. I only work while it's there.
Download one file
I need one file so I can understand singing and teaching. Press “Download”. You only do this once.
The download didn't finish. Check the internet, then press “Download” again.
I have the file. Press “Next”.
Try it with a song
I need today's songs first. Press “Choose song files”.
I don't have my file yet. Press “Back to step 3”.
Right after you start, click the top of …'s window. I can only change slides while it's in front.
This moves your real slides, so do it when nobody is watching. Play one of today's songs out loud. When the singing starts, press this button, then “Let voxxa change slides”.
I didn't hear anything. Turn the sound up and press “Try again”. Still nothing? Go back to step 1 and choose another name.
I heard sound but no words. Play it louder, or skip to the singing. Then press “Try again”.
I heard words, but not one of today's songs. Play a song from today's list and press “Try again”.
I still can't find …. Open it, then press “Search again”.
This PC may be full, so I couldn't save the file. Make some room, then press “Download” again.
Your list of saved song sets is full. Press “Export” to keep this one.
… won't take my password, so I've stopped.
Type the password again in my Settings. Then press “Let voxxa change slides”.
I can't find … any more, so I've stopped.
Its port number may have changed. Tell the person who looks after this PC.
I can't reach the computer with …, so I've stopped.
Check the network. I'll tell you here when it's back.
You changed the songs, so I've stopped.
You're in charge now. When you want me back, press “Let voxxa change slides”.
Your Stream Deck turned me on.
I'll change the slides when they sing.
Your Stream Deck tried to turn me on, but I'm not ready.
Press “Open the check” to see what to fix.
Your Stream Deck tried to turn me on, but the check took too long.
Your Stream Deck tried to turn me on, but I couldn't start the check.
Open my window. Then press “Let voxxa change slides”.
I can't make out the words
If the slide is wrong, take over with “Next” or “Back one”.
I can't empty the screen in …, so the last slide stays up.
The big screen is empty. The words come back when they sing.
I need one file first. Press “Advanced mode”, then “Set-up”, and do step 3.
Got it. I'll go on from here.
… is next. Show it now?
>Show it</button>
>Keep voxxa on</button>
"NOW · I haven't heard a song yet"
"NOW · the screen is empty"
"NEXT · maybe"
▶ voxxa changes slides
‖ voxxa is waiting
I need to check everything first. Press “Let voxxa change slides” and I'll do that.
Finish the set-up guide first. Then press “Let voxxa change slides”.
I can't see which slide is up in FreeShow. Press “Let voxxa change slides” to try again.
FreeShow isn't showing a slide. Put one up there. Then press “Let voxxa change slides”.
FreeShow shows a slide that isn't from today's songs. Put one of today's songs up, then press “Let voxxa change slides”.
You pressed “STOP”, so I didn't start. When you want me, press “Let voxxa change slides”.
The test didn't start. Read the message at the bottom of the window. Then press “Try again”.
I lost the microphone. Check the cable, then press “Try again”.
I knew the song, but the slide didn't change. Press “Try again”, then click on your slides app right away.
I heard the song. Is its slide on the big screen? Then you're ready. If not, press “Try again”.
I'm getting ready.…
" One moment."
I'm getting ready for this PC. This takes about 30 seconds, only once.
I can't use this PC's graphics card, so I'll be late. Tell the person who looks after this PC.
I run much better with a graphics card. Let me see if this PC has one I can use.
Checking graphics drivers... This takes about 30 seconds, only once.
Your graphics card works. I'll use it, so I can keep up with the singers.
This PC has a graphics card, but I can't use it yet. It probably needs a new driver. Press “Get the driver”, install it and restart this PC. Then open me again.
Still not working after that? Then the card is too old for me.
I run much better with a graphics card, and this PC doesn't have one I can use. I still work without it, but slides will change late.
Thinking of getting one? I was tested on an NVIDIA GeForce GTX 960 with 2 GB. Ask the person who looks after your PCs.
This PC's graphics card is too slow for me. I still work without it, but slides will change late.
I couldn't finish the check. Close your other programs, then press “Check again”.
How long I need for one listen, on our test PC
This PC can't run the listening file you chose, so I'm using a smaller one. I may miss more words.
I need one file first. Press “Not now”, then “Advanced mode”, then “Set-up”, and do step 3.
This PC is fast enough.
Your pedal or key didn't reach me. Use the “STOP” button today, and tell the person who looks after this PC.
I can save my notes from today.
Other computers can reach FreeShow too. After the service, tell the person who looks after this PC.
I'm set up for a different slides app. Press “Open Settings” and choose ….
… won't take my password. Press “Open Settings”, type it again and press “Connect”.
I'll look when I have today's songs.
Someone closed the check on the PC, so I didn't start.
Windows wants to restart. Do it after the service, not before.
Put the first song up. When they sing it, I'll change the slides.
The slide stays up, and you take over.
`.trim().split("\n");

// The one with two places: the window counts the time itself, and an HTTP start is refused with it (gpu.rs GETTING_READY).
const BOTH = "I'm getting ready for this PC. This takes about 30 seconds, only once.";
test("each agreed sentence stands once in the sources, word for word", () => {
  const all = said();
  assert.ok(SENTENCES.length > 100 && SENTENCES.includes(BOTH), `${SENTENCES.length} sentences`);
  assert.deepEqual(SENTENCES.map((s) => [all.split(s).length - 1, s]).filter(([n, s]) => n !== (s === BOTH ? 2 : 1)), []);
});
