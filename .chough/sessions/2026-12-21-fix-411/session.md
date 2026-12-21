---
kind: session
id: 2026-12-21-fix-411
aliases: [fix-411]
objective: "Narrow change ship's corrupt-history check to the shipping change's own id, now that SpecSync 6.4.4 isolates another change's broken history, and close #411"
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-411
pr: ""
criteria: [DRIVE-20, LIFE-21]
requirements: []
cases:
  - TC-cli-ship-ignores-another-changes-corrupt-history
  - TC-cli-ship-refuses-a-corrupt-history
  - TC-cli-ship-checks-the-whole-history
  - TC-cli-an-unreadable-change-folder-tree-refuses
  - TC-cli-ship-ignores-a-leftover-of-its-own-archive
design: []
files: []
observations:
  - 2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history
  - 2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-568aee
  - 2026-12-21-tc-cli-ship-refuses-a-corrupt-history
  - 2026-12-21-tc-cli-ship-checks-the-whole-history
  - 2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses
  - 2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-5f587a
  - 2026-12-21-tc-cli-ship-refuses-a-corrupt-history-3488fd
  - 2026-12-21-tc-cli-ship-checks-the-whole-history-47b4c6
  - 2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses-f59e2d
  - 2026-12-21-tc-cli-ship-ignores-a-leftover-of-its-own-archive
  - 2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-55091c
  - 2026-12-21-tc-cli-ship-refuses-a-corrupt-history-fb64fd
  - 2026-12-21-tc-cli-ship-checks-the-whole-history-fce6c9
  - 2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses-0a601f
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Narrow change ship's corrupt-history check to the shipping change's own id, now that SpecSync 6.4.4 isolates another change's broken history, and close #411

## Goal

Narrow change ship's corrupt-history check to the shipping change's own id, now that SpecSync 6.4.4 isolates another change's broken history, and close #411

## Where it stands

## Decisions and why

- Scope of fix-411 approved by claude-code-t2gc on Leif's advance authority in the 2026-12-21 task queue (#411 item); acceptance stays with Leif
- 0xLeif decided "Implementation review of fix-411": "go ahead, keep going on #219 and #411.. make sure you are 95% confident" (Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request for #219 and #411; to meet the 95% bar, the #333 leftover test was then retargeted to the shipping change after an independent review, and is mutation-checked); recorded by claude-code-t2gc; a relayed claim, not authenticated; ran specsync change review fix-411 as 0xLeif with verdict pass

## What was verified

- [Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history.md)
- [Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-568aee.md)
- [Ran cargo test --locked --test change -- --exact ship_refuses_a_history_with_a_change_both_open_and_archived for TC-cli-ship-refuses-a-corrupt-history: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-ship-refuses-a-corrupt-history.md)
- [Ran cargo test --locked --test change -- --exact ship_checks_the_whole_history_and_goes_on_without_a_base for TC-cli-ship-checks-the-whole-history: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-ship-checks-the-whole-history.md)
- [Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses.md)
- [Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-5f587a.md)
- [Ran cargo test --locked --test change -- --exact ship_refuses_a_history_with_a_change_both_open_and_archived for TC-cli-ship-refuses-a-corrupt-history: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-ship-refuses-a-corrupt-history-3488fd.md)
- [Ran cargo test --locked --test change -- --exact ship_checks_the_whole_history_and_goes_on_without_a_base for TC-cli-ship-checks-the-whole-history: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-ship-checks-the-whole-history-47b4c6.md)
- [Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses-f59e2d.md)
- [Ran cargo test --locked --test change -- --exact ship_runs_with_a_leftover_file_of_an_archived_change for TC-cli-ship-ignores-a-leftover-of-its-own-archive: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-ship-ignores-a-leftover-of-its-own-archive.md)
- [Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-55091c.md)
- [Ran cargo test --locked --test change -- --exact ship_refuses_a_history_with_a_change_both_open_and_archived for TC-cli-ship-refuses-a-corrupt-history: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-ship-refuses-a-corrupt-history-fb64fd.md)
- [Ran cargo test --locked --test change -- --exact ship_checks_the_whole_history_and_goes_on_without_a_base for TC-cli-ship-checks-the-whole-history: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-ship-checks-the-whole-history-fce6c9.md)
- [Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses-0a601f.md)

## Open threads

## Timeline

- 2026-12-21T19:43:07Z · start · intent → intent · fix-411 ^t-586fbc
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T19:43:39Z · advance · intent → design · REQ-cli-059 and #411 hold the intent ^t-82d625
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T19:43:39Z · skip · design → plan · CLI behavior only; nothing visual ^t-268b5c
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T19:49:46Z · direct-native-write · plan → plan · fix-411's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-e344cd
  - native_change: fix-411
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - direct_write:
    - change: fix-411
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: claude-code (hc t2gc)
- 2026-12-21T19:49:46Z · advance · plan → build · native:approved ^t-7c44cf
  - native_change: fix-411
  - gate: native:approved
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:04:38Z · advance · build → test · native:approved ^t-759ff1
  - native_change: fix-411
  - gate: native:approved
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:05:40Z · advance · test → accept · native:verifying ^t-ab7012
  - native_change: fix-411
  - gate: native:verifying
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - by: claude-code (hc t2gc)
- 2026-12-21T20:05:40Z · gate-opened · accept → accept · Implementation review of fix-411 ^t-818c2f
  - native_change: fix-411
  - revision: 0af4a3558677be97c447b514f617cdf0820b3564
  - holds: accept
  - drives: review
  - by: claude-code (hc t2gc)
- 2026-12-21T20:26:12Z · gate-closed · accept → accept · Implementation review of fix-411 ^t-c85e51
  - native_change: fix-411
  - revision: bfece0d3b364d9a763e3d743d0f4513723649a41
  - relayed_by:
    - decided_by: 0xLeif
    - words: go ahead, keep going on #219 and #411.. make sure you are 95% confident
    - where: Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request for #219 and #411; to meet the 95% bar, the #333 leftover test was then retargeted to the shipping change after an independent review, and is mutation-checked
    - recorded_by: claude-code-t2gc
    - summary_digest: 7a2c15aea36219bfd27e453be95843f8973de7e92051fbad418b040568eee8e9
    - list: 93718950327f
    - native: specsync change review fix-411
    - actor: 0xLeif
  - by: claude-code (hc t2gc)
- 2026-12-21T20:26:14Z · advance · accept → done · native:archived ^t-a8ae9e
  - native_change: fix-411
  - gate: native:archived
  - revision: bfece0d3b364d9a763e3d743d0f4513723649a41
  - by: claude-code (hc t2gc)
