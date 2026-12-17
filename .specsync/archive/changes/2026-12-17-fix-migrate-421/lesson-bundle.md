# Lesson bundle: fix-migrate-421

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-migrate-421
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/skill.rs, tests/migrate.rs
- **Acceptance**: migrate's skill follow-up skips uninspectable symlinked host skill folders and counts only known-outdated or missing files; cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --test migrate --test skill_releases pass

## Evidence

- Verification commit: `23416d7454b2f703b76912d8a1abc04d0d17b5ab`
- Base commit: `7ead80cff74cd318dc9343759089c186de41e5af`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Issue #421 reports that `chough migrate`'s skill follow-up (`skill::update_advice`) fails when a host skill directory is an uninspectable symlink (for example `.codex/skills` symlinked to `../.agents/skills`), refusing the migration plan over a path that prints absolutely. In addition, `update_advice` counted any file state other than `"current"`, even though `chough skill update` only acts on `"known-outdated"` and `"missing"` files (keeping `"edited"` and skipping uninspectable paths).

This change cherry-picks the GLM-reviewed fix (`d0c1dc90`) onto `main` (`7ead80cf`) with a changelog fragment and verification.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test migrate --test skill_releases` (including the new `migrate_skill_advice_skips_a_symlinked_host_folder` test in `tests/migrate.rs`)
- `specsync check --spec cli`

## Where these lessons go

- `specs/cli/cli.3md`
