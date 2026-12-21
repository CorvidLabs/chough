---
change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
artifact: testing
---

# Testing

## Verification plan

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --test attest` (3/3 passed)
- `cargo test --test docs` (23/23 passed)
- `cargo test --test output_safety` (9/9 passed)
- `cargo test --test package` (38/38 passed)

## Requirement evidence

| Requirement | Test / Verification | Result |
|---|---|---|
| REQ-cli-092 | `tests/attest.rs::hybrid_mldsa65_chain_anchor_and_commit_verify_and_block_downgrade_or_pq_tamper` | pass |
