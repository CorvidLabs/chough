---
id: fix-w4-busy-ready-help
state: verifying
type: bug_fix
base_commit: 9ca0273e32829df90d70424e84d4217e226ab381
---

# Fix-w4-busy-ready-help

## Intent

fix-w4-busy-ready-help

## Affected Canonical Specs

- `cli`
- `records`
- `history`
- `reporting`

## Acceptance Criteria

- Busy refusals name actual write targets (#352); test-stage advice says 'this work' when no native change is recorded; change ready exempts SpecSync 6.4.x init/adopt baseline files; cases check missing-field refusal points at cases.toml template; all CLI help flags are documented; cargo fmt, clippy, and tests pass.

## No-spec Rationale

Cherry-pick 9 Wave 4 bug fixes and CLI help documentation completions with no canonical spec changes.
