---
id: fix-219
state: verifying
type: documentation
base_commit: 6136703abc1de18202a2ad0bac96492b815bb0b6
---

# Fix 219

## Intent

fix 219

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- integrations/coordination.md exists and covers the coordinator role, the one worktree, branch and session per agent rule, the merge rule, chough inbox add reporting, and standalone review and merge commands that run without hc; it names each of the five hc templates and says Chough has no runtime dependency on hc, Herdr or Rune; integrations/README.md and docs/integrations.md link it; tests/integrations.rs fails without the guide or without any of those topics (red then green)

## No-spec Rationale

Not applicable
