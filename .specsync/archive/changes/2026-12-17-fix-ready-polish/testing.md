---
change: fix-ready-polish
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test ready --test evidence --test docs --test native`
- `cargo test --locked --test skill_releases` (verifies `#484` fixture hash sync)
- `chough doctor` exits 0 after archiving and cleaning up the session folder.
