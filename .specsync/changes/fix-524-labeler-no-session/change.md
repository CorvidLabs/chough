---
id: fix-524-labeler-no-session
state: verifying
type: bug_fix
base_commit: 9f166141ccb5afbfe79a7a7dad66a8f3d55715ee
---

# Fix-524-labeler-no-session

## Intent

fix-524-labeler-no-session

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- A pull request that introduces no Chough session makes tools/chough-label-prs.sh print 'labeled PR #N: stage=none (no Chough session in this PR)' and exit 0, and the workflow shows a ::warning:: annotation that the pull request introduced no Chough session while the job stays green. A pull request that introduces sessions is labeled exactly as before, and the existing stage=none reasons (multiple distinct stages, a stage outside the main line, an undeterminable merge-base) print unchanged. The installed workflow and script stay byte-identical to the integrations/github/ template.

## No-spec Rationale

Not applicable
