# RFC: Post-Quantum & Crypto-Agility for `chough attest` (`corvid-cap/v2` + `corvid-attest/v2`)

> [!IMPORTANT]
> **Purpose:** Define the exact wire-format and key-management upgrades needed so **`chough 1.0.0`** freezes an **extensible, post-quantum-ready** cryptographic envelope — instead of locking `1.0.0` into Ed25519-only signatures.
>
> **Status:** Draft RFC for `0.9.0` soak (zero conflict with active `chough` PRs `#219`, `#411`, `#388`).

---

## 1. Why `0.9.0` Before `1.0.0`?

`chough 0.8.0` shipped `chough attest` (`src/attest.rs`, `REQ-cli-091`, `REQ-records-018`) with:
- Canonical 58-char Algorand Ed25519 addresses (`base32(pubkey || sha512_256(pubkey)[28..32])`)
- Offline delegated capability chains (`corvid-cap/v1`)
- Deterministic 81-byte Algorand MainNet anchor notes (`corvid-attest/v1:<64-hex-sha256>`)
- Tamper-checked commit attestations in `refs/notes/attest`

That proves the UX and end-to-end flow, **but freezing `corvid-cap/v1` in `1.0.0` has four risks**:

| Risk | Why it matters for `1.0.0` |
|---|---|
| **1. Quantum longevity (HNDL / signature forgery)** | Commit attestations and human approvals live in Git history and on-chain forever. Ed25519 is vulnerable to a future cryptographically relevant quantum computer (CRQC). |
| **2. Implicit algorithm coupling** | `corvid-cap/v1` assumes every `issuer`, `subject`, and `sig` is raw Ed25519. Adding ML-DSA (FIPS 204) or Falcon (Algorand's PQ State Proofs standard) later would require breaking parsers. |
| **3. Local plaintext keyfiles vs. hardware/wallet custody** | Humans shouldn't keep a MainNet Algorand private key in a local JSON file (`0o600`). Root approvals need a clean **detached signing handoff** (Pera/Defly/Ledger/Algorand WalletConnect or YubiKey/SSH). |
| **4. No key-rotation or revocation-list distribution** | `--revoked <addr>` is currently a CLI flag; multi-repo orgs need a signed, committable revocation/rotation ledger (`.chough/trust/revocations.json` or Algorand on-chain state). |

---

## 2. Architecture: Hybrid + Algorithm-Agile Envelope (`corvid-cap/v2`)

```mermaid
flowchart LR
    human["Human Root Identity (Algorand Ed25519 + PQ Key)"] -->|"detached sign / hardware wallet"| root["corvid-cap/v2 Root Token (alg: ed25519+ml-dsa-65)"]
    root -->|"chough attest delegate (narrowed scope + TTL)"| orch["Orchestrator Token (ephemeral hybrid key)"]
    orch -->|"chough attest delegate (repo + path subset)"| worker["Worker Token (short-lived, <= 24h)"]
    worker -->|"chough attest verify-chain --policy hybrid"| verify["Offline Verifier (checks BOTH classical + PQ sigs)"]
    worker -->|"chough attest anchor-note"| anchor["Algorand MainNet Note (corvid-attest/v2, suite tag, SHA-256)"]
    commit["Git Commit + refs/notes/attest"] -->|"chough attest sign / verify"| proof["Multi-Sig Commit Provenance (Ed25519 + ML-DSA-65)"]
```

Rendered source: [docs/diagrams/attest-v2.mmd](diagrams/attest-v2.mmd) / [docs/diagrams/attest-v2.svg](diagrams/attest-v2.svg).

### Design Principle: **Hybrid First, Classical-Compatible Today**
Never drop Ed25519 overnight and never rely on a single unproven PQ implementation alone. Use **dual-signature hybrid verification**:
- A token or commit note carries an **explicit `alg` identifier** and a **signatures map/array** so verifiers enforce a configurable policy (`--policy classical | hybrid | pq-only`).
- **Default in `0.9.0`:** `classical` accepted, `hybrid` supported and opt-in.
- **Default in `1.0.0`:** `corvid-cap/v2` schema frozen with `alg` agility; `corvid-cap/v1` remains readable as a legacy classical-only profile.

---

## 3. PQ Algorithm Choice: ML-DSA-65 vs. Falcon-512 (Algorand Alignment)

| Criterion | **ML-DSA-65 (FIPS 204 / Dilithium3)** | **Falcon-512 (FN-DSA / Algorand PQ)** |
|---|---|---|
| **Standardization** | Finalized NIST FIPS 204 (Aug 2024) | NIST FN-DSA draft; **already used in Algorand State Proofs & Algorand PQ roadmap** |
| **Public key size** | 1,952 bytes | 897 bytes |
| **Signature size** | 3,309 bytes | ~666 bytes |
| **Rust pure-crate maturity** | `ml-dsa` (RustCrypto, no C/FFI, deterministic, constant-time) | `pqcrypto-falcon` (C/PQClean FFI; harder cross-compile & MSRV 1.88) |
| **Git note bloat** | ~4.4 KB base64 per signed commit (negligible) | ~900 bytes base64 per signed commit |
| **Recommendation** | **Primary PQ suite (`ed25519+ml-dsa-65`)** for pure-Rust MSRV 1.88 portability | **Secondary suite (`ed25519+falcon-512`)** behind a Cargo feature flag (`pq-falcon`) for direct Algorand PQ key parity |

> [!TIP]
> **Key insight:** Because the Algorand MainNet anchor note only commits a **32-byte SHA-256 digest** of the canonical capability/attestation payload (`corvid-attest/v2`), **the on-chain note stays < 90 bytes regardless of whether the off-chain signature is Ed25519 (64 B), Falcon-512 (666 B), or ML-DSA-65 (3.3 KB)!** You get full PQ security with zero on-chain fee penalty (still a 0.001 ALGO self-transfer).

---

## 4. Wire Format Specification (`corvid-cap/v2`)

### 4.1 Canonical Key Identifiers (`kid`)
Keep Algorand's 58-char address as the human-friendly classical anchor, and introduce self-describing key IDs for PQ/hybrid keys:
- Classical Ed25519: `algo:<58-char-algorand-address>` (bare 58-char accepted as alias for v1 compatibility)
- Hybrid Ed25519 + ML-DSA-65: `hybrid:ed25519-mldsa65:<base32(sha512_256(ed25519_pk || mldsa65_pk))>`
- Hybrid Ed25519 + Falcon-512: `hybrid:ed25519-falcon512:<base32(sha512_256(ed25519_pk || falcon512_pk))>`

### 4.2 `identity.toml` Extension (`[[human]]`)
```toml
[[human]]
name = "<display name>"
aliases = ["<alias>"]
specsync_actor = "<specsync actor>"
pubkey = "ALGO58CHARADDRESS..."                    # v1 classical Algorand Ed25519
pq_alg = "ml-dsa-65"                               # optional: ml-dsa-65 | falcon-512
pq_pubkey = "base64:..."                           # optional: PQ public key
key_id = "hybrid:ed25519-mldsa65:..."              # derived & validated on load
```

### 4.3 `corvid-cap/v2` Capability Token
```json
{
  "schema": "corvid-cap/v2",
  "id": "cap-2026-12-21-...",
  "issuer": "algo:...",
  "subject": "algo:...",
  "parent_hash": "sha256:...",
  "scope": {
    "repos": ["CorvidLabs/chough"],
    "paths": ["src/attest.rs", "tests/attest.rs"],
    "actions": ["approve", "implement", "verify"]
  },
  "issued_at": 1797878400,
  "expires_at": 1797964800,
  "delegatable": true,
  "max_depth": 2,
  "signatures": [
    { "alg": "ed25519", "kid": "algo:...", "sig": "base64:..." },
    { "alg": "ml-dsa-65", "kid": "mldsa65:...", "sig": "base64:..." }
  ]
}
```
**Canonical signing payload:** `b"corvid-cap/v2\0" || canonical_json(token_without_signatures)` (sorted keys, no insignificant whitespace, UTF-8, deterministic — identical across Rust, JS, Swift, and Python).

**Verification rule:**
- Every signature in `signatures` MUST verify (no partial-pass / downgrade).
- Policy `hybrid` requires **at least one classical (`ed25519`) AND at least one NIST PQ (`ml-dsa-65` or `falcon-512`)** signature bound to the issuer's configured identity.
- Strict attenuation invariant unchanged from v1: child `repos ⊆ parent.repos`, `paths ⊆ parent.paths` (canonicalized, no `..`), `actions ⊆ parent.actions`, `expires_at ≤ parent.expires_at`, `depth ≤ max_depth`.

### 4.4 Anchor Note (`corvid-attest/v2`)
- **v1 (81 bytes):** `corvid-attest/v1:<64-hex-sha256>`
- **v2 (84 bytes):** `corvid-attest/v2:h1:<64-hex-sha256>` where `h1` = hybrid suite tag (`e0` = ed25519-only, `h1` = ed25519+ml-dsa-65, `h2` = ed25519+falcon-512). Still fits trivially inside Algorand's 1,024-byte transaction `note` field.

---

## 5. Hardware Wallet & Detached Signing Handoff (Zero Local Root Private Key)

Humans should **never** need to store their MainNet root private key on a dev laptop:
1. **Prepare (unsigned):**
   ```sh
   chough attest approve --prepare --issuer <human-addr> --subject <orch-addr> --repo CorvidLabs/chough --quest q-25 --action write --path "src/**" --intent "Approve scope" --ttl 86400 > root.unsigned.json
   ```
   Prints the exact canonical payload + SHA-256 digest (`signable_sha256` and `signable_b64`).
2. **Sign externally:** Human signs `signable_b64` with **Pera / Defly / Ledger** (or hardware YubiKey / offline air-gapped machine) and passes the detached signature.
3. **Attach & verify:**
   ```sh
   chough attest attach-sig --token root.unsigned.json --alg ed25519 --sig <base64url> > root.cap.json
   chough attest verify-chain --chain chain.json --trusted-human <human-addr>
   ```
4. **Ephemeral agent keys:** Only orchestrators and short-lived workers (TTL ≤ 24h) generate local `0o600` keypairs via `chough attest keygen --key worker.json --alg ed25519+ml-dsa-65`.

---

## 6. Key Rotation & Revocation

1. **Signed rotation record** (`.chough/trust/rotations.json`): old root key signs `rotate(old_kid -> new_kid, effective_at)` so historical commits remain verifiable under `old_kid` before `effective_at` while new approvals require `new_kid`.
2. **Signed revocation list** (`.chough/trust/revocations.json`): human root key signs `revoke(compromised_kid, revoked_at, reason)`; `chough attest verify-chain` and `chough attest verify` automatically load `.chough/trust/revocations.json` if present (in addition to `--revoked`).

---

## 7. Concrete `0.9.0` → `1.0.0` Freeze Checklist

| Milestone | Scope | What Freezes |
|---|---|---|
| **`0.9.0` (current)** | `#219`, `#411`, `#388`, `human-intent@1.0.0` pin; keep `chough attest` explicitly marked **experimental** (`corvid-cap/v1`) in CLI help & docs | Core `.chough` session/evidence/bug schema |
| **`0.9.1` / `0.9.2`** | Implement `corvid-cap/v2` envelope (`signatures[]` + `alg`), detached `--prepare`/`attach-sig` flow, and pure-Rust `ml-dsa-65` hybrid signing (`ed25519+ml-dsa-65`) + `.chough/trust/revocations.json` | Wire format tested cross-language (Rust + JS) |
| **`1.0.0` (`#231`)** | Freeze `.chough` format + `corvid-cap/v2` + `corvid-attest/v2` envelope (v1 kept readable for backwards compat) | Stable `1.0.0` contract with PQ agility baked in |
