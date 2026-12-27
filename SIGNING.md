# Signing & notarization

voxxa's release builds in `.github/workflows/build.yml` are wired to sign and
notarize binaries on macOS and Windows **when the relevant secrets are
configured**. Without them, builds still succeed but produce unsigned
artifacts that trigger Gatekeeper/SmartScreen warnings.

This file documents the secrets each platform needs and the one-time setup
to obtain them. All of them go into the environment `release` of the
repository on GitHub, never beside it: `docs/RELEASING.md` section 1 says why.

## macOS — Developer ID + notarization

**Budget:** $99/yr (Apple Developer Program).

### One-time setup

1. Enroll at <https://developer.apple.com/programs/>. Individual enrollment
   typically clears in 24–48 hours; organizations need a D-U-N-S number and
   can take 1–4 weeks.
2. In the Apple Developer portal, create a **Developer ID Application**
   certificate. Download the `.cer`, install into Keychain Access, then export
   the certificate **with its private key** as a `.p12` file. Set a strong
   password.
3. In App Store Connect → Users and Access → **Integrations → App Store
   Connect API**, create a new key with **Developer** role. Download the
   `AuthKey_XXXXXX.p8` file (Apple lets you download it exactly once — save
   it). Note the Key ID and the Issuer ID.

### Secrets to set

| Secret | Value |
|---|---|
| `APPLE_CERTIFICATE` | Base64 of the `.p12` file: `base64 -i certificate.p12 \| pbcopy` |
| `APPLE_CERTIFICATE_PASSWORD` | Password you set when exporting the `.p12` |
| `KEYCHAIN_PASSWORD` | Any non-empty string; used to lock the temporary CI keychain |
| `APPLE_SIGNING_IDENTITY` | Exact identity string, e.g. `Developer ID Application: Your Name (TEAMID)` |
| `APPLE_TEAM_ID` | 10-character team ID from the developer portal |
| `APPLE_API_KEY` | Base64 of the `AuthKey_XXXXXX.p8` file: `base64 -i AuthKey_XXXXXX.p8 \| pbcopy` |
| `APPLE_API_KEY_ID` | The Key ID (e.g. `XXXXXX`) |
| `APPLE_API_ISSUER` | The Issuer ID (looks like a UUID) |

The workflow uses the App Store Connect API key path for notarization, which
is materially more reliable than the older `APPLE_ID` + app-specific-password
flow.

Each `APPLE_*` value reaches the build only when its secret is set (the step
"Apple signing values" in `build.yml`). The Tauri CLI uses
`APPLE_SIGNING_IDENTITY` whenever the variable exists, even empty, in place of
the ad-hoc identity `"-"` in `tauri.conf.json`; leaving it unset is what lets a
build without the secrets finish ad-hoc signed and not notarized
(`tests/release_config.rs` checks this).

### What macOS asks before it gives the microphone

`src-tauri/Info.plist` holds the sentences that macOS shows when voxxa asks for the
microphone and for the local network, and the service it looks for there
(`NSBonjourServices`). Tauri finds that file beside `tauri.conf.json` and puts its keys
into the app. `src-tauri/Entitlements.plist` asks for the sound input, which the hardened
runtime closes otherwise; `tauri.conf.json` names it (`tests/release_config.rs` checks both).

Nobody has seen these questions on a real Mac yet. Before the first macOS release, install
the finished app on a Mac that never had voxxa and go through the set-up guide: macOS must
ask for the microphone, the level must move when somebody speaks, and a ProPresenter on
another computer must be found.

## Windows — SignPath Foundation (primary) and Microsoft Artifact Signing (fallback)

Windows releases are signed through **SignPath Foundation** once the
project is accepted there (free for OSI-licensed projects; see
`docs/signing-policy.md`, which SignPath requires to be public). `build.yml` submits
the built NSIS and MSI installers to SignPath when the secrets
`SIGNPATH_API_TOKEN` and `SIGNPATH_ORGANIZATION_ID` and the variables
`SIGNPATH_PROJECT_SLUG` and `SIGNPATH_SIGNING_POLICY_SLUG` all exist; the
artifact configuration is `packaging/signpath/artifact-configuration.xml`.
**Microsoft Artifact Signing** below is the fallback if SignPath declines; its
scaffold runs only when SignPath is not configured and the Azure secrets exist.
Without either, the installers are unsigned and the log says so. The full
release procedure is `docs/RELEASING.md`.

### Fallback: Microsoft Artifact Signing

**Budget:** ~$120/yr (Artifact Signing Basic — $9.99/month, 5,000 sigs/month).

> **Eligibility:** Microsoft Artifact Signing (renamed from Azure Trusted
> Signing at April 2026 GA) is restricted to **US, Canadian, EU, or UK
> businesses**. Contributors outside those regions need an alternative
> HSM-backed path — SSL.com eSigner or DigiCert KeyLocker each cost
> ~$250–500/yr.

### One-time setup

1. Have an Entra ID (Azure AD) tenant. If not, sign up at portal.azure.com.
2. In the Azure portal, create an **Artifact Signing account** and a
   **Certificate Profile** under it. Note the endpoint URL, account name,
   and certificate profile name.
3. Register an Entra ID application and grant it the **Trusted Signing
   Certificate Profile Signer** role on the account.
4. Generate a client secret for the app registration. Note the Application
   (client) ID, the directory (tenant) ID, and the secret value.

### Secrets to set

| Secret | Value |
|---|---|
| `AZURE_CLIENT_ID` | App registration's Application (client) ID |
| `AZURE_CLIENT_SECRET` | App registration's client secret value |
| `AZURE_TENANT_ID` | Directory (tenant) ID |
| `AZURE_CODE_SIGNING_ENDPOINT` | e.g. `https://eus.codesigning.azure.net` |
| `AZURE_CODE_SIGNING_ACCOUNT` | Artifact Signing account name |
| `AZURE_CODE_SIGNING_CERTIFICATE_PROFILE` | Certificate profile name |

The workflow installs `trusted-signing-cli` only when all six secrets are
present and SignPath is not configured (a partial setup is named in a
warning and the build goes on unsigned), and injects a `bundle.windows.signCommand` Tauri config override
that invokes it. Builds without the secrets produce unsigned `.msi` /
`.exe` (still functional, but SmartScreen will warn).

### SmartScreen reputation

Even with signing, fresh certificates take time to build SmartScreen
reputation. Submit your first signed binary to the
[Microsoft File Submission portal](https://www.microsoft.com/en-us/wdsi/filesubmission)
to speed up trust. EV certificates (~$300–600/yr) bypass this entirely if
you're willing to absorb the cost.

## Tauri updater key pair

Required for the in-app update path even when binaries are unsigned.

```bash
npx tauri signer generate -w voxxa-updater.key
```

The command prints a public key — paste it into `tauri.conf.json` under
`plugins.updater.pubkey` (already done in this repo). The private key file
needs a password and goes into the environment `release`:

| Secret | Value |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | Contents of `voxxa-updater.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Password you set when generating |

Without these, the workflow won't be able to sign the updater manifest and
auto-updates will fail signature verification on clients.

## Linux — GPG-signed AppImage / .deb

Linux has no system-level code-signing convention, but detached GPG
signatures give downstream users a way to verify a downloaded
`.AppImage` or `.deb` came from you, not from someone in the middle.

### One-time setup

```bash
# Generate a signing key (or reuse an existing one)
gpg --full-generate-key             # pick RSA 4096, no expiry
gpg --list-secret-keys              # note the long-form key ID
gpg --export-secret-keys --armor <KEYID> > voxxa-signing.key
```

Publish the corresponding **public** key on your release page so
downloaders can verify:

```bash
gpg --export --armor <KEYID> > voxxa-signing.pub
```

### Secrets to set

| Secret | Value |
|---|---|
| `GPG_PRIVATE_KEY` | Full contents of `voxxa-signing.key` (ASCII-armored, includes BEGIN/END lines) |
| `GPG_PASSPHRASE` | The passphrase you set when generating the key |

The workflow imports the key, signs every `.AppImage` and `.deb` with
detached ASCII-armored signatures, and ships the `.asc` files alongside
the binaries. Verification on the user side:

```bash
gpg --import voxxa-signing.pub
gpg --verify voxxa_0.1.0_amd64.AppImage.asc voxxa_0.1.0_amd64.AppImage
```

Without these secrets the workflow still produces the artifacts — they
just go out unsigned.

## Total realistic cost

- Apple Developer Program: **$99/yr**
- Windows: **$0** with SignPath Foundation; **~$120/yr** if the Microsoft Artifact Signing fallback is needed
- **Total: ~$99/yr** with SignPath, **~$219/yr** with the fallback

Swap Artifact Signing for an EV cert (immediate SmartScreen trust) and
the total climbs to ~$400–700/yr.
