# FreeShow source notes: the facts V3e, V8b and the bindings rely on

Public facts about a public, GPL-3.0 program (`github.com/ChurchApps/FreeShow`). No code is copied; each row cites a
commit and `file:line`. Written by V3e (agent half), 2026-11-29. Origin: `reviews/2026-11-26-r2-42-architect.md` § 1
(read at commit `c84386f3`, 2026-11-26). **Re-checked 2026-11-29 in a shallow clone: its `HEAD` is still `c84386f3`
(committed 2026-11-26)**, so every line below was read again at that commit. Where r2-42 was off by one line, this
file has the corrected number. All rows are (cited) from source; none is measured on a live install until the
founder's probe rows (`reviews/2026-11-29-v3e-freeshow.md`). Paths: `E` = `src/electron/`,
`F` = `src/frontend/components/`.

| # | Fact | Where (commit `c84386f3`) |
|---|---|---|
| 1 | The REST server takes the request body whole as the action object; the fields are read at its top level. A `?action=…&data={…}` query is a fallback. | `E utils/api.ts:141` (`req.body`), `:143-149` (query fallback), `:151` (`receivedData`) |
| 2 | The renderer calls `API_ACTIONS[id](data)` with that same object; the handlers read `data.showId`, `data.layoutId`, `data.index`, `data.id`. A `data` wrapper is never read, so `{"action":…,"data":{…}}` moves nothing. | `F actions/api.ts:448-464` (`triggerAction`), `:245` (`index_select_slide`), `:247` (`id_select_group`); `F actions/apiHelper.ts:197-208` |
| 3 | Index is 1-based on the wire: the renderer subtracts 1 from any `index` field. `index: 0` becomes -1 and selects nothing. | `F actions/api.ts:454-455` |
| 4 | `get_output` returns the stored output object (`slide: {id, layout, index, line}`, 0-based `index`). | `F actions/api.ts:415`; `F actions/apiGet.ts:37-40`; stored by `F actions/apiHelper.ts:242-253` (`setOutput("slide", {id, layout, index, line: 0})`) |
| 5 | A getter's reply is `{...request, data: <result>}`; the REST layer polls for it every 50 ms for up to 10 s. | `F actions/api.ts:464`; `E utils/api.ts:261` (`returnId` for `get_*`), `:267` (50 ms, 10 s), `:274-280` |
| 6 | Without `showId`, a jump targets the show open in the editor (`"active"`), not the show on the output; with `showId` it loads that show first. | `F actions/apiHelper.ts:198` (`loadShows`), `:200-202` (`_show(data.showId \|\| "active")`, layouts `"active"`) |
| 7 | Every non-getter, and any unknown action, answers 204, whether or not anything moved. A bad index or show only raises a toast in the app. | `E utils/api.ts:152-156` (204 at `:154`); `F actions/api.ts:457` (unknown action logs only); `F actions/apiHelper.ts:203`, `:206` (toasts) |
| 8 | A locked output turns `index_select_slide`, `id_select_group` and the group player into no-ops, with no error. | `F actions/apiHelper.ts:69`, `:243`; `F helpers/showActions.ts:623` |
| 9 | `id_select_group` takes a global group key from FreeShow's group store, collects the slides whose `globalGroup` equals it, and plays the first one after the current index, else wraps to the first. It cannot address "verse 3". | `F actions/apiHelper.ts:68-91`; `F helpers/showActions.ts:622-661` |
| 10 | The default group keys are `break, bridge, chorus, intro, outro, pre_chorus, tag, verse`. | `E data/defaults.ts:5-14` |
| 11 | Planning Center and ChurchApps imports set `globalGroup` to the lower-cased section label (keys like `verse 1`, not in the default store), so `id_select_group` finds nothing on such shows. | `E contentProviders/planningCenter/request.ts:1102`; `E contentProviders/churchApps/ChurchAppsShowBuilder.ts:84` |
| 12 | `name_select_slide` and `name_select_show` match names loosely (closest match), so they are not deterministic enough to follow with. | `F actions/apiHelper.ts:210-240` (`selectSlideByName`; `sortByClosestMatch` at `:229`), `:45-50` (`selectShowByName`); `F actions/api.ts:228`, `:246` |
| 13 | The text-bearing getters: `get_output_slide_text` returns the live slide's words, `get_output_group_name` the group label; `get_plain_text`, `get_show` and `get_slide` return show content. voxxa never calls them. | `F actions/api.ts:407` (`get_show`), `:412` (`get_plain_text`), `:416-417`, `:438` (`get_slide`); `F actions/apiGet.ts:42-48`, `:50-56` |
| 14 | The password is optional: `checkAuth` accepts everything when none is set. The token is read from `Authorization: Bearer …`, the `authorization` and `x-api-key` headers, the query string and body fields (`auth`, `password`, `token`, `key`, `apiKey`, `authKey`). The 401 reply is JSON `{status: 401, error: "Unauthorized"}`. | `E utils/api.ts:17-38` (`:38` `checkAuth`), `:135-136` |
| 15 | All three servers listen on every interface: REST `app.listen(PORT)` with no host, the WebSocket server `http.createServer(app).listen(PORT)` with `cors: {origin: "*"}`, OSC on the wildcard address (the all-zero host). The same Express app answers on both ports ("works with 5505 as well"). | `E utils/api.ts:121`; `:54-57`, `:65`; `:198`; `:39-48` |
| 16 | The default output text transition is a 500 ms sine fade (media 800 ms); voxxa sends no write action and never changes it. | `src/frontend/stores.ts:245-248` |
| 17 | `id_select_show` takes `{id}`; `restore_output`, `next_slide` and `previous_slide` take no fields. | `F actions/api.ts:227`, `:251`, `:242-243` |

## What changed since r2-42

Three line numbers moved by one or two: fact 3 is `api.ts:454-455` (r2-42: 453-454), fact 7's 204 block is `:152-156`
with `res.status` at `:154`, and fact 4's stored output is `apiHelper.ts:242-253`. No fact changed. The facts r2-42
marked (measured) are source reads, not live measurements; the live numbers are the founder's V3e rows.

## Not read

FreeShow's data folder, its settings file, its show files and any user data: never opened (CLAUDE.md, V3e safety lines).
