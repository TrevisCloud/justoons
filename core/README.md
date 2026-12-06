# core

The Rust workspace shared by both apps: decoding, library scan, metadata, playlists, queue, equalizer and other DSP, lyrics parsing, and the Wi-Fi transfer server.

| Crate | Purpose |
| --- | --- |
| `justoons-core` | The crate both apps call into. For now it exposes only `version()` |

## Commands

Run these from this folder:

```sh
cargo build --workspace                                   # build
cargo test --workspace                                    # run the tests
cargo fmt --all -- --check                                # check formatting
cargo clippy --workspace --all-targets -- -D warnings     # lint
```

`deny.toml` lists the licenses a dependency may have. CI fails on any other license.

See the [roadmap](../README.md#roadmap) for status.
