---
id: fix-529
state: verifying
type: bug_fix
base_commit: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
---

# Fix 529

## Intent

fix 529

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- With an active session that records no native change, a successful chough change new records the created change's id as the session's native_change (removing any no_native_change reason), so an approve-driving scope gate closes with the human's relay and never refuses refused:no-native-change after the human answered. A session that already records a different native change is left byte-identical with a stderr warning. A SpecSync reply reporting no change id leaves the command's behavior unchanged.

## No-spec Rationale

Not applicable
