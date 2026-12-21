---
change: add-passphrase-encrypted-keys-and-algorand-mx-wallet-attach-sig-570
artifact: tasks
---

# Tasks

- [x] Add Argon2id + ChaCha20-Poly1305 encrypted key storage (`--encrypt`) in `src/attest.rs`
- [x] Add `ed25519-mx` wallet signature verification in `attach-sig` and `verify-chain`
- [x] Add integration tests in `tests/attest.rs` and update `docs/cli.md` + `specs/cli/requirements.md`
