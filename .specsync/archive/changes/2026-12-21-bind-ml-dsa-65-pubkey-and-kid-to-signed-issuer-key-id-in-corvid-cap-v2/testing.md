---
change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
artifact: testing
---

# Testing

## Verification plan

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --test attest --test humans --test docs` (50/50 passed, including substituted ML-DSA-65 pubkey and classical-v2 hybrid-bypass regression tests)
