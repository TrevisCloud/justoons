# 3. Generate the Swift and Kotlin bindings with UniFFI

Status: accepted

## Context

The apps need to call the Rust core from Swift and from Kotlin. Hand-written C interfaces and JNI code are slow to write and easy to get wrong.

## Decision

Use UniFFI to generate both APIs from one Rust interface in the `bindings` crate. Pin its exact version, because it has not reached 1.0.

## Consequences

- One interface definition produces both platforms' APIs, so they cannot disagree.
- The interface is declared with attributes on Rust code, with no separate definition file to keep in sync.
- The generated code is rebuilt by one command and is not committed.
- On Android the generated Kotlin calls the library through JNA, which adds one library to the app.
- UniFFI is licensed under MPL 2.0. Its notices are kept and it is listed on the acknowledgements screen.

## Alternatives

Hand-written FFI was ruled out for the reasons above. Separate tools per platform would mean two interface definitions.
