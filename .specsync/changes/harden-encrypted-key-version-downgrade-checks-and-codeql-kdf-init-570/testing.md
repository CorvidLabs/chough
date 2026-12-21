---
change: harden-encrypted-key-version-downgrade-checks-and-codeql-kdf-init-570
artifact: testing
---

# Testing

Verified with `cargo test --locked --test attest --test docs --test humans` (7/7 `attest`, 23/23 `docs`, 24/24 `humans`), `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`.
