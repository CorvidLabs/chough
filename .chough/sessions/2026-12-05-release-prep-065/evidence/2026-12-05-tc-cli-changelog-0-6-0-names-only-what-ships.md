---
kind: evidence
id: 2026-12-05-tc-cli-changelog-0-6-0-names-only-what-ships
aliases: []
claim: "Ran cargo test --locked --test changelog -- --exact the_0_6_0_also_list_names_nothing_0_6_0_removed for TC-cli-changelog-0-6-0-names-only-what-ships: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-changelog-0-6-0-names-only-what-ships]
case_digest: [9cfdfa019b484f365a9eaad6a8cf06597ee715aaf04b8a7883186168259ead0a]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - changelog
  - "--"
  - "--exact"
  - the_0_6_0_also_list_names_nothing_0_6_0_removed
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 6784c37a23bdd435781ea8b011c2fef2d71fcdbc
content: a662a2165d881ed9652a0741316ceda1ac5ef7a9b2ccf6ebb62d5bca0a408229
environment: local
fingerprint: sha256:cf94cc6fe25e529ed14a331f0bcee5e65c0c61c5822478e1505f330b65f29e7a
criteria: [FLOW-18]
requirements: [REQ-cli-019]
contracts: [specs/cli/cli.spec.md]
limitations:
  - inherited environment variables were not recorded
  - "recorded on a toolchain that differs from CI: differs: SpecSync 6.4.1 (CI 6.4.0); Fledge 1.8.1 (CI 1.8.0)\\n2026-11-24T00:27:07Z\\nHI: installed 0.8.0, CI pins 0.8.0\\nSpecSync: installed 6.4.1, CI pins 6.4.0\\nFledge: installed 1.8.1, CI pins 1.8.0\\nRust"
observed: 2026-12-05T03:53:05Z
actor:
  - terminal: t14z
---
**Ran cargo test --locked --test changelog -- --exact the_0_6_0_also_list_names_nothing_0_6_0_removed for TC-cli-changelog-0-6-0-names-only-what-ships: passed (exit 0, tests run 1).**

Recorded as passed in local at revision 6784c37a23bd, observed 2026-12-05T03:53:05Z. The raw log stays in the machine-local store.
