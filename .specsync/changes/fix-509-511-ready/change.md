---
id: fix-509-511-ready
state: verifying
type: bug_fix
base_commit: ec22503441e242bb6118c567fb3f561e8aff0ce0
---

# Fix-509-511-ready

## Intent

fix-509-511-ready

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- 1. chough change ready rewrites all occurrences of specsync change answer and specsync change approve in Fix lines to chough change answer and chough change approve. 2. chough change answer <id> affected_paths prints a clear stderr note when replacing existing declared paths and warns when none of the supplied paths exist on disk and none were previously declared. 3. chough change ready emits pre-approval companion-path warnings for skills/chough-workflow/, uncovered src/*.rs files, and requirement deltas referenced in tests/spec_split.rs without false positives.

## No-spec Rationale

CLI UX and pre-approval advisory improvements in chough change ready and chough change answer without changing canonical specs
