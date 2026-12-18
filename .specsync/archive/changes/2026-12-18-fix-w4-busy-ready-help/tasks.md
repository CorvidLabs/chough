---
change: fix-w4-busy-ready-help
artifact: tasks
---

# Tasks

- [x] Cherry-pick the 9 Wave 4 commits (`c0872fe5`, `b249c8cb`, `da930972`, `efb1291b`, `f68a23f6`, `b49c9c52`, `26777e90`, `c9197298`, `e7562934`) onto `fix/wave4-busy-ready-help`
- [x] Apply GLM F2 doc-comment polish in `tests/cases.rs`
- [x] Add `changelog.d/2026-12-17-fix-w4-busy-ready-help.md`
- [x] Run formatting, clippy, unit, and integration test suites

Post-verification steps (plain text):
- Run `specsync change check`, `specsync change review`, `chough change ship`, `chough doctor --fix`, push branch, and open PR.
