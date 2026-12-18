---
change: fix-506
artifact: tasks
---

# Tasks

- [x] Red tests in `tests/checkpoint.rs`/`tests/gates.rs` for `--move-gate` and the refusal, and for the stage lag in `tests/change.rs`/`tests/cli.rs`.
- [x] `gate-moved` kind in `src/stage.rs`, skipped in `src/timing.rs`.
- [x] `--move-gate` and `refused:gate-holds-unstated` in `src/checkpoint.rs`.
- [x] `src/drift.rs`, wired into `next` (`src/main.rs`) and `change approve`/`check` (`src/change.rs`).
- [x] Docs, skill references and their installed copies.
- [x] Case file `.chough/cases/cli.gate-move.cases.toml` and changelog fragment.
- [x] fmt, test, lint, cases run, verify lane.
