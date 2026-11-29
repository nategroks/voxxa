# FreeShow probe sheet (step V3e): rows FS1–FS14 and LR1

Sibling of `presenter-test-card.md`. That card's "FreeShow rows" section is the long form (FS1–FS20, for any church);
this sheet is the **V3e run**: the founder's one weekday session with the test show, probe numbers only. The wording
of FS1–FS12 below is shorter; the rules, the test show and the "never paste" list are the long form's. In this sheet
**FS13 and FS14 are the stream-path and hotkey rows** (FA-75, FA-58); the long form's FS13 and FS14 (password set,
firewall rules) are the checks in FS2 below.

App: FreeShow ______  Presenter ______  Date: ______  Tester: ______

Rules: a weekday with no service or rehearsal; the founder at the keyboard; Ctrl+C stops anything; FreeShow's output
only on the **booth monitor**, never the projector or the stream; the test show is built from the kit's public-domain
hymn only; the password lives in the environment variable `VOXXA_FS_KEY` and nowhere else. A paste cell holds a
number, yes / no or a key name. Never a reply, an id, a name, a word or a screenshot. A row that was not done says
"not run".

| # | Do | Paste |
|---|---|---|
| FS1 | Version and release date from the install; auto-update off (FA-51) | version ____  date ____  auto-update off yes / no |
| FS2 | One request without the key to port 5505 and one to 5506 (the checklist gives the `curl.exe` line); the loopback firewall rule for 5505 and 5506; one request to this PC's LAN address | 401 on 5505 yes / no  401 on 5506 yes / no  loopback rule yes / no  LAN request refused yes / no |
| FS3 | Probe rows `A_index_1..3` and `B_nested_index_2` (W1) | shape A moved yes / no  shape B moved yes / no |
| FS4 | Probe rows `A_index_1`, `index_0`, `A_index_2` (C2) | `index: 1` shows the first slide yes / no  `index: 0` shows nothing yes / no  `slide_index` after `index: 2` ____ |
| FS5 | Probe `get_output` rows; add the screen check by eye after every move | key names listed: `slide` yes / no, `id` yes / no, `layout` yes / no, `index` yes / no  `slide_index` equals the slide FreeShow shows on ____ of 10 moves  median ____ ms  p95 ____ ms (the summary line) |
| FS6 | Probe rows `group_chorus` (start inside the chorus) and `group_verse_1` (C3) | chorus lands on the next chorus yes / no  `verse 1` moves nothing yes / no |
| FS7 | After the probe, put a later verse on the output by hand; then one `index_select_slide` call naming the show and layout back to the chorus's slide, read back with `get_output` (the checklist's row 4b) | repeated by one call yes / no  ids confirm (`verified`) yes / no |
| FS8 | Presenter open; FreeShow on the booth monitor with a video; `voxxad --shadow --model small` on a public-domain fixture; then FreeShow closed | with: ____ MiB  GPU ____ %  CPU ____ %  pass median ____ s  p95 ____ s  baseline: ____ MiB  ____ %  ____ %  ____ s  ____ s (voxxad prints no pass time yet: write "not available") |
| FS9 | Import the three public-domain hymn `.txt` files; compare with `songs.csv` | song 1 slides ____ groups ____ csv ____  song 2 ____ ____ ____  song 3 ____ ____ ____  group names match yes / no  every slide once yes / no |
| FS10 | Skipped (FA-53 dropped 2026-11-27) | skipped |
| FS11 | 10 minutes on the booth monitor with a video while `voxxad --shadow` runs | stutter yes / no  dropped hops ____ (voxxad reports none yet: "not available") |
| FS12 | The output style's text transition | ____ ms  0 ms settable yes / no |
| FS13 | Which output FreeShow offers toward the Blackmagic chain (NDI, second display, key/alpha) and which input Presenter uses today; FreeShow's lower third on the booth monitor only (FA-75) | FreeShow offers: NDI yes / no, second display yes / no, key/alpha yes / no  Presenter input: HDMI / NDI / other  lower third matches yes / no |
| FS14 | Compare voxxa's keys (F14 Back one, F15 HOLD, F20 STOP FOLLOWING) with FreeShow's and Presenter's shortcut lists (FA-58) | collisions: F14 yes / no  F15 yes / no  F20 yes / no |
| LR1 | Non-projected live parts-map run, in the private lab: `--dry-run` on T1 into FreeShow, then live singing with at least 2 detours, `--parts --freeshow <url> --minutes 6`, Presenter open as on a Sunday | moves ____  verified ____  mismatch ____  timeout ____  median act-to-verified ____ ms  VRAM peak ____ MiB  pass median ____ s  p95 ____ s  `evalparts.py`: ____  detours ____  wrong slides ____ (a wrong slide: its index and its `how`) |

Keep the filled sheet in `<church_root>\` as `presenter-test-card-freeshow-<date>.md`. The review file
`.10x/reviews/2026-11-29-v3e-freeshow.md` takes the same numbers.
