---
change: chough-owned-bootstrap-paths-are-exempt-from-the-affected-paths-outside-check-in-chough-change-ready
artifact: testing
---

# Testing

# Testing

Red-first ready tests (bootstrap tree clean, undeclared path still reported); then
cargo fmt --check, clippy -D warnings, test --locked.
