## Added

### REQUIREMENT REQ-cli-092

`chough attest` SHALL support algorithm-agile post-quantum hybrid signing (`ed25519+ml-dsa-65` using FIPS 204 ML-DSA-65) alongside backwards-compatible `corvid-cap/v1` verification: `keygen --alg ed25519+ml-dsa-65` writes a `corvid-key/v2` file at mode `0600` with a canonical `hybrid:ed25519-mldsa65:<base32>` key ID; `approve` and `delegate` emit `corvid-cap/v2` tokens with a `signatures` array; `approve --prepare --issuer <addr>` emits an unsigned `corvid-cap/v2` token with `signable_sha256` and `signable_b64` for external or hardware-wallet signing and `attach-sig` cryptographically verifies a detached signature before attaching it; `verify-chain` and `verify` enforce `--policy classical|hybrid` (refusing any tampered signature under either policy and refusing classical-only tokens or commit notes under `hybrid`), auto-load `.chough/trust/revocations.json` when present, and `anchor-note` emits `corvid-attest/v2:<suite>:<sha256>` for v2 chains.

#### Acceptance Criteria

- `chough attest keygen --alg ed25519+ml-dsa-65` creates a mode `0600` `corvid-key/v2` file and prints a canonical Algorand address plus `hybrid:ed25519-mldsa65:` `key_id`.
- `chough attest approve` and `delegate` produce `corvid-cap/v2` tokens verified under `--policy hybrid`; tampering the ML-DSA-65 signature or passing a classical-only chain under `--policy hybrid` exits non-zero.
- `chough attest approve --prepare` + `chough attest attach-sig` verifies detached signatures before attaching and refuses invalid signatures.
- `.chough/trust/revocations.json` revocations are enforced automatically by `chough attest verify-chain`.
- `chough attest anchor-note` emits an 84-byte `corvid-attest/v2:h1:<sha256>` commitment for hybrid v2 chains while keeping 81-byte `corvid-attest/v1:<sha256>` for v1 chains.
