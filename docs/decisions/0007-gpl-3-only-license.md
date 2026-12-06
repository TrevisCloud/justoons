# 7. License Justoons under GPL version 3 only

Status: accepted

## Context

The source is public so that the app's privacy claims can be checked, and so that it stays free.

## Decision

License the project under the GNU General Public License, version 3 only (`GPL-3.0-only`). Every source file starts with the same two-line header. Dependencies must be under MIT, Apache 2.0, BSD, MPL 2.0 or a similar permissive license. GPL and AGPL libraries owned by others are not used, and no code is copied from other projects.

## Consequences

- Anyone who distributes a changed version must publish its source under the same license.
- CI checks the license of every Rust dependency and fails on GPL, AGPL and unknown licenses. Gradle dependencies are stated in the pull request that adds them.
- MPL 2.0 libraries such as Symphonia and UniFFI keep their notices, and the app ships an acknowledgements screen listing third-party libraries.

## Alternatives

A permissive license such as MIT would let closed copies be distributed. "Version 3 or later" was not chosen, so that the terms are fixed.
