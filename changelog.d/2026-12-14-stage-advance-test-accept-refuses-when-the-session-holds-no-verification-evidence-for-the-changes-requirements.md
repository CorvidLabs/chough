- `chough stage advance` from test to accept refuses with `refused:no-test-evidence`
  when the session records no verification evidence covering the requirements its
  change's deltas add or modify: the refusal names the uncovered requirements and a
  fix line naming `chough cases run` and `chough evidence add`. A passed verification
  naming a commit for the change, or recorded evidence rows covering them, leaves the
  advance unchanged, and `next`'s Why: line and the refusal read the same coverage
  check (REQ-cli-077).
