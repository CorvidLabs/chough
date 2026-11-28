---
change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
artifact: plan
---

# Plan

## Approach

In `names_a_host` (src/leaks.rs) the path clause now holds only when the path a host-name match
sits inside is absolute, through the same token check the user-name scan applies (`in_absolute_path`):
a leading slash or backslash, a drive letter, or a home tilde, and no web URL. A repo-relative source
path therefore carries the project's own name without a host-name finding, while an absolute machine
path, a home path after a tilde, an scp-style `<host>:/<absolute path>` and a `<user>@<host>` still are
host leaks.

## Out of scope

- The check-name word rule for committed names keeps its hyphen boundary.
- The temporary-path exemption for case definitions keeps its exemption.
- No requirement text is hand-edited; the approved delta already carries invariant 7.

## Steps

- [x] Scope the host-name path clause of `names_a_host` to absolute paths.
- [x] Add unit tests for repo-relative, absolute, tilde and scp placements, and the redaction.
- [x] Run the leak tests, the check lane and the specsync change check.

## Constraints

- The delta is frozen once approved; the implementation does not edit it.
