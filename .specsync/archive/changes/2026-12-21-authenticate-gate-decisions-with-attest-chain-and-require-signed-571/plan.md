---
change: authenticate-gate-decisions-with-attest-chain-and-require-signed-571
artifact: plan
---

# Plan

## Approach

Connect `chough attest` capability chains to gate closes (`chough checkpoint --close-gate --attest-chain` and `chough gate record --attest-chain`) verified offline against `identity.toml` `pubkey`, record `authenticated via <version> (chain <short-digest>)`, and add opt-in `require_signed = true` on `[[human]]` entries.

## Out of scope

- Automatic enforcement for humans without `require_signed = true` (gradual rollout).

## Steps

1. Add `require_signed` to `Human` in `src/humans.rs` and `pub(super) fn verify_gate_chain` in `src/attest.rs`.
2. Wire `--attest-chain` and refusals (`refused:missing-pubkey`, `refused:invalid-attestation`, `refused:signature-required`) in `src/checkpoint.rs` and `src/gates.rs`.
3. Add 4 integration tests in `tests/humans.rs` and update `docs/cli.md`, `specs/cli/requirements.md`, and `specs/records/requirements.md`.

## Risks

Low: opt-in `require_signed` preserves full backwards compatibility for existing unsigned relayed closes.

## Constraints consulted

None.
