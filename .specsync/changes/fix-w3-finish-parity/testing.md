---
change: fix-w3-finish-parity
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test sessions --test doctor --test skill_releases --test docs`
- `diff -u skills/chough-workflow/references/stages.md .agents/skills/chough-workflow/references/stages.md`
- `chough doctor`
