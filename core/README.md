# core

The Rust workspace shared by both apps: decoding, library scan, metadata, playlists, queue, equalizer and other DSP, lyrics parsing, and the Wi-Fi transfer server.

| Crate | Purpose |
| --- | --- |
| `justoons-core` | The crate both apps call into. For now it exposes only `version()` |
| `justoons-decoder` | In `decoder`. Opens MP3, FLAC and WAV files and decodes them to PCM with Symphonia. Not yet reachable from the apps |

## Commands

Run these from this folder:

```sh
cargo build --workspace                                                  # build
cargo test --workspace --all-features                                    # run the tests
cargo fmt --all -- --check                                               # check formatting
cargo clippy --workspace --all-targets --all-features -- -D warnings     # lint
cargo bindgen kotlin                                                     # generate the Kotlin bindings
cargo bindgen swift                                                      # generate the Swift bindings
```

The workspace also holds the `justoons-bindings` crate, which lives in [`../bindings`](../bindings/README.md).

`deny.toml` lists the licenses a dependency may have. CI fails on any other license.

See the [roadmap](../README.md#roadmap) for status.
