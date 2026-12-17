# Changelog

All notable changes to RustKicket are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and version numbers follow
[Semantic Versioning](https://semver.org/). Each version's section is copied as-is into the GitHub release notes.

New changes go under `## [Unreleased]`, in the matching section: **Added**, **Changed**, **Fixed**, **Removed**,
**Security**. A line describing a change that breaks earlier behaviour starts with `**BREAKING:**`. Making a release:
[docs/GELISTIRME.md](docs/GELISTIRME.md#sürüm-çıkarma).

## [Unreleased]

### Added

- Browse → Categories now lists every category on Kick, not just the most popular ones: more load as you scroll
  down, and the search box searches all of Kick's categories.
- A category's page shows its follower count and tags, as on kick.com.

### Changed

- Browse → Categories has a new card design: the viewer count sits on the cover, with the category's tags below the
  name. The language filter was removed from this screen; it is still available inside each category.
- The chat panel header is simpler: it is titled "Chat", the close (X) button is replaced by a collapse button on
  the left, and the "Live" label is gone (the connection status only appears while the chat is not connected).

### Fixed

- Browse → Categories now shows the same viewer counts as kick.com.

## [0.4.1] — 2026-12-15

### Fixed

- Stability improvements.

## [0.4.0] — 2026-12-15

### Changed

- Performance improvements.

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
