---
change: fix-508-withdrawn-gate
artifact: context
---

# Context

`chough checkpoint --clear-awaiting-human` logs each cleared gate in the session's Timeline as `gate-closed` without setting `withdrawn` on the transition, unlike `session close`, `session finish`, and `doctor --fix --reason`. Without `withdrawn`, the rendered Timeline line lacks ` (withdrawn)` and `  - withdrawn: ...`, so a reader can mistake a withdrawn gate for a human decision (#508).

Additionally, `session_md::timeline` and `session_md::timeline_for_timing` should strip the ` (withdrawn)` presentation suffix from `reason` when `withdrawn` is present so round-trip parsing and timing gate pairing stay exact.
