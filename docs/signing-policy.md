# Code signing policy

No release has been signed yet. From the first signed release on, this is the rule.

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/).

## What is signed

Only Windows installers and executables built by this repository's GitHub Actions
workflow (`.github/workflows/build.yml`) from source in
[nategroks/voxxa](https://github.com/nategroks/voxxa). Nothing built on a personal
machine is ever signed. Each signed file carries product name **voxxa** and the version
of the release it belongs to.

Microsoft Store packages are signed by Microsoft during Store certification, not under
this policy. macOS builds are signed with an Apple Developer ID, also not under this
policy.

## When something is signed

1. A release is cut by pushing a tag `vMAJOR.MINOR.PATCH` (or a release candidate,
   `vMAJOR.MINOR.PATCH-rc.N`) that points at a commit on `main`. The build workflow
   refuses a tag whose commit is not on `main`, so nothing else is signed.
2. Changes reach `main` only through pull requests with passing CI
   (fmt, clippy, tests, licence and advisory checks).
3. The tag triggers the build workflow, which builds on GitHub-hosted runners and
   submits the unsigned installers to SignPath. The signed installers go into a
   **draft** release that no user can see until a maintainer publishes it by hand.
4. An approver reviews the signing request in SignPath and approves it by hand. Every
   release needs a fresh manual approval; there is no automatic signing.

## Team roles

| Role | Who | What they may do |
|---|---|---|
| Authors (committers) | [@nategroks](https://github.com/nategroks) | Merge to `main` |
| Reviewers | [@nategroks](https://github.com/nategroks) | Review pull requests from anyone who is not a committer |
| Approvers | [@nategroks](https://github.com/nategroks) | Approve each signing request in SignPath |

Everybody on the team is in this table; a change to the team changes the table.

Pull requests from outside contributors, including code drafted with AI assistants,
are reviewed by a reviewer before merging. Every team member must use multi-factor
authentication on GitHub and on SignPath.

## Keys

The signing certificate's private key is held by SignPath Foundation in a hardware
security module. No member of this project has access to it or a copy of it. The
separate Tauri updater key (which lets the app verify its own updates) is never in the
repository. The build gets it from an encrypted secret of GitHub Actions.

## Privacy

This program will not transfer any information to other networked systems unless
specifically requested by the user or the person installing or operating it. In
particular:

- Audio is processed on the computer running voxxa and is never uploaded.
- Speech-recognition models are downloaded from
  [Hugging Face](https://huggingface.co/ggerganov/whisper.cpp) only when the user presses
  **Download**, in the set-up guide or in the Models tab. Hugging Face's [privacy policy](https://huggingface.co/privacy)
  applies to that download.
- A plan is loaded from Planning Center, and an old hymn is looked up on Hymnary.org, only when
  the user asks for it. voxxa sends the search words, or the user's own access token
  and the plan's number. It never sends what it heard.
- voxxa talks to the slides app that the user chose, on this PC or on the local network. In the
  set-up guide, and when the user presses **Auto-detect**, it looks for slides apps in both places.
- Update checks happen only when the user presses **Check for updates** (Advanced →
  Settings), never automatically and never while voxxa is listening. A check fetches
  `latest.json` from GitHub Releases; an update is installed only after the user confirms.
  GitHub's
  [privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)
  applies.

## Uninstalling

Use **Settings → Apps → Installed apps → voxxa → Uninstall**, or run `uninstall.exe`
in the install folder. What voxxa keeps stands in three other folders:

| Folder | What is in it | What removes it |
|---|---|---|
| `%LOCALAPPDATA%\com.voxxa.app` | the settings, the password of FreeShow and the ID and secret of Planning Center if you typed them in, the recent sets with their words | the uninstaller, if you tick its box **Delete the application data** |
| `%APPDATA%\voxxa` | the sets with their words, session logs, reports, voice models | you, by hand |
| `%LOCALAPPDATA%\voxxa-church` | what the church kit keeps, and the framework files | you, by hand |

- **A PC that stays:** leave the box empty and delete nothing. The next voxxa on this PC finds
  everything again.
- **A PC that leaves the church:** first copy the songs you need to another place. Then tick the
  box, and delete the other two folders by hand. If your church folder stands somewhere else,
  `church.json` in `%APPDATA%\voxxa` says where: look before you delete.
