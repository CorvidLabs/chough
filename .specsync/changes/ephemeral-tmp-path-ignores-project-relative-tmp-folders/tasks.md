---
change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
artifact: tasks
---

# Tasks

- Red-first test in `tests/doctor.rs`: relative `tmp` folders give no finding; an absolute system temp path still does.
- Match only a temp root that starts a path token in `src/doctor.rs`.
- Case file and changelog fragment.
- `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --test doctor`, `chough cases run`.
