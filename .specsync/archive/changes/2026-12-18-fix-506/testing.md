---
change: fix-506
artifact: testing
---

# Testing

- Integration tests through the built binary: the issue's repro (gate at intent moved
  to accept, then `stage advance --to accept` applies), byte-identical refusals for a
  bad `--move-gate` and for `--drives review` without `--holds`, a `gate-moved` entry
  and no `gate-closed` in the Timeline, and `chough timing` still pairing the gate.
- Stage lag: unit tests of `src/drift.rs` for each native state and stage, and `next`
  with a stub SpecSync reporting `approved` and `verifying`.
- `chough cases run` for `.chough/cases/cli.gate-move.cases.toml`.
