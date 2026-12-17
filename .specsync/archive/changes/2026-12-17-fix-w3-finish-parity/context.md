---
change: fix-w3-finish-parity
artifact: context
---

# Context

Wave 3 follow-up to #460 (`chough session finish`). Four reviewed parity and discoverability fixes were identified:

1. `session finish` did not write the shipped journal post or deferred librarian hint like a normal move into `done`.
2. `doctor --fix` archived finished sessions via a partial path instead of calling `session finish`'s full path.
3. `session --help` enumeration omitted `finish`.
4. `skills/chough-workflow/references/stages.md` (and its `.agents/` mirror) did not name `session finish` as the stranded-session exit.
