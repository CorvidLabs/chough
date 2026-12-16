---
change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
artifact: context
---

# Context

Filed bug `2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared` (Rank 3 in the recovered 2026-12-14 Grok fork-model review): `chough session new` calls `point(root, &id)` unconditionally, silently flipping `.chough/local/active-session` even when another open session was already active in the checkout. Surfacing the previous active session on stderr (teaching `--session` and `CHOUGH_SESSION`) and in JSON (`"previous"`) makes the pointer flip immediately visible.
