---
change: fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed
artifact: context
---

# Context

Triage 2026-12-05 (r-choughtriage, Finding 2): AGENTS.md:55 still says "run
'specsync merge --install' once, so specs/**/requirements.md merges through
SpecSync's driver" — but SpecSync 6.4.0's --install ALSO writes
'specs/**/*.spec.md merge=specsync', the line #404 deliberately removed
(.gitattributes:24 holds only the requirements.md driver). An agent following
AGENTS.md in a fresh clone dirties .gitattributes and fails
tests/package.rs::requirements_merge_through_specsync_s_driver… The same
instruction sits in the .gitattributes comment (:19-21) and docs/cli.md:814.
Leif approved the hygiene batch 2026-12-05 ("all of it now fan out"; closes
confirmed via his selections).
