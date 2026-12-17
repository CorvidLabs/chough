---
change: fix-474
artifact: design
---

# Design

In `src/sessions.rs` (`active`), the several-open refusal names the count, at most five IDs, then `and <n> more (chough session list)` past five, and three ways on: `chough session use <id>` to resume one, `chough session new <key>` for new work, `chough session close <id> --reason <why>` for one whose work landed elsewhere. Exit code, nothing-written and which sessions count are unchanged.
