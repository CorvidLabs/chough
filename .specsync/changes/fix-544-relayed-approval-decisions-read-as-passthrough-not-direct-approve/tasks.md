---
change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
artifact: tasks
---

# Tasks

- [x] Find the sentence construction in src/checkpoint.rs (native step recording into Decisions and why).
- [x] Reword to the passthrough form; keep --json parity.
- [x] Red-first test in tests/checkpoint.rs bound in the cases file.
- [x] Green lane: cargo test --locked (checkpoint lane), fmt, chough cases check, change check --commit, ready exit 0.
