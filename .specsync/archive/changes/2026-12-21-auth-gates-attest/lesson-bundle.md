# Lesson bundle: auth-gates-attest

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Auth-gates-attest
- **Kind**: Feature
- **Specs**: records, cli
- **Paths**: Cargo.toml, Cargo.lock, src/attest.rs, src/humans.rs, src/main.rs, specs/cli/cli.spec.md, tests/attest.rs, changelog.d/2026-12-21-auth-gates-attest.md
- **Acceptance**: chough attest keygen/approve/delegate/verify-chain/anchor-note/sign/verify work offline with 58-char Algorand Ed25519 addresses; tampered signatures always fail verify (exit non-zero); humans identity.toml supports optional Algorand pubkey; full test suite passes

## Evidence

- Verification commit: `71d576e960d080e7ffcce1acd1cd5ec94822fa41`
- Base commit: `d7d2e5d6ff2c0d478f37af44da8b793696ef3e52`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

Human gate decisions in Chough are currently recorded as unauthenticated relayed claims (FLOW-16, FLOW-23). When an orchestrator delegates work through coordinators to sub-agents, downstream agents cannot cryptographically verify that a human actually approved the intent or scoped the work. Separately, standalone commit attestation (`attest`) lived outside Chough and passed `verify` on tampered signatures when no policy file was present.

Building Ed25519 Algorand-native keypairs, delegated capability chains (`corvid-cap/v1`), and tamper-checked commit attestations (`refs/notes/attest`) directly into Chough unifies human identity, agent delegation, and commit provenance inside the single Rust CLI every repository already uses.

## From the change's design.md

# Design

CLI and cryptographic module only; no visual or UI changes. The `corvid-cap/v1` envelope uses canonical sorted-key JSON signed with Ed25519, where every issuer and subject is a 58-character Algorand address (`base32(pubkey || sha512_256(pubkey)[28..32])`). Commit attestations are stored as JSON lines in `refs/notes/attest`.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Test | Evidence |
|---|---|---|
| REQ-cli-082 | `tests/attest.rs` (`three_hop_delegation_chain_verifies_offline_and_blocks_all_attacks`, `commit_attest_sign_verify_and_tamper_always_fails`) | `cargo test --offline --test attest` (2 passed, 0 failed) |
| REQ-records-017 | `src/humans.rs` (`humans::tests::optional_algorand_pubkey_loads_valid_and_refuses_malformed`) | `cargo test --offline --bin chough humans` (3 passed, 0 failed) |

- Full `cargo fmt`, `cargo clippy --offline --bins --test attest -- -D warnings`, and test runs pass cleanly.

## Where these lessons go

- `specs/records/context.md`
- `specs/cli/cli.3md`
