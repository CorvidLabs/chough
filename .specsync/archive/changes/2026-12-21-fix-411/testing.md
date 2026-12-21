---
change: fix-411
artifact: testing
---

# Testing

In `tests/change.rs`:

- New, red before the fix: a stacked-branch history where a commit holds another change
  both open and archived; the ship runs `specsync change ship a5` and says no
  `refused:corrupt-history`.
- The four existing refusal tests (`ship_refuses_a_history_with_a_change_both_open_and_archived`,
  `ship_checks_the_whole_history_and_goes_on_without_a_base`,
  `an_unreadable_change_folder_tree_is_never_read_as_absent` and the #333 leftover
  test) keep their assertions, with the both-ways change being the shipping change
  `a5` itself.

Cases: TC-cli-ship-refuses-a-corrupt-history and the gates-and-pins cases keep their
bindings; a new TC-cli-ship-ignores-another-changes-corrupt-history binds the new test.
Then `fledge lanes run verify` and `cargo test`.
