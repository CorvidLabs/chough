---
kind: evidence
id: 2026-12-05-0-6-5-prep-cargo-test-locked-1058-0-fledge-run-release-check
aliases: []
claim: "0.6.5 prep: cargo test --locked 1058/0; fledge run release-check exit 0; Cargo.toml+lock 0.6.5; CHANGELOG [0.6.5] dated 2026-12-05 with #456/#454/#455"
result: passed
evidence_kind: structural
revision: 6784c37a23bdd435781ea8b011c2fef2d71fcdbc
content: a662a2165d881ed9652a0741316ceda1ac5ef7a9b2ccf6ebb62d5bca0a408229
environment: local
criteria: [FLOW-11]
requirements: [REQ-cli-073]
contracts: []
limitations:
  - "recorded on a toolchain that differs from CI: differs: SpecSync 6.4.1 (CI 6.4.0); Fledge 1.8.1 (CI 1.8.0)\n2026-11-24T00:27:07Z\nHI: installed 0.8.0, CI pins 0.8.0\nSpecSync: installed 6.4.1, CI pins 6.4.0\nFledge: installed 1.8.1, CI pins 1.8.0\nRust"
observed: 2026-12-05T03:52:51Z
actor:
  - terminal: t14z
---
**0.6.5 prep: cargo test --locked 1058/0; fledge run release-check exit 0; Cargo.toml+lock 0.6.5; CHANGELOG [0.6.5] dated 2026-12-05 with #456/#454/#455.**

Recorded as passed in local at revision 6784c37a23bd, observed 2026-12-05T03:52:51Z.
