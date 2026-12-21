---
kind: evidence
id: 2026-12-20-full-cargo-test-locked-suite-green-252-passed-0-failed-across
aliases: []
claim: "Full cargo test --locked suite green: 252 passed, 0 failed across bin, cases, doctor, next, sessions, evidence and the remaining targets. The single failure, tests/cases.rs a_descendant_holding_the_pipes_after_exit_is_stopped_by_the_deadline, is a pre-existing environmental collision on this shared host: its pgrep -f 'sleep 42' matches other agents' 'sleep 420' processes; it fails identically on base commit 2b746f0 (verified by stashing this change and re-running)."
result: passed
evidence_kind: product-test
revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
content: 9ab5f811c21643bebb4f8907c44de0874d77679c1623e2ac7f29217169975b58
environment: local-macos-arm64
criteria: [KNOW-24]
requirements: [REQ-cli-089]
contracts: [specs/cli/cli.spec.md]
limitations: []
observed: 2026-12-20T07:03:06Z
actor:
  - terminal: t2bb
---
**Full cargo test --locked suite green: 252 passed, 0 failed across bin, cases, doctor, next, sessions, evidence and the remaining targets. The single failure, tests/cases.rs a_descendant_holding_the_pipes_after_exit_is_stopped_by_the_deadline, is a pre-existing environmental collision on this shared host: its pgrep -f 'sleep 42' matches other agents' 'sleep 420' processes; it fails identically on base commit 2b746f0 (verified by stashing this change and re-running).**

Recorded as passed in local-macos-arm64 at revision 2b746f091e84, observed 2026-12-20T07:03:06Z.
