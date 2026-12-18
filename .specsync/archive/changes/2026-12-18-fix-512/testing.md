---
change: fix-512
artifact: testing
---

# Testing

Run:
- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test skill_releases --test cli --test checkpoint`
