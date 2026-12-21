---
id: add-passphrase-encrypted-keys-and-algorand-mx-wallet-attach-sig-570
state: verifying
type: feature
base_commit: 1dcbb909055d994fffea4f40416f71ef7768c998
---

# Add passphrase-encrypted keys and Algorand MX wallet attach-sig (#570)

## Intent

Add passphrase-encrypted keys and Algorand MX wallet attach-sig (#570)

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- keygen --encrypt encrypts seeds with Argon2id + ChaCha20-Poly1305 with zero plaintext seed on disk, and attach-sig --alg ed25519-mx verifies Algorand MX wallet signatures

## No-spec Rationale

REQ-cli-092 and docs/cli.md updated directly in branch for #570
