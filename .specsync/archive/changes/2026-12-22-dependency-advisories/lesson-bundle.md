# Lesson bundle: dependency-advisories

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Dependency advisories
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: Cargo.lock, fledge.toml, docs/releasing.md, tests/package.rs, changelog.d, .cargo
- **Acceptance**: cargo audit --deny yanked passes with only the documented exception, the release check runs it, and all tests pass

## Evidence

- Verification commit: `d1b7d27b3e70b570abb6a647a059e470bb3b561d`
- Base commit: `426940244aabf3481e3c8846cf9165ba888505de`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

`cargo install chough --version 0.9.1 --locked` warned that `serde` 1.0.229 is yanked. `cargo audit` then named four advisories in `Cargo.lock`. Chough 0.9.1 cannot reach the three in `serde_json`: it does not enable `raw_value`, and it has no map with boolean keys. The one in `curve25519-dalek` needs nightly Rust and an AVX-512 CPU.

## From the change's design.md

# Design

- Update only `serde`, `serde_core`, `serde_derive` and `serde_json`. Rust 1.88 still builds them.
- `release-check` ends with `cargo audit --deny yanked`, because it already runs before every release. CI does not run it, so a new advisory does not fail an unrelated pull request.
- `.cargo/audit.toml` accepts RUSTSEC-2026-0620 with its reason. Its fix needs `ed25519-dalek` 3, which is a separate change.

## From the change's testing.md

# Testing

- `cargo audit --deny yanked` fails on the 0.9.1 lock file, passes after the update, and fails without the exception.
- `tests/package.rs` checks that the release task runs it.
- The full test suite runs with the updated packages.

## Where these lessons go

- `specs/cli/cli.3md`
