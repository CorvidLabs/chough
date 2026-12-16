# Lesson bundle: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Session new warns on stderr and reports previous when flipping active pointer
- **Kind**: BugFix
- **Specs**: history
- **Paths**: src/sessions.rs, tests/sessions.rs, specs/history/requirements.md, .chough/cases/history.session-new-warning.cases.toml, changelog.d/2026-12-16-session-new-pointer-warning.md
- **Acceptance**: When an open session is already active, chough session new prints a stderr warning naming the old and new session IDs and --session/CHOUGH_SESSION, and includes previous in its JSON output; when no open session was active, it emits no warning and omits previous.

## Evidence

- Verification commit: `8a1cfa8b5f07e81a5749d12fbca5ff226098fe24`
- Base commit: `cd7447192989a3c98c48f2e87825f171c8da8aaf`
- Verified by: `specsync check --spec history`

## From the change's context.md

# Context

Filed bug `2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared` (Rank 3 in the recovered 2026-12-14 Grok fork-model review): `chough session new` calls `point(root, &id)` unconditionally, silently flipping `.chough/local/active-session` even when another open session was already active in the checkout. Surfacing the previous active session on stderr (teaching `--session` and `CHOUGH_SESSION`) and in JSON (`"previous"`) makes the pointer flip immediately visible.

## From the change's design.md

# Design

In `src/sessions.rs`:
1. Factor `create_with_previous(root, key, objective, intent_scope, modules) -> Result<(String, Option<String>)>` called by both `create(...)` (for `chough init`) and `SessionCommand::New`.
2. Inside `create_with_previous`, under `lock_project(root)?` and before `point(root, &id)?`, read `let previous = active(root).ok();` (ignoring errors when no open session was active).
3. In `SessionCommand::New`, when `previous` is `Some(old)`:
   - Print on stderr: `chough: active session was {old}. It is now {id}. Other shells in this checkout still follow the pointer unless they pass --session or set CHOUGH_SESSION.`
   - Include `"previous": old` in the JSON response.
4. When `previous` is `None`, emit no stderr warning and omit `"previous"` from JSON.

## From the change's testing.md

# Testing

- Integration test `session_new_warns_and_reports_previous_when_flipping_active_pointer` in `tests/sessions.rs`:
  1. First `chough session new alpha` emits no pointer-flip warning on stderr and omits `previous` in JSON.
  2. Second `chough session new beta` prints `chough: active session was <alpha>. It is now <beta>. Other shells in this checkout still follow the pointer unless they pass --session or set CHOUGH_SESSION.` on stderr and sets `previous` to `<alpha>` in JSON.
- Case definition `.chough/cases/cli.session-new-warning.cases.toml` bound to `REQ-cli-037` and `DRIVE-3`.
- Full `tests/sessions.rs` and `tests/session_pin.rs` plus `cargo clippy`.

## Where these lessons go

- `specs/history/context.md`
