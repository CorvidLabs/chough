---
change: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
artifact: plan
---

# Plan

## Approach

Add one advisory finding to doctor's existing record scan. Doctor already reads the session records under `.chough/`; the finding detects gate approvals whose recorded decision carries the relayed-claim provenance the checkpoint relay path writes (`a relayed claim, not authenticated`, REQ-cli-050), counts them, and names each one's session and the gate it closed. It is emitted as advisory, so it is excluded from doctor's exit-1 logic the way `possible_conflict_separator` is. It reuses the session-decision data doctor already loads: no new native read and no new file scan. When no relayed approval is present the finding is absent.

## Steps

1. Add the `relayed_approvals` advisory finding to the doctor finding scan in `src/doctor.rs`, reusing the session-decision records doctor already reads.
2. Add tests in `tests/doctor.rs` for the finding present, absent, advisory (no exit 1), and no-record/no-native-read.
3. Document the finding in the doctor findings table in `docs/cli.md`, matching the `possible_conflict_separator` advisory entry.
4. Add the change's case in `.chough/cases/cli.relay-approval-audit.cases.toml` and the changelog fragment `changelog.d/2026-12-13-relay-approval-audit.md`.
5. Run the repository checks (fmt, clippy, test) and `specsync check --spec cli`, then follow the workflow's human scope gate, review and ship order. No merge or release is automatic.

## Risks

The finding is advisory and read-only, so it cannot change a record, exit a tree into failure, or authenticate a human. The main risk is noise: a tree that relays approvals routinely would carry a standing finding. It stays advisory (never exit 1) and names only the count and the sessions, so it informs without blocking. A second risk is a false sense of security: the finding surfaces claims, it does not verify them, and its text says so (FLOW-16).

## Out of scope

Authenticating or verifying a citation; resolving a `--where` citation to a chat session; changing how a relay is recorded (REQ-cli-050 is unchanged); adding the finding to any surface besides `chough doctor`; making doctor exit 1 for it; any new feature beyond this one advisory finding.

## Constraints consulted

AGENTS.md, FLOW-16 and DRIVE-17 in hi/, REQ-cli-055 (Chough doctor: advisory findings never exit 1, doctor records no decision and makes no native read), REQ-cli-050 (relay provenance), the `possible_conflict_separator` advisory pattern, and the bug `2026-12-13-relayed-gate-approvals-are-unauthenticated-and-never-audited`.