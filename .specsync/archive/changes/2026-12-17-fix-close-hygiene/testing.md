---
change: fix-close-hygiene
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test journal --test sessions --test doctor`
- `chough change check fix-close-hygiene`
- `chough doctor`
