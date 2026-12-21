---
change: add-passphrase-encrypted-keys-and-algorand-mx-wallet-attach-sig-570
artifact: design
---

# Design

## Architecture

`KeyFile` gains an optional `encryption` block (`kdf: "argon2id"`, `cipher: "chacha20-poly1305"`, `salt_b64`, `nonce_b64`, `ciphertext_b64`) storing JSON `{ seed_hex, pq_seed_hex }` encrypted with AEAD AAD `corvid-key-enc/v1:<address>`, omitting plaintext seed fields on disk. `attach-sig` and `verify_token_signatures` accept `ed25519-mx` verifying Ed25519 over `b"MX" || cap_v2_signable_bytes`.

## Tradeoffs

Argon2id + ChaCha20-Poly1305 are pure Rust (MSRV 1.88 compatible, zero C dependencies) and work identically on Linux and macOS.
