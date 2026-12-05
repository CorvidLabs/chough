---
change: fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed
artifact: design
---

# Design

Docs-only: replace the --install sentence in AGENTS.md with the two explicit
'git config --local merge.specsync-requirements.driver …' commands (matching
how AGENTS.md documents chough's own drivers), and align the .gitattributes
comment and docs/cli.md to name the same driver without --install. No
.gitattributes attribute lines change; no requirement text moves.
