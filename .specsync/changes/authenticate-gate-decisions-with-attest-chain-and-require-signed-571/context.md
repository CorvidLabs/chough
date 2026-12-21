---
change: authenticate-gate-decisions-with-attest-chain-and-require-signed-571
artifact: context
---

# Context

Addresses #571 by connecting `chough attest` capability chains to gate closes (`chough checkpoint --close-gate --attest-chain` and `chough gate record --attest-chain`) and adding opt-in `require_signed = true` on `[[human]]` entries in `identity.toml`.
