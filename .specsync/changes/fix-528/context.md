---
change: fix-528
artifact: context
---

# Context

chough #528 (Jackdaw process audit, wave 1): when `chough change check <id>` fails
after SpecSync has started writing - for example a pre-commit hook rejects the
materialize commit - the tree is left half-written: the materialized spec, its
history fragment and the change's records stay staged, `state.json` says
`verifying` with `canonical_applied: true`, and nothing is committed. Rerunning
fails the same way, so the agent is stuck. Reproduced on chough 0.6.7 at main
9f16614 with SpecSync 6.4.0 (issue text, steps 1-4).

Expected, per the issue: a refused check leaves the working tree and index
exactly as they were (the attempt log aside, if SpecSync wants to keep it), and
the error names the cause and the next command.

What a session picking this up needs to know:

- The fix lives in Chough's wrapper (`src/change.rs` `write()`), not in
  SpecSync: Chough captures the pre-check git state, and on a non-zero exit
  with detected writes it restores the index and worktree.
- The pass-through invariant (REQ-cli-057) holds: stdout, SpecSync's stderr and
  the exit code are unchanged; the restore note is one extra stderr line after
  them, the same shape as the existing `Stage lag:` line (REQ-cli-081).
- No prior attempt; the restore is byte-faithful, so `state.json` returns to
  exactly its pre-check bytes (draft + `canonical_applied: false` for a change
  that was draft), not to a guessed state.
- Leif's batch scope approval for this wave is quoted in the session objective;
  the dispatch's scope gate is recorded there. No existing HI criterion covers
  this defect class exactly; FLOW-14 ("nothing partial is recorded") is the
  closest existing principle and is the trace of the new requirement.
