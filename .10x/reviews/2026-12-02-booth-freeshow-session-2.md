# Booth session 2, the Canva videos into FreeShow (2026-12-02, afternoon)

Interactive founder session at the booth PC, the day after `reviews/2026-12-01-booth-freeshow-session.md`. The DA configured,
the founder quit and relaunched FreeShow and watched the outputs. Numbers, ids and file shapes only. Everything below is
reversible: every touched file has a timestamped copy in `Documents\FreeShow-backup-2026-12-01\`. Nothing here was done by a
lane; W5 (`specs/2026-12-03-prompts-w5.md`) turns the by-hand path into two scripts.

## 1. What changed, in order (three scripts, each run only while no `FreeShow.exe` process existed)

| Script (saved at) | Files touched (backed up first) | Change |
|---|---|---|
| v10 (16:08) | `%APPDATA%\FreeShow\settings.json`; the rotation show file | `videoExtensions` (10 entries) and `imageExtensions` (11) restored, both empty since the 2026-12-01 18:05 save; the LOWER THIRDS output (`ad685b60e9d`) gets `hideFromPreview: true`, so FreeShow's preview shows the PROJECTOR output (readable: caps, 3 lines); in the rotation show every video slide gets `actions.nextAfterMedia = true` and loses its `nextTimer`; pictures keep 8 s |
| v11 (16:57) | the rotation show file, `%APPDATA%\FreeShow\shows.json`, `Documents\FreeShow\Config\projects.json`, `settings.json`; new `Documents\FreeShow\Shows\Announcements.show` | rotation show `c14ad932f1e`: the one orphaned picture re-linked to the one slide without a background (slide 4); the rotation video (10 s, H.264 `avc1`, a Canva MP4 export at `horizontal_1080p`) appended as a slide with `actions.nextAfterMedia`, `loop: false` on its media entry, `end: true` moved to it; a new show "Announcements" (`a90fa4101a2`) with one video slide (7.3 s, H.264), no timer, registered in `shows.json` and placed in project `fed74f6b56f` right after the ANNOUNCEMENTS section item; `Documents\FreeShow\Canva` registered in `mediaFolders` as "Canva" |
| v12 (17:05) | the rotation show file, `shows.json` | the two picture slides of the bible-study pages (files `1` and `2`) removed with their media entries; the bible video inserted at the first one's position (`actions.nextAfterMedia`, `loop: false`); `end: true` kept on the last slide. Derived from the script, the run's own count line was not kept: the rotation went from 9 slides (8 pictures + 1 video) to 8 (6 pictures at 8 s, 2 videos) |

Founder after the relaunch: "the connect video works" (the rotation video plays to its end and the rotation moves on).
Exports of this run landed in `Documents\FreeShow\Canva\2026-12-06\` (the next Sunday's folder).

## 2. The file shapes that played (FreeShow 1.6.7, tag `v1.6.7`; what `freeshow_place.py` writes)

- A show file is `Documents\FreeShow\Shows\<name>.show` holding `[id, show]` (`src/electron/utils/files.ts:1069-1072`:
  `parseShow(…)?.[1]`); the index `%APPDATA%\FreeShow\shows.json` is `{id: {name, category, timestamps: {created, modified,
  used}, quickAccess}}` (`src/electron/data/store.ts:31`, the non-portable cache).
- `show` = `{name, category, settings: {activeLayout, template}, timestamps, quickAccess, meta, slides: {slideId: {group, color,
  settings, notes, items}}, layouts: {layoutId: {name, notes, slides: [ref]}}, media: {mediaId: {name, path, type: "image" |
  "video", loop}}}` (`src/types/Show.ts:453-462` for a media entry).
- A layout ref (`src/types/Show.ts:372-398`): `{id, background: mediaId}` plus, on a picture of the rotation, `nextTimer: 8`;
  on a video, `actions: {nextAfterMedia: true}` and no `nextTimer`; `end: true` on the rotation's last ref (go to start:
  `src/frontend/components/helpers/OutputHelper.ts:349` resets the index at an `end` ref). A video slide advances when its
  media ends only through `checkNextAfterMedia` (`src/frontend/components/helpers/showActions.ts:674-728`): the current ref
  must carry `actions.nextAfterMedia` and its background must be the media that ended; a looping media entry never ends,
  hence `loop: false`.
- Media typing: `getMediaType` (`src/frontend/components/helpers/media.ts:39-46`) answers "video" only for an extension in
  `videoExtensions` and falls through to "image" for anything else. The list it reads is the static constant
  `src/frontend/values/extensions.ts:2-3` (imported at `media.ts:14`), the same as `src/electron/data/media.ts:1-30`; no 1.6.7
  code reads `videoExtensions` from `settings.json` (review 2026-12-03, `reviews/2026-12-03-review-w5.md` § 3). A show's media
  entry carries its own `type`, which the placer writes per file.
- Projects: `Documents\FreeShow\Config\projects.json` (the portable store, session 1 § 2); `projects[<id>].shows` is the
  ordered item list, a section `{id, type: "section", name, notes}`, a show `{id, type: "show"}` (`src/types/Projects.ts:24-44`).
  `mediaFolders` in `%APPDATA%\FreeShow\settings.json`: `{id: {name, icon: "folder", path}}` (`src/electron/data/defaults.ts:42`).
- Writes happen only while no `FreeShow.exe` process exists: the quit-time save overwrites these files with the in-memory state
  (session 1 § 2). The check runs `tasklist /FI "IMAGENAME eq FreeShow.exe" /NH` from Python, never from the Bash tool.

## 3. T-FS-VIDEO, closed

Cause one: `videoExtensions` and `imageExtensions` in `settings.json` were empty lists since the 2026-12-01 18:05 save, so every
media file was typed as an image (§ 2, `getMediaType`); restored by v10 at 16:08 with FreeShow's defaults from the pre-write
backup. Cause two: at the time of the report no video was in any show or section, so nothing could have played. After v10, v11
and v12 the two Canva exports played on the outputs. No ticket left (batch 15, `specs/2026-11-24-founder-action-items.md`).

**Review note (2026-12-03, `reviews/2026-12-03-review-w5.md` § 3):** the FreeShow 1.6.7 source does not support the mechanism of
cause one. `getMediaType` reads the static list in `src/frontend/values/extensions.ts:2-3`, and no 1.6.7 code reads the
`videoExtensions` or `imageExtensions` key of `settings.json` (cited: every hit of either name is the static list or an import of
it). The empty lists were real, but on 1.6.7 they could not have typed a file as an image (inferred). What the fix changed is
cause two: v11 and v12 placed the videos in shows with media entries typed `video`. The founder's closure stands.

## 4. The Canva side (the team's interface, FA-107)

| Purpose | Folder name | Rule |
|---|---|---|
| Rotation | FreeShow Announcements Rotation (finalized) | pictures 8 s each, a video plays to its end, loop to the start |
| Announcements | FreeShow Announcements (finalized) | one slide per graphic, manual, for the announcements team |

Created 2026-12-02 through the founder's Canva connector; an older working folder stays untouched; the team designs anywhere
and moves a finished design into one of the two. Exports of this run: MP4 at `horizontal_1080p`, H.264 `avc1`. Folder and
design ids live in W5's per-install config, never in the repo. The puller is a private Canva integration (scopes
`design:content:read`, `folder:read`, `asset:read`; redirect on the loopback port 8765, `/callback`); the client id and secret
go into Secrets.ts (not there yet on 2026-12-03: `Secrets.ts has` answered "no" for both; `specs/2026-12-03-prompts-w5.md` § 3
step 0); the refresh token in a file outside the repo (W5-05).

## 5. Decisions recorded (batch 15)

FA-105 (the projector output shows the lyrics the lower-third way: template `projector`, 96 px, box 1820 × 840 at (50, 120),
ALL CAPS, at most 3 lines; the preview follows the projector through `hideFromPreview` on the lower-third output), FA-106 (the
rotation rules of § 4), FA-107 (the folders of § 4 and the integration), FA-108 (the full lockup deferred to a welcome card or
About panel, V19B1-05; the circle mark alone ships in rc.5); T-FS-VIDEO closed. `specs/2026-11-24-founder-action-items.md`.

## 6. Open after this session

1. The first real run of W5's two scripts (the orchestrator, after the review; `specs/2026-12-03-prompts-w5.md` § 3): auth
   once, pull, FreeShow quit, place, relaunch.
2. FS2 (API password and loopback firewall), the ".240" box and the Sunday order (session 1 § 5) stay open.
3. The `projector` template and the `hideFromPreview` flag go into V17's kit (FA-105).
