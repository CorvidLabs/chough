---
change: scope-doctor-session-sweep-to-the-named-session
artifact: context
---

# Context

`chough doctor --fix` finishes every `unfinished_archive` folder in the tree. On a
feature branch that merged main, that includes folders main's own sessions left, so
the branch's closeout commit carries unrelated cleanups. Passing `--session` did not
help: the global pin accepts only open sessions, and the session being finished is
already archived, so the name was refused.
