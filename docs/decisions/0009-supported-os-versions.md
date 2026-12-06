# 9. Support the current OS release and the two before it

Status: accepted

## Context

Supporting old OS versions costs testing time and blocks newer platform APIs. Supporting only the newest shuts out most devices.

## Decision

Support the current release of each OS and the two before it. Pinned in milestone 0 as Android 15 (API level 35) and iOS 18, when the current releases were Android 17 and iOS 27.

## Consequences

- The app can rely on recent audio and media APIs on both platforms.
- Devices on older versions cannot install the app.
- The minimum versions are raised by a deliberate change, not automatically.

## Alternatives

A wider range was not chosen, to keep testing within what one person can cover.
