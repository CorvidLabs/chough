---
kind: session
id: 2026-12-19-fix-528-wave1
aliases: [fix-528-wave1]
objective: "Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all'"
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-528
pr: ""
criteria: [FLOW-14]
requirements: []
cases:
  - TC-cli-refused-check-restores-tree
  - TC-cli-refused-check-keeps-the-agents-work
  - TC-cli-check-passthrough
  - TC-cli-restore-note-wording
design: []
files: []
observations:
  - 2026-12-19-tc-cli-refused-check-restores-tree
  - 2026-12-19-tc-cli-refused-check-keeps-the-agents-work
  - 2026-12-19-tc-cli-check-passthrough
  - 2026-12-19-tc-cli-restore-note-wording
  - 2026-12-19-tc-cli-refused-check-keeps-the-agents-work-5b9e5d
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all'

## Goal

Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all'

## Where it stands

- Fix implemented in src/change.rs (CheckSnapshot capture/restore + restore note in write() for the check step); 5 integration tests + 1 unit test in tests/change.rs and src/change.rs, red first then green; cargo test --locked, fledge run fmt, fledge run lint all exit 0; chough change new fix-528, answers, artifacts, delta adding REQ-cli-083, changelog fragment, chough change ready passes (exit 0).
- Review must-fix 1: changelog.d/2026-12-19-fix-528.md trailing newline added (was 0x2e, now 0x0a), and the other six write-tool files re-checked.
- Review must-fix 2: capture no longer conflates 'outside git' with 'git failed / non-UTF-8 status'; inside a repo an uncapturable state now yields PreCheck::Unprotected and a stderr note saying the refusal passed through unprotected and why - never silent.
- Advisory 3: dirty symlinks are captured by target (symlink_metadata + read_link) and restored as symlinks, never written through; new test a_refused_check_restores_a_dirty_symlink_as_a_symlink.
- Advisory 4: a dirty directory (submodule) is skipped with a warning instead of a spurious remove_file error every refused check.
- Advisory 5: per-file capture capped at 64 MiB; an over-cap dirty file is skipped with a warning instead of read into RAM.
- Advisory 6: the index is restored via a temp file + rename so a crash mid-write cannot corrupt it.
- Advisory 7: gitignored paths (SpecSync hash cache, lock) documented as a known limitation in a code comment and the changelog; no ignored-path scanning added.
- Advisory 8: symlink test added; plus a corrupt-index test proving the unprotected note fires when the repo state cannot be read. The non-UTF-8-path test is Linux-gated because macOS rejects non-UTF-8 filenames at open().
- cargo test --locked exit 0 (55 change tests + full suite), fledge run fmt exit 0, fledge run lint exit 0. Renumber + review fixes committed (84f0cbca, 4817e65d).
- Coordinator t1x6 diff-verified the ID-only renumber, closed the approve-driving gate on Leif's standing words (recorded by him), and chough change check fix-528 exited 0: 'Verified, committed, and consistent' (commits 75543afc, 2d8f6477, pushed); verification records regenerated with REQ-cli-084.
- chough stage advance --to accept: exit 0, intent -> accept on one native read (gate native:verifying).
- Added .chough/cases/cli.refused-check-restores-tree.cases.toml covering REQ-cli-084's three acceptance criteria plus the note wording; chough cases check exit 0 (valid: true); chough cases run --environment local exited 0 for all four cases (TC-cli-refused-check-restores-tree, TC-cli-refused-check-keeps-the-agents-work, TC-cli-check-passthrough, TC-cli-restore-note-wording).
- t270 low-4 fixed (commit 02a0e5b1, pushed): capture() now records Saved::Skipped('could not be read before the step (...)') when a regular dirty file cannot be read, so a transient read failure no longer turns into destroying the agent's file as a 'deletion' on a refused check; red-first test a_refused_check_leaves_an_unreadable_file_alone (chmod 000, root-skipping) failed before the fix and passes after. cargo test --locked exit 0 (59 groups ok), fledge run fmt exit 0, fledge run lint exit 0.
- Coordinator CALL: YES - bound a_refused_check_leaves_an_unreadable_file_alone into TC-cli-refused-check-keeps-the-agents-work (one more --exact filter, expect_output 2->3, title and expected updated); chough cases check exit 0 (valid: true), chough cases run --environment local TC-cli-refused-check-keeps-the-agents-work exit 0 (outcome passed, 3 tests). #528 fully done pending the review gate.

## Decisions and why

- 0xLeif decided "Approve the scope of fix-528-wave1 (chough #528)": "I approve whatever you are aligned with on chough and all" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'I approve whatever you are aligned with on chough and all', 2026-12-18 18:52 America/Denver); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-528 as 0xLeif
- 0xLeif decided "Approve the renumbered delta body (REQ-cli-083→084, mechanical) for fix-528": "I approve whatever you are aligned with on chough and all" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-18 18:52 America/Denver; recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); re-approval bound to the mechanically renumbered REQ-cli-084 delta body (ID-only 083->084, wording byte-identical, diff-verified)); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-528 as 0xLeif
- 0xLeif decided "Implementation review of fix-528": "I approve all" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 14:46 America/Denver — Leif's 'I approve all' answering the hub digest blockers item 1 (wave-1 chough ship call); review gate for fix-528 closed through ship per his approval); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change review fix-528 as 0xLeif with verdict pass

## What was verified

- [Ran cargo test --locked --test change -- --exact a_refused_materialize_commit_restores_the_tree_and_the_index for TC-cli-refused-check-restores-tree: passed (exit 0).](evidence/2026-12-19-tc-cli-refused-check-restores-tree.md)
- [Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0).](evidence/2026-12-19-tc-cli-refused-check-keeps-the-agents-work.md)
- [Ran cargo test --locked --test change -- --exact a_committed_check_is_left_alone a_failed_check_that_wrote_nothing_passes_through_untouched a_refused_check_outside_git_passes_through a_refused_check_when_the_repository_state_cannot_be_read_says_it_is_unprotected for TC-cli-check-passthrough: passed (exit 0).](evidence/2026-12-19-tc-cli-check-passthrough.md)
- [Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: passed (exit 0).](evidence/2026-12-19-tc-cli-restore-note-wording.md)
- [Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink a_refused_check_leaves_an_unreadable_file_alone for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0).](evidence/2026-12-19-tc-cli-refused-check-keeps-the-agents-work-5b9e5d.md)

## Open threads

## Timeline

- 2026-12-19T15:22:04Z · start · intent → intent · Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all' ^t-2d6b05
  - revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
  - by: unknown agent (hc t1x6)
- 2026-12-19T15:22:04Z · gate-opened · intent → intent · Approve the scope of fix-528-wave1 (chough #528) ^t-43930b
  - revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t1x6)
- 2026-12-19T16:41:18Z · gate-closed · intent → intent · Approve the scope of fix-528-wave1 (chough #528) ^t-18b890
  - native_change: fix-528
  - revision: a39469ed1feab1f8653c39a1f412a4d7ec9b1e70
  - relayed_by:
    - decided_by: 0xLeif
    - words: I approve whatever you are aligned with on chough and all
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'I approve whatever you are aligned with on chough and all', 2026-12-18 18:52 America/Denver
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - native: specsync change approve fix-528
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-19T18:06:01Z · gate-opened · intent → intent · Approve the renumbered delta body (REQ-cli-083→084, mechanical) for fix-528 ^t-872010
  - native_change: fix-528
  - revision: 2be2b950690883853159c9f7a515bc314f58d85b
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t1x6)
- 2026-12-19T18:06:37Z · direct-native-write · intent → intent · fix-528's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state stays approved ^t-5333c1
  - native_change: fix-528
  - revision: 2be2b950690883853159c9f7a515bc314f58d85b
  - direct_write:
    - change: fix-528
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: approved
    - after_state: approved
  - by: unknown agent (hc t1x6)
- 2026-12-19T18:06:37Z · direct-native-write · intent → intent · fix-528's lifecycle records changed outside Chough: state.json changed, verification-attempts.json removed; state implementing → approved ^t-126617
  - native_change: fix-528
  - revision: 2be2b950690883853159c9f7a515bc314f58d85b
  - direct_write:
    - change: fix-528
    - files:
      - state.json: changed
      - verification-attempts.json: removed
    - before_state: implementing
    - after_state: approved
  - by: unknown agent (hc t1x6)
- 2026-12-19T18:06:37Z · gate-closed · intent → intent · Approve the renumbered delta body (REQ-cli-083→084, mechanical) for fix-528 ^t-075820
  - native_change: fix-528
  - revision: 2be2b950690883853159c9f7a515bc314f58d85b
  - relayed_by:
    - decided_by: 0xLeif
    - words: I approve whatever you are aligned with on chough and all
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-18 18:52 America/Denver; recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); re-approval bound to the mechanically renumbered REQ-cli-084 delta body (ID-only 083->084, wording byte-identical, diff-verified)
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - native: specsync change approve fix-528
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-19T18:09:32Z · advance · intent → design ·  ^t-289a30
  - native_change: fix-528
  - revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
  - by: unknown agent (hc t26h)
- 2026-12-19T18:09:32Z · advance · design → plan ·  ^t-a42937
  - native_change: fix-528
  - revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
  - by: unknown agent (hc t26h)
- 2026-12-19T18:09:32Z · advance · plan → build · native:verifying ^t-4cd95a
  - native_change: fix-528
  - gate: native:verifying
  - revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
  - by: unknown agent (hc t26h)
- 2026-12-19T18:09:32Z · advance · build → test · native:verifying ^t-6a68c4
  - native_change: fix-528
  - gate: native:verifying
  - revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
  - by: unknown agent (hc t26h)
- 2026-12-19T18:09:32Z · advance · test → accept · native:verifying ^t-d30ce0
  - native_change: fix-528
  - gate: native:verifying
  - revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
  - by: unknown agent (hc t26h)
- 2026-12-19T21:57:51Z · gate-opened · accept → accept · Implementation review of fix-528 ^t-ed2713
  - native_change: fix-528
  - revision: 3463f44d3452fda8cfd8a0b0c4199673ec1bc028
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1x6)
- 2026-12-19T22:00:28Z · direct-native-write · accept → accept · fix-528's lifecycle records changed outside Chough: state.json changed, verification.json changed, verification-attempts.json changed; state stays verifying ^t-df7b0b
  - native_change: fix-528
  - revision: b14ae3e6b4a8eea899625c00520e805f33147b76
  - direct_write:
    - change: fix-528
    - files:
      - state.json: changed
      - verification.json: changed
      - verification-attempts.json: changed
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t1x6)
- 2026-12-19T22:00:28Z · gate-closed · accept → accept · Implementation review of fix-528 ^t-35a262
  - native_change: fix-528
  - revision: b14ae3e6b4a8eea899625c00520e805f33147b76
  - relayed_by:
    - decided_by: 0xLeif
    - words: I approve all
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 14:46 America/Denver — Leif's 'I approve all' answering the hub digest blockers item 1 (wave-1 chough ship call); review gate for fix-528 closed through ship per his approval
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - summary_digest: 0e7634d35f8747da22ad22c4b21e1eea9211315c2ad17b171b066c7d99614a91
    - list: 971ee10843d7
    - native: specsync change review fix-528
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-19T22:00:32Z · advance · accept → done · native:archived ^t-32befc
  - native_change: fix-528
  - gate: native:archived
  - revision: b14ae3e6b4a8eea899625c00520e805f33147b76
  - by: unknown agent (hc t1x6)
