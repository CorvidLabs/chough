---
id: fix-claude-review-hardening
state: verifying
type: feature
base_commit: 92d91f2b198c31ffec9e376b1f2894f1571057d6
---

# Fix-claude-review-hardening

## Intent

fix-claude-review-hardening

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- All 5 Claude review findings fixed with regression tests, fmt/clippy/test suites green, chough doctor clean

## No-spec Rationale

Implementation and test hardening for v0.6.6 skill upgrade digests, #487 approval dedupe, doctor PID/temp bounds, and ready.rs fallback; no canonical spec changes.
