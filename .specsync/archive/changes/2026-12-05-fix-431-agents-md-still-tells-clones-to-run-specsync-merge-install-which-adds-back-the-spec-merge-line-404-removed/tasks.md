---
change: fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed
artifact: tasks
---

# Tasks

- T1: AGENTS.md — drop the --install sentence, add the explicit requirements-driver git config line
- T2: .gitattributes comment + docs/cli.md — same alignment
- T3: verify a fresh clone stays clean (git status after following the docs); specsync check; ship; PR
