---
change: fix-526
artifact: tasks
---

# Tasks

- Refuse in `src/change.rs` before SpecSync runs: `refuse_unrelated_uncommitted` reads the change's declared paths and affected specs from its `state.json`, lists `git status --porcelain=v1 -z --untracked-files=all`, and refuses with `refused:unrelated-uncommitted` when a file sits outside the change's declared paths, Chough's records under `.chough/`, the change's own SpecSync workspace and its materialized specs, naming the files and giving the stash-or-commit command.
- Red-first tests in `tests/change.rs`: the refusal on an unrelated tracked edit and an untracked file, with and without `--no-commit`, asserting SpecSync never runs, nothing is written and the tree is untouched; and the change's own uncommitted files still running the check with the exact arguments.
- Unit tests for the status parser and the allowed set in `src/change.rs`.
- `tests/native.rs`'s exclusion-list pass-through test commits its sdd.json edit first, as the new contract requires.
- Changelog fragment `changelog.d/2026-12-19-fix-526.md`; `cargo test --locked`, `fledge run fmt` and `fledge run lint` green.
- Human steps after this change: the definition approval and the review gate; the orchestrator opens the pull request.