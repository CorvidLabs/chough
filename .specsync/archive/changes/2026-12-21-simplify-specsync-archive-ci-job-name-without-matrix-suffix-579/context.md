---
change: simplify-specsync-archive-ci-job-name-without-matrix-suffix-579
artifact: context
---

# Context

PR #579 simplifies the `SpecSync Archive` CI job name by removing the redundant single-item `strategy.matrix.shard: [1]` matrix so GitHub Actions reports `SpecSync Archive` instead of `SpecSync Archive (1/1)` or `SpecSync Archive (1)`.
