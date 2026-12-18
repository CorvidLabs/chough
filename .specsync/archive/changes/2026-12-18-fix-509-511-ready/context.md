# Context

This change addresses CorvidLabs/chough#509 and the pre-approval `chough change ready` half of CorvidLabs/chough#511:

1. `#509` Part 1 (`src/ready.rs`): Rewrite all occurrences of `specsync change answer` to `chough change answer` and `specsync change approve` to `chough change approve` in `Fix:` lines emitted by `chough change ready`, including ownership and constraints findings passed through from SpecSync's approval dry-run, so `change ready` never recommends direct native writes (`DRIVE-21`).
2. `#509` Part 2 (`src/change.rs`): When `chough change answer <id> affected_paths <value>` succeeds, inspect the previously declared `affected_paths` count and print a clear stderr note when replacing existing paths (`chough: replaced N declared affected_paths with M path(s)`), or warn on stderr when none of the supplied paths exist on disk and none were previously declared.
3. `#511` Pre-approval warnings (`src/ready.rs`): Add pre-approval companion-path findings in `chough change ready` for `skills/chough-workflow/` companions (`src/skill.rs`, `tests/fixtures/skill-releases/manifest.json`, `tests/skill_releases.rs`), new/uncovered `src/*.rs` files absent from all `specs/*/*.spec.md` `files:` lists, and deltas modifying requirement IDs referenced in `tests/spec_split.rs` without declaring `tests/spec_split.rs` in `affected_paths`.
