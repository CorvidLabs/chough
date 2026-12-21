# Lesson bundle: fix-568

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 568
- **Kind**: BugFix
- **Specs**: cli, records
- **Paths**: src/attest.rs, src/leaks.rs, tests/attest.rs, docs/cli.md, changelog.d/2026-12-21-fix-568.md, .chough/cases/cli.attest-key-guards.cases.toml, .chough/cases/records.key-seed-leak.cases.toml
- **Acceptance**: keygen refuses an existing key path (refused:key-exists, file unchanged) and a path inside a Git worktree (refused:key-in-repository, nothing written, no directory created); a seed_hex value of 64 hex digits is refused as a private-key leak and redacted under --redact; docs warn where the key lives and that attest formats are experimental before 1.0. Two tests in tests/attest.rs, red then green.

## Evidence

- Verification commit: `ff8b49c9ac2d429af0d119ea0f11120bb42e91b3`
- Base commit: `d91fef42e4c623357397e17b1e18dc2109731a17`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

Leif asked on 2026-12-21 about the Algorand key behind `chough attest` (PR #558, merged
the same day). Reading the code showed `keygen` writes the private seed as plain hex
wherever `--key` points, inside a repository included, overwrites an existing key file,
and Chough's leak scan does not recognize the seed. #562 had already shown the test
suite writing (synthetic) key files into the crate root. Leif chose 0.9.0 over 1.0 so
attest's design (PQ #569, key storage #570, gate authentication #571) can settle, and
approved these small guards for 0.9.0 ("yes go with 0.9.0, keep going").

## From the change's design.md

# Design

- `attest::refuse_key_path`, before any write: an existing path (even a dangling link)
  is `refused:key-exists`; a path whose nearest existing directory is inside a Git
  worktree (`git -C <dir> rev-parse --show-toplevel`) is `refused:key-in-repository`.
  The write itself uses `create_new`, so a race cannot overwrite either.
- `leaks::key_seeds`: a `seed_hex` label followed by 64 hex digits is a private-key
  match, so `refused:leak` and `--redact` treat it like a PEM block.
- `docs/cli.md`: where the key lives, who can read it, never fund its address, formats
  experimental before 1.0.

Rejected: encrypting the key or a keychain (#570, a design decision for Leif); refusing
to load a key from inside a repository, which would break existing users' keys without
a migration path.

## From the change's testing.md

# Testing

- `tests/attest.rs::keygen_refuses_an_existing_key_and_a_path_inside_a_repository`
  (TC-cli-attest-key-guards) and
  `tests/attest.rs::a_key_seed_is_refused_as_a_leak_and_redacted_under_redact`
  (TC-records-key-seed-leak), red then green.
- The commit-attestation test keeps its key outside the repository it signs.
- The full `fledge lanes run verify`.

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/records/context.md`
