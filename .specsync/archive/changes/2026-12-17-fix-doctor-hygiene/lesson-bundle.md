# Lesson bundle: fix-doctor-hygiene

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-doctor-hygiene
- **Kind**: Feature
- **Specs**: cli, records
- **Paths**: src/doctor.rs, src/journal.rs, src/library.rs, tests/doctor.rs, tests/journal.rs, changelog.d/2026-12-17-fix-doctor-hygiene.md
- **Acceptance**: Empty journal posts are reported by library index --check, doctor, and rebuild (#427); doctor names stale temp files by writer PID and --fix removes dead writers' (#385); doctor detects root code in ./ prefix, flow list, and CRLF files: styles without matching indented nested files: keys (#357); cargo fmt, clippy, and targeted tests pass.

## Evidence

- Verification commit: `55bd9ec4e6bd1a111635d97afc88ed2c6831029c`
- Base commit: `7ead80cff74cd318dc9343759089c186de41e5af`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

Three related doctor, journal, and library hygiene issues were fixed and reviewed via autoresearch:
1. `#427`: Empty journal posts were not explicitly named by `library index --check`, `doctor`, or rebuild.
2. `#385`: Stale temp files left behind by `kill -9` were not attributed to their exact writer PID, and `doctor --fix` did not clean up dead writers' temp files.
3. `#357` (part 1): Root-code detection in `src/doctor.rs` did not handle every `files:` style SpecSync accepts (`./` prefix, flow list, CRLF), and should only treat non-indented `files:` lines as the top-level files block key so nested `files:` keys (e.g. under `coverage:`) do not falsely open the block.

This change cherry-picks the three reviewed commits (`90e1900d`, `922af79e`, `45842b61`), applies the top-level `!indent` polish in `src/doctor.rs`, adds the changelog fragment, and ships via the native `--no-spec-change` lifecycle.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test doctor --test journal --test vault`
- `chough doctor` (exit 0 after shipping and removing archived session)

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/records/context.md`
