---
change: simplify-specsync-archive-ci-job-name-without-matrix-suffix-579
artifact: plan
---

# Plan

## Approach

Remove the redundant single-item `strategy.matrix.shard: [1]` matrix from `.github/workflows/ci.yml` so GitHub Actions reports the job cleanly as `SpecSync Archive` instead of `SpecSync Archive (1/1)` or `SpecSync Archive (1)`, and update `tests/package.rs` and `docs/ci.md` to match.

## Out of scope

- Any change to `check-specsync-archive.py` verification logic or `--shard` CLI support.

## Steps

1. Remove `strategy` block in `.github/workflows/ci.yml` and pass `--shard "1/1"` directly.
2. Update the pinned workflow check in `tests/package.rs` and documentation in `docs/ci.md`.
3. Verify locally with `cargo test --locked --test package --test docs`.

## Risks

Low: job name change only; no required status check ruleset pins the old name.

## Constraints consulted

None.
