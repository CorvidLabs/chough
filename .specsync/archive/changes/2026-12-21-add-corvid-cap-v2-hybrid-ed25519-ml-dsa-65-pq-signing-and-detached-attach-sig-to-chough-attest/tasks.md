---
change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
artifact: tasks
---

# Tasks

- [x] Add `ml-dsa 0.1.3` (pure Rust FIPS 204) to `Cargo.toml` and `Cargo.lock`.
- [x] Implement `corvid-cap/v2`, hybrid `ed25519+ml-dsa-65`, detached `approve --prepare` / `attach-sig`, `--policy classical|hybrid`, `.chough/trust/revocations.json`, and `corvid-attest/v2` in `src/attest.rs`.
- [x] Add `docs/attest-pq-rfc.md`, `docs/diagrams/attest-v2.{mmd,svg}`, and update `README.md` and `docs/cli.md`.
- [x] Add integration tests in `tests/attest.rs` and verify `tests/attest.rs`, `tests/docs.rs`, `tests/output_safety.rs`, and `tests/package.rs`.
