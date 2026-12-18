---
id: feat-branch-aware-next
state: verifying
type: feature
base_commit: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
---

# Feat-branch-aware-next

## Intent

feat-branch-aware-next

## Affected Canonical Specs

- `cli`
- `history`

## Acceptance Criteria

- When --session is omitted and .chough/local/active-session is absent with multiple open sessions, chough resolves the unique open unfinished session touched on the current non-default git branch (merge-base..HEAD plus working tree), while refusing identically when 0 or >1 open sessions match or when on the default branch

## No-spec Rationale

Extend active session resolution in REQ-cli-037 to pick up the unique open session touched on the current feature branch when no pointer is set, preserving all existing refusal semantics (Refs CorvidLabs/jackdaw#368)
