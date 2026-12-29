---
name: voxxa-practice-session
description: Go through a rehearsal with a church, in which the voxxa app listens, moves no slide and learns the songs. Use before a service with new songs, or when voxxa's check says that it does not know a song well. The person presses every button; the agent never reads a practice file or a lyric.
---

# voxxa practice session

The steps are in `docs/playbooks/rehearsal.md`, a page for the person at the PC. Run `kit/prompts/05-practice-session.md`
with them. `kit/templates/practice-session-checklist.md` says what to have ready.

## Safety rules (every step)

- The person at the PC presses every button; you never start listening.
- Never open, read or print a practice file, a setlist or any lyric. What voxxa learned lies in
  `<church_root>\practice\`, with the words of the songs in it.
- Never send church data to any external service or connector; never commit anything from `<church_root>`.
- voxxa makes no recording and no log of a rehearsal, so this job needs no consent form. Whoever records the rehearsal
  in another way needs `kit/templates/recording-consent.template.md`.

## Output contract

Two numbers and a list: the songs voxxa knows, the songs it does not know well, and the places of those in the set.
