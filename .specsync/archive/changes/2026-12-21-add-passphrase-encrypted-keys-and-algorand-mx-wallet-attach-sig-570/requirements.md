---
change: add-passphrase-encrypted-keys-and-algorand-mx-wallet-attach-sig-570
artifact: requirements
---

# Requirements

`REQ-cli-092` (#570): `chough attest keygen --encrypt` encrypts seed material at rest with Argon2id + ChaCha20-Poly1305; `attach-sig --alg ed25519-mx` and `verify-chain` verify Algorand `MX`-prefixed external wallet signatures.
