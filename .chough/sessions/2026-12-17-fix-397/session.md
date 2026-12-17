---
kind: session
id: 2026-12-17-fix-397
aliases: [fix-397]
objective: "evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397)"
intent_scope: ""
modules: []
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: ""
pr: ""
criteria: [LIFE-5]
requirements: []
cases: []
design: []
files: []
observations:
  - 2026-12-17-tc-cli-evidence-underscore-module
  - 2026-12-17-tc-cli-evidence-underscore-module-cdb0b9
bugs: []
blockers: []
waiting_on_human:
  - gate: "Approve scope of fix-397: evidence add resolves REQ-<module>-<n> to a specs/ folder spelling - as _ (src/evidence.rs, tests/cli.rs, docs/cli.md, REQ-cli-005 delta, changelog fragment, case file)"
    holds: plan
    drives: approve
    opened: 2026-12-17T00:49:51Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397)

## Goal

evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: failed (exit 101).](evidence/2026-12-17-tc-cli-evidence-underscore-module.md)
- [Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: passed (exit 0).](evidence/2026-12-17-tc-cli-evidence-underscore-module-cdb0b9.md)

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
