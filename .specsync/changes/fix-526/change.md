---
id: fix-526
state: verifying
type: bug_fix
base_commit: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
---

# Fix 526

## Intent

fix 526

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- With an undeclared uncommitted file in the working tree, chough change check <id> refuses with exit 1 as refused:unrelated-uncommitted, names the file and the stash-or-commit command, runs no SpecSync, writes no baseline and leaves the tree untouched; with only the change's own files uncommitted, the check runs SpecSync as before, passing its output and exit code through unchanged (#526).

## No-spec Rationale

Not applicable
