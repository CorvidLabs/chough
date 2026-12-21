---
change: add-passphrase-encrypted-keys-and-algorand-mx-wallet-attach-sig-570
artifact: plan
---

# Plan

## Approach

Add passphrase-encrypted key storage (`chough attest keygen --encrypt` using Argon2id + ChaCha20-Poly1305 AEAD bound to the key's Algorand address via AAD) so human keys hold zero plaintext seed on disk and cannot be unlocked by non-interactive agents, alongside `attach-sig --alg ed25519-mx` and `verify-chain` support for Algorand `MX`-prefixed external wallet signatures.

## Out of scope

- OS keychain integration (deferred to a follow-up if needed).
- Falcon-1024 on-chain or offline signature math verification (tracked for follow-up).

## Steps

1. Add `argon2` and `chacha20poly1305` dependencies (MSRV 1.88 compatible) in `Cargo.toml` / `Cargo.lock`.
2. Implement `--encrypt`, `/dev/tty` + `CHOUGH_KEY_PASSPHRASE` unlock, and `ed25519-mx` verification in `src/attest.rs`.
3. Update `docs/cli.md`, `specs/cli/requirements.md`, and add integration tests in `tests/attest.rs`.

## Risks

New crypto crate MSRV compatibility; verified against Rust 1.88 lockfile resolution and CI MSRV job.

## Constraints consulted

None.
