---
change: authenticate-gate-decisions-with-attest-chain-and-require-signed-571
artifact: testing
---

# Testing

Verified with `cargo test --locked --test humans --test gates --test attest --test docs --test checkpoint` (all 248 tests passing), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `specsync check --strict` (0 warnings).
