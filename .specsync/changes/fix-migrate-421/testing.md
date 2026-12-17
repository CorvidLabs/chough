---
change: fix-migrate-421
artifact: testing
---

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test migrate --test skill_releases` (including the new `migrate_skill_advice_skips_a_symlinked_host_folder` test in `tests/migrate.rs`)
- `specsync check --spec cli`
