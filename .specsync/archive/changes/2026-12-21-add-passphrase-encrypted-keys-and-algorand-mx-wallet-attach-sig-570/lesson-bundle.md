# Lesson bundle: add-passphrase-encrypted-keys-and-algorand-mx-wallet-attach-sig-570

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Add passphrase-encrypted keys and Algorand MX wallet attach-sig (#570)
- **Kind**: Feature
- **Specs**: cli
- **Paths**: Cargo.toml, Cargo.lock, docs/cli.md, specs/cli/requirements.md, src/attest.rs, tests/attest.rs
- **Acceptance**: keygen --encrypt encrypts seeds with Argon2id + ChaCha20-Poly1305 with zero plaintext seed on disk, and attach-sig --alg ed25519-mx verifies Algorand MX wallet signatures

## Evidence

- Verification commit: `1488a3a421d5fe79d241bbd89749a6ce1cef7f27`
- Base commit: `1dcbb909055d994fffea4f40416f71ef7768c998`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Addresses #570 by adding passphrase-encrypted key files (`keygen --encrypt` with Argon2id + ChaCha20-Poly1305 AEAD, zero plaintext seed on disk, unlocked via `/dev/tty` or `CHOUGH_KEY_PASSPHRASE`) and Algorand `MX`-prefixed external wallet signature support (`attach-sig --alg ed25519-mx`).

## From the change's design.md

# Design

## Architecture

`KeyFile` gains an optional `encryption` block (`kdf: "argon2id"`, `cipher: "chacha20-poly1305"`, `salt_b64`, `nonce_b64`, `ciphertext_b64`) storing JSON `{ seed_hex, pq_seed_hex }` encrypted with AEAD AAD `corvid-key-enc/v1:<address>`, omitting plaintext seed fields on disk. `attach-sig` and `verify_token_signatures` accept `ed25519-mx` verifying Ed25519 over `b"MX" || cap_v2_signable_bytes`.

## Tradeoffs

Argon2id + ChaCha20-Poly1305 are pure Rust (MSRV 1.88 compatible, zero C dependencies) and work identically on Linux and macOS.

## From the change's testing.md

# Testing

Verified with `cargo test --locked --test attest --test docs --test humans` (7/7 `attest`, 23/23 `docs`, 24/24 `humans`), `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`.

## Where these lessons go

- `specs/cli/cli.3md`
