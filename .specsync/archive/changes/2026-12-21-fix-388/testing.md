---
change: fix-388
artifact: testing
---

# Testing

- `tests/without_specsync.rs`: seven tests, bound to TC-cli-gates-drive-nothing-without-specsync,
  TC-cli-cases-without-specsync, TC-cli-manual-evidence-counts-without-a-native-change,
  TC-cli-run-lines-without-specsync, TC-cli-forward-move-replaces-the-agents-next-action,
  TC-records-no-native-change-closes-a-scope-gate and TC-records-specsync-actor-missing;
  each run red on the unfixed source first, then green.
- Existing tests that pinned the old behavior are updated on purpose: the #506 move-gate
  tests run in a SpecSync project; the agent-written next action is replaced by a
  forward move; the identity unit test accepts a person with no actor.
- The full `fledge lanes run verify`.
