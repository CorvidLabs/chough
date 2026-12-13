---
change: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
module: cli
---

# Delta — cli

## Added

### REQUIREMENT REQ-cli-075

Relayed-approval audit. `chough doctor` SHALL report an advisory `relayed_approvals` finding when a tree has gate approvals recorded as relayed claims: the finding SHALL count them and name each approval's session and the gate it closed, so a reviewer can check the recorded citation. The finding SHALL be advisory and SHALL never make `chough doctor` exit 1, as `possible_conflict_separator` is (REQ-cli-055). `chough doctor` SHALL record no human decision for this finding and SHALL make no native read for it (REQ-cli-055). The finding SHALL surface a recorded claim as a claim and SHALL NOT try to authenticate or verify a citation, because chough has no access to the chat sessions a citation names (FLOW-16). The finding SHALL be read-only over the session decision records already recorded. A tree with no relayed approvals SHALL show no `relayed_approvals` finding. Trace: FLOW-16.

Acceptance Criteria
- With a tree holding gate approvals recorded as relayed claims, `chough doctor` reports a `relayed_approvals` finding whose count matches those approvals and names each one's session and the gate it closed.
- The `relayed_approvals` finding never makes `chough doctor` exit 1; a tree whose only finding is `relayed_approvals` still exits 0, as `possible_conflict_separator` is advisory.
- `chough doctor` records no human decision, approval, review or consent for the `relayed_approvals` finding and makes no native read for it.
- The finding names a citation for review but does not resolve, authenticate or verify it; a relayed approval whose citation names nothing is still surfaced as a recorded claim.
- A tree with no relayed approvals shows no `relayed_approvals` finding.