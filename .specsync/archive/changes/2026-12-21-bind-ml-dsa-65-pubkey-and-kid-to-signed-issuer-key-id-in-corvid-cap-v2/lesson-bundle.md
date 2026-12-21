# Lesson bundle: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Bind ML-DSA-65 pubkey and kid to signed issuer_key_id in corvid-cap/v2
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/attest.rs, tests/attest.rs, docs/attest-pq-rfc.md
- **Acceptance**: ML-DSA-65 pubkey and kid are bound to signed issuer_key_id; substitution and classical-v2 hybrid bypass tests fail verification cleanly

## Evidence

- Verification commit: `27c6e3faf6c37c36e5b65b746374216d6a79a841`
- Base commit: `4f54b6f4754481460f70ece7aff2436870c32de3`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

## Problem

`@corvid-agent` review on PR #573 identified that `verify_token_signatures()` verified `ml-dsa-65` signatures against `entry.pubkey` in the unsigned `signatures[]` array without binding `entry.pubkey` to the signed `payload["issuer_key_id"]` or checking `entry.kid == mldsa_kid(&pq_pk)`.

## Goal

Bind `ml-dsa-65` `pubkey` and `kid` to the signed `payload["issuer_key_id"]` in both `verify_token_signatures()` and `cmd_attach_sig()`, add regression tests blocking pubkey substitution and classical-to-hybrid bypass, and fix the 84-byte note count nit in `docs/attest-pq-rfc.md`.

## Non-goals

- Changing `corvid-cap/v1` behavior or requirement text.

## From the change's testing.md

# Testing

## Verification plan

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test --test attest --test humans --test docs` (50/50 passed, including substituted ML-DSA-65 pubkey and classical-v2 hybrid-bypass regression tests)

## Where these lessons go

- `specs/cli/cli.3md`
