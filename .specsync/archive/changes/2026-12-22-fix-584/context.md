---
change: fix-584
artifact: context
---

# Context

Issue #584: two projects in subfolders of one repository could not ship with Chough 0.9.0. `change ship` always refused, `change check` refused for the change's own files, and `doctor --fix` never finished an archive.

Git gives some paths from the top of the repository and reads `<commit>:<path>` from there. Chough compared both with paths from the project. DRIVE-18 already promises that Chough works in a subdirectory, and REQ-cli-056 covers only the evidence snapshot.
