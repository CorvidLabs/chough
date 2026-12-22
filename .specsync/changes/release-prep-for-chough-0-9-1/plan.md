---
change: release-prep-for-chough-0-9-1
artifact: plan
---

# Plan

## Approach

Bump the version, assemble the changelog and rebuild the knowledge index, as the 0.9.0 preparation did.

## Out of scope

- Any behavior or format change.
- The tag, the crates.io publication and the GitHub release, which are separate decisions after the merge.

## Steps

1. Bump `Cargo.toml` and `Cargo.lock` to `0.9.1` and update `README.md`.
2. Assemble `CHANGELOG.md`, remove the fragments and add the release link.
3. Rebuild the knowledge index and run the release tests.

## Risks

Low: version bump and changelog assembly only.

## Constraints consulted

`docs/releasing.md`.
