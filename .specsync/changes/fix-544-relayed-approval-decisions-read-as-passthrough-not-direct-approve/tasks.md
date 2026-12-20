---
change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
artifact: tasks
---

# Tasks

- [x] Find the sentence construction in src/checkpoint.rs (native step recording into Decisions and why).
- [x] Reword to the passthrough form; keep --json parity.
- [x] Red-first test in tests/checkpoint.rs bound in the cases file.
- [ ] Green lane: cargo test --locked (checkpoint lane), fmt, chough cases check, change check --commit, ready exit 0. (Blocked: full suite red in tests/humans.rs — 3 tests pin the old form, outside declared paths; change ready exits 1 — SpecSync-materialized specs/cli/requirements.md and the history fragment are outside the digest-bound affected_paths. Both need a scope decision.)
