# Booth session 3, the facts of 2026-12-03/04 (rc.6 and rc.7 on the booth, LighthouseSync, the Off presses, the installer's first run)

Facts relayed by the orchestrator from the booth PC on 2026-12-03 (evening) and 2026-12-04 (night), recorded by the W6 build lane
(`w6/rotation-from-plan`) after `reviews/2026-12-02-booth-freeshow-session-2.md`. Numbers, ids and `file:line` only; nothing
here was done by this lane. The founder's decisions are batch 17 (FA-115 … FA-117) in `specs/2026-11-24-founder-action-items.md`;
the tickets drafted from these rows are W6-09 … W6-13 in `reviews/2026-12-04-w6-tickets.md` and W5-17 in
`reviews/2026-12-03-w5-tickets.md`.

## 1. What was seen, in order

| When | Fact | Effect |
|---|---|---|
| 2026-12-03 21:30, rc.6 booth report | `src-tauri/src/listen.rs:143` logs `[AUDIO] capture channel closed (device lost: false)` at WARN on a normal stop race (`run` already false). | W6-09: log at INFO when the close is not a device loss. |
| rc.6 | `tauri_plugin_updater` logs ERROR `update endpoint did not respond` on every start while the releases are drafts. | W6-10: silence to INFO or point at a reachable endpoint. |
| W5 (2026-12-03) | The auth listener exits on the first callback without a code or with a foreign state; Canva's own OAuth test on the developer portal hits the same redirect. | W5-17: keep listening until a valid callback or the timeout. |
| 2026-12-03 21:40, founder | A second Canva path exists on the booth: `Documents\LighthouseSync\LighthouseSync.ps1` (Canva → Planning Center plan media items → FreeShow's Planning Center sync; keep-and-add; scheduled weekly, Wednesday 08:45; the task has never run). The founder prefers it as the only path into the service, voxxa read-only. | FA-115. W5's pull and place are not scheduled or run on the booth; the Desktop launcher removed; W5 stays the path for installs without Planning Center. FS20 superseded on the booth (FA-117). W6 proposed: the auto-advancing rotation show built from the media items FreeShow imports after "Slides Rotation Start" (8 s pictures, videos to the end, loop), no Canva call; Announcements stay manual plan items. |
| 2026-12-03 | Canva auth: one client (OC-…) serves LighthouseSync (redirect on port 5520, the token DPAPI-stored), FreeShow and W5 (port 8765). Canva's documentation states no cross-session revocation on a new authorization but does not promise it; W5's sign-in is not run on the booth. | W6-11: if W5's sign-in ever runs on the booth, it gets its own integration client. |
| 2026-12-03 21:42, founder | The 21:24 and 21:28 capture closes were the founder's Off presses (no bug; the WARN wording ticket stands). voxxa's status reads FreeShow: driver v2 connected with the API password; keystroke mode retired on the booth. **YES to W6** (the rotation built read-only from the plan media FreeShow imports after "Slides Rotation Start": pictures 8 s, videos to the end, loop; Announcements stay manual plan items). W6 queues after V14. | FA-116; the FreeShow driver connected on the booth (ADR-032 live on the booth; `status.md`). |
| 2026-12-04 02:18 | The Tauri NSIS installer's first silent run (`/S`) over an existing per-user install exits 0 and rewrites `uninstall.exe` but leaves an older `voxxa.exe` in place (seen on rc.6 and rc.7; after rc.7's first run the file carried rc.5's build stamp); a second run installs the new binary. The install scripts now verify the PE link stamp after each run and rerun until it postdates the tag. | W6-12: find the cause in the NSIS template (uninstall-previous ordering or `SetOverwrite`) before any non-DA install. |

## 2. What it changes in the plan

- **FA-115.** On the booth, LighthouseSync is the only Canva path: the script exports the two Canva folders and adds them to the
  next Sunday 10am plan in Planning Center as media items, keep-and-add, right after the plan items titled "Slides Rotation
  Start" (the rotation folder) and "Announcements" (the announcements folder); FreeShow's own Planning Center connection then
  loads the plan, songs and media as one project. The README in that folder is the founder's: read it, never its config or
  secrets. voxxa only reads what FreeShow imports.
- **FA-116.** W6 (`specs/2026-12-04-prompts-w6.md`): `scripts/lab/freeshow_rotation.py` builds the rotating show from the media
  items after the "Slides Rotation Start" header, reading only; the Announcements items stay manual plan items, untouched. The
  first real run is the orchestrator's after the review, after a FreeShow sync (FreeShow's sync replaces the project's item
  list every time, `src/frontend/IPC/responsesMain.ts:509-523`, so the script runs after every sync: W6-03).
- **FA-117.** FS20 ("FreeShow's Planning Center connection stays off": `kit/templates/presenter-test-card.md:97`,
  `specs/2026-11-26-prompts-round-3.md` prompt 09 and the "FreeShow PCO sync in the church" row, FA-103's note) is superseded on
  the booth by the README's step 1 (connect FreeShow to Planning Center). ADR-026's song-text question stays open for other
  churches; the kit row is not edited by this lane (W6-13 carries the rewording to V17's kit pass).
- **Status rows.** The FreeShow driver v2 is connected on the booth with the API password (ADR-032 live); keystroke mode is
  retired there. rc.6 and rc.7 installed through the first-run habit of W6-12 (two silent runs; the PE stamp checked).
