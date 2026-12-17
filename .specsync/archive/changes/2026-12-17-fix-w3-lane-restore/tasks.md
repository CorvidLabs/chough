---
change: fix-w3-lane-restore
artifact: tasks
---

# Tasks

- [x] Open Chough session `2026-12-17-fix-w3-lane-restore` and native `--no-spec-change` change `fix-w3-lane-restore`.
- [x] Complete SpecSync change artifacts and approve under `antigravity-agent`.
- [x] Cherry-pick `deb24c6e`, `37918e92`, `2ebb16c1`, `449556a8`, `bc9647d3`.
- [x] Add `changelog.d/2026-12-17-fix-w3-lane-restore.md`.
- [x] Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests.

Post-verification steps: complete `specsync change check`, `specsync change review`, `chough change ship`, `chough doctor`, push branch, and open PR.
