---
change: fix-w3-lane-restore
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test next --test ready --test change --test docs --test optional`
- `chough doctor`
