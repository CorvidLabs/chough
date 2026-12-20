---
change: coverage-for-the-fix-544-delta-consequence-pin-swaps-in-tests-humans-rs
artifact: testing
---

# Testing

- cargo test --locked — 1162 passed / 0 failed across 59 targets (pinned 1.89.0
  toolchain + gpgsign override; run twice by the resume worker).
- cargo fmt --check — 0. cargo clippy --locked --all-targets -- -D warnings — 0.
- chough cases check — valid.
- Red-first evidence: the pre-swap suite failed the 3 humans.rs tests pinning the old
  sentence (w-544 report, blockers B1).
