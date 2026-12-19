<div align="center">

# RustKicket

**A lightweight, fast and privacy-respecting Windows desktop client for Kick.**

**English** · [Türkçe](README.tr.md) · [Español](README.es.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Language](https://img.shields.io/badge/language-Rust-B7410E?logo=rust)
![License](https://img.shields.io/badge/license-MIT-green)
![Telemetry](https://img.shields.io/badge/telemetry-none-brightgreen)
[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/rustkicket/)

[Features](#features) · [Installation](#installation) · [Account options](#account-options-optional) ·
[Privacy & security](#privacy--security) · [Building](#building-from-source)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/showcase-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/showcase-light.png">
  <img alt="RustKicket: a lightweight, fast and privacy-respecting desktop client for Kick. No account needed, zero telemetry, 100% Rust, open source." src="docs/images/showcase-dark.png" width="100%">
</picture>

> [!NOTE]
> RustKicket is an independent project. It is not an official Kick product and is not affiliated with Kick.

## Why RustKicket?

- **No account needed.** Open a stream and watch. Signing up, signing in or configuring anything is never required.
- **Lightweight.** Written entirely in Rust; no browser engine runs inside the main app.
- **No ads, no telemetry.** The app only talks to Kick's servers (plus GitHub for the optional update check), and every test run checks this automatically.
- **Your password never enters the app.** If you choose to sign in, you do it on Kick's own page, in a separate window.

## Features

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/features-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/features-light.png">
  <img alt="Features: browse, watch, read chat, local favorites, themes and six languages work without an account; sending messages and the Kick follow list need an optional sign-in." src="docs/images/features-dark.png" width="100%">
</picture>

| Area | What you get | Account needed? |
|---|---|---|
| **Browse** | Live streams and categories, channel search, language filter, sorting, live preview on cards | No |
| **Watch** | Quality selection, theater mode, fullscreen, Stable / Low latency mode, audio-only mode | No |
| **Read chat** | Badges, emotes, chat rules; closing chat fully disconnects it | No |
| **Local favorites** | Save channels with the star button; the list is kept only on this computer | No |
| **Send chat messages** | Chat with your Kick account | Yes ([optional](#account-options-optional)) |
| **Kick follow list** | Channels you follow on Kick and their live status; follow / unfollow with Kick's own button | Yes ([optional](#account-options-optional)) |
| **Appearance** | Three themes (AMOLED Black, Dark, Light), 70–130% interface scale | No |
| **Languages** | English, Türkçe, Español, Português, Русский, العربية | No |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/themes-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/themes-light.png">
  <img alt="Themes and languages: AMOLED Black, Dark and Light themes, 70–130% interface size, six languages." src="docs/images/themes-dark.png" width="100%">
</picture>

## Installation

**Requirements:** Windows 10 or 11 (64-bit). Signing in with a Kick account also needs Microsoft Edge WebView2,
which comes preinstalled on Windows 11.

1. Download `RustKicket-<version>-windows-x64.zip` from the [Releases](../../releases) page.
2. Extract the zip to any folder.
3. Run `rustkicket.exe`.

There is no installer. The GStreamer components needed for video are included in the package. To uninstall, simply
delete the folder. To remove your personal data as well, see [Where is data stored?](#where-is-data-stored)

## Account options (optional)

RustKicket has three levels of use. The default needs no account; the other two are entirely optional and can be
turned on or off at any time.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/account-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/account-light.png">
  <img alt="Account options: Guest (default), Kick account (optional) and your own developer app (advanced), plus how Kick sign-in works in a separate window." src="docs/images/account-dark.png" width="100%">
</picture>

### 1. Without an account (default)

Nothing to set up. Browsing, search, watching, reading chat, local favorites and all settings work without an
account. At this level no session data is stored on your computer.

### 2. Sign in with your Kick account

**What it adds:** sending chat messages, your Kick follow list, following / unfollowing on Kick.

**How it works:**

- When you click **Sign in with your Kick account**, Kick's real sign-in page opens in a separate window. You type
  your password and two-factor code directly into Kick.
- Once you are signed in, that window and the browser process behind it close completely.
- The app only receives the session key Kick issues after sign-in. It is stored encrypted in Windows Credential
  Manager.
- When you **Sign out**, the session key, the sign-in window's cookies and the local copy of your follow list are
  deleted.

### 3. Your own developer app (advanced)

Most users don't need this. If you have created your own Kick developer app, you can enter its details to load
lists from Kick's official API and sign in through official OAuth.

1. Create a developer app on Kick and set its redirect URL to:
   `http://localhost:53682/callback`
2. In RustKicket, open **Settings → Account**, expand the **Advanced** section and enter your **Client ID** and
   **Client Secret**.

| Detail | Value |
|---|---|
| Sign-in method | OAuth 2.1 (Authorization Code + PKCE) |
| Requested scopes | `user:read`, `chat:write` |
| Client Secret | Kept in Windows Credential Manager; never written to the settings file or logs |
| Access token | Memory only; the refresh token is kept in Credential Manager |

You can remove these details at any time from **Settings → Account**; the app goes back to working without an
account.

## Privacy & security

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/privacy-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/privacy-light.png">
  <img alt="Privacy and security: RustKicket connects only to Kick's servers, with no analytics, ads, crash reports or trackers, and the privacy tests check this on every run." src="docs/images/privacy-dark.png" width="100%">
</picture>

- **No telemetry.** No analytics, crash reporting, ads or tracking code. Every `cargo test` run checks the
  dependencies and every network address in the source code ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Kick only.** The app connects only to Kick's servers (including its video and image servers). The one exception is the update check: it asks GitHub for the latest version number and notes, sends nothing about you, runs at most once a day and can be turned off in Settings → About.
- **No passwords.** Sign-in happens on Kick's own page, in a separate process.
- **Secrets stay protected.** Session keys and the Client Secret are stored only in Windows Credential Manager;
  they are never written to the settings file, logs or error messages.
- **Access protections are respected.** No attempt is made to bypass Kick's bot or access protections (Cloudflare,
  Kasada). Protected actions are performed on Kick's own page.
- **No embedded keys.** The source code contains no API keys. Your own developer app details stay on your computer.

If you find a security issue, please report it privately to the repository owner instead of opening a public issue.

### Where is data stored?

| Location | Contents |
|---|---|
| `%APPDATA%\RustKicket` | Settings and local database (favorites, local copy of the follow list) |
| `%APPDATA%\RustKicket\gunlukler` | Logs (last 7 days) and `cokme.log` (crash log) |
| `%LOCALAPPDATA%\RustKicket` | Image cache (up to 40 MB) |
| Windows Credential Manager | Entries named `RustKicket/…`: session key, Client Secret (only if used) |

> [!TIP]
> You can attach a log file when reporting a bug. Take a look before sharing it: it contains the names of the
> channels you watched.

### Advanced configuration

Some internal addresses on Kick's website can change without notice. If that happens, they can be updated without
rebuilding the app by using a `%APPDATA%\RustKicket\uclar.json` file. The file is optional; only the fields that
change need to be written, and addresses outside Kick are ignored:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Building from source

**Requirements:** Rust (MSVC), Visual Studio Build Tools (C++) and the GStreamer development files.
This script installs whatever is missing:

```powershell
.\tools\setup-dev.ps1
```

| Command | What it does |
|---|---|
| `cargo run` | Runs the development build |
| `cargo test` | Unit tests and the privacy check |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Build without video (no GStreamer needed) |
| `.\tools\build.ps1 -Test -Paket` | Test + build + distribution package (`dist\*.zip`) |

The developer documentation and source code comments are in Turkish.
More: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) · Code structure: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) ·
Contributing: [CONTRIBUTING.md](CONTRIBUTING.md) · Changelog: [CHANGELOG.md](CHANGELOG.md)

### Project layout

```
app/          Main application (src: source, tests: tests, assets: fonts and icon)
login-helper/ Sign-in window helper (separate program; runs only while signing in)
tools/        Build, packaging and measurement scripts
docs/         Documentation and test results
```

## License

The source code is licensed under [MIT](LICENSE). Bundled components (GStreamer, FFmpeg, fonts and others) are
subject to their own licenses: [docs/THIRD-PARTY-LICENSES.md](docs/THIRD-PARTY-LICENSES.md).
