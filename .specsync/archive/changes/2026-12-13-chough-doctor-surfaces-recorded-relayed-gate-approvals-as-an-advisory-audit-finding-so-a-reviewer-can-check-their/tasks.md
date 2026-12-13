---
change: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
artifact: tasks
---

# Tasks

1. Add the `relayed_approvals` advisory finding to the doctor finding scan in `src/doctor.rs`, reusing the session-decision records doctor already reads.
2. Add tests in `tests/doctor.rs`: a relayed approval present yields the finding with the right count and session/gate names; no relayed approval yields no finding; the finding is advisory and does not make doctor exit 1; doctor records no decision and makes no native read for it.
3. Document the finding in the doctor findings table in `docs/cli.md`, matching the `possible_conflict_separator` advisory entry (kind, trigger, fix: none — review the citation).
4. Add the change's case in `.chough/cases/cli.relay-approval-audit.cases.toml`.
5. Add the changelog fragment `changelog.d/2026-12-13-relay-approval-audit.md`.

The human scope gate, review, push and CI are workflow steps that follow this change's approval, not tasks this change performs; they are named here as plain text so no checkbox is left unchecked.