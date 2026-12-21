---
id: fix-568
state: verifying
type: bug_fix
base_commit: d91fef42e4c623357397e17b1e18dc2109731a17
---

# Fix 568

## Intent

fix 568

## Affected Canonical Specs

- `cli`
- `records`

## Acceptance Criteria

- keygen refuses an existing key path (refused:key-exists, file unchanged) and a path inside a Git worktree (refused:key-in-repository, nothing written, no directory created); a seed_hex value of 64 hex digits is refused as a private-key leak and redacted under --redact; docs warn where the key lives and that attest formats are experimental before 1.0. Two tests in tests/attest.rs, red then green.

## No-spec Rationale

Not applicable
