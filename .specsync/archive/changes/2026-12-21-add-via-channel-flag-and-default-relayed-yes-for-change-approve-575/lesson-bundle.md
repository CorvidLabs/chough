# Lesson bundle: add-via-channel-flag-and-default-relayed-yes-for-change-approve-575

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Add --via channel flag and default relayed=yes for change approve (#575)
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: docs/cli.md, specs/cli/requirements.md, src/change.rs, tests/change.rs
- **Acceptance**: change approve writes relayed=yes by default, relayed=<channel> with --via, and refuses blank --via as refused:incomplete-relay

## Evidence

- Verification commit: `8ec4cc5e9356e4e4fbfda2dee778aefe006da6ed`
- Base commit: `6b0ac19183ba237da1cb424a0a60a554d23094d0`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

`chough change approve` hard-coded `relayed=pi chat` in `src/change.rs::relay_note`, mislabeling approvals relayed from Claude Code, Antigravity, Codex, or other tools (#575). This change adds optional `--via <channel>` and defaults to `relayed=yes` when omitted.

## From the change's testing.md

# Testing

Verified with `cargo test --locked --test change --test docs --test relay` (67/67 `change`, 23/23 `docs`, 9/9 `relay`), `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`.

## Where these lessons go

- `specs/cli/cli.3md`
