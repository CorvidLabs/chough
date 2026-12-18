---
kind: evidence
id: 2026-12-18-cargo-fmt-check-cargo-clippy-locked-all-targets-d-warnings-and
aliases: []
claim: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --test ci_check (7/7) --test cli (78/78) --test docs (23/23) plus 2 unit tests all passed
result: passed
evidence_kind: product-test
revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
content: e8785b56ce3dc9eff735c9cf46cdf5d675cc95c5cea08817a50707e26483a8ec
environment: local
criteria: [FLOW-18, DRIVE-1]
requirements: [REQ-cli-082]
contracts: []
limitations: []
observed: 2026-12-18T14:20:02Z
actor:
  - terminal: t1x6
---
**cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --test ci_check (7/7) --test cli (78/78) --test docs (23/23) plus 2 unit tests all passed.**

Recorded as passed in local at revision d7d2e5d6ff2c, observed 2026-12-18T14:20:02Z.
