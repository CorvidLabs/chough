---
change: fix-w3-lane-restore
artifact: plan
---

# Plan

## Approach

Cherry-pick the five GLM-reviewed Wave 3 autoresearch commits (`deb24c6e`, `37918e92`, `2ebb16c1`, `449556a8`, `bc9647d3`) in order onto `fix/wave3-lane-and-stale-restore`, add the changelog fragment `changelog.d/2026-12-17-fix-w3-lane-restore.md`, verify formatting, clippy, and tests, and complete the Chough + SpecSync `--no-spec-change` lifecycle.

## Out of scope

- Canonical spec edits (`specs/`).
- Unrelated refactors or changes outside the five reviewed commits and changelog fragment.
- Merging the PR.

## Steps

1. Approve the `--no-spec-change` change `fix-w3-lane-restore`.
2. Cherry-pick `deb24c6e`, `37918e92`, `2ebb16c1`, `449556a8`, `bc9647d3`.
3. Add `changelog.d/2026-12-17-fix-w3-lane-restore.md`.
4. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted integration tests (`next`, `ready`, `change`, `docs`, `optional`).
5. Run `specsync change check`, `specsync change review`, `chough change ship`, and `chough doctor`.

## Risks

- Minor merge conflicts during cherry-pick if base `f720b68f` diverged in `src/prefs.rs`, `src/stage.rs`, `src/main.rs`, or `src/ready.rs`. Mitigated by reviewing any conflict carefully and verifying with clippy and tests.

## Constraints consulted

- Changelog fragment uses `- ` bullets, no `#` heading, and a trailing newline, dated to the session UTC date (`2026-12-17`).
- All SpecSync approvals and reviews recorded under `antigravity-agent`.
