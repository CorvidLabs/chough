---
change: fix-506
artifact: tasks
---

# Tasks

- [ ] Red tests in `tests/checkpoint.rs`/`tests/gates.rs` for `--move-gate` and the refusal, and for the stage lag in `tests/change.rs`/`tests/cli.rs`.
- [ ] `gate-moved` kind in `src/stage.rs`, skipped in `src/timing.rs`.
- [ ] `--move-gate` and `refused:gate-holds-unstated` in `src/checkpoint.rs`.
- [ ] `src/drift.rs`, wired into `next` (`src/main.rs`) and `change approve`/`check` (`src/change.rs`).
- [ ] Docs, skill references and their installed copies.
- [ ] Case file `.chough/cases/cli.gate-move.cases.toml` and changelog fragment.
- [ ] fmt, test, lint, cases run, verify lane.
