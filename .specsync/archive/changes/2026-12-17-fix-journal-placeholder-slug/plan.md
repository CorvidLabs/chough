---
change: fix-journal-placeholder-slug
artifact: plan
---

# Plan

## Approach

- Define `PLACEHOLDER_OBJECTIVE` and a helper `title_from_id(id: &str) -> String` in `src/journal.rs` that strips a leading `YYYY-MM-DD-` prefix and replaces `-` with spaces.
- Update `post_for_story` in `src/journal.rs` to filter out empty or placeholder objectives and fall back to `derived_title(&title_from_id(id))`.
- Add unit tests in `src/journal.rs` and an integration regression test in `tests/journal.rs` covering both `session close` and `stage advance` (done) with the default placeholder objective.
- Add `__pycache__/` and `*.pyc` to `.gitignore`.
- Add `changelog.d/2026-12-17-fix-journal-placeholder-slug.md`.

## Out of scope

- Modifying `src/sessions.rs`, `src/doctor.rs`, `src/stage.rs`, `src/ready.rs`, `src/change.rs`, or `src/session_md.rs`.
- Changing canonical specs (`--no-spec-change`).

## Steps

1. Edit `src/journal.rs` to add placeholder objective detection and session-slug fallback.
2. Add regression tests in `src/journal.rs` and `tests/journal.rs`.
3. Update `.gitignore` to ignore `__pycache__/` and `*.pyc`.
4. Create `changelog.d/2026-12-17-fix-journal-placeholder-slug.md`.
5. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test journal --test vault`.

## Risks

- Low risk: existing tests that set an explicit `title` or a real `objective` are unaffected; sessions with no real objective now get a meaningful slug-based title instead of the placeholder string.

## Constraints consulted

- `specs/records/records.spec.md` (`REQ-records-011`) title length bound (`TITLE_LIMIT = 72`) is preserved by passing the slug fallback through `derived_title`.
