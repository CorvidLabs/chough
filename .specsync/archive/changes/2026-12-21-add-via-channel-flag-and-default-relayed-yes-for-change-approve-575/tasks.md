---
change: add-via-channel-flag-and-default-relayed-yes-for-change-approve-575
artifact: tasks
---

# Tasks

- [x] Add optional `--via <channel>` to `ApproveArgs` and `relay_note` in `src/change.rs`
- [x] Default `relayed=` to `relayed=yes` when `--via` is omitted and refuse blank `--via`
- [x] Update `docs/cli.md`, `specs/cli/requirements.md`, and `tests/change.rs`
