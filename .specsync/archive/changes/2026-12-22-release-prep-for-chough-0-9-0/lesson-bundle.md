# Lesson bundle: release-prep-for-chough-0-9-0

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Release prep for chough 0.9.0
- **Kind**: Operations
- **Specs**: cli
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, README.md, changelog.d/2026-12-21-attest-v2-pq-agility.md, changelog.d/2026-12-21-fix-219.md, changelog.d/2026-12-21-fix-388.md, changelog.d/2026-12-21-fix-411.md, changelog.d/2026-12-21-fix-434.md, changelog.d/2026-12-21-fix-561.md, changelog.d/2026-12-21-fix-562.md, changelog.d/2026-12-21-fix-568.md, changelog.d/2026-12-21-hi-1-0-0-pin.md
- **Acceptance**: Cargo.toml, Cargo.lock, README.md, and CHANGELOG.md read 0.9.0 with all changelog.d fragments assembled and all tests green

## Evidence

- Verification commit: `247a1ef09ef067763fe247f5f6593278d4149917`
- Base commit: `d99764e13fe803c576b84d11e44dea8a9661837d`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Release preparation for `chough 0.9.0` requested by 0xLeif on 2026-12-21, bundling post-quantum hybrid attestations (`#573`), passphrase-encrypted keys + `ed25519-mx` wallet signing (`#578`), authenticated gate decisions (`#581`), key path guards (`#576`), `--via` relay channel (`#577`), without-SpecSync mode (`#388`), HI 1.0.0 pin (`#572`), and CI cleanup (`#579`).

## From the change's design.md

# Design

## Architecture

Version bump (`0.8.0` → `0.9.0`), changelog assembly from `changelog.d/`, and README version line update. No code or format changes.

## Tradeoffs

None.

## From the change's testing.md

# Testing

Verified locally with `cargo test --locked --test changelog --test package --test docs` (19/19 `changelog`, 38/38 `package`, 23/23 `docs`).

## Where these lessons go

- `specs/cli/cli.3md`
