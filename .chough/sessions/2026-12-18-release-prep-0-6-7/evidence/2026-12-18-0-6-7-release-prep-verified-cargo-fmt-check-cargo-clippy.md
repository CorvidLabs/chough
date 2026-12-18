---
kind: evidence
id: 2026-12-18-0-6-7-release-prep-verified-cargo-fmt-check-cargo-clippy
aliases: []
claim: "0.6.7 release prep verified: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked (--bin chough 139 passed; package 38, skill_releases 8, changelog 19, docs 23 all passed), cargo package --list --locked (64 files), cargo publish --dry-run --locked"
result: passed
evidence_kind: structural
revision: 2ed4273711887c60c7763e5b79db3e332d0116d1
content: 651598e1ccce68049db2f9ce6a1ba004539d5fa1b8e21e0fdd94ec452904c256
environment: local
criteria: [LIFE-9, LIFE-21]
requirements: []
contracts: []
limitations: []
observed: 2026-12-18T01:40:30Z
actor:
  - terminal: t1x6
---
**0.6.7 release prep verified: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked (--bin chough 139 passed; package 38, skill_releases 8, changelog 19, docs 23 all passed), cargo package --list --locked (64 files), cargo publish --dry-run --locked.**

Recorded as passed in local at revision 2ed427371188, observed 2026-12-18T01:40:30Z.
