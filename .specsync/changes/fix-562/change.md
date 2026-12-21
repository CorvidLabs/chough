---
id: fix-562
state: verifying
type: bug_fix
base_commit: 0af4a3558677be97c447b514f617cdf0820b3564
---

# Fix 562

## Intent

fix 562

## Affected Canonical Specs

- None

## Acceptance Criteria

- After a full cargo test, git status in the repository shows no new file; a test runs attest keygen --key with a relative path through the sweep harness and finds the key in the fixture copy, not the crate root (red then green in tests/output_safety.rs)

## No-spec Rationale

Test harness only: the output-safety sweeps run each command with its working directory inside the fixture copy, so no command they run writes into the repository; no product behavior or requirement changes.
