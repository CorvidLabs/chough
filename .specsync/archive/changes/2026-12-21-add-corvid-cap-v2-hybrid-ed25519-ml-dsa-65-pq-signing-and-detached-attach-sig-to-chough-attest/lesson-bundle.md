# Lesson bundle: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Add corvid-cap/v2 hybrid ed25519+ml-dsa-65 PQ signing and detached attach-sig to chough attest
- **Kind**: Feature
- **Specs**: cli
- **Paths**: Cargo.toml, Cargo.lock, src/attest.rs, tests/attest.rs, README.md, docs/cli.md, docs/attest-pq-rfc.md, docs/diagrams/attest-v2.mmd, docs/diagrams/attest-v2.svg, changelog.d/2026-12-21-attest-v2-pq-agility.md
- **Acceptance**: Hybrid ed25519+ml-dsa-65 chains, detached prepare/attach-sig, downgrade protection, repo revocations, and docs/package/output_safety tests all pass

## Evidence

- Verification commit: `1b03e912bb0b04a1cb1f55b7371a4412e95a23dc`
- Base commit: `26a4d6a46c7ffb22173e0003101507e3a1d80aad`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

## Problem

`chough attest` (`REQ-cli-091`) shipped Ed25519-only `corvid-cap/v1` capability chains and commit notes. Before freezing `chough 1.0.0`, the format needs algorithm agility and post-quantum (PQ) hybrid signing so long-lived Git attestations and Algorand anchors are not locked to Ed25519-only, and humans need a detached signing flow so MainNet root keys never have to live in local files.

## Goal

Add `corvid-cap/v2` + `corvid-attest/v2` with pure-Rust FIPS 204 `ml-dsa 0.1.3` (`ed25519+ml-dsa-65` hybrid keys, chains, and commit notes), detached `approve --prepare` + `attach-sig`, `--policy classical|hybrid` downgrade protection, `.chough/trust/revocations.json` auto-loading, and `docs/attest-pq-rfc.md`, while preserving full backwards compatibility with `corvid-cap/v1`.

## Non-goals

- Removing or breaking `corvid-cap/v1` or `corvid-attest/v1` verification.
- Requiring C/FFI PQ libraries (stays 100% pure Rust, MSRV 1.88 compatible).

## From the change's design.md

# Design

See `docs/attest-pq-rfc.md` and `docs/diagrams/attest-v2.svg` for the full `corvid-cap/v2` dual-signature envelope, hybrid `ed25519+ml-dsa-65` key ID derivation, detached hardware-wallet signing handoff (`--prepare` / `attach-sig`), and `corvid-attest/v2:<suite>:<sha256>` anchor note design.

## From the change's testing.md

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

## Where these lessons go

- `specs/cli/cli.3md`
