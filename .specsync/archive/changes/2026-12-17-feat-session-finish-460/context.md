---
change: feat-session-finish-460
artifact: context
---

# Context

Sessions whose work has already finished (or whose native change is already shipped/archived) can become stranded in `.chough/sessions/` without having walked every stage. Previously, users had no dedicated command to archive a stranded session cleanly while preserving provenance of the stages it never walked and withdrawing its open gates.

This change brings the two 3-family-reviewed commits (`ab01d289` and `44cd99b0`) for issue `#460` onto `main` (`7ead80cf`), preserving `#494`'s `native_change_note` and withdrawn-gate marking alongside `#460`'s `chough session finish` command.
