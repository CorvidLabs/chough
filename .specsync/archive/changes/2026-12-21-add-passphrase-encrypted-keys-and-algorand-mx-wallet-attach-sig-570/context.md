---
change: add-passphrase-encrypted-keys-and-algorand-mx-wallet-attach-sig-570
artifact: context
---

# Context

Addresses #570 by adding passphrase-encrypted key files (`keygen --encrypt` with Argon2id + ChaCha20-Poly1305 AEAD, zero plaintext seed on disk, unlocked via `/dev/tty` or `CHOUGH_KEY_PASSPHRASE`) and Algorand `MX`-prefixed external wallet signature support (`attach-sig --alg ed25519-mx`).
