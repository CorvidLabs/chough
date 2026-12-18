---
change: fix-w4-busy-ready-help
artifact: testing
---

# Testing

Verification commands:

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --bin chough`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test cases --test ready --test checkpoint --test doctor --test next --test docs --test cli`
- `specsync change check fix-w4-busy-ready-help --commit`
- `chough doctor`
