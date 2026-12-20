---
change: fix-529
artifact: docs
---

# Docs

This change adds `changelog.d/2026-12-19-fix-529.md` and changes code and tests
only, per the dispatch's file scope.

Docs that describe the old behavior and need a follow-up (flagged in the run
report, not done here):

- `docs/cli.md`'s `change new` row and the change-steps section describe the
  manual `chough checkpoint --native-change <id>` record step; with the fix, a
  successful `chough change new` records it.
- The HI criterion CLI-2 (`hi/cli.md`) parenthetical lists `checkpoint
  --native-change` among the Next: line's steps; amending human wording is a
  separate HI act.
