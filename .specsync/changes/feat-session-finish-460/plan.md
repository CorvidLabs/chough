---
change: feat-session-finish-460
artifact: plan
---

# Plan

## Approach

Cherry-pick `ab01d289` and `44cd99b0` onto `feat/session-finish-460` (based on `7ead80cf`), carefully resolving any context overlap with `#494` in `src/sessions.rs`, add the changelog fragment, and verify with `cargo fmt`, `cargo clippy`, targeted `cargo test` suites, and `chough doctor`.

## Out of scope

- Canonical specification modifications (declared `--no-spec-change`).
- Merging the PR or modifying unrelated modules.

## Steps

1. Cherry-pick `ab01d289` and resolve any conflict in `src/sessions.rs` while keeping `#494` intact.
2. Cherry-pick `44cd99b0` and resolve any conflict in `src/sessions.rs` while keeping `#494` intact.
3. Add `changelog.d/2026-12-17-feat-session-finish-460.md`.
4. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests.
5. Complete Chough + SpecSync `--no-spec-change` lifecycle to `done` and verify `chough doctor`.

## Risks

- Merge conflict in `src/sessions.rs` with `#494` (`native_change_note` and withdrawn-gate marking). Mitigated by inspecting both diffs carefully and running the full targeted test suite (`sessions`, `next`, `stages`, `doctor`, `docs`).

## Constraints consulted

- No canonical spec changes (`--no-spec-change`).
- Agent-driven review/approval recorded under `antigravity-agent` without claiming human decisions.
