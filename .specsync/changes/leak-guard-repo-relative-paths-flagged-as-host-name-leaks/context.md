---
change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
artifact: context
---

# Context

Issue: the leak check for committed records (REQ-records-006) flagged a source-tree path as a
host-name leak. On this machine the host name is the project's own short name, so a repo-relative
source path that carries it, such as a source file path inside the project's own source tree in
state or a case definition, read as a host name, and the leak guard's own records could not reach
zero findings (bugs 2026-11-22-leak-guard-flags-the-repo-s-own-directory-name-in-declared and the
second manifestation in the tob clone's bug log, 2026-11-26; the recorded ruling: the project's own
name in its own repo is not a host leak).

The approved design for this change (SPEC SECTION Invariants 7, carried by the approved delta for
this change) scopes the host-name scan's path clause to absolute paths: a match inside a path is a
host leak only when the path is absolute, a leading slash, backslash, drive letter or tilde; a
repo-relative source path that carries the project's own name is the project's own name in its own
repo, not a host, and matches nothing; absolute machine paths, scp-style targets, URL hosts and at
host still match.

Worker: t14z (hc t14z) in the pre-bound session
2026-11-28-2026-11-28-w-leakfix, change
leak-guard-repo-relative-paths-flagged-as-host-name-leaks, implementing the approved design; the
lifecycle stays open for the orchestrator's review.
