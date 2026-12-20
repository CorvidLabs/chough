---
change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
artifact: tasks
---

# Tasks

- [x] Find the sentence construction in src/checkpoint.rs (native step recording into Decisions and why).
- [x] Reword to the passthrough form; keep --json parity.
- [x] Red-first test in tests/checkpoint.rs bound in the cases file.
- [x] Green lane: cargo test --locked (checkpoint lane), fmt, chough cases check, change check --commit, ready exit 0. (Blocked: full suite red in tests/humans.rs — 3 tests pin the old form, outside declared paths; change ready exits 1 — SpecSync-materialized specs/cli/requirements.md and the history fragment are outside the digest-bound affected_paths. Both need a scope decision.)
- [x] Resume finish (waiver journaled, Leif's answer relayed): changelog.d/2026-12-20-fix-544.md added; 4 tests/humans.rs pins + 3 case files swapped to the passthrough sentence; full lane green twice (1162/0 across 59 targets, fmt 0, clippy 0, cases check valid). ready exits 1 on 6 waived-class findings: 4 the journaled B2 delta-consequence/materialization paths, 2 the pre-existing #1195 cross-module case-link class (TC-cli-* → REQ-records-009 owned by records) — accepted per the standing waived classes, disclosed to the orchestrator's report.
