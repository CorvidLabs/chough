---
id: authenticate-gate-decisions-with-attest-chain-and-require-signed-571
state: verifying
type: feature
base_commit: 6109f19585580dba24c7545305a2761242772f59
---

# Authenticate gate decisions with --attest-chain and require_signed (#571)

## Intent

Authenticate gate decisions with --attest-chain and require_signed (#571)

## Affected Canonical Specs

- `cli`
- `records`

## Acceptance Criteria

- gate record and checkpoint --close-gate accept --attest-chain verified against identity.toml pubkey, record authenticated provenance, and refuse unsigned closes when require_signed = true

## No-spec Rationale

REQ-cli-091, REQ-records-018, and docs/cli.md updated directly in branch for #571
