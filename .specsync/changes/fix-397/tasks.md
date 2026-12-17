---
change: fix-397
artifact: tasks
---

# Tasks

- [x] Add a red-first test in `tests/cli.rs`: `evidence add --requirement REQ-hash-cache-1` records with the module in `specs/hash_cache/`, and the other-module hint names `hash_cache`
- [x] Add `requirement_module` in `src/evidence.rs` and use it in `validate_evidence_links` and `owning_module`
- [x] Update `docs/cli.md`, add the case file and changelog fragment
- [x] Run `fledge run fmt`, `fledge run lint`, `fledge run test`
