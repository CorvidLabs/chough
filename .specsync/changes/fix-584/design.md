---
change: fix-584
artifact: design
---

# Design

- `<commit>:./<path>` makes Git read the path from the project. At the top level it means the same as before.
- `git diff --relative` and `git log --relative` list only the project's files, named from it. `change ready` and the branch's session use them.
- Where a file outside the project still matters, as in `change check` and the gate summary, `records::from_project` turns Git's path into the project's, with `../` for a file outside.
- `change check` still refuses for an uncommitted file elsewhere in the repository, because the materialize commit would carry it.
