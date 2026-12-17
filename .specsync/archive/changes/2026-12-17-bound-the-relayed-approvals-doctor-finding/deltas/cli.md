## Modified

### REQUIREMENT REQ-cli-075

Relayed-approval audit. `chough doctor` SHALL report an advisory `relayed_approvals` finding when a tree has gate approvals recorded as relayed claims: the finding SHALL give their exact total as `count` and name, in `approvals`, each listed approval's session and the gate it closed, so a reviewer can check the recorded citation. The list SHALL be bounded so `chough doctor` stays compact on a long history: it SHALL name at most 10 approvals, those of open sessions first and then those of archived stories, newest story first, and when it names fewer than `count` the finding SHALL give the number left out as `omitted`. The finding SHALL be advisory and SHALL never make `chough doctor` exit 1, as `possible_conflict_separator` is (REQ-cli-055). `chough doctor` SHALL record no human decision for this finding and SHALL make no native read for it (REQ-cli-055). The finding SHALL surface a recorded claim as a claim and SHALL NOT try to authenticate or verify a citation, because chough has no access to the chat sessions a citation names (FLOW-16). The finding SHALL be read-only over the session decision records already recorded. A tree with no relayed approvals SHALL show no `relayed_approvals` finding. Trace: FLOW-16.

#### Acceptance Criteria

- With a tree holding gate approvals recorded as relayed claims, `chough doctor` reports a `relayed_approvals` finding whose count matches those approvals and names each listed one's session and the gate it closed.
- With more than 10 relayed approvals, `count` is still the exact total, `approvals` names 10, open-session approvals before archived ones and archived stories newest first, and `omitted` is `count` minus 10; with at most 10, every approval is named and no `omitted` is given.
- The `relayed_approvals` finding never makes `chough doctor` exit 1; a tree whose only finding is `relayed_approvals` still exits 0, as `possible_conflict_separator` is advisory.
- `chough doctor` records no human decision, approval, review or consent for the `relayed_approvals` finding and makes no native read for it.
- The finding names a citation for review but does not resolve, authenticate or verify it; a relayed approval whose citation names nothing is still surfaced as a recorded claim.
- A tree with no relayed approvals shows no `relayed_approvals` finding.
