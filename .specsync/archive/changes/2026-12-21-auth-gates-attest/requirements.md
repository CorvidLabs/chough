---
change: auth-gates-attest
artifact: requirements
---

# Requirements

- **REQ-cli-082**: `chough attest` provides `keygen`, `approve`, `delegate`, `verify-chain`, `anchor-note`, `sign`, and `verify` subcommands using Ed25519 keys with genuine 58-character Algorand addresses (base32 + 4-byte SHA-512/256 checksum). `chough attest verify` always exits non-zero when any signed note fails Ed25519 signature verification, even without a policy file.
- **REQ-records-017**: `chough/identity.toml` human entries accept an optional `pubkey` field holding a validated 58-character Algorand Ed25519 address, so human gate identities bind to verifiable cryptographic keys without breaking existing unauthenticated configs.
