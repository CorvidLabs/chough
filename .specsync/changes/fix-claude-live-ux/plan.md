---
change: fix-claude-live-ux
artifact: plan
---

# Plan

## Approach

Make three targeted UX improvements with regression tests and a changelog fragment:
1. Pass the resolved objective (falling back to `title_from_id(id)` when empty or `PLACEHOLDER_OBJECTIVE`) into `derived_body` in `src/journal.rs`, and extend `tests/journal.rs::placeholder_objective_falls_back_to_session_slug_on_close_and_done`.
2. Track whether any inspected file in `src/skill.rs::report` is `known-outdated` or `missing` during `skill status` (`!update`), emit a top-level `hint` naming `chough skill update`, and add a regression test in `tests/skill_releases.rs`.
3. In `src/stage.rs`, when `stage advance` into `done` archives a session with non-empty `kept`, attach `applied.finish_archive` and print a `Finish archive:` line in `move_summary`, and add a regression test in `tests/stages.rs`.

## Out of scope

- Changing canonical spec requirements or breaking pinned JSON contracts (`action: "none"` in `skill status`, existing fields in `stage advance --json`).
- Modifying the embedded skill bundle files.

## Steps

1. Update `src/journal.rs` and `tests/journal.rs`.
2. Update `src/skill.rs` and `tests/skill_releases.rs`.
3. Update `src/stage.rs` and `tests/stages.rs`.
4. Add `changelog.d/2026-12-17-fix-claude-live-ux.md`.
5. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --bin chough`, and the targeted integration suites (`journal`, `skill_releases`, `stages`, `doctor`, `cli`).

## Risks

- `stage advance` default text summary is bounded to at most 10 lines (`tests/stages.rs`). Adding one `Finish archive:` line keeps `done` output at 7-8 lines.
- `skill status` tests pin `action == "none"`. Adding an optional top-level `hint` field preserves every existing assertion.

## Constraints consulted

- `specs/records/records.spec.md` (`REQ-records-011`) and `specs/cli/cli.spec.md` (`REQ-cli-008`, `REQ-cli-016`, `REQ-cli-052`).
- Existing `tests/skill_releases.rs`, `tests/stages.rs`, and `tests/journal.rs` contracts.
