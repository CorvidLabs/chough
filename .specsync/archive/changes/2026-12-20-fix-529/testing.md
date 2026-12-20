---
change: fix-529
artifact: testing
---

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
