---
change: fix-568
artifact: testing
---

# Testing

- `tests/attest.rs::keygen_refuses_an_existing_key_and_a_path_inside_a_repository`
  (TC-cli-attest-key-guards) and
  `tests/attest.rs::a_key_seed_is_refused_as_a_leak_and_redacted_under_redact`
  (TC-records-key-seed-leak), red then green.
- The commit-attestation test keeps its key outside the repository it signs.
- The full `fledge lanes run verify`.
