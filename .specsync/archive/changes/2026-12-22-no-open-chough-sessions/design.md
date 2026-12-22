---
change: no-open-chough-sessions
artifact: design
---

# Design

The script reads the Git index, not the disk, because only tracked files merge. It fails when Git fails.
