# Releasing voxxa (maintainers)

How a release is built, checked, published and rolled back. The workflow is
`.github/workflows/build.yml`; winget is `.github/workflows/winget.yml`.

There are two ways:

- **On GitHub** (sections 1 to 4): every system, signed when the keys are there. This is the usual way.
- **On your own PC** (section 8): one setup file for Windows, not signed.

Both end in a draft. Section 9 is the list to try on a clean PC, and section 5 is the way back.

**The rule:** a tag only ever makes a **draft**. Nobody outside the repository sees a draft.
A person publishes it by hand after checking it.

## 1. Secrets and variables (once; all optional)

Each one lights up one step; without it the step says so in the log and the build still succeeds.

**Where they go: into the environment `release`** (Settings → Environments → release), and that environment
lets only tags `v*` in ("Deployment branches and tags"). So a branch, or an old workflow file on one, cannot read a
key. A key under Settings → Secrets and variables → Actions is open to every workflow: put no signing key and no
updater key there. `WINGET_TOKEN` is the one exception: `winget.yml` has no environment, so that token stays a
repository secret.

| What | Secrets | Variables | Without it |
|---|---|---|---|
| Windows signing, SignPath Foundation (preferred) | `SIGNPATH_API_TOKEN`, `SIGNPATH_ORGANIZATION_ID` | `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_SIGNING_POLICY_SLUG` | Azure if configured, else unsigned (warning) |
| Windows signing, Azure Trusted Signing (fallback) | `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`, `AZURE_TENANT_ID`, `AZURE_CODE_SIGNING_ENDPOINT`, `AZURE_CODE_SIGNING_ACCOUNT`, `AZURE_CODE_SIGNING_CERTIFICATE_PROFILE` | | unsigned (warning) |
| Updates (all platforms) | `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | | no `.sig` files and no `latest.json`; installed copies cannot update to this release |
| winget | `WINGET_TOKEN` (classic token, `public_repo`) | | the filled manifest stays an artifact |
| macOS, Linux | `APPLE_*` (see `SIGNING.md`), `GPG_PRIVATE_KEY`, `GPG_PASSPHRASE` | | unsigned macOS / no `.asc` |

SignPath also needs, in SignPath itself: the project, a signing policy with manual approval,
and `packaging/signpath/artifact-configuration.xml` as the project's **default** artifact
configuration. All four SignPath values must be set, or SignPath is not used; likewise all
six Azure values, or Azure is not used. The log warns which values are missing.

## 2. Cut a release

**The first full release will be R101.2.** That is what people will read. Inside the files it is 101.2.0 and its tag is
`v101.2.0`, because Cargo, npm, Tauri, the updater and the workflow take three numbers and no letter.

- Where a person reads a version, the last number is left out when it is 0: 101.2.0 is R101.2, and 101.2.1 is
  R101.2.1. One before 101 is shown as it is, because old copies exist. This holds in voxxa's window, in the title and the
  text of a release and on the web page. The names of the files, `latest.json`, winget, the session log, the setup's own
  pages and Windows' list of apps say 101.2.0.
- **The numbers only ever go up.** An installed 101.2.0 takes nothing lower as an update, so there will never be a
  1.0: the next are 101.2.1, 101.3.0 and so on. An MSI takes at most 255 for each of the first two numbers.

1. The version lives in `src-tauri/tauri.conf.json` (`version`). Change it through a pull
   request, in every file that names it: `python -m unittest scripts/release/test_version.py`
   names the files that still differ. A tag must match it:
   `v101.2.0` or `v101.2.0-rc.1` both build 101.2.0. The workflow refuses any other tag.
2. After the pull request is merged, tag the merge commit on `main` and push the tag:
   `git tag v101.2.0-rc.1 <sha on main>` then `git push origin v101.2.0-rc.1`.
   A commit that is not on `main` is refused, so nothing else can be signed.
   Do not run "Build and Release" by hand on `main`: the environment `release` (section 1) lets only
   tags in, so such a run makes an empty draft and stops there.
3. Every installer carries `THIRD-PARTY-NOTICES.txt`: the licence texts of the Rust crates, whisper.cpp, ONNX Runtime and
   Silero VAD. An installer hands those programs on, and their licences ask for the text. After a change of
   `src-tauri/Cargo.lock`, make it again: `python -I scripts/release/third_party_notices.py`. The workflow refuses every
   tag when the file is not the one of today's `Cargo.lock`, or when `bundle.resources` in `tauri.conf.json` does not name it.
4. Watch the run. Jobs: **Draft release** (creates the draft; pre-release when the tag has a
   `-`), **Build - macOS (Apple Silicon)**, **Build - macOS (Intel)**, **Build - Linux**,
   **Build - Windows**, then **Updater manifest (latest.json)**.
   With SignPath configured, the Windows job waits up to one hour for you to **approve the
   signing request in SignPath**. The step "Check the finished program" in that job stops for the
   two reasons under section 8, step 4.
5. A failed job: fix forward and re-run it. Re-running reuses the same draft (assets are
   replaced). A published release is never rebuilt: the workflow stops instead.

## 3. Check the draft before publishing

- **Assets.** Windows: `voxxa_<v>_x64-setup.exe` and `voxxa_<v>_x64_en-US.msi`; macOS: two
  `.dmg` and two `.app.tar.gz`; Linux: `.AppImage` and `.deb`. With the updater key: a `.sig`
  next to each updater bundle and `latest.json`. With GPG: `.asc` files.
- **Windows signature.** The Windows job prints `Get-AuthenticodeSignature` for both
  installers; with a signing path it fails unless both are `Valid`.
- **winget.** Download the `voxxa-winget-manifest` artifact and read the three files
  (version, installer URL, SHA-256).
- **Try it on a test PC**, not the booth PC: install the NSIS installer (no administrator
  prompt when Microsoft's C++ library is there), start voxxa, and open Advanced → Settings →
  Updates. Then the list in section 9. Do not install anything on the booth PC without
  deciding to.

## 4. Publish

- **A release candidate** (`-rc.N`) can stay a draft, or be published as a pre-release for
  testers. Either way the in-app updater never offers it: the endpoint is GitHub's
  `releases/latest`, which skips drafts and pre-releases.
- **An rc installs as the final version number.** `v101.2.0-rc.1` builds 101.2.0 installers (§ 2),
  so a copy installed from an rc says R101.2, and the in-app updater never moves it to the
  final R101.2: equal is no update. A tester must install the final installer by
  hand over it. **Never put an rc on a booth PC.** If an rc ever reaches churches anyway,
  ship the final release under the next patch number, so those copies are offered it.
- **A full release:** Edit the draft → Publish. From then on, **Check for updates** in
  installed copies offers it (only to older versions). Publishing triggers `winget.yml`,
  which fills the manifest from the published installer and, with `WINGET_TOKEN`, opens a
  pull request on `microsoft/winget-pkgs`.

- **With the first full release**, change the pages that say there is no installer: `README.md` (its first lines, "What works" and "Get voxxa"),
  `docs/quick-start.md` and their tests (`tests/gui/docs.test.mjs`, `src-tauri/tests/help_bundle.rs`). The web page
  (`docs/index.html`) changes by itself; run the workflow "Deploy Website" by hand to publish it.

## 5. Roll back

- **Before publishing:** delete the draft (`gh release delete <tag> --yes`) and the tag
  (`git push --delete origin <tag>`, then `git tag -d <tag>`). No user saw anything.
- **After publishing a bad full release:** turn it back into a draft
  (`gh release edit <tag> --draft=true`) so `releases/latest` points at the previous release again and no more copies update to it.
  Copies that already updated stay on it: voxxa refuses to install an older or equal version,
  so the fix is a new, higher version. Close or ask to revert the winget pull
  request if it is still open.
- **A release from your own PC** (section 8) goes back with the same two commands. Before publishing
  there is no tag to delete. No copy got it by itself, so tell the churches you sent to it. To make the
  file again, delete `release\<v>` first. A version that was published once is never made again: raise it.
- **On a church's PC:** close voxxa and open the setup file of the version before. It says that a newer
  version is installed: choose **Uninstall before installing**, and leave **Delete the application data**
  empty, or the settings are gone. Then start voxxa and look at the songs and settings before the
  next service. So keep the setup file of every version.

## 6. Keys (custody)

- **Updater key** (minisign, key ID `84F2CD98C608E9C9`, public half in
  `tauri.conf.json` → `plugins.updater.pubkey`). The private key and its password are never
  in the repository, a chat or an issue. The build gets them from two encrypted secrets of GitHub
  Actions, `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
  - **Lost:** installed copies can no longer be updated through the app. Generate a new pair,
    put the new public key in `tauri.conf.json`, and ask churches to install the next
    release by hand once.
  - **Leaked:** delete the secret, generate a new pair, and ship the new public key in a
    release signed with the old key as soon as possible; after that, releases are signed
    with the new key only.
- **Windows code signing:** SignPath Foundation keeps the certificate's key in its HSM;
  nobody on the project has it (`docs/signing-policy.md`). Azure Trusted Signing keeps it
  in Azure; the app registration's client secret is the thing to rotate.
- **winget token:** a classic token with `public_repo` only, from the account whose fork of
  `winget-pkgs` receives the pull requests. Give it an expiry and renew it.

## 7. Whisper speed in Windows release builds

The `cmake` crate builds whisper.cpp for a Windows release without `/O2`, so Whisper runs
about 3.5 times slower. `build.yml`'s Windows job sets `CMAKE_C_FLAGS_RELEASE` and
`CMAKE_CXX_FLAGS_RELEASE` to `-MD -O2 -Ob2 -DNDEBUG` (that job only: `-Ob2` breaks gcc and
clang), and its step "Check that whisper.cpp was built with -O2" fails when they did not
take. In each tag run, that step prints the two flag lines.

The setup file from your own PC gets the same flags from its script (section 8). For any other release
build, to measure something for example, set them in Windows PowerShell from the repository root:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
. .\scripts\dev\msvc-release-flags.ps1   # this window only; `powershell -File` would lose the flags
cargo clean --manifest-path src-tauri/Cargo.toml -p whisper-rs-sys --release   # once: cargo never rebuilds whisper.cpp by itself
cargo build --release --manifest-path src-tauri/Cargo.toml
```

Run the script in every window you build from. To check a build, in Git Bash:
`bash scripts/ci/check-msvc-release-flags.sh src-tauri/target/release`.
Such a build is for the processor of your PC only: never hand it on.

## 8. The local way: a Windows setup file from your own PC

For when GitHub cannot build, or to try a change before it is merged. `scripts/release/build_local.py`
does the work with the settings of `build.yml`. It makes the setup file (`-setup.exe`) and nothing
else: no MSI, no macOS, no Linux. The file is never signed ([signing policy](signing-policy.md)).
It first compiles the small plugin that paints the setup's pages (`scripts/release/setup_look.py`), as `build.yml` does.
That takes seconds, and without the plugin there is no setup file.

**Make a release only in a clone of the repository on GitHub.** The licence promises people the source of what
they get, so the script takes a commit only when it is on `main` there. A copy of voxxa with a history of its own has
other commits, and the script stops. Only `--try` works in such a copy.

**Once, on the PC that builds.** In Windows PowerShell:

```powershell
winget install -e --id Git.Git
winget install -e --id Python.Python.3.13
winget install -e --id OpenJS.NodeJS.22
winget install -e --id Kitware.CMake
winget install -e --id LLVM.LLVM --version 20.1.8
winget install -e --id Rustlang.Rustup
winget install -e --id Microsoft.VisualStudio.2022.BuildTools
winget install -e --id GitHub.cli
```

- LLVM stands there with its exact version, because the build stops with a too new one (it did with 23.1.4). If
  this PC has one from 23 on, take it off first.
- Open **Visual Studio Installer**, press **Modify** and tick **Desktop development with C++**. Take the
  Build Tools 2022, not newer ones: the setup file asks churches for the C++ library that fits them.
- Open a new window and get voxxa. Keep the folder name short: with a long one the build stops.
  `git clone https://github.com/nategroks/voxxa C:\voxxa`

**For each release**, in Windows PowerShell:

1. Choose a day without a service. The build takes about an hour, and the PC is slow while it runs.
   The script does not start on a Sunday between 05:00 and 13:00.
2. Get the newest `main`. The version is right already: section 2, step 1.

   ```powershell
   cd C:\voxxa
   git switch main
   git pull
   npm.cmd ci   # PowerShell may refuse the short name npm
   cargo fetch --locked --manifest-path src-tauri/Cargo.toml
   ```

3. Ask whether everything is ready. It takes seconds, stops at the first thing that is wrong and says
   what to do. Do that and ask again.
   `python -I scripts/release/build_local.py --check`
4. Make the setup file: `python -I scripts/release/build_local.py`. At the end it names a new folder,
   `release\<v>`, with the setup file, its SHA-256 (`.sha256`), `THIRD-PARTY-NOTICES.txt` and
   `release-text.md`. When it stops instead, it says why, and there is no folder.
   - *A DLL that nobody has looked at:* something new in voxxa needs it. Does every church PC have it?
     The comment above `DLLS` in the script says what to ask before you add the name.
   - *Newer build tools than the library:* raise the number in `src-tauri/installer/cxx-library.nsh`
     and `cxx-library.wxs`, in a pull request.
5. Let Windows Defender look at it. Open PowerShell with **Run as administrator** for this one:

   ```powershell
   & "$env:ProgramFiles\Windows Defender\MpCmdRun.exe" -Scan -ScanType 3 -File C:\voxxa\release -DisableRemediation
   ```

   It must say that it found no threats. If it names one, stop: hand the file to nobody. If you are sure
   that it is wrong, send the file to <https://www.microsoft.com/wdsi/filesubmission> and wait for the answer.
6. Try the setup file on a clean PC: section 9, all but the first row. Do not go on with one "no".
7. Make the draft release. This is the first step that sends something, and only the project sees it:

   ```powershell
   $v = (Get-Content -Raw src-tauri\tauri.conf.json | ConvertFrom-Json).version
   $files = "voxxa_${v}_x64-setup.exe", "voxxa_${v}_x64-setup.exe.sha256", "THIRD-PARTY-NOTICES.txt" | ForEach-Object { "release\$v\$_" }
   $name = 'R' + ($v -replace '\.0$')   # people read R101.2
   gh release create "v$v" --draft --target (git rev-parse HEAD) --title "voxxa $name" --notes-file "release\$v\release-text.md" $files
   ```

   Do not push a tag yourself, before or after: a tag starts the way on GitHub, and that one puts its own
   files into your draft. The tag comes by itself when you publish.
8. Read the draft on GitHub. On the clean PC, download the setup file from it (first row of section 9)
   and compare its SHA-256 with the text: `Get-FileHash <file>`.
9. Publish it: **Edit** → **Publish release**. Section 4 holds here too, with these differences:
   - **Check for updates** offers this version to nobody: a file from your PC has no `.sig` and no
     `latest.json`. It also finds no earlier version any more, until a release from GitHub follows.
     Tell your churches yourself where the new file is.
   - "Build and Release" may start and fail with "is already published". That is right: it never
     changes a published release.
10. Keep the folder `release\<v>`. It is the way back for the version after it.

**Only to try, from a branch:** `python -I scripts/release/build_local.py --try`. It takes a commit that
is not on `main`, and makes `release\<v>-try` without a text for the release page. Never hand it on: nobody
can get the source of it, and the licence promises that.

**The voxxa that can use a graphics card:** `python -I scripts/release/build_local.py --card`. It makes
`release\<v>-card`, from any commit, and it is only to try as well. The build needs one more kit: the Vulkan SDK 1.4.363.0,
`vulkansdk-windows-X64-1.4.363.0.exe` from <https://vulkan.lunarg.com/sdk/home>. Before you open it, compare `Get-FileHash <file>`
with `94a82d378f7a5e3e54c9db7d2fb7016af136e14ac0a18dbf0f2f67a36352d141`. At the end the script asks the new
voxxa for its check of the card, with a file that is not there: it must say so and end within a minute.

## 9. Try the setup file on a clean PC

Use a PC that has never built voxxa, and never the booth PC. Use the very file that goes out.

**Windows Sandbox** is a clean Windows in a window. It comes with Windows Pro, not with Home; turn it on
under "Turn Windows features on or off". Save this as `voxxa.wsb` and double-click it. The folder is then on
its desktop, and everything in it is gone when you close it. For the row without internet write `Disable`
for `Enable`. Nobody has tried voxxa in it yet: what does not work there needs a real PC.

```xml
<Configuration>
  <Networking>Enable</Networking>
  <AudioInput>Disable</AudioInput>
  <MappedFolders>
    <MappedFolder><HostFolder>C:\voxxa\release</HostFolder><ReadOnly>true</ReadOnly></MappedFolder>
  </MappedFolders>
</Configuration>
```

**Which C++ library does this PC have?** Several rows need to know. An error means that it has none:

```powershell
Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\X64" | Select-Object Version
```

You take it away under Settings → Apps: "Microsoft Visual C++ … Redistributable (x64)". Other programs
need it too, so only on a PC for trying.

| Try | How | What must happen |
|---|---|---|
| **The download** | When the draft is there, download the file from it with a browser and open it | "Windows protected your PC". **More info** → **Run anyway** opens the setup. A PC with Smart App Control on refuses the file and has no such button: that church has to wait for a signed one |
| **No library** | A PC without it, with internet | Before voxxa's first page: "voxxa needs a free helper file from Microsoft…". **OK**, and a window with discs that turn on a line says "Testing internet connection" and "Getting the free helper file from Microsoft...". When the file is there, the first of the two goes. Then Windows asks and names Microsoft. **Yes**: Microsoft's window, then voxxa's pages, and no second question. voxxa starts. The command above shows 14.44 or higher |
| **An old library** | Install <https://aka.ms/vs/16/release/vc_redist.x64.exe> first (14.29) | The same as with no library |
| **No internet** | No library, network off | "I couldn't get the helper file from Microsoft. Check the internet, then open this file again." There is no voxxa under Settings → Apps. With the network on, opening the file again works |
| **"No" to Windows** | No library, and **No** when Windows asks | The same sentence about the internet, though the internet is fine: it is the only one there is. No voxxa is left. Opening the file again asks again |
| **Over an old voxxa** | An older voxxa with songs and settings, open on the screen. Choose **Do not uninstall** | The setup asks to close voxxa. After it Settings → Apps shows the new version once, and songs and settings are there |
| **Over an old voxxa, the other answer** | The same with **Uninstall before installing**, which is ticked already. Leave **Delete the application data** empty | The same |
| **A file that another program holds** | An older voxxa, closed. In PowerShell: `$f = [IO.File]::Open("$env:LOCALAPPDATA\voxxa\voxxa.exe", "Open", "Read", "None")`. Then the setup, **Do not uninstall** | A box names the file. It has **Retry** and **Cancel** and no "Ignore". **Retry** asks again, until you type `$f.Close()`; then the setup goes on to "voxxa is ready." Once more with **Cancel**: the setup says "Can't write" and never "voxxa is ready." The same with `uninstall.exe` in place of `voxxa.exe` |
| **Over an old voxxa, and the helper file does not come** | An older voxxa, an old library or none, network off | The sentence about the internet, before any page. The old voxxa is still under Settings → Apps |
| **No administrator** | A standard account: Settings → Accounts → Other users | With the library: no question at all, and voxxa is there for this account. Without it: Windows wants an administrator's name and password. **No** ends as above |
| **The MSI, for somebody without the rights** | A standard account, the library there. Open the `.msi` (only GitHub makes one) and let an administrator type the password | voxxa is there. It does not say that it needs a free helper file from Microsoft |
| **Without windows** | `Start-Process <file> /S -Wait`, as winget does it | With the library: voxxa is there and nothing was asked. Without it: only Windows' own question |
| **Two screens** | Two screens with different scales (Settings → System → Display). Drag the setup from one to the other on its first page, then go on to the last one and drag it back there | The mark, the wave and the picture on the last page get bigger or smaller with the page, are there once and cover nothing. All words can be read, on every page |
| **Off again** | Settings → Apps → voxxa → Uninstall | voxxa is gone, Microsoft's library stays |

After a row that installs, start voxxa and see its window open. If it does not open, restart the PC and try
once more: Microsoft's library sometimes needs that. Write it down if it did.

Write down for each row the date, the Windows version (`winver`) and yes or no. At least one PC should
have Windows 10 and one Windows 11. voxxa needs Windows 10 version 2004 or later.
