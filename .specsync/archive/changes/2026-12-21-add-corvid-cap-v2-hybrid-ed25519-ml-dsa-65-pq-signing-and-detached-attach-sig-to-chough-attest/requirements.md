---
change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
artifact: requirements
---

# Requirements

- `REQ-cli-092`: `chough attest` supports post-quantum hybrid signing (`ed25519+ml-dsa-65` via FIPS 204), algorithm-agile `corvid-cap/v2` envelopes, detached `approve --prepare` / `attach-sig`, `--policy classical|hybrid` downgrade rejection, `.chough/trust/revocations.json` auto-loading, `corvid-attest/v2:<suite>:<sha256>` anchor notes, and hybrid commit attestations while keeping `corvid-cap/v1` readable.
