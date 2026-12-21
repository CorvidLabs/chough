## MODIFIED

### REQUIREMENT REQ-cli-091

Authenticated approvals, delegated capability chains, and commit attestations (`chough attest`). Chough SHALL provide `chough attest <keygen|approve|delegate|verify-chain|anchor-note|sign|verify>` using Ed25519 keys with 58-character Algorand addresses (`base32(pubkey || sha512_256(pubkey)[28..32])`). `keygen` SHALL refuse, with nothing written, a `--key` path that already exists as `refused:key-exists`, so a key file is never overwritten, and a path inside a Git worktree as `refused:key-in-repository`, so one `git add` cannot commit the private key (#568). `verify-chain` SHALL verify offline that the root issuer matches the trusted human address, every Ed25519 signature is valid, every hop narrows scope (repo, quest, actions, paths, expiry, `can_delegate`, `max_depth`), and no issuer or subject is revoked. `verify` SHALL read `refs/notes/attest` and exit non-zero whenever any signed attestation fails signature verification, even when no policy file is configured. Trace: FLOW-16, FLOW-23.

#### Acceptance Criteria

- `chough attest keygen` writes an Ed25519 private key and outputs a valid 58-character Algorand address.
- `chough attest verify-chain` passes a valid multi-hop `Human -> Orchestrator -> Worker` chain offline and refuses forged roots, path/action escalation, TTL extension, tampered payloads, disallowed re-delegation, and revoked wallets.
- `chough attest verify` exits non-zero when a signed `refs/notes/attest` note has an invalid signature, even with no policy file.
- #568: `keygen --key` naming an existing file exits non-zero with `refused:key-exists` and leaves the file byte-identical; naming a path inside a Git worktree exits non-zero with `refused:key-in-repository` and writes no file; a path outside any worktree still writes the key at mode `0600`.
