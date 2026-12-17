---
change: fix-journal-placeholder-slug
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test journal --test vault`
- `cargo test --locked --bin chough journal`
