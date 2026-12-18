---
change: fix-510-test-isolation
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test change --test timing`
