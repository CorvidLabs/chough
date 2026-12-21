---
change: authenticate-gate-decisions-with-attest-chain-and-require-signed-571
artifact: requirements
---

# Requirements

`REQ-cli-091` / `REQ-records-018` (#571): gate closes accept `--attest-chain <path>` verified against the human's `pubkey` in `identity.toml`, record `authenticated via <version> (chain <short-digest>)`, and refuse unsigned closes when `require_signed = true`.
