---
change: fix-close-hygiene
artifact: tasks
---

# Tasks

1. Cherry-pick `58afd004` (`src/library.rs`, `tests/journal.rs`).
2. Cherry-pick `58b6435f` (`src/session_md.rs`, `src/sessions.rs`, `tests/sessions.rs`).
3. Cherry-pick `25d27156` (`src/sessions.rs`, `tests/sessions.rs`).
4. Add `changelog.d/2026-12-17-fix-close-hygiene.md` with `- ` bullets and no `#` heading.
5. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests (`cargo test --locked --test journal --test sessions --test doctor`).
6. Complete Chough + SpecSync verification, agent review, shipping, and `chough doctor --fix --session 2026-12-17-fix-close-hygiene`.
