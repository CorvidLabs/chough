---
change: feat-session-finish-460
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test sessions --test next --test stages --test doctor --test docs`
- `chough doctor`
