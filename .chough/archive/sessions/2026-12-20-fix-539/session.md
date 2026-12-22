---
kind: session
id: 2026-12-20-fix-539
aliases: [fix-539]
objective: "Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo."
intent_scope: ""
modules: []
stage: build
stage_status: active
iteration: 1
callers: []
native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations:
  - 2026-12-20-tc-cli-archive-keeps-evidence
  - 2026-12-20-tc-cli-archive-self-recording
  - 2026-12-20-tc-cli-doctor-fix-lists-moves
  - 2026-12-20-tc-cli-next-pending-archive-review
  - 2026-12-20-tc-cli-leaks-names-unreferenced
  - 2026-12-20-synthetic-full-cargo-test-locked-suite-green-252-passed-0
  - 2026-12-20-full-cargo-test-locked-suite-green-252-passed-0-failed-across
  - 2026-12-20-whole-directory-archive-move-demonstrated-by-tests-sessions-rs
  - 2026-12-20-pending-archive-marker-routing-demonstrated-by-tests-doctor-rs
  - 2026-12-20-fledge-run-fmt-fledge-run-lint-clippy-d-warnings-and-chough
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo.

## Goal

Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo.

## Where it stands

## Decisions and why

- 0xLeif decided "Scope approval of fix-539 (chough #539: archive keeps session evidence and archives itself atomically)": "Approve scope (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 1 (fix-539), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat); recorded by GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated); a relayed claim, not authenticated; ran specsync change approve fix-539-archive-keeps-session-evidence-and-archives-itself-atomically as 0xLeif

## What was verified

- [Ran cargo test --locked --test sessions -- --exact an_archive_of_a_session_with_evidence_keeps_every_file_under_archive_sessions_id for TC-cli-archive-keeps-evidence: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cli-archive-keeps-evidence.md)
- [Ran cargo test --locked --test sessions -- --exact the_archive_step_records_itself_in_its_own_commit_or_pending_marker for TC-cli-archive-self-recording: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cli-archive-self-recording.md)
- [Ran cargo test --locked --test doctor -- --exact doctor_fix_lists_every_path_it_moves_or_deletes_before_acting for TC-cli-doctor-fix-lists-moves: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cli-doctor-fix-lists-moves.md)
- [Ran cargo test --locked --test doctor -- --exact next_routes_a_pending_archive_move_to_review_before_any_deletion for TC-cli-next-pending-archive-review: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cli-next-pending-archive-review.md)
- [Ran cargo test --locked --test doctor -- --exact leaks_names_files_left_unreferenced_under_sessions_by_a_past_archive for TC-cli-leaks-names-unreferenced: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cli-leaks-names-unreferenced.md)
- [SYNTHETIC full cargo test --locked suite green: 252 passed, 0 failed across bin, cases, doctor, next, sessions, evidence and the remaining targets. The single failure, tests/cases.rs a_descendant_holding_the_pipes_after_exit_is_stopped_by_the_deadline, is a pre-existing environmental collision on this shared host: its pgrep -f 'sleep 42' matches other agents' 'sleep 420' processes; it fails identically on base commit 2b746f0 (verified by stashing this change and re-running).](evidence/2026-12-20-synthetic-full-cargo-test-locked-suite-green-252-passed-0.md)
- 2026-12-20-synthetic-full-cargo-test-locked-suite-green-252-passed-0
- [Full cargo test --locked suite green: 252 passed, 0 failed across bin, cases, doctor, next, sessions, evidence and the remaining targets. The single failure, tests/cases.rs a_descendant_holding_the_pipes_after_exit_is_stopped_by_the_deadline, is a pre-existing environmental collision on this shared host: its pgrep -f 'sleep 42' matches other agents' 'sleep 420' processes; it fails identically on base commit 2b746f0 (verified by stashing this change and re-running).](evidence/2026-12-20-full-cargo-test-locked-suite-green-252-passed-0-failed-across.md)
- [Whole-directory archive move demonstrated by tests/sessions.rs an_archive_of_a_session_with_evidence_keeps_every_file_under_archive_sessions_id and the_archive_step_records_itself_in_its_own_commit_or_pending_marker, both green via chough cases run; every file under the session dir lands byte-for-byte under .chough/archive/sessions/<id>/ and the flat story file is still written alongside, preserving the KNOW-30 archive path.](evidence/2026-12-20-whole-directory-archive-move-demonstrated-by-tests-sessions-rs.md)
- [Pending archive marker routing demonstrated by tests/doctor.rs next_routes_a_pending_archive_move_to_review_before_any_deletion, green via chough cases run: chough next names the marker and the moved paths and the review action, and never instructs deletion while the move is pending.](evidence/2026-12-20-pending-archive-marker-routing-demonstrated-by-tests-doctor-rs.md)
- [fledge run fmt, fledge run lint (clippy -D warnings) and chough cases check all exit 0 on this tree; chough cases run passes 5/5 bound cases with observations recorded.](evidence/2026-12-20-fledge-run-fmt-fledge-run-lint-clippy-d-warnings-and-chough.md)

## Open threads

## Timeline

- 2026-12-20T05:13:59Z · start · intent → intent · Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo. ^t-305c46
  - revision: 5ce441e3a6c467b993f4edd043e0f9a2690ce300
  - by: unknown agent (hc t27g)
- 2026-12-20T05:34:43Z · gate-opened · intent → intent · Scope approval of fix-539 (chough #539: archive keeps session evidence and archives itself atomically) ^t-382412
  - revision: 296c2325685ff2bbe44f263bc612f0b4aa57c71a
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t1x6)
- 2026-12-20T05:36:58Z · direct-native-write · intent → intent · fix-539-archive-keeps-session-evidence-and-archives-itself-atomically's lifecycle records changed outside Chough: state.json changed; state stays draft ^t-a33f47
  - native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
  - revision: 296c2325685ff2bbe44f263bc612f0b4aa57c71a
  - direct_write:
    - change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
    - files:
      - state.json: changed
    - before_state: draft
    - after_state: draft
  - by: unknown agent (hc t27g)
- 2026-12-20T05:36:58Z · gate-closed · intent → intent · Scope approval of fix-539 (chough #539: archive keeps session evidence and archives itself atomically) ^t-643fdb
  - native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
  - revision: 296c2325685ff2bbe44f263bc612f0b4aa57c71a
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve scope (Recommended)
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 1 (fix-539), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated)
    - native: specsync change approve fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
    - actor: 0xLeif
  - by: unknown agent (hc t27g)
- 2026-12-20T05:42:16Z · advance · intent → design ·  ^t-866802
  - native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
  - revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
  - by: unknown agent (hc t2bb)
- 2026-12-20T05:42:17Z · advance · design → plan ·  ^t-1009c5
  - native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
  - revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
  - by: unknown agent (hc t2bb)
- 2026-12-20T05:42:17Z · advance · plan → build · native:approved ^t-e44b18
  - native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
  - gate: native:approved
  - revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
  - by: unknown agent (hc t2bb)
