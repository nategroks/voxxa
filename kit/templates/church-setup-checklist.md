# Church setup checklist (one time, about one evening)

Church id: ______________  Tech lead: ______________  Date: __________  Kit tag or commit: __________

Tick each box. Agents tick only the boxes marked (agent); everything else is done by a person at the booth PC.

**Set voxxa up with voxxa.** The set-up guide opens by itself the first time you open voxxa. Three pages go with it, and
this list does not repeat them:

- [New church: set-up day](../../docs/playbooks/new-church-set-up-day.md): the sound, the presentation app, the
  install, the guide, the songs, the keys, the check;
- [Before the first Sunday](../../docs/playbooks/before-the-first-sunday.md): the week before, and practice with moving slides;
- [Rehearsal](../../docs/playbooks/rehearsal.md): voxxa learns the songs.

All pages are listed in [docs/playbooks](../../docs/playbooks/README.md). This list holds what they leave out: the
church's records, licences, consent and private folder.

## 1. Intake
- [ ] `church-profile.json` filled from `church-profile.template.json` (prompt 01) (agent)
- [ ] Presentation app and version written down: ______________
- [ ] The presentation app is **not** run as administrator (right-click its shortcut → Properties → Compatibility)
- [ ] Audio: the desk's aux output goes to the booth PC's audio input; voxxa's level meter moves during singing
- [ ] Does the church livestream or record services? ____  Monetised or asking for gifts? ____
- [ ] Is the booth desktop duplicated to the projector or captured for the stream? ____ (must be "no" before
      voxxa shows slide lines on its Run screen)
- [ ] Does the church still hold a CCLI licence? ____ (sets `ccli.active`)

## 2. Install (PowerShell, one line each)
- [ ] voxxa from its installer (never a test build on the booth PC)
- [ ] The set-up guide in the app followed to its end, with the set-up day page beside it; the voice model is
      downloaded
- [ ] `winget install Gyan.FFmpeg` (for the sound check in § 8)
- [ ] Nothing else. voxxa's command-line programs are coming and are in no download (`kit/README.md` "Tools and when
      they arrive"), so there is no recording intake or layout check to install for
- [ ] Hardware check, paste only these lines into `church-profile.json`:
      `Get-CimInstance Win32_Processor | Select Name, NumberOfCores`
      `Get-CimInstance Win32_VideoController | Select Name, AdapterRAM`
      `Test-Path C:\Windows\System32\vulkan-1.dll`

## 3. The church folder
- [ ] `<church_root>` made exactly as `private-folder.md` (default `%LOCALAPPDATA%\voxxa-church\`) (agent may create empty folders)
- [ ] `.ignore` file holding `*` at its root
- [ ] Not inside OneDrive, Dropbox, Google Drive, a network share, a code repository, roaming `%APPDATA%`, voxxa's
      install folder `%LOCALAPPDATA%\voxxa\` or voxxa's app-data folder `%LOCALAPPDATA%\com.voxxa.app\`
- [ ] BitLocker on if any recording will be kept
- [ ] Backup drive chosen (BitLocker-encrypted, kept at the church); first dated copy made as in
      `private-folder.md` rule 2 (never `/MIR`)
- [ ] Consent forms: `recording-consent.template.md` printed for everyone who will be recorded (singers,
      speakers; a parent or guardian for minors); signed scans go in `consent\`

## 4. Songs (prompt 02; repeat per song)
- [ ] `songs\<slug>.txt` typed or pasted by the tech lead (agents never see the words)
- [ ] The **same** text pasted into the presentation app
- [ ] One row in `songs.csv`: licence code, credit line, source, evidence of the licence, who checked and when;
      for public domain `pd_basis` (and `published_year` when the basis is `us_published_95_years`)
- [ ] Every app but FreeShow: `presenter_slides` = the app's slide count, equal to voxxa's count (a blank line or
      `---` starts a slide), in the same order. The blank slide on which WorshipTools Presenter opens a song is
      not counted here. Then step through the song once
- [ ] If the credit is a slide, it is the song's last slide in **both** copies and starts with `Credit:`
- [ ] Every line above checked by hand for every song. A program for this (`songcheck.py`) is coming

## 5. Master layout and bindings (prompts 03 and 04)
voxxa does not read `layout.json` or a service plan yet: they are a written agreement for the people in the booth.
- [ ] `layout.json` from the template: `presenter.profile` set; each graphic mapped to the app's own graphic (or `hint`)
- [ ] Cue phrases reviewed: 2–8 words, said only when the graphic should show; all at `suggest`
- [ ] The presenter test card done for this app and version (`presenter-test-card.md`)
- [ ] Hotkeys: pedal or Stream Deck sends F13–F19, or keyboard keys enabled after the conflict check
- [ ] `layout.json` opens as valid JSON. A program that checks the rules is coming

## 6. First service plan
- [ ] `services\<date>-<slot>.service.json` (for example `2026-12-06-am.service.json`) from the template, items
      in the app's order. voxxa takes the songs from your song files, not from this plan
- [ ] Every app but FreeShow: songs that follow each other in the plan follow each other in the app's list
- [ ] Notes hold no personal details or prayer requests

## 7. Agent settings
- [ ] If an AI agent helps: `agent-settings.example.md` applied; no Planning Center, Drive or Gmail connector enabled for this work

## 8. Audio feed (before the first rehearsal with voxxa)
- [ ] Connection: a balanced cable (XLR or TRS) into a line input or a USB audio interface, or a DI box or
      isolator if the PC has only a mic jack. An unbalanced cable can pick up ground-loop hum
- [ ] A vocal-only output for voxxa: an aux or matrix with the voice mics only (singers and speaking mics, no
      instruments). Without it voxxa still follows the words, but the onset trigger stays off
- [ ] Level: the tech lead runs this while one singer sings at full voice (20 seconds; it saves nothing and prints
      numbers only; list input names with `ffmpeg -hide_banner -list_devices true -f dshow -i dummy`). Read
      `Peak level dB` under each `Channel:` (1 is left, 2 is right)
```powershell
ffmpeg -hide_banner -f dshow -i audio="<desk feed input name>" -t 20 -af astats -f null -
```
- [ ] Singing peaks between about -20 and -6 dBFS after gain (desk output or the PC's input level): ch 1 ____ ch 2 ____
- [ ] Hum: mute the output at the desk and run the command again. The quiet level (`RMS level dB`) is at least
      30 dB below the singing peaks [est.]: ____. If not, it is usually ground-loop hum: use the balanced or
      isolated connection above
- [ ] Channel the voice is on: ____ (1 left, 2 right, or both). If one side only, send the voice to both
      sides at the desk
- [ ] Feed: vocal-only or a full mix ____ (both work; the mix is the degraded mode: words alone move the slide)
