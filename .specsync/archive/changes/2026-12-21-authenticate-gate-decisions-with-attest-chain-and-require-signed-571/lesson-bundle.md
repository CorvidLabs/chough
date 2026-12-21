# Lesson bundle: authenticate-gate-decisions-with-attest-chain-and-require-signed-571

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Authenticate gate decisions with --attest-chain and require_signed (#571)
- **Kind**: Feature
- **Specs**: cli, records
- **Paths**: docs/cli.md, specs/cli/requirements.md, specs/records/requirements.md, src/attest.rs, src/checkpoint.rs, src/gates.rs, src/humans.rs, tests/humans.rs
- **Acceptance**: gate record and checkpoint --close-gate accept --attest-chain verified against identity.toml pubkey, record authenticated provenance, and refuse unsigned closes when require_signed = true

## Evidence

- Verification commit: `d78bbdedb70abb452d3e7b56f36f592b737c6afd`
- Base commit: `6109f19585580dba24c7545305a2761242772f59`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

Addresses #571 by connecting `chough attest` capability chains to gate closes (`chough checkpoint --close-gate --attest-chain` and `chough gate record --attest-chain`) and adding opt-in `require_signed = true` on `[[human]]` entries in `identity.toml`.

## From the change's design.md

# Design

## Architecture

`src/humans.rs::Human` gains optional `require_signed: bool` (default `false`). `src/attest.rs` exposes `pub(super) fn verify_gate_chain` reusing offline chain verification and `.chough/trust/revocations.json`. `src/checkpoint.rs` and `src/gates.rs` accept `--attest-chain <path>`, verify before any write or native call, and record `authenticated via <version> (chain <short-digest>)`.

## Tradeoffs

Opt-in `require_signed` avoids breaking existing repositories using relayed closes while allowing immediate cryptographic enforcement per human.

## From the change's testing.md

# Testing

Verified with `cargo test --locked --test humans --test gates --test attest --test docs --test checkpoint` (all 248 tests passing), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `specsync check --strict` (0 warnings).

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/records/context.md`
