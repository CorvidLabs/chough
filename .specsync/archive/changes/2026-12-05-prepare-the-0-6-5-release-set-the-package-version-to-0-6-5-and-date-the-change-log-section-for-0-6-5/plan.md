---
change: prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5
artifact: plan
---

# Plan

## Out of scope

The human release steps (tag v0.6.5, cargo publish, GitHub release,
clean-install observation, roadmap row) — LIFE-25 reserves those for Leif's
one-line gos after merge.

## Steps

1. Bump Cargo.toml version to 0.6.5; cargo build --locked refreshes Cargo.lock.
2. Write the [0.6.5] CHANGELOG.md section dated 2026-12-05: the REQ-cli-073
   delta-parser fix (#456), the leak-guard absolute-path fix (#454), and the
   archive housekeeping (#455), with the vX.Y.Z link. No changelog.d
   fragments are pending (changelog.d/ does not exist on main; the three PRs
   predate the fragments flow), so the section is written directly, as
   docs/releasing.md step 4's small-docs-PR path allows.
3. Rebuild generated knowledge: chough library index.
4. Run fledge run release-check until it exits 0.
5. cargo test --locked at 0.6.5.
6. Commit, push the branch, open the PR to main.

## Risks

- None structural: version bump + record assembly; no requirement text moves.

## Constraints consulted

LIFE-25 (weekly 0.x release, agent preps, Leif's one-line go); LIFE-11
(release only on Leif's ask — he asked 2026-12-05); docs/releasing.md steps
1-4 are the agent-side portion.