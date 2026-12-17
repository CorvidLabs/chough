# Lesson bundle: fix-journal-placeholder-slug

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-journal-placeholder-slug
- **Kind**: Feature
- **Specs**: records
- **Paths**: src/journal.rs, tests/journal.rs, .gitignore, changelog.d/2026-12-17-fix-journal-placeholder-slug.md
- **Acceptance**: Closing or finishing a session whose objective is empty or still the default placeholder writes a journal post titled and slugged from the session ID rather than describe-the-current-objective-before-beginning-work; regression test in tests/journal.rs passes; .gitignore ignores __pycache__/ and *.pyc.

## Evidence

- Verification commit: `329cab61e7058925b8f05ff19507c85b39b2dec3`
- Base commit: `f720b68f807e51db90dd53a40ca1ff5a803231d2`
- Verified by: `specsync check --spec records`

## From the change's context.md

# Context

During dogfooding (`t251` and PR `#496`), closing or finishing a session whose objective had not been updated from the default placeholder (`"Describe the current objective before beginning work."`) caused `chough` to generate journal posts named `knowledge/journal/<date>-describe-the-current-objective-before-beginning-work.md` with that placeholder as the title.

Additionally, running Python helper scripts in the repository left untracked `__pycache__/` and `*.pyc` artifacts (e.g., `tools/__pycache__/changelog.cpython-315.pyc`, flagged in `t25b`) because `.gitignore` did not ignore Python bytecode caches.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test journal --test vault`
- `cargo test --locked --bin chough journal`

## Where these lessons go

- `specs/records/context.md`
