---
change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
artifact: requirements
---

# Requirements

REQ-records-006 gains the absolute-path scoping of the host-name scan: a host-name match inside
a path is a leak only when the path is absolute, a leading slash, backslash, drive letter or
tilde; a repo-relative source path that carries the project's own name is the project's own name
in its own repo, not a host leak, and matches nothing; absolute machine paths, scp-style targets,
URL hosts and at-host still match.

One acceptance criterion is added. See `deltas/records.md`.
