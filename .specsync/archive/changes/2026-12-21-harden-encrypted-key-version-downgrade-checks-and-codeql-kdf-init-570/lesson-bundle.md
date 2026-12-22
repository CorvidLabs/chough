# Lesson bundle: harden-encrypted-key-version-downgrade-checks-and-codeql-kdf-init-570

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Harden encrypted key version/downgrade checks and CodeQL KDF init (#570)
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/attest.rs, tests/attest.rs
- **Acceptance**: Mixed plaintext+encrypted keys refuse with refused:key-malformed, hybrid keys missing pq_seed_hex refuse with refused:key-downgrade, encrypted Ed25519 keeps corvid-key/v1, and CodeQL passes

## Evidence

- Verification commit: `0f6798fdb3ae11ae19e57ab35f59db9f84cb3a86`
- Base commit: `00ccefab9046874b2418ea9023aa916a980e578c`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Follow-up hardening for PR #578 addressing CodeQL's KDF buffer alert and `@corvid-agent`'s encrypted key downgrade and `corvid-key/v1` vs `corvid-key/v2` version separation review items.

## From the change's testing.md

# Testing

Verified with `cargo test --locked --test attest --test docs --test humans` (7/7 `attest`, 23/23 `docs`, 24/24 `humans`), `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`.

## Where these lessons go

- `specs/cli/cli.3md`
