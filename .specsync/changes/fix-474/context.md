---
change: fix-474
artifact: context
---

# Context

Issue #474, from dogfooding Chough on jackdaw (chough#225): in a fresh worktree with 17 open sessions left by tickets whose PRs merged, and no pointer, `chough next` refused with every ID and only `chough session use <id>`, which would resume an unrelated ticket. A fresh agent stalls at the workflow's first step.
