---
change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
artifact: context
---

# Context

## Problem

`chough attest` (`REQ-cli-091`) shipped Ed25519-only `corvid-cap/v1` capability chains and commit notes. Before freezing `chough 1.0.0`, the format needs algorithm agility and post-quantum (PQ) hybrid signing so long-lived Git attestations and Algorand anchors are not locked to Ed25519-only, and humans need a detached signing flow so MainNet root keys never have to live in local files.

## Goal

Add `corvid-cap/v2` + `corvid-attest/v2` with pure-Rust FIPS 204 `ml-dsa 0.1.3` (`ed25519+ml-dsa-65` hybrid keys, chains, and commit notes), detached `approve --prepare` + `attach-sig`, `--policy classical|hybrid` downgrade protection, `.chough/trust/revocations.json` auto-loading, and `docs/attest-pq-rfc.md`, while preserving full backwards compatibility with `corvid-cap/v1`.

## Non-goals

- Removing or breaking `corvid-cap/v1` or `corvid-attest/v1` verification.
- Requiring C/FFI PQ libraries (stays 100% pure Rust, MSRV 1.88 compatible).
