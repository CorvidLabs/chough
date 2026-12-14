---
change: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
artifact: requirements
---

# Requirements

REQ-cli-075 states the new behavior: an advisory `relayed_approvals` doctor finding. The delta is deltas/cli.md. No existing requirement is modified. The finding follows REQ-cli-055's advisory-finding pattern (like `possible_conflict_separator`, it never makes doctor exit 1) and its constraints (doctor records no human decision and makes no native read), and it operationalizes FLOW-16's "recorded claim, not proof" by surfacing the relayed claims already present in the session decision records.