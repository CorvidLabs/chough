---
kind: evidence
id: 2026-12-19-tc-cli-unrelated-uncommitted-matcher
aliases: []
claim: "Ran cargo test --locked --bin chough -- uncommitted for TC-cli-unrelated-uncommitted-matcher: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-unrelated-uncommitted-matcher]
case_digest: [6bc98a86b54442fd456c540da3348bf1fcc8f372ef091ff83c4da9c6475cee0d]
command: [cargo, test, --locked, --bin, chough, --, uncommitted]
exit_code: 0
duration_seconds: 0
revision: 6cc65eeaa6e86327d136980a74775dbc424b002d
content: c6ce7640c5ae604a6c297d3abe2b284ea427700e65ac39b061a7d2039970efd3
environment: local
fingerprint: sha256:d7cc43e401515843e654877addf7b66b584ebd4e06ce6b028cc2aecf7c5e6ff3
criteria: [DRIVE-4]
requirements: [REQ-cli-085]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T17:54:22Z
actor:
  - terminal: t26g
---
**Ran cargo test --locked --bin chough -- uncommitted for TC-cli-unrelated-uncommitted-matcher: passed (exit 0).**

Recorded as passed in local at revision 6cc65eeaa6e8, observed 2026-12-19T17:54:22Z. The raw log stays in the machine-local store.
