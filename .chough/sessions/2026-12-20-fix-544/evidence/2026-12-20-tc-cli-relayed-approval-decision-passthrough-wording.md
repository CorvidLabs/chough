---
kind: evidence
id: 2026-12-20-tc-cli-relayed-approval-decision-passthrough-wording
aliases: []
claim: "Ran cargo test --locked --test checkpoint -- --exact a_gate_driven_native_approval_is_recorded_as_passthrough_with_the_relayed_claim_marker for TC-cli-relayed-approval-decision-passthrough-wording: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-relayed-approval-decision-passthrough-wording]
case_digest: [995ef937681aabf5e2d536fb4d050740712c52deb2ca571d1017b9c13f5d7c5c]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - checkpoint
  - "--"
  - "--exact"
  - a_gate_driven_native_approval_is_recorded_as_passthrough_with_the_relayed_claim_marker
exit_code: 0
tests_run: 1
duration_seconds: 12
revision: 77f677d8125cb8274ce017fcd40dd0cafe759fdd
content: ed67456abca935e9622ea988a4d792627b7523f07459bca3790ca53108f27866
environment: local-macos-arm64
fingerprint: sha256:a4864337984ac7c819c7c745659f60e00ce1860e6bbd8d84e999c2e7f8b517c9
criteria: [DRIVE-20]
requirements: [REQ-cli-090]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T06:01:54Z
actor:
  - terminal: t2bc
---
**Ran cargo test --locked --test checkpoint -- --exact a_gate_driven_native_approval_is_recorded_as_passthrough_with_the_relayed_claim_marker for TC-cli-relayed-approval-decision-passthrough-wording: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 77f677d8125c, observed 2026-12-20T06:01:54Z. The raw log stays in the machine-local store.
