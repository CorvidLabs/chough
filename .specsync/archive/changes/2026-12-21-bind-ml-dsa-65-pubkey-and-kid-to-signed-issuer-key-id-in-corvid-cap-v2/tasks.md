---
change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
artifact: tasks
---

# Tasks

- [x] Enforce `issuer_key_id` and `mldsa_kid` binding in `verify_token_signatures()` and `cmd_attach_sig()`.
- [x] Add regression tests for substituted ML-DSA-65 pubkey and appended classical-v2 bypass in `tests/attest.rs`.
- [x] Fix `85 bytes` -> `84 bytes` in `docs/attest-pq-rfc.md`.
