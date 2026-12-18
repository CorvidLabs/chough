# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test sessions --test cli --test checkpoint`
- Integration tests in `tests/sessions.rs` verifying single-match pickup on a feature branch (with existing open session on default branch), refusal when a feature branch touches two open sessions, and refusal on the default branch with two open sessions.
