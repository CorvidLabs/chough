---
change: auth-gates-attest
artifact: design
---

# Design

CLI and cryptographic module only; no visual or UI changes. The `corvid-cap/v1` envelope uses canonical sorted-key JSON signed with Ed25519, where every issuer and subject is a 58-character Algorand address (`base32(pubkey || sha512_256(pubkey)[28..32])`). Commit attestations are stored as JSON lines in `refs/notes/attest`.
