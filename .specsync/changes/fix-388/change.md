---
id: fix-388
state: verifying
type: bug_fix
base_commit: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
---

# Fix 388

## Intent

fix 388

## Affected Canonical Specs

- `cli`
- `records`

## Acceptance Criteria

- Without a SpecSync configuration or with no_native_change recorded: gates drive none by default and close as the human; a human with no specsync_actor closes such gates, and a native step as them is refused as refused:specsync-actor-missing; a case may link no requirement; a passing evidence add counts at test; next shows Run lines at plan, build and accept; a forward move replaces an agent-written next action and back keeps it. Seven tests in tests/without_specsync.rs, red then green.

## No-spec Rationale

Not applicable
