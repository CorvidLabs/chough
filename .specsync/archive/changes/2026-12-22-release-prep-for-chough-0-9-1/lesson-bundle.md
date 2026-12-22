# Lesson bundle: release-prep-for-chough-0-9-1

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Release prep for chough 0.9.1
- **Kind**: Operations
- **Specs**: cli
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, README.md, changelog.d, knowledge
- **Acceptance**: Cargo.toml, Cargo.lock, README.md and CHANGELOG.md read 0.9.1, every changelog fragment is assembled, and the changelog, package and docs tests pass

## Evidence

- Verification commit: `7cfd1518c9758f4ca0f518ecf189d54f6a406b2f`
- Base commit: `59191b5bc02657d3a322fe2e113485d27ef7a201`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Leif asked for a Chough release on 2026-12-22. 0.9.1 carries four merged changes: subfolder projects (#584, #585), file names Git would quote (#589), the SpecSync 6.6.0 pin (#586), and the CI check for unfinished sessions (#588).

## From the change's design.md

# Design

Version bump, changelog assembly and the README version line. No code or format changes.

## From the change's testing.md

# Testing

`cargo test --locked --test changelog --test package --test docs`: 19, 38 and 23 tests pass. `cargo package --list --locked` lists only the expected files. `fledge run release-check` runs on the committed branch.

## Where these lessons go

- `specs/cli/cli.3md`
