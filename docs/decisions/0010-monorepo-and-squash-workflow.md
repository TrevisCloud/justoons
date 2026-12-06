# 10. Keep one repository and merge by squash

Status: accepted

## Context

The core, the bindings and both apps change together: one feature usually touches all of them.

## Decision

Keep everything in one public repository. Work happens in one branch per vertical slice, reviewed in a pull request by the owner and merged by squash. `main` is protected: no direct pushes, linear history, and CI must pass. Every commit is authored by the owner.

## Consequences

- A feature lands as one commit on `main` that changes the core and both apps together, and can be reverted as one.
- The history reads as a list of features and fixes.
- The details are in the [Git workflow](../GIT_WORKFLOW.md).

## Alternatives

Separate repositories for the core and each app would need versioned releases of the core between them, which is overhead for one contributor.
