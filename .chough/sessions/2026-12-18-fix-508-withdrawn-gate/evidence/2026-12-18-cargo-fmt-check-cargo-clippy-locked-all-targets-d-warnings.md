---
kind: evidence
id: 2026-12-18-cargo-fmt-check-cargo-clippy-locked-all-targets-d-warnings
aliases: []
claim: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked --bin chough (139 passed), and integration tests (checkpoint, relay, gates, sessions, stages, doctor, timing, cli, changelog) all passed
result: passed
evidence_kind: product-test
revision: ec22503441e242bb6118c567fb3f561e8aff0ce0
content: df9765c2b5b7134d1aa274c0fe9ba5f99779c2f33a1b155726f8e680525bb182
environment: local-macos
criteria: [DRIVE-24]
requirements: [REQ-history-012]
contracts: []
limitations: []
observed: 2026-12-18T03:20:28Z
actor:
  - terminal: t1x6
---
**cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked --bin chough (139 passed), and integration tests (checkpoint, relay, gates, sessions, stages, doctor, timing, cli, changelog) all passed.**

Recorded as passed in local-macos at revision ec22503441e2, observed 2026-12-18T03:20:28Z.
