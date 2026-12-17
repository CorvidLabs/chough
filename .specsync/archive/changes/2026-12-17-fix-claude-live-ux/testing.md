---
change: fix-claude-live-ux
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --bin chough`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test journal --test skill_releases --test stages --test doctor --test cli`
