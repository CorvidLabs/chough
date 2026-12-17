---
change: fix-doctor-hygiene
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test doctor --test journal --test vault`
- `chough doctor` (exit 0 after shipping and removing archived session)
