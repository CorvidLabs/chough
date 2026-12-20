---
id: coverage-for-the-fix-544-delta-consequence-pin-swaps-in-tests-humans-rs
state: verifying
type: bug_fix
base_commit: b3211428fbc33b7c4568c5d4adc08929c3db7301
---

# Coverage for the fix-544 delta-consequence pin swaps in tests/humans.rs

## Intent

coverage for the fix-544 delta-consequence pin swaps in tests/humans.rs

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- tests/humans.rs pins the passthrough sentence in all 4 assertions across the 3 tests; the full chough suite is green (1162/0 across 59 targets, verified twice on the pinned toolchain); CI's coverage audit passes on the PR head.

## No-spec Rationale

fix-544's approved wording change (REQ-cli-090) made tests/humans.rs pin the old sentence; the 4 pin swaps are the waived B1 delta-consequence of that change (waiver journaled, Leif's answer relayed via t1x6). This workspace provides the lifecycle coverage CI's audit requires. No spec text changes.
