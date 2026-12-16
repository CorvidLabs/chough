# Lesson bundle: surface-fork-seam-question-and-worker-report-command-on-ungated-plan-sessions

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Surface fork seam question and worker-report command on ungated plan sessions
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/stage.rs, tests/stages.rs, specs/cli/requirements.md, .chough/cases/cli.fork-advisory-ungated.cases.toml, changelog.d/2026-12-16-fork-advisory-ungated.md
- **Acceptance**: chough next at plan prints the fork seam question verbatim on both change-carrying and ungated/--no-native-change sessions, and plan -> build prints the advisory worker-report inbox add command on stderr for both; REQ-cli-078 wording aligns with unconditional plan -> build.

## Evidence

- Verification commit: `ed8c4892449978ad901b4f4575fc9d602f95b34d`
- Base commit: `091fe723c20c14911e7a9cb285024a4586b6f174`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Live dogfooding on `pomodoro-weather` (2026-12-16) revealed that PR #467 gated the fork seam question at `plan` and the worker-report `inbox add` advisory on `session.native_change.is_some()`, so ungated / `--no-native-change` repos never saw either prompt when planning a fork. In addition, `corvid-agent` noted on PR #467 that `REQ-cli-078` still said "when the plan stage completes with a fork decision recorded" even though the implementation prints on every `plan -> build`. This change extends both advisories to ungated sessions and aligns `REQ-cli-078`.

## From the change's design.md

# Design

In `src/stage.rs`:
1. In `assess`: change `} else if current == "plan" && session.native_change.is_some() {` to `} else if current == "plan" {` so every open session at `plan` (when no pause, gate, blocker, or refusal applies) receives the advisory fork seam question.
2. In `forward_step`: change `if from == "plan" && to == "build" && session.native_change.is_some() {` to `if from == "plan" && to == "build" {` so every successful `plan -> build` advance prints the advisory stderr worker-report command shape.
3. Both remain purely advisory: no gate reads or refuses on them.

## From the change's testing.md

# Testing

- Integration test `ungated_plan_surfaces_fork_seam_and_worker_report_advisory` in `tests/stages.rs`.
- Case file `.chough/cases/cli.fork-advisory-ungated.cases.toml` bound to `REQ-cli-078` and `DISC-1`.
- Full `tests/stages.rs` and `cargo clippy --locked --all-targets -- -D warnings`.

## Where these lessons go

- `specs/cli/cli.3md`
