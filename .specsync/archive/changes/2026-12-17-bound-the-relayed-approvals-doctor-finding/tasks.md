---
change: bound-the-relayed-approvals-doctor-finding
artifact: tasks
---

# Tasks

- Red-first test in `tests/doctor.rs`: twelve relayed approvals give `count` 12, ten listed, open session first, `omitted` 2.
- Bound the list in `src/doctor.rs` (`relayed_approval_findings`).
- Update the `relayed_approvals` row in `docs/cli.md`.
- Case file `.chough/cases/cli.doctor-relayed-bound.cases.toml` and changelog fragment `changelog.d/2026-12-17-doctor-relayed-bound.md`.
- `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --test doctor`, `chough cases run`.
