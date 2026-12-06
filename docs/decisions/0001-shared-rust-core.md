# 1. Share one Rust core between both apps

Status: accepted

## Context

Justoons ships on iOS and Android. Decoding, the library, playlists, the queue, DSP and the transfer server must behave the same on both.

## Decision

Write that logic once, in Rust, in the `core` workspace. Each platform gets a thin native app on top.

## Consequences

- One implementation and one set of tests for the parts that are hardest to get right, such as gapless decoding and the equalizer.
- Rust gives predictable performance for audio work, with no garbage collector pausing the decode path.
- Every feature crosses a language boundary, so the interface has to be designed and the bindings maintained.
- The build needs a Rust toolchain on top of each platform's own tools.

## Alternatives

Writing the logic twice, in Swift and in Kotlin, was ruled out: two implementations drift apart. A C or C++ core was ruled out in favour of Rust's memory safety.
