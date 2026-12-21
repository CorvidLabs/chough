---
change: ci-specsync-6-4-4-single-shard
artifact: tasks
---

# Tasks

- [x] Pin `spec-sync` `6.4.4` (`de62d3fe6f44bc97d5b5a4f64c8e3e2adc300005`) and collapse `SpecSync Archive` to 1 shard in `.github/workflows/ci.yml`
- [x] Sync all remaining `6.4.4` pins in `.github/scripts/`, `.specsync/config.toml`, `src/change.rs`, `src/ready.rs`, docs, and `tests/package.rs`
- [x] Verify `tests/package.rs`, `tests/docs.rs`, and `tests/skill_releases.rs` pass
