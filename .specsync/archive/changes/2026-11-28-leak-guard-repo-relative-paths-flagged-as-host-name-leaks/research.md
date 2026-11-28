---
change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
artifact: research
---

# Research

- The host-name scan reads a match inside a path through a path token; the user-name scan already
  required an absolute token, so the host-name clause reuses that token check (`in_absolute_path`)
  and adds the leading-slash, backslash, drive-letter and tilde cases.
- Alternatives considered: checking only the byte before the match (rejected, it cannot tell a
  repo-relative path from an absolute one) and a regex (rejected, the hand-written matcher keeps no
  dependency).
