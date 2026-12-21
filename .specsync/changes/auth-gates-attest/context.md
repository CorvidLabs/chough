---
change: auth-gates-attest
artifact: context
---

# Context

Human gate decisions in Chough are currently recorded as unauthenticated relayed claims (FLOW-16, FLOW-23). When an orchestrator delegates work through coordinators to sub-agents, downstream agents cannot cryptographically verify that a human actually approved the intent or scoped the work. Separately, standalone commit attestation (`attest`) lived outside Chough and passed `verify` on tampered signatures when no policy file was present.

Building Ed25519 Algorand-native keypairs, delegated capability chains (`corvid-cap/v1`), and tamper-checked commit attestations (`refs/notes/attest`) directly into Chough unifies human identity, agent delegation, and commit provenance inside the single Rust CLI every repository already uses.
