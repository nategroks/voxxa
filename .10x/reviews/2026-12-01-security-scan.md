# Claude Security scan of main 808274b (2026-12-01)

Whole-repository scan at medium effort, run by the orchestrator from the main session on the read-only worktree
`C:\dev\lookback-ro` (main 808274b, clean). Report products (local only, behind their own `.gitignore`, never committed):
`CLAUDE-SECURITY-20261130-235222/CLAUDE-SECURITY-RESULTS.md`, `.jsonl`, `.sarif` and the revision stamp, in the session's
start folder on the booth PC. Duration 21,351 s (measured). Verification status: **verified** (stamped by the renderer);
78 of 78 researchers returned; 15 components, 8 areas set aside with reasons (records, docs, kit, fixtures, generated
files, lockfiles); 45 reports → 38 candidates → 8 confirmed by at least 2 verifiers (7 reported, 1 merged). A redaction
agent was asked to look for credential values in the three report files (a model's best effort, not a guarantee).

The scan reads code; it never builds, tests or runs it. Every finding is derived from reading (cited), not demonstrated.
Fixes below are the report's own, marked "not verified" there.

## Findings (0 critical, 0 high, 2 medium, 5 low)

| # | Sev | Where | What | Fix (not verified) | Votes |
|---|---|---|---|---|---|
| F1 | MEDIUM | `.github/workflows/ci.yml:45` (CWE-829) | Six `uses:` refs in ci.yml float (`@master`, `@v2`, `@v4`); a compromised action on a `push: main` run could write a `src-tauri/target` cache that build.yml's SHA-pinned release jobs restore (build.yml:162-165, 359-362) and sign with the updater key (build.yml:274). `release_actions_are_pinned_to_full_commit_shas` covers only build.yml and winget.yml. | Pin every `uses:` in ci.yml, pages.yml, full-eval.yml to a full SHA and extend the pinning test to every workflow; stop restoring a build cache in release jobs, or key it to `github.run_id`; Dependabot `github-actions`. | 2/3 |
| F2 | MEDIUM | `src-tauri/src/transcription/mod.rs:314` (CWE-494) | Whisper models are fetched from the unpinned `main` revision on Hugging Face with no hash, no timeout, no size cap, default redirects; the file is then parsed by native whisper.cpp. full-eval.yml pins MODEL_SHA256 for tiny; the app does not. | Ship a SHA-256 per model, hash while writing `.part`, refuse the rename on mismatch; pin a revision; timeout and max size; https-only redirects. | 2/2 |
| F3 | LOW | `src-tauri/src/http_api/mod.rs:110` (CWE-613) | `HttpApiServer::stop` aborts only the accept loop; axum 0.7 connection tasks keep serving the old token on open keep-alive connections after stop or token rotation. | `with_graceful_shutdown`, or check token/enabled against live shared state per request; header-read and idle timeouts. | 2/2 |
| F4 | LOW | `src-tauri/src/http_api/mod.rs:178` (CWE-307) | No throttle or lockout on 401s; an operator-typed 16+ character token can be guessed at loopback speed from any local account. Generated 128-bit tokens are out of reach. | Throttle or close on failure; refuse low-entropy operator tokens, or always generate. | 2/2 |
| F5 | LOW | `src-tauri/src/presenters/openlp_v2.rs:163` (CWE-319) | OpenLP Basic-auth credentials sent over plain http to any non-loopback host on the first probe, with no UI warning (ADR-025 § 6 says such hosts must warn). | Cleartext warning when host is not loopback; https with cert validation if OpenLP gains TLS; document. | 2/3 |
| F6 | LOW | `src-tauri/src/presenters/opensong.rs:106` (CWE-319) | OpenSong API key sent as cleartext Basic auth over plain http to an unverified host. | Same as F5. | 2/2 |
| F7 | LOW | `src-tauri/src/discovery/mod.rs:264` (CWE-346), also `src/simple/firstrun.js:88` | Unverified mDNS announcements are listed as "ProPresenter on <host>" without the REST probe the module header promises; a LAN host can plant a look-alike that the operator picks and that the first-run wizard persists. | Probe each mDNS address before listing; require a real `/v1/version` name; label mDNS hits distinctly; confirm before persisting a non-loopback host. | 2/3 |

Twenty-one further places the researchers noted were not followed up (the report's Coverage section names them); a scan
of that code alone would take a closer look. F1 lands beside the look-back's FA-88 (branch protection) and FA-89
(tag-only release environment); F2 touches V3's model handling; F3 and F4 touch the V13a routes; F7 touches V10/V14's
first-run flow.

## Proposed tickets (for the FA-02 batch, numbers and file:line only)

- SEC-01 (F1): pin ci.yml / pages.yml / full-eval.yml actions to full SHAs; extend the pinning test; release jobs do not restore a cross-workflow build cache. Row: none (workflows + `release_config.rs` test).
- SEC-02 (F2): per-model SHA-256 and revision pin in `transcription/mod.rs`; client timeout and size cap. Row: recognizer (≈ 25 lines, estimate).
- SEC-03 (F3): graceful shutdown of the loopback API on stop or token rotation. Row: wiring (≈ 10 lines, estimate).
- SEC-04 (F4): failed-auth throttle; generated-token-only or entropy check. Row: wiring (≈ 15 lines, estimate).
- SEC-05 (F5, F6): non-loopback cleartext warning for OpenLP and OpenSong (one sentence in the GUI; ADR-025 § 6). Row: GUI (≈ 6 lines, estimate).
- SEC-06 (F7): REST-probe mDNS hits before listing; stricter `/v1/version` check; distinct label; confirm before persisting. Row: presenters ≈ 20, GUI ≈ 10 (estimates).

Founder decision: **FA-98** — order and timing of SEC-01…SEC-06. Recommended: SEC-01 now with FA-88/FA-89 (same PR
family, no product code), SEC-02 before the next rc (installer users download models), SEC-03/04 with V13s, SEC-05 with
V14, SEC-06 with V14's first-run work. None blocks the shadow Sundays on Presenter.
