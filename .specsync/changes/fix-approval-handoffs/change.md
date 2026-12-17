---
id: fix-approval-handoffs
state: verifying
type: feature
base_commit: 8fb38fcd3470d3ad67b21eca995972519ca3df16
---

# Fix-approval-handoffs

## Intent

fix-approval-handoffs

## Affected Canonical Specs

- `cli`
- `records`

## Acceptance Criteria

- Native specsync handoffs are annotated with chough change commands without duplicate Next lines (#476), chough change approve resolves --actor like a gate close (#475), and gate close links an already-recorded approval via exact structured field-boundary matching instead of re-approving (#487); fmt, clippy, and targeted tests pass.

## No-spec Rationale

Fixes #475, #476, and #487 (relayed approval actor resolution, already-recorded approval linking, and native specsync handoff annotations) without changing canonical specs.
