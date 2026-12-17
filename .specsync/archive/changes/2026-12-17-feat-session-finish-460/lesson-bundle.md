# Lesson bundle: feat-session-finish-460

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Feat-session-finish-460
- **Kind**: Feature
- **Specs**: history, cli
- **Paths**: src/sessions.rs, src/stage.rs, README.md, docs/cli.md, tests/sessions.rs, tests/next.rs, tests/stages.rs, tests/doctor.rs, changelog.d/2026-12-17-feat-session-finish-460.md
- **Acceptance**: chough session finish archives a stranded session, records the stages it never walked, withdraws its open gates, and all targeted tests, fmt, clippy, and chough doctor pass.

## Evidence

- Verification commit: `0cf9534c10f620fe70f9308cb21afa26b09c0d9e`
- Base commit: `7ead80cff74cd318dc9343759089c186de41e5af`
- Verified by: `specsync check --spec cli --spec history`

## From the change's context.md

# Context

Sessions whose work has already finished (or whose native change is already shipped/archived) can become stranded in `.chough/sessions/` without having walked every stage. Previously, users had no dedicated command to archive a stranded session cleanly while preserving provenance of the stages it never walked and withdrawing its open gates.

This change brings the two 3-family-reviewed commits (`ab01d289` and `44cd99b0`) for issue `#460` onto `main` (`7ead80cf`), preserving `#494`'s `native_change_note` and withdrawn-gate marking alongside `#460`'s `chough session finish` command.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test sessions --test next --test stages --test doctor --test docs`
- `chough doctor`

## Where these lessons go

- `specs/history/context.md`
- `specs/cli/cli.3md`
