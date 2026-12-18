---
kind: evidence
id: 2026-12-18-tc-cli-gate-holds-unstated
aliases: []
claim: "Ran cargo test --locked --test checkpoint -- --exact drives_without_holds_is_refused_away_from_its_stage for TC-cli-gate-holds-unstated: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-gate-holds-unstated]
case_digest: [ac88e51b8022d9bbaa055832e209c442a5cc5d19fbd88930f0841ee76f535d41]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - checkpoint
  - "--"
  - "--exact"
  - drives_without_holds_is_refused_away_from_its_stage
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: c218ddce7b54f01410af1bca70f9ab806948f24e
content: 56007368634b5b0cd6f3fc522ac311b066e4115e30a4eb97b6c222b68ce6b525
environment: local-linux-x86_64
fingerprint: sha256:f53006859fca32d09bba03dd4efa3657d898b23831b17631ca857953a958e182
criteria: [FLOW-13, FLOW-16]
requirements: [REQ-cli-030]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-18T02:19:56Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test checkpoint -- --exact drives_without_holds_is_refused_away_from_its_stage for TC-cli-gate-holds-unstated: passed (exit 0, tests run 1).**

Recorded as passed in local-linux-x86_64 at revision c218ddce7b54, observed 2026-12-18T02:19:56Z. The raw log stays in the machine-local store.
