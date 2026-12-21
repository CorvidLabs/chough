# Delta: records

## Added

### REQUIREMENT REQ-records-017

Optional cryptographic public key on configured human identities. Each human entry in `chough/identity.toml` (or `.chough/local/identity.toml`) SHALL accept an optional `pubkey` field holding a 58-character Algorand Ed25519 address. When present, Chough SHALL validate the address checksum and refuse malformed keys plainly; when absent, existing unauthenticated relayed-claim behavior (REQ-records-008) SHALL remain unchanged. Trace: FLOW-16, FLOW-23.

#### Acceptance Criteria

- A human identity entry with a valid 58-character Algorand `pubkey` loads and preserves the key.
- A human identity entry with a malformed or bad-checksum `pubkey` is refused with a plain error naming the key problem.
- Existing `identity.toml` files without `pubkey` continue to load identically.
