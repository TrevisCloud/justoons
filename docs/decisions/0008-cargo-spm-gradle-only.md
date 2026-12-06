# 8. Build with Cargo, Swift Package Manager and Gradle only

Status: accepted

## Context

Every extra build tool is something to install, pin and keep working on three operating systems.

## Decision

The build uses Cargo for Rust, Swift Package Manager for iOS and Gradle for Android. npm is not used. If a tool appears to need npm, the owner decides before it is added.

## Consequences

- A new machine needs rustup, a JDK with the Android SDK, and Xcode on a Mac. Nothing else.
- Glue that another tool would provide is written in the tools already there: Gradle runs Cargo for Android, and a shell script runs Cargo and Xcode's tools for iOS.

## Alternatives

Helper tools such as cargo-ndk were not needed: the Gradle build sets up the NDK's compiler for Cargo itself.
