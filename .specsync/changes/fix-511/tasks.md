---
change: fix-511
artifact: tasks
---

# Tasks

- Add the `SendBack` variant and `SendBackArgs` to `src/change.rs` and wire it into
  `run()`.
- Add `send_back()` and `send_back_reason()` beside `approve()` and `relay_note()`.
- Add `send_back_*` tests to `tests/change.rs` mirroring the `approve_*` tests.
- Add `.chough/cases/cli.send-back-gate.cases.toml`.
- Add `changelog.d/2026-12-27-fix-511.md`.
- Update `docs/cli.md`.
- Run the repository checks and the touched cargo tests; record evidence.
- Human gate: scope approval of the change definition (REQ-cli-071 relay); open with
  `chough checkpoint --awaiting-human "Scope approval of fix-511" --drives approve`.
- Post-verification, not this run: push and the pull request are the orchestrator's;
  the implementation review and ship follow the human's review.