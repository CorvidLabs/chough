# Lesson bundle: fix-w3-lane-restore

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-w3-lane-restore
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/prefs.rs, src/stage.rs, src/main.rs, src/ready.rs, tests/optional.rs, tests/next.rs, tests/ready.rs, changelog.d/2026-12-17-fix-w3-lane-restore.md
- **Acceptance**: pref set required-lane validates against fledge.toml lanes and next at test names the runnable lane command (#384); change --help docstring names ship (REQ-cli-059); stale canonical finding in change ready offers commit-named restore hint without inner backticks (#444); cargo fmt, clippy, and targeted tests pass.

## Evidence

- Verification commit: `57090ef5912ff0a4390b61100c2e0d167275861c`
- Base commit: `f720b68f807e51db90dd53a40ca1ff5a803231d2`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Wave 3 autoresearch identified and GLM-reviewed five small CLI/usability fixes across `src/prefs.rs`, `src/stage.rs`, `src/main.rs`, and `src/ready.rs`:

1. `#384` (s1-F12, part a): `chough pref set required-lane <lane>` accepted arbitrary lane names even when `fledge.toml` does not define that lane.
2. `#384` (s1-F12, part b): `chough next` at the `test` stage did not surface the standing required lane as a directly runnable command.
3. `REQ-cli-059`: `chough change --help` top-level docstring omitted `ship`, reducing discoverability.
4. `#444`: When `chough change ready` finds a stale canonical spec file, it did not offer restoring the approved base text from git history with the commit SHA.
5. `#444` consistency: The stale canonical restore hint should drop inner backticks to match every other `chough change ready` fix hint.

These are implementation, CLI help, and test fixes against existing specifications; no canonical spec text changes.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test next --test ready --test change --test docs --test optional`
- `chough doctor`

## Where these lessons go

- `specs/cli/cli.3md`
