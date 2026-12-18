---
change: ci-check-process-gate
artifact: tasks
---

# Tasks

- [x] Implement `src/ci.rs` and wire `ci check` in `src/main.rs`
- [x] Add integration tests in `tests/ci_check.rs`
- [x] Update `docs/cli.md`, `README.md`, `specs/cli/cli.spec.md`, and add changelog fragment
- [x] Run fmt, clippy, and tests (`ci_check`, `cli`, `docs`)

Post-verification: archive change, close Chough session, push branch, and open PR referencing CorvidLabs/jackdaw#368.
