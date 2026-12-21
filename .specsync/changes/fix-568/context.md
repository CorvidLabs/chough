---
change: fix-568
artifact: context
---

# Context

Leif asked on 2026-12-21 about the Algorand key behind `chough attest` (PR #558, merged
the same day). Reading the code showed `keygen` writes the private seed as plain hex
wherever `--key` points, inside a repository included, overwrites an existing key file,
and Chough's leak scan does not recognize the seed. #562 had already shown the test
suite writing (synthetic) key files into the crate root. Leif chose 0.9.0 over 1.0 so
attest's design (PQ #569, key storage #570, gate authentication #571) can settle, and
approved these small guards for 0.9.0 ("yes go with 0.9.0, keep going").
