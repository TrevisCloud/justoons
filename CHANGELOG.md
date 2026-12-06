# Changelog

All notable changes to Justoons are recorded here, with one entry per release.

## Unreleased

### Added

- Repository skeleton: folder layout, license, README, contributing and privacy notes, pull request template and Git workflow guide.
- Rust workspace in `core` with the `justoons-core` crate, which exposes `version()`.
- CI for the core: format check, lint, tests and a dependency license check.
- Bindings pipeline: UniFFI generates Swift and Kotlin for `version()` with `cargo bindgen swift` and `cargo bindgen kotlin`.
- Android app shell: a Jetpack Compose app that loads the Rust core and shows its version, built and tested in CI.
- Pinned versions: the Rust toolchain in `rust-toolchain.toml`, and a table of every pinned version in the README.
- Architecture notes in `docs/ARCHITECTURE.md` and a decision record for each choice in `docs/decisions`.
- Decoder in the core: opens MP3, FLAC and WAV files and decodes them to PCM, with gapless trimming for MP3. Not yet used by the apps.
- iOS app shell: a SwiftUI app that loads the Rust core and shows its version, with a script that builds the core for iOS.
