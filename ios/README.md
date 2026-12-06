# ios

The SwiftUI app: UI, audio output, background playback, lock-screen controls and file access.

For now it is a shell with one screen, which shows the version the Rust core reports.

| Path | Purpose |
| --- | --- |
| `Justoons.xcodeproj` | The Xcode project, with the app and its tests |
| `Justoons` | The app |
| `JustoonsTests` | Unit tests. They run inside the app on a simulator and call the real Rust core |
| `JustoonsCore` | The Rust core as a local Swift package |
| `build-core.sh` | Builds the Rust core for iOS and fills in `JustoonsCore` |

## How the core gets into the app

`build-core.sh` runs Cargo and Xcode's command-line tools:

1. `cargo rustc` builds the static library `libjustoons.a` for devices and for the simulator, on both Apple silicon and Intel Macs.
2. `cargo bindgen swift` generates the Swift API and the C header.
3. `xcodebuild -create-xcframework` packs the libraries and the header into `JustoonsCore/JustoonsCoreFFI.xcframework`.
4. The generated Swift is copied to `JustoonsCore/Sources/JustoonsCore`.

Neither output is committed. The app depends on `JustoonsCore` through Swift Package Manager, so run the script before the first build and after every change to `core` or `bindings`.

The minimum iOS version is set in three places that must agree: the Xcode project, `JustoonsCore/Package.swift` and `build-core.sh`.

The build and test commands are in the [main README](../README.md#ios-app). See the [roadmap](../README.md#roadmap) for status.
