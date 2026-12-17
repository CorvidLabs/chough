---
change: fix-approval-handoffs
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test change --test humans --test relay --test gates --test checkpoint --test stages`
- Regression tests cover:
  - `a_native_handoff_naming_specsync_commands_is_annotated_on_stderr` and `change_new_and_answer_print_one_stderr_next_line_on_success` (`tests/change.rs`)
  - `approve_resolves_the_actor_like_a_gate_close_does` (`tests/change.rs`)
  - `closing_an_already_approved_decision_links_it_without_approving_again` including superstring/substring non-match (`tests/relay.rs`)
