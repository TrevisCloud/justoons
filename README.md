# Justoons

A free, offline music player for iOS and Android that plays the audio files you already own.

**No ads. No account. No tracking.** The source code is public, and the app makes no network calls except Wi-Fi transfer on your own local network.

> **Status:** early development. Nothing is playable yet. The [roadmap](#roadmap) shows what is built and what comes next.

## Screenshots

Screenshots will be added once the first screens exist.

## Features

Every feature below is planned for the first release. The [roadmap](#roadmap) gives the order and shows what is built.

### Core

- Library scan of the device's music, with search
- Folder browsing
- Playlists: create, edit, reorder, delete
- Play queue
- Equalizer
- Lyrics, read from embedded tags and from `.lrc` files stored beside the track
- Background playback with lock-screen and notification controls

### Standout

- Gapless playback
- High-resolution output
- Automatic tag and album-art cleanup
- Wi-Fi transfer: upload music from a computer's browser on the same network, with no cable and no cloud
- Sleep timer
- A-B loop
- Speed control without pitch change

### Supported formats

| Format | Decoder | Note |
| --- | --- | --- |
| MP3 | Symphonia | Gapless |
| WAV | Symphonia | Gapless |
| FLAC | Symphonia | Gapless |
| OGG Vorbis | Symphonia | Gapless |
| ALAC | Symphonia | Gapless at codec level; ALAC inside M4A goes through the platform decoder |
| AIFF | Symphonia | Gapless |
| AAC, M4A, MP4 audio | Platform decoder | Symphonia's AAC decoder and MP4 demuxer are not gapless, and it does not support HE-AAC |
| Opus | Planned after release | Needs a third-party adapter that wraps libopus |

An MP4 video file is supported by playing its audio track only.

## Tech stack

| Piece | Technology | Why |
| --- | --- | --- |
| Core | Rust | One implementation of decoding, library and DSP logic shared by both platforms |
| Decoding | [Symphonia](https://github.com/pdeljanov/symphonia) | Pure Rust decoder and demuxer with gapless support for most formats |
| Bindings | [UniFFI](https://github.com/mozilla/uniffi-rs) | Generates the Swift and Kotlin APIs from the Rust core |
| Storage | SQLite | Embedded storage for the library, playlists and settings, with no server |
| iOS app | Swift, SwiftUI | Native UI and the platform's own audio system |
| Android app | Kotlin, Jetpack Compose | Native UI and the platform's own audio system |

## Architecture overview

All logic that can be shared lives once in a Rust core. Each platform adds a thin native app on top, and audio output always goes through the platform's own audio system.

| Layer | Owns |
| --- | --- |
| Core (Rust) | Decoding, library scan, metadata, playlists, queue, equalizer and other DSP, lyrics parsing, Wi-Fi transfer server |
| Bindings (UniFFI) | Generated Swift and Kotlin APIs over the core |
| iOS app (SwiftUI) | UI, audio output, background playback, lock-screen controls, file access |
| Android app (Jetpack Compose) | UI, audio output, media service, notification controls, file access |

Playback path:

1. The native app asks the core to open a track.
2. The core decodes it to PCM and applies the equalizer and other DSP.
3. The native app pulls PCM buffers from the core and writes them to the platform audio output.
4. The core reports position, track changes and errors back through the bindings.

AAC, M4A and MP4 audio, including ALAC inside M4A, are decoded by the platform decoder behind the same core interface. Every other format is decoded in the core.

The full description is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), and the reason for each choice is in the [decision records](docs/decisions/README.md).

## Build instructions

Each part gets its build, test and lint commands here in the pull request that adds it.

### Core

The core needs [rustup](https://rustup.rs). The Rust version is pinned in `rust-toolchain.toml`, and rustup installs it, with `rustfmt`, Clippy and the Android and iOS targets, on the first `cargo` command. Run every command from the `core` folder:

```sh
cd core
cargo build --workspace                                                  # build
cargo test --workspace --all-features                                    # run the tests
cargo fmt --all -- --check                                               # check formatting
cargo clippy --workspace --all-targets --all-features -- -D warnings     # lint
```

`cargo fmt --all` rewrites the files in place when the format check fails.

CI runs the format check, the lint and the tests on every pull request. It also checks the license of every dependency against the list in `core/deny.toml` and fails on anything else, including GPL, AGPL and unknown licenses. To run that check locally, install [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and run `cargo deny check licenses` from the `core` folder.

### Bindings

The Swift and Kotlin APIs are generated from the Rust interface in `bindings` by [UniFFI](https://github.com/mozilla/uniffi-rs), pinned to version 0.33.0. There is one command per platform, run from the `core` folder:

```sh
cd core
cargo bindgen kotlin     # Android: writes bindings/generated/kotlin
cargo bindgen swift      # iOS: writes bindings/generated/swift
```

Each command builds the library first, so the generated code always matches it. The generated code is not committed.

### iOS app

The iOS app is built and tested on a Mac. It is not built in CI. It needs, besides the Rust toolchain above:

- Xcode 16 or later, with an iOS simulator installed

Build the Rust core first, then build or test the app. Run the commands from the repository root:

```sh
./ios/build-core.sh                        # build the core for iOS and generate the Swift API

xcodebuild -project ios/Justoons.xcodeproj -scheme Justoons     -destination 'generic/platform=iOS Simulator' build        # build the app

xcodebuild -project ios/Justoons.xcodeproj -scheme Justoons     -destination 'platform=iOS Simulator,name=iPhone 17' test  # run the tests
```

Replace `iPhone 17` with a simulator you have; `xcrun simctl list devices available` lists them. To run the app, open `ios/Justoons.xcodeproj` in Xcode, pick a simulator and press Run.

Run `./ios/build-core.sh` again whenever `core` or `bindings` changes. Xcode does not run it for you, and the project does not open cleanly until it has run once.

The app runs on iOS 18 and later.

### Android app

The Android app needs, besides the Rust toolchain above:

- JDK 21
- The Android SDK, with NDK version 27.1.12297006 installed from the SDK Manager. Gradle downloads the Android platform it needs when the SDK licenses are accepted

Run every command from the `android` folder. On Windows, use `gradlew.bat` in place of `./gradlew`:

```sh
cd android
./gradlew :app:assembleDebug               # build the debug app
./gradlew :app:installDebug                # install it on a connected device or emulator
./gradlew :app:testDebugUnitTest           # run the unit tests on this computer
./gradlew :app:connectedDebugAndroidTest   # run the on-device tests on a connected device or emulator
./gradlew :app:lintDebug                   # lint
```

Gradle runs Cargo itself: it generates the Kotlin bindings and builds the Rust library for each Android ABI as part of the build, so there is no separate step. The unit tests call the real Rust core, built for the computer they run on.

The app runs on Android 15 (API level 35) and later.

CI builds the app and runs the unit tests and the lint on every pull request. The on-device tests need a device or emulator, so they are run locally.

### Pinned versions

Every version the build depends on is pinned in the repository. Change a version in the file listed here, and update this table in the same pull request.

| What | Version | Where it is set |
| --- | --- | --- |
| Rust toolchain | 1.100.1 | `rust-toolchain.toml` |
| UniFFI | 0.33.0, exact | `bindings/Cargo.toml` |
| Other Rust dependencies | Exact versions | `core/Cargo.lock` |
| Minimum Android version | Android 15 (API level 35) | `android/app/build.gradle.kts` |
| Android target and compile API level | 37 and 37.1 | `android/app/build.gradle.kts` |
| Android NDK | 27.1.12297006 | `android/app/build.gradle.kts` |
| Gradle | 9.6.1 | `android/gradle/wrapper/gradle-wrapper.properties` |
| Android Gradle plugin, Kotlin and Android libraries | See the file | `android/gradle/libs.versions.toml` |
| JDK | 21 | `.github/workflows/ci.yml` |
| Minimum iOS version | iOS 18 | The Xcode project, `ios/JustoonsCore/Package.swift` and `ios/build-core.sh` |

Justoons supports the current release of each operating system and the two before it. When this was pinned those were Android 17, 16 and 15, and iOS 27, 26 and 18.

## Project structure

```
/core        Rust workspace: decoder, library, dsp, transfer
/bindings    UniFFI definitions; the Swift and Kotlin code is generated here
/ios         SwiftUI app
/android     Jetpack Compose app
/docs        Architecture notes, decision records, format support, GIT_WORKFLOW.md
/.github     CI workflows and the pull request template
```

## Roadmap

| # | Milestone | Scope | Status |
| --- | --- | --- | --- |
| 0 | Foundation | Repository, README skeleton, CI, bindings pipeline, empty apps | In progress |
| 1 | Playback | Open a file, decode, output audio, play, pause, seek, background playback, lock-screen and notification controls | In progress |
| 2 | Library | Scan, metadata, album art, folder browsing, search, SQLite storage | Planned |
| 3 | Playlists and queue | Playlists, queue, shuffle, repeat, gapless playback, platform decoder path for AAC and MP4 | Planned |
| 4 | Sound | Equalizer with presets and custom bands, high-resolution output | Planned |
| 5 | Extras | Lyrics, sleep timer, A-B loop, tag and album-art cleanup | Planned |
| 6 | Wi-Fi transfer | Local upload server in the core, upload page, on-device controls | Planned |
| 7 | Release | Speed control without pitch change, accessibility pass, store listings, privacy labels, screenshots, submission | Planned |

## License

Copyright (C) 2026 TrevisCloud.

Justoons is free software, licensed under the GNU General Public License, version 3 only (`GPL-3.0-only`). The full text is in [LICENSE](LICENSE).

Every Rust, Swift and Kotlin source file starts with the same two-line header:

```
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 TrevisCloud
```

See also [CONTRIBUTING.md](CONTRIBUTING.md), [PRIVACY.md](PRIVACY.md), [CHANGELOG.md](CHANGELOG.md) and the [Git workflow](docs/GIT_WORKFLOW.md).
