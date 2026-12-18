---
change: feat-branch-aware-next
artifact: plan
---

# Plan

## Approach

Extend active session resolution in `src/sessions.rs` so that when `--session` / `CHOUGH_SESSION` and `.chough/local/active-session` are absent and more than one open unfinished session exists, Chough inspects git `merge-base..HEAD` plus uncommitted working-tree paths under `.chough/sessions/` on non-default branches and selects the unique matching open unfinished session. Surface an optional branch-pickup note in `chough next` (`src/main.rs`) only when resolved via branch.

## Out of scope

- Changing behavior when `--session`, `CHOUGH_SESSION`, or `.chough/local/active-session` is set.
- Changing behavior when 0 or 1 open unfinished sessions exist, or when on the default branch.
- Writing or modifying `.chough/local/active-session` automatically during read-only resolution.

## Steps

1. Implement branch-aware session lookup (`branch_session`) and branch pickup tracking in `src/sessions.rs`.
2. Surface optional `session_branch` field (JSON) and `Session:` line (text) in `chough next` in `src/main.rs` only when resolved from a branch.
3. Add integration tests in `tests/sessions.rs` for single-match branch pickup, multi-match branch refusal, and default-branch refusal.
4. Add `changelog.d/2026-12-18-feat-branch-aware-next.md`.
5. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests.

## Risks

- Git commands failing or running outside a git repository must degrade silently to `None` and preserve the existing refusal message.
- Existing tests on the default branch (such as `several_open_sessions_without_a_pointer_name_every_way_on`) must continue to refuse identically.

## Constraints consulted

- REQ-cli-037: never guess ambiguously when 0 or >1 open unfinished sessions match; never mutate `.chough/local/active-session` from `chough next`.
