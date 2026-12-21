---
kind: session
id: 2026-12-21-fix-388
aliases: [fix-388]
objective: "Chough works without SpecSync: gates drive nothing with no native change, cases link no requirement, a passing evidence add counts at test, next shows Run lines, specsync_actor optional (#388)"
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-388
pr: ""
criteria: [FLOW-23, FLOW-15, LIFE-4]
requirements: []
cases:
  - TC-cli-gates-drive-nothing-without-specsync
  - TC-cli-cases-without-specsync
  - TC-cli-manual-evidence-counts-without-a-native-change
  - TC-cli-run-lines-without-specsync
  - TC-cli-forward-move-replaces-the-agents-next-action
  - TC-records-no-native-change-closes-a-scope-gate
  - TC-records-specsync-actor-missing
  - TC-cli-0093
design: []
files: []
observations:
  - 2026-12-21-tc-cli-gates-drive-nothing-without-specsync
  - 2026-12-21-tc-cli-cases-without-specsync
  - 2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change
  - 2026-12-21-tc-cli-run-lines-without-specsync
  - 2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action
  - 2026-12-21-tc-records-no-native-change-closes-a-scope-gate
  - 2026-12-21-tc-records-specsync-actor-missing
  - 2026-12-21-tc-cli-gates-drive-nothing-without-specsync-154f05
  - 2026-12-21-tc-cli-cases-without-specsync-e99e89
  - 2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change-7b23fa
  - 2026-12-21-tc-cli-run-lines-without-specsync-7d1918
  - 2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action-60ba7c
  - 2026-12-21-tc-records-no-native-change-closes-a-scope-gate-9595ad
  - 2026-12-21-tc-records-specsync-actor-missing-bcb23b
  - 2026-12-21-tc-cli-gates-drive-nothing-without-specsync-f8a424
  - 2026-12-21-tc-cli-cases-without-specsync-4419ac
  - 2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change-c05546
  - 2026-12-21-tc-cli-run-lines-without-specsync-1c646d
  - 2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action-caf43f
  - 2026-12-21-tc-records-no-native-change-closes-a-scope-gate-1d90ae
  - 2026-12-21-tc-records-specsync-actor-missing-a7fa4f
  - 2026-12-21-tc-cli-0093
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Chough works without SpecSync: gates drive nothing with no native change, cases link no requirement, a passing evidence add counts at test, next shows Run lines, specsync_actor optional (#388)

## Goal

Chough works without SpecSync: gates drive nothing with no native change, cases link no requirement, a passing evidence add counts at test, next shows Run lines, specsync_actor optional (#388)

## Where it stands

## Decisions and why

- 0xLeif decided "Implementation review of fix-388": "1" (Claude Code session (hc t2gc), 2026-12-21, Leif's reply choosing option 1, "Accept #388", to the question whether Chough keeps working without SpecSync (accept #388), after the review request for fix-388 (list 8276398652b6, gate 1)); recorded by claude-code-t2gc; a relayed claim, not authenticated; ran specsync change review fix-388 as 0xLeif with verdict pass

## What was verified

- [Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-gates-drive-nothing-without-specsync.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-cases-without-specsync.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change.md)
- [Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-run-lines-without-specsync.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-records-no-native-change-closes-a-scope-gate.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-records-specsync-actor-missing.md)
- [Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-gates-drive-nothing-without-specsync-154f05.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-cases-without-specsync-e99e89.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change-7b23fa.md)
- [Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-run-lines-without-specsync-7d1918.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action-60ba7c.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-no-native-change-closes-a-scope-gate-9595ad.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-specsync-actor-missing-bcb23b.md)
- [Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-gates-drive-nothing-without-specsync-f8a424.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-cases-without-specsync-4419ac.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change-c05546.md)
- [Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-run-lines-without-specsync-1c646d.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action-caf43f.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-no-native-change-closes-a-scope-gate-1d90ae.md)
- [Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-specsync-actor-missing-a7fa4f.md)
- [Ran cargo test --locked --test cases -- --exact a_requirement_of_another_module_names_the_cases_file_that_binds_it for TC-cli-0093: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-0093.md)

## Open threads

## Timeline

- 2026-12-21T21:47:19Z · start · intent → intent · fix-388 ^t-b932c0
  - revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
  - by: claude-code (hc t2gc)
- 2026-12-21T21:47:19Z · advance · intent → design ·  ^t-bfaa96
  - revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
  - by: claude-code (hc t2gc)
- 2026-12-21T21:47:19Z · skip · design → plan · CLI behavior only; nothing visual ^t-bd699f
  - revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
  - by: claude-code (hc t2gc)
- 2026-12-21T21:49:17Z · advance · plan → build · native:approved ^t-2fa5fd
  - native_change: fix-388
  - gate: native:approved
  - revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
  - by: claude-code (hc t2gc)
- 2026-12-21T21:50:42Z · advance · build → test · native:approved ^t-087b7a
  - native_change: fix-388
  - gate: native:approved
  - revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
  - by: claude-code (hc t2gc)
- 2026-12-21T21:50:57Z · advance · test → accept · native:verifying ^t-3c0070
  - native_change: fix-388
  - gate: native:verifying
  - revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
  - by: claude-code (hc t2gc)
- 2026-12-21T21:51:04Z · gate-opened · accept → accept · Implementation review of fix-388 ^t-84b8dc
  - native_change: fix-388
  - revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
  - holds: accept
  - drives: review
  - by: claude-code (hc t2gc)
- 2026-12-21T22:16:51Z · gate-closed · accept → accept · Implementation review of fix-388 ^t-b3a45b
  - native_change: fix-388
  - revision: bf992de7b19c62e3768dbaae54fc0bf5b2d28286
  - relayed_by:
    - decided_by: 0xLeif
    - words: 1
    - where: Claude Code session (hc t2gc), 2026-12-21, Leif's reply choosing option 1, "Accept #388", to the question whether Chough keeps working without SpecSync (accept #388), after the review request for fix-388 (list 8276398652b6, gate 1)
    - recorded_by: claude-code-t2gc
    - summary_digest: 3850ed34bf0f840307c8570c296d8b39c6d10afd4d7a119e3e32ae1a48e386f5
    - list: 8276398652b6
    - native: specsync change review fix-388
    - actor: 0xLeif
  - by: claude-code (hc t2gc)
- 2026-12-21T22:16:53Z · advance · accept → done · native:archived ^t-adb337
  - native_change: fix-388
  - gate: native:archived
  - revision: bf992de7b19c62e3768dbaae54fc0bf5b2d28286
  - by: claude-code (hc t2gc)
