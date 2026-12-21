---
change: auth-gates-attest
artifact: plan
---

# Plan

## Approach

Add `ed25519-dalek` (with `rand_core`) to `Cargo.toml`, implement `src/attest.rs` for Algorand-native Ed25519 addresses, `corvid-cap/v1` root approvals + narrowed child delegations + offline chain verification + 81-byte Algorand MainNet anchor notes, and signed `refs/notes/attest` commit attestations where invalid signatures always fail verification. Wire `chough attest` in `src/main.rs` and optional `pubkey` validation in `src/humans.rs`.

## Out of scope

- Live Algorand MainNet RPC submission (this change emits the deterministic 81-byte anchor note; network submission stays separate).
- macOS Secure Enclave / Touch ID hardware signer helper.
- Removing or modifying `augur` or standalone Swift `attest` repositories.

## Steps

1. Add `ed25519-dalek` dependency in `Cargo.toml` and `Cargo.lock`.
2. Implement `src/attest.rs` with Algorand address codec (RFC 4648 base32 + SHA-512/256 checksum), canonical JSON signing, `corvid-cap/v1` delegation chain verifier (enforcing trusted root, path/action attenuation, TTL non-extension, `can_delegate`, `max_depth`, and revocation), anchor-note builder, and `refs/notes/attest` sign/verify.
3. Add optional `pubkey` (validated Algorand address) to `src/humans.rs`.
4. Wire `Attest` subcommand tree into `src/main.rs`.
5. Add integration tests in `tests/attest.rs` covering happy paths and adversarial tamper/escalation attacks, plus changelog fragment.

## Risks

- Canonical JSON key ordering must remain deterministic across languages; using `serde_json::Value` recursive sorted-key serialization guarantees cross-language parity with Swift/TypeScript.
- Git notes tests must isolate git config (`commit.gpgsign=false`) so host signing settings do not break CI.

## Constraints consulted

- FLOW-16 and FLOW-23: preserve existing relayed-claim behavior when `pubkey` is absent while enabling cryptographic authentication when present.
- REQ-records-006: never write local home paths, usernames, or private keys into committed records or command output.
