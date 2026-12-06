# Architecture

Justoons is one Rust core with a thin native app on each platform. This page describes how the parts fit together. The reasons behind each choice are in the [decision records](decisions/README.md).

## The parts

| Part | Folder | Language | Owns |
| --- | --- | --- | --- |
| Core | `core` | Rust | Decoding, library scan, metadata, playlists, queue, equalizer and other DSP, lyrics parsing, Wi-Fi transfer server |
| Bindings | `bindings` | Rust, with generated Swift and Kotlin | The interface the apps see |
| iOS app | `ios` | Swift, SwiftUI | UI, audio output, background playback, lock-screen controls, file access |
| Android app | `android` | Kotlin, Jetpack Compose | UI, audio output, media service, notification controls, file access |

The rule for where code goes: if both platforms need the same behaviour, it belongs in the core. An app holds only what must be native: the UI, audio output, and the operating system's own services.

## How a call reaches the core

| Layer | iOS | Android |
| --- | --- | --- |
| App | SwiftUI view | Compose screen |
| Generated API | Swift module `JustoonsCore` | Kotlin package `com.treviscloud.justoons.core` |
| Compiled library | `libjustoons.a` | `libjustoons.so` |
| Core | `justoons-core` | `justoons-core` |

1. The `bindings` crate declares the interface with UniFFI's `#[uniffi::export]`. Every exported function calls into `justoons-core` and holds no logic of its own.
2. `cargo bindgen swift` and `cargo bindgen kotlin` build that crate and generate the Swift and Kotlin APIs from it. The generated code is never committed and never edited by hand.
3. Each app links the compiled library and calls the generated API like any other Swift or Kotlin code.

Today the interface is one function, `version()`. Both apps show its result, which proves the whole path.

## The core

`core` is a Cargo workspace. It holds `justoons-core`, the crate the bindings call, and `justoons-decoder`. The areas below become crates as their milestones start:

| Area | Milestone | Responsibility |
| --- | --- | --- |
| Decoder | 1 | Open a file and decode it to PCM with Symphonia. Started: `justoons-decoder` decodes MP3, FLAC and WAV |
| Library | 2 | Scan, read metadata, store and search in SQLite |
| DSP | 4 | Equalizer and other processing |
| Transfer | 6 | The local upload server for Wi-Fi transfer |

The core does no audio output and draws no UI. It makes no network calls; the transfer server, which listens on the local network only while the user has it switched on, is the one exception.

## Playback path

1. The app asks the core to open a track.
2. The core decodes it to PCM and applies the equalizer and other DSP.
3. The app pulls PCM buffers from the core and writes them to the platform's audio output.
4. The core reports position, track changes and errors back through the bindings.

AAC, M4A and MP4 audio, including ALAC inside M4A, are decoded by the platform's decoder behind the same core interface. Every other supported format is decoded in the core. See [decision 4](decisions/0004-symphonia-for-decoding.md).

## How each app gets the core

**Android.** Gradle runs Cargo as part of the build. It generates the Kotlin API, and builds `libjustoons.so` for `arm64-v8a`, `armeabi-v7a` and `x86_64` with the NDK's compiler. The generated Kotlin calls the library through JNA. The unit tests load a build of the same library for the computer they run on.

**iOS.** `ios/build-core.sh` builds the static library for devices and for the simulator, generates the Swift API and packs the library into an XCFramework inside the local Swift package `JustoonsCore`. The app depends on that package through Swift Package Manager.

## Build and CI

The build needs three tools and no others: Cargo for Rust, Gradle for Android and Swift Package Manager, through Xcode, for iOS.

CI runs on every pull request, on GitHub-hosted runners:

| Job | Checks |
| --- | --- |
| Rust | Format, lint and tests for the core and the bindings |
| Android | App build, unit tests and lint |
| Licenses | Every Rust dependency's license against the allow-list in `core/deny.toml` |

iOS is not in CI. It is built and tested on a Mac before a pull request that touches iOS, the bindings or the core is merged.

## Privacy by construction

The app has no account, no ads, no analytics and no crash reporter, so there is no code path that sends data anywhere. The only network code is the Wi-Fi transfer server in the core. See [decision 6](decisions/0006-offline-and-no-tracking.md) and [PRIVACY.md](../PRIVACY.md).
