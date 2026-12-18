# Lesson bundle: fix-w4-busy-ready-help

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-w4-busy-ready-help
- **Kind**: BugFix
- **Specs**: cli, records, history, reporting
- **Paths**: src/bugs.rs, src/cases.rs, src/checkpoint.rs, src/doctor.rs, src/journal.rs, src/main.rs, src/migrate.rs, src/prefs.rs, src/ready.rs, src/sessions.rs, src/stage.rs, src/timing.rs, tests/cases.rs, tests/cli.rs, tests/next.rs, tests/ready.rs, changelog.d/2026-12-17-fix-w4-busy-ready-help.md
- **Acceptance**: Busy refusals name actual write targets (#352); test-stage advice says 'this work' when no native change is recorded; change ready exempts SpecSync 6.4.x init/adopt baseline files; cases check missing-field refusal points at cases.toml template; all CLI help flags are documented; cargo fmt, clippy, and tests pass.

## Evidence

- Verification commit: `37a5a71e4b82047e0447e5e151bfe2ff955d2d1b`
- Base commit: `9ca0273e32829df90d70424e84d4217e226ab381`
- Verified by: `specsync check --spec cli --spec history --spec records --spec reporting`

## From the change's context.md

# Context

Wave 4 autoresearch identified and fixed 9 agent-friction and CLI polish items on `CorvidLabs/chough` (Refs #352):

1. Busy refusals for bug/journal writers, `pref set/unset`, `migrate --apply`, `doctor --fix`, and `session new/use` now name their actual write targets rather than a session checkpoint.
2. Test-stage advice says "this work" when no native change is recorded.
3. `change ready` exempts SpecSync 6.4.x init/adopt baseline files.
4. `cases check` missing-field refusals point at the skill's `cases.toml` template (plus GLM F2 doc-comment placement polish in `tests/cases.rs`).
5. CLI help sweep completes documentation for `consent grant/revoke`, `pref unset`, `bug search/show/report/merge`, `cases select`, and `context/init/next/status/timing/checkpoint` flags.

This change cherry-picks the 9 GLM-approved commits cleanly onto `main` (`9ca0273e`) with no canonical spec changes.

## From the change's testing.md

# Testing

Verification commands:

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --bin chough`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test cases --test ready --test checkpoint --test doctor --test next --test docs --test cli`
- `specsync change check fix-w4-busy-ready-help --commit`
- `chough doctor`

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/records/context.md`
- `specs/history/context.md`
- `specs/reporting/context.md`
