# Delta: cli

## Added

### REQUIREMENT REQ-cli-084

A refused check restores the tree. When `chough change check <id>` exits non-zero after SpecSync started writing - its materialize commit refused by a pre-commit hook, for example - Chough SHALL restore the working tree and the index to their pre-check state before returning that exit code: the index file goes back to its pre-step bytes, every path SpecSync wrote is unstaged and returned to the bytes it held before the step - the agent's own uncommitted work included - and files SpecSync created are removed, so the change's `state.json` returns to its pre-check bytes (`draft` with `canonical_applied: false` for a change that was draft) and the change is retryable cleanly. The refusal SHALL pass SpecSync's standard output, standard error and exit code through unchanged and add one line on standard error, after them, naming the paths restored and the `chough change check` command to run again; a restore that cannot finish SHALL say so on that line and name `git status`. A check that wrote nothing, a check outside Git, and a check that succeeds SHALL pass through exactly as they did, with nothing restored (#528). Trace: FLOW-14.

#### Acceptance Criteria

- With a pre-commit hook that refuses the materialize commit, `chough change check <id>` exits with SpecSync's code, SpecSync's error text passes through, and afterwards `git status --porcelain` is empty, the change's `state.json` holds its pre-check bytes, the materialized requirement text and history fragment are back as they were, and the verification records SpecSync created are gone.
- An uncommitted edit and an untracked file that predate the check survive it byte for byte, unstaged and untracked as before, and the note names `chough change check <id>` - or `chough change check <id> --no-commit` for a `--no-commit` run - to run again.
- A check that commits successfully, a check that fails before SpecSync writes anything, and a check outside Git pass through with no restore note and nothing touched.
