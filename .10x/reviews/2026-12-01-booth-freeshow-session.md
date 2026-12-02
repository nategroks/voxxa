# Booth session, FreeShow outputs and the stream keyer (2026-12-01, evening)

Interactive founder session at the booth PC (FA-93: the FreeShow track first, the DA configures, the founder reloads and
watches the multiview). Numbers, labels and file names only. Nothing here was done by a lane. Everything below is
reversible: the FreeShow files have timestamped copies in `Documents\FreeShow-backup-2026-12-01\`, the keyer goes off
with one ON AIR press.

## 1. What is live now

| Screen (Windows name) | Position | FreeShow output (id) | Style (id) | Notes |
|---|---|---|---|---|
| Display 2, Vizio D24h-G9 | (0,0), primary | none | | operator; FreeShow's own window |
| Display 1, Crestron | (0,-1080) | `PROJECTOR (Crestron)` (`default`) | `PROJECTOR` (`7db57476ede`) | layers background, slide, overlays; black |
| Display 3, BMD HDMI | (1920,-10) | `LOWER THIRDS (BMD HDMI)` (`ad685b60e9d`) | `LOWER THIRDS` (`b434f020f70`) | lines 3; template `lowerthird`; the `ndi` flag the founder had set is left as is |

Both outputs: `boundsLocked: true`, `enabled`, `active`; `autoOutput: true` (the founder's setting: outputs come up at
launch). Windows display scaling is 100 % on all three (no `LogPixels`, no per-monitor DPI keys), so FreeShow's bounds
equal pixels. Measured after the reload: the BMD HDMI screen's bright pixels sit in rows 824–1012 of 1080 (76 %–94 %),
the Crestron's in rows 303–783 (the slide's own layout); every pixel above the band is 0.

Template `lowerthird` (Config `templates.json`): one text box `top:790px;left:60px;height:260px;width:1800px;`, text
style `font-size: 64px;font-family: "Helvetica Neue";font-weight: bold;text-transform: uppercase;`. Helvetica Neue
Bold and Heavy are installed for the user (family name `Helvetica Neue`, styles Bold and Heavy, per the font files'
name tables). The founder's three-line cap is the style's `lines: 3`.

Still pending at the time of writing (watcher armed, applies on the next full quit): the `LOWER THIRDS` style gets the
`background` layer back (founder, 2026-12-01: a graphic selected in FreeShow must reach the switcher input so it can
be taken full screen with the Stream Deck's ProP + AUTO).

## 2. Where FreeShow 1.6.7 keeps what (kit V17 must target these)

- Portable stores, in `<dataPath>\Config\` = `Documents\FreeShow\Config\`: `settings_synced.json` (styles, groups,
  profiles, syncedOutputs …), `templates.json` (custom templates only), `projects.json`, `themes.json`
  (`src/electron/data/store.ts:25-60`, `portable: true`). The copies of the same names in `%APPDATA%\FreeShow\` are the
  pre-move location and are **not** read; two writes went there first and did nothing.
- Non-portable, in `%APPDATA%\FreeShow\`: `settings.json` (outputs, transitionData, ports, disabledServers, autoOutput,
  a legacy `styles` key), `shows.json`, `history.json`, `cache.json`.
- The legacy `styles` key in `settings.json` is still applied by `updateSettings` (`src/frontend/utils/updateSettings.ts`);
  an empty object there wipes the styles loaded from Config. Write styles identically to both files.
- Output placement: `OutputVisibility.resolveOutputBounds` returns stored bounds unchanged when `boundsLocked`; the
  `kiosk` key is dead (commented out in `windowOptions.ts`); a frameless window at a display's bounds is full screen.
- Everything is read at launch only. Change a file → FreeShow must be fully quit first, or its quit-time save
  overwrites the file with its in-memory state.
- **Quit hangs.** Twice tonight `File > Quit` with outputs showing left the main process alive, "Not responding", no
  window, until ended in Task Manager (one of the two had 44 min CPU). Service-day checklist line: quit with Ctrl+O
  first; if a FreeShow row stays in Task Manager, End task before relaunching.
- A guard that reads `tasklist /FI "IMAGENAME eq FreeShow.exe"` must run from Python or cmd; under the Bash tool the
  `/FI` and `/NH` switches are path-converted and the check silently passes. One write happened while FreeShow was open
  because of that; the quit-time save undid it, nothing was lost.

## 3. The switcher

- Main switcher: **ATEM 1 M/E Constellation HD**, protocol 2.30, 1 M/E, 4 upstream keyers, inputs 1–3 and 6–10 cameras,
  **input 4 `ProPresenter`, input 5 `ProPresenter Key`** (SDI). Read over the ATEM protocol, read-only, from the booth PC.
- Before tonight no keyer on it was configured (all USKs and DSK 1: fill Black, key Black, off air). The lyrics seen on the
  program were composited upstream by the second box the founder calls ".240" (it did not answer a ping from the booth PC
  all evening, so it is not reachable at that address from this LAN, yet it was keying; model unknown). That box's keyer
  (a mask, per the "DSK 1 Mask" multiview tile) left a gray box and forced a fade from the Stream Deck.
- **Set by the DA on the founder's "Go ahead and do it now" (FA-101):** DSK 1 fill = input 4, key = input 4 (luma),
  pre-multiplied off, clip 25 %, gain 40 %, invert off, mask off, **ON AIR**. Confirmed on a fresh read-only connection.
  Program was Camera 1, preview input 4, before and after; nothing else changed.
- Sent with the PyATEMMax library (`uv run --with PyATEMMax`). My raw UDP client was ignored by the switcher (no ACK)
  even with the session id fixed; PyATEMMax's DSK mask setters hang on this firmware (the mask was not applied and is
  not needed). Read-only state reads with the raw client are fine.
- Operating rule with a key that stays on: lyrics over any camera, nothing to press; a graphic goes full screen with
  ProP then AUTO as before; clear the graphic in FreeShow before cutting back to a camera (a bright graphic left on
  input 4 keys over the camera).
- The smarter wiring stands as the recommendation: take the ".240" box out of the lyric path (the Constellation keys
  input 4 itself now); longer term a DeckLink Duo 2 fill + key on inputs 4 and 5, which are already named for it, once
  FreeShow's alpha-key fix reaches a stable release.

## 4. Test-card rows settled tonight

| Row | Value |
|---|---|
| FS1 | FreeShow v1.6.7, released 2026-10-21; auto-update: not yet checked; Planning Center: not yet checked |
| FS12 | fade, 500 ms (global default kept, FA-57); 0 ms settable: yes (not set) |
| FS13 | FreeShow offers: second display yes (used), NDI yes (flag on the output, not consumed), key/alpha no (no DeckLink); Presenter's path: HDMI from Display 3 into the ".240" box into Constellation input 4; fill-and-key: no (one picture, luma on DSK 1 now) |
| FS2, FS14, FS15, LR1 | open |

## 5. Open after tonight

1. The `LOWER THIRDS` background layer (armed; applies on the next quit).
2. The ".240" box: model and address, and whether it still adds its own copy of the lyrics into the Camera 1 feed
   (doubled text on the wide shot would show it).
3. FreeShow API + password + loopback firewall (FS2) so voxxa can drive the slides; the Stream Deck's ProP/AUTO are
   free once the API runs.
4. The Sunday order in FreeShow from the Presenter setlist (`scripts/lab/freeshow_project.py`, `--max-lines 3`).
5. The displays guide (`specs/2026-12-01-founder-freeshow-displays.md`) predates this session: its "no output on the
   Crestron or BMD HDMI screen until switch day" lines are superseded by FA-99.
