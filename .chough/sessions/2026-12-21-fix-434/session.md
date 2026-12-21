---
kind: session
id: 2026-12-21-fix-434
aliases: [fix-434]
objective: "One rule for recording a request for changes: --verdict block at a review gate, --no-native only for a decision that is neither an approval nor a review; close #434"
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-434
pr: ""
criteria: [FLOW-23]
requirements: []
cases: [TC-records-request-for-changes-rule]
design: []
files: []
observations:
  - 2026-12-21-tc-records-request-for-changes-rule
  - 2026-12-21-tc-records-request-for-changes-rule-590700
  - 2026-12-21-in-a-fresh-project-chough-init-host-openai-then-the-v0-8-0
  - 2026-12-21-tc-records-request-for-changes-rule-8ebdd4
  - 2026-12-21-tc-records-request-for-changes-rule-07be38
  - 2026-12-21-tc-records-request-for-changes-rule-1158b9
  - 2026-12-21-tc-records-request-for-changes-rule-ce566a
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# One rule for recording a request for changes: --verdict block at a review gate, --no-native only for a decision that is neither an approval nor a review; close #434

## Goal

One rule for recording a request for changes: --verdict block at a review gate, --no-native only for a decision that is neither an approval nor a review; close #434

## Where it stands

## Decisions and why

- 0xLeif decided "Implementation review of fix-434": "yes continue" (Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request naming #434 (one rule for recording a request for changes; list f98c474801d1, gate 1)); recorded by claude-code-t2gc; a relayed claim, not authenticated; ran specsync change review fix-434 as 0xLeif with verdict pass

## What was verified

- [Ran cargo test --locked --test humans -- --exact the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review for TC-records-request-for-changes-rule: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-records-request-for-changes-rule.md)
- [Ran cargo test --locked --test humans -- --exact the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review for TC-records-request-for-changes-rule: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-request-for-changes-rule-590700.md)
- [In a fresh project, chough init --host openai, then the v0.8.0 references/lifecycle.md (origin/main 0af4a355) written over the installed copy: chough skill status reports it known-outdated (before the KNOWN_PREVIOUS entry it reported edited, so skill update would have kept it), and chough skill update --host openai makes it current.](evidence/2026-12-21-in-a-fresh-project-chough-init-host-openai-then-the-v0-8-0.md)
- [Ran cargo test --locked --test humans -- --exact the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review for TC-records-request-for-changes-rule: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-request-for-changes-rule-8ebdd4.md)
- [Ran cargo test --locked --test humans -- --exact the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review for TC-records-request-for-changes-rule: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-request-for-changes-rule-07be38.md)
- [Ran cargo test --locked --test humans -- --exact the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review for TC-records-request-for-changes-rule: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-request-for-changes-rule-1158b9.md)
- [REQ-cli-050's #434 criterion (the --no-native help names --verdict block for a request for changes at a review gate) is the help text tests/humans.rs::the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review checks; that test passed in case run 2026-12-21-tc-records-request-for-changes-rule-1158b9 on this tree. The case itself links only REQ-records-008, since a records case may link only records requirements (tests/spec_split.rs).](evidence/2026-12-21-tc-records-request-for-changes-rule-ce566a.md)

## Open threads

## Timeline

- 2026-12-21T20:19:12Z · start · intent → intent · fix-434 ^t-5a747f
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:19:12Z · advance · intent → design ·  ^t-f8eec0
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:19:12Z · skip · design → plan · Wording and requirement alignment; nothing visual ^t-d3e83b
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:20:49Z · advance · plan → build · native:approved ^t-c9fda3
  - native_change: fix-434
  - gate: native:approved
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:39:54Z · advance · build → test · native:approved ^t-ff86f0
  - native_change: fix-434
  - gate: native:approved
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:41:29Z · direct-native-write · test → test · fix-434's lifecycle records changed outside Chough: state.json changed, approvals.json changed, verification.json removed, verification-attempts.json removed; state verifying → approved ^t-a318d7
  - native_change: fix-434
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - direct_write:
    - change: fix-434
    - files:
      - state.json: changed
      - approvals.json: changed
      - verification.json: removed
      - verification-attempts.json: removed
    - before_state: verifying
    - after_state: approved
  - by: claude-code (hc t2gc)
- 2026-12-21T20:41:29Z · advance · test → accept · native:verifying ^t-b6d6ab
  - native_change: fix-434
  - gate: native:verifying
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:41:36Z · gate-opened · accept → accept · Implementation review of fix-434 ^t-5bb592
  - native_change: fix-434
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - holds: accept
  - drives: review
  - by: claude-code (hc t2gc)
- 2026-12-21T21:10:58Z · gate-closed · accept → accept · Implementation review of fix-434 ^t-991eb6
  - native_change: fix-434
  - revision: c0e8e84f15f52de7288a70005f4994a8bbdb46da
  - relayed_by:
    - decided_by: 0xLeif
    - words: yes continue
    - where: Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request naming #434 (one rule for recording a request for changes; list f98c474801d1, gate 1)
    - recorded_by: claude-code-t2gc
    - summary_digest: fe80a4047b616a61616663e1cca831060f232b8d8bedabefcc86c41ba990cacd
    - list: f98c474801d1
    - native: specsync change review fix-434
    - actor: 0xLeif
  - by: claude-code (hc t2gc)
- 2026-12-21T21:11:00Z · advance · accept → done · native:archived ^t-38989e
  - native_change: fix-434
  - gate: native:archived
  - revision: c0e8e84f15f52de7288a70005f4994a8bbdb46da
  - by: claude-code (hc t2gc)
