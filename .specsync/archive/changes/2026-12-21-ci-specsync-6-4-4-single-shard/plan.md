---
change: ci-specsync-6-4-4-single-shard
artifact: plan
---

# Plan

## Approach

Pin `CorvidLabs/spec-sync@de62d3fe6f44bc97d5b5a4f64c8e3e2adc300005` (`version: '6.4.4'`) across `.github/workflows/ci.yml`, `.github/scripts/`, `.specsync/config.toml`, `src/change.rs`, `src/ready.rs`, docs, and `tests/package.rs`, and collapse the `archive` matrix to `shard: [1]`.

## Out of scope

- SpecSync `6.5.0` (missing prebuilt release tarballs on GitHub).
- Requirement text changes (`--no-spec-change`).

## Steps

1. Update all `6.4.0` pins to `6.4.4` and collapse archive shards from 4 to 1.
2. Update `tests/package.rs` pin assertions and `docs/ci.md` shard descriptions.
3. Verify `tests/package.rs`, `tests/docs.rs`, and `tests/skill_releases.rs`.

## Risks

- None beyond pin agreement across docs and CI, enforced by `tests/package.rs` and `tests/docs.rs`.

## Constraints consulted

- FLOW-18: keep README, docs, CI, and install hints in agreement.
