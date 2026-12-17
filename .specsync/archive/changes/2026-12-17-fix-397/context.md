---
change: fix-397
artifact: context
---

# Context

Issue #397, found while dogfooding Chough on spec-sync: `chough evidence add --requirement REQ-hash-cache-006` looks for `specs/hash-cache/requirements.md`, but SpecSync spells that module's folder `specs/hash_cache/` and writes a hyphen in its requirement IDs, so no requirement of an underscored module can be linked. The same derivation in `owning_module` means the "belongs to module" hint never names such a module either.
