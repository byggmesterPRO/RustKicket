# Changelog

All notable changes to RustKicket are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and version numbers follow
[Semantic Versioning](https://semver.org/). Each version's section is copied as-is into the GitHub release notes.

New changes go under `## [Unreleased]`, in the matching section: **Added**, **Changed**, **Fixed**, **Removed**,
**Security**. A line describing a change that breaks earlier behaviour starts with `**BREAKING:**`. Making a release:
[docs/GELISTIRME.md](docs/GELISTIRME.md#sürüm-çıkarma).

## [Unreleased]

### Changed

- Lighter playback: while a stream plays, the window is now redrawn once per video frame instead of about twice,
  and the chat only lays out the messages that are on screen. Every frame is still shown.
- Much lower CPU use while the window is minimized during playback (sound keeps playing; the picture is resumed
  as soon as the window is restored).

### Fixed

- Settings are now saved in the background and flushed to disk safely, so a crash or power cut cannot leave a broken
  settings file. A settings file that cannot be read is kept as `ayarlar.json.bozuk` instead of being overwritten.

## [0.3.1] — 2026-12-14

### Fixed

- Bug fixes and stability improvements.

## [0.3.0] — 2026-12-13

### Added

- Windows installer: each release now also ships `RustKicket-X.Y.Z-setup.exe`. It needs no administrator rights,
  installs to your user folder, adds Desktop and Start menu shortcuts and appears in Installed apps. Installing over an
  earlier version keeps your settings and sign-in. When you uninstall, it asks whether to also delete your settings
  and sign-in data. The zip package is still available.
- Settings → About has action buttons under the header. Release notes, Source code and Report an issue open in your
  default browser. "Copy system info" copies a detailed diagnostic report for bug reports: app version and build,
  install type, Windows version, architecture, Rust compiler, GStreamer and WebView2 versions, display, memory use,
  connection status (Kick account, stream list, chat, video, update check) and basic settings. The report contains no
  account name, computer name or folder paths.
- The Kick cookie banner no longer appears in the sign-in and channel page windows. It is hidden, not accepted.

### Changed

- Settings → About is tidier: the "Check for updates" button lines up with the text above and below it and looks like
  a button, the green strip above the header card is gone, the last highlight card spans the full width, the section
  heading reads "Overview", and the description is shorter and more factual.
- The version number now appears only in the About header badge and the update card; it was removed from the
  Settings footer and the legal note.
- Settings → Appearance is tidier: the three theme buttons have the same width, theme descriptions sit in a neat card
  with aligned rows, the AMOLED Black description is clearer, the redundant "Applied immediately and remembered" note
  is gone, and the interface scale card's value, badge and −/+ buttons line up.
- The Settings window is more polished and consistent: a narrower side menu gives the content more room, the title bar
  is more compact, every tab uses the same card style, corner radius and section spacing, description text is easier
  to read, unselected choice buttons have a subtle outline, the interface scale slider is slimmer with a solid green
  handle, the scroll bar is thinner, and the window shrinks to fit small screens and large interface scales.
- The update card in Settings → About has more space between the status line, the button and the checkbox.
  "Check for updates" now has a refresh icon.
- Settings icons are more consistent: General uses a gear and Video a play icon. About sits in its own group, apart
  from the settings tabs.

### Removed

- The Close bar at the bottom of the Settings window; close it with the × button in the top-right corner. The freed
  space goes to the settings content.

### Fixed

- The bottom of every Settings tab is no longer cut off, and cards no longer touch the scroll bar.

## [0.2.2] — 2026-12-13

### Fixed

- On the first launch of a freshly downloaded package, picking a stream froze the window: while Windows scans the new
  video files, preparing the video component can take up to a minute, and the interface waited for it. The window no
  longer freezes; it shows "Preparing the video component…" and the stream starts on its own when ready.

## [0.2.1] — 2026-12-13

### Fixed

- The update check no longer stops when it hits GitHub's hourly request limit ("Server 403"): the latest version is
  read from the GitHub releases page and the package is still verified with SHA-256 before installing. Release notes
  are not shown in this case.

## [0.2.0] — 2026-12-13

### Changed

- **BREAKING:** Cleaner app folder: the sign-in window's program moved into the `lib` folder, so `rustkicket.exe` is
  the only program in the main folder. Version 0.1.0 does not recognise the new layout, so it cannot update itself to
  this version; download and install it once from the Releases page on GitHub. Later updates work from inside the app
  again.
- The sign-in window's browser data is kept in `%LOCALAPPDATA%\RustKicket\giris-penceresi` instead of the app folder;
  existing data is moved there on first launch and the Kick session is kept.

## [0.1.0] — 2026-12-13

First release: Browse, watching streams, chat, sign-in with a Kick account, followed channels, 3 themes, 6 languages.

### Added

- Windows package that needs no installation; GStreamer is included.
- Exe icon and version information.
- Log and crash log: `%APPDATA%\RustKicket\gunlukler`.
- Update check (Settings → About → Updates): new versions are checked on GitHub and their release notes are shown in
  the app; the package is downloaded, verified and installed with one click. Settings and the session are kept.
  The automatic check runs at most once a day and can be turned off.
