---
change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
artifact: tasks
---

# Tasks

- [x] `names_a_host` reads a host-name match inside a path only when the path is absolute (`src/leaks.rs`).
- [x] Unit tests in `src/leaks.rs` cover repo-relative, absolute, tilde and scp placements, plus the redaction.
- [x] `fledge run fmt`, `fledge run lint` and `fledge run test` pass.

Human gates (not checkboxes): scope approval, implementation review, merge.
