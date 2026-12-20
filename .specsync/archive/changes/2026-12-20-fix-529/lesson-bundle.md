# Lesson bundle: fix-529

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 529
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/change.rs, tests/change.rs, changelog.d/2026-12-19-fix-529.md
- **Acceptance**: With an active session that records no native change, a successful chough change new records the created change's id as the session's native_change (removing any no_native_change reason), so an approve-driving scope gate closes with the human's relay and never refuses refused:no-native-change after the human answered. A session that already records a different native change is left byte-identical with a stderr warning. A SpecSync reply reporting no change id leaves the command's behavior unchanged.

## Evidence

- Verification commit: `82207eb6fe07ef720b14fb78cf12bfab3cd5d656`
- Base commit: `26da0a7811c37e471dc0c35dbab2a8f0984d2af6`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

`chough change new` runs `specsync change new` and passes its output through, but
does not record the created change as the session's native change. An agent that
follows the printed hint opens the scope gate with
`chough checkpoint --awaiting-human "Approve the scope of <id>" --drives approve`,
which succeeds; only when the human's decision is relayed does `--close-gate`
refuse `refused:no-native-change`, after the human already answered — the worst
moment (chough#529, Kyntrin's process audit, reproduced on chough 0.6.7 at main
9f16614).

Constraints this run works under:

- REQ-cli-057's passthrough is preserved: SpecSync's stdout, stderr and exit code
  pass through unchanged; the recording is an add-on step that never changes them.
- Old inputs keep working: a SpecSync reply without a change id, or no open
  session, leaves `chough change new`'s behaviour exactly as before.
- A session that already records a different native change is never silently
  rebound; the command warns on stderr and leaves the session as it was.
- The folded-in recording does not repeat `chough checkpoint --native-change`'s
  `ensure_native_change_known` status read: the id comes from SpecSync's own
  creation reply, the most authoritative source there is.
- The requirement text this change alters (REQ-cli-057) is materialized by
  SpecSync at `check` time after approval, never hand-edited (Starling #55).

## From the change's testing.md

# Testing

Red-first integration tests in `tests/change.rs`, run against the real binary
with the suite's stub `specsync`:

- `change_new_records_the_created_change_as_the_sessions_native_change`: with an
  open session, a successful `chough change new` whose reply names a change id
  records it as the session's `native_change`, and the Next: line says so. Fails
  before the fix, passes after.
- `the_scope_gate_closes_after_change_new_without_a_native_change_refusal`: the
  issue's real path — open the approve-driving scope gate after `chough change
  new`, then close it with the configured human's relay. Before the fix the close
  refuses `refused:no-native-change`; after it, the gate closes.
- `change_new_leaves_a_session_that_already_records_another_change`: the session
  stays unchanged, stderr warns, and the exit code and passthrough stay SpecSync's.
- `change_new_recording_removes_a_recorded_no_native_change_reason`: the folded-in
  `chough checkpoint --native-change` behavior clears `no_native_change`.

Old-input compatibility: the existing `specsync_output_and_exit_code_pass_through_byte_for_byte`
(reply without a change id), `change_new_and_answer_print_one_stderr_next_line_on_success`
(no open session) and `no_change_command_writes_a_tracked_file_under_dot_chough`
(id-less stub reply) tests keep passing unchanged.

Repository checks: `cargo test --locked`, `fledge run fmt`, `fledge run lint`.

## Where these lessons go

- `specs/cli/cli.3md`
