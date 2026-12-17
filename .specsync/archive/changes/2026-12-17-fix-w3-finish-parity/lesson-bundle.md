# Lesson bundle: fix-w3-finish-parity

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-w3-finish-parity
- **Kind**: Feature
- **Specs**: history, cli
- **Paths**: src/sessions.rs, src/doctor.rs, src/main.rs, docs/cli.md, tests/sessions.rs, skills/chough-workflow/references/stages.md, .agents/skills/chough-workflow/references/stages.md, tests/fixtures/skill-releases/manifest.json, tests/skill_releases.rs, changelog.d/2026-12-17-fix-w3-finish-parity.md
- **Acceptance**: session finish writes the shipped journal post and deferred librarian hint, doctor --fix archives finished sessions through session finish's full path, session --help names finish, stages.md and its .agents mirror name session finish, and cargo fmt/clippy/targeted tests pass

## Evidence

- Verification commit: `c17e9496908c01f328ae685b2422f621b037b7d2`
- Base commit: `f720b68f807e51db90dd53a40ca1ff5a803231d2`
- Verified by: `specsync check --spec cli --spec history`

## From the change's context.md

# Context

Wave 3 follow-up to #460 (`chough session finish`). Four reviewed parity and discoverability fixes were identified:

1. `session finish` did not write the shipped journal post or deferred librarian hint like a normal move into `done`.
2. `doctor --fix` archived finished sessions via a partial path instead of calling `session finish`'s full path.
3. `session --help` enumeration omitted `finish`.
4. `skills/chough-workflow/references/stages.md` (and its `.agents/` mirror) did not name `session finish` as the stranded-session exit.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test sessions --test doctor --test skill_releases --test docs`
- `diff -u skills/chough-workflow/references/stages.md .agents/skills/chough-workflow/references/stages.md`
- `chough doctor`

## Where these lessons go

- `specs/history/context.md`
- `specs/cli/cli.3md`
