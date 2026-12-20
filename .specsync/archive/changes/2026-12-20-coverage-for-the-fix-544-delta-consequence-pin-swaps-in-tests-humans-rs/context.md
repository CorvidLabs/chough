---
change: coverage-for-the-fix-544-delta-consequence-pin-swaps-in-tests-humans-rs
artifact: context
---

# Context

fix-544's approved wording change (REQ-cli-090) made tests/humans.rs pin the old
approval sentence in 4 assertions across 3 tests. Those pin swaps are the waived B1
delta-consequence of fix-544 (waiver journaled at knowledge/journal/
2026-12-20-fix-544-ready-blocker-waiver-*.md, Leif's answer relayed via t1x6), but the
changed file was not in fix-544's declared affected_paths, so CI's lifecycle audit
refuses the PR head ("meaningful changed paths are not covered by an active change:
tests/humans.rs"). This workspace provides that coverage; archives are append-only, so
fix-544's record was not extended.

Constraints: test-only; no spec text changes; no product code.
