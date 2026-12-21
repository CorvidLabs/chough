---
change: auth-gates-attest
artifact: research
---

# Research

- Inspected `src/humans.rs` (`REQ-records-008`, `FLOW-16`) and `src/gates.rs`: Chough already maps human identities from `chough/identity.toml` and records gate claims.
- Tested standalone Swift `attest` 1.0.0 against a scratch repo: confirmed `attest verify` exited 0 on a tampered signed note when no `.attest.json` policy existed.
- Prototyped and verified the `corvid-cap/v1` Algorand Ed25519 delegation protocol (7/7 tests passing, ~1.5 ms offline verification).
- Confirmed `ed25519-dalek` 2.2.0 and `sha2` 0.10.9 (which includes `Sha512_256`) are available offline in the local Cargo cache.
