---
id: auth-gates-attest
state: verifying
type: feature
base_commit: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
---

# Auth-gates-attest

## Intent

auth-gates-attest

## Affected Canonical Specs

- `records`
- `cli`

## Acceptance Criteria

- chough attest keygen/approve/delegate/verify-chain/anchor-note/sign/verify work offline with 58-char Algorand Ed25519 addresses; tampered signatures always fail verify (exit non-zero); humans identity.toml supports optional Algorand pubkey; full test suite passes

## No-spec Rationale

Not applicable
