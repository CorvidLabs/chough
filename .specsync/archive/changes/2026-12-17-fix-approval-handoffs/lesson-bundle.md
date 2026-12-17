# Lesson bundle: fix-approval-handoffs

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-approval-handoffs
- **Kind**: Feature
- **Specs**: cli, records
- **Paths**: src/change.rs, src/humans.rs, src/checkpoint.rs, src/stage.rs, tests/change.rs, tests/relay.rs, changelog.d/2026-12-17-fix-approval-handoffs.md
- **Acceptance**: Native specsync handoffs are annotated with chough change commands without duplicate Next lines (#476), chough change approve resolves --actor like a gate close (#475), and gate close links an already-recorded approval via exact structured field-boundary matching instead of re-approving (#487); fmt, clippy, and targeted tests pass.

## Evidence

- Verification commit: `78fb3f53ba09c299080e2d781a985aaf60ff117c`
- Base commit: `8fb38fcd3470d3ad67b21eca995972519ca3df16`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

Three autoresearch fixes address relayed-approval and native handoff friction in `chough`:
- `#476`: Native `specsync` documents handed off raw `specsync change answer`/`approve` commands without a `chough change` stderr annotation.
- `#475`: `chough change approve` did not resolve `--actor` through the configured human identity table the way relayed gate closes do.
- `#487`: Closing a gate that drives approval ran a duplicate native approve even when the approval ledger already recorded that same decision.

Review also identified two follow-ups: structured field-boundary matching in `decision_already_approved` so shorter substrings do not falsely match, and avoiding duplicate `Next:` lines on `chough change new`/`answer`.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test change --test humans --test relay --test gates --test checkpoint --test stages`
- Regression tests cover:
  - `a_native_handoff_naming_specsync_commands_is_annotated_on_stderr` and `change_new_and_answer_print_one_stderr_next_line_on_success` (`tests/change.rs`)
  - `approve_resolves_the_actor_like_a_gate_close_does` (`tests/change.rs`)
  - `closing_an_already_approved_decision_links_it_without_approving_again` including superstring/substring non-match (`tests/relay.rs`)

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/records/context.md`
