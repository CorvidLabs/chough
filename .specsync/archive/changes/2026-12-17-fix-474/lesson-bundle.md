# Lesson bundle: fix-474

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 474
- **Kind**: BugFix
- **Specs**: cli, history
- **Paths**: src/sessions.rs, tests/sessions.rs, docs/cli.md, specs/cli/requirements.md, changelog.d/2026-12-16-fix-474.md, .chough/cases/cli.several-open-sessions-hint.cases.toml
- **Acceptance**: With several unfinished open sessions and no pointer, a command that needs a session refuses with exit 1 naming chough session use <id>, chough session new <key> and chough session close <id> --reason <why>; it lists at most five session IDs and, past five, the count of the rest and chough session list.

## Evidence

- Verification commit: `5290ed4540b4426e2e5b072cd073f0662c741c43`
- Base commit: `091fe723c20c14911e7a9cb285024a4586b6f174`
- Verified by: `specsync check --spec cli --spec history`

## From the change's context.md

# Context

Issue #474, from dogfooding Chough on jackdaw (chough#225): in a fresh worktree with 17 open sessions left by tickets whose PRs merged, and no pointer, `chough next` refused with every ID and only `chough session use <id>`, which would resume an unrelated ticket. A fresh agent stalls at the workflow's first step.

## From the change's design.md

# Design

In `src/sessions.rs` (`active`), the several-open refusal names the count, at most five IDs, then `and <n> more (chough session list)` past five, and three ways on: `chough session use <id>` to resume one, `chough session new <key>` for new work, `chough session close <id> --reason <why>` for one whose work landed elsewhere. Exit code, nothing-written and which sessions count are unchanged.

## From the change's testing.md

# Testing

- Integration test in `tests/sessions.rs` with seven unfinished open sessions and no pointer.
- Case `.chough/cases/cli.several-open-sessions-hint.cases.toml` bound to `REQ-cli-037`.
- Full `fledge run test` and `fledge run lint`.

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/history/context.md`
