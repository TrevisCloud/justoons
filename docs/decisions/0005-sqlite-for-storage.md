# 5. Store the library in SQLite

Status: accepted

## Context

The library, playlists and settings need durable storage and fast search on the device, with no server.

## Decision

Use SQLite, owned by the core, so both apps share one schema and one set of queries.

## Consequences

- An embedded database with no service to run, proven on both platforms.
- The schema and its migrations live in one place and are tested once.
- The apps never touch the database directly; they go through the core.

## Alternatives

Core Data on iOS and Room on Android would put the schema and queries in each app, twice.
