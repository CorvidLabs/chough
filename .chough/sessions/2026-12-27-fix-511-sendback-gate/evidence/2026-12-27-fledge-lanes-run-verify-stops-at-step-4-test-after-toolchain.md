---
kind: evidence
id: 2026-12-27-fledge-lanes-run-verify-stops-at-step-4-test-after-toolchain
aliases: []
claim: "fledge lanes run verify stops at step 4 (test) after toolchain, fmt and lint pass: the only failing test in the suite is tests/spec_split.rs every_active_case_links_a_requirement_the_specs_hold, because cli.send-back-gate.cases.toml links REQ-cli-095, which materializes into specs/cli/requirements.md only after the human's scope approval; chough cases check refuses the same link as refused:native-draft and names the human approval as the next action. The rest of the suite is green (cargo test --no-fail-fast: every target ok but this one test)."
result: failed
evidence_kind: structural
revision: b2db74c667323276ce1c127f25b98371f8da0a8c
content: 6e1cfba02bc0482836434fcb4dbe19beb421a0a9577fa7c84f5ee4bd0a16c8a6
environment: local-macos-arm64
criteria: [CLI-5]
requirements: []
contracts: []
limitations:
  - red by design while fix-511 is draft; turns green after the human's scope approval and chough change check fix-511 --no-commit materializes REQ-cli-095
observed: 2026-12-27T15:58:34Z
actor:
  - terminal: t2rf
---
**fledge lanes run verify stops at step 4 (test) after toolchain, fmt and lint pass: the only failing test in the suite is tests/spec_split.rs every_active_case_links_a_requirement_the_specs_hold, because cli.send-back-gate.cases.toml links REQ-cli-095, which materializes into specs/cli/requirements.md only after the human's scope approval; chough cases check refuses the same link as refused:native-draft and names the human approval as the next action. The rest of the suite is green (cargo test --no-fail-fast: every target ok but this one test).**

Recorded as failed in local-macos-arm64 at revision b2db74c66732, observed 2026-12-27T15:58:34Z.
