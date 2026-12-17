---
kind: session
id: 2026-12-17-fix-397
aliases: [fix-397]
objective: "evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397)"
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-397
pr: ""
criteria: [LIFE-5]
requirements: []
cases: []
design: []
files: []
observations:
  - 2026-12-17-tc-cli-evidence-underscore-module
  - 2026-12-17-tc-cli-evidence-underscore-module-cdb0b9
  - 2026-12-17-tc-cli-evidence-underscore-module-a6f6b7
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397)

## Goal

evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397)

## Where it stands

## Decisions and why

- Kyntrin decided "Approve scope of fix-397: evidence add resolves REQ-<module>-<n> to a specs/ folder spelling - as _ (src/evidence.rs, tests/cli.rs, docs/cli.md, REQ-cli-005 delta, changelog fragment, case file)": "Approve fix-397 scope." (Orch session chat (Claude Desktop), relayed by Orch, 2026-12-16); recorded by claude-code-chough; a relayed claim, not authenticated; ran specsync change approve fix-397 as Kyntrin
- Kyntrin decided "Implementation review of fix-397": "Fix the doc comment, then Ship fix-397 and Ship fix-474" (Orch session chat (Claude Desktop), relayed by Orch, 2026-12-16); recorded by claude-code-chough; a relayed claim, not authenticated; ran specsync change review fix-397 as Kyntrin with verdict pass

## What was verified

- [Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: failed (exit 101).](evidence/2026-12-17-tc-cli-evidence-underscore-module.md)
- [Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: passed (exit 0).](evidence/2026-12-17-tc-cli-evidence-underscore-module-cdb0b9.md)
- [Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: passed (exit 0).](evidence/2026-12-17-tc-cli-evidence-underscore-module-a6f6b7.md)

## Open threads

## Timeline

- 2026-12-17T00:48:31Z · start · intent → intent · evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397) ^t-afefe6
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code
- 2026-12-17T00:48:38Z · advance · intent → design ·  ^t-d31dd8
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code
- 2026-12-17T00:48:38Z · skip · design → plan · CLI-only fix, nothing visual changes ^t-b54a2c
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code
- 2026-12-17T00:49:51Z · gate-opened · plan → plan · Approve scope of fix-397: evidence add resolves REQ-<module>-<n> to a specs/ folder spelling - as _ (src/evidence.rs, tests/cli.rs, docs/cli.md, REQ-cli-005 delta, changelog fragment, case file) ^t-1805f2
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - holds: plan
  - drives: approve
  - by: claude-code
- 2026-12-17T01:08:43Z · gate-closed · plan → plan · Approve scope of fix-397: evidence add resolves REQ-<module>-<n> to a specs/ folder spelling - as _ (src/evidence.rs, tests/cli.rs, docs/cli.md, REQ-cli-005 delta, changelog fragment, case file) ^t-2e8606
  - native_change: fix-397
  - revision: 1efa5ddb0fe7644013a681d70a2bc8068eb10ce4
  - relayed_by:
    - decided_by: Kyntrin
    - words: Approve fix-397 scope.
    - where: Orch session chat (Claude Desktop), relayed by Orch, 2026-12-16
    - recorded_by: claude-code-chough
    - native: specsync change approve fix-397
    - actor: Kyntrin
  - by: claude-code
- 2026-12-17T01:08:50Z · advance · plan → build · native:verifying ^t-a97ca3
  - native_change: fix-397
  - gate: native:verifying
  - revision: 1efa5ddb0fe7644013a681d70a2bc8068eb10ce4
  - by: claude-code
- 2026-12-17T01:08:51Z · advance · build → test · native:verifying ^t-965b2f
  - native_change: fix-397
  - gate: native:verifying
  - revision: 1efa5ddb0fe7644013a681d70a2bc8068eb10ce4
  - by: claude-code
- 2026-12-17T01:08:52Z · advance · test → accept · native:verifying ^t-de2eff
  - native_change: fix-397
  - gate: native:verifying
  - revision: 1efa5ddb0fe7644013a681d70a2bc8068eb10ce4
  - by: claude-code
- 2026-12-17T01:09:00Z · gate-opened · accept → accept · Implementation review of fix-397 ^t-8abee2
  - native_change: fix-397
  - revision: 1efa5ddb0fe7644013a681d70a2bc8068eb10ce4
  - holds: accept
  - drives: review
  - by: claude-code
- 2026-12-17T01:17:12Z · gate-closed · accept → accept · Implementation review of fix-397 ^t-c03ed1
  - native_change: fix-397
  - revision: 3a69839f0f4a0fb77b733d9cc061c5c662a33831
  - relayed_by:
    - decided_by: Kyntrin
    - words: Fix the doc comment, then Ship fix-397 and Ship fix-474
    - where: Orch session chat (Claude Desktop), relayed by Orch, 2026-12-16
    - recorded_by: claude-code-chough
    - native: specsync change review fix-397
    - actor: Kyntrin
  - by: claude-code
- 2026-12-17T01:17:13Z · advance · accept → done · native:archived ^t-f7277d
  - native_change: fix-397
  - gate: native:archived
  - revision: 3a69839f0f4a0fb77b733d9cc061c5c662a33831
  - by: claude-code
