# Lesson bundle: fix-claude-live-ux

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-claude-live-ux
- **Kind**: Feature
- **Specs**: records, cli
- **Paths**: src/journal.rs, src/skill.rs, src/stage.rs, tests/journal.rs, tests/skill_releases.rs, tests/stages.rs, changelog.d/2026-12-17-fix-claude-live-ux.md
- **Acceptance**: 1) Journal posts generated from sessions with empty or placeholder objectives use the derived slug title in both title and body and never print the placeholder text. 2) chough skill status emits a top-level hint naming chough skill update whenever any file is known-outdated or missing while preserving action=none. 3) chough stage advance into done includes an explicit finish_archive hint naming chough doctor --fix --session <id> in both JSON and text summary when archived session files remain kept.

## Evidence

- Verification commit: `a30d60010582818c44eabb2110433a38babda8ec`
- Base commit: `ef45704596fdffb76953f58c9dcdf84c5e634171`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

During live dogfooding of `chough` (Claude session `t25d`), three UX paper cuts surfaced:
1. After PR #502 fell back to the session slug for the journal post filename and title when the objective is the default placeholder (`"Describe the current objective before beginning work."`), `derived_body` in `src/journal.rs` still pulled `record.scalar("objective")` directly, printing the placeholder text in the post body.
2. `chough skill status` reports `"state": "known-outdated"` alongside `"action": "none"` (pinned by existing tests), which reads like nothing needs to be done even when `chough skill update` can refresh the files.
3. `chough stage advance --to done` archives the session into `.chough/archive/sessions/<id>.md` while keeping uncommitted files in `.chough/sessions/<id>/`, without telling the caller to commit the archived story and journal post and then run `chough doctor --fix --session <id>`.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --bin chough`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test journal --test skill_releases --test stages --test doctor --test cli`

## Where these lessons go

- `specs/records/context.md`
- `specs/cli/cli.3md`
