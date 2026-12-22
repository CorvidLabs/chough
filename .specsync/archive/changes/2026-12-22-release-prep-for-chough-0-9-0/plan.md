---
change: release-prep-for-chough-0-9-0
artifact: plan
---

# Plan

## Approach

Bump `Cargo.toml` and `Cargo.lock` to `0.9.0`, assemble all `changelog.d/` fragments plus `#570`/`#571`/`#575`/`#579` into `CHANGELOG.md` with the `[0.9.0]` tag link, and update `README.md` to `0.9.0`.

## Out of scope

- Any behavioral or format changes (all features already merged on `main`).

## Steps

1. Bump `Cargo.toml` + `Cargo.lock` to `0.9.0` and update `README.md`.
2. Assemble `CHANGELOG.md` and remove consumed `changelog.d/*.md` fragments.
3. Verify `tests/changelog.rs`, `tests/docs.rs`, `tests/package.rs`, archive SpecSync change, open PR, merge, tag `v0.9.0`, and publish.

## Risks

Low: version bump and changelog assembly only.

## Constraints consulted

None.
