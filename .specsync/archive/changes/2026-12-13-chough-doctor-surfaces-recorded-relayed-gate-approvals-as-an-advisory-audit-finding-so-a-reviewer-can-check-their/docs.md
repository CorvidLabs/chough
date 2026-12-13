---
change: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
artifact: docs
---

# Docs

`docs/cli.md` documents the new finding in the doctor findings table — the table that already lists `unmigrated`, `leak`, `skill_outdated`, `possible_conflict_separator` and the rest. The new row names the kind `relayed_approvals`, its trigger (a recorded gate approval marked as a relayed claim), and its fix (none: review the named citations to confirm the human decided it; the finding changes no record, as the other advisory findings do). It is marked advisory and never makes doctor exit 1, the way `possible_conflict_separator` is. No other doc changes: the command, its flags and its exit codes are unchanged.