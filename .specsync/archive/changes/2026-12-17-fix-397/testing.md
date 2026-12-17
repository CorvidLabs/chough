---
change: fix-397
artifact: testing
---

# Testing

- Integration test in `tests/cli.rs`: a project with `specs/hash_cache/` holding `REQ-hash-cache-1`; `chough evidence add --criterion <id> --requirement REQ-hash-cache-1` records; with `--contract` naming another module it is refused naming module `hash_cache`.
- Case definition `.chough/cases/cli.evidence-underscore-module.cases.toml` bound to `REQ-cli-005`.
- Full `fledge run test` and `fledge run lint`.
