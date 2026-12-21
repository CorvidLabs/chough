---
change: authenticate-gate-decisions-with-attest-chain-and-require-signed-571
artifact: design
---

# Design

## Architecture

`src/humans.rs::Human` gains optional `require_signed: bool` (default `false`). `src/attest.rs` exposes `pub(super) fn verify_gate_chain` reusing offline chain verification and `.chough/trust/revocations.json`. `src/checkpoint.rs` and `src/gates.rs` accept `--attest-chain <path>`, verify before any write or native call, and record `authenticated via <version> (chain <short-digest>)`.

## Tradeoffs

Opt-in `require_signed` avoids breaking existing repositories using relayed closes while allowing immediate cryptographic enforcement per human.
