---
change: fix-claude-review-hardening
artifact: testing
---

# Testing

- `cargo test --locked --bin chough` (including `every_released_file_the_bundle_replaces_is_known_previous` covering `RELEASED_0_6_6`, unit tests for `note_matches_decision` and `pid_alive`/`temp_pid`).
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test skill_releases --test relay --test gates --test doctor --test ready --test sessions --test change`.
- `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`.
