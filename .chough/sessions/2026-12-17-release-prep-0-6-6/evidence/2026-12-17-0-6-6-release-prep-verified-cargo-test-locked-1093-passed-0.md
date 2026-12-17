---
kind: evidence
id: 2026-12-17-0-6-6-release-prep-verified-cargo-test-locked-1093-passed-0
aliases: []
claim: "0.6.6 release prep verified: cargo test --locked (1093 passed, 0 failed, 1 ignored), cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo package --list --locked (64 files), cargo publish --dry-run --locked"
result: passed
evidence_kind: structural
revision: 3fb163f1591d323c3fc4516749694c09b6712669
content: 691ec7d03953e0bdc80b2637855c8566fc25496d293d8f44d8d4f190724dd380
environment: local
criteria: [LIFE-9, LIFE-21]
requirements: []
contracts: []
limitations: []
observed: 2026-12-17T16:07:02Z
actor:
  - terminal: t1x6
---
**0.6.6 release prep verified: cargo test --locked (1093 passed, 0 failed, 1 ignored), cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo package --list --locked (64 files), cargo publish --dry-run --locked.**

Recorded as passed in local at revision 3fb163f1591d, observed 2026-12-17T16:07:02Z.
