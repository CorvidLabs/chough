# Lesson bundle: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Chough doctor surfaces recorded relayed gate approvals as an advisory audit finding so a reviewer can check their citations
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/doctor.rs, tests/doctor.rs, docs/cli.md
- **Acceptance**: chough doctor reports an advisory relayed_approvals finding when a tree has gate approvals recorded as relayed claims: it counts them and names each approval's session and gate so a reviewer can check the citation. The finding is advisory and never makes chough doctor exit 1. Doctor records no human decision and makes no native read for it. A tree with no relayed approvals shows no relayed_approvals finding.

## Evidence

- Verification commit: `7310a9763c63afa7a16d507f226d5f24dc683f86`
- Base commit: `5ac11a0e7b3c0b2b6ee3af729be5f04b3c28bb10`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

A relayed gate approval is a human decision an agent recorded on the human's behalf. FLOW-16 requires chough to keep who decided, the exact words, where they were said and which agent recorded it, and to say that this is a recorded claim, not proof. REQ-cli-050 records the relay verbatim with a citation and stamps it `a relayed claim, not authenticated`.

`chough change status`, `chough next` and `chough change ready` already surface a relayed approval beside `approval_valid` (#459, REQ-cli-074). `chough doctor` — the surface a reviewer runs to audit a tree — was the one place that stayed silent: it audits no approval's provenance, so a tree of unverified relayed approvals draws no finding at all.

This change closes that gap with visibility, not enforcement. Chough has no access to the chat sessions a citation names, so no code change can authenticate a human; the honest hardening is to surface the recorded relayed approvals as claims for a reviewer to check. Tracked as bug `2026-12-13-relayed-gate-approvals-are-unauthenticated-and-never-audited`.

## From the change's testing.md

# Testing

`tests/doctor.rs` gains cases for the `relayed_approvals` finding:
- A tree with a recorded relayed gate approval produces one `relayed_approvals` finding whose count matches and whose text names the approval's session and the gate it closed.
- A tree with no relayed approvals produces no `relayed_approvals` finding.
- The finding is advisory: a tree whose only finding is `relayed_approvals` does not exit 1 because of it, as `possible_conflict_separator` is advisory.
- The finding records no human decision and makes no native read, so doctor's no-record and no-native-read guarantees hold with the finding present.

The change's case is added in `.chough/cases/cli.relay-approval-audit.cases.toml` and run with `chough cases run`. Verification is `specsync check --spec cli` plus the repository checks (fmt, clippy, test).

## Where these lessons go

- `specs/cli/cli.3md`
