---
id: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
state: verifying
type: bug_fix
base_commit: 4f54b6f4754481460f70ece7aff2436870c32de3
---

# Bind ML-DSA-65 pubkey and kid to signed issuer_key_id in corvid-cap/v2

## Intent

Bind ML-DSA-65 pubkey and kid to signed issuer_key_id in corvid-cap/v2

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- ML-DSA-65 pubkey and kid are bound to signed issuer_key_id; substitution and classical-v2 hybrid bypass tests fail verification cleanly

## No-spec Rationale

Tighten ML-DSA-65 verification to require pubkey/kid match signed payload issuer_key_id and add regression tests; no requirement text change.
