---
change: fix-568
artifact: design
---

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
