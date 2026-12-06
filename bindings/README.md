# bindings

The interface the native apps see, and the tool that turns it into Swift and Kotlin with [UniFFI](https://github.com/mozilla/uniffi-rs).

| Path | Purpose |
| --- | --- |
| `src/lib.rs` | The exported interface. Every function here calls into `justoons-core` |
| `src/bin/bindgen.rs` | The tool behind `cargo bindgen` |
| `uniffi.toml` | Names of the generated Kotlin package and Swift modules |
| `generated/` | The generated code. Not committed |

This crate is a member of the workspace in `core`, so run the commands from the `core` folder:

```sh
cargo bindgen kotlin     # Android: writes bindings/generated/kotlin
cargo bindgen swift      # iOS: writes bindings/generated/swift
```

The Kotlin code is in the package `com.treviscloud.justoons.core`. The Swift code is the module `JustoonsCore`, with a C header and module map named `JustoonsCoreFFI`.

UniFFI has not reached version 1.0, so its exact version is pinned in `Cargo.toml`.

See the [roadmap](../README.md#roadmap) for status.
