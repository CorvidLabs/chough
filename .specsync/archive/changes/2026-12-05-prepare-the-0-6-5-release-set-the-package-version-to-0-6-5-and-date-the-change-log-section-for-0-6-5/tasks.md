---
change: prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5
artifact: tasks
---

# Tasks

- T1: bump Cargo.toml to 0.6.5, refresh Cargo.lock
- T2: write the [0.6.5] CHANGELOG.md section (dated 2026-12-05, #456/#454/#455, tag link)
- T3: chough library index; fledge run release-check until green
- T4: cargo test --locked green at 0.6.5
- T5: commit, push branch, open PR to main