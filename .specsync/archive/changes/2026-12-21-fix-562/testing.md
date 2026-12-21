---
change: fix-562
artifact: testing
---

# Testing

- New test in `tests/output_safety.rs`: `sweep_run` runs `attest keygen --key <relative name>`
  over a fixture copy; the key file is in the copy and not in the crate root. It fails
  before the fix (the file lands in the crate root) and passes after.
- Case `TC-records-sweep-runs-inside-its-copy` binds it.
- Then a full `fledge lanes run verify`, which must pass end to end with no manual
  cleanup between steps.
