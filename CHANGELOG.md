# Changelog

All notable changes to RustKicket are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and version numbers follow
[Semantic Versioning](https://semver.org/). Each version's section is copied as-is into the GitHub release notes.

New changes go under `## [Unreleased]`, in the matching section: **Added**, **Changed**, **Fixed**, **Removed**,
**Security**. A line describing a change that breaks earlier behaviour starts with `**BREAKING:**`. Making a release:
[docs/GELISTIRME.md](docs/GELISTIRME.md#sürüm-çıkarma).

## [Unreleased]

### Added

- Settings → About has a new "Links and support" row: GitHub Repository, Release Notes and Report an Issue open in
  your default browser, and "Copy System Info" copies the app version, Windows version and video component details to
  the clipboard for bug reports (no account or personal information).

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
