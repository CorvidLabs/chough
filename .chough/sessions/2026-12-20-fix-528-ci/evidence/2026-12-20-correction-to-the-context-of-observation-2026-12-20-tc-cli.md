---
kind: evidence
id: 2026-12-20-correction-to-the-context-of-observation-2026-12-20-tc-cli
aliases: []
claim: "Correction to the context of observation 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected-010579: fledge run linux-verify was NOT run on this machine. The chough-linux:3 image removes the cargo registry, so the lane rebuilds every dependency from scratch inside the container, past the 10-minute bound this task sets for any command. What was verified locally: cargo test --quiet (whole suite, exit 0), fledge run fmt/test/lint (exit 0), chough cases check (valid), chough cases run --environment local TC-cli-restore-note-wording (passed), and a type-check of the Linux-gated test body by temporarily removing the cfg gate and running cargo check --test change - which caught and fixed a compile error in the added assertion (assert_eq! on Result<Vec<u8>, io::Error>, no PartialEq), the gate then restored byte-identically. The Linux runtime proof is CI's ubuntu job."
result: not-run
evidence_kind: structural
revision: a5c6516e52aa0a37a61343730769a52ab870e700
content: 4e8cfe12e8038f6aa60f9efc0bd40f232a394d255eab192f834067d480b5b20a
environment: local
criteria: [FLOW-14]
requirements: []
contracts: []
limitations: [a corrective record appended to an earlier observation; history is not rewritten]
observed: 2026-12-20T04:08:31Z
actor:
  - terminal: t29c
---
**Correction to the context of observation 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected-010579: fledge run linux-verify was NOT run on this machine. The chough-linux:3 image removes the cargo registry, so the lane rebuilds every dependency from scratch inside the container, past the 10-minute bound this task sets for any command. What was verified locally: cargo test --quiet (whole suite, exit 0), fledge run fmt/test/lint (exit 0), chough cases check (valid), chough cases run --environment local TC-cli-restore-note-wording (passed), and a type-check of the Linux-gated test body by temporarily removing the cfg gate and running cargo check --test change - which caught and fixed a compile error in the added assertion (assert_eq! on Result<Vec<u8>, io::Error>, no PartialEq), the gate then restored byte-identically. The Linux runtime proof is CI's ubuntu job.**

Recorded as not-run in local at revision a5c6516e52aa, observed 2026-12-20T04:08:31Z.
