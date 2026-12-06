# 2. Build each app's UI with the platform's own toolkit

Status: accepted

## Context

The app has to feel native, and it relies on platform services: background audio, lock-screen and notification controls, and file access.

## Decision

The iOS app uses SwiftUI and the Android app uses Jetpack Compose. No cross-platform UI framework is used. React Native and Flutter are ruled out.

## Consequences

- Each app follows its platform's conventions and gets direct access to the platform's audio and media APIs.
- No JavaScript or Dart runtime ships in the app, and the build does not need npm.
- Every screen is built twice. The Figma design is the single source that keeps the two in step.

## Alternatives

React Native and Flutter would share UI code, but add a runtime, a large dependency tree and a layer between the app and the audio APIs it depends on most.
