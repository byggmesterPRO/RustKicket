# Contributing

1. Set up the development environment: [docs/GELISTIRME.md](docs/GELISTIRME.md) (in Turkish; in short, run
   `araclar\gelistirme-ortami-kur.ps1` once, then build with `araclar\derle.ps1`).
2. Run `cargo test` after your change; all tests must pass.
3. Describe every user-visible change in one plain sentence in `CHANGELOG.md` under `## [Unreleased]`.
   Do not change the version number; `araclar/surum.ps1` updates it when a release is made.
4. In the pull request, briefly explain what you changed and why.

Principles:

- No telemetry, analytics, ads or tracking code. Any request to a new server must be added to the allow list in
  `app/tests/gizlilik.rs` together with the reason.
- Passwords, tokens and user messages are never written to the log.
- Code that bypasses Cloudflare or similar access controls is not accepted.
- New interface text is added in all 6 languages (a missing translation is a build error).

When reporting a bug, you can attach the relevant log from `%APPDATA%\RustKicket\gunlukler`. Look through it before
sharing: it contains the names of the channels you watched.
