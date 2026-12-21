# Lesson bundle: coverage-for-the-fix-544-delta-consequence-pin-swaps-in-tests-humans-rs

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Coverage for the fix-544 delta-consequence pin swaps in tests/humans.rs
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: tests/humans.rs
- **Acceptance**: tests/humans.rs pins the passthrough sentence in all 4 assertions across the 3 tests; the full chough suite is green (1162/0 across 59 targets, verified twice on the pinned toolchain); CI's coverage audit passes on the PR head.

## Evidence

- Verification commit: `ed8f3fe9daa6fdf66868409fd7f08af920adcfd2`
- Base commit: `b3211428fbc33b7c4568c5d4adc08929c3db7301`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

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

## From the change's design.md

# Design

No new design: the pin swaps landed in 5ffdbb19 (resume worker w-544b). The 4
assertions across 3 tests now pin the passthrough sentence — "native approval driven
by the gate close as <actor> (relayed: human words quoted above, recorded by
<recorder>; a relayed claim, not authenticated)" — and the 3 case files match. This
change exists so the audit's coverage gate sees a covering record.

## From the change's testing.md

# Testing

- cargo test --locked — 1162 passed / 0 failed across 59 targets (pinned 1.89.0
  toolchain + gpgsign override; run twice by the resume worker).
- cargo fmt --check — 0. cargo clippy --locked --all-targets -- -D warnings — 0.
- chough cases check — valid.
- Red-first evidence: the pre-swap suite failed the 3 humans.rs tests pinning the old
  sentence (w-544 report, blockers B1).

## Where these lessons go

- `specs/cli/cli.3md`
