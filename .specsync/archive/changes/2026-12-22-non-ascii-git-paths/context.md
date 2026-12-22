---
change: non-ascii-git-paths
artifact: context
---

# Context

A reviewer of #585 suggested, from reading the code, that a gate summary misreads a name such as `café.rs`. It does, and two other reads had the same fault.

Git puts quotes and escapes around a name with an accent, a tab or a quote in its plain output, and `git status` also quotes a name with a space. Chough compared the quoted text with real paths:

- A gate summary counted a Chough record or journal post with such a name as product work, and showed the escaped name.
- In a project in a subdirectory, evidence was recorded as clean while such a file had uncommitted edits.
- A pending archive move that held such a file stayed pending after it was committed.
