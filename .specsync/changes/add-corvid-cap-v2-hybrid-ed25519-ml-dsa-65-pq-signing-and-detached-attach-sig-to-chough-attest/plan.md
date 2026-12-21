---
change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
artifact: plan
---

# Plan

## Approach

1. Add `ml-dsa = "0.1.3"` (pure Rust FIPS 204, MSRV 1.87) to `Cargo.toml`.
2. Extend `src/attest.rs` with `keygen --alg ed25519+ml-dsa-65`, `corvid-cap/v2` dual-signature envelopes, `approve --prepare` + `attach-sig`, `verify-chain --policy classical|hybrid`, `.chough/trust/revocations.json` auto-loading, `corvid-attest/v2:<suite>:<sha256>` anchor notes, and hybrid commit notes.
3. Add `docs/attest-pq-rfc.md`, `docs/diagrams/attest-v2.{mmd,svg}`, and update `README.md` + `docs/cli.md`.
4. Add hybrid, PQ-tamper, downgrade-protection, repo-revocation, and detached-signing integration tests in `tests/attest.rs`.

## Out of scope

- Falcon-512 C/FFI backend (deferred to optional feature after 0.9.0 soak).

## Steps

1. Add `ml-dsa 0.1.3` dependency and implement v2 hybrid/detached primitives in `src/attest.rs`.
2. Add RFC, Mermaid diagram, and CLI/README documentation updates.
3. Verify `tests/attest.rs`, `tests/docs.rs`, `tests/output_safety.rs`, `tests/package.rs`, `cargo fmt`, and `cargo clippy`.

## Risks

- MSRV 1.88 compatibility: `ml-dsa 0.1.3` declares MSRV 1.87 and Cargo locked Rust 1.88 compatible deps (`keccak 0.2.2`).

## Constraints consulted

- `REQ-cli-091`, `REQ-records-018`, `FLOW-18` (docs/Mermaid/CLI parity).
