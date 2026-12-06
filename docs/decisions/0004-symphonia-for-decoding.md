# 4. Decode audio with Symphonia, and use the platform decoder for AAC and MP4

Status: accepted

## Context

Justoons must play MP3, WAV, FLAC, OGG Vorbis, ALAC, AIFF, AAC, M4A and MP4 audio, with gapless playback.

## Decision

Decode in the core with Symphonia, a pure Rust decoder. Send AAC, M4A and MP4 audio, including ALAC inside M4A, to the platform's decoder behind the same core interface.

## Consequences

- One decoder in pure Rust covers most formats with gapless support and builds for every target with no C toolchain.
- Symphonia's AAC decoder and MP4 demuxer are not gapless, and it does not support HE-AAC. The platform decoders handle these well, so those formats go there.
- There are two decode paths to test. The core interface hides which one a track uses.
- Opus is not supported at first: it needs a third-party adapter around libopus. It is planned for after the first release.
- Symphonia is licensed under MPL 2.0. Its notices are kept and it is listed on the acknowledgements screen.

## Alternatives

FFmpeg was ruled out: its licensing and build are heavy for this app. Using only the platform decoders would make formats and gapless behaviour differ between iOS and Android.
