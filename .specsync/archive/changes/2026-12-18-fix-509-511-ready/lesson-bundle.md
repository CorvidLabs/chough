# Lesson bundle: fix-509-511-ready

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-509-511-ready
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/ready.rs, src/change.rs, tests/ready.rs, changelog.d/2026-12-18-fix-509-511-ready.md
- **Acceptance**: 1. chough change ready rewrites all occurrences of specsync change answer and specsync change approve in Fix lines to chough change answer and chough change approve. 2. chough change answer <id> affected_paths prints a clear stderr note when replacing existing declared paths and warns when none of the supplied paths exist on disk and none were previously declared. 3. chough change ready emits pre-approval companion-path warnings for skills/chough-workflow/, uncovered src/*.rs files, and requirement deltas referenced in tests/spec_split.rs without false positives.

## Evidence

- Verification commit: `5b76d26786f73517c36b2fa27a80c38b0179e0cf`
- Base commit: `ec22503441e242bb6118c567fb3f561e8aff0ce0`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

This change addresses CorvidLabs/chough#509 and the pre-approval `chough change ready` half of CorvidLabs/chough#511:

1. `#509` Part 1 (`src/ready.rs`): Rewrite all occurrences of `specsync change answer` to `chough change answer` and `specsync change approve` to `chough change approve` in `Fix:` lines emitted by `chough change ready`, including ownership and constraints findings passed through from SpecSync's approval dry-run, so `change ready` never recommends direct native writes (`DRIVE-21`).
2. `#509` Part 2 (`src/change.rs`): When `chough change answer <id> affected_paths <value>` succeeds, inspect the previously declared `affected_paths` count and print a clear stderr note when replacing existing paths (`chough: replaced N declared affected_paths with M path(s)`), or warn on stderr when none of the supplied paths exist on disk and none were previously declared.
3. `#511` Pre-approval warnings (`src/ready.rs`): Add pre-approval companion-path findings in `chough change ready` for `skills/chough-workflow/` companions (`src/skill.rs`, `tests/fixtures/skill-releases/manifest.json`, `tests/skill_releases.rs`), new/uncovered `src/*.rs` files absent from all `specs/*/*.spec.md` `files:` lists, and deltas modifying requirement IDs referenced in `tests/spec_split.rs` without declaring `tests/spec_split.rs` in `affected_paths`.

## From the change's testing.md

# Testing

- Unit tests in `src/ready.rs` for `wrapped_fix` rewriting embedded and leading `specsync change answer` / `specsync change approve` strings and for YAML frontmatter `files:` extraction.
- Unit tests in `src/change.rs` for reading previous `affected_paths` count and formatting replacement vs nonexistent-path stderr notices.
- Integration regression tests in `tests/ready.rs` covering:
  - Ownership and constraints dry-run refusals whose `fix` embeds `specsync change answer` or `specsync change approve` are rewritten to `chough change answer` / `chough change approve`.
  - `chough change answer <id> affected_paths` stderr replacement note and nonexistent-path warning without altering stdout or exit code.
  - Pre-approval companion-path warnings for `skills/chough-workflow/`, uncovered `src/*.rs` files, and deltas modifying requirement IDs in `tests/spec_split.rs`, plus non-false-positive coverage when those repo files do not exist.
- Full verification via `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --bin chough`, and `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test ready --test change --test docs`.

## Where these lessons go

- `specs/cli/cli.3md`
