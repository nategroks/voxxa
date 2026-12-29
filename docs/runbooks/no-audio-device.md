# Runbook: voxxa can't hear the microphone

**For** the volunteer at the slides computer (Windows). It takes about five minutes.
voxxa listens only while the switch is on **Songs**, in a rehearsal that you started, for a few
seconds in the check, and in the set-up guide's 20-second test. It never records audio to a file.

## Symptoms

- The light is **red** and says: "I've stopped" and "I lost the sound, so you're in charge now."
  The switch has gone back to **Off**.
- Or the **Sound** row of the check is red: "No sound is reaching me, so I can't change slides."
- Or you chose **Songs**, the switch went back to **Off**, and the window says "I can't find the
  microphone you chose. Check its cable to this PC, then try again."
- Or a message at the bottom of the window says `No default audio input device`.
- Or the light stays amber and says "No sound yet" while they sing, and the slides never move.

## Steps

1. Check the cable from the sound desk (or the USB microphone) into the computer. Unplug it and
   plug it in again. Wait ten seconds.
2. Open Windows **Settings > System > Sound**. Under **Input**, make sure the input is listed and
   its level bar moves when someone speaks or plays.
3. Open Windows **Settings > Privacy & security > Microphone**. Turn on **Microphone access** and
   **Let desktop apps access your microphone**.
4. In voxxa, press **Advanced mode**, then the **Settings** tab. Under **Audio Device**, pick the
   input that carries the music (often the sound desk's USB or line input). "Default" uses whatever
   Windows chose, and the check then says "I may be using the wrong microphone."
5. Press **Simple mode** at the top, then choose **Songs** again. While someone sings, the **Sound**
   row should be green: "I can hear the sound well." Then press **Let voxxa change slides**.
6. Still not sure voxxa hears the band? Use the set-up guide when nobody is watching, because it
   moves your real slides: press **Advanced mode > Set-up**, go to the last step and press **Start
   the 20-second test** while someone sings. "I didn't hear anything." means no sound reaches voxxa:
   go back to step 1. "I heard sound but no words." means the input is too quiet or too far from the
   speakers: turn it up at the desk.

While you fix it, change the slides by hand in your presentation app.

## When to ask your tech lead

Ask for help when the light or the **Sound** row is still red after step 5, or when the input does
not appear in step 2 or step 4.

1. Press **Make a help file** in voxxa. It shows you every file it will save. Nothing is sent.
2. Press **Save to Desktop**. Your e-mail program opens with a message that says which file to
   attach, and the folder with the file opens too.
3. Type your tech lead's address, drag the file into the message, and send it.

See also: [the quick-start](../quick-start.md).
