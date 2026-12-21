# Lesson bundle: fix-562

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 562
- **Kind**: BugFix
- **Paths**: tests/output_safety.rs, changelog.d/2026-12-21-fix-562.md, .chough/cases/records.sweep-working-directory.cases.toml
- **Acceptance**: After a full cargo test, git status in the repository shows no new file; a test runs attest keygen --key with a relative path through the sweep harness and finds the key in the fixture copy, not the crate root (red then green in tests/output_safety.rs)

## Evidence

- Verification commit: `f682b5c6701a17586243ca578125671651d86c15`
- Base commit: `0af4a3558677be97c447b514f617cdf0820b3564`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

#562: on main (0.8.0) a full `cargo test` leaves two `corvid-key/v1` key files in the
repository root. The help-tree sweeps in `tests/output_safety.rs` run every leaf
command through `sweep_run`, which passes `--root <copy>` but sets no working
directory, and `chough attest keygen --key <value>` resolves `--key` against the
process's working directory. Under `cargo test` that is the crate root.

The local verify lane runs `test` before `audit`, and SpecSync's audit then refuses the
probe-named file as a non-portable path, so the lane fails on every branch after a full
test run. It was seen while verifying #219 and #411 and blocks the 1.0 release-prep
lane. Whether `attest` should resolve a relative `--key` against `--root` is a product
question (REQ-cli-091), left out of this change.

## From the change's testing.md

# Testing

- New test in `tests/output_safety.rs`: `sweep_run` runs `attest keygen --key <relative name>`
  over a fixture copy; the key file is in the copy and not in the crate root. It fails
  before the fix (the file lands in the crate root) and passes after.
- Case `TC-records-sweep-runs-inside-its-copy` binds it.
- Then a full `fledge lanes run verify`, which must pass end to end with no manual
  cleanup between steps.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
