---
id: fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed
state: verifying
type: bug_fix
base_commit: aba8f1424d6bbd7ab37b2b0a971c38f8d4790dd4
---

# Fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed

## Intent

fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed

## Affected Canonical Specs

- None

## Acceptance Criteria

- AGENTS.md's clone-setup section gives the two git config merge.driver commands and no longer mentions 'specsync merge --install'; the .gitattributes comment and docs/cli.md agree (requirements.md keeps the merge driver; *.spec.md needs none, history fragments record changes); the tree's .gitattributes is unchanged by following the docs (a fresh clone stays clean); specsync check passes.

## No-spec Rationale

AGENTS.md (the first file every agent reads) still instructs 'specsync merge --install', which in SpecSync 6.4.0 adds back the 'specs/**/*.spec.md merge=specsync' attribute line #404 deliberately removed; the .gitattributes comment and docs/cli.md repeat it. Fresh clones dirty .gitattributes and fail the merge-driver test. Docs-only; no requirement text moves.
