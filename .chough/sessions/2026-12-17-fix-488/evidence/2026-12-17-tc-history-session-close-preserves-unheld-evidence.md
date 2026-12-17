---
kind: evidence
id: 2026-12-17-tc-history-session-close-preserves-unheld-evidence
aliases: []
claim: "Ran cargo test --locked --test sessions -- --exact session_close_preserves_unheld_evidence_and_ingests_unreferenced_entries for TC-history-session-close-preserves-unheld-evidence: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-history-session-close-preserves-unheld-evidence]
case_digest: [cbbf38fa0d67b82ecf350d5b4c851bd497acdb9ea5687743acb508297e39c7ba]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - sessions
  - "--"
  - "--exact"
  - session_close_preserves_unheld_evidence_and_ingests_unreferenced_entries
exit_code: 0
duration_seconds: 1
revision: 651a6792c21af334440d339e3080608fcd542cbd
content: c054e42628988c5627944520271dc0e240dd42dd10a789c219e59125d34e5828
environment: local
fingerprint: sha256:800728c9a0b76875252608bfdc50afb748cbe4910a07a633333c229b26d1365e
criteria: [DRIVE-3, DRIVE-16]
requirements: [REQ-history-006, REQ-history-012]
contracts: [specs/history/history.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T04:43:00Z
actor:
  - terminal: t1x6
---
**Ran cargo test --locked --test sessions -- --exact session_close_preserves_unheld_evidence_and_ingests_unreferenced_entries for TC-history-session-close-preserves-unheld-evidence: passed (exit 0).**

Recorded as passed in local at revision 651a6792c21a, observed 2026-12-17T04:43:00Z. The raw log stays in the machine-local store.
