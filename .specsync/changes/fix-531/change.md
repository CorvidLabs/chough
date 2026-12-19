---
id: fix-531
state: verifying
type: bug_fix
base_commit: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
---

# Fix 531

## Intent

fix 531

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- With another change open on the base besides the session's native change, chough change audit runs specsync change audit, keeps its stdout, stderr and exit code unchanged, and appends an attribution block: each finding is labeled with the owning open change's id; a finding owned by a change other than the session's carries a 'not yours' marker and advises waiting for or asking that change's owner instead of editing it from this session; a finding owned by the session's change is marked as this session's and names the chough wrapper command that fixes it; each path of a path-coverage finding is attributed to the open change that declares it, or marked unattributed when none does. chough next and chough doctor give the same attribution for the same findings, chough doctor reporting them as an advisory finding that never fails the run. When no change other than the session's is open, or the audit reports no findings, no attribution lines are added and every command's output and exit code are as before. Tests fail without the change and pass with it: a finding for another open change is labeled not yours with its id, a finding for the session's change is marked as its own, a path-coverage finding splits per declaring change, and a single-change tree's output is unchanged.

## No-spec Rationale

Not applicable
