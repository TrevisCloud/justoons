# android

The Jetpack Compose app: UI, audio output, media service, notification controls and file access.

For now it is a shell with one screen, which shows the version the Rust core reports.

| Path | Purpose |
| --- | --- |
| `app/src/main` | The app |
| `app/src/test` | Unit tests. They run on your computer and call the real Rust core |
| `app/src/androidTest` | On-device tests. They need a device or emulator |
| `app/build.gradle.kts` | The app build, including the tasks that run Cargo |
| `gradle/libs.versions.toml` | Every dependency and its version |

## How the core gets into the app

Gradle runs Cargo as part of the build, so there is no separate step:

1. `cargo bindgen kotlin` generates the Kotlin API, in the package `com.treviscloud.justoons.core`.
2. `cargo build` builds `libjustoons.so` for `arm64-v8a`, `armeabi-v7a` and `x86_64` with the NDK's compiler. The first two are for devices; `x86_64` is for the emulator.
3. For the unit tests, `cargo build` builds the library for your computer.

The generated Kotlin calls the library through [JNA](https://github.com/java-native-access/jna).

The build and test commands are in the [main README](../README.md#android-app). See the [roadmap](../README.md#roadmap) for status.
