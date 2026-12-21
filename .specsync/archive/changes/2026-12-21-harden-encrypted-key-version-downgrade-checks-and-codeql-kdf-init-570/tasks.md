---
change: harden-encrypted-key-version-downgrade-checks-and-codeql-kdf-init-570
artifact: tasks
---

# Tasks

- [x] Initialize Argon2id output buffer from OS randomness before KDF overwrite
- [x] Refuse mixed plaintext+encrypted keys and hybrid downgrade missing `pq_seed_hex`
- [x] Keep `corvid-key/v1` for encrypted Ed25519 keys and add regression tests in `tests/attest.rs`
