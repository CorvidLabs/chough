---
kind: session
id: 2026-12-21-fix-561
aliases: [fix-561]
objective: "Mark the local hc template supported now that #220 qualified local agents; close #561"
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: fix-561
pr: ""
criteria: [LIFE-22, LIFE-24]
requirements: []
cases: [TC-cli-local-template-supported]
design: []
files: []
observations:
  - 2026-12-21-tc-cli-local-template-supported
  - 2026-12-21-tc-cli-local-template-supported-35611b
  - 2026-12-21-tc-cli-local-template-supported-82f267
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of fix-561
    holds: accept
    drives: review
    opened: 2026-12-21T21:03:14Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Mark the local hc template supported now that #220 qualified local agents; close #561

## Goal

Mark the local hc template supported now that #220 qualified local agents; close #561

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test integrations -- --exact no_integration_doc_still_calls_the_local_template_unqualified for TC-cli-local-template-supported: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-local-template-supported.md)
- [Ran cargo test --locked --test integrations -- --exact no_integration_doc_still_calls_the_local_template_unqualified for TC-cli-local-template-supported: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-local-template-supported-35611b.md)
- [Ran cargo test --locked --test integrations -- --exact no_integration_doc_still_calls_the_local_template_unqualified for TC-cli-local-template-supported: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-local-template-supported-82f267.md)

## Open threads

## Timeline

- 2026-12-21T20:42:11Z · start · intent → intent · fix-561 ^t-f2ede3
  - revision: 742250018d1737e02c7f746aed4e95dc56e93b69
  - by: claude-code (hc t2gc)
- 2026-12-21T20:42:11Z · advance · intent → design ·  ^t-4f237d
  - revision: 742250018d1737e02c7f746aed4e95dc56e93b69
  - by: claude-code (hc t2gc)
- 2026-12-21T20:42:12Z · skip · design → plan · Docs, manifest and template status only; nothing visual ^t-f19a89
  - revision: 742250018d1737e02c7f746aed4e95dc56e93b69
  - by: claude-code (hc t2gc)
- 2026-12-21T20:42:55Z · advance · plan → build · native:approved ^t-3c24dc
  - native_change: fix-561
  - gate: native:approved
  - revision: 742250018d1737e02c7f746aed4e95dc56e93b69
  - by: claude-code (hc t2gc)
- 2026-12-21T21:02:56Z · advance · build → test · native:approved ^t-c1d97e
  - native_change: fix-561
  - gate: native:approved
  - revision: 742250018d1737e02c7f746aed4e95dc56e93b69
  - by: claude-code (hc t2gc)
- 2026-12-21T21:03:09Z · advance · test → accept · native:verifying ^t-ea475b
  - native_change: fix-561
  - gate: native:verifying
  - revision: 742250018d1737e02c7f746aed4e95dc56e93b69
  - by: claude-code (hc t2gc)
- 2026-12-21T21:03:14Z · gate-opened · accept → accept · Implementation review of fix-561 ^t-53e093
  - native_change: fix-561
  - revision: 742250018d1737e02c7f746aed4e95dc56e93b69
  - holds: accept
  - drives: review
  - by: claude-code (hc t2gc)
