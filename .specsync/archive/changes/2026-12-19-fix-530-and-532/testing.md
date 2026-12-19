---
change: fix-530-and-532
artifact: testing
---

# Testing

Red-first: each behavior is pinned by a test that fails without the change and passes
with it; the old-input behavior (stdout passthrough bytes, the single-pass advisory,
the existing answer/approve annotations) keeps passing.

Verification commands:

- `cargo test --locked` (unit + integration, including `tests/change.rs`,
  `tests/stages.rs`, `tests/ready.rs`)
- `fledge run fmt`
- `fledge run lint`
- `chough cases run` for the change's cases (added at the test stage, in
  `.chough/cases/cli.hints-and-advisory.cases.toml`)
- `specsync change check fix-530-and-532 --commit` at the verification step

The real paths are tested the way the commands are really called: the annotation tests
run `chough change check` / `chough change status` against the stubbed specsync and
read the stderr the agent sees; the advisory tests run `chough stage advance` and
`chough stage back` and read the stderr of each move.
