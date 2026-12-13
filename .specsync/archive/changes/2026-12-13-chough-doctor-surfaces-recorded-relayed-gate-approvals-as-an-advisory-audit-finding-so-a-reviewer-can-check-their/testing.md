---
change: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
artifact: testing
---

# Testing

`tests/doctor.rs` gains cases for the `relayed_approvals` finding:
- A tree with a recorded relayed gate approval produces one `relayed_approvals` finding whose count matches and whose text names the approval's session and the gate it closed.
- A tree with no relayed approvals produces no `relayed_approvals` finding.
- The finding is advisory: a tree whose only finding is `relayed_approvals` does not exit 1 because of it, as `possible_conflict_separator` is advisory.
- The finding records no human decision and makes no native read, so doctor's no-record and no-native-read guarantees hold with the finding present.

The change's case is added in `.chough/cases/cli.relay-approval-audit.cases.toml` and run with `chough cases run`. Verification is `specsync check --spec cli` plus the repository checks (fmt, clippy, test).