---
id: harden-encrypted-key-version-downgrade-checks-and-codeql-kdf-init-570
state: verifying
type: bug_fix
base_commit: 00ccefab9046874b2418ea9023aa916a980e578c
---

# Harden encrypted key version/downgrade checks and CodeQL KDF init (#570)

## Intent

Harden encrypted key version/downgrade checks and CodeQL KDF init (#570)

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- Mixed plaintext+encrypted keys refuse with refused:key-malformed, hybrid keys missing pq_seed_hex refuse with refused:key-downgrade, encrypted Ed25519 keeps corvid-key/v1, and CodeQL passes

## No-spec Rationale

Review and CodeQL hardening for #570; no CLI contract change
