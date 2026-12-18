---
kind: evidence
id: 2026-12-18-cargo-fmt-check-cargo-clippy-locked-all-targets-d-warnings-and
aliases: []
claim: "cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test sessions --test cli --test checkpoint (149 passed: 9 checkpoint, 78 cli, 62 sessions) all passed"
result: passed
evidence_kind: product-test
revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
content: 3fef2313c6bc81eb4b10cf1515149ef052079b4034b3e040c5eb29b854842e35
environment: local-macos
criteria: [DRIVE-3]
requirements: [REQ-cli-037]
contracts: []
limitations: []
observed: 2026-12-18T14:20:14Z
actor:
  - terminal: t1x6
---
**cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test sessions --test cli --test checkpoint (149 passed: 9 checkpoint, 78 cli, 62 sessions) all passed.**

Recorded as passed in local-macos at revision d7d2e5d6ff2c, observed 2026-12-18T14:20:14Z.
