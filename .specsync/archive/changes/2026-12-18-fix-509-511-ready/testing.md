# Testing

- Unit tests in `src/ready.rs` for `wrapped_fix` rewriting embedded and leading `specsync change answer` / `specsync change approve` strings and for YAML frontmatter `files:` extraction.
- Unit tests in `src/change.rs` for reading previous `affected_paths` count and formatting replacement vs nonexistent-path stderr notices.
- Integration regression tests in `tests/ready.rs` covering:
  - Ownership and constraints dry-run refusals whose `fix` embeds `specsync change answer` or `specsync change approve` are rewritten to `chough change answer` / `chough change approve`.
  - `chough change answer <id> affected_paths` stderr replacement note and nonexistent-path warning without altering stdout or exit code.
  - Pre-approval companion-path warnings for `skills/chough-workflow/`, uncovered `src/*.rs` files, and deltas modifying requirement IDs in `tests/spec_split.rs`, plus non-false-positive coverage when those repo files do not exist.
- Full verification via `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --bin chough`, and `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test ready --test change --test docs`.
