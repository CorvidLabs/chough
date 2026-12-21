---
change: auth-gates-attest
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Test | Evidence |
|---|---|---|
| REQ-cli-082 | `tests/attest.rs` (`three_hop_delegation_chain_verifies_offline_and_blocks_all_attacks`, `commit_attest_sign_verify_and_tamper_always_fails`) | `cargo test --offline --test attest` (2 passed, 0 failed) |
| REQ-records-017 | `src/humans.rs` (`humans::tests::optional_algorand_pubkey_loads_valid_and_refuses_malformed`) | `cargo test --offline --bin chough humans` (3 passed, 0 failed) |

- Full `cargo fmt`, `cargo clippy --offline --bins --test attest -- -D warnings`, and test runs pass cleanly.
