# 6. Keep the app offline, with no ads, accounts or tracking

Status: accepted

## Context

Justoons plays files the user already owns. Nothing about that needs a server, an account or data about the user.

## Decision

The app has no ads, no account, no in-app purchases, no analytics, no telemetry, no crash reporter and no third-party SDKs. It makes no network calls. The one exception is Wi-Fi transfer, which runs a server on the local network only while the user has it switched on.

## Consequences

- The privacy statement is short and can be checked against the source.
- There is no usage data and no crash reports, so problems are found by testing and by users reporting them.
- Any dependency that makes network calls or collects data is ruled out.

## Alternatives

None considered. This is the point of the app.
