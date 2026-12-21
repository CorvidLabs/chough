---
change: fix-528
artifact: requirements
---

# Requirements

This change adds one requirement to the `cli` module, in
`deltas/cli.md`:

- REQ-cli-084: a refused `chough change check` restores the working tree and
  the index to their pre-check state (index bytes back, written paths reverted
  to their pre-step bytes including the agent's own uncommitted work, created
  files removed, `state.json` back to its pre-check bytes), passes SpecSync's
  output and exit code through unchanged, and adds one stderr line naming the
  restored paths and the command to run again. A check that wrote nothing, a
  check outside Git, and a check that succeeds pass through with nothing
  restored.

No existing requirement changes: REQ-cli-057's pass-through of SpecSync's
stdout, stderr and exit code is preserved (the note is an additional stderr
line after them, as REQ-cli-081's `Stage lag:` line already is).
