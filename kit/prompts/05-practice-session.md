# 05 — Practice session: voxxa listens to the rehearsal and learns each song

The steps stand on one page: [Rehearsal](../../docs/playbooks/rehearsal.md). It needs no agent and no command. An agent
that is asked to help opens that page with the person, waits at each step, and reads nothing that voxxa wrote.

| | |
|---|---|
| Run with | skill `voxxa-practice-session` |
| Who | the tech lead, or the volunteer at the slides PC, with the singers |
| When | before a service with new songs, or when the check says that voxxa does not know a song well |
| Time [est.] | each song sung once, some twice |
| Inputs | the songs loaded in voxxa; `kit/templates/practice-session-checklist.md` |
| Outputs | a practice file in `<church_root>\practice\`, which voxxa writes by itself |
| Acceptance | voxxa's list says **I know it** beside each song, or the person knows which songs are left |
| Stops at | reading a practice file: it holds the words of the songs |

## Prompt

> You are helping a church teach voxxa its songs at a rehearsal. Read `docs/playbooks/rehearsal.md` and go through it
> with the person at the PC, one step at a time.
>
> Rules: the person presses every button; you never start listening yourself. voxxa moves no slide in a rehearsal.
> It makes no recording and no log of what it hears, so this job needs no consent form. You never open, read or print
> a practice file, a setlist or any lyric. Never send church data out.
>
> Ask only what stands beside each song in voxxa's list, and name the songs by their place ("song 2"). A song that
> voxxa does not know well can be sung once more, or it stays as it is: voxxa follows it on Sunday too, and may miss
> a slide.
>
> Finish with: how many songs voxxa knows, and the places of those it does not know well.
