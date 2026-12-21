---
change: auth-gates-attest
artifact: tasks
---

# Tasks

- [x] Add `ed25519-dalek` to `Cargo.toml` and `Cargo.lock`
- [x] Implement `src/attest.rs` (Algorand Ed25519 addresses, `corvid-cap/v1` approval/delegation/verify-chain/anchor-note, and `refs/notes/attest` sign/verify)
- [x] Add optional validated `pubkey` field to `src/humans.rs`
- [x] Wire `chough attest` subcommands in `src/main.rs`
- [x] Add integration & adversarial tests in `tests/attest.rs`
- [x] Add changelog fragment `changelog.d/2026-12-21-auth-gates-attest.md`

Human review gate and merge remain outside task checkboxes.
