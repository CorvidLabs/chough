---
change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
artifact: context
---

# Context

## Problem

`@corvid-agent` review on PR #573 identified that `verify_token_signatures()` verified `ml-dsa-65` signatures against `entry.pubkey` in the unsigned `signatures[]` array without binding `entry.pubkey` to the signed `payload["issuer_key_id"]` or checking `entry.kid == mldsa_kid(&pq_pk)`.

## Goal

Bind `ml-dsa-65` `pubkey` and `kid` to the signed `payload["issuer_key_id"]` in both `verify_token_signatures()` and `cmd_attach_sig()`, add regression tests blocking pubkey substitution and classical-to-hybrid bypass, and fix the 84-byte note count nit in `docs/attest-pq-rfc.md`.

## Non-goals

- Changing `corvid-cap/v1` behavior or requirement text.
