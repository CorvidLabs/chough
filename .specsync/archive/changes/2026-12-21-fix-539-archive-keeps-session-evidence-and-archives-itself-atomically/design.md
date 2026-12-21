---
change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
artifact: design
---

# Design decisions

- Move-not-delete is the default; the flat .md form remains only for session.md-only directories (no new formats; archive stays greppable).
- Self-recording via chough's own commit keeps the invariant "no third-party auto-commit sees a half-done archive"; the pending-marker is the no-git fallback and is what next routes on.
- doctor --leaks gets the cheapest sufficient integrity check: any path under .chough/sessions/ not referenced by the archive index and not part of an open session is named.
